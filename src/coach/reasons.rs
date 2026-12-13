use super::tactics::{
    attacked_valuable_squares, is_center_square, is_opening_minor_development,
    is_reckless_king_shield_push, is_square_defended, material_balance, role_zh,
    simulate_material_after_pv,
};
use super::types::VerdictKind;
use crate::engine::fallback::piece_value;
use shakmaty::uci::UciMove;
use shakmaty::{Chess, Color, Move, Position};

pub struct ReasonInput<'a> {
    pub before_pos: &'a Chess,
    pub after_pos: &'a Chess,
    pub player_color: Color,
    pub played_move: &'a Move,
    pub played_san: &'a str,
    pub best_move: Option<&'a Move>,
    pub best_san: Option<&'a str>,
    pub refutation_pv_uci: &'a [String],
    pub refutation_pv_san: &'a [String],
    pub verdict: VerdictKind,
    pub cp_loss: i32,
    pub delivered_mate: bool,
    pub delivered_stalemate: bool,
    pub missed_mate: bool,
    pub allowed_mate: bool,
}

pub fn build_reasons(ctx: ReasonInput<'_>) -> Vec<String> {
    let mut reasons = Vec::new();
    let opp = !ctx.player_color;

    if ctx.delivered_mate {
        reasons.push(format!("以 {} 直接將殺對手國王，結束對局！", ctx.played_san));
        return reasons;
    }
    if ctx.delivered_stalemate && ctx.verdict == VerdictKind::Discouraged {
        reasons.push("原本優勢明顯，但這步造成逼和（無子可動），白白斷送勝局。".to_owned());
    }
    if ctx.allowed_mate {
        let reply = ctx.refutation_pv_san.first().map(String::as_str).unwrap_or("強制反擊");
        reasons.push(format!(
            "這步暴露了己方國王防線，讓對手能以 {reply} 等招法進入強制殺棋路線。"
        ));
    }
    if ctx.missed_mate {
        if let Some(best) = ctx.best_san {
            reasons.push(format!("錯過了直接殺棋良機！改走 {best} 即可強制將殺對手。"));
        } else {
            reasons.push("錯失了盤面上的強制將殺機會。".to_owned());
        }
    }

    if ctx.verdict == VerdictKind::Discouraged {
        push_discouraged_reasons(&ctx, opp, &mut reasons);
    } else {
        push_encouraged_reasons(&ctx, opp, &mut reasons);
    }

    if reasons.is_empty() {
        reasons.push(fallback_reason(&ctx));
    }
    reasons.truncate(3);
    reasons
}

fn push_discouraged_reasons(ctx: &ReasonInput<'_>, opp: Color, reasons: &mut Vec<String>) {
    if let Some(first_reply_uci) = ctx.refutation_pv_uci.first()
        && let Ok(uci) = first_reply_uci.parse::<UciMove>()
        && let Ok(reply_mv) = uci.to_move(ctx.after_pos)
    {
        let reply_san = ctx
            .refutation_pv_san
            .first()
            .map(String::as_str)
            .unwrap_or(first_reply_uci);

        if reply_mv.is_capture() && reply_mv.to() == ctx.played_move.to() {
            let moved_name = role_zh(ctx.played_move.role());
            let is_defended = is_square_defended(ctx.after_pos, ctx.played_move.to(), ctx.player_color);
            if !is_defended {
                reasons.push(format!(
                    "將{moved_name}放到無保護的 {} 格，對手可直接以 {reply_san} 白吃。",
                    ctx.played_move.to()
                ));
            } else if piece_value(ctx.played_move.role()) > piece_value(reply_mv.role()) {
                reasons.push(format!(
                    "將高價值的{moved_name}置於 {} 格遭對手低價值棋子以 {reply_san} 交換，會虧損子力。",
                    ctx.played_move.to()
                ));
            }
        } else if reply_mv.is_capture()
            && let Some(victim) = ctx.after_pos.board().piece_at(reply_mv.to())
        {
            reasons.push(format!(
                "忽略了對手反擊，{} 格的{}無人防守或防守不足，對手可走 {reply_san} 得子。",
                reply_mv.to(),
                role_zh(victim.role)
            ));
        }

        let mut after_reply = ctx.after_pos.clone();
        after_reply.play_unchecked(&reply_mv);
        if attacked_valuable_squares(&after_reply, reply_mv.to(), opp, ctx.player_color).len() >= 2 {
            reasons.push(format!(
                "允許對手走 {reply_san} 形成雙重攻擊（捉雙），同時威脅你方多個重要棋子。"
            ));
        }
    }

    let mat_before = material_balance(ctx.after_pos, ctx.player_color);
    let mat_after = simulate_material_after_pv(ctx.after_pos, ctx.refutation_pv_uci, 4, ctx.player_color);
    if mat_before - mat_after >= 100
        && !reasons.iter().any(|r| r.contains("得子") || r.contains("白吃") || r.contains("虧損"))
    {
        let line_str = ctx.refutation_pv_san.iter().take(3).cloned().collect::<Vec<_>>().join(" ");
        reasons.push(format!(
            "在後續變化（{line_str}）中會實質虧損子力（約 {:.1} 兵價值）。",
            (mat_before - mat_after) as f32 / 100.0
        ));
    }

    if let (Some(best_mv), Some(best_san)) = (ctx.best_move, ctx.best_san) {
        if let Some(captured_role) = best_mv.capture() {
            reasons.push(format!(
                "錯過更好的進攻或吃子選擇：改走 {best_san} 可吃掉對手{}並掌握優勢。",
                role_zh(captured_role)
            ));
        } else if !ctx.missed_mate {
            reasons.push(format!(
                "較佳應手為 {best_san}，可避免讓出先手（此步損失約 {:.2} 兵評估值）。",
                ctx.cp_loss as f32 / 100.0
            ));
        }
    }

    if is_reckless_king_shield_push(ctx.before_pos, ctx.played_move, ctx.player_color) {
        reasons.push("過早推動國王前翼兵格，削弱王城斜線防護並留下長期弱點。".to_owned());
    }
}

fn push_encouraged_reasons(ctx: &ReasonInput<'_>, opp: Color, reasons: &mut Vec<String>) {
    if ctx.after_pos.is_check() {
        reasons.push("主動將軍限制對手王的行動空間並掌握進攻節奏。".to_owned());
    }
    if ctx.played_move.is_castle() {
        reasons.push("完成王車易位，將國王安置在安全位置同時讓城堡投入作戰。".to_owned());
    }
    if let Some(captured) = ctx.played_move.capture() {
        reasons.push(format!(
            "果斷吃掉對手位於 {} 格的{}，在計算上站得住腳。",
            ctx.played_move.to(),
            role_zh(captured)
        ));
    }
    if attacked_valuable_squares(ctx.after_pos, ctx.played_move.to(), ctx.player_color, opp).len() >= 2
    {
        reasons.push("此步同時瞄準對手多個高價值目標，形成有力的戰術牽制或捉雙。".to_owned());
    }
    if is_center_square(ctx.played_move.to()) {
        reasons.push(format!(
            "積極佔領或爭奪中心關鍵格 {}，擴大己方子力活動空間。",
            ctx.played_move.to()
        ));
    }
    if is_opening_minor_development(ctx.before_pos, ctx.played_move, ctx.player_color) {
        reasons.push(format!(
            "在開局階段順利出動{}，加快子力協調與王翼易位準備。",
            role_zh(ctx.played_move.role())
        ));
    }
}

fn fallback_reason(ctx: &ReasonInput<'_>) -> String {
    match ctx.verdict {
        VerdictKind::Encouraged => format!(
            "此步（{}）與引擎首選評價一致（損失 {:.2} 兵），子力協調且無明顯戰術破綻。",
            ctx.played_san,
            ctx.cp_loss as f32 / 100.0
        ),
        VerdictKind::Discouraged => format!(
            "此步使局面評估下降約 {:.2} 兵，給予對手反奪主動權的空間。",
            ctx.cp_loss as f32 / 100.0
        ),
    }
}
