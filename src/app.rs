use crate::demo::DemoRunner;
use eframe::egui;
use sandrone_chess::audio::{SfxKind, VoicePlayer};
use sandrone_chess::engine::Difficulty;
use sandrone_chess::game::{EngineWorker, ExplainState, ExplainWorker, GameState, PlayMode, TurnPhase};
use sandrone_chess::ui::assets::{UiAssets, install_cjk_fonts};
use sandrone_chess::ui::board::{BoardUiState, draw_board};
use sandrone_chess::ui::coach_panel::{CoachPanelCtx, CoachPanelState, draw_coach_panel};
use sandrone_chess::ui::eval_bar::draw_eval_bar;
use sandrone_chess::ui::theme::apply_chesscom_visuals;
use shakmaty::{Color, Position};
use std::path::PathBuf;
use std::time::Duration;

/// Main `eframe` application state and layout shell.
pub struct SandroneChessApp {
    assets: UiAssets,
    worker: EngineWorker,
    explain_worker: ExplainWorker,
    audio: VoicePlayer,
    game: GameState,
    board_ui: BoardUiState,
    panel_state: CoachPanelState,
    demo: Option<DemoRunner>,
}

impl SandroneChessApp {
    pub fn new(cc: &eframe::CreationContext<'_>, demo_dir: Option<PathBuf>) -> Self {
        install_cjk_fonts(&cc.egui_ctx);
        apply_chesscom_visuals(&cc.egui_ctx);
        let assets = UiAssets::load(&cc.egui_ctx);
        let worker = EngineWorker::new();
        let explain_worker = ExplainWorker::new();
        let mut audio = VoicePlayer::new(demo_dir.is_some());
        let game = GameState::new(PlayMode::VsAi(Color::White), Difficulty::Casual);
        if demo_dir.is_none() {
            audio.play_sfx(SfxKind::GameStart);
            audio.play("greeting");
        }
        let demo = demo_dir.map(DemoRunner::new);

        Self {
            assets,
            worker,
            explain_worker,
            audio,
            game,
            board_ui: BoardUiState::default(),
            panel_state: CoachPanelState::default(),
            demo,
        }
    }
}

impl eframe::App for SandroneChessApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let engine_changed = self.game.poll_engine(&self.worker, &mut self.audio);
        let explain_changed = self.game.poll_explain(&self.explain_worker, &mut self.audio);
        self.game.flush_sfx(&self.audio);

        if let Some(demo) = &mut self.demo {
            demo.tick(
                ctx,
                &mut self.game,
                &self.worker,
                &mut self.audio,
                &mut self.board_ui,
            );
            ctx.request_repaint_after(Duration::from_millis(32));
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::central_panel(&ctx.style()).inner_margin(16.0))
            .show(ctx, |ui| {
                let avail = ui.available_size();
                let panel_width = 416.0f32.min((avail.x * 0.40).max(340.0));
                let eval_w = 34.0;
                let spacing = 14.0;
                let max_board_w = (avail.x - panel_width - eval_w - spacing * 2.0).max(320.0);
                let max_board_h = avail.y.max(320.0);
                let board_size = max_board_w.min(max_board_h).floor();

                ui.horizontal_top(|ui| {
                    draw_eval_bar(ui, self.game.eval_white, self.game.board_flipped, board_size);
                    ui.add_space(8.0);
                    if let Some(mv) = draw_board(
                        ui,
                        &self.game,
                        &self.assets,
                        &mut self.board_ui,
                        board_size,
                    ) {
                        let was_drag = self.board_ui.take_last_move_was_drag();
                        let _ = self
                            .game
                            .submit_player_move_with_drag(mv, &self.worker, was_drag);
                        self.game.flush_sfx(&self.audio);
                    }
                    ui.add_space(12.0);
                    ui.allocate_ui_with_layout(
                        egui::Vec2::new(panel_width, avail.y),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            draw_coach_panel(
                                ui,
                                CoachPanelCtx {
                                    game: &mut self.game,
                                    worker: &self.worker,
                                    explain_worker: &self.explain_worker,
                                    audio: &mut self.audio,
                                    assets: &self.assets,
                                    board_ui: &mut self.board_ui,
                                    panel_state: &mut self.panel_state,
                                },
                            );
                        },
                    );
                });
            });

        let needs_fast_repaint = engine_changed
            || explain_changed
            || self.board_ui.is_animating()
            || self.game.pos.is_check()
            || self.audio.is_speaking();
        let needs_bg_poll = matches!(
            self.game.phase,
            TurnPhase::AnalyzingPlayerMove | TurnPhase::AiThinking
        ) || matches!(
            self.game.explain_state,
            ExplainState::ThinkingText { .. } | ExplainState::SynthesizingVoice { .. }
        );

        if needs_fast_repaint {
            ctx.request_repaint();
        } else if needs_bg_poll {
            ctx.request_repaint_after(Duration::from_millis(45));
        }
    }
}
