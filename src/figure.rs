//! The figure. Every body part is painted twice: cold grey glass, and its
//! living colour on top, which gets stronger as the part recovers. The skin
//! warms the outline and the mood is the light around the head.
//!
//! The pictures come from `assets/figure/source`.

use std::sync::Arc;

use eframe::egui::{
    self, Color32, ColorImage, Mesh, Painter, Pos2, Rect, Sense, Shape, Stroke, TextureHandle,
    TextureOptions, Ui, pos2, vec2,
};

use crate::body::{PART_COUNT, PARTS};
use crate::recovery::Recovery;
use crate::theme::{GLOW, GROUND, TEXT};

/// Size of the drawing. All positions below are on this canvas.
const CANVAS: egui::Vec2 = vec2(800.0, 1000.0);
/// Seconds for a change to cover about two thirds of its distance.
const EASE: f32 = 0.22;

struct Art {
    living: &'static [u8],
    dormant: Option<&'static [u8]>,
    /// Left, top, width and height of the picture.
    place: [f32; 4],
    /// Clickable areas: left, top, right and bottom.
    targets: &'static [[f32; 4]],
}

macro_rules! png {
    ($name:literal) => {
        include_bytes!(concat!("../assets/figure/", $name, ".png")).as_slice()
    };
}

/// The body without any part recovered.
const BODY: (&[u8], [f32; 4]) = (png!("body"), [30.0, 30.0, 740.0, 970.0]);

/// In the order of `PARTS`.
const ART: [Art; PART_COUNT] = [
    Art {
        living: png!("brain"),
        dormant: Some(png!("brain-dormant")),
        place: [260.0, 40.0, 280.0, 210.0],
        targets: &[[305.0, 75.0, 495.0, 205.0]],
    },
    Art {
        living: png!("sleep"),
        dormant: Some(png!("sleep-dormant")),
        place: [300.0, 210.0, 200.0, 80.0],
        targets: &[[315.0, 222.0, 485.0, 275.0]],
    },
    Art {
        living: png!("mood"),
        dormant: None,
        place: [200.0, 0.0, 400.0, 390.0],
        targets: &[[215.0, 10.0, 585.0, 330.0]],
    },
    Art {
        living: png!("heart"),
        dormant: Some(png!("heart-dormant")),
        place: [340.0, 430.0, 210.0, 290.0],
        targets: &[[385.0, 480.0, 500.0, 662.0]],
    },
    Art {
        living: png!("liver"),
        dormant: Some(png!("liver-dormant")),
        place: [230.0, 610.0, 310.0, 240.0],
        targets: &[[280.0, 662.0, 445.0, 795.0]],
    },
    Art {
        living: png!("gut"),
        dormant: Some(png!("gut-dormant")),
        place: [270.0, 630.0, 300.0, 340.0],
        targets: &[[445.0, 680.0, 530.0, 800.0], [300.0, 800.0, 510.0, 950.0]],
    },
    Art {
        living: png!("immune"),
        dormant: Some(png!("immune-dormant")),
        place: [70.0, 310.0, 660.0, 690.0],
        targets: &[[185.0, 460.0, 245.0, 550.0], [555.0, 460.0, 615.0, 550.0]],
    },
    Art {
        living: png!("skin"),
        dormant: None,
        place: [0.0, 10.0, 800.0, 990.0],
        targets: &[[75.0, 410.0, 725.0, 1000.0]],
    },
];

/// Back to front: mood, skin, immune system, gut, liver, heart, brain, sleep.
const ORDER: [usize; PART_COUNT] = [2, 7, 6, 5, 4, 3, 0, 1];
const MOOD: usize = 2;

/// One picture at full and half size, so it stays smooth when drawn small.
struct Picture {
    full: TextureHandle,
    half: TextureHandle,
    place: Rect,
}

impl Picture {
    fn load(ctx: &egui::Context, png: &[u8], [x, y, width, height]: [f32; 4]) -> Self {
        let pixels = image::load_from_memory_with_format(png, image::ImageFormat::Png)
            .expect("the figure's pictures are part of the app")
            .into_rgba8();
        let size = [pixels.width() as usize, pixels.height() as usize];
        let full = ColorImage::from_rgba_unmultiplied(size, pixels.as_raw());
        let half = halve(&full);
        let texture = |image| ctx.load_texture("figure", Arc::new(image), TextureOptions::LINEAR);
        Self {
            full: texture(full),
            half: texture(half),
            place: Rect::from_min_size(pos2(x, y), vec2(width, height)),
        }
    }

    fn paint(&self, painter: &Painter, frame: Frame, strength: f32) {
        if strength <= 0.0 {
            return;
        }
        let rect = frame.rect(self.place);
        let pixels = rect.width() * painter.ctx().pixels_per_point();
        let texture = if pixels > self.half.resolution()[0] as f32 * 1.1 {
            &self.full
        } else {
            &self.half
        };
        let whole = Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0));
        let tint = Color32::WHITE.gamma_multiply(strength.min(1.0));
        painter.image(texture.id(), rect, whole, tint);
    }
}

/// Averages each block of two by two pixels.
fn halve(image: &ColorImage) -> ColorImage {
    let [width, height] = image.resolution();
    let size = [(width / 2).max(1), (height / 2).max(1)];
    let mut pixels = Vec::with_capacity(size[0] * size[1]);
    for y in 0..size[1] {
        for x in 0..size[0] {
            let mut sum = [0u16; 4];
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let (x, y) = ((x * 2 + dx).min(width - 1), (y * 2 + dy).min(height - 1));
                let pixel = image.pixels()[y * width + x].to_array();
                for (sum, value) in sum.iter_mut().zip(pixel) {
                    *sum += u16::from(value);
                }
            }
            let [r, g, b, a] = sum.map(|sum| ((sum + 2) / 4) as u8);
            pixels.push(Color32::from_rgba_premultiplied(r, g, b, a));
        }
    }
    ColorImage::new(size, pixels)
}

/// Maps the canvas to the screen.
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
}

pub struct Figure {
    body: Picture,
    living: [Picture; PART_COUNT],
    dormant: [Option<Picture>; PART_COUNT],
    /// What is on screen now. Moves smoothly towards the real recovery.
    shown: [f32; PART_COUNT],
}

impl Figure {
    pub fn new(ctx: &egui::Context) -> Self {
        Self {
            body: Picture::load(ctx, BODY.0, BODY.1),
            living: ART
                .each_ref()
                .map(|art| Picture::load(ctx, art.living, art.place)),
            dormant: ART
                .each_ref()
                .map(|art| art.dormant.map(|png| Picture::load(ctx, png, art.place))),
            shown: [0.0; PART_COUNT],
        }
    }

    /// Fills the space with the figure. Returns the part that was clicked.
    /// The mouse is an extra way in: the grid of parts has the same buttons
    /// for keyboards and screen readers.
    pub fn show(
        &mut self,
        ui: &mut Ui,
        space: Rect,
        recovery: &Recovery,
        clickable: bool,
        selected: Option<usize>,
    ) -> Option<usize> {
        self.ease_towards(ui, recovery);
        let scale = (space.width() / CANVAS.x).min(space.height() / CANVAS.y);
        let frame = Frame {
            origin: pos2(
                space.center().x - CANVAS.x * scale / 2.0,
                space.bottom() - CANVAS.y * scale,
            ),
            scale,
        };
        let painter = ui.painter().with_clip_rect(space.intersect(ui.clip_rect()));

        let mut clicked = None;
        for index in ORDER {
            if let Some(dormant) = &self.dormant[index] {
                dormant.paint(&painter, frame, 1.0);
            }
            // Bent, so that losing a little of a lot is easy to see.
            self.living[index].paint(&painter, frame, self.shown[index].powf(1.5));
            // The light around the head is the only thing behind the body.
            if index == MOOD {
                self.body.paint(&painter, frame, 1.0);
            }
            let targets = if clickable { ART[index].targets } else { &[] };
            for (number, &[left, top, right, bottom]) in targets.iter().enumerate() {
                let target = frame.rect(Rect::from_min_max(pos2(left, top), pos2(right, bottom)));
                let id = ui.scope_id().with(("figure", index, number));
                let response = ui
                    .interact(target, id, Sense::CLICK)
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text_at_pointer(format!(
                        "{} {:.0}%",
                        PARTS[index].name,
                        recovery.0[index] * 100.0
                    ));
                if response.clicked() {
                    clicked = Some(index);
                }
            }
        }
        if let Some(index) = selected {
            point_out(&painter, frame, index, space.right());
        }
        clicked
    }

    fn ease_towards(&mut self, ui: &Ui, recovery: &Recovery) {
        let step = 1.0 - (-ui.input(|input| input.stable_dt) / EASE).exp();
        let mut moving = false;
        for (shown, target) in self.shown.iter_mut().zip(recovery.0) {
            let target = target as f32;
            *shown += (target - *shown) * step;
            if (target - *shown).abs() < 0.003 {
                *shown = target;
            } else {
                moving = true;
            }
        }
        if moving {
            ui.ctx().request_repaint();
        }
    }
}

/// A soft light behind the figure, painted across the whole window.
pub fn backlight(painter: &Painter, center: Pos2, radius: f32) {
    const STEPS: u32 = 64;
    const RINGS: u32 = 6;
    let mut mesh = Mesh::default();
    mesh.colored_vertex(center, GLOW);
    for ring in 1..=RINGS {
        let distance = ring as f32 / RINGS as f32;
        let color = GROUND.lerp_to_gamma(GLOW, (1.0 - distance * distance).powi(2));
        for step in 0..STEPS {
            let angle = std::f32::consts::TAU * step as f32 / STEPS as f32;
            let offset = vec2(angle.cos(), angle.sin()) * radius * distance;
            mesh.colored_vertex(center + offset, color);
        }
    }
    for step in 0..STEPS {
        let next = (step + 1) % STEPS;
        mesh.add_triangle(0, 1 + step, 1 + next);
        for ring in 0..RINGS - 1 {
            let [inner, outer] = [ring, ring + 1].map(|ring| 1 + ring * STEPS);
            mesh.add_triangle(inner + step, outer + step, inner + next);
            mesh.add_triangle(inner + next, outer + step, outer + next);
        }
    }
    painter.add(Shape::mesh(mesh));
}

/// A thin line from the selected part to the words about it.
fn point_out(painter: &Painter, frame: Frame, index: usize, edge: f32) {
    let [x, y] = [
        [486.0, 140.0],
        [474.0, 240.0],
        [560.0, 120.0],
        [486.0, 580.0],
        [430.0, 690.0],
        [522.0, 730.0],
        [588.0, 498.0],
        [648.0, 456.0],
    ][index];
    let from = frame.at(pos2(x, y));
    painter.line_segment(
        [from + vec2(5.0, 0.0), pos2(edge, from.y)],
        Stroke::new(1.0, TEXT.gamma_multiply(0.7)),
    );
    painter.circle(from, 4.5, GROUND, Stroke::new(2.0, TEXT));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn halving_averages_the_pixels() {
        let [black, white] = [Color32::BLACK, Color32::WHITE];
        let image = ColorImage::new([2, 2], vec![black, white, white, black]);
        let half = halve(&image);
        assert_eq!(half.resolution(), [1, 1]);
        assert_eq!(half.pixels(), [Color32::from_gray(128)]);
    }

    #[test]
    fn every_part_is_drawn_once() {
        let mut order = ORDER;
        order.sort_unstable();
        assert_eq!(order, std::array::from_fn(|index| index));
    }
}
