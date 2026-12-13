use crate::engine::Score;
use crate::ui::theme::{BORDER_SUBTLE, TEXT_PRIMARY};
use eframe::egui::{self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, Vec2};

/// Draw a vertical Stockfish evaluation bar next to the chessboard.
pub fn draw_eval_bar(ui: &mut egui::Ui, eval_white: Score, flipped: bool, height: f32) {
    let width = 30.0;
    let (rect, _resp) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let painter = ui.painter_at(rect);

    let target_white_frac = eval_white.white_bar_fraction();
    let anim_white_frac = ui
        .ctx()
        .animate_value_with_time(ui.id().with("eval_bar_anim"), target_white_frac, 0.22);

    let white_color = Color32::from_rgb(0xEE, 0xEE, 0xEA);
    let black_color = Color32::from_rgb(0x3B, 0x39, 0x36);

    // Background rounded frame
    painter.rect_filled(rect, CornerRadius::same(4), black_color);

    // Fill White portion from bottom (normal) or from top (flipped)
    let white_h = (rect.height() * anim_white_frac).clamp(0.0, rect.height());
    let white_rect = if !flipped {
        Rect::from_min_max(Pos2::new(rect.left(), rect.bottom() - white_h), rect.max)
    } else {
        Rect::from_min_max(rect.min, Pos2::new(rect.right(), rect.top() + white_h))
    };
    painter.rect_filled(white_rect, CornerRadius::same(3), white_color);
    painter.rect_stroke(
        rect,
        CornerRadius::same(4),
        Stroke::new(1.0_f32, BORDER_SUBTLE),
        egui::StrokeKind::Inside,
    );

    // Score text at the winning side's end
    let text = eval_white.format_white_pov();
    let white_winning = target_white_frac >= 0.5;
    let (pos, align, text_color) = match (white_winning, flipped) {
        (true, false) => (
            Pos2::new(rect.center().x, rect.bottom() - 8.0),
            Align2::CENTER_BOTTOM,
            Color32::from_rgb(0x24, 0x24, 0x24),
        ),
        (true, true) => (
            Pos2::new(rect.center().x, rect.top() + 8.0),
            Align2::CENTER_TOP,
            Color32::from_rgb(0x24, 0x24, 0x24),
        ),
        (false, false) => (
            Pos2::new(rect.center().x, rect.top() + 8.0),
            Align2::CENTER_TOP,
            TEXT_PRIMARY,
        ),
        (false, true) => (
            Pos2::new(rect.center().x, rect.bottom() - 8.0),
            Align2::CENTER_BOTTOM,
            TEXT_PRIMARY,
        ),
    };

    painter.text(pos, align, text, FontId::proportional(10.5), text_color);
}
