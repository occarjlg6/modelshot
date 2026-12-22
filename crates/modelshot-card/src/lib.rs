//! A result as one picture that somebody can post. This crate only draws: it
//! gets finished words and signs and gives back pixels. What a picture may
//! say is decided by `modelshot-engine`, in `share.rs`.
//!
//! The picture has to stand alone, because it is copied, cropped and passed on
//! without the text around it. So the count of questions, the certainty and
//! the word "simulated" are parts of the drawing and no option hides them.
mod canvas;
mod draw;
mod font;
#[cfg(test)]
mod tests;

pub use canvas::Ink;
pub use draw::{DARK, LIGHT, Palette};
pub use font::{INTER, INTER_LICENSE, known};

/// What one square says about one answer. The same signs as on the map of the
/// application.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Sign {
    Lower,
    Higher,
    Full,
    Below,
    /// The content was right and the required format was not met.
    Format,
    /// No grade, so neither right nor wrong.
    Open,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Way {
    Lower,
    Higher,
    Same,
}

/// A line of the table: a kind of question, and its answers in each column.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Row {
    /// Empty when the kinds have no name to show.
    pub name: String,
    pub cells: Vec<Vec<Sign>>,
}

/// One set of questions with its score.
#[derive(Clone, Debug, PartialEq)]
pub struct Column {
    pub name: String,
    /// Such as `100%`, or `100% → 68%` in a comparison.
    pub score: String,
    /// What stands beside the score, such as how many answers it rests on.
    pub detail: String,
}

/// The change between two runs on a scale around zero, in points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Range {
    pub change: f64,
    pub low: f64,
    pub high: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    /// Such as `−32 points`.
    pub text: String,
    pub way: Way,
    /// A change that chance explains well has no color.
    pub clear: bool,
    pub range: Option<(Range, String)>,
}

/// Everything a picture says, in the order it says it.
#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    /// One model, or the models of both runs.
    pub names: Vec<String>,
    /// Scripted answers of no model. Drawn beside the names, where it cannot
    /// be cropped without them.
    pub simulated: bool,
    pub title: String,
    pub detail: String,
    pub columns: Vec<Column>,
    pub change: Option<Change>,
    pub rows: Vec<Row>,
    /// What each sign means and how many answers have it.
    pub legend: Vec<(Sign, String)>,
    /// How it was measured, one line each.
    pub facts: Vec<String>,
    pub date: String,
    /// The version of the application that measured it. The questions of the
    /// built-in benchmarks can change with it.
    pub version: String,
}

/// Red, green, blue and alpha, row by row from the top.
#[derive(Clone, Debug)]
pub struct Picture {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u8>,
}

/// How many pixels wide a shared picture is. Letters stay sharp on dense
/// screens and after a network has made the picture smaller.
pub const WIDTH: u16 = 1920;

impl Card {
    /// How wide and how tall the picture is, in units of its own.
    pub fn size(&self) -> (f32, f32) {
        let (_, size) = draw::arrange(self, &LIGHT);
        (size.0 as f32, size.1 as f32)
    }

    /// The picture in this many pixels across. Everything stands in the same
    /// place at any size, so a small one shows what a large one will.
    pub fn draw(&self, palette: &Palette, width: u16) -> Picture {
        let (canvas, size) = draw::arrange(self, palette);
        let scale = f64::from(width.max(1)) / size.0;
        let (width, height, pixels) = canvas.paint(size, scale, palette.page);
        Picture {
            width: width.into(),
            height: height.into(),
            pixels,
        }
    }
}

impl Picture {
    /// The picture as a file. It carries no date, name or place, only the
    /// pixels, so nothing leaves with it that cannot be seen.
    pub fn png(&self) -> Result<Vec<u8>, png::EncodingError> {
        // No pixel is transparent, so three channels say it all.
        let opaque: Vec<u8> = self
            .pixels
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|p| [p[0], p[1], p[2]])
            .collect();
        let mut file = Vec::new();
        let (width, height) = (self.width as u32, self.height as u32);
        let mut encoder = png::Encoder::new(&mut file, width, height);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_source_srgb(png::SrgbRenderingIntent::Perceptual);
        let mut writer = encoder.write_header()?;
        writer.write_image_data(&opaque)?;
        writer.finish()?;
        Ok(file)
    }
}
