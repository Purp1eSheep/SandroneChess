use super::BoardUiState;
use super::geometry::pos_to_square;
use crate::game::GameState;
use eframe::egui::{self, Rect};
use shakmaty::uci::UciMove;
use shakmaty::{CastlingMode, Move, Position, Square};

enum MoveResolution {
    Resolved(Move),
    PendingPromotion,
    Invalid,
}

pub(super) fn handle_pointer_input(
    ui: &egui::Ui,
    board_rect: Rect,
    response: &egui::Response,
    game: &GameState,
    board_ui: &mut BoardUiState,
) -> Option<Move> {
    let flipped = game.board_flipped;
    if response.drag_started()
        && let Some(pos) = response.interact_pointer_pos()
        && let Some(sq) = pos_to_square(board_rect, pos, flipped)
        && is_own_movable_square(game, sq)
    {
        board_ui.dragging_from = Some(sq);
        board_ui.selected = Some(sq);
    }

    if response.drag_stopped() {
        if let Some(from) = board_ui.dragging_from.take()
            && let Some(pos) = ui.ctx().pointer_latest_pos()
            && let Some(to) = pos_to_square(board_rect, pos, flipped)
            && from != to
        {
            match try_resolve_move(game, board_ui, from, to) {
                MoveResolution::Resolved(mv) => {
                    board_ui.selected = None;
                    board_ui.last_move_was_drag = true;
                    return Some(mv);
                }
                MoveResolution::PendingPromotion => {
                    board_ui.last_move_was_drag = false;
                    return None;
                }
                MoveResolution::Invalid => {}
            }
        }
    } else if response.clicked()
        && let Some(pos) = response.interact_pointer_pos()
        && let Some(clicked_sq) = pos_to_square(board_rect, pos, flipped)
    {
        if let Some(selected_sq) = board_ui.selected {
            if selected_sq == clicked_sq {
                board_ui.selected = None;
            } else {
                match try_resolve_move(game, board_ui, selected_sq, clicked_sq) {
                    MoveResolution::Resolved(mv) => {
                        board_ui.selected = None;
                        board_ui.last_move_was_drag = false;
                        return Some(mv);
                    }
                    MoveResolution::PendingPromotion => {
                        board_ui.last_move_was_drag = false;
                        return None;
                    }
                    MoveResolution::Invalid => {
                        if is_own_movable_square(game, clicked_sq) {
                            board_ui.selected = Some(clicked_sq);
                        } else {
                            board_ui.selected = None;
                        }
                    }
                }
            }
        } else if is_own_movable_square(game, clicked_sq) {
            board_ui.selected = Some(clicked_sq);
        }
    }
    None
}

pub(super) fn move_visual_to(mv: &Move) -> Square {
    match mv.to_uci(CastlingMode::Standard) {
        UciMove::Normal { to, .. } => to,
        _ => mv.to(),
    }
}

fn is_own_movable_square(game: &GameState, sq: Square) -> bool {
    let Some(piece) = game.pos.board().piece_at(sq) else {
        return false;
    };
    if piece.color != game.pos.turn() {
        return false;
    }
    game.pos.legal_moves().iter().any(|m| m.from() == Some(sq))
}

fn try_resolve_move(
    game: &GameState,
    board_ui: &mut BoardUiState,
    from: Square,
    to: Square,
) -> MoveResolution {
    let matching: Vec<Move> = game
        .pos
        .legal_moves()
        .into_iter()
        .filter(|m| m.from() == Some(from) && (move_visual_to(m) == to || m.to() == to))
        .collect();

    if matching.is_empty() {
        return MoveResolution::Invalid;
    }
    if matching.iter().any(|m| m.promotion().is_some()) {
        board_ui.pending_promotion = Some((from, matching[0].to()));
        return MoveResolution::PendingPromotion;
    }
    match matching.into_iter().next() {
        Some(mv) => MoveResolution::Resolved(mv),
        None => MoveResolution::Invalid,
    }
}
