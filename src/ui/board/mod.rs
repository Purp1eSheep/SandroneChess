//! Interactive 8x8 chessboard widget: geometry, rendering, animations, overlays, input, and promotion picker.

mod animation;
mod geometry;
mod input;
mod overlays;
mod promotion;
mod render;

pub use animation::BoardAnimState;
pub use geometry::square_rect;

use crate::game::GameState;
use crate::ui::assets::UiAssets;
use eframe::egui::{self, Sense, Vec2};
use shakmaty::{Move, Square};

/// Transient mouse/selection/animation state for the interactive chessboard.
#[derive(Default)]
pub struct BoardUiState {
    pub selected: Option<Square>,
    pub dragging_from: Option<Square>,
    pub pending_promotion: Option<(Square, Square)>,
    pub last_move_was_drag: bool,
    pub anim: BoardAnimState,
}

impl BoardUiState {
    pub fn clear(&mut self) {
        self.selected = None;
        self.dragging_from = None;
        self.pending_promotion = None;
        self.last_move_was_drag = false;
    }

    pub fn take_last_move_was_drag(&mut self) -> bool {
        let was_drag = self.last_move_was_drag;
        self.last_move_was_drag = false;
        was_drag
    }

    pub fn is_animating(&self) -> bool {
        self.anim.is_animating()
    }
}

/// Render the 8x8 chessboard, pieces, legal indicators, animations, arrows, and promotion picker.
/// Returns `Some(Move)` when the user completes a legal move.
pub fn draw_board(
    ui: &mut egui::Ui,
    game: &GameState,
    assets: &UiAssets,
    board_ui: &mut BoardUiState,
    board_size: f32,
) -> Option<Move> {
    board_ui.anim.sync(game);

    let interactive = game.is_player_turn_interactive() && board_ui.pending_promotion.is_none();
    let (board_rect, response) =
        ui.allocate_exact_size(Vec2::splat(board_size), Sense::click_and_drag());
    let sq_size = board_size / 8.0;
    let painter = ui.painter_at(board_rect);

    render::draw_squares_and_coords(ui, &painter, board_rect, game, board_ui, sq_size);
    if interactive {
        render::draw_legal_indicators(&painter, board_rect, game, board_ui, sq_size);
    }
    render::draw_pieces(&painter, board_rect, game, assets, board_ui, sq_size);
    overlays::draw_arrows_and_border(&painter, board_rect, game, board_ui);
    overlays::draw_dragged_piece(ui, game, assets, board_ui, sq_size);

    let mut chosen_move = if interactive {
        input::handle_pointer_input(ui, board_rect, &response, game, board_ui)
    } else {
        if board_ui.pending_promotion.is_none() {
            board_ui.selected = None;
            board_ui.dragging_from = None;
        }
        None
    };

    if let Some(promo_mv) =
        promotion::draw_promotion_picker(ui, board_rect, game, assets, board_ui, sq_size)
    {
        chosen_move = Some(promo_mv);
    }
    chosen_move
}
