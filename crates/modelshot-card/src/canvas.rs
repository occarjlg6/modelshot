//! What is drawn, in points, before it becomes pixels. The height of a card
//! follows from what it says, so everything is placed first and painted once.
use crate::font::{self, Weight};
use vello_cpu::{
    Pixmap, RenderContext, Resources,
    color::AlphaColor,
    kurbo::{Affine, BezPath, Cap, Circle, Join, Rect, RoundedRect, Shape, Stroke},
    peniko::ImageAlphaType,
};

/// Red, green and blue as in a style sheet.
pub type Ink = u32;

enum Mark {
    Fill(BezPath, Ink),
    Line(BezPath, f64, Ink),
}

/// A text and where it stands, so that a test can look for what overlaps or
/// leaves the card.
#[cfg(test)]
#[derive(Clone, Debug)]
pub struct Said {
    pub text: String,
    pub area: Rect,
    pub size: f64,
    pub ink: Ink,
}

#[derive(Default)]
pub struct Canvas {
    marks: Vec<Mark>,
    #[cfg(test)]
    pub said: Vec<Said>,
    #[cfg(test)]
    pub unknown: usize,
}

/// The text style of a line.
#[derive(Clone, Copy)]
pub struct Type {
    pub weight: Weight,
    pub size: f64,
    pub ink: Ink,
}

impl Canvas {
    pub fn fill(&mut self, shape: impl Shape, ink: Ink) {
        self.marks.push(Mark::Fill(shape.to_path(0.05), ink));
    }

    pub fn round(&mut self, area: Rect, radius: f64, ink: Ink) {
        self.fill(RoundedRect::from_rect(area, radius), ink);
    }

    pub fn dot(&mut self, at: (f64, f64), radius: f64, ink: Ink) {
        self.fill(Circle::new(at, radius), ink);
    }

    pub fn line(&mut self, points: &[(f64, f64)], thick: f64, ink: Ink) {
        let mut path = BezPath::new();
        for (i, point) in points.iter().enumerate() {
            if i == 0 {
                path.move_to(*point);
            } else {
                path.line_to(*point);
            }
        }
        self.marks.push(Mark::Line(path, thick, ink));
    }

    /// A line from one side to the other.
    pub fn rule(&mut self, (left, right): (f64, f64), y: f64, ink: Ink) {
        self.fill(Rect::new(left, y - 1., right, y + 1.), ink);
    }

    /// The outline of a rounded square in dashes, for what is not there.
    pub fn dashed(&mut self, area: Rect, radius: f64, thick: f64, ink: Ink) {
        let inner = area.inset(-thick / 2.);
        let around = RoundedRect::from_rect(inner, radius);
        let dashes = [thick * 2.2, thick * 2.];
        let path = vello_cpu::kurbo::dash(around.path_elements(0.05), 0., &dashes).collect();
        self.marks.push(Mark::Line(path, thick, ink));
    }

    /// Write one line with its left end and its baseline at `at`. Gives back
    /// how wide it is.
    pub fn text(&mut self, at: (f64, f64), text: &str, style: Type) -> f64 {
        let line = font::line(text, style.weight, style.size);
        let mut path = line.path;
        path.apply_affine(Affine::translate(at));
        self.marks.push(Mark::Fill(path, style.ink));
        #[cfg(test)]
        {
            self.unknown += line.unknown;
            self.said.push(Said {
                text: text.to_owned(),
                area: Rect::new(
                    at.0,
                    at.1 - style.size * font::CAPITAL,
                    at.0 + line.width,
                    at.1 + style.size * 0.2,
                ),
                size: style.size,
                ink: style.ink,
            });
        }
        line.width
    }

    /// The same with the right end at `at`.
    pub fn text_left_of(&mut self, at: (f64, f64), text: &str, style: Type) -> f64 {
        let width = font::width(text, style.weight, style.size);
        self.text((at.0 - width, at.1), text, style)
    }

    pub fn text_around(&mut self, at: (f64, f64), text: &str, style: Type) -> f64 {
        let width = font::width(text, style.weight, style.size);
        self.text((at.0 - width / 2., at.1), text, style)
    }

    /// Turn it into pixels: red, green, blue and an alpha that is always full.
    pub fn paint(&self, (width, height): (f64, f64), scale: f64, page: Ink) -> (u16, u16, Vec<u8>) {
        let size = |points: f64| (points * scale).round().clamp(1., f64::from(u16::MAX)) as u16;
        let (w, h) = (size(width), size(height));
        let mut context = RenderContext::new(w, h);
        context.set_paint(color(page));
        context.fill_rect(&Rect::new(0., 0., w.into(), h.into()));
        context.set_transform(Affine::scale(scale));
        for mark in &self.marks {
            match mark {
                Mark::Fill(path, ink) => {
                    context.set_paint(color(*ink));
                    context.fill_path(path);
                }
                Mark::Line(path, thick, ink) => {
                    context.set_paint(color(*ink));
                    let round = Stroke::new(*thick)
                        .with_caps(Cap::Round)
                        .with_join(Join::Round);
                    context.set_stroke(round);
                    context.stroke_path(path);
                }
            }
        }
        context.flush();
        let mut target = Pixmap::new(w, h);
        context.render(&mut target, &mut Resources::new());
        (w, h, target.take_rgba8(ImageAlphaType::Alpha))
    }
}

fn color(ink: Ink) -> AlphaColor<vello_cpu::color::Srgb> {
    let [_, r, g, b] = ink.to_be_bytes();
    AlphaColor::from_rgb8(r, g, b)
}
