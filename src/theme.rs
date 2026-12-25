//! Colours, type and the few shared widgets.
//!
//! The body is aubergine and recovery is marigold. Nothing else uses marigold,
//! so wherever it appears it means "recovered".

use std::sync::Arc;

use eframe::egui::{
    self, Button, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin,
    Response, RichText, Sense, Stroke, TextStyle, Theme, Ui, pos2, vec2,
};

pub const GROUND: Color32 = Color32::from_rgb(0xE8, 0xEC, 0xF2);
pub const SURFACE: Color32 = Color32::from_rgb(0xF9, 0xFA, 0xFC);
pub const INK: Color32 = Color32::from_rgb(0x2E, 0x1A, 0x38);
pub const MUTED: Color32 = Color32::from_rgb(0x5C, 0x4D, 0x68);
pub const LINE: Color32 = Color32::from_rgb(0xC3, 0xC8, 0xD6);
pub const MARIGOLD: Color32 = Color32::from_rgb(0xF2, 0xB1, 0x34);
pub const SETBACK: Color32 = Color32::from_rgb(0x9C, 0x24, 0x48);
const LINK: Color32 = Color32::from_rgb(0x4A, 0x36, 0xA6);

pub fn bold() -> FontFamily {
    FontFamily::Name("bold".into())
}

pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let fallback = fonts.families[&FontFamily::Proportional].clone();
    for (name, bytes, family) in [
        (
            "atkinson",
            include_bytes!("../assets/fonts/AtkinsonHyperlegible-Regular.ttf").as_slice(),
            FontFamily::Proportional,
        ),
        (
            "atkinson-bold",
            include_bytes!("../assets/fonts/AtkinsonHyperlegible-Bold.ttf").as_slice(),
            bold(),
        ),
    ] {
        fonts
            .font_data
            .insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
        // The default fonts stay as a fallback for missing symbols.
        let mut order = vec![name.to_owned()];
        order.extend(fallback.iter().cloned());
        fonts.families.insert(family, order);
    }
    ctx.set_fonts(fonts);

    ctx.set_theme(Theme::Light);
    ctx.all_styles_mut(|style| {
        style.text_styles = [
            (TextStyle::Small, FontId::proportional(13.5)),
            (TextStyle::Body, FontId::proportional(16.0)),
            (TextStyle::Button, FontId::proportional(16.0)),
            (TextStyle::Monospace, FontId::monospace(14.0)),
            (TextStyle::Heading, FontId::new(25.0, bold())),
        ]
        .into();
        style.spacing.item_spacing = vec2(10.0, 8.0);
        style.spacing.button_padding = vec2(14.0, 8.0);
        style.spacing.interact_size.y = 36.0;
        style.spacing.icon_spacing = 8.0;

        let visuals = &mut style.visuals;
        visuals.panel_fill = GROUND;
        visuals.window_fill = SURFACE;
        visuals.extreme_bg_color = Color32::WHITE;
        visuals.text_edit_bg_color = Some(Color32::WHITE);
        visuals.hyperlink_color = LINK;
        visuals.weak_text_color = Some(MUTED);
        visuals.error_fg_color = SETBACK;
        visuals.selection.bg_fill = Color32::from_rgb(0xD5, 0xCB, 0xEC);
        visuals.selection.stroke = Stroke::new(2.0, INK);

        let widgets = &mut visuals.widgets;
        let radius = CornerRadius::same(6);
        for (state, fill, border) in [
            (&mut widgets.noninteractive, GROUND, Stroke::new(1.0, LINE)),
            (&mut widgets.inactive, SURFACE, Stroke::new(1.0, MUTED)),
            (&mut widgets.hovered, Color32::WHITE, Stroke::new(1.5, INK)),
            // Also used for keyboard focus, so the ring must be easy to see.
            (&mut widgets.active, Color32::WHITE, Stroke::new(3.0, LINK)),
            (&mut widgets.open, SURFACE, Stroke::new(1.0, INK)),
        ] {
            state.bg_fill = fill;
            state.weak_bg_fill = fill;
            state.bg_stroke = border;
            state.fg_stroke = Stroke::new(1.5, INK);
            state.corner_radius = radius;
            state.expansion = 0.0;
        }
    });
}

pub fn strong(text: impl Into<String>, size: f32) -> RichText {
    RichText::new(text)
        .font(FontId::new(size, bold()))
        .color(INK)
}

/// The one main action on a screen.
pub fn primary_button(ui: &mut Ui, text: &str) -> Response {
    ui.add(
        Button::new(RichText::new(text).family(bold()).color(Color32::WHITE))
            .fill(INK)
            .min_size(vec2(0.0, 42.0)),
    )
}

pub fn surface() -> egui::Frame {
    egui::Frame::new()
        .fill(SURFACE)
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(16))
}

/// Progress from 0.0 to 1.0. `lost_from` also marks the part a drink removes.
pub fn bar(ui: &mut Ui, progress: f64, lost_from: Option<f64>) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 9.0), Sense::hover());
    let radius = CornerRadius::same(4);
    let painter = ui.painter();
    painter.rect_filled(rect, radius, LINE);
    let up_to = |value: f64| {
        let width = rect.width() * value.clamp(0.0, 1.0) as f32;
        egui::Rect::from_min_max(rect.min, pos2(rect.left() + width, rect.bottom()))
    };
    if let Some(before) = lost_from {
        painter.rect_filled(up_to(before), radius, SETBACK);
    }
    painter.rect_filled(up_to(progress), radius, MARIGOLD);
}
