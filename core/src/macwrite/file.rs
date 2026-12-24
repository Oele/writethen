//! The parts of a MacWrite document, as Apple's Macintosh Technical Notes 11 (MacWrite 2.0 and 2.2) and
//! 12 (4.5) describe them (spec/macwrite.md).
//!
//! A file has three windows, the main text, the header and the footer, each a row of paragraphs: a ruler
//! that holds for the text after it, a text, or a picture. Nothing here fails on a damaged paragraph: it
//! is left out, or is as long as the file goes.

use crate::format::Alignment;

/// The fifteen letters that packed text has in half a byte, most used first. A file's own are in its
/// resource fork (STR 700); these are those of English MacWrite, and of all documents found.
pub const LETTERS: [u8; 15] = *b" etnroaisdlhcfp";

/// How long the parts at the start are.
pub const GLOBALS: usize = 40;
pub const RECORD: usize = 120;
pub const WINDOW: usize = 46;
/// Where the paragraphs can start, and how long the entry of one is.
pub const PARAGRAPHS: usize = GLOBALS + RECORD + 3 * WINDOW;
pub const ENTRY: usize = 16;
/// The same in version 3, whose entries come before the paragraphs.
const OLD_GLOBALS: usize = 20;
const OLD_WINDOW: usize = 34;
const OLD_ENTRIES: usize = OLD_GLOBALS + RECORD + 3 * OLD_WINDOW;

/// Bits of a paragraph's status byte.
pub mod status {
    pub const JUSTIFICATION: u8 = 0x03;
    pub const PACKED: u8 = 0x08;
    /// The paragraph has its own alignment and not its ruler's.
    pub const OWN: u8 = 0x40;
}

pub fn word(data: &[u8], at: usize) -> Option<u16> {
    data.get(at..at.checked_add(2)?).map(|b| u16::from_be_bytes([b[0], b[1]]))
}

pub fn signed(data: &[u8], at: usize) -> Option<i16> {
    word(data, at).map(|n| n as i16)
}

fn long(data: &[u8], at: usize) -> Option<usize> {
    data.get(at..at.checked_add(4)?).map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]) as usize)
}

/// What a paragraph of a file is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Item<'a> {
    Ruler(Ruler),
    Text {
        /// In Mac OS Roman, with the carriage return that ends it.
        text: Vec<u8>,
        /// Six bytes each: see [`runs`].
        runs: &'a [u8],
        /// Its own alignment, in place of its ruler's.
        alignment: Option<Alignment>,
    },
    /// Its rectangle (top, left, bottom, right), and a QuickDraw picture.
    Picture {
        rect: [i16; 4],
        pict: &'a [u8],
    },
    PageBreak,
}

/// A ruler, in the printer's dots from an inch right of the paper's left edge.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ruler {
    pub left: i16,
    pub first: i16,
    pub right: i16,
    pub alignment: Alignment,
    /// Half lines between two lines, and whether there are six lines to an inch.
    pub spacing: u16,
    pub six_lines: bool,
    /// Those of decimal tabs are negative.
    pub tabs: Vec<i16>,
}

/// One of the three texts.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Window<'a> {
    /// Each with how far down it starts, in the window or on its page.
    pub items: Vec<(i16, Item<'a>)>,
    /// Where the page number, the date and the time stand, down and across; negative down where they
    /// were not put.
    pub icons: [[i16; 2]; 3],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct File<'a> {
    pub main: Window<'a>,
    pub header: Window<'a>,
    pub footer: Window<'a>,
    /// Whether the document has its header and its footer: MacWrite keeps the text of those that were
    /// taken out.
    pub shown: [bool; 2],
    /// The first page has no header and footer.
    pub title_page: bool,
    pub first_page: i16,
    /// The Print Manager's record.
    pub record: &'a [u8],
}

/// Whether these bytes are a MacWrite document. There is no signature: a version number, and then the
/// numbers of paragraphs, of which each window has one or more, and where those of the main text are.
pub fn is_macwrite(data: &[u8]) -> bool {
    let count = |at: usize| usize::from(word(data, at).unwrap_or(0));
    match word(data, 0) {
        Some(6) => {
            let first = long(data, 252 + 12).filter(|&at| at >= PARAGRAPHS);
            let entry = first.and_then(|at| data.get(at..at.checked_add(ENTRY)?));
            let paragraph = entry.map(|e| u32::from_be_bytes([0, e[9], e[10], e[11]]) as usize);
            [2, 4, 6].into_iter().all(|at| count(at) > 0)
                && paragraph.is_some_and(|at| (PARAGRAPHS..=data.len()).contains(&at))
        }
        Some(3) => {
            let counts = [4, 6, 8].map(count);
            counts.iter().all(|&n| n > 0)
                && OLD_ENTRIES + 8 * counts.iter().sum::<usize>() <= count(2)
                && word(data, count(2)).is_some_and(|kind| kind <= 2)
        }
        _ => false,
    }
}

/// Takes a file apart; None if it is no MacWrite document.
pub fn parts<'a>(data: &'a [u8], letters: &[u8; 15]) -> Option<File<'a>> {
    match is_macwrite(data).then(|| word(data, 0))? {
        Some(6) => parts_of_6(data, letters),
        _ => parts_of_3(data),
    }
}

/// Where the icons stand that a window's variables have at `at`. `without` is 0 where the height of the
/// ruler above them counts in that: so it is in the documents found, 48 dots further down.
fn icons(data: &[u8], at: usize, without: Option<&u8>) -> [[i16; 2]; 3] {
    [0, 4, 8].map(|k| {
        let [down, across] = [0, 2].map(|i| signed(data, at + k + i).unwrap_or(-1));
        [if without == Some(&0) && down >= RULER { down - RULER } else { down }, across]
    })
}

/// How high a ruler is in a window.
const RULER: i16 = 48;

fn parts_of_6<'a>(data: &'a [u8], letters: &[u8; 15]) -> Option<File<'a>> {
    // Paragraphs do not overlap: together they are no longer than the file.
    let mut left = data.len();
    let mut window = |count: usize, at: usize| {
        let info = long(data, at + 12).filter(|&info| info >= PARAGRAPHS).unwrap_or(data.len());
        let count = usize::from(word(data, count).unwrap_or(0));
        let entries = data.get(info..).unwrap_or(&[]).as_chunks::<ENTRY>().0.iter().take(count);
        let mut items = Vec::new();
        for entry in entries {
            let height = i16::from_be_bytes([entry[0], entry[1]]);
            let top = i16::from_be_bytes([entry[2], entry[3]]);
            let place = u32::from_be_bytes([0, entry[9], entry[10], entry[11]]) as usize;
            let len = usize::from(u16::from_be_bytes([entry[12], entry[13]]));
            let body = data.get(place..).map_or(&[][..], |d| &d[..len.min(d.len()).min(left)]);
            left -= body.len();
            let item = match height {
                0 => ruler(body).map(Item::Ruler),
                1.. => text(body, entry[8], letters),
                _ => picture(body),
            };
            items.extend(item.map(|item| (top, item)));
        }
        Window { items, icons: icons(data, at + 24, data.get(at + 41)) }
    };
    Some(File {
        main: window(2, 252),
        header: window(4, 206),
        footer: window(6, 160),
        shown: [data[12] != 0, data[11] != 0],
        title_page: data[8] != 0,
        first_page: signed(data, 16)?,
        record: data.get(GLOBALS..GLOBALS + RECORD)?,
    })
}

fn parts_of_3(data: &[u8]) -> Option<File<'_>> {
    let mut at = usize::from(word(data, 2)?);
    let mut entry = OLD_ENTRIES;
    let mut window = |count: usize, number: usize| {
        let mut items = Vec::new();
        for _ in 0..word(data, count)? {
            let (Some(kind), Some(len)) = (word(data, at), word(data, at + 2)) else { break };
            let top = signed(data, entry + 2).unwrap_or(0);
            let rest = &data[at + 4..];
            let body = &rest[..usize::from(len).min(rest.len())];
            entry += 8;
            at += 4 + body.len();
            let item = match kind {
                0 => ruler(body).map(Item::Ruler),
                1 => text(body, 0, &LETTERS),
                2 => picture(body),
                // What follows cannot be told from anything.
                _ => break,
            };
            items.extend(item.map(|item| (top, item)));
        }
        let place = OLD_GLOBALS + RECORD + number * OLD_WINDOW;
        Some(Window { items, icons: icons(data, place + 12, None) })
    };
    Some(File {
        main: window(4, 0)?,
        header: window(6, 1)?,
        footer: window(8, 2)?,
        shown: [data[14] != 0, data[13] != 0],
        title_page: data[10] != 0,
        first_page: signed(data, 18)?,
        record: data.get(OLD_GLOBALS..OLD_GLOBALS + RECORD)?,
    })
}

fn alignment(code: u8) -> Option<Alignment> {
    [Alignment::Left, Alignment::Center, Alignment::Right, Alignment::Justify].get(usize::from(code)).copied()
}

fn ruler(body: &[u8]) -> Option<Ruler> {
    let spacing = word(body, 6)?;
    let count = usize::from(body[5]).min(10);
    Some(Ruler {
        left: signed(body, 0)?,
        right: signed(body, 2)?,
        alignment: alignment(body[4]).unwrap_or_default(),
        spacing: spacing & 0x7fff,
        six_lines: spacing & 0x8000 != 0,
        first: signed(body, 8)?,
        tabs: (0..count).map_while(|k| signed(body, 10 + 2 * k)).collect(),
    })
}

fn text<'a>(body: &'a [u8], status: u8, letters: &[u8; 15]) -> Option<Item<'a>> {
    let count = usize::from(word(body, 0)?);
    let body = &body[2..];
    let (text, used) = match status & status::PACKED {
        0 => (body[..count.min(body.len())].to_vec(), count),
        _ => unpack(body, count, letters),
    };
    let after = used.next_multiple_of(2);
    let len = usize::from(word(body, after).unwrap_or(0));
    let runs = body.get(after + 2..).map_or(&[][..], |rest| &rest[..len.min(rest.len())]);
    let own = (status & status::OWN != 0).then(|| alignment(status & status::JUSTIFICATION)).flatten();
    Some(Item::Text { text, runs, alignment: own })
}

/// Packed text: a letter of `letters` in half a byte, or 15 and then a byte. Gives also how many bytes
/// it takes.
fn unpack(packed: &[u8], count: usize, letters: &[u8; 15]) -> (Vec<u8>, usize) {
    let half = |at: usize| packed.get(at / 2).map(|b| if at.is_multiple_of(2) { b >> 4 } else { b & 15 });
    let mut text = Vec::with_capacity(count.min(2 * packed.len()));
    let mut at = 0;
    while text.len() < count {
        let Some(n) = half(at) else { break };
        at += 1;
        text.push(match letters.get(usize::from(n)) {
            Some(&letter) => letter,
            None => {
                let (Some(high), Some(low)) = (half(at), half(at + 1)) else { break };
                at += 2;
                high << 4 | low
            }
        });
    }
    (text, at.div_ceil(2))
}

fn picture(body: &[u8]) -> Option<Item<'_>> {
    // A page break has a picture's place, with these letters where its frame would be.
    if body.get(10..18) == Some(b"MAGICPIC") {
        return Some(Item::PageBreak);
    }
    let rect = [signed(body, 0)?, signed(body, 2)?, signed(body, 4)?, signed(body, 6)?];
    Some(Item::Picture { rect, pict: &body[8..] })
}

/// Where a run of text starts, its size, its style and its font's number.
pub fn runs(runs: &[u8]) -> impl Iterator<Item = (usize, u8, u8, u16)> {
    let run =
        |r: &[u8; 6]| (u16::from_be_bytes([r[0], r[1]]).into(), r[2], r[3], u16::from_be_bytes([r[4], r[5]]));
    runs.as_chunks::<6>().0.iter().map(run)
}
