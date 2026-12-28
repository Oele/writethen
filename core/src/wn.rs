//! Reading WriteNow 4 documents (spec/file-format.md).
//!
//! Covers what the spec knows so far: the block store, the font and colour tables, and the main
//! text, headers, footers and footnotes with character and paragraph formatting, page numbers,
//! footnote numbers, page and column breaks, tables, and the style sheet with each paragraph's
//! style.
//! Character styles on text and keep-together are not read yet.
//! Where the spec is still a guess, so is this code; such places say so.

use std::borrow::Cow;
use std::fmt;
use std::sync::Arc;

use crate::document::{
    Break, Cell, CellFormat, CellRect, Document, Pages, Paragraph, Position, Story, Table, special,
};
use crate::format::{
    Alignment, CharFormat, Exact, FontName, LineSpacing, ParaFormat, Rgb, Room, Tab, TabKind, Underline,
    VerticalPosition,
};
use crate::graphic::Graphic;
use crate::mac_roman;
use crate::navigate::Selection;
use crate::paginate::PageFrame;
use crate::place::{Switches, WindowPlace};
use crate::print::Part;
use crate::rooms;
use crate::session::ViewKind;
use crate::style::{self, MOST_STYLES, Style, StyleKind, StyleSheet};
use crate::unicode::{Chars, Recorded};
use crate::units::Twips;

#[derive(Debug, PartialEq, Eq)]
pub enum ReadError {
    /// The data does not start with the WriteNow signature.
    NotWriteNow,
    /// A block or table runs past the end of the data.
    Truncated,
    /// A block the document needs is missing.
    Missing(&'static str),
}

impl fmt::Display for ReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReadError::NotWriteNow => write!(f, "not a WriteNow document"),
            ReadError::Truncated => write!(f, "the document is cut short"),
            ReadError::Missing(what) => write!(f, "the document has no {what}"),
        }
    }
}

impl std::error::Error for ReadError {}

const SIGNATURE: &[u8] = b"WriteNow";
/// Where the chain of blocks starts.
const CHAIN: usize = 0x30;
/// The pointer to the current root block.
const ROOT_POINTER: usize = 0x10;
const HEADER: usize = 16;
/// Where the root's table of ten slots starts in its content.
const SLOTS: usize = 0x14;
/// Where the root keeps the start and the end of the selection.
const SELECTION: [usize; 2] = [0x18e, 0x1a2];

/// Fields of the root that say where the window was (WP1), counted from the start of its content.
pub(crate) mod tail {
    /// What it shows: 0 the pages, 1 the footnotes, 0xff the headers and footers.
    pub const VIEW: usize = 0xf2;
    /// 0xff with Hide Graphics, Show Markers and Show Invisibles on (MK9).
    pub const NO_GRAPHICS: usize = 0xf6;
    pub const MARKERS: usize = 0xf9;
    pub const INVISIBLES: usize = 0xfe;
    /// Its top, left, bottom and right on the pages, in points, two bytes each.
    pub const WINDOW: usize = 0x10a;
    /// To be added to the top and the bottom.
    pub const WINDOW_OFFSET: usize = 0x112;
    /// How far the main text is scrolled while the window shows something else.
    pub const MAIN_SCROLL: usize = 0x122;
}
/// An entry (in the root's slots and in index blocks) whose flags have this bit is unused.
const UNUSED: u32 = 0x8000_0000;
const IN_USE: u32 = 0x4000_0000;
/// Index entry flags: the block starts a new page; with the column bit, a new column.
const PAGE_BREAK: u32 = 0x1000_0000;
const COLUMN_BREAK: u32 = 0x0800_0000;
/// Keep on Same Page (F3, MK2).
const KEEP: u32 = 0x0100_0000;

pub(crate) mod kind {
    pub const ROOT: u16 = 0;
    pub const INDEX: u16 = 1;
    pub const TEXT: u16 = 2;
    pub const SETTINGS: u16 = 3;
    pub const COLORS: u16 = 4;
    pub const STYLES: u16 = 5;
    pub const FONTS: u16 = 6;
    pub const PICTURE: u16 = 14;
    pub const PRINT_RECORD: u16 = 15;
}

/// What each slot of the root points at.
mod slot {
    pub const MAIN_TEXT: usize = 0;
    pub const HEADERS_FOOTERS: usize = 1;
    pub const FOOTNOTES: usize = 2;
    pub const SETTINGS: usize = 4;
    pub const COLORS: usize = 5;
    pub const STYLES: usize = 6;
    pub const FONTS: usize = 7;
}

pub(crate) fn u16_at(d: &[u8], at: usize) -> Result<u16, ReadError> {
    d.get(at..at + 2).map(|b| u16::from_be_bytes([b[0], b[1]])).ok_or(ReadError::Truncated)
}

pub(crate) fn u32_at(d: &[u8], at: usize) -> Result<u32, ReadError> {
    d.get(at..at + 4).map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]])).ok_or(ReadError::Truncated)
}

/// The bytes of a Pascal string at `at`: a length byte and that many Mac OS Roman characters.
fn pascal_bytes(d: &[u8], at: usize) -> Result<&[u8], ReadError> {
    let len = usize::from(*d.get(at).ok_or(ReadError::Truncated)?);
    d.get(at + 1..at + 1 + len).ok_or(ReadError::Truncated)
}

/// The string itself, with the characters of the block that its bytes do not tell.
fn pascal_at(d: &[u8], at: usize, chars: &[(usize, char)]) -> Result<String, ReadError> {
    let bytes = pascal_bytes(d, at)?.iter().enumerate();
    Ok(bytes.map(|(i, &b)| recorded(chars, at + 1 + i).unwrap_or(mac_roman::decode_byte(b))).collect())
}

/// The character of the byte at `at`, if it is one the byte does not tell.
pub(crate) fn recorded(chars: &[(usize, char)], at: usize) -> Option<char> {
    chars.binary_search_by_key(&at, |c| c.0).ok().map(|i| chars[i].1)
}

/// The content of the block at `at`, after checking its type.
fn block(data: &[u8], at: usize, kind: u16) -> Result<&[u8], ReadError> {
    let len = u32_at(data, at)? as usize;
    if len < HEADER || u16_at(data, at + 12)? != kind {
        return Err(ReadError::Missing("block the index points at"));
    }
    data.get(at + HEADER..at + len).ok_or(ReadError::Truncated)
}

/// The block that a root slot points at, if the slot is in use.
fn slot_block<'a>(
    data: &'a [u8],
    root: &[u8],
    slot: usize,
    kind: u16,
) -> Result<Option<&'a [u8]>, ReadError> {
    Ok(slot_place(data, root, slot, kind)?.map(|(_, content)| content))
}

/// The same with where the block is.
fn slot_place<'a>(
    data: &'a [u8],
    root: &[u8],
    slot: usize,
    kind: u16,
) -> Result<Option<(usize, &'a [u8])>, ReadError> {
    let entry = SLOTS + 12 * slot;
    if u32_at(root, entry)? & UNUSED != 0 {
        return Ok(None);
    }
    let at = u32_at(root, entry + 4)? as usize;
    Ok(Some((at, block(data, at, kind)?)))
}

/// The blocks an index block lists, in order, with the break before each. Its entries are 16
/// bytes: flags, offset, length, and the height of the text in pixels.
fn indexed<'a>(data: &'a [u8], index: &[u8], own: &Own) -> Result<Vec<Block<'a>>, ReadError> {
    let mut out = Vec::new();
    let mut read = 0;
    for entry in index.as_chunks::<16>().0 {
        let flags = u32_at(entry, 0)?;
        if flags & UNUSED == 0 {
            let brk = match flags & (PAGE_BREAK | COLUMN_BREAK) {
                0 => Break::None,
                f if f & COLUMN_BREAK != 0 => Break::Column,
                _ => Break::Page,
            };
            let keep = flags & KEEP != 0;
            let at = u32_at(entry, 4)? as usize;
            let text = block(data, at, kind::TEXT)?;
            // No more than the file has: entries that all lead to one long block would fill the memory.
            read += text.len();
            if read > data.len() {
                return Err(ReadError::Missing("text of its own for each index entry"));
            }
            let (chars, rooms) = (own.unicode.text(at, text).into(), own.rooms.text(at, text).into());
            out.push(Block { brk, keep, height: u32_at(entry, 12)?, long: false, text, chars, rooms });
        }
    }
    Ok(out)
}

/// What the file has of WriteThen's own, in the chain of blocks: the characters that Mac OS Roman lacks, and the
/// room between paragraphs.
struct Own<'a> {
    unicode: Recorded<'a>,
    rooms: rooms::Recorded<'a>,
}

impl Own<'_> {
    fn of(data: &[u8]) -> Own<'_> {
        Own { unicode: Recorded::find(chain(data)), rooms: rooms::Recorded::find(chain(data)) }
    }
}

/// The blocks one after the other, each with its place, its kind and its content.
fn chain(data: &[u8]) -> impl Iterator<Item = (usize, u16, &[u8])> {
    let mut at = CHAIN;
    std::iter::from_fn(move || {
        let start = at;
        at = start.checked_add(u32_at(data, start).ok()? as usize)?.max(start + HEADER);
        Some((start, u16_at(data, start + 12).ok()?, data.get(start + HEADER..at)?))
    })
}

/// The main text's blocks as stored: each entry's flags, height and content.
pub fn main_text_blocks(data: &[u8]) -> Result<Vec<(u32, u32, Vec<u8>)>, ReadError> {
    if !data.starts_with(SIGNATURE) {
        return Err(ReadError::NotWriteNow);
    }
    let root = block(data, u32_at(data, ROOT_POINTER + 4)? as usize, kind::ROOT)?;
    let Some(index) = slot_block(data, root, slot::MAIN_TEXT, kind::INDEX)? else { return Ok(Vec::new()) };
    let mut out = Vec::new();
    for entry in index.as_chunks::<16>().0 {
        let flags = u32_at(entry, 0)?;
        if flags & UNUSED == 0 {
            let content = block(data, u32_at(entry, 4)? as usize, kind::TEXT)?;
            out.push((flags, u32_at(entry, 12)?, content.to_vec()));
        }
    }
    Ok(out)
}

/// The height in pixels WriteNow recorded for each block of the main text: the height of its
/// lines as WriteNow laid them out on screen.
pub fn main_text_heights(data: &[u8]) -> Result<Vec<u32>, ReadError> {
    if !data.starts_with(SIGNATURE) {
        return Err(ReadError::NotWriteNow);
    }
    let root = block(data, u32_at(data, ROOT_POINTER + 4)? as usize, kind::ROOT)?;
    let Some(index) = slot_block(data, root, slot::MAIN_TEXT, kind::INDEX)? else { return Ok(Vec::new()) };
    let mut out = Vec::new();
    for entry in index.as_chunks::<16>().0 {
        if u32_at(entry, 0)? & UNUSED == 0 {
            out.push(u32_at(entry, 12)?);
        }
    }
    Ok(out)
}

/// The entries of a table block (fonts, colours, styles): a count (4 bytes), 4 zero bytes, then
/// per entry 4 bytes of flags and 4 bytes of offset. Each offset counts from the start of its own
/// index entry. Returns each entry's start.
fn table_entries(content: &[u8]) -> Result<Vec<usize>, ReadError> {
    let count = u32_at(content, 0)? as usize;
    (0..count)
        .map(|i| {
            let entry = 8 + 8 * i;
            let at = entry + u32_at(content, entry + 4)? as usize;
            // A deleted style's entry points just past the end (ES1).
            if at > content.len() { Err(ReadError::Truncated) } else { Ok(at) }
        })
        .collect()
}

fn fonts(content: &[u8], chars: &[(usize, char)]) -> Result<Vec<FontName>, ReadError> {
    font_names(content)?.into_iter().map(|at| Ok(pascal_at(content, at, chars)?.into())).collect()
}

/// Where the fonts' names are.
fn font_names(content: &[u8]) -> Result<Vec<usize>, ReadError> {
    // Family number (2), zero (2), unknown (4), zero (4), then the name.
    Ok(table_entries(content)?.into_iter().map(|at| at + 12).collect())
}

/// Where the styles' names are; 0 for one without.
fn style_names(content: &[u8]) -> Result<Vec<usize>, ReadError> {
    let name =
        |at: usize| u16_at(content, at + 0x1c).map_or(0, |n| if n == 0 { 0 } else { at + usize::from(n) });
    Ok(table_entries(content)?.into_iter().map(name).collect())
}

/// The styles' names by number; WriteNow's own have none.
fn style_name_bytes(content: &[u8]) -> Vec<&[u8]> {
    let name = |at| if at == 0 { &[] } else { pascal_bytes(content, at).unwrap_or_default() };
    style_names(content).unwrap_or_default().into_iter().map(name).collect()
}

/// The characters that Mac OS Roman lacks in the names of a table of fonts or styles, whose places
/// `names` gives. In a table that WriteNow wrote later they are those of the names that are as they were
/// in the table before the record.
fn name_chars(
    data: &[u8],
    unicode: &Recorded,
    (at, content): (usize, &[u8]),
    names: impl Fn(&[u8]) -> Result<Vec<usize>, ReadError>,
) -> Chars {
    if !unicode.is_later(at) {
        return unicode.chars(at, content);
    }
    let kind = u16_at(data, at + 12).unwrap_or_default();
    let mut out = Vec::new();
    for (at, before) in unicode.before(kind) {
        let chars = unicode.chars(at, before);
        let (Ok(old), Ok(new)) = (names(before), names(content)) else { continue };
        for (old, new) in old.into_iter().zip(new) {
            let name = pascal_bytes(before, old);
            if old > 0 && new > 0 && name.is_ok() && name == pascal_bytes(content, new) {
                let end = old + 1 + name.map_or(0, <[u8]>::len);
                let own = &chars[chars.partition_point(|c| c.0 < old)..chars.partition_point(|c| c.0 < end)];
                out.extend(own.iter().map(|&(i, c)| (i - old + new, c)));
            }
        }
    }
    out.sort_unstable();
    out.dedup_by_key(|c| c.0);
    out
}

fn colors(content: &[u8]) -> Result<Vec<Rgb>, ReadError> {
    table_entries(content)?
        .into_iter()
        // Red, green, blue, 2 zero bytes, then the name (empty for the eight classic colours).
        .map(|at| {
            Ok(Rgb {
                red: u16_at(content, at)?,
                green: u16_at(content, at + 2)?,
                blue: u16_at(content, at + 4)?,
            })
        })
        .collect()
}

/// The style sheet: a table whose entries 0 and 1 are both Body Style, then one entry per
/// style in the order of their numbers (spec/file-format.md, "Style sheet").
fn styles(
    content: &[u8],
    recorded_chars: &[(usize, char)],
    fonts: &[FontName],
    colors: &[Rgb],
) -> Result<StyleSheet, ReadError> {
    let count = u32_at(content, 0)? as usize;
    let starts = table_entries(content)?;
    let defaults = StyleSheet::default();
    let mut sheet = Vec::new();
    for (i, &at) in starts.iter().enumerate().skip(1).take(MOST_STYLES) {
        let flags = u32_at(content, 8 + 8 * i)?;
        // A deleted style leaves its number unused (ES1).
        if flags & UNUSED != 0 {
            sheet.push(None);
            continue;
        }
        let r = &content[at..];
        let field = |offset: usize| u16_at(r, offset).map(usize::from);
        // Entry i holds style number i; the record's fourth byte is the next style (ST4).
        let number = i as u8;
        r.get(4).ok_or(ReadError::Truncated)?;
        let (name_at, char_at, para_at) = (field(0x1c)?, field(0x1e)?, field(0x20)?);
        let name = if name_at != 0 {
            pascal_at(content, at + name_at, recorded_chars)?
        } else {
            defaults.get(number).map_or_else(|| format!("Style {number}"), |s| s.name.clone())
        };
        let format =
            r.get(char_at..).and_then(|c| char_format(c, fonts, colors)).ok_or(ReadError::Truncated)?;
        let (para, origin) = if para_at == 0 {
            (None, 0)
        } else {
            let len = field(para_at)?;
            let fields = r.get(para_at + 2..para_at + len).ok_or(ReadError::Truncated)?;
            let para = para_format(fields).ok_or(ReadError::Truncated)?;
            (Some(ParaFormat { style: 0, ..para }), fields[0])
        };
        let chars = CharFormat { style: 0, ..format };
        let tail = r.get(char_at + 10..char_at + 16).ok_or(ReadError::Truncated)?;
        sheet.push(Some(Style {
            kind: if para_at != 0 { StyleKind::Paragraph } else { StyleKind::Character },
            code: r[0],
            tail: tail.try_into().expect("six bytes"),
            name,
            stored_name: name_at != 0,
            name_last: name_at > char_at,
            based_on: r[2],
            next: if r[3] == number { 0 } else { r[3] },
            key: r[1],
            byte4: *r.get(4).ok_or(ReadError::Truncated)?,
            chars,
            para,
            char_sets: u32_at(r, 0x0c)?,
            char_defines: u32_at(r, 0x10)?,
            para_sets: u16_at(r, 0x14)?,
            para_defines: u16_at(r, 0x16)?,
            origin,
            flags,
        }));
    }
    debug_assert!(count == 0 || sheet.len() == (count - 1).min(MOST_STYLES));
    let mut sheet = StyleSheet(sheet);
    sheet.mend_bases();
    Ok(sheet)
}

pub(crate) mod record {
    pub const CHAR: u8 = 0xff;
    pub const PARA: u8 = 0xfc;
    pub const FIELD: u8 = 0xfd;
    /// A table's start (1), a cell's (2) or the table's end (0) (T1).
    pub const TABLE: u8 = 0xfa;
    pub const GRAPHIC: u8 = 0xfe;
    /// A tab whose room is filled with a character, the record's one byte (O2, LD1).
    pub const LEADER: u8 = 0xfb;
    /// Bytes from here up start a record.
    pub const FIRST_START: u8 = 0xf8;
    /// Single bytes that mark a place in the text: 0xf3 a soft hyphen, 0xf4 a footnote
    /// reference, 0xf5 and 0xf6 where a new header or footer starts. 0xf1 and 0xf2 have not
    /// been seen and are taken to be markers too.
    pub const MARKERS: std::ops::RangeInclusive<u8> = 0xf1..=0xf6;
    pub const SOFT_HYPHEN: u8 = 0xf3;
    pub const FOOTNOTE: u8 = 0xf4;
    pub const HEADER: u8 = 0xf5;
    pub const FOOTER: u8 = 0xf6;
    pub const END: u8 = 0xf7;
    pub const ESCAPE: u8 = 0xf0;
}

/// Decodes a character format record's fourteen bytes. Returns None when the record is shorter.
fn char_format(r: &[u8], fonts: &[FontName], colors: &[Rgb]) -> Option<CharFormat> {
    if r.len() < 14 {
        return None;
    }
    let font = usize::from(u16::from_be_bytes([r[0], r[1]]));
    let style = r[4];
    let shift = i16::from_be_bytes([r[8], r[9]]);
    let underline = if style & 0x04 != 0 {
        Underline::Single
    } else {
        match r[6] {
            0x02 => Underline::Double,
            0x04 => Underline::Thick,
            0x08 => Underline::Gray,
            0x10 => Underline::Charcoal,
            0x20 => Underline::Dashed,
            0x40 => Underline::Dotted,
            _ => Underline::None,
        }
    };
    Some(CharFormat {
        // Offset 10 holds a footnote character style, 11 one made with New… (CS1).
        style: r.get(11).copied().unwrap_or(0),
        font: fonts.get(font).cloned().unwrap_or_else(|| CharFormat::default().font),
        size: u16::from_be_bytes([r[2], r[3]]),
        bold: style & 0x01 != 0,
        italic: style & 0x02 != 0,
        underline,
        outline: style & 0x08 != 0,
        shadow: style & 0x10 != 0,
        condense: style & 0x20 != 0,
        extend: style & 0x40 != 0,
        strike: r[5] & 0x80 != 0,
        color: colors.get(usize::from(r[7])).copied().unwrap_or(Rgb::BLACK),
        vertical: VerticalPosition::from_shift(shift),
        exact: Exact::default(),
    })
}

/// Decodes a paragraph format record: eighteen bytes, then two per tab stop.
fn para_format(r: &[u8]) -> Option<ParaFormat> {
    if r.len() < 18 {
        return None;
    }
    let points = |at: usize| Twips::points(i32::from(u16::from_be_bytes([r[at], r[at + 1]])));
    let spacing = points(8);
    Some(ParaFormat {
        style: r[0],
        left_margin: points(2),
        right_margin: points(4),
        first_line: points(6),
        line_spacing: if r[16] & 0x80 != 0 {
            LineSpacing::Fixed(spacing)
        } else {
            LineSpacing::Flexible(spacing)
        },
        alignment: match r[16] & 0x03 {
            1 => Alignment::Justify,
            2 => Alignment::Center,
            3 => Alignment::Right,
            _ => Alignment::Left,
        },
        tabs: r[18..]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|&t| {
                let v = u16::from_be_bytes(t);
                Tab {
                    position: Twips::quarter_points(i32::from(v & !3)),
                    kind: match v & 3 {
                        1 => TabKind::Center,
                        2 => TabKind::Right,
                        3 => TabKind::Decimal,
                        _ => TabKind::Left,
                    },
                }
            })
            .collect(),
        room: Room::default(),
    })
}

/// Reads one byte of text or record, undoing the escape for bytes 0xf0 to 0xff.
pub(crate) fn next_byte(text: &[u8], at: &mut usize) -> Option<u8> {
    let b = *text.get(*at)?;
    *at += 1;
    if b == record::ESCAPE {
        let low = *text.get(*at)?;
        *at += 1;
        return Some(0xf0 | (low & 0x0f));
    }
    Some(b)
}

pub fn read(data: &[u8]) -> Result<Document, ReadError> {
    read_root(data, root_offset(data)?)
}

/// The document as it was saved the time before, which the file still holds: what Revert to Backup
/// goes back to (B1), and its place then. A document saved once has the empty one it began as;
/// WriteThen's files have none.
pub fn backup(data: &[u8]) -> Option<(Document, WindowPlace)> {
    let root = block(data, root_offset(data).ok()?, kind::ROOT).ok()?;
    match u32_at(root, 4).ok()? {
        0 => None,
        previous => {
            let doc = read_root(data, previous as usize).ok()?;
            let at = place_in(data, previous as usize, &doc)?;
            Some((doc, at))
        }
    }
}

/// Where the window was when the document was saved: it opens there (WP1). A selection that is
/// nowhere in the document is the start of the main text.
pub fn place(data: &[u8]) -> Option<WindowPlace> {
    let at = root_offset(data).ok()?;
    place_in(data, at, &read_root(data, at).ok()?)
}

fn place_in(data: &[u8], root_at: usize, doc: &Document) -> Option<WindowPlace> {
    let root = block(data, root_at, kind::ROOT).ok()?;
    let start = WindowPlace::start(&doc.paper);
    // The window's top, and what is to be added to it in a long document.
    let long = |at: usize| u32_at(root, at).ok().map(|n| f64::from(n as i32));
    let scroll = f64::from(u16_at(root, tail::WINDOW).ok()? as i16) + long(tail::WINDOW_OFFSET)?;
    let view = match root.get(tail::VIEW)? {
        0xff => ViewKind::HeaderFooter,
        1 => ViewKind::Footnotes,
        _ => ViewKind::Document,
    };
    let main_scroll = if view == ViewKind::Document { scroll } else { long(tail::MAIN_SCROLL)? };
    let (part, selection) = selected(data, root, doc).unwrap_or((start.part, start.selection));
    let on = |at: usize| root.get(at).is_some_and(|&b| b != 0);
    let switches = Switches {
        markers: on(tail::MARKERS),
        invisibles: on(tail::INVISIBLES),
        no_graphics: on(tail::NO_GRAPHICS),
    };
    Some(WindowPlace { view, part, selection, scroll, main_scroll, switches })
}

/// The selection and the story it is in.
fn selected(data: &[u8], root: &[u8], doc: &Document) -> Option<(Part, Selection)> {
    let own = Own::of(data);
    let blocks = |slot: usize| match slot_block(data, root, slot, kind::INDEX) {
        Ok(Some(index)) => indexed(data, index, &own).unwrap_or_default(),
        _ => Vec::new(),
    };
    let settings = slot_block(data, root, slot::SETTINGS, kind::SETTINGS).ok().flatten();
    let pictures = |n| picture(data, settings.unwrap_or_default(), n);
    // The text up to there is read, with a character after it that no text has: in the main text also
    // in a table's cell, and then with the table's end after that.
    let position = |blocks: &[Block], offset: usize| -> Option<(Option<(usize, usize)>, Position)> {
        let (last, before) = blocks.split_last()?;
        let text = last.text.get(..offset.checked_sub(HEADER)?)?;
        let chars = Cow::Borrowed(&last.chars[..last.chars.partition_point(|c| c.0 < text.len())]);
        [&[1][..], &[1, record::TABLE, 0, record::END]].into_iter().find_map(|end| {
            let text = [text, end].concat();
            let blocks =
                [before, &[Block { text: &text, chars: chars.clone(), rooms: Cow::default(), ..*last }]]
                    .concat();
            let mut story =
                story(&blocks, &[], &[], &pictures, Default::default(), &mut Held::default()).ok()?;
            let mut cell = None;
            if end.len() > 1 {
                let table = story.paragraphs.last_mut()?.table_before.take()?;
                cell = Some((story.paragraphs.len() - 1, table.cells.len().checked_sub(1)?));
                story = table.cells.into_iter().next_back()?.story;
            }
            let n = story.paragraphs.last()?.text().strip_suffix('\u{1}')?.len();
            Some((cell, Position::new(story.paragraphs.len() - 1, n)))
        })
    };
    let (main, bands, notes) =
        (blocks(slot::MAIN_TEXT), blocks(slot::HEADERS_FOOTERS), blocks(slot::FOOTNOTES));
    let within =
        |part: Part, cell: Option<(usize, usize)>| cell.map_or(part, |(p, c)| Part::Cell(part.home(), p, c));
    let end = |at: usize| -> Option<(Part, Position)> {
        let (in_block, offset) = (u32_at(root, at).ok()? as usize, u32_at(root, at + 4).ok()? as usize);
        let find = |blocks: &[Block]| {
            blocks.iter().position(|b| b.text.as_ptr() as usize == data.as_ptr() as usize + in_block + HEADER)
        };
        if let Some(k) = find(&main) {
            let (cell, at) = position(&main[..=k], offset)?;
            return Some((within(Part::Body, cell), at));
        }
        let (part, block) = match (find(&bands), find(&notes)) {
            (Some(k), _) => (*doc.bands().get(k)?, &bands[k]),
            (None, Some(k)) => (Part::Footnote(k), &notes[k]),
            _ => return None,
        };
        let (cell, at) = position(std::slice::from_ref(block), offset)?;
        Some((within(part, cell), at))
    };
    let (start, end) = (end(SELECTION[0])?, end(SELECTION[1])?);
    (start.0 == end.0).then_some((start.0, Selection { anchor: start.1, active: end.1, goal_x: None }))
}

fn root_offset(data: &[u8]) -> Result<usize, ReadError> {
    if !data.starts_with(SIGNATURE) {
        return Err(ReadError::NotWriteNow);
    }
    Ok(u32_at(data, ROOT_POINTER + 4)? as usize)
}

/// The document a root block describes.
fn read_root(data: &[u8], at: usize) -> Result<Document, ReadError> {
    let root = block(data, at, kind::ROOT)?;
    let recorded = Own::of(data);
    let fonts = match slot_place(data, root, slot::FONTS, kind::FONTS)? {
        Some(b) => fonts(b.1, &name_chars(data, &recorded.unicode, b, font_names))?,
        None => vec![CharFormat::default().font],
    };
    let colors = match slot_block(data, root, slot::COLORS, kind::COLORS)? {
        Some(b) => colors(b)?,
        None => vec![Rgb::BLACK],
    };
    let blocks = |slot: usize| -> Result<Vec<Block>, ReadError> {
        match slot_block(data, root, slot, kind::INDEX)? {
            Some(index) => indexed(data, index, &recorded),
            None => Ok(Vec::new()),
        }
    };

    let table = slot_block(data, root, slot::SETTINGS, kind::SETTINGS).ok().flatten();
    let pictures = |n| picture(data, table.unwrap_or_default(), n);

    // The main text may be split over several blocks, at page and column breaks.
    let mut main = blocks(slot::MAIN_TEXT)?;
    if main.is_empty() {
        return Err(ReadError::Missing("text"));
    }
    // Text before a story's first record has the story's paragraph style: its ruler and its
    // characters as the style sheet says (ES1: Body Style edited to 18 points made such text
    // 18 points).
    let sheet = match slot_place(data, root, slot::STYLES, kind::STYLES)? {
        Some(b) => {
            let mut sheet =
                styles(b.1, &name_chars(data, &recorded.unicode, b, style_names), &fonts, &colors)?;
            for (n, room) in recorded.rooms.styles(b, style_name_bytes) {
                let style = n.checked_sub(1).and_then(|i| sheet.0.get_mut(i)?.as_mut());
                if let Some(para) = style.and_then(|style| style.para.as_mut()) {
                    para.room = room;
                }
            }
            sheet
        }
        None => StyleSheet::default(),
    };
    let start = |number: u8| -> (ParaFormat, CharFormat) {
        let defaults = StyleSheet::default();
        let s = sheet.get(number).or(defaults.get(number)).expect("WriteNow's own styles");
        (s.para.clone().unwrap_or_default(), s.chars.clone())
    };
    let mut doc = Document::default();
    // The print record is the first of the settings blocks.
    let record = table.and_then(|t| block(data, u32_at(t, 12).ok()? as usize, kind::PRINT_RECORD).ok());
    page_setup(&mut doc, root, record);
    let window = PageFrame::of(&doc.paper).window();
    main.iter_mut().for_each(|b| b.long = f64::from(b.height) > window);
    doc.body = story(&main, &fonts, &colors, &pictures, start(style::BODY), &mut Held::default())?;

    // Headers and footers: first the ones from the first page, then one for each marker in the
    // main text, in the order of the markers (an assumption: only one marker of each kind has
    // been seen in one document). One without records has the formatting of the one before it
    // there: WriteNow writes records where something changes (F3 footer, E5 pastehead, and O2's
    // BatchPrint_Manual, with thirteen such headers). Before any record it is Header or Footer
    // Style, which centres.
    let mut more = blocks(slot::HEADERS_FOOTERS)?.into_iter();
    let mut held = Held::default();
    let mut next = |footer: bool| {
        let s = if footer { style::FOOTER } else { style::HEADER };
        more.next().map(|b| story(&[b], &fonts, &colors, &pictures, start(s), &mut held))
    };
    if let Some(header) = next(false) {
        doc.headers.push(header?);
    }
    if let Some(footer) = next(true) {
        doc.footers.push(footer?);
    }
    for c in doc.body.markers() {
        let footer = match c {
            special::HEADER => false,
            special::FOOTER => true,
            _ => continue,
        };
        if let Some(s) = next(footer) {
            if footer { &mut doc.footers } else { &mut doc.headers }.push(s?);
        }
    }
    // The main text's index also lists what each marker brings in; for a header or footer its
    // flags say which pages it is for (V6): 0x20000000 both, else 0x04000000 odd, else even.
    if let Some(index) = slot_block(data, root, slot::MAIN_TEXT, kind::INDEX)? {
        let (mut headers, mut footers) = (0, 0);
        for entry in index.as_chunks::<16>().0 {
            let flags = u32_at(entry, 0)?;
            if flags & (UNUSED | IN_USE) != UNUSED | IN_USE {
                continue;
            }
            let pages = if flags & 0x2000_0000 != 0 {
                Pages::Both
            } else if flags & 0x0400_0000 != 0 {
                Pages::Odd
            } else {
                Pages::Even
            };
            let (footer, n) = match flags & 0xff {
                2 => (false, &mut headers),
                3 => (true, &mut footers),
                _ => continue,
            };
            *n += 1;
            let i = *n;
            let list = doc.pages_mut(footer);
            if list.len() <= i {
                list.resize(i + 1, Pages::Both);
            }
            list[i] = pages;
        }
    }
    let mut held = Held::default();
    doc.footnotes = blocks(slot::FOOTNOTES)?
        .into_iter()
        .map(|b| story(&[b], &fonts, &colors, &pictures, start(style::FOOTNOTE), &mut held))
        .collect::<Result<_, _>>()?;
    doc.styles = sheet;
    // A ruler names its paragraph style; the model keeps 0 for the story's own.
    let own = |stories: &mut Vec<Story>, style: u8| {
        for ruler in stories.iter_mut().flat_map(Story::rulers_mut).filter(|r| r.style == style) {
            ruler.style = 0;
        }
    };
    own(&mut doc.headers, style::HEADER);
    own(&mut doc.footers, style::FOOTER);
    own(&mut doc.footnotes, style::FOOTNOTE);
    let mut body = vec![std::mem::take(&mut doc.body)];
    own(&mut body, style::BODY);
    doc.body = body.pop().expect("the body");
    doc.give_new_rooms();
    doc.fit_stories();
    doc.fit_sizes();
    Ok(doc)
}

/// What the root and the print record keep of Page Setup.
fn page_setup(doc: &mut Document, root: &[u8], record: Option<&[u8]>) {
    // From Page Setup in the root's tail: the page's height and width, the header's and footer's
    // heights and the Page Wrap Factor, in points.
    let points = |at: usize| u16_at(root, at).ok().filter(|&v| v > 0).map(|v| Twips::points(v.into()));
    if let Some(height) = points(0x136) {
        doc.paper.height = height;
    }
    if let Some(width) = points(0x138) {
        doc.paper.width = width;
    }
    // Reduce or Enlarge is in the print record (F5 reduce75), after 8 bytes.
    if let Some(scale) = record.and_then(|r| laser_writer_scale(r.get(8..)?)) {
        doc.paper.scale = scale;
    }
    if let Some(percent) = u16_at(root, 0x142).ok().filter(|n| (10..=1000).contains(n)) {
        doc.paper.ruler = percent;
    }
    doc.paper.binding = [0x146, 0x14a].map(|at| points(at).unwrap_or_default());
    if let Some(reach) = root.get(0x13a..0x142).filter(|r| r.iter().any(|&b| b != 0)) {
        doc.paper.reach = std::array::from_fn(|i| i16::from_be_bytes([reach[2 * i], reach[2 * i + 1]]));
    }
    doc.paper.footer = u16_at(root, 0x11e).map_or(doc.paper.footer, |v| Twips::points(v.into()));
    doc.paper.header = u16_at(root, 0x120).map_or(doc.paper.header, |v| Twips::points(v.into()));
    if let Some(wrap) = points(0x134) {
        doc.paper.wrap = wrap;
    }
    if let Some(&columns) = root.get(0x168).filter(|&&n| n > 0) {
        doc.paper.columns = columns;
    }
    // Starting Page Number, Auto-Number Footnotes and the notes' Starting Number less 1.
    if let Ok(first) = u16_at(root, 0x130) {
        doc.numbering.first_page = first;
    }
    if let Ok(flags) = u16_at(root, 0x132) {
        doc.numbering.auto_notes = flags & 0x8000 != 0;
        doc.paper.fractional = flags & 0x4000 != 0;
        doc.paper.alternate = flags & 0x1000 != 0;
        doc.paper.fixed_bands = flags & 0x0400 != 0;
    }
    if let Ok(first) = u16_at(root, 0x144) {
        doc.numbering.first_note = first.saturating_add(1);
    }
}

/// Reduce or Enlarge in a Print Manager's record: the word at 50, if the LaserWriter's driver filled
/// it in, whose number is 3. Other printers' records have something else there: 576, 640 and 1728
/// in documents of the ImageWriter's time (O2).
pub(crate) fn laser_writer_scale(record: &[u8]) -> Option<u16> {
    let driver = *record.get(24)?;
    u16_at(record, 50).ok().filter(|&n| driver == 3 && n > 0)
}

/// A text block.
#[derive(Clone)]
pub(crate) struct Block<'a> {
    /// The break before it.
    pub brk: Break,
    /// Whether it is kept on one page.
    pub keep: bool,
    /// The height of its text in pixels, and whether that is more than a page has.
    pub height: u32,
    pub long: bool,
    pub text: &'a [u8],
    /// Its characters that Mac OS Roman lacks, with where their bytes are in `text`.
    pub chars: Cow<'a, [(usize, char)]>,
    /// The room around its paragraphs and tables, by the places of their marks and records.
    pub rooms: Cow<'a, [(usize, Room)]>,
}

/// A table or cell record's fields (T1): its kind, state, a zero, the fill's colour, four
/// borders of two bytes, six zeros, the rectangle, two zeros.
fn cell_record(fields: &[u8], colors: &[Rgb]) -> Option<(CellFormat, CellRect)> {
    let f: &[u8; 28] = fields.get(..28)?.try_into().ok()?;
    let at = |i: usize| i16::from_be_bytes([f[i], f[i + 1]]);
    let format = CellFormat {
        state: f[1],
        byte2: f[2],
        fill: colors.get(usize::from(f[3])).copied().unwrap_or(Rgb::WHITE),
        borders: [[f[4], f[5]], [f[6], f[7]], [f[8], f[9]], [f[10], f[11]]],
        rest: [f[12], f[13], f[14], f[15], f[16], f[17], f[26], f[27]],
    };
    Some((format, CellRect { top: at(18), left: at(20), bottom: at(22), right: at(24) }))
}

/// Where the text read goes: the story, or the last cell of a table being read.
fn target<'a>(
    story: &'a mut Story,
    pos: &'a mut Position,
    table: &'a mut Option<(Table, Position)>,
) -> (&'a mut Story, &'a mut Position) {
    match table {
        Some((t, at)) if !t.cells.is_empty() => (&mut t.cells.last_mut().expect("a cell").story, at),
        _ => (story, pos),
    }
}

/// A story ends with a paragraph mark; the empty paragraph after it is not part of it.
fn drop_last_mark(story: &mut Story) {
    if story.paragraphs.len() > 1 && story.paragraphs.last().is_some_and(|p| p.text().is_empty()) {
        story.paragraphs.pop();
    }
    // A record before it is not the mark's then, but what typing at the end gets (E6 last).
    if let Some(last) = story.paragraphs.last_mut()
        && let Some(mark) = last.mark.take()
        && !last.text().is_empty()
    {
        let end = last.text().len();
        last.hold(end, &mark);
    }
}

/// Gives the places in a story, now read, the formats that typing there gets.
fn hold_places(story: &mut Story, places: &mut Vec<(Position, CharFormat)>) {
    for (at, format) in places.drain(..) {
        if let Some(p) = story.paragraphs.get_mut(at.paragraph)
            && !p.text().is_empty()
            && p.text().is_char_boundary(at.offset)
        {
            p.hold(at.offset, &format);
        }
    }
}

/// The picture with a number (G1, H2): the entries of the table in the settings block, whose first
/// eight are other settings. A picture's block has eight bytes before the picture. Empty if there
/// is none.
fn picture(data: &[u8], table: &[u8], number: u16) -> Vec<u8> {
    let entry = 8 + 12 * usize::from(number);
    let at = u32_at(table, entry + 4).unwrap_or(0) as usize;
    let content = block(data, at, kind::PICTURE).unwrap_or_default();
    content.get(8..).unwrap_or_default().to_vec()
}

/// Text that was read and is not in the story yet.
#[derive(Default)]
struct Pending {
    text: String,
    /// How many paragraphs end in it, and the room around some of them, by their number.
    marks: usize,
    rooms: Vec<(usize, Room)>,
}

/// The ruler and the characters of the last records in an index: they hold until the next ones,
/// also from one header, footer or footnote to the next.
#[derive(Default)]
pub(crate) struct Held {
    ruler: Option<ParaFormat>,
    chars: Option<CharFormat>,
}

/// Reads a story's text blocks into a story. Formatting carries over from one block to the
/// next; a block may start with a page or column break. Text before the first records has what is
/// `held` from the stories before it, or else the ruler and the characters given. `pictures` gives
/// the picture with a number.
pub(crate) fn story(
    blocks: &[Block],
    fonts: &[FontName],
    colors: &[Rgb],
    pictures: &dyn Fn(u16) -> Vec<u8>,
    (ruler, chars): (ParaFormat, CharFormat),
    held: &mut Held,
) -> Result<Story, ReadError> {
    let (ruler, chars) = (held.ruler.clone().unwrap_or(ruler), held.chars.clone().unwrap_or(chars));
    // A paragraph has only the room that is recorded for it.
    let ruler = ParaFormat { room: Room::default(), ..ruler };
    let mut story = Story::new(vec![Paragraph::new("", chars.clone(), ruler)]);
    let mut format = chars;
    let mut pos = Position::new(0, 0);
    // A table being read, with the position in its last cell (T1).
    let mut table: Option<(Table, Position)> = None;
    let mut pending = Pending::default();
    // Places where typing has a format of its own, in the main text and in the last cell.
    let (mut places, mut cell_places) = (Vec::new(), Vec::new());
    let flush = |story: &mut Story, pos: &mut Position, pending: &mut Pending, format: &CharFormat| {
        if !pending.text.is_empty() {
            let first = pos.paragraph;
            *pos = story.insert(*pos, &pending.text, format);
            for (n, room) in pending.rooms.drain(..) {
                story.paragraphs[first + n].format.room = room;
            }
            pending.text.clear();
            pending.marks = 0;
        }
    };
    // The paragraphs of kept blocks: from where such a block starts to where the next starts, and whether it is
    // higher than a page and the next is one of its own for a reason: a break or another kept block.
    let mut kept = Vec::new();
    let mut open: Option<(usize, bool)> = None;
    for Block { brk, keep, long, text, chars, rooms, .. } in blocks {
        let mut rooms = rooms.iter().peekable();
        flush(&mut story, &mut pos, &mut pending, &format);
        let parted = *brk != Break::None || *keep;
        kept.extend(open.take().map(|(first, long)| (first..pos.paragraph, long && parted)));
        if *brk != Break::None {
            story.paragraphs[pos.paragraph].break_before = *brk;
        }
        if *keep {
            open = Some((pos.paragraph, *long));
        }
        let mut at = 0;
        // Whether the last thing read was a character record; the format of the first of several.
        let mut named = false;
        let mut first = None;
        while at < text.len() {
            let start = text[at];
            let room = rooms.next_if(|(place, _)| *place == at).map(|(_, room)| *room);
            if record::MARKERS.contains(&start) {
                at += 1;
                named = false;
                let c = match start {
                    // Mac OS Roman has no soft hyphen; Unicode's is U+00AD.
                    record::SOFT_HYPHEN => '\u{ad}',
                    record::FOOTNOTE => special::FOOTNOTE,
                    record::HEADER => special::HEADER,
                    record::FOOTER => special::FOOTER,
                    _ => continue,
                };
                let (s, p) = target(&mut story, &mut pos, &mut table);
                flush(s, p, &mut pending, &format);
                *p = s.insert(*p, c.encode_utf8(&mut [0; 4]), &format);
                continue;
            }
            // One that the byte does not tell; a leader's byte comes first in its record.
            let unicode = recorded(chars, if start == record::LEADER { at + 1 } else { at });
            if start >= record::FIRST_START {
                at += 1;
                let mut fields = Vec::new();
                loop {
                    match text.get(at) {
                        None => return Err(ReadError::Truncated),
                        Some(&record::END) => break at += 1,
                        Some(_) => fields.push(next_byte(text, &mut at).ok_or(ReadError::Truncated)?),
                    }
                }
                let in_table = table.is_some();
                let (s, p) = target(&mut story, &mut pos, &mut table);
                named &= pending.text.is_empty() && start == record::CHAR;
                flush(s, p, &mut pending, &format);
                // The ruler the text has here: a record holds until the next one, also from
                // cell to cell and past a table's end.
                let ruler = s.paragraphs[p.paragraph].format.clone();
                match start {
                    record::CHAR => {
                        format = char_format(&fields, fonts, colors).unwrap_or(format);
                        held.chars = Some(format.clone());
                        // An empty paragraph keeps the format typing there gets. Where its mark
                        // has another one, a second record gives that (E6 leave, back: a line
                        // made bold and left; the text typed there later was bold).
                        // The same goes for a place in the text (E6 word).
                        if !named {
                            s.paragraphs[p.paragraph].set_empty_format(&format);
                            first = Some(format.clone());
                        } else if let Some(f) = first.take() {
                            let places = if in_table { &mut cell_places } else { &mut places };
                            places.push((*p, f));
                        }
                        named = true;
                    }
                    record::PARA => {
                        // Story::insert gives each new paragraph the ruler of the one before.
                        if let Some(f) = para_format(&fields) {
                            held.ruler = Some(f.clone());
                            s.paragraphs[p.paragraph].format = f;
                        }
                    }
                    record::FIELD => {
                        if let Some(&n) = fields.first() {
                            *p = s.insert(*p, special::field(n).encode_utf8(&mut [0; 4]), &format);
                        }
                    }
                    record::LEADER => {
                        *p = match fields.first().map(|&b| unicode.unwrap_or(mac_roman::decode_byte(b))) {
                            Some(leader) => s.insert_leader(*p, leader, &format),
                            None => s.insert(*p, "\t", &format),
                        }
                    }
                    record::GRAPHIC => {
                        if let Some(g) = Graphic::from_record(&fields, pictures) {
                            *p = s.insert_graphic(*p, Arc::new(g), &format);
                        }
                    }
                    record::TABLE => match (fields.first(), cell_record(&fields, colors)) {
                        // In an open table any record that is not its end is a cell's.
                        (Some(1 | 2), Some((cell, rect))) if table.is_some() => {
                            if let Some((t, at)) = table.as_mut() {
                                if let Some(last) = t.cells.last_mut() {
                                    drop_last_mark(&mut last.story);
                                    hold_places(&mut last.story, &mut cell_places);
                                }
                                let paragraph = Paragraph::new("", format.clone(), ruler);
                                let story = Story::new(vec![paragraph]);
                                t.cells.push(Cell { format: cell, rect, story, of_word: None });
                                *at = Position::new(0, 0);
                            }
                        }
                        (Some(1), Some((cell, rect))) => {
                            // A table stands between paragraphs.
                            if pos.offset > 0 {
                                pos = story.insert(pos, "\r", &format);
                            }
                            let ruler = ParaFormat { room: room.unwrap_or_default(), ..ruler };
                            let t = Table { ruler, format: cell, rect, cells: Vec::new() };
                            table = Some((t, Position::new(0, 0)));
                        }
                        (Some(0), _) => {
                            if let Some((mut t, _)) = table.take() {
                                if let Some(last) = t.cells.last_mut() {
                                    drop_last_mark(&mut last.story);
                                    hold_places(&mut last.story, &mut cell_places);
                                }
                                crate::table::mend(&mut t);
                                let after = &mut story.paragraphs[pos.paragraph];
                                after.table_before = Some(Box::new(t));
                                after.format = ruler;
                                // The formats carry on out of the last cell too.
                                after.set_empty_format(&format);
                            }
                        }
                        _ => {}
                    },
                    // Other kinds are not known.
                    _ => {}
                }
                continue;
            }
            match next_byte(text, &mut at) {
                Some(b) => {
                    pending.rooms.extend(room.map(|room| (pending.marks, room)));
                    pending.marks += usize::from(start == b'\r');
                    pending.text.push(unicode.unwrap_or(mac_roman::decode_byte(b)));
                }
                None => break,
            }
        }
    }
    let (s, p) = target(&mut story, &mut pos, &mut table);
    flush(s, p, &mut pending, &format);
    kept.extend(open.map(|(first, long)| (first..pos.paragraph + 1, long)));
    // A paragraph follows every table, so the mark before it stays.
    if story.paragraphs.last().is_none_or(|p| p.table_before.is_none()) {
        drop_last_mark(&mut story);
    }
    for (range, all) in kept {
        let range = range.start..range.end.min(story.paragraphs.len());
        let mut tables = range.clone().filter(|&p| story.paragraphs[p].table_before.is_some());
        // A table and the paragraph after it are such a block without being asked (P20). The first WriteThen
        // put all the text behind a table in its block, up to a break or another kept one: where that is more
        // than fits on a page, nobody asked for it.
        let first = tables.next() == Some(range.start) && tables.next().is_none();
        if first && (range.len() == 1 || all) {
            continue;
        }
        let anew = range.start > 0 && story.paragraphs[range.start - 1].keep;
        for p in story.paragraphs.iter_mut().take(range.end).skip(range.start) {
            p.keep = true;
        }
        if let Some(first) = story.paragraphs.get_mut(range.start) {
            first.keep_anew = anew && first.break_before == Break::None;
        }
    }
    hold_places(&mut story, &mut places);
    Ok(story)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::{Numbering, Paper};

    #[test]
    fn rejects_other_files() {
        assert_eq!(read(b"%PDF-1.4").unwrap_err(), ReadError::NotWriteNow);
    }

    /// A header without records has the formatting of the one before it (O2, BatchPrint_Manual).
    #[test]
    fn formatting_holds_from_one_header_to_the_next() {
        let start = || (ParaFormat::default(), CharFormat::default());
        let mut held = Held::default();
        let fonts = ["Geneva".into(), "Times".into()];
        let mut read = |text: &[u8]| {
            let chars = Cow::default();
            let rooms = Cow::default();
            let block = Block { brk: Break::None, keep: false, height: 0, long: false, text, chars, rooms };
            story(&[block], &fonts, &[Rgb::BLACK], &|_| Vec::new(), start(), &mut held)
                .unwrap()
                .paragraphs
                .remove(0)
        };
        let plain = read(b"Plain\r");
        assert_eq!((&plain.format, plain.format_at(1)), (&start().0, &start().1));
        let first = read(b"\xff\0\x01\0\x12\0\0\0\0\0\0\0\0\0\0\xf7First\r");
        let second = read(b"Second\r");
        assert_eq!((&*second.format_at(1).font, second.format_at(1).size), ("Times", 18));
        assert_eq!((&first.format, first.format_at(1)), (&second.format, second.format_at(1)));
    }

    /// B1: a file holds the document as it was saved the time before, until Revert to Backup.
    #[test]
    fn lab_backup() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let texts = |name: &str| {
            let data = std::fs::read(std::path::Path::new(&lab).join("docs/B1").join(name)).ok()?;
            Some((read(&data).unwrap().body.text(), backup(&data).map(|d| d.0.body.text())))
        };
        for (name, now, before) in [
            ("twice.first", "One ", Some("")),
            ("place.wn", "One Two ", Some("One ")),
            ("twice.wn", "One ", None),
        ] {
            let Some(found) = texts(name) else { continue };
            assert_eq!(found, (now.to_owned(), before.map(str::to_owned)), "{name}");
        }
    }

    /// DD1: the selection's place in documents saved right after something was typed there.
    #[test]
    fn lab_place() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        for (name, paragraph, offset) in [("text.wn", 0, 17), ("ruler.wn", 1, 1), ("where.wn", 0, 7)] {
            let path = std::path::Path::new(&lab).join("docs/DD1").join(name);
            let Ok(data) = std::fs::read(path) else { continue };
            let at = place(&data).expect("a place");
            let caret = Selection::caret(Position::new(paragraph, offset));
            assert_eq!((at.part, at.selection), (Part::Body, caret), "{name}");
        }
    }

    /// MK9: documents saved with Show Markers, Show Invisibles and Hide Graphics on, and with them off.
    #[test]
    fn lab_switches_are_kept() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let docs = std::path::Path::new(&lab).join("docs");
        for (name, on) in [
            ("MK9/four", [false, true, false]),
            ("MK9/markers", [true, false, false]),
            ("MK9/graphics", [false, false, true]),
            ("MK8/headtable", [false, true, false]),
            ("MK3/both", [true, true, false]),
            ("O2/terminal.doc_5.1.88", [true, true, false]),
            ("O2/Columnbo_info_WN", [false; 3]),
            ("MK8/print", [false; 3]),
            ("MK1/footnote", [true, false, false]),
            ("G2/hide", [false, false, true]),
            ("G2/center", [false; 3]),
        ] {
            let Ok(data) = std::fs::read(docs.join(format!("{name}.wn"))) else { continue };
            let Switches { markers, invisibles, no_graphics } = place(&data).expect("a place").switches;
            assert_eq!([markers, invisibles, no_graphics], on, "{name}");
        }
    }

    #[test]
    fn escaped_bytes() {
        let text = [0xf0, 0x0f, 0xf0, 0x0c, 0x41];
        let mut at = 0;
        let got: Vec<u8> = std::iter::from_fn(|| next_byte(&text, &mut at)).collect();
        assert_eq!(got, [0xff, 0xfc, 0x41]);
    }

    /// Reads the F1 corpus in the private lab, if there is one: each variant formats "bravo" in
    /// "Alpha bravo charlie." in one way.
    #[test]
    fn lab_corpus_f1() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else {
            return;
        };
        let dir = std::path::Path::new(&lab).join("docs/F1");
        let Ok(entries) = std::fs::read_dir(&dir) else {
            return;
        };
        let mut seen = 0;
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().is_none_or(|e| e != "wn") {
                continue;
            }
            let name = path.file_stem().unwrap().to_string_lossy().into_owned();
            let doc = read(&std::fs::read(&path).unwrap()).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert_eq!(doc.body.text(), "Alpha bravo charlie.", "{name}");
            let p = &doc.body.paragraphs[0];
            let base = p.format_at(1);
            assert_eq!(*base, CharFormat::default(), "{name}: Alpha");
            let b = p.format_at(8);
            let expect = |ok: bool| assert!(ok, "{name}: bravo is {b:?}");
            match name.as_str() {
                "plain" => expect(b == base),
                "bold" => expect(b.bold),
                "italic" => expect(b.italic),
                "bolditalic" => expect(b.bold && b.italic),
                "underline" => expect(b.underline == Underline::Single),
                "underdouble" => expect(b.underline == Underline::Double),
                "underthick" => expect(b.underline == Underline::Thick),
                "undergray" => expect(b.underline == Underline::Gray),
                "undercharcoal" => expect(b.underline == Underline::Charcoal),
                "underdashed" => expect(b.underline == Underline::Dashed),
                "underdotted" => expect(b.underline == Underline::Dotted),
                "outline" => expect(b.outline),
                "shadow" => expect(b.shadow),
                "condense" => expect(b.condense),
                "extend" => expect(b.extend),
                "strike" => expect(b.strike),
                "super" => expect(b.vertical == VerticalPosition::Superscript(4)),
                "sub" => expect(b.vertical == VerticalPosition::Subscript(4)),
                "times" => expect(b.font == "Times"),
                "courier" => expect(b.font == "Courier"),
                "twofonts" => expect(b.font == "Times" && p.format_at(14).font == "Courier"),
                "size24" => expect(b.size == 24),
                "size9" => expect(b.size == 9),
                "red" => expect(b.color == Rgb { red: 0xaaaa, green: 0, blue: 0 }),
                "blue" => expect(b.color == Rgb { red: 0, green: 0, blue: 0xffff }),
                other => panic!("unexpected variant {other}"),
            }
            if name != "twofonts" {
                assert_eq!(p.format_at(14), base, "{name}: charlie");
            }
            seen += 1;
        }
        assert!(seen > 0, "no documents in {}", dir.display());
    }

    /// Reads the F2 corpus in the private lab, if there is one: each variant changes the ruler of
    /// the one paragraph "Alpha bravo charlie." in one way.
    /// The size of the sheet in a file's print record.
    fn sheet(data: &[u8]) -> [u8; 4] {
        let root = block(data, root_offset(data).unwrap(), kind::ROOT).unwrap();
        let table = slot_block(data, root, slot::SETTINGS, kind::SETTINGS).unwrap().unwrap();
        let record = block(data, u32_at(table, 12).unwrap() as usize, kind::PRINT_RECORD).unwrap();
        record[8 + 26..8 + 30].try_into().unwrap()
    }

    /// F5: one Page Setup setting changed per document. Read as set, and the same after our
    /// writer wrote it.
    #[test]
    fn lab_page_setup_f5() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let dir = std::path::Path::new(&lab).join("docs/F5");
        let Ok(entries) = std::fs::read_dir(&dir) else { return };
        let size = |w, h, scale| Paper::of_size(w, h, scale).unwrap();
        let mut seen = 0;
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().is_none_or(|e| e != "wn") {
                continue;
            }
            let name = path.file_stem().unwrap().to_string_lossy().into_owned();
            let doc = read(&std::fs::read(&path).unwrap()).unwrap_or_else(|e| panic!("{name}: {e}"));
            let (mut paper, mut numbering) = (Paper::LETTER, Numbering::default());
            match name.as_str() {
                "control" | "control2" | "control3" => {}
                "startpage5" => numbering.first_page = 5,
                "footstart3" => numbering.first_note = 3,
                "nofootnum" => numbering.auto_notes = false,
                "hfheight" => {
                    paper.fixed_bands = true;
                    (paper.header, paper.footer) = (Twips::points(108), Twips::points(36));
                }
                "columns2" => paper.columns = 2,
                "binding" => {
                    paper.binding = [Twips::points(36), Twips::points(18)];
                    paper.width = Twips::points(558);
                }
                "alternate" => paper.alternate = true,
                "fracwidths" => paper.fractional = true,
                "reduce75" => paper = size(612.0, 792.0, 75),
                "landscape" => paper = size(792.0, 612.0, 100),
                "legal" => paper = size(612.0, 1008.0, 100),
                "a4" => paper = size(595.0, 842.0, 100),
                "b5" => paper = size(499.0, 708.0, 100),
                "a4land" => {
                    paper = size(842.0, 595.0, 100);
                    paper.reach = [29, 31, 567, 812];
                }
                other => panic!("unexpected variant {other}"),
            }
            assert_eq!((doc.paper, doc.numbering), (paper, numbering), "{name}");
            let metrics = crate::layout::ScreenMetrics::default();
            let written = crate::wn_write::write(&doc, &metrics);
            let again = read(&written).unwrap();
            assert_eq!((again.paper, again.numbering), (paper, numbering), "{name} written");
            assert_eq!(sheet(&written), sheet(&std::fs::read(&path).unwrap()), "{name}'s sheet");
            seen += 1;
        }
        assert!(seen >= 17, "{seen} documents in {}", dir.display());
    }

    #[test]
    fn lab_corpus_f2() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let dir = std::path::Path::new(&lab).join("docs/F2");
        let Ok(entries) = std::fs::read_dir(&dir) else { return };
        let tab = |inches_x2: i32, kind: TabKind| Tab { position: Twips::inches(inches_x2) / 2, kind };
        let mut seen = 0;
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().is_none_or(|e| e != "wn") {
                continue;
            }
            let name = path.file_stem().unwrap().to_string_lossy().into_owned();
            let doc = read(&std::fs::read(&path).unwrap()).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert_eq!(doc.body.text(), "Alpha bravo charlie.", "{name}");
            let mut want = ParaFormat::default();
            let half = Twips::inches(1) / 2;
            match name.as_str() {
                "plain" | "align1" => {}
                "align2" => want.alignment = Alignment::Justify,
                "align3" => want.alignment = Alignment::Center,
                "align4" => want.alignment = Alignment::Right,
                "left150" => {
                    want.left_margin += half;
                    want.first_line += half;
                }
                "first150" => want.first_line += half,
                "right700" => want.right_margin += half,
                "tableft300" | "tabcenter300" | "tabright300" | "tabdecimal300" => {
                    let kind = match name.as_str() {
                        "tableft300" => TabKind::Left,
                        "tabcenter300" => TabKind::Center,
                        "tabright300" => TabKind::Right,
                        _ => TabKind::Decimal,
                    };
                    want.tabs.insert(2, tab(6, kind));
                }
                "tabremove150" => {
                    want.tabs.remove(0);
                }
                "spacing1" => want.line_spacing = LineSpacing::Flexible(Twips::points(15)),
                "spacing2" => want.line_spacing = LineSpacing::Flexible(Twips::points(17)),
                "fixed" => want.line_spacing = LineSpacing::Fixed(Twips::points(16)),
                other => panic!("unexpected variant {other}"),
            }
            assert_eq!(doc.body.paragraphs[0].format, want, "{name}");
            seen += 1;
        }
        assert!(seen > 0, "no documents in {}", dir.display());
    }

    /// Reads the F3 corpus in the private lab, if there is one: document structure. Headers,
    /// footers, footnotes and fields are not read yet; only the main text is checked.
    #[test]
    fn lab_corpus_f3() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let dir = std::path::Path::new(&lab).join("docs/F3");
        let Ok(entries) = std::fs::read_dir(&dir) else { return };
        let half = Twips::inches(1) / 2;
        let mut seen = 0;
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().is_none_or(|e| e != "wn") {
                continue;
            }
            let name = path.file_stem().unwrap().to_string_lossy().into_owned();
            let doc = read(&std::fs::read(&path).unwrap()).unwrap_or_else(|e| panic!("{name}: {e}"));
            let want = match name.as_str() {
                "twopara" | "secondruler" | "returnafter" | "pagebreak" | "columnbreak" => {
                    "Alpha bravo.\rCharlie delta."
                }
                "inherit" => "\rCharlie delta.Alpha bravo.",
                "tab" => "Alpha\tbravo.",
                "keep" | "keepcross" | "headerstyle" => "Alpha bravo.",
                "softhyphen" => "Alpha bra\u{ad}vo charlie.",
                "highchars" => "Alpha \u{f8ff}\u{b8}\u{2c7}\u{2d9}\u{2da} charlie.",
                "header" => "Alpha bravo.\u{e001} Charlie.",
                "footer" => "Alpha bravo.\u{e002} Charlie.",
                "footnote" => "Alpha bravo\u{e000} charlie.",
                "twonotes" => "Alpha\u{e000} bravo\u{e000} charlie.",
                "pagenum" => "Page \u{e010} of the text.",
                other => panic!("unexpected variant {other}"),
            };
            assert_eq!(doc.body.text(), want, "{name}");
            let first = &doc.body.paragraphs[0].format;
            match name.as_str() {
                "secondruler" => {
                    assert_eq!(*first, ParaFormat::default(), "{name}");
                    assert_eq!(doc.body.paragraphs[1].format.left_margin, Twips::inches(1) + half, "{name}");
                }
                // One record, both paragraphs indented on screen.
                "inherit" | "returnafter" => {
                    for p in &doc.body.paragraphs {
                        assert_eq!(p.format.left_margin, Twips::inches(1) + half, "{name}");
                    }
                }
                "headerstyle" => assert_eq!(first.alignment, Alignment::Center, "{name}"),
                "pagebreak" => assert_eq!(doc.body.paragraphs[1].break_before, Break::Page, "{name}"),
                "columnbreak" => assert_eq!(doc.body.paragraphs[1].break_before, Break::Column, "{name}"),
                _ => {}
            }
            // Every document has the default header and footer: four empty paragraphs.
            let texts = |stories: &[Story]| stories.iter().map(Story::text).collect::<Vec<_>>();
            let mut headers = vec!["\r\r\r".to_owned()];
            let mut footers = vec!["\r\r\r".to_owned()];
            let mut notes: Vec<String> = Vec::new();
            match name.as_str() {
                "header" => headers.push("\r\r\rHead text.".to_owned()),
                "footer" => footers.push("Foot text.\r\r\r".to_owned()),
                "footnote" => notes.push("\u{e013}Note text.".to_owned()),
                "twonotes" => {
                    notes.push("\u{e013}First note.".to_owned());
                    notes.push("\u{e013}Second note.".to_owned());
                }
                _ => {}
            }
            assert_eq!(texts(&doc.headers), headers, "{name}");
            assert_eq!(texts(&doc.footers), footers, "{name}");
            assert_eq!(texts(&doc.footnotes), notes, "{name}");
            seen += 1;
        }
        assert!(seen > 0, "no documents in {}", dir.display());
    }
}
