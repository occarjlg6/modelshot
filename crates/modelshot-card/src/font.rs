//! Inter, shaped and turned into outlines. The desktop uses the same file, so
//! both programs carry it once.
use harfrust::{Buffer, ShapeOptions, ShaperFont, font::Blob, shape};
use skrifa::{
    FontRef, GlyphId, MetadataProvider,
    instance::{Location, Size},
    outline::{DrawSettings, OutlinePen},
};
use std::sync::LazyLock;
use vello_cpu::kurbo::{Affine, BezPath};

/// One variable file with a weight and an optical size axis, under the SIL
/// Open Font License 1.1.
pub static INTER: &[u8] = include_bytes!("../assets/fonts/InterVariable.ttf");
pub static INTER_LICENSE: &str = include_str!("../assets/fonts/OFL.txt");

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Weight {
    Regular,
    Medium,
    Semibold,
}

struct Face {
    shaped: harfrust::Font,
    location: Location,
}

impl Face {
    fn new(weight: f32) -> Self {
        let axes = [("wght", weight), ("opsz", 32.)];
        // The font is part of the program and a test reads it.
        let font = harfrust::Font::new(Blob::from(INTER), 0).expect("Inter is a font");
        let shaped = font.instance_builder().variations(axes).build();
        Self {
            shaped,
            location: outlines().axes().location(axes),
        }
    }
}

fn outlines() -> FontRef<'static> {
    FontRef::new(INTER).expect("Inter is a font")
}

/// Whether there is a drawing for this letter. The others show as empty boxes.
pub fn known(letter: char) -> bool {
    outlines().charmap().map(letter).is_some()
}

static FACES: LazyLock<[Face; 3]> = LazyLock::new(|| [440., 540., 650.].map(Face::new));

/// How tall a capital letter is, as a part of the size.
pub const CAPITAL: f64 = 0.727;

struct Pen<'a> {
    path: &'a mut BezPath,
    place: Affine,
}

impl Pen<'_> {
    fn at(&self, x: f32, y: f32) -> vello_cpu::kurbo::Point {
        self.place * vello_cpu::kurbo::Point::new(x.into(), (-y).into())
    }
}

impl OutlinePen for Pen<'_> {
    fn move_to(&mut self, x: f32, y: f32) {
        self.path.move_to(self.at(x, y));
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.path.line_to(self.at(x, y));
    }
    fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
        self.path.quad_to(self.at(cx, cy), self.at(x, y));
    }
    fn curve_to(&mut self, ax: f32, ay: f32, bx: f32, by: f32, x: f32, y: f32) {
        self.path
            .curve_to(self.at(ax, ay), self.at(bx, by), self.at(x, y));
    }
    fn close(&mut self) {
        self.path.close_path();
    }
}

/// One line of text, ready to draw at the origin of its baseline.
pub struct Line {
    pub path: BezPath,
    pub width: f64,
    /// Letters that Inter does not have. They show as an empty box.
    #[cfg(test)]
    pub unknown: usize,
}

pub fn line(text: &str, weight: Weight, size: f64) -> Line {
    let face = &FACES[weight as usize];
    let font = outlines();
    let mut buffer = Buffer::new();
    buffer.push_str(text);
    buffer.guess_segment_properties();
    let font_now = ShaperFont::new(&face.shaped);
    let shaped = shape(&font_now, &mut buffer, ShapeOptions::new());
    debug_assert!(shaped.is_ok(), "{text:?} cannot be shaped");
    let unit = size / f64::from(face.shaped.units_per_em());
    let glyphs = font.outline_glyphs();
    let (mut path, mut x) = (BezPath::new(), 0.);
    for (glyph, at) in buffer.glyph_infos().iter().zip(buffer.glyph_positions()) {
        let id = GlyphId::new(glyph.glyph_id);
        if let Some(outline) = glyphs.get(id) {
            let left = x + f64::from(at.x_offset) * unit;
            let pen = &mut Pen {
                path: &mut path,
                place: Affine::translate((left, -f64::from(at.y_offset) * unit))
                    * Affine::scale(unit),
            };
            let settings = DrawSettings::unhinted(Size::unscaled(), &face.location);
            // A glyph of the font that is part of the program always draws.
            let _ = outline.draw(settings, pen);
        }
        x += f64::from(at.x_advance) * unit;
    }
    Line {
        path,
        width: x,
        #[cfg(test)]
        unknown: buffer
            .glyph_infos()
            .iter()
            .filter(|g| g.glyph_id == 0)
            .count(),
    }
}

pub fn width(text: &str, weight: Weight, size: f64) -> f64 {
    line(text, weight, size).width
}

/// The text cut to a width, with a sign that it goes on. Names that differ at
/// their end, as model names do, lose their middle.
pub fn fitted(text: &str, weight: Weight, size: f64, room: f64) -> String {
    if width(text, weight, size) <= room {
        return text.to_owned();
    }
    let letters: Vec<char> = text.chars().collect();
    let cut = |keep: usize| -> String {
        let end = keep / 2;
        let start = &letters[..keep - end];
        let end = &letters[letters.len() - end..];
        start.iter().chain(&['…']).chain(end).collect()
    };
    let (mut fits, mut over) = (0, letters.len());
    while fits + 1 < over {
        let half = (fits + over) / 2;
        if width(&cut(half), weight, size) <= room {
            fits = half;
        } else {
            over = half;
        }
    }
    cut(fits)
}

/// A name in up to three lines, broken after the signs that such names are made
/// of. Only what does not fit into those loses its middle.
pub fn broken(text: &str, weight: Weight, size: f64, room: f64) -> Vec<String> {
    const MOST: usize = 3;
    let fits = |text: &str| width(text.trim_end(), weight, size) <= room;
    let mut lines = vec![String::new()];
    let mut rest = text;
    while !rest.is_empty() {
        let end = rest.find([' ', '/', '-', ':', '_']);
        let mut end = end.map_or(rest.len(), |end| end + 1);
        if !fits(&rest[..end]) {
            // A long name without any of these signs would lose its end, which
            // may be all that tells it from another one.
            let ends = rest[..end].char_indices().map(|(at, c)| at + c.len_utf8());
            let most = ends.take_while(|end| fits(&rest[..*end])).last();
            let most = most.unwrap_or(end);
            end = rest[..most].rfind('.').map_or(most, |dot| dot + 1);
        }
        let (piece, more) = rest.split_at(end);
        let n = lines.len();
        let line = &mut lines[n - 1];
        if line.is_empty() || fits(&format!("{line}{piece}")) {
            line.push_str(piece);
        } else if n < MOST {
            lines.push(piece.into());
        } else {
            line.push_str(rest);
            break;
        }
        rest = more;
    }
    lines
        .iter()
        .map(|line| fitted(line.trim_end(), weight, size, room))
        .collect()
}

/// The text in lines of at most this width, broken between words. A word that
/// is too long for a line alone is cut.
pub fn wrapped(text: &str, weight: Weight, size: f64, room: f64) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in text.split(' ') {
        let longer = lines.last().map(|line| format!("{line} {word}"));
        match longer {
            Some(longer) if width(&longer, weight, size) <= room => {
                if let Some(last) = lines.last_mut() {
                    *last = longer;
                }
            }
            _ => lines.push(fitted(word, weight, size, room)),
        }
    }
    lines
}

/// The same number of lines, broken where they come out about equally long.
/// A last line of one word reads as a mistake.
pub fn balanced(text: &str, weight: Weight, size: f64, room: f64) -> Vec<String> {
    let lines = wrapped(text, weight, size, room);
    if lines.len() < 2 {
        return lines;
    }
    // A narrower line would cut a word that fits into this one.
    let words = text.split(' ').map(|word| width(word, weight, size));
    let widest = words.fold(room / 2., f64::max);
    let (mut narrow, mut wide) = (widest.min(room), room);
    while wide - narrow > 8. {
        let half = (narrow + wide) / 2.;
        if wrapped(text, weight, size, half).len() > lines.len() {
            narrow = half;
        } else {
            wide = half;
        }
    }
    wrapped(text, weight, size, wide)
}
