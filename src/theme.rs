//! Colours, type and the few shared widgets.
//!
//! The app is deep petrol blue, and the only strong colours are the living
//! colours of the body. So wherever colour appears, something is recovering.
//! Literata is for reading. Hanken Grotesk is for controls and numbers.

use std::sync::Arc;

use eframe::egui::{
    self, Align2, Button, Color32, CornerRadius, CursorIcon, FontData, FontDefinitions, FontFamily,
    FontId, Rect, Response, RichText, Role, Sense, Stroke, StrokeKind, TextStyle, Theme, Ui,
    WidgetInfo, pos2, vec2,
};

use crate::body::{PART_COUNT, PARTS};
use crate::recovery::Recovery;

pub const GROUND: Color32 = Color32::from_rgb(0x0B, 0x25, 0x30);
/// The light behind the figure.
pub const GLOW: Color32 = Color32::from_rgb(0x1B, 0x4E, 0x5E);
/// The sheet that holds words and controls.
pub const SHEET: Color32 = Color32::from_rgb(0x12, 0x33, 0x40);
pub const RAISED: Color32 = Color32::from_rgb(0x1C, 0x45, 0x54);
const FIELD: Color32 = Color32::from_rgb(0x09, 0x1E, 0x27);
const TRACK: Color32 = Color32::from_rgb(0x2B, 0x54, 0x62);
/// Outlines of fields and buttons.
const EDGE: Color32 = Color32::from_rgb(0x6A, 0x98, 0xA3);
pub const WARNING: Color32 = Color32::from_rgb(0x57, 0x38, 0x3D);
pub const TEXT: Color32 = Color32::from_rgb(0xEA, 0xF5, 0xF3);
pub const MUTED: Color32 = Color32::from_rgb(0xA3, 0xC2, 0xC5);
pub const SETBACK: Color32 = Color32::from_rgb(0xFF, 0xB7, 0xA1);
const LINK: Color32 = Color32::from_rgb(0xA6, 0xDC, 0xF2);

/// The living colour of each part, in the order of `PARTS`.
pub const LIVING: [Color32; PART_COUNT] = [
    Color32::from_rgb(0xF9, 0xA3, 0xB7),
    Color32::from_rgb(0xAE, 0xBE, 0xFF),
    Color32::from_rgb(0xFF, 0xD2, 0x8A),
    Color32::from_rgb(0xFF, 0x70, 0x6C),
    Color32::from_rgb(0xEA, 0x86, 0x60),
    Color32::from_rgb(0xF7, 0xB5, 0x85),
    Color32::from_rgb(0x7D, 0xE6, 0xAC),
    Color32::from_rgb(0xFF, 0xDC, 0xC6),
];

pub fn semibold() -> FontFamily {
    FontFamily::Name("semibold".into())
}

pub fn reading() -> FontFamily {
    FontFamily::Name("reading".into())
}

pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let fallback = fonts.families[&FontFamily::Proportional].clone();
    for (name, bytes, family) in [
        (
            "hanken",
            include_bytes!("../assets/fonts/HankenGrotesk-Regular.ttf").as_slice(),
            FontFamily::Proportional,
        ),
        (
            "hanken-semibold",
            include_bytes!("../assets/fonts/HankenGrotesk-SemiBold.ttf").as_slice(),
            semibold(),
        ),
        (
            "literata",
            include_bytes!("../assets/fonts/Literata-Regular.ttf").as_slice(),
            reading(),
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

    ctx.set_theme(Theme::Dark);
    ctx.all_styles_mut(|style| {
        style.text_styles = [
            (TextStyle::Small, FontId::proportional(14.0)),
            (TextStyle::Body, FontId::proportional(16.0)),
            (TextStyle::Button, FontId::proportional(16.0)),
            (TextStyle::Monospace, FontId::monospace(14.0)),
            (TextStyle::Heading, FontId::new(30.0, reading())),
        ]
        .into();
        style.spacing.item_spacing = vec2(10.0, 8.0);
        style.spacing.button_padding = vec2(16.0, 8.0);
        style.spacing.interact_size.y = 38.0;
        style.spacing.icon_width = 20.0;
        style.spacing.icon_width_inner = 10.0;
        style.spacing.icon_spacing = 10.0;

        let visuals = &mut style.visuals;
        visuals.panel_fill = GROUND;
        visuals.window_fill = RAISED;
        visuals.extreme_bg_color = FIELD;
        visuals.text_edit_bg_color = Some(FIELD);
        visuals.hyperlink_color = LINK;
        visuals.weak_text_color = Some(MUTED);
        visuals.error_fg_color = SETBACK;
        visuals.selection.bg_fill = Color32::from_rgb(0x2F, 0x6B, 0x7E);
        visuals.selection.stroke = Stroke::new(2.0, TEXT);

        let widgets = &mut visuals.widgets;
        let quiet = Stroke::new(1.0, TRACK);
        for (state, fill, border) in [
            (&mut widgets.noninteractive, SHEET, quiet),
            (&mut widgets.inactive, RAISED, Stroke::new(1.0, EDGE)),
            (&mut widgets.hovered, TRACK, Stroke::new(1.0, MUTED)),
            // Also used for keyboard focus, so the ring must be easy to see.
            (&mut widgets.active, TRACK, Stroke::new(2.5, TEXT)),
            (&mut widgets.open, RAISED, quiet),
        ] {
            state.bg_fill = fill;
            state.weak_bg_fill = fill;
            state.bg_stroke = border;
            state.fg_stroke = Stroke::new(1.5, TEXT);
            state.corner_radius = CornerRadius::same(19);
            state.expansion = 0.0;
        }
    });
}

pub fn strong(text: impl Into<String>, size: f32) -> RichText {
    RichText::new(text)
        .font(FontId::new(size, semibold()))
        .color(TEXT)
}

pub fn muted(text: impl Into<String>) -> RichText {
    RichText::new(text).color(MUTED)
}

/// The one main action on a screen.
pub fn primary_button(ui: &mut Ui, text: &str) -> Response {
    let height = 46.0;
    let button = Button::new(strong(text, 17.0).color(GROUND))
        .fill(TEXT)
        .corner_radius(CornerRadius::same(23))
        .min_size(vec2(150.0, height));
    // In a row of its own, so that a column does not stretch it.
    ui.horizontal(|ui| ui.add(button)).inner
}

/// What the grid of all eight parts shows.
pub enum Grid<'a> {
    /// Progress. Each part is a button, and this one is selected.
    Choose(usize),
    /// Progress only.
    Show,
    /// How far each part falls from here.
    Compare(&'a Recovery, fn(f64, f64) -> String),
}

/// All eight parts in two columns. Returns the part that was clicked.
pub fn part_grid(ui: &mut Ui, recovery: &Recovery, mode: Grid) -> Option<usize> {
    const ROW: f32 = 46.0;
    const GAP: f32 = 28.0;
    let width = ui.available_width();
    let columns = if width < 330.0 { 1 } else { 2 };
    let rows = PART_COUNT.div_ceil(columns);
    let cell = (width - GAP * (columns - 1) as f32) / columns as f32;
    let (space, _) = ui.allocate_exact_size(vec2(width, ROW * rows as f32), Sense::hover());
    // The highlight reaches a little into the margin.
    ui.set_clip_rect(ui.clip_rect().expand(12.0));
    let mut clicked = None;
    for (index, part) in PARTS.iter().enumerate() {
        let corner = pos2(
            space.left() + (index / rows) as f32 * (cell + GAP),
            space.top() + (index % rows) as f32 * ROW,
        );
        let rect = Rect::from_min_size(corner, vec2(cell, ROW));
        let progress = recovery.0[index];
        let (sense, before) = match &mode {
            Grid::Choose(_) => (Sense::click(), None),
            Grid::Show => (Sense::hover(), None),
            Grid::Compare(before, _) => (Sense::hover(), Some(before.0[index])),
        };
        let value = match (&mode, before) {
            (Grid::Compare(_, describe), Some(before)) => describe(before, progress),
            _ => format!("{:.0}%", progress * 100.0),
        };
        let selected = matches!(mode, Grid::Choose(current) if current == index);
        let response = ui.interact(rect, ui.scope_id().with(("grid", index)), sense);
        response.widget_info(|| match mode {
            Grid::Choose(_) => WidgetInfo::selected(
                Role::Button,
                true,
                selected,
                format!("Show {}, {value}", part.name),
            ),
            _ => WidgetInfo::labeled(Role::Label, true, format!("{} {value}", part.name)),
        });
        let response = if matches!(mode, Grid::Choose(_)) {
            response.on_hover_cursor(CursorIcon::PointingHand)
        } else {
            response
        };

        let painter = ui.painter();
        let back = rect.expand2(vec2(10.0, -1.0));
        if selected || (response.hovered() && matches!(mode, Grid::Choose(_))) {
            painter.rect_filled(back, 10.0, if selected { RAISED } else { FIELD });
        }
        if response.has_focus() {
            painter.rect_stroke(back, 10.0, Stroke::new(2.5, TEXT), StrokeKind::Inside);
        }
        let line = rect.top() + 18.0;
        painter.text(
            pos2(rect.left(), line),
            Align2::LEFT_CENTER,
            part.name,
            FontId::proportional(15.5),
            TEXT,
        );
        painter.text(
            pos2(rect.right(), line),
            Align2::RIGHT_CENTER,
            value,
            FontId::new(15.5, semibold()),
            if before.is_some() { SETBACK } else { TEXT },
        );
        let bar = Rect::from_min_max(
            pos2(rect.left(), rect.top() + 32.0),
            pos2(rect.right(), rect.top() + 37.0),
        );
        let up_to = |value: f64| {
            let width = bar.width() * value.clamp(0.0, 1.0) as f32;
            Rect::from_min_size(bar.min, vec2(width, bar.height()))
        };
        painter.rect_filled(bar, 2.5, TRACK);
        if let Some(before) = before {
            painter.rect_filled(up_to(before), 2.5, LIVING[index].gamma_multiply(0.45));
        }
        painter.rect_filled(up_to(progress), 2.5, LIVING[index]);
        if response.clicked() {
            clicked = Some(index);
        }
    }
    clicked
}
