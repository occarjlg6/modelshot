//! The letters of the PDF. Every reader has Helvetica and Courier or a twin
//! with the same widths, so the file needs no typeface inside. The widths
//! come from the metrics that Adobe published for the standard fonts, in
//! thousandths of the type size, from the space to the tilde.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Font {
    Regular,
    Bold,
    Mono,
}

const REGULAR: [u16; 95] = [
    278, 278, 355, 556, 556, 889, 667, 191, 333, 333, 389, 584, 278, 333, 278, 278, 556, 556, 556,
    556, 556, 556, 556, 556, 556, 556, 278, 278, 584, 584, 584, 556, 1015, 667, 667, 722, 722, 667,
    611, 778, 722, 278, 500, 667, 556, 833, 722, 778, 667, 778, 722, 667, 611, 722, 667, 944, 667,
    667, 611, 278, 278, 278, 469, 556, 333, 556, 556, 500, 556, 556, 278, 556, 556, 222, 222, 500,
    222, 833, 556, 556, 556, 556, 333, 500, 278, 556, 500, 722, 500, 500, 500, 334, 260, 334, 584,
];

const BOLD: [u16; 95] = [
    278, 333, 474, 556, 556, 889, 722, 238, 333, 333, 389, 584, 278, 333, 278, 278, 556, 556, 556,
    556, 556, 556, 556, 556, 556, 556, 333, 333, 584, 584, 584, 611, 975, 722, 722, 722, 722, 667,
    611, 778, 722, 278, 556, 722, 611, 833, 722, 778, 667, 778, 722, 667, 611, 722, 667, 944, 667,
    667, 611, 333, 278, 333, 584, 556, 333, 556, 611, 556, 611, 556, 333, 611, 611, 278, 278, 556,
    278, 889, 611, 611, 611, 611, 389, 556, 333, 611, 556, 778, 556, 556, 500, 389, 280, 389, 584,
];

/// The other signs the manual may use: their byte in the encoding of the
/// file, and their width in the regular and the bold letters.
const OTHERS: [(char, u8, u16, u16); 12] = [
    ('…', 0x85, 1000, 1000),
    ('‘', 0x91, 222, 278),
    ('’', 0x92, 222, 278),
    ('“', 0x93, 333, 500),
    ('”', 0x94, 333, 500),
    ('•', 0x95, 350, 350),
    ('–', 0x96, 556, 556),
    ('—', 0x97, 1000, 1000),
    ('©', 0xa9, 737, 737),
    ('±', 0xb1, 584, 584),
    ('·', 0xb7, 278, 278),
    ('×', 0xd7, 584, 584),
];

/// The byte of a character in the file, or nothing when the standard letters
/// do not have it. The tests keep such a character out of the manual.
pub fn byte(c: char) -> Option<u8> {
    if (' '..='~').contains(&c) {
        return Some(c as u8);
    }
    OTHERS.iter().find(|o| o.0 == c).map(|o| o.1)
}

pub fn width(text: &str, font: Font, size: f32) -> f32 {
    let units: u32 = text.chars().map(|c| u32::from(advance(c, font))).sum();
    units as f32 * size / 1000.
}

fn advance(c: char, font: Font) -> u16 {
    if font == Font::Mono {
        return 600;
    }
    if (' '..='~').contains(&c) {
        let at = c as usize - ' ' as usize;
        return if font == Font::Bold {
            BOLD[at]
        } else {
            REGULAR[at]
        };
    }
    let other = OTHERS.iter().find(|o| o.0 == c);
    match (other, font) {
        (Some(o), Font::Bold) => o.3,
        (Some(o), _) => o.2,
        (None, _) => 556,
    }
}
