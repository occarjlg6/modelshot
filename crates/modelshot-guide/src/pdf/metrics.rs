//! The letters of the PDF. Every reader has Helvetica and Courier or a twin
//! with the same widths, so the file needs no typeface inside. The widths
//! come from the metrics that Adobe published for the standard fonts, in
//! thousandths of the type size. They cover the letters of the languages of
//! western Europe, so a translation of the manual can be printed as well.
//!
//! Only the widths of Helvetica and Helvetica-Bold were taken, and arranged as
//! Rust arrays. The terms of the files that they come from:
//!
//! Copyright (c) 1985, 1987, 1989, 1990, 1997 Adobe Systems Incorporated. All
//! Rights Reserved.
//!
//! This file and the 14 PostScript(R) AFM files it accompanies may be used,
//! copied, and distributed for any purpose and without charge, with or without
//! modification, provided that all copyright notices are retained; that the AFM
//! files are not distributed without this file; that all modifications to this
//! file or any of the AFM files are prominently noted in the modified file(s);
//! and that this paragraph is not modified. Adobe Systems has no responsibility
//! or obligation to support the use of the AFM files.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Font {
    Regular,
    Bold,
    Mono,
}

/// From the space to the tilde.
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

/// From the space that does not break to the letter ÿ. Their bytes in the file
/// are their numbers in Unicode.
const REGULAR_ACCENTS: [u16; 96] = [
    278, 333, 556, 556, 556, 556, 260, 556, 333, 737, 370, 556, 584, 333, 737, 333, 400, 584, 333,
    333, 333, 556, 537, 278, 333, 333, 365, 556, 834, 834, 834, 611, 667, 667, 667, 667, 667, 667,
    1000, 722, 667, 667, 667, 667, 278, 278, 278, 278, 722, 722, 778, 778, 778, 778, 778, 584, 778,
    722, 722, 722, 722, 667, 667, 611, 556, 556, 556, 556, 556, 556, 889, 500, 556, 556, 556, 556,
    278, 278, 278, 278, 556, 556, 556, 556, 556, 556, 556, 584, 611, 556, 556, 556, 556, 500, 556,
    500,
];

const BOLD_ACCENTS: [u16; 96] = [
    278, 333, 556, 556, 556, 556, 280, 556, 333, 737, 370, 556, 584, 333, 737, 333, 400, 584, 333,
    333, 333, 611, 556, 278, 333, 333, 365, 556, 834, 834, 834, 611, 722, 722, 722, 722, 722, 722,
    1000, 722, 667, 667, 667, 667, 278, 278, 278, 278, 722, 722, 778, 778, 778, 778, 778, 584, 778,
    722, 722, 722, 722, 667, 667, 611, 556, 556, 556, 556, 556, 556, 889, 556, 556, 556, 556, 556,
    278, 278, 278, 278, 611, 611, 611, 611, 611, 611, 611, 584, 611, 611, 611, 611, 611, 556, 611,
    556,
];

/// The other signs: their byte in the encoding of the file, and their width in
/// the regular and the bold letters.
const OTHERS: [(char, u8, u16, u16); 20] = [
    ('€', 0x80, 556, 556),
    ('„', 0x84, 333, 500),
    ('…', 0x85, 1000, 1000),
    ('‹', 0x8b, 333, 333),
    ('›', 0x9b, 333, 333),
    ('Š', 0x8a, 667, 667),
    ('š', 0x9a, 500, 556),
    ('Œ', 0x8c, 1000, 1000),
    ('œ', 0x9c, 944, 944),
    ('Ž', 0x8e, 611, 611),
    ('ž', 0x9e, 500, 500),
    ('Ÿ', 0x9f, 667, 667),
    ('‘', 0x91, 222, 278),
    ('’', 0x92, 222, 278),
    ('“', 0x93, 333, 500),
    ('”', 0x94, 333, 500),
    ('•', 0x95, 350, 350),
    ('–', 0x96, 556, 556),
    ('—', 0x97, 1000, 1000),
    ('™', 0x99, 1000, 1000),
];

/// The byte of a character in the file, or nothing when the standard letters
/// do not have it. The tests keep such a character out of the manual.
pub fn byte(c: char) -> Option<u8> {
    let c = plain(c);
    if (' '..='~').contains(&c) || ('\u{a0}'..='ÿ').contains(&c) {
        return u8::try_from(c).ok();
    }
    OTHERS.iter().find(|o| o.0 == c).map(|o| o.1)
}

pub fn width(text: &str, font: Font, size: f32) -> f32 {
    let units: u32 = text.chars().map(|c| u32::from(advance(c, font))).sum();
    units as f32 * size / 1000.
}

/// What the standard letters have in the place of two signs: the wide space
/// for the narrow one that French puts before a question mark, and a dash for
/// the minus of a number.
fn plain(c: char) -> char {
    match c {
        '\u{202f}' => '\u{a0}',
        '\u{2212}' => '–',
        c => c,
    }
}

fn advance(c: char, font: Font) -> u16 {
    let c = plain(c);
    if font == Font::Mono {
        return 600;
    }
    let bold = font == Font::Bold;
    let (from, widths) = match c {
        ' '..='~' => (' ', if bold { &BOLD[..] } else { &REGULAR[..] }),
        '\u{a0}'..='ÿ' if bold => ('\u{a0}', &BOLD_ACCENTS[..]),
        '\u{a0}'..='ÿ' => ('\u{a0}', &REGULAR_ACCENTS[..]),
        _ => {
            let other = OTHERS.iter().find(|o| o.0 == c);
            return other.map_or(556, |o| if bold { o.3 } else { o.2 });
        }
    };
    widths[c as usize - from as usize]
}
