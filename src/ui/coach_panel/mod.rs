//! Right-hand Sandrone coaching panel: streamlined 3-zone layout (top bar, hero coach card, move history).

mod coach_card;
mod history;
mod top_bar;
mod verdict_view;

use crate::audio::VoicePlayer;
use crate::game::{EngineWorker, ExplainWorker, GameState};
use crate::ui::assets::UiAssets;
use crate::ui::board::BoardUiState;
use eframe::egui;

/// Persistent UI text inputs/toggles in the coach side panel.
#[derive(Default)]
pub struct CoachPanelState {
    pub show_settings: bool,
    pub fen_input: String,
    pub fen_feedback: Option<String>,
}

/// Render context passed to the right-hand coaching panel.
pub struct CoachPanelCtx<'a> {
    pub game: &'a mut GameState,
    pub worker: &'a EngineWorker,
    pub explain_worker: &'a ExplainWorker,
    pub audio: &'a mut VoicePlayer,
    pub assets: &'a UiAssets,
    pub board_ui: &'a mut BoardUiState,
    pub panel_state: &'a mut CoachPanelState,
}

/// Render Sandrone's streamlined 3-zone coaching panel.
pub fn draw_coach_panel(ui: &mut egui::Ui, ctx: CoachPanelCtx<'_>) {
    top_bar::draw_top_bar(
        ui,
        ctx.game,
        ctx.worker,
        ctx.audio,
        ctx.board_ui,
        ctx.panel_state,
    );
    ui.add_space(10.0);
    coach_card::draw_coach_card(
        ui,
        ctx.game,
        ctx.worker,
        ctx.explain_worker,
        ctx.audio,
        ctx.assets,
        ctx.board_ui,
    );
    ui.add_space(10.0);
    history::draw_history_card(ui, ctx.game, ctx.worker, ctx.audio, ctx.board_ui);
}
