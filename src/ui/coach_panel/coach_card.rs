use super::verdict_view::draw_verdict_and_actions;
use crate::audio::VoicePlayer;
use crate::game::{EngineWorker, ExplainState, ExplainWorker, GameState, TurnPhase};
use crate::ui::assets::UiAssets;
use crate::ui::board::BoardUiState;
use crate::ui::theme::{
    BG_PANEL, BG_PANEL_ALT, BORDER_SUBTLE, DISCOURAGED_RED, SANDRONE_GOLD, TEXT_MUTED,
    TEXT_PRIMARY,
};
use eframe::egui::{self, Color32, CornerRadius, RichText, Stroke, Vec2};

/// Unified hero card: Sandrone portrait + dialogue bubble + move verdict + contextual actions.
pub(super) fn draw_coach_card(
    ui: &mut egui::Ui,
    game: &mut GameState,
    worker: &EngineWorker,
    explain_worker: &ExplainWorker,
    audio: &mut VoicePlayer,
    assets: &UiAssets,
    board_ui: &mut BoardUiState,
) {
    egui::Frame::group(ui.style())
        .fill(BG_PANEL)
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(12.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            draw_persona_header(ui, game, audio, assets);
            ui.add_space(8.0);
            draw_dialogue_bubble(ui, game);
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(6.0);
            draw_verdict_and_actions(ui, game, worker, explain_worker, audio, board_ui);

            if let Some(err) = &game.status_error {
                ui.add_space(4.0);
                ui.label(RichText::new(err).size(11.5).color(DISCOURAGED_RED));
            }
        });
}

fn draw_persona_header(
    ui: &mut egui::Ui,
    game: &GameState,
    audio: &mut VoicePlayer,
    assets: &UiAssets,
) {
    let is_thinking = matches!(
        game.explain_state,
        ExplainState::ThinkingText { .. } | ExplainState::SynthesizingVoice { .. }
    ) || matches!(game.phase, TurnPhase::AnalyzingPlayerMove);
    let is_active = audio.is_speaking() || is_thinking;
    let pulse = if is_active {
        let t = ui.ctx().input(|i| i.time) as f32;
        0.5 + 0.5 * (t * 6.0).sin()
    } else {
        0.0
    };

    ui.horizontal(|ui| {
        let portrait = assets.portrait(game.sandrone_mood);
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(74.0), egui::Sense::hover());
        ui.painter().image(
            portrait.id(),
            rect,
            egui::Rect::from_min_max(egui::Pos2::ZERO, egui::Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
        if is_active {
            let glow_alpha = (90.0 + pulse * 145.0) as u8;
            ui.painter().rect_stroke(
                rect.expand(2.5),
                CornerRadius::same(10),
                Stroke::new(
                    2.0_f32,
                    Color32::from_rgba_unmultiplied(0xE0, 0xB8, 0x65, glow_alpha),
                ),
                egui::StrokeKind::Outside,
            );
        }
        ui.painter().rect_stroke(
            rect,
            CornerRadius::same(8),
            Stroke::new(1.5_f32, SANDRONE_GOLD),
            egui::StrokeKind::Inside,
        );

        ui.add_space(10.0);
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("桑多涅")
                        .size(16.5)
                        .strong()
                        .color(SANDRONE_GOLD),
                );
                let chip = match &game.explain_state {
                    ExplainState::ThinkingText { .. } => "思考解說中…",
                    ExplainState::SynthesizingVoice { .. } => "語音合成中…",
                    _ if audio.is_speaking() => "說話中",
                    _ => "西洋棋指導官",
                };
                ui.label(RichText::new(format!("· {chip}")).size(11.5).color(TEXT_MUTED));
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let mute_lbl = if audio.is_muted() { "🔇 靜音" } else { "🔊 語音" };
                if ui.button(RichText::new(mute_lbl).size(12.0)).clicked() {
                    audio.set_muted(!audio.is_muted());
                }
                if ui.button(RichText::new("↻ 重聽").size(12.0)).clicked() {
                    audio.replay_last();
                }
            });
        });
    });
}

fn draw_dialogue_bubble(ui: &mut egui::Ui, game: &GameState) {
    egui::Frame::new()
        .fill(BG_PANEL_ALT)
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(10.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(format!("「{}」", game.sandrone_text))
                    .size(13.5)
                    .color(TEXT_PRIMARY),
            );
            match &game.explain_state {
                ExplainState::ThinkingText { .. } => {
                    let phase = ((ui.ctx().input(|i| i.time) * 2.5) as usize) % 3;
                    let dots = match phase {
                        0 => ".",
                        1 => "..",
                        _ => "...",
                    };
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(
                            RichText::new(format!("桑多涅正在組織更詳細的解析{dots}"))
                                .size(11.5)
                                .color(SANDRONE_GOLD),
                        );
                    });
                }
                ExplainState::SynthesizingVoice { .. } => {
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(
                            RichText::new("正在合成桑多涅語音…")
                                .size(11.5)
                                .color(SANDRONE_GOLD),
                        );
                    });
                }
                ExplainState::Error(err) => {
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(format!("詳細解說不可用：{err}"))
                            .size(11.0)
                            .color(DISCOURAGED_RED),
                    );
                }
                ExplainState::Idle | ExplainState::Ready { .. } => {}
            }
        });
}
