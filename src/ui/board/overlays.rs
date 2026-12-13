use super::BoardUiState;
use super::geometry::square_rect;
use crate::game::{GameState, TurnPhase, parse_uci_squares};
use crate::ui::assets::UiAssets;
use crate::ui::theme::{ARROW_GREEN, ARROW_RED, BORDER_SUBTLE};
use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, Shape, Stroke, Vec2};
use shakmaty::{Position, Square};

pub(super) fn draw_arrows_and_border(
    painter: &egui::Painter,
    board_rect: Rect,
    game: &GameState,
    board_ui: &BoardUiState,
) {
    let reveal = board_ui.anim.arrow_progress();
    match &game.phase {
        TurnPhase::AwaitingDiscouragedDecision(fb) => {
            if let Some((from, to)) = parse_uci_squares(&fb.played_uci) {
                draw_board_arrow(
                    painter,
                    board_rect,
                    from,
                    to,
                    game.board_flipped,
                    ARROW_RED,
                    reveal,
                );
            }
            if let Some(best_uci) = &fb.best_uci
                && best_uci != &fb.played_uci
                && let Some((from, to)) = parse_uci_squares(best_uci)
            {
                draw_board_arrow(
                    painter,
                    board_rect,
                    from,
                    to,
                    game.board_flipped,
                    ARROW_GREEN,
                    reveal,
                );
            }
        }
        _ => {
            if let Some((from, to)) = game.persisted_best_arrow {
                draw_board_arrow(
                    painter,
                    board_rect,
                    from,
                    to,
                    game.board_flipped,
                    ARROW_GREEN,
                    reveal,
                );
            }
        }
    }

    painter.rect_stroke(
        board_rect,
        CornerRadius::same(2),
        Stroke::new(1.5_f32, BORDER_SUBTLE),
        egui::StrokeKind::Outside,
    );
}

pub(super) fn draw_dragged_piece(
    ui: &egui::Ui,
    game: &GameState,
    assets: &UiAssets,
    board_ui: &BoardUiState,
    sq_size: f32,
) {
    if let Some(drag_sq) = board_ui.dragging_from
        && let Some(piece) = game.pos.board().piece_at(drag_sq)
        && let Some(pointer_pos) = ui.ctx().pointer_latest_pos()
        && let Some(tex) = assets.piece_texture(piece)
    {
        let drag_rect = Rect::from_center_size(pointer_pos, Vec2::splat(sq_size * 0.98));
        ui.ctx()
            .layer_painter(egui::LayerId::new(
                egui::Order::Tooltip,
                egui::Id::new("drag_piece"),
            ))
            .image(
                tex.id(),
                drag_rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
    }
}

fn draw_board_arrow(
    painter: &egui::Painter,
    board_rect: Rect,
    from: Square,
    to: Square,
    flipped: bool,
    color: Color32,
    reveal: f32,
) {
    if from == to || reveal <= 0.05 {
        return;
    }
    let start = square_rect(board_rect, from, flipped).center();
    let full_end = square_rect(board_rect, to, flipped).center();
    let end = Pos2::new(
        start.x + (full_end.x - start.x) * reveal,
        start.y + (full_end.y - start.y) * reveal,
    );
    let sq_size = board_rect.width() / 8.0;
    let dir = (end - start).normalized();
    let perp = Vec2::new(-dir.y, dir.x);

    let shaft_width = (sq_size * 0.16).max(6.0);
    let head_len = (sq_size * 0.34).max(14.0) * reveal.min(1.0);
    let head_half_w = (sq_size * 0.24).max(10.0) * reveal.min(1.0);
    let shaft_start = start + dir * (sq_size * 0.16 * reveal);
    let shaft_end = end - dir * (head_len * 0.72);
    if (shaft_end - shaft_start).dot(dir) > 0.0 {
        painter.line_segment([shaft_start, shaft_end], Stroke::new(shaft_width, color));
    }

    let tip = end - dir * (sq_size * 0.06 * reveal);
    let base_center = tip - dir * head_len;
    painter.add(Shape::convex_polygon(
        vec![
            tip,
            base_center + perp * head_half_w,
            base_center - perp * head_half_w,
        ],
        color,
        Stroke::NONE,
    ));
}
