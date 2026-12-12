//! Design tokens. Every colour, size and spacing used by the playground comes from here.

use egui::{Color32, FontFamily, FontId, Stroke, TextStyle, Visuals};

pub const BACKGROUND: Color32 = Color32::from_rgb(0x17, 0x1A, 0x1F);
pub const SURFACE: Color32 = Color32::from_rgb(0x25, 0x2B, 0x32);
pub const BORDER: Color32 = Color32::from_rgb(0x34, 0x3C, 0x46);
pub const ACCENT: Color32 = Color32::from_rgb(0xC4, 0x9B, 0x6C);
pub const SUCCESS: Color32 = Color32::from_rgb(0x81, 0xB7, 0x97);
pub const INFO: Color32 = Color32::from_rgb(0x7B, 0xAD, 0xD4);
pub const WARNING: Color32 = Color32::from_rgb(0xD5, 0xB1, 0x6E);
pub const DANGER: Color32 = Color32::from_rgb(0xD7, 0x7C, 0x78);
pub const TEXT: Color32 = Color32::from_rgb(0xE2, 0xE6, 0xEC);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(0x9B, 0xA5, 0xB2);

/// Map terrain, derived from the palette so the map stays in the same family.
pub const CELL_OPEN: Color32 = Color32::from_rgb(0x2E, 0x36, 0x40);
pub const CELL_WALL: Color32 = Color32::from_rgb(0x10, 0x12, 0x15);

pub const SPACE_XS: f32 = 4.0;
pub const SPACE_S: f32 = 8.0;
pub const NAV_WIDTH: f32 = 56.0;
pub const ROW_HEIGHT: f32 = 22.0;

pub fn apply(ctx: &egui::Context) {
    let mut visuals = Visuals::dark();
    visuals.panel_fill = BACKGROUND;
    visuals.window_fill = SURFACE;
    visuals.extreme_bg_color = BACKGROUND;
    visuals.faint_bg_color = SURFACE;
    visuals.override_text_color = Some(TEXT);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    visuals.widgets.inactive.bg_fill = SURFACE;
    visuals.widgets.inactive.weak_bg_fill = SURFACE;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(0x30, 0x38, 0x42);
    visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(0x30, 0x38, 0x42);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, ACCENT);
    visuals.widgets.active.bg_fill = Color32::from_rgb(0x3A, 0x44, 0x4F);
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, ACCENT);
    visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(0xC4, 0x9B, 0x6C, 0x40);
    visuals.selection.stroke = Stroke::new(1.0, ACCENT);
    visuals.hyperlink_color = INFO;
    ctx.set_visuals(visuals);

    ctx.global_style_mut(|style| {
        style.spacing.item_spacing = egui::vec2(SPACE_S, SPACE_XS + 2.0);
        style.spacing.button_padding = egui::vec2(SPACE_S, 3.0);
        style.spacing.interact_size.y = 26.0;
        let sizes = [
            (
                TextStyle::Heading,
                FontId::new(17.0, FontFamily::Proportional),
            ),
            (TextStyle::Body, FontId::new(14.0, FontFamily::Proportional)),
            (
                TextStyle::Button,
                FontId::new(14.0, FontFamily::Proportional),
            ),
            (
                TextStyle::Small,
                FontId::new(12.0, FontFamily::Proportional),
            ),
            (
                TextStyle::Monospace,
                FontId::new(13.0, FontFamily::Monospace),
            ),
        ];
        for (style_name, font) in sizes {
            style.text_styles.insert(style_name, font);
        }
    });
}
