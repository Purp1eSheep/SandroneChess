use super::BoardUiState;
use super::geometry::{pos_to_square, square_rect};
use super::input::move_visual_to;
use crate::game::GameState;
use crate::ui::assets::UiAssets;
use crate::ui::theme::{
    BOARD_DARK, BOARD_LAST_MOVE_DARK, BOARD_LAST_MOVE_LIGHT, BOARD_LIGHT, BOARD_SELECTED,
};
use eframe::egui::{self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Stroke, Vec2};
use shakmaty::{File, Piece, Position, Rank, Square};

pub(super) fn draw_squares_and_coords(
    ui: &egui::Ui,
    painter: &egui::Painter,
    board_rect: Rect,
    game: &GameState,
    board_ui: &BoardUiState,
    sq_size: f32,
) {
    let flipped = game.board_flipped;
    let last_move = game.last_move_squares();
    let check_sq = if game.pos.is_check() {
        game.pos.board().king_of(game.pos.turn())
    } else {
        None
    };
    let check_pulse = if check_sq.is_some() {
        let t = ui.ctx().input(|i| i.time) as f32;
        0.5 + 0.5 * (t * 5.0).sin()
    } else {
        0.0
    };
    let drag_hover_sq = if board_ui.dragging_from.is_some() {
        ui.ctx()
            .pointer_latest_pos()
            .and_then(|p| pos_to_square(board_rect, p, flipped))
    } else {
        None
    };

    for rank_idx in 0..8 {
        for file_idx in 0..8 {
            let sq = Square::from_coords(File::new(file_idx as u32), Rank::new(rank_idx as u32));
            let rect = square_rect(board_rect, sq, flipped);
            let is_light = (file_idx + rank_idx) % 2 == 1;
            let is_last = last_move.is_some_and(|(from, to)| from == sq || to == sq);
            let bg = match (is_light, is_last) {
                (true, false) => BOARD_LIGHT,
                (false, false) => BOARD_DARK,
                (true, true) => BOARD_LAST_MOVE_LIGHT,
                (false, true) => BOARD_LAST_MOVE_DARK,
            };
            painter.rect_filled(rect, CornerRadius::ZERO, bg);
            if Some(sq) == check_sq {
                let alpha = (135.0 + check_pulse * 85.0) as u8;
                painter.rect_filled(
                    rect,
                    CornerRadius::ZERO,
                    Color32::from_rgba_unmultiplied(0xD8, 0x3A, 0x3A, alpha),
                );
            }
            if board_ui.selected == Some(sq) || board_ui.dragging_from == Some(sq) {
                painter.rect_filled(rect, CornerRadius::ZERO, BOARD_SELECTED);
            }
            if drag_hover_sq == Some(sq) {
                painter.rect_stroke(
                    rect.shrink(1.5),
                    CornerRadius::ZERO,
                    Stroke::new(2.5_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 165)),
                    egui::StrokeKind::Inside,
                );
            }

            let visual_col = if flipped { 7 - file_idx } else { file_idx };
            let visual_row = if flipped { rank_idx } else { 7 - rank_idx };
            let label_color = if is_light { BOARD_DARK } else { BOARD_LIGHT };
            if visual_col == 0 {
                let rank_char = (b'1' + rank_idx as u8) as char;
                painter.text(
                    rect.left_top() + Vec2::new(3.5, 2.5),
                    Align2::LEFT_TOP,
                    rank_char,
                    FontId::proportional((sq_size * 0.20).clamp(10.0, 15.0)),
                    label_color,
                );
            }
            if visual_row == 7 {
                let file_char = (b'a' + file_idx as u8) as char;
                painter.text(
                    rect.right_bottom() - Vec2::new(3.5, 2.5),
                    Align2::RIGHT_BOTTOM,
                    file_char,
                    FontId::proportional((sq_size * 0.20).clamp(10.0, 15.0)),
                    label_color,
                );
            }
        }
    }
}

pub(super) fn draw_legal_indicators(
    painter: &egui::Painter,
    board_rect: Rect,
    game: &GameState,
    board_ui: &BoardUiState,
    sq_size: f32,
) {
    let active_sq = board_ui.dragging_from.or(board_ui.selected);
    let Some(src) = active_sq else { return };
    for mv in game.pos.legal_moves().into_iter().filter(|m| m.from() == Some(src)) {
        let dst = move_visual_to(&mv);
        let rect = square_rect(board_rect, dst, game.board_flipped);
        let is_capture = mv.is_capture() || game.pos.board().piece_at(dst).is_some();
        if is_capture {
            painter.circle_stroke(
                rect.center(),
                sq_size * 0.42,
                Stroke::new((sq_size * 0.08).max(3.0), Color32::from_rgba_unmultiplied(0, 0, 0, 56)),
            );
        } else {
            painter.circle_filled(
                rect.center(),
                sq_size * 0.16,
                Color32::from_rgba_unmultiplied(0, 0, 0, 56),
            );
        }
    }
}

pub(super) fn draw_pieces(
    painter: &egui::Painter,
    board_rect: Rect,
    game: &GameState,
    assets: &UiAssets,
    board_ui: &BoardUiState,
    sq_size: f32,
) {
    let pad = sq_size * 0.07;
    let slide_t = board_ui.anim.slide_eased();
    let active_anim = if slide_t.is_some() {
        board_ui.anim.active_move.as_ref()
    } else {
        None
    };

    for (sq, piece) in game.pos.board().iter() {
        if board_ui.dragging_from == Some(sq) {
            continue;
        }
        if let Some(anim) = active_anim {
            if sq == anim.to {
                continue;
            }
            if let Some((_, rook_to, _)) = anim.rook_move
                && sq == rook_to
            {
                continue;
            }
        }
        let rect = square_rect(board_rect, sq, game.board_flipped).shrink(pad);
        paint_piece_tex(painter, assets, piece, rect);
    }

    if let Some((cap_sq, p)) = board_ui.anim.capture_pulse_progress() {
        let center = square_rect(board_rect, cap_sq, game.board_flipped).center();
        let radius = sq_size * (0.26 + p * 0.24);
        let alpha = ((1.0 - p) * 180.0) as u8;
        painter.circle_stroke(
            center,
            radius,
            Stroke::new(3.0_f32, Color32::from_rgba_unmultiplied(235, 195, 90, alpha)),
        );
    }

    if let (Some(anim), Some(t)) = (active_anim, slide_t) {
        if let Some((r_from, r_to, r_piece)) = anim.rook_move {
            let r_rect = lerp_rect(
                square_rect(board_rect, r_from, game.board_flipped).shrink(pad),
                square_rect(board_rect, r_to, game.board_flipped).shrink(pad),
                t,
            );
            paint_piece_tex(painter, assets, r_piece, r_rect);
        }
        let p_rect = lerp_rect(
            square_rect(board_rect, anim.from, game.board_flipped).shrink(pad),
            square_rect(board_rect, anim.to, game.board_flipped).shrink(pad),
            t,
        );
        paint_piece_tex(painter, assets, anim.piece, p_rect);
    }
}

fn paint_piece_tex(painter: &egui::Painter, assets: &UiAssets, piece: Piece, rect: Rect) {
    if let Some(tex) = assets.piece_texture(piece) {
        painter.image(
            tex.id(),
            rect,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
    }
}

fn lerp_rect(a: Rect, b: Rect, t: f32) -> Rect {
    let min = Pos2::new(
        a.min.x + (b.min.x - a.min.x) * t,
        a.min.y + (b.min.y - a.min.y) * t,
    );
    Rect::from_min_size(min, a.size())
}
