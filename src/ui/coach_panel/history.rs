use crate::audio::VoicePlayer;
use crate::coach::VerdictKind;
use crate::game::{EngineWorker, GameState, MoveHistoryItem, TurnPhase};
use crate::ui::board::BoardUiState;
use crate::ui::theme::{
    BG_PANEL, BG_PANEL_ALT, BORDER_SUBTLE, DISCOURAGED_RED, ENCOURAGED_GREEN, TEXT_MUTED,
    TEXT_PRIMARY,
};
use eframe::egui::{self, CornerRadius, RichText, Stroke, Vec2};

/// Render scrollable SAN move history with tucked Hint/Undo tools.
pub(super) fn draw_history_card(
    ui: &mut egui::Ui,
    game: &mut GameState,
    worker: &EngineWorker,
    audio: &mut VoicePlayer,
    board_ui: &mut BoardUiState,
) {
    egui::Frame::group(ui.style())
        .fill(BG_PANEL)
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(10.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new("對局紀錄").strong().color(TEXT_PRIMARY));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let can_undo = game.snapshots.len() > 1
                        && !matches!(
                            game.phase,
                            TurnPhase::AnalyzingPlayerMove | TurnPhase::AiThinking
                        );
                    if ui
                        .add_enabled(can_undo, egui::Button::new(RichText::new("↩ 悔棋").size(12.0)))
                        .clicked()
                    {
                        board_ui.clear();
                        game.undo_last_turn(worker);
                    }
                    let can_hint = game.is_player_turn_interactive();
                    if ui
                        .add_enabled(can_hint, egui::Button::new(RichText::new("💡 提示").size(12.0)))
                        .clicked()
                    {
                        game.request_hint(worker, audio);
                    }
                });
            });

            if let Some((_uci, san, pv)) = &game.active_hint {
                ui.add_space(4.0);
                let line = if pv.is_empty() { san.clone() } else { pv.join(" ") };
                ui.label(
                    RichText::new(format!("💡 建議著法：{san}"))
                        .size(12.0)
                        .color(ENCOURAGED_GREEN),
                )
                .on_hover_text(format!("參考主變：{line}"));
            }

            ui.separator();

            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .max_height(ui.available_height().max(110.0))
                .show(ui, |ui| {
                    if game.moves.is_empty() {
                        ui.label(
                            RichText::new("尚未落子。拖曳或點擊棋子即可開始。")
                                .size(12.5)
                                .color(TEXT_MUTED),
                        );
                        return;
                    }
                    let mut idx = 0;
                    let mut move_num = 1;
                    while idx < game.moves.len() {
                        let white_mv = &game.moves[idx];
                        let black_mv = game.moves.get(idx + 1);
                        let row_bg = if move_num % 2 == 0 {
                            BG_PANEL_ALT
                        } else {
                            BG_PANEL
                        };
                        egui::Frame::new()
                            .fill(row_bg)
                            .corner_radius(CornerRadius::same(4))
                            .inner_margin(egui::Margin::symmetric(6, 3))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(format!("{move_num:>2}."))
                                            .monospace()
                                            .color(TEXT_MUTED),
                                    );
                                    draw_history_move_chip(ui, white_mv);
                                    ui.add_space(12.0);
                                    if let Some(bm) = black_mv {
                                        draw_history_move_chip(ui, bm);
                                    }
                                });
                            });
                        idx += 2;
                        move_num += 1;
                    }
                });
        });
}

fn draw_history_move_chip(ui: &mut egui::Ui, mv: &MoveHistoryItem) {
    ui.horizontal(|ui| {
        ui.set_min_width(92.0);
        if let Some(verdict) = mv.verdict {
            let dot_color = match verdict {
                VerdictKind::Encouraged => ENCOURAGED_GREEN,
                VerdictKind::Discouraged => DISCOURAGED_RED,
            };
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(8.0), egui::Sense::hover());
            ui.painter().circle_filled(rect.center(), 3.8, dot_color);
        }
        ui.label(RichText::new(&mv.san).monospace().color(TEXT_PRIMARY));
    });
}
