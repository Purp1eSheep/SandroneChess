use super::CoachPanelState;
use crate::audio::VoicePlayer;
use crate::engine::Difficulty;
use crate::game::{EngineWorker, GameState, PlayMode, TurnPhase};
use crate::ui::board::BoardUiState;
use crate::ui::theme::{
    BG_PANEL, BORDER_SUBTLE, CTA_GREEN, DISCOURAGED_RED, ENCOURAGED_GREEN, SANDRONE_GOLD,
    TEXT_MUTED, TEXT_PRIMARY,
};
use eframe::egui::{self, Color32, CornerRadius, RichText, Stroke, Vec2};
use shakmaty::{Color, Position};

/// Render the slim top status strip and optional collapsible settings drawer.
pub(super) fn draw_top_bar(
    ui: &mut egui::Ui,
    game: &mut GameState,
    worker: &EngineWorker,
    audio: &mut VoicePlayer,
    board_ui: &mut BoardUiState,
    panel_state: &mut CoachPanelState,
) {
    ui.horizontal(|ui| {
        let (dot_color, status_text) = match &game.phase {
            TurnPhase::AnalyzingPlayerMove => (SANDRONE_GOLD, "解析走法中…"),
            TurnPhase::AiThinking => (SANDRONE_GOLD, "對手思考中…"),
            TurnPhase::AwaitingDiscouragedDecision(_) => (DISCOURAGED_RED, "等待決定"),
            TurnPhase::GameOver(_) => (TEXT_MUTED, "對局結束"),
            TurnPhase::PlayerTurn => match game.pos.turn() {
                Color::White => (Color32::from_rgb(0xEE, 0xEE, 0xEA), "輪到白方"),
                Color::Black => (ENCOURAGED_GREEN, "輪到黑方"),
            },
        };
        let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(10.0), egui::Sense::hover());
        ui.painter().circle_filled(dot_rect.center(), 4.5, dot_color);
        ui.label(RichText::new(status_text).size(13.0).strong().color(TEXT_PRIMARY));

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let new_btn =
                egui::Button::new(RichText::new("新局").size(12.5).color(Color32::WHITE).strong())
                    .fill(CTA_GREEN);
            if ui.add(new_btn).clicked() {
                board_ui.clear();
                game.new_game(game.play_mode, game.difficulty, worker, audio);
            }
            if ui.button(RichText::new("翻轉").size(12.5)).clicked() {
                game.board_flipped = !game.board_flipped;
            }
            let gear = if panel_state.show_settings { "⚙ 收合" } else { "⚙ 設定" };
            if ui.selectable_label(panel_state.show_settings, gear).clicked() {
                panel_state.show_settings = !panel_state.show_settings;
                if panel_state.show_settings && panel_state.fen_input.is_empty() {
                    panel_state.fen_input = game.current_fen();
                }
            }
        });
    });

    if !panel_state.show_settings {
        return;
    }

    ui.add_space(6.0);
    egui::Frame::group(ui.style())
        .fill(BG_PANEL)
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(10.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                let mode_label = match game.play_mode {
                    PlayMode::VsAi(Color::White) => "執白 vs AI",
                    PlayMode::VsAi(Color::Black) => "執黑 vs AI",
                    PlayMode::Sandbox => "雙人研究",
                };
                egui::ComboBox::from_id_salt("mode_combo")
                    .selected_text(mode_label)
                    .width(126.0)
                    .show_ui(ui, |ui| {
                        for (m, txt) in [
                            (PlayMode::VsAi(Color::White), "執白 vs AI"),
                            (PlayMode::VsAi(Color::Black), "執黑 vs AI"),
                            (PlayMode::Sandbox, "雙人研究"),
                        ] {
                            if ui.selectable_label(game.play_mode == m, txt).clicked()
                                && game.play_mode != m
                            {
                                board_ui.clear();
                                game.new_game(m, game.difficulty, worker, audio);
                            }
                        }
                    });

                egui::ComboBox::from_id_salt("diff_combo")
                    .selected_text(game.difficulty.label_zh())
                    .width(124.0)
                    .show_ui(ui, |ui| {
                        for d in Difficulty::ALL {
                            if ui.selectable_label(game.difficulty == d, d.label_zh()).clicked() {
                                game.difficulty = d;
                            }
                        }
                    });

                ui.label(
                    RichText::new(&game.engine_name)
                        .size(11.5)
                        .color(TEXT_MUTED),
                );
            });

            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let sfx_lbl = if audio.is_sfx_enabled() { "音效：開" } else { "音效：關" };
                if ui.button(sfx_lbl).clicked() {
                    audio.set_sfx_enabled(!audio.is_sfx_enabled());
                }
                ui.label(RichText::new("音量").size(12.0).color(TEXT_MUTED));
                let mut vol = audio.volume();
                if ui
                    .add(egui::Slider::new(&mut vol, 0.0..=1.0).show_value(false))
                    .changed()
                {
                    audio.set_volume(vol);
                }
            });

            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui.button("複製 FEN").clicked() {
                    ui.ctx().copy_text(game.current_fen());
                    panel_state.fen_feedback = Some("已複製當前 FEN".to_owned());
                }
                ui.add(
                    egui::TextEdit::singleline(&mut panel_state.fen_input)
                        .desired_width((ui.available_width() - 62.0).max(120.0))
                        .hint_text("貼上 FEN 載入..."),
                );
                if ui.button("載入").clicked() {
                    match game.load_fen(&panel_state.fen_input, worker) {
                        Ok(()) => {
                            board_ui.clear();
                            panel_state.fen_feedback = Some("FEN 載入成功".to_owned());
                        }
                        Err(e) => panel_state.fen_feedback = Some(e),
                    }
                }
            });
            if let Some(msg) = &panel_state.fen_feedback {
                ui.label(RichText::new(msg).size(11.5).color(TEXT_MUTED));
            }
        });
}
