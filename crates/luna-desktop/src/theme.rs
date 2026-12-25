use egui::{Color32, CornerRadius, Stroke, Visuals};

pub const MIDNIGHT: Color32 = Color32::from_rgb(8, 7, 16);
pub const SURFACE: Color32 = Color32::from_rgb(17, 16, 26);
pub const SURFACE_2: Color32 = Color32::from_rgb(25, 22, 36);
pub const SURFACE_HOVER: Color32 = Color32::from_rgb(33, 29, 48);
pub const PURPLE: Color32 = Color32::from_rgb(117, 69, 232);
pub const PURPLE_SOFT: Color32 = Color32::from_rgba_premultiplied(36, 22, 68, 220);
pub const VIOLET: Color32 = Color32::from_rgb(154, 105, 255);
pub const WHITE: Color32 = Color32::from_rgb(246, 244, 252);
pub const MUTED: Color32 = Color32::from_rgb(153, 148, 168);
pub const DIM: Color32 = Color32::from_rgb(111, 106, 128);
pub const SUCCESS: Color32 = Color32::from_rgb(67, 201, 137);
pub const ERROR: Color32 = Color32::from_rgb(239, 83, 80);
pub const WARNING: Color32 = Color32::from_rgb(240, 180, 76);
pub const BORDER: Color32 = Color32::from_rgba_premultiplied(246, 244, 252, 22);
pub const BORDER_ACCENT: Color32 = Color32::from_rgba_premultiplied(154, 105, 255, 110);

pub fn apply_luna_theme(ctx: &egui::Context) {
    let mut visuals = Visuals::dark();
    visuals.window_fill = MIDNIGHT;
    visuals.panel_fill = MIDNIGHT;
    visuals.faint_bg_color = SURFACE;
    visuals.extreme_bg_color = Color32::from_rgb(5, 4, 11);
    visuals.override_text_color = Some(WHITE);
    visuals.selection.bg_fill = PURPLE;
    visuals.selection.stroke = Stroke::new(1.0, VIOLET);

    visuals.widgets.noninteractive.bg_fill = SURFACE;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(10);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, MUTED);

    visuals.widgets.inactive.bg_fill = SURFACE_2;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(8);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, WHITE);

    visuals.widgets.hovered.bg_fill = SURFACE_HOVER;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, BORDER_ACCENT);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(8);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, WHITE);

    visuals.widgets.active.bg_fill = PURPLE;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, VIOLET);
    visuals.widgets.active.corner_radius = CornerRadius::same(8);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, WHITE);

    visuals.window_corner_radius = CornerRadius::same(12);
    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(12.0, 7.0);
    style.spacing.window_margin = egui::Margin::same(14);
    ctx.set_style(style);
}
