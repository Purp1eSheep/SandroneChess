use eframe::egui::{self, Color32, CornerRadius, Stroke};

/// Chess.com-inspired warm dark charcoal & tournament green palette (matching user theme).
pub const BG_WINDOW: Color32 = Color32::from_rgb(0x26, 0x25, 0x22);
pub const BG_PANEL: Color32 = Color32::from_rgb(0x30, 0x2E, 0x2B);
pub const BG_PANEL_ALT: Color32 = Color32::from_rgb(0x2A, 0x28, 0x25);
pub const BG_CONTROL: Color32 = Color32::from_rgb(0x3D, 0x3B, 0x38);
pub const BG_CONTROL_HOVER: Color32 = Color32::from_rgb(0x4B, 0x48, 0x44);

pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(0x47, 0x44, 0x3F);

pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(0xEB, 0xEB, 0xEB);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(0xA7, 0xA6, 0xA2);

pub const BOARD_LIGHT: Color32 = Color32::from_rgb(0xEE, 0xEE, 0xD2);
pub const BOARD_DARK: Color32 = Color32::from_rgb(0x76, 0x96, 0x56);
pub const BOARD_LAST_MOVE_LIGHT: Color32 = Color32::from_rgb(0xF6, 0xF6, 0x69);
pub const BOARD_LAST_MOVE_DARK: Color32 = Color32::from_rgb(0xBA, 0xCA, 0x2B);
pub const BOARD_SELECTED: Color32 = Color32::from_rgba_premultiplied(245, 220, 90, 140);

pub const CTA_GREEN: Color32 = Color32::from_rgb(0x81, 0xB6, 0x4C);
pub const CTA_GREEN_HOVER: Color32 = Color32::from_rgb(0x93, 0xC8, 0x5E);
pub const ENCOURAGED_GREEN: Color32 = Color32::from_rgb(0x5B, 0xAD, 0x4A);
pub const DISCOURAGED_RED: Color32 = Color32::from_rgb(0xDF, 0x53, 0x53);
pub const SANDRONE_GOLD: Color32 = Color32::from_rgb(0xE0, 0xB8, 0x65);

pub const ARROW_GREEN: Color32 = Color32::from_rgba_premultiplied(104, 158, 56, 215);
pub const ARROW_RED: Color32 = Color32::from_rgba_premultiplied(195, 58, 58, 215);

pub fn apply_chesscom_visuals(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.window_fill = BG_WINDOW;
    visuals.panel_fill = BG_WINDOW;
    visuals.faint_bg_color = BG_PANEL_ALT;
    visuals.extreme_bg_color = Color32::from_rgb(0x1E, 0x1D, 0x1A);

    visuals.widgets.noninteractive.bg_fill = BG_PANEL;
    visuals.widgets.noninteractive.weak_bg_fill = BG_PANEL;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(6);

    visuals.widgets.inactive.bg_fill = BG_CONTROL;
    visuals.widgets.inactive.weak_bg_fill = BG_CONTROL;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(6);

    visuals.widgets.hovered.bg_fill = BG_CONTROL_HOVER;
    visuals.widgets.hovered.weak_bg_fill = BG_CONTROL_HOVER;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, CTA_GREEN);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(6);

    visuals.widgets.active.bg_fill = CTA_GREEN;
    visuals.widgets.active.weak_bg_fill = CTA_GREEN;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, CTA_GREEN_HOVER);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    visuals.widgets.active.corner_radius = CornerRadius::same(6);

    visuals.selection.bg_fill = Color32::from_rgb(0x4E, 0x6E, 0x32);
    visuals.selection.stroke = Stroke::new(1.0_f32, CTA_GREEN);

    ctx.set_visuals(visuals);
}
