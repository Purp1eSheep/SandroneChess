use eframe::egui;
use sandrone_chess::coach::VerdictKind;
use sandrone_chess::engine::fallback::parse_uci_move;
use sandrone_chess::game::{GameState, TurnPhase};
use serde::Serialize;
use shakmaty::{Move, Position, Role};
use std::path::Path;

#[derive(Clone, Serialize)]
pub struct DemoStepRecord {
    pub screenshot: String,
    pub phase: String,
    pub fen: String,
    pub eval_white: String,
    pub sandrone_mood: String,
    pub sandrone_text: String,
    pub last_voiceline_id: String,
    pub verdict: Option<String>,
    pub tier: Option<String>,
    pub cp_loss: Option<i32>,
    pub reasons: Vec<String>,
    pub best_san: Option<String>,
}

#[derive(Serialize)]
struct DemoEvidenceReport {
    engine_name: String,
    steps: Vec<DemoStepRecord>,
}

pub fn pick_guaranteed_blunder(pos: &shakmaty::Chess) -> Option<Move> {
    let legal = pos.legal_moves();
    let opp = !pos.turn();
    let board = pos.board();
    let occupied = board.occupied();

    for target_role in [Role::Queen, Role::Rook, Role::Bishop, Role::Knight] {
        for mv in &legal {
            if mv.role() == target_role
                && !mv.is_capture()
                && board
                    .attacks_to(mv.to(), opp, occupied)
                    .into_iter()
                    .any(|sq| board.piece_at(sq).is_some_and(|p| p.role == Role::Pawn))
            {
                return Some(mv.clone());
            }
        }
    }

    for mv in &legal {
        if mv.role() == Role::Queen && !board.attacks_to(mv.to(), opp, occupied).is_empty() {
            return Some(mv.clone());
        }
    }

    parse_uci_move(pos, "d1h5")
        .or_else(|| parse_uci_move(pos, "e1e2"))
        .or_else(|| legal.into_iter().next())
}

pub fn save_color_image(path: &Path, img: &egui::ColorImage) {
    let mut raw = Vec::with_capacity(img.pixels.len() * 4);
    for px in &img.pixels {
        raw.extend_from_slice(&px.to_array());
    }
    let _ = image::save_buffer(
        path,
        &raw,
        img.size[0] as u32,
        img.size[1] as u32,
        image::ColorType::Rgba8,
    );
}

pub fn snapshot_record(filename: &str, game: &GameState) -> DemoStepRecord {
    let fb = match &game.phase {
        TurnPhase::AwaitingDiscouragedDecision(fb) => Some(fb.as_ref()),
        _ => game.latest_feedback.as_ref(),
    };
    let phase_str = match &game.phase {
        TurnPhase::PlayerTurn => "PlayerTurn",
        TurnPhase::AnalyzingPlayerMove => "AnalyzingPlayerMove",
        TurnPhase::AwaitingDiscouragedDecision(_) => "AwaitingDiscouragedDecision",
        TurnPhase::AiThinking => "AiThinking",
        TurnPhase::GameOver(_) => "GameOver",
    };

    DemoStepRecord {
        screenshot: filename.to_owned(),
        phase: phase_str.to_owned(),
        fen: game.current_fen(),
        eval_white: game.eval_white.format_white_pov(),
        sandrone_mood: format!("{:?}", game.sandrone_mood),
        sandrone_text: game.sandrone_text.clone(),
        last_voiceline_id: game.last_voiceline_id.clone(),
        verdict: fb.map(|f| match f.verdict {
            VerdictKind::Encouraged => "Encouraged".to_owned(),
            VerdictKind::Discouraged => "Discouraged".to_owned(),
        }),
        tier: fb.map(|f| format!("{:?}", f.tier)),
        cp_loss: fb.map(|f| f.cp_loss),
        reasons: fb.map(|f| f.reasons.clone()).unwrap_or_default(),
        best_san: fb.and_then(|f| f.best_san.clone()),
    }
}

pub fn write_evidence_report(out_dir: &Path, game: &GameState, records: &[DemoStepRecord]) {
    let report = DemoEvidenceReport {
        engine_name: game.engine_name.clone(),
        steps: records.to_vec(),
    };
    if let Ok(json) = serde_json::to_string_pretty(&report) {
        let _ = std::fs::write(out_dir.join("evidence_report.json"), json);
    }
}
