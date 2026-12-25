//! The figure on the Body screen. Every body part is a shape that fills with
//! colour from the bottom up as it recovers. The skin is the figure's outline.

use eframe::egui::{
    Align2, Color32, FontId, Painter, Pos2, Rect, Role, Sense, Shape, Stroke, Ui, Vec2, WidgetInfo,
    pos2, vec2,
};

use crate::body::PARTS;
use crate::recovery::Recovery;
use crate::theme::{GROUND, INK, MARIGOLD, bold};

/// Size of the drawing before scaling.
const CANVAS: Vec2 = vec2(300.0, 400.0);
const BODY: Color32 = Color32::from_rgb(0x3D, 0x23, 0x49);
const EMPTY: Color32 = Color32::from_rgb(0x72, 0x55, 0x82);
const EMPTY_SKIN: Color32 = Color32::from_rgb(0xAE, 0xA1, 0xBC);
const SKIN_WIDTH: f32 = 6.0;

/// Where a part is drawn, in the order of `PARTS`.
#[derive(Clone, Copy)]
enum Organ {
    Brain,
    Eyes,
    Mouth,
    Heart,
    Liver,
    Gut,
    Shield,
    Outline,
}

const ORGANS: [Organ; PARTS.len()] = [
    Organ::Brain,
    Organ::Eyes,
    Organ::Mouth,
    Organ::Heart,
    Organ::Liver,
    Organ::Gut,
    Organ::Shield,
    Organ::Outline,
];

enum Label {
    /// On the body, centred here.
    Inside(Pos2),
    /// Beside the body, with a line to the part.
    Beside {
        at: Pos2,
        align: Align2,
        line: [Pos2; 2],
    },
}

/// Maps drawing coordinates to the screen.
#[derive(Clone, Copy)]
struct Frame {
    origin: Pos2,
    scale: f32,
}

impl Frame {
    fn at(self, point: Pos2) -> Pos2 {
        self.origin + point.to_vec2() * self.scale
    }

    fn rect(self, rect: Rect) -> Rect {
        Rect::from_min_max(self.at(rect.min), self.at(rect.max))
    }

    fn circle(self, x: f32, y: f32, radius: f32, color: Color32) -> Shape {
        Shape::circle_filled(self.at(pos2(x, y)), radius * self.scale, color)
    }

    fn polygon(self, points: &[(f32, f32)], color: Color32) -> Shape {
        let points = points.iter().map(|&(x, y)| self.at(pos2(x, y))).collect();
        Shape::convex_polygon(points, color, Stroke::NONE)
    }

    /// A line with round ends and joints.
    fn tube(self, points: &[(f32, f32)], radius: f32, color: Color32) -> Vec<Shape> {
        let mut shapes: Vec<Shape> = points
            .iter()
            .map(|&(x, y)| self.circle(x, y, radius, color))
            .collect();
        for pair in points.windows(2) {
            let ends = [pair[0], pair[1]].map(|(x, y)| self.at(pos2(x, y)));
            let stroke = Stroke::new(radius * 2.0 * self.scale, color);
            shapes.push(Shape::line_segment(ends, stroke));
        }
        shapes
    }

    /// The lower half of an ellipse.
    fn half_moon(self, x: f32, y: f32, radius: Vec2, color: Color32) -> Shape {
        let points: Vec<_> = (0..=20)
            .map(|step| {
                let angle = std::f32::consts::PI * step as f32 / 20.0;
                (x + radius.x * angle.cos(), y + radius.y * angle.sin())
            })
            .collect();
        self.polygon(&points, color)
    }

    /// The whole silhouette, optionally grown to form the outline.
    fn silhouette(self, grow: f32, color: Color32) -> Vec<Shape> {
        let mut shapes = vec![Shape::ellipse_filled(
            self.at(pos2(150.0, 78.0)),
            vec2(50.0 + grow, 62.0 + grow) * self.scale,
            color,
        )];
        shapes.extend(self.tube(&[(150.0, 125.0), (150.0, 170.0)], 21.0 + grow, color));
        shapes.extend(self.tube(&[(92.0, 192.0), (208.0, 192.0)], 28.0 + grow, color));
        shapes.push(self.polygon(
            &[
                (88.0 - grow, 185.0),
                (212.0 + grow, 185.0),
                (204.0 + grow, 420.0),
                (96.0 - grow, 420.0),
            ],
            color,
        ));
        for points in [
            [(84.0, 192.0), (62.0, 290.0), (54.0, 430.0)],
            [(216.0, 192.0), (238.0, 290.0), (246.0, 430.0)],
        ] {
            shapes.extend(self.tube(&points, 20.0 + grow, color));
        }
        shapes
    }
}

impl Organ {
    fn shapes(self, frame: Frame, color: Color32) -> Vec<Shape> {
        match self {
            Self::Brain => vec![
                frame.circle(129.0, 52.0, 15.0, color),
                frame.circle(150.0, 44.0, 20.0, color),
                frame.circle(171.0, 52.0, 15.0, color),
                frame.polygon(
                    &[(129.0, 50.0), (171.0, 50.0), (171.0, 67.0), (129.0, 67.0)],
                    color,
                ),
            ],
            Self::Eyes => [130.0, 170.0]
                .map(|x| frame.half_moon(x, 80.0, vec2(12.0, 11.0), color))
                .to_vec(),
            Self::Mouth => vec![frame.half_moon(150.0, 106.0, vec2(20.0, 14.0), color)],
            Self::Heart => vec![
                frame.circle(175.0, 195.0, 11.0, color),
                frame.circle(193.0, 195.0, 11.0, color),
                frame.polygon(&[(165.8, 201.0), (202.2, 201.0), (184.0, 222.0)], color),
                frame.polygon(
                    &[
                        (175.0, 194.0),
                        (193.0, 194.0),
                        (196.0, 202.0),
                        (172.0, 202.0),
                    ],
                    color,
                ),
            ],
            Self::Liver => vec![frame.polygon(
                &[
                    (104.0, 250.0),
                    (112.0, 244.0),
                    (164.0, 246.0),
                    (170.0, 252.0),
                    (150.0, 266.0),
                    (120.0, 280.0),
                    (107.0, 276.0),
                ],
                color,
            )],
            Self::Gut => frame.tube(
                &[
                    (192.0, 270.0),
                    (184.0, 313.0),
                    (116.0, 313.0),
                    (116.0, 334.0),
                    (184.0, 334.0),
                    (184.0, 355.0),
                    (116.0, 355.0),
                ],
                8.0,
                color,
            ),
            Self::Shield => vec![frame.polygon(
                &[
                    (102.0, 186.0),
                    (118.0, 182.0),
                    (134.0, 186.0),
                    (132.0, 204.0),
                    (118.0, 220.0),
                    (104.0, 204.0),
                ],
                color,
            )],
            Self::Outline => frame.silhouette(SKIN_WIDTH, color),
        }
    }

    fn bounds(self) -> Rect {
        let [left, top, right, bottom] = match self {
            Self::Brain => [114.0, 24.0, 186.0, 67.0],
            Self::Eyes => [118.0, 80.0, 182.0, 91.0],
            Self::Mouth => [130.0, 106.0, 170.0, 120.0],
            Self::Heart => [164.0, 184.0, 204.0, 222.0],
            Self::Liver => [104.0, 244.0, 170.0, 280.0],
            Self::Gut => [108.0, 262.0, 200.0, 363.0],
            Self::Shield => [102.0, 182.0, 134.0, 220.0],
            Self::Outline => [30.0, 10.0, 270.0, 400.0],
        };
        Rect::from_min_max(pos2(left, top), pos2(right, bottom))
    }

    fn label(self) -> Label {
        let left = |y: f32, to: Pos2| Label::Beside {
            at: pos2(52.0, y),
            align: Align2::RIGHT_CENTER,
            line: [pos2(58.0, y), to],
        };
        let right = |y: f32, to: Pos2| Label::Beside {
            at: pos2(248.0, y),
            align: Align2::LEFT_CENTER,
            line: [pos2(242.0, y), to],
        };
        match self {
            Self::Brain => left(46.0, pos2(118.0, 46.0)),
            Self::Eyes => right(84.0, pos2(178.0, 84.0)),
            Self::Mouth => left(110.0, pos2(134.0, 110.0)),
            Self::Outline => right(128.0, pos2(196.0, 128.0)),
            Self::Heart => Label::Inside(pos2(184.0, 233.0)),
            Self::Liver => Label::Inside(pos2(138.0, 289.0)),
            Self::Gut => Label::Inside(pos2(150.0, 377.0)),
            Self::Shield => Label::Inside(pos2(114.0, 233.0)),
        }
    }
}

/// Draws the figure as large as fits. Returns the part that was clicked.
pub fn show(ui: &mut Ui, recovery: &Recovery, selected: Option<usize>) -> Option<usize> {
    let available = ui.available_size();
    let scale = (available.x / CANVAS.x)
        .min(available.y / CANVAS.y)
        .clamp(0.8, 1.8);
    let width = available.x.max(CANVAS.x * scale);
    let (space, _) = ui.allocate_exact_size(vec2(width, CANVAS.y * scale), Sense::hover());
    let frame = Frame {
        origin: pos2(space.center().x - CANVAS.x * scale / 2.0, space.top()),
        scale,
    };
    let painter = ui.painter().with_clip_rect(space.intersect(ui.clip_rect()));

    let mut clicked = None;
    // The outline goes first: the body and the other parts are on top of it.
    for index in (0..PARTS.len()).rev() {
        let organ = ORGANS[index];
        let progress = recovery.0[index];
        fill(&painter, frame, organ, progress);
        if matches!(organ, Organ::Outline) {
            painter.extend(frame.silhouette(0.0, BODY));
        }

        let is_selected = selected == Some(index);
        let label = draw_label(&painter, frame, organ, PARTS[index].name, is_selected);
        // The outline is behind everything, so only its label is a target.
        let target = match organ {
            Organ::Outline => label.expand(6.0),
            _ => frame.rect(organ.bounds()).union(label).expand(3.0),
        };
        let response = ui
            .interact(target, ui.scope_id().with(("part", index)), Sense::click())
            .on_hover_cursor(eframe::egui::CursorIcon::PointingHand);
        response.widget_info(|| {
            WidgetInfo::selected(
                Role::Button,
                true,
                is_selected,
                format!("Show {}, {:.0}%", PARTS[index].name, progress * 100.0),
            )
        });
        if response.has_focus() {
            painter.rect_stroke(
                target,
                6.0,
                Stroke::new(3.0, MARIGOLD),
                eframe::egui::StrokeKind::Middle,
            );
        }
        if response.clicked() {
            clicked = Some(index);
        }
    }
    clicked
}

/// Draws a part empty, then again in colour below its fill level.
fn fill(painter: &Painter, frame: Frame, organ: Organ, progress: f64) {
    let empty = match organ {
        Organ::Outline => EMPTY_SKIN,
        _ => EMPTY,
    };
    painter.extend(organ.shapes(frame, empty));
    let bounds = frame.rect(organ.bounds());
    let level = bounds.bottom() - bounds.height() * progress.clamp(0.0, 1.0) as f32;
    let below = Rect::from_x_y_ranges(painter.clip_rect().x_range(), level..=bounds.bottom() + 1.0);
    painter
        .with_clip_rect(painter.clip_rect().intersect(below))
        .extend(organ.shapes(frame, MARIGOLD));
}

/// Returns the area the text covers.
fn draw_label(painter: &Painter, frame: Frame, organ: Organ, name: &str, selected: bool) -> Rect {
    let size = 12.5 * frame.scale.max(1.0);
    let font = if selected {
        FontId::new(size, bold())
    } else {
        FontId::proportional(size)
    };
    let (at, align, color) = match organ.label() {
        Label::Inside(at) => (at, Align2::CENTER_CENTER, GROUND),
        Label::Beside { at, align, line } => {
            let [from, to] = line.map(|point| frame.at(point));
            // The line crosses from the light background onto the dark body.
            let edge = if matches!(organ, Organ::Outline) {
                to
            } else {
                let half = 50.0 * (1.0 - ((line[1].y - 78.0) / 62.0).powi(2)).sqrt() + SKIN_WIDTH;
                let side = (line[0].x - 150.0).signum();
                frame.at(pos2(150.0 + side * half, line[1].y))
            };
            painter.line_segment([from, edge], Stroke::new(1.0, INK));
            painter.line_segment([edge, to], Stroke::new(1.0, GROUND));
            (at, align, INK)
        }
    };
    let rect = painter.text(frame.at(at), align, name, font, color);
    if selected {
        let y = rect.bottom() + 1.0;
        painter.line_segment(
            [pos2(rect.left(), y), pos2(rect.right(), y)],
            Stroke::new(2.0, color),
        );
    }
    rect
}
