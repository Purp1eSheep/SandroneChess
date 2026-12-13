use super::BoardUiState;
use super::geometry::square_rect;
use crate::game::GameState;
use crate::ui::assets::UiAssets;
use crate::ui::theme::CTA_GREEN;
use eframe::egui::{self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, Vec2};
use shakmaty::{Move, Piece, Position, Role};

const PROMO_ROLES: [Role; 4] = [Role::Queen, Role::Knight, Role::Rook, Role::Bishop];

/// Render a Chess.com-style board-anchored vertical pawn promotion column picker.
pub(super) fn draw_promotion_picker(
    ui: &egui::Ui,
    board_rect: Rect,
    game: &GameState,
    assets: &UiAssets,
    board_ui: &mut BoardUiState,
    sq_size: f32,
) -> Option<Move> {
    let (from, to) = board_ui.pending_promotion?;
    let legal_promos: Vec<Move> = game
        .pos
        .legal_moves()
        .into_iter()
        .filter(|m| m.from() == Some(from) && m.to() == to && m.promotion().is_some())
        .collect();

    if legal_promos.is_empty() {
        board_ui.pending_promotion = None;
        board_ui.selected = None;
        return None;
    }

    if ui.ctx().input(|i| i.key_pressed(egui::Key::Escape)) {
        board_ui.pending_promotion = None;
        board_ui.selected = None;
        return None;
    }

    // Dim the chessboard underneath the promotion column so the choice is unmistakable.
    ui.painter_at(board_rect).rect_filled(
        board_rect,
        CornerRadius::ZERO,
        Color32::from_rgba_unmultiplied(0, 0, 0, 125),
    );

    let to_rect = square_rect(board_rect, to, game.board_flipped);
    let downward = (to_rect.top() - board_rect.top()) < board_rect.height() * 0.5;
    let cancel_h = 26.0;
    let total_h = sq_size * 4.0 + cancel_h;
    let origin_y = if downward {
        to_rect.top().min(board_rect.bottom() - total_h)
    } else {
        (to_rect.bottom() - total_h).max(board_rect.top())
    };
    let origin = Pos2::new(to_rect.left(), origin_y);
    let picker_rect = Rect::from_min_size(origin, Vec2::new(sq_size, total_h));

    let mut chosen_move = None;
    let mut cancelled = false;
    let turn = game.pos.turn();

    egui::Area::new(egui::Id::new("promotion_picker"))
        .order(egui::Order::Foreground)
        .fixed_pos(origin)
        .show(ui.ctx(), |ui| {
            egui::Frame::new()
                .fill(Color32::from_rgb(0xF3, 0xF1, 0xEB))
                .stroke(Stroke::new(1.5_f32, Color32::from_rgb(0x47, 0x44, 0x3F)))
                .corner_radius(CornerRadius::same(6))
                .shadow(egui::Shadow {
                    offset: [0, 4],
                    blur: 14,
                    spread: 1,
                    color: Color32::from_rgba_unmultiplied(0, 0, 0, 140),
                })
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing = Vec2::ZERO;
                    if !downward {
                        cancelled |= draw_cancel_strip(ui, sq_size, cancel_h);
                    }
                    let roles: Vec<Role> = if downward {
                        PROMO_ROLES.to_vec()
                    } else {
                        PROMO_ROLES.iter().copied().rev().collect()
                    };
                    for role in roles {
                        let (tile_rect, resp) =
                            ui.allocate_exact_size(Vec2::splat(sq_size), Sense::click());
                        if resp.hovered() {
                            ui.painter().rect_filled(
                                tile_rect,
                                CornerRadius::same(4),
                                Color32::from_rgb(0xDC, 0xE8, 0xC8),
                            );
                            ui.painter().rect_stroke(
                                tile_rect.shrink(1.0),
                                CornerRadius::same(4),
                                Stroke::new(1.5_f32, CTA_GREEN),
                                egui::StrokeKind::Inside,
                            );
                        }
                        let piece = Piece { color: turn, role };
                        if let Some(tex) = assets.piece_texture(piece) {
                            let img_rect = tile_rect.shrink(sq_size * 0.08);
                            ui.painter().image(
                                tex.id(),
                                img_rect,
                                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                                Color32::WHITE,
                            );
                        }
                        if resp.clicked() {
                            chosen_move = legal_promos
                                .iter()
                                .find(|m| m.promotion() == Some(role))
                                .cloned();
                        }
                    }
                    if downward {
                        cancelled |= draw_cancel_strip(ui, sq_size, cancel_h);
                    }
                });
        });

    let clicked_outside = ui.ctx().input(|i| {
        i.pointer.primary_clicked()
            && i.pointer
                .interact_pos()
                .is_some_and(|p| board_rect.contains(p) && !picker_rect.contains(p))
    });

    if chosen_move.is_some() || cancelled || clicked_outside {
        board_ui.pending_promotion = None;
        board_ui.selected = None;
    }

    chosen_move
}

fn draw_cancel_strip(ui: &mut egui::Ui, width: f32, height: f32) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    let bg = if resp.hovered() {
        Color32::from_rgb(0xE0, 0xD8, 0xCC)
    } else {
        Color32::from_rgb(0xE8, 0xE4, 0xDA)
    };
    ui.painter().rect_filled(rect, CornerRadius::same(4), bg);
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        "✕ 取消",
        FontId::proportional(11.5),
        Color32::from_rgb(0x45, 0x42, 0x3D),
    );
    resp.clicked()
}
