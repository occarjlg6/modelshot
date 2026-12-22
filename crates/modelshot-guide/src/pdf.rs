//! The manual as a PDF, to print, to keep or to read on another device.
//!
//! The application writes the file itself, so it always describes the version
//! that is running and needs neither a network nor another program. Contents,
//! links and bookmarks lead to the same sections as in the application. Every
//! section is also a named destination, so `manual.pdf#nameddest=seed` opens
//! at Seed in the readers that support it.
mod metrics;

use crate::{Block, Manual, Span};
use metrics::{Font, byte, width};
use std::collections::BTreeMap;
use std::fmt::Write;

/// A4 in points.
const PAGE: (f32, f32) = (595., 842.);
const LEFT: f32 = 68.;
const RIGHT: f32 = PAGE.0 - 68.;
const TOP: f32 = PAGE.1 - 74.;
const BOTTOM: f32 = 72.;

const BODY: f32 = 10.;
const LINE: f32 = 14.6;
const CELL: f32 = 8.8;
const CELL_LINE: f32 = 12.2;

type Color = (u8, u8, u8);
const INK: Color = (0x0f, 0x1a, 0x17);
const QUIET: Color = (0x5c, 0x6b, 0x66);
const ACCENT: Color = (0x0d, 0x76, 0x63);
const RULE: Color = (0xd6, 0xde, 0xda);
const WELL: Color = (0xf3, 0xf6, 0xf4);
const WARN: Color = (0xa8, 0x6f, 0x06);
const WARN_WELL: Color = (0xfc, 0xf5, 0xe5);
const MINT: Color = (0xbf, 0xea, 0xd8);
const DEEP: Color = (0x13, 0x2e, 0x2d);

/// A run of letters that look the same, and where a click on them leads.
#[derive(Clone)]
struct Piece {
    text: String,
    font: Font,
    size: f32,
    color: Color,
    target: Option<String>,
}

impl Piece {
    fn new(text: impl Into<String>, font: Font, size: f32, color: Color) -> Self {
        Self {
            text: text.into(),
            font,
            size,
            color,
            target: None,
        }
    }

    fn width(&self) -> f32 {
        width(&self.text, self.font, self.size)
    }
}

/// Formatted text as pieces of one size.
fn pieces(spans: &[Span], size: f32, color: Color) -> Vec<Piece> {
    let of = |span: &Span| match span {
        Span::Text(text) => Piece::new(text, Font::Regular, size, color),
        Span::Bold(text) => Piece::new(text, Font::Bold, size, color),
        // The letters of Courier look larger than their neighbors.
        Span::Code(text) => Piece::new(text, Font::Mono, size * 0.94, color),
        Span::Link { text, target } => Piece {
            target: Some(target.clone()),
            ..Piece::new(text, Font::Regular, size, ACCENT)
        },
    };
    spans.iter().map(of).collect()
}

/// Break text into lines that fit. A word wider than a line, such as a long
/// path, is cut where the line ends.
fn wrap(pieces: &[Piece], room: f32) -> Vec<Vec<Piece>> {
    let mut lines: Vec<Vec<Piece>> = vec![Vec::new()];
    let mut used = 0.;
    // A word can be made of several pieces, as in "**Tools**," with a comma.
    let mut word: Vec<Piece> = Vec::new();
    let mut place = |word: &mut Vec<Piece>, used: &mut f32| {
        let wide: f32 = word.iter().map(Piece::width).sum();
        let ink: f32 = wide - trailing(word);
        if *used > 0. && *used + ink > room {
            lines.push(Vec::new());
            *used = 0.;
        }
        for piece in word.drain(..) {
            if ink <= room {
                *used += piece.width();
                join(&mut lines, piece);
                continue;
            }
            for c in piece.text.chars() {
                let one = Piece {
                    text: c.into(),
                    ..piece.clone()
                };
                if *used + one.width() > room {
                    lines.push(Vec::new());
                    *used = 0.;
                }
                *used += one.width();
                join(&mut lines, one);
            }
        }
    };
    for piece in pieces {
        for part in piece.text.split_inclusive(' ') {
            word.push(Piece {
                text: part.into(),
                ..piece.clone()
            });
            if part.ends_with(' ') {
                place(&mut word, &mut used);
            }
        }
    }
    place(&mut word, &mut used);
    lines
}

/// The space at the end of a word, which may stand outside the line.
fn trailing(word: &[Piece]) -> f32 {
    word.last().map_or(0., |last| {
        let ink = last.text.trim_end();
        last.width() - width(ink, last.font, last.size)
    })
}

fn join(lines: &mut [Vec<Piece>], piece: Piece) {
    let Some(line) = lines.last_mut() else {
        return;
    };
    match line.last_mut() {
        Some(last)
            if last.font == piece.font
                && last.color == piece.color
                && last.size == piece.size
                && last.target == piece.target =>
        {
            last.text.push_str(&piece.text);
        }
        _ => line.push(piece),
    }
}

#[derive(Default)]
struct Page {
    ops: String,
    links: Vec<([f32; 4], String)>,
    /// The chapter named at the foot of the page.
    chapter: String,
}

impl Page {
    fn fill(&mut self, [x, y, w, h]: [f32; 4], (r, g, b): Color) {
        let c = |v: u8| f32::from(v) / 255.;
        let _ = writeln!(
            self.ops,
            "{:.3} {:.3} {:.3} rg {x:.2} {y:.2} {w:.2} {h:.2} re f",
            c(r),
            c(g),
            c(b)
        );
    }

    /// A line of text on its baseline. Returns where it ends.
    fn text(&mut self, mut x: f32, y: f32, line: &[Piece]) -> f32 {
        for piece in line {
            let (r, g, b) = piece.color;
            let c = |v: u8| f32::from(v) / 255.;
            let font = match piece.font {
                Font::Regular => "F1",
                Font::Bold => "F2",
                Font::Mono => "F3",
            };
            let _ = writeln!(
                self.ops,
                "BT {:.3} {:.3} {:.3} rg /{font} {:.2} Tf {x:.2} {y:.2} Td ({}) Tj ET",
                c(r),
                c(g),
                c(b),
                piece.size,
                escaped(&piece.text)
            );
            let wide = piece.width();
            if let Some(target) = &piece.target {
                let ink = width(piece.text.trim_end(), piece.font, piece.size);
                let area = [x, y - piece.size * 0.25, x + ink, y + piece.size * 0.8];
                self.links.push((area, target.clone()));
            }
            x += wide;
        }
        x
    }
}

/// Text between the parentheses of a PDF string.
fn escaped(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        match byte(c).unwrap_or(b'?') {
            b @ (b'(' | b')' | b'\\') => {
                out.push('\\');
                out.push(char::from(b));
            }
            b if b.is_ascii() => out.push(char::from(b)),
            b => {
                let _ = write!(out, "\\{b:03o}");
            }
        }
    }
    out
}

/// A text that the reader shows outside of the pages, such as a bookmark. Those
/// have an encoding of their own, so an accent is written in Unicode.
fn label(text: &str) -> String {
    if text.is_ascii() {
        return format!("({})", escaped(text));
    }
    let mut out = String::from("<FEFF");
    for unit in text.encode_utf16() {
        let _ = write!(out, "{unit:04X}");
    }
    out + ">"
}

/// Fills pages from top to bottom.
struct Writer {
    pages: Vec<Page>,
    y: f32,
    chapter: String,
    /// Where each address landed: a page and a height.
    places: BTreeMap<String, (usize, f32)>,
}

impl Writer {
    fn new() -> Self {
        Self {
            pages: vec![Page::default()],
            y: TOP,
            chapter: String::new(),
            places: BTreeMap::new(),
        }
    }

    fn page(&mut self) -> &mut Page {
        if self.pages.is_empty() {
            self.pages.push(Page::default());
        }
        let last = self.pages.len() - 1;
        &mut self.pages[last]
    }

    fn turn(&mut self) {
        let page = Page {
            chapter: self.chapter.clone(),
            ..Default::default()
        };
        self.pages.push(page);
        self.y = TOP;
    }

    /// Move to a new page when this much no longer fits.
    fn need(&mut self, height: f32) {
        if self.y - height < BOTTOM {
            self.turn();
        }
    }

    fn mark(&mut self, address: &str) {
        let at = (self.pages.len() - 1, self.y);
        self.places.insert(address.to_owned(), at);
    }

    fn lines(&mut self, x: f32, lines: &[Vec<Piece>], step: f32) {
        for (i, line) in lines.iter().enumerate() {
            // No line of a paragraph stands alone at the end of a page.
            let rest = lines.len() - i;
            self.need(if i == 0 && rest > 1 { 2. * step } else { step });
            let y = self.y - step + step * 0.28;
            self.page().text(x, y, line);
            self.y -= step;
        }
    }

    fn paragraph(&mut self, spans: &[Span]) {
        let lines = wrap(&pieces(spans, BODY, INK), RIGHT - LEFT);
        self.lines(LEFT, &lines, LINE);
        self.y -= 6.;
    }

    fn items(&mut self, items: &[Vec<Span>], numbered: bool) {
        const INDENT: f32 = 18.;
        for (i, item) in items.iter().enumerate() {
            let lines = wrap(&pieces(item, BODY, INK), RIGHT - LEFT - INDENT);
            self.need(LINE * lines.len().min(2) as f32);
            let sign = if numbered {
                format!("{}.", i + 1)
            } else {
                "•".into()
            };
            let y = self.y - LINE + LINE * 0.28;
            let sign = Piece::new(sign, Font::Regular, BODY, QUIET);
            self.page().text(LEFT + 3., y, &[sign]);
            self.lines(LEFT + INDENT, &lines, LINE);
            self.y -= 2.5;
        }
        self.y -= 4.;
    }

    fn table(&mut self, head: &[Vec<Span>], rows: &[Vec<Vec<Span>>]) {
        const PAD: f32 = 7.;
        let widths = columns(head, rows, RIGHT - LEFT);
        let draw = |w: &mut Self, row: &[Vec<Span>], header: bool| {
            let cells: Vec<Vec<Vec<Piece>>> = row
                .iter()
                .zip(&widths)
                .map(|(cell, wide)| {
                    let mut pieces = pieces(cell, CELL, INK);
                    if header {
                        for piece in &mut pieces {
                            piece.font = Font::Bold;
                            piece.color = QUIET;
                        }
                    }
                    wrap(&pieces, wide - 2. * PAD)
                })
                .collect();
            let tall = cells.iter().map(Vec::len).max().unwrap_or(1) as f32;
            let height = tall * CELL_LINE + 2. * 4.5;
            let broken = w.y - height < BOTTOM;
            w.need(height);
            let y = w.y;
            let page = w.page();
            if header {
                page.fill([LEFT, y - height, RIGHT - LEFT, height], WELL);
            }
            let mut x = LEFT;
            for (cell, wide) in cells.iter().zip(&widths) {
                let mut line_y = y - 4.5 - CELL_LINE * 0.74;
                for line in cell {
                    page.text(x + PAD, line_y, line);
                    line_y -= CELL_LINE;
                }
                x += wide;
            }
            page.fill([LEFT, y - height, RIGHT - LEFT, 0.6], RULE);
            w.y -= height;
            broken
        };
        self.y -= 2.;
        // The header stays with its first row.
        self.need(4. * CELL_LINE + 18.);
        draw(self, head, true);
        for row in rows {
            // A header is repeated where a table goes on.
            let height = row
                .iter()
                .zip(&widths)
                .map(|(cell, wide)| wrap(&pieces(cell, CELL, INK), wide - 2. * PAD).len())
                .max()
                .unwrap_or(1) as f32
                * CELL_LINE
                + 9.;
            if self.y - height < BOTTOM {
                self.turn();
                draw(self, head, true);
            }
            draw(self, row, false);
        }
        self.y -= 11.;
    }

    fn blocks(&mut self, blocks: &[Block]) {
        for (i, block) in blocks.iter().enumerate() {
            self.need(opening(&blocks[i..]));
            self.block(block);
        }
    }

    fn block(&mut self, block: &Block) {
        match block {
            Block::Paragraph(spans) => self.paragraph(spans),
            Block::Bullets(items) => self.items(items, false),
            Block::Steps(items) => self.items(items, true),
            Block::Table { head, rows } => self.table(head, rows),
            Block::Warning(spans) => {
                let lines = wrap(&pieces(spans, BODY, INK), RIGHT - LEFT - 26.);
                let height = lines.len() as f32 * LINE + 14.;
                self.need(height);
                let y = self.y - height;
                let page = self.page();
                page.fill([LEFT, y, RIGHT - LEFT, height], WARN_WELL);
                page.fill([LEFT, y, 3., height], WARN);
                self.y -= 7.;
                self.lines(LEFT + 14., &lines, LINE);
                self.y -= 7. + 8.;
            }
            Block::Code(text) => {
                const SIZE: f32 = 8.6;
                const STEP: f32 = 12.;
                let mut lines = Vec::new();
                for line in text.lines() {
                    let piece = Piece::new(line, Font::Mono, SIZE, INK);
                    lines.extend(wrap(&[piece], RIGHT - LEFT - 20.));
                }
                let height = lines.len() as f32 * STEP + 14.;
                // A block taller than a page starts where it is and runs on.
                self.need(height.min(TOP - BOTTOM));
                let y = self.y - height;
                self.page().fill([LEFT, y, RIGHT - LEFT, height], WELL);
                self.y -= 7.;
                self.lines(LEFT + 10., &lines, STEP);
                self.y -= 7. + 8.;
            }
        }
    }

    fn body(manual: &Manual) -> Self {
        let mut w = Self::new();
        for (i, chapter) in manual.chapters.iter().enumerate() {
            w.chapter.clone_from(&chapter.title);
            if i > 0 {
                w.turn();
            } else {
                w.page().chapter.clone_from(&chapter.title);
            }
            w.mark(&chapter.address);
            let title = Piece::new(&chapter.title, Font::Bold, 23., INK);
            w.y -= 20.;
            let y = w.y;
            w.page().text(LEFT, y, &[title]);
            w.y -= 14.;
            let y = w.y;
            w.page().fill([LEFT, y, 34., 2.4], ACCENT);
            w.y -= 18.;
            w.blocks(&chapter.intro);
            for (n, section) in chapter.sections.iter().enumerate() {
                if n > 0 {
                    w.y -= 12.;
                }
                // A heading never ends a page.
                w.need(22. + opening(&section.blocks).max(3. * LINE));
                w.mark(&section.address);
                let title = Piece::new(&section.title, Font::Bold, 13.5, INK);
                let y = w.y - 13.;
                w.page().text(LEFT, y, &[title]);
                w.y -= 22.;
                w.blocks(&section.blocks);
            }
        }
        w
    }

    /// The first page and the contents. The body has to be laid out first,
    /// because its pages are what the contents count.
    fn front(manual: &Manual, version: &str, body: &Self) -> Vec<Page> {
        // The length does not depend on the numbers, so a first try gives it.
        let draft = Self::contents(manual, version, body, 0);
        Self::contents(manual, version, body, draft.len())
    }

    fn contents(manual: &Manual, version: &str, body: &Self, before: usize) -> Vec<Page> {
        let mut w = Self::new();
        w.cover(manual, version);
        w.chapter = manual.language.contents.into();
        w.turn();
        w.y -= 20.;
        let y = w.y;
        let title = Piece::new(manual.language.contents, Font::Bold, 23., INK);
        w.page().text(LEFT, y, &[title]);
        w.y -= 24.;
        for chapter in &manual.chapters {
            let named = std::iter::once((&chapter.title, &chapter.address, true));
            let sections = chapter
                .sections
                .iter()
                .map(|s| (&s.title, &s.address, false));
            for (title, address, strong) in named.chain(sections) {
                let (font, step, x, color) = if strong {
                    (Font::Bold, 17., LEFT, INK)
                } else {
                    (Font::Regular, 14.4, LEFT + 14., QUIET)
                };
                if strong {
                    w.y -= 7.;
                    // A chapter takes at least two of its sections along.
                    w.need(step + 29.);
                }
                w.need(step);
                let page = body.places.get(address).map_or(0, |p| p.0) + before + 1;
                let number = Piece::new(page.to_string(), font, BODY, color);
                w.y -= step;
                let y = w.y + 4.;
                let entry = Piece {
                    target: Some(format!("#{address}")),
                    ..Piece::new(title, font, BODY, color)
                };
                let end = w.page().text(x, y, &[entry]);
                let start = RIGHT - number.width();
                w.page().text(start, y, &[number]);
                // A dotted line leads the eye to the number.
                let mut dot = (end / 5.).ceil() * 5. + 5.;
                while dot < start - 6. {
                    w.page().fill([dot, y, 0.8, 0.8], RULE);
                    dot += 5.;
                }
            }
        }
        w.pages
    }

    fn cover(&mut self, manual: &Manual, version: &str) {
        let page = self.page();
        page.fill([0., PAGE.1 - 12., PAGE.0, 12.], MINT);
        // The mark of the application, on its grid of 26.
        let (x, y, unit) = (LEFT, 560., 3.);
        page.fill([x, y, 26. * unit, 26. * unit], MINT);
        let at = |px: f32, py: f32| (x + px * unit, y + (26. - py) * unit);
        let c = |v: u8| f32::from(v) / 255.;
        let _ = write!(
            page.ops,
            "{:.3} {:.3} {:.3} RG {:.2} w 0 J 1 j",
            c(DEEP.0),
            c(DEEP.1),
            c(DEEP.2),
            2.6 * unit
        );
        for (i, (px, py)) in [(6.5, 18.5), (6.5, 8.), (13., 15.), (19.5, 8.), (19.5, 18.5)]
            .into_iter()
            .enumerate()
        {
            let (px, py) = at(px, py);
            let step = if i == 0 { "m" } else { "l" };
            let _ = write!(page.ops, " {px:.2} {py:.2} {step}");
        }
        page.ops.push_str(" S\n");
        let name = Piece::new(&manual.title, Font::Bold, 34., INK);
        page.text(LEFT, 490., &[name]);
        let edition = format!("{} {version}", manual.language.version);
        page.text(
            LEFT,
            464.,
            &[Piece::new(edition, Font::Regular, 13., QUIET)],
        );
        self.y = 420.;
        for block in &manual.intro {
            self.block(block);
        }
    }
}

/// Share the room of a table among its columns. A narrow column keeps what
/// it needs and the wide ones divide the rest by how much they hold.
fn columns(head: &[Vec<Span>], rows: &[Vec<Vec<Span>>], room: f32) -> Vec<f32> {
    let count = head.len().max(1);
    let mut wants = vec![0_f32; count];
    let mut least = vec![0_f32; count];
    for (n, row) in std::iter::once(head)
        .chain(rows.iter().map(Vec::as_slice))
        .enumerate()
    {
        for (i, cell) in row.iter().enumerate().take(count) {
            let mut cell = pieces(cell, CELL, INK);
            if n == 0 {
                cell.iter_mut().for_each(|p| p.font = Font::Bold);
            }
            let all: f32 = cell.iter().map(Piece::width).sum();
            wants[i] = wants[i].max(all + 15.);
            for piece in &cell {
                for word in piece.text.split(' ') {
                    let wide = width(word, piece.font, piece.size).min(150.);
                    least[i] = least[i].max(wide + 15.);
                }
            }
        }
    }
    let total: f32 = wants.iter().sum();
    if total <= room {
        // Everything fits on one line, so the last column takes what is left.
        if let Some(last) = wants.last_mut() {
            *last += room - total;
        }
        return wants;
    }
    let floor: f32 = least.iter().sum();
    let spare = (room - floor).max(0.);
    // Long texts count by their root, or one of them would take everything.
    let pull: Vec<f32> = wants
        .iter()
        .zip(&least)
        .map(|(want, least)| (want - least).max(0.).sqrt())
        .collect();
    let pulls: f32 = pull.iter().sum::<f32>().max(1.);
    let mut widths: Vec<f32> = least
        .iter()
        .zip(&pull)
        .map(|(least, pull)| least + spare * pull / pulls)
        .collect();
    let scale = room / widths.iter().sum::<f32>().max(1.);
    widths.iter_mut().for_each(|w| *w *= scale);
    widths
}

/// The objects of a file, numbered from one as they are added.
#[derive(Default)]
struct Objects {
    bodies: Vec<Vec<u8>>,
}

impl Objects {
    /// Take a number for something that others refer to before it is known.
    fn reserve(&mut self) -> usize {
        self.bodies.push(Vec::new());
        self.bodies.len()
    }

    fn set(&mut self, number: usize, body: impl Into<Vec<u8>>) {
        if let Some(slot) = self.bodies.get_mut(number - 1) {
            *slot = body.into();
        }
    }

    fn add(&mut self, body: impl Into<Vec<u8>>) -> usize {
        let number = self.reserve();
        self.set(number, body);
        number
    }

    fn finish(self, root: usize, info: usize) -> Vec<u8> {
        // The second line tells programs that the file is not plain text.
        let mut file = b"%PDF-1.7\n%\xE2\xE3\xCF\xD3\n".to_vec();
        let mut starts = Vec::new();
        for (i, body) in self.bodies.iter().enumerate() {
            starts.push(file.len());
            file.extend(format!("{} 0 obj\n", i + 1).bytes());
            file.extend(body);
            file.extend(b"\nendobj\n");
        }
        let table = file.len();
        let size = starts.len() + 1;
        file.extend(format!("xref\n0 {size}\n0000000000 65535 f \n").bytes());
        for start in starts {
            file.extend(format!("{start:010} 00000 n \n").bytes());
        }
        file.extend(
            format!(
                "trailer\n<< /Size {size} /Root {root} 0 R /Info {info} 0 R >>\nstartxref\n{table}\n%%EOF\n"
            )
            .bytes(),
        );
        file
    }
}

/// The manual as a file. The same text and version always give the same
/// bytes, so a package can be built twice and compared.
pub fn pdf(manual: &Manual, version: &str) -> Vec<u8> {
    let body = Writer::body(manual);
    let front = Writer::front(manual, version, &body);
    let before = front.len();
    let places: BTreeMap<&String, (usize, f32)> = body
        .places
        .iter()
        .map(|(name, (page, y))| (name, (page + before, *y)))
        .collect();
    let mut pages = front;
    pages.extend(body.pages);

    let mut objects = Objects::default();
    let root = objects.reserve();
    let tree = objects.reserve();
    let fonts: Vec<usize> = ["Helvetica", "Helvetica-Bold", "Courier"]
        .iter()
        .map(|name| {
            objects.add(format!(
                "<< /Type /Font /Subtype /Type1 /BaseFont /{name} /Encoding /WinAnsiEncoding >>"
            ))
        })
        .collect();
    let numbers: Vec<usize> = pages.iter().map(|_| objects.reserve()).collect();
    let at = |place: &(usize, f32)| {
        let top = (place.1 + 14.).min(PAGE.1);
        format!("[{} 0 R /XYZ 0 {top:.0} 0]", numbers[place.0])
    };

    let count = pages.len();
    for (i, mut page) in pages.into_iter().enumerate() {
        if i > 0 {
            page.fill([LEFT, 50., RIGHT - LEFT, 0.6], RULE);
            let foot = |text: String| Piece::new(text, Font::Regular, 8., QUIET);
            let left = foot(format!("{}  ·  {}", manual.title, page.chapter));
            let right = foot(format!("{} {} {count}", i + 1, manual.language.of));
            page.text(LEFT, 37., &[left]);
            let start = RIGHT - right.width();
            page.text(start, 37., &[right]);
        }
        let links: Vec<String> = page
            .links
            .iter()
            .filter_map(|([x, y, right, top], target)| {
                let leads = match target.strip_prefix('#') {
                    Some(name) => format!("/Dest {}", at(places.get(&name.to_owned())?)),
                    None => format!("/A << /S /URI /URI ({}) >>", escaped(target)),
                };
                Some(format!(
                    "<< /Type /Annot /Subtype /Link /Border [0 0 0] /Rect [{x:.1} {y:.1} {right:.1} {top:.1}] {leads} >>"
                ))
            })
            .collect();
        let packed = miniz_oxide::deflate::compress_to_vec_zlib(page.ops.as_bytes(), 9);
        let mut stream = format!(
            "<< /Length {} /Filter /FlateDecode >>\nstream\n",
            packed.len()
        )
        .into_bytes();
        stream.extend(packed);
        stream.extend(b"\nendstream");
        let content = objects.add(stream);
        objects.set(
            numbers[i],
            format!(
                "<< /Type /Page /Parent {tree} 0 R /MediaBox [0 0 {} {}] /Contents {content} 0 R \
                 /Resources << /Font << /F1 {} 0 R /F2 {} 0 R /F3 {} 0 R >> >> /Annots [{}] >>",
                PAGE.0,
                PAGE.1,
                fonts[0],
                fonts[1],
                fonts[2],
                links.join(" ")
            ),
        );
    }
    let kids: Vec<String> = numbers.iter().map(|n| format!("{n} 0 R")).collect();
    objects.set(
        tree,
        format!(
            "<< /Type /Pages /Count {count} /Kids [{}] >>",
            kids.join(" ")
        ),
    );

    let outline = bookmarks(&mut objects, manual, &|name| {
        places.get(&name.to_owned()).map(&at)
    });
    let names: Vec<String> = places
        .iter()
        .map(|(name, place)| format!("({}) {}", escaped(name), at(place)))
        .collect();
    let names = objects.add(format!("<< /Names [{}] >>", names.join(" ")));
    objects.set(
        root,
        format!(
            "<< /Type /Catalog /Pages {tree} 0 R /Outlines {outline} 0 R /Names << /Dests {names} 0 R >> \
             /PageMode /UseOutlines /Lang ({}) /ViewerPreferences << /DisplayDocTitle true >> >>",
            manual.language.tag
        ),
    );
    let info = objects.add(format!(
        "<< /Title {} /Subject {} /Creator (Modelshot) >>",
        label(&manual.title),
        label(&format!("{} {version}", manual.language.version))
    ));
    objects.finish(root, info)
}

/// The tree a reader shows beside the pages: chapters, closed, with their
/// sections inside.
fn bookmarks(objects: &mut Objects, manual: &Manual, at: &dyn Fn(&str) -> Option<String>) -> usize {
    let outline = objects.reserve();
    let chapters: Vec<usize> = manual.chapters.iter().map(|_| objects.reserve()).collect();
    let entry = |title: &str, address: &str, parent: usize, i: usize, all: &[usize]| {
        let mut text = format!("<< /Title {} /Parent {parent} 0 R", label(title));
        if let Some(place) = at(address) {
            let _ = write!(text, " /Dest {place}");
        }
        if i > 0 {
            let _ = write!(text, " /Prev {} 0 R", all[i - 1]);
        }
        if let Some(next) = all.get(i + 1) {
            let _ = write!(text, " /Next {next} 0 R");
        }
        text
    };
    let ends = |all: &[usize]| match (all.first(), all.last()) {
        (Some(first), Some(last)) => format!(" /First {first} 0 R /Last {last} 0 R"),
        _ => String::new(),
    };
    for (i, chapter) in manual.chapters.iter().enumerate() {
        let sections: Vec<usize> = chapter.sections.iter().map(|_| objects.reserve()).collect();
        for (n, section) in chapter.sections.iter().enumerate() {
            let text = entry(&section.title, &section.address, chapters[i], n, &sections);
            objects.set(sections[n], format!("{text} >>"));
        }
        let text = entry(&chapter.title, &chapter.address, outline, i, &chapters);
        let inside = ends(&sections);
        // A negative count keeps the chapter closed.
        objects.set(
            chapters[i],
            format!("{text}{inside} /Count -{} >>", sections.len()),
        );
    }
    objects.set(
        outline,
        format!(
            "<< /Type /Outlines{} /Count {} >>",
            ends(&chapters),
            chapters.len()
        ),
    );
    outline
}

/// Whether the standard letters have a character.
#[cfg(test)]
pub(crate) fn known(c: char) -> bool {
    byte(c).is_some()
}

/// What has to fit on a page before the first of these blocks starts there. A
/// paragraph before a list, a table or an example introduces it, so it takes
/// the beginning of that along. One in bold letters is the title of what
/// follows, whatever that is.
fn opening(blocks: &[Block]) -> f32 {
    let [Block::Paragraph(spans), next, ..] = blocks else {
        return 0.;
    };
    let title = matches!(spans.as_slice(), [Span::Bold(_)]);
    let start = match next {
        Block::Paragraph(_) if title => opening(&blocks[1..]).max(2. * LINE),
        Block::Paragraph(_) => return 0.,
        Block::Code(text) => text.lines().count() as f32 * 12. + 14.,
        _ => 3. * LINE,
    };
    let own = wrap(&pieces(spans, BODY, INK), RIGHT - LEFT).len() as f32 * LINE;
    (own + 8. + start).min((TOP - BOTTOM) / 2.)
}

/// The page where each section begins, for the tests.
#[cfg(test)]
pub(crate) fn pages(manual: &Manual) -> Vec<usize> {
    let body = Writer::body(manual);
    let front = Writer::front(manual, "0", &body).len();
    let starts = manual.sections().map(|(_, section)| &section.address);
    starts.map(|at| body.places[at].0 + front).collect()
}
