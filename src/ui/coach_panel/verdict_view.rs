use crate::audio::VoicePlayer;
use crate::coach::{CoachFeedback, VerdictKind};
use crate::game::{EngineWorker, ExplainState, ExplainWorker, GameOutcome, GameState, TurnPhase};
use crate::ui::board::BoardUiState;
use crate::ui::theme::{
    BG_CONTROL, CTA_GREEN, DISCOURAGED_RED, ENCOURAGED_GREEN, SANDRONE_GOLD, TEXT_MUTED,
    TEXT_PRIMARY,
};
use eframe::egui::{self, Color32, CornerRadius, RichText, Stroke, Vec2};

/// Render coaching verdict summary, tactical reasons, and contextual action buttons.
pub(super) fn draw_verdict_and_actions(
    ui: &mut egui::Ui,
    game: &mut GameState,
    worker: &EngineWorker,
    explain_worker: &ExplainWorker,
    audio: &mut VoicePlayer,
    board_ui: &mut BoardUiState,
) {
    match &game.phase {
        TurnPhase::AnalyzingPlayerMove => {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(RichText::new("正在解析走法…").color(TEXT_PRIMARY));
            });
        }
        TurnPhase::AiThinking => {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(RichText::new("對手思考應手中…").color(TEXT_PRIMARY));
            });
        }
        TurnPhase::AwaitingDiscouragedDecision(fb) => {
            let fb_clone = fb.as_ref().clone();
            draw_feedback_body(ui, &fb_clone);
            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                let retry_btn = egui::Button::new(
                    RichText::new("↩ 悔棋重走")
                        .size(13.5)
                        .strong()
                        .color(Color32::WHITE),
                )
                .fill(CTA_GREEN)
                .min_size(Vec2::new(118.0, 32.0));
                if ui.add(retry_btn).clicked() {
                    board_ui.clear();
                    game.retry_discouraged_move(audio);
                }

                draw_explain_button(ui, game, explain_worker, audio);

                let anyway_btn =
                    egui::Button::new(RichText::new("堅持這步").size(12.5).color(TEXT_MUTED))
                        .fill(BG_CONTROL)
                        .min_size(Vec2::new(82.0, 32.0));
                if ui.add(anyway_btn).clicked() {
                    board_ui.clear();
                    game.play_anyway(worker, audio);
                }
            });
        }
        TurnPhase::GameOver(outcome) => {
            let (banner, color) = match outcome {
                GameOutcome::WhiteWins => ("對局結束：白方將殺獲勝！", ENCOURAGED_GREEN),
                GameOutcome::BlackWins => ("對局結束：黑方將殺獲勝！", ENCOURAGED_GREEN),
                GameOutcome::Draw => ("對局結束：雙方和棋。", SANDRONE_GOLD),
            };
            ui.label(RichText::new(banner).size(15.0).strong().color(color));
            if let Some(fb) = game.latest_feedback.clone() {
                ui.add_space(4.0);
                draw_feedback_body(ui, &fb);
                ui.add_space(8.0);
                draw_explain_button(ui, game, explain_worker, audio);
            }
        }
        TurnPhase::PlayerTurn => {
            if let Some(fb) = game.latest_feedback.clone() {
                draw_feedback_body(ui, &fb);
                ui.add_space(8.0);
                draw_explain_button(ui, game, explain_worker, audio);
            } else {
                ui.label(
                    RichText::new("落子後，桑多涅會即時評析每一步的優劣。")
                        .size(12.5)
                        .color(TEXT_MUTED),
                );
            }
        }
    }
}

fn draw_explain_button(
    ui: &mut egui::Ui,
    game: &mut GameState,
    explain_worker: &ExplainWorker,
    audio: &mut VoicePlayer,
) {
    let busy = matches!(
        game.explain_state,
        ExplainState::ThinkingText { .. } | ExplainState::SynthesizingVoice { .. }
    );
    let label = if busy { "思考中…" } else { "💬 詳細解釋" };
    let btn = egui::Button::new(RichText::new(label).size(13.0).color(TEXT_PRIMARY))
        .fill(BG_CONTROL)
        .stroke(Stroke::new(1.0_f32, SANDRONE_GOLD))
        .min_size(Vec2::new(108.0, 32.0));
    if ui.add_enabled(!busy, btn).clicked() {
        game.request_explain(explain_worker, audio);
    }
}

fn draw_feedback_body(ui: &mut egui::Ui, fb: &CoachFeedback) {
    let is_encouraged = fb.verdict == VerdictKind::Encouraged;
    let badge_bg = if is_encouraged {
        ENCOURAGED_GREEN
    } else {
        DISCOURAGED_RED
    };

    ui.horizontal_wrapped(|ui| {
        egui::Frame::new()
            .fill(badge_bg)
            .corner_radius(CornerRadius::same(5))
            .inner_margin(egui::Margin::symmetric(8, 3))
            .show(ui, |ui| {
                ui.label(
                    RichText::new(format!("{} · {}", fb.verdict.label_zh(), fb.tier.label_zh()))
                        .size(12.0)
                        .strong()
                        .color(Color32::WHITE),
                );
            });
        ui.label(RichText::new(&fb.played_san).strong().color(TEXT_PRIMARY));
        ui.label(
            RichText::new(format!(
                "{} → {}",
                fb.eval_before_white.format_white_pov(),
                fb.eval_after_white.format_white_pov(),
            ))
            .size(12.0)
            .color(TEXT_MUTED),
        );
    });

    ui.add_space(4.0);
    for reason in &fb.reasons {
        ui.label(
            RichText::new(format!("• {reason}"))
                .size(12.5)
                .color(TEXT_PRIMARY),
        );
    }

    if let Some(best_san) = &fb.best_san
        && fb.best_uci.as_deref() != Some(fb.played_uci.as_str())
    {
        ui.add_space(3.0);
        let pv_tip = fb.best_pv_san.join(" ");
        ui.label(
            RichText::new(format!("✔ 建議改走：{best_san}"))
                .size(12.0)
                .color(ENCOURAGED_GREEN),
        )
        .on_hover_text(format!("參考路線：{pv_tip}"));
    }
}
