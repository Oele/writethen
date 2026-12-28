//! Writing WriteNow 4 documents (spec/file-format.md).
//!
//! The file has the shape of a document WriteNow has just created and saved once: every block
//! a new document has, in one chain, and one root. What the spec does not explain yet is
//! written as a new document has it (spec/file-format.md gives those values field by field).
//! Not written yet: keep-together, character styles on text other than footnote references
//! and numbers, the paper size and Page Setup settings other than those the model holds.

use std::borrow::Cow;
use std::sync::Arc;

use crate::document::{
    Break, CellFormat, CellRect, Document, Numbering, Pages, Paper, Paragraph, Story, Table, special,
};
use crate::format::{Alignment, CharFormat, FontName, LineSpacing, ParaFormat, Rgb, Tab, TabKind};
use crate::graphic::Graphic;
use crate::layout::{Frame, Metrics, Numbers, Widths, lay_out_in};
use crate::of_word;
use crate::place::{Switches, WindowPlace};
use crate::print::Part;
use crate::rooms;
use crate::session::ViewKind;
use crate::style::{self, StyleSheet};
use crate::unicode::{Coded, Written};
use crate::units::Twips;
use crate::wn::tail;

const HEADER: usize = 16;
const USED: u32 = 0x4000_0000;
const UNUSED: u32 = 0xc000_0000;
/// Root slots 4 (settings) and 7 (fonts) have this flag in every document seen.
const USED_SETTINGS: u32 = 0x6000_0000;
/// Index entry flags: the block holds character or paragraph format records.
const HOLDS_CHAR_RECORDS: u32 = 0x2000_0000;
const HOLDS_PARA_RECORDS: u32 = 0x0400_0000;
/// Index entry flags: the block starts a new page; with the column bit, a new column.
const PAGE_BREAK: u32 = 0x1000_0000;
const COLUMN_BREAK: u32 = 0x0800_0000;
const KEEP: u32 = 0x0100_0000;
/// The block has a table (T1).
const TABLE: u32 = 0x0020_0000;
/// Main text index entries for a footnote, header or footer that a marker in the main text
/// brings in. The unused bit is set, so a reader that skips unused entries skips these.
const ATTACHED_FOOTNOTE: u32 = 0xc000_0001;
const ATTACHED_HEADER: u32 = 0xe000_0002;
const ATTACHED_FOOTER: u32 = 0xe000_0003;
/// An attached header's or footer's flags for odd pages only, and the bits that say "both"
/// (V6); without either, even pages only.
const PAGES_ODD: u32 = 0x0400_0000;
const PAGES_BOTH: u32 = 0x2000_0000;
/// The style numbers of a new document's style sheet.
const BODY: u8 = style::BODY;
const HEADER_STYLE: u8 = style::HEADER;
const FOOTER_STYLE: u8 = style::FOOTER;
const FOOTNOTE_STYLE: u8 = style::FOOTNOTE;
const FOOTNOTE_NUMBER_STYLE: u8 = style::FOOTNOTE_NUMBER;
const FOOTNOTE_REFERENCE_STYLE: u8 = style::FOOTNOTE_REFERENCE;

/// Writes `doc` as a WriteNow 4 document. `metrics` gives the heights of the text that the
/// index blocks record (WriteNow's own screen fonts make these match what it would write).
pub fn write(doc: &Document, metrics: &dyn Metrics) -> Vec<u8> {
    write_at(doc, metrics, &WindowPlace::start(&doc.paper))
}

/// The same with the window somewhere else than at the start, where it is again when the document is
/// opened (WP1; `wn::place`).
pub fn write_at(doc: &Document, metrics: &dyn Metrics, place: &WindowPlace) -> Vec<u8> {
    ToWrite::new(doc.clone(), metrics, place, &KnownHeights::default()).bytes()
}

/// How high the lines of the main text's paragraphs are together, and all of each note, where that is known
/// before: then they need not be broken into lines for the file, which takes longer than all the rest.
#[derive(Default)]
pub(crate) struct KnownHeights {
    pub body: Vec<Option<f64>>,
    pub notes: Vec<Option<f64>>,
}

/// Those of all that a file has.
struct Heights {
    body: Vec<f64>,
    bands: Vec<f64>,
    notes: Vec<f64>,
}

impl Heights {
    fn of(doc: &Document, metrics: &dyn Metrics, known_heights: &KnownHeights) -> Heights {
        let metrics = &Widths::new(metrics, doc.paper.fractional);
        let known = |list: &[Option<f64>], i: usize| list.get(i).copied().flatten();
        let first = numbers(doc);
        let mut numbers = first;
        let height = |(i, p): (usize, &Paragraph)| {
            let shown = numbers.after(p.table_marks().notes);
            numbers = shown.after(p.marks().notes);
            known(&known_heights.body, i).unwrap_or_else(|| lines_height(p, doc, metrics, &shown))
        };
        let note = |(i, story)| {
            let numbers = Numbers { note: first.note + i, ..first };
            known(&known_heights.notes, i).unwrap_or_else(|| story_height(story, doc, metrics, &numbers))
        };
        Heights {
            body: doc.body.paragraphs.iter().enumerate().map(height).collect(),
            bands: bands(doc).iter().map(|(story, _)| story_height(story, doc, metrics, &first)).collect(),
            notes: doc.footnotes.iter().enumerate().map(note).collect(),
        }
    }
}

/// A document for a file, with all that takes the fonts: the rest any thread can do.
pub struct ToWrite {
    doc: Document,
    place: WindowPlace,
    heights: Heights,
}

impl ToWrite {
    pub(crate) fn new(
        doc: Document,
        metrics: &dyn Metrics,
        place: &WindowPlace,
        known: &KnownHeights,
    ) -> ToWrite {
        let heights = Heights::of(&doc, metrics, known);
        ToWrite { doc, place: *place, heights }
    }

    /// The heights it has, for the next time.
    pub(crate) fn heights(&self) -> (&[f64], &[f64]) {
        (&self.heights.body, &self.heights.notes)
    }

    /// The file.
    pub fn bytes(&self) -> Vec<u8> {
        write_known(&self.doc, &self.place, &self.heights)
    }

    /// The same as a copy that a shell keeps, with what the document has of a Word file.
    pub fn copy(&self, told: &of_word::copy::Told) -> Vec<u8> {
        let mut bytes = self.bytes();
        of_word::copy::add(&mut bytes, &self.doc, told);
        bytes
    }
}

/// What the first paragraph shows, in a file always with the notes' numbers.
pub(crate) fn numbers(doc: &Document) -> Numbers {
    Numbers { auto: true, ..Numbers::of(&doc.numbering) }
}

fn write_known(doc: &Document, place: &WindowPlace, known: &Heights) -> Vec<u8> {
    let mut tables = Tables::new();
    let mut out = Out::new();

    // The texts first, then the blocks that point at them.
    // The main text, one block from each page or column break to the next, and one for each
    // run of kept paragraphs (MK2). A long text is cut between paragraphs: WriteNow does not
    // open a block taller than 32767 pixels, and cuts its own texts long before that (F9).
    let mut main_index = Vec::new();
    // The selection's two ends: the paragraph and the offset in it, and then the block and the offset in
    // that.
    // The paragraphs are known by where they are in memory, which copies of a story have in common: so this
    // one gets a list of its own.
    let part = if doc.story(place.part).is_some() { place.part } else { Part::Body };
    let mut own = doc.clone();
    own.own_story(part);
    let doc = &own;
    let story = doc.story(part).unwrap_or(&doc.body);
    let sought = [place.selection.start(), place.selection.end()]
        .map(|at| story.paragraphs.get(at.paragraph).map(|p| (p, at.offset)));
    let mut ends = [None; 2];
    let mut encoder = Encoder::new(BODY, &doc.styles, sought);
    let paragraphs = &doc.body.paragraphs;
    let heights: Vec<f64> =
        paragraphs.iter().zip(&known.body).map(|(p, lines)| table_height(p) + lines).collect();
    let window = crate::paginate::PageFrame::of(&doc.paper).window();
    let mut from = 0;
    while from < paragraphs.len() {
        let mut height = heights[from];
        let to = (from + 1..paragraphs.len())
            .find(|&i| {
                height += heights[i];
                height > BLOCK_HEIGHT || paragraphs[i].starts_block(&paragraphs[i - 1])
            })
            .unwrap_or(paragraphs.len());
        let group = &paragraphs[from..to];
        let b = encoder.block(group, &mut tables);
        let at = out.coded(kind::TEXT, &b.text);
        b.ends(at, &mut ends);
        let mut e = b.entry(at, heights[from..to].iter().sum::<f64>() as u32);
        let brk = match group[0].break_before {
            Break::None => 0,
            Break::Page => PAGE_BREAK,
            Break::Column => PAGE_BREAK | COLUMN_BREAK,
        };
        // A block with a table has Keep too (T1). WriteNow ends in a system error when it prints one with a
        // paragraph that is too tall for a page (P20 long), but not without Keep (newlong). Other tables need it:
        // where they do not fit on the page, WriteNow prints lines off the paper without it (newfull, newtall).
        let text = |p: &Paragraph, height: &f64| {
            height - p.table_before.as_ref().map_or(0.0, |t| f64::from(t.rect.bottom))
        };
        let long = group.iter().zip(&heights[from..to]).any(|(p, height)| text(p, height) > window);
        let keep = if group[0].keep || b.table && !long { KEEP } else { 0 };
        let flags = u32::from_be_bytes([e[0], e[1], e[2], e[3]]) | brk | keep;
        set_u32(&mut e, 0, flags);
        main_index.push((e, group.iter().flat_map(|p| p.markers()).collect::<Vec<char>>()));
        from = to;
    }
    let mut hf_index = Vec::new();
    let mut hf_blocks = Vec::new();
    for ((story, style), height) in bands(doc).iter().zip(&known.bands) {
        let b = Encoder::new(*style, &doc.styles, sought).block(&story.paragraphs, &mut tables);
        let at = out.coded(kind::TEXT, &b.text);
        hf_index.push(b.entry(at, *height as u32));
        hf_blocks.push(at);
        b.ends(at, &mut ends);
    }
    let mut footnote_index = Vec::new();
    let mut footnote_blocks = Vec::new();
    for (story, height) in doc.footnotes.iter().zip(&known.notes) {
        let b = Encoder::new(FOOTNOTE_STYLE, &doc.styles, sought).block(&story.paragraphs, &mut tables);
        let at = out.coded(kind::TEXT, &b.text);
        footnote_index.push(b.entry(at, *height as u32));
        footnote_blocks.push(at);
        b.ends(at, &mut ends);
    }
    // One that is nowhere is at the start.
    let ends = match ends {
        [Some(start), Some(end)] => [start, end],
        _ => [(0x30, HEADER as u32); 2],
    };
    // After each of its text blocks, the main text's index lists what the footnote references and the
    // new header and footer markers in it bring in, in the order of the markers. Without these entries
    // WriteNow stopped the Mac on opening (F6), and with those of a block after the next one it ran out
    // of memory (UC1).
    let (mut footnotes, mut hfs) = (footnote_blocks.into_iter(), hf_blocks.into_iter().skip(2));
    let (mut headers, mut footers) = (0, 0);
    let pages = |flags: u32, pages: Pages| match pages {
        Pages::Both => flags,
        Pages::Odd => flags & !PAGES_BOTH | PAGES_ODD,
        Pages::Even => flags & !PAGES_BOTH,
    };
    let mut attached = |c: char| -> Option<Vec<u8>> {
        let (flags, block) = match c {
            special::FOOTNOTE => (ATTACHED_FOOTNOTE, footnotes.next()),
            special::HEADER => {
                headers += 1;
                (pages(ATTACHED_HEADER, doc.pages(false, headers)), hfs.next())
            }
            special::FOOTER => {
                footers += 1;
                (pages(ATTACHED_FOOTER, doc.pages(true, footers)), hfs.next())
            }
            _ => return None,
        };
        let mut e = entry(flags, block?);
        put_u32(&mut e, 0);
        Some(e)
    };
    let mut entries = Vec::new();
    for (text, markers) in main_index {
        entries.extend(text);
        markers.into_iter().filter_map(&mut attached).for_each(|e| entries.extend(e));
    }

    let main_index_at = out.block(kind::INDEX, &entries);
    let hf_index_at = out.block(kind::INDEX, &hf_index.concat());
    let footnote_index_at = out.block(kind::INDEX, &footnote_index.concat());
    let print_at = out.block(kind::PRINT_RECORD, &print_record(&doc.paper));
    let settings13_at = out.block(kind::SETTINGS_13, &settings_13());
    // Pictures have numbers from 8 on in the table of the settings block (H2).
    let pictures: Vec<(u32, u32)> =
        tables.pictures.iter().map(|g| out.block(kind::PICTURE, &[&[0; 8], g.pict()].concat())).collect();
    let mut settings = Vec::new();
    put_u32(&mut settings, u32::from(FIRST_PICTURE) + pictures.len() as u32);
    put_u32(&mut settings, 0);
    for i in 0..8 {
        match i {
            0 => settings.extend(entry(USED, print_at)),
            1 => settings.extend(entry(USED, settings13_at)),
            _ => settings.extend(entry(UNUSED, (0, 0))),
        }
    }
    settings.extend(pictures.into_iter().flat_map(|at| entry(USED, at)));
    let settings_at = out.block(kind::SETTINGS, &settings);
    let styles = style_sheet(&doc.styles, &mut tables);
    let colors_at = out.block(kind::COLORS, &tables.color_table());
    let styles_at = out.coded(kind::STYLES, &styles);
    let ruled =
        doc.styles.0.iter().enumerate().filter_map(|(i, s)| Some((i + 1, s.as_ref()?.para.as_ref()?.room)));
    out.rooms.numbered(styles_at.0, &styles.bytes, ruled);
    let fonts_at = out.coded(kind::FONTS, &tables.font_table());
    let unknown7_at = out.block(kind::UNKNOWN_7, &[0; 8]);
    // What the characters are that Mac OS Roman lacks, in a block that nothing points at: WriteNow leaves
    // it where it is, as it does with the blocks of the document as it was before (UC1).
    for record in std::mem::take(&mut out.unicode).records(usize::MAX) {
        out.block(kind::OWN, &record);
    }
    // The room between paragraphs, which WriteNow does not have, in another one.
    for record in std::mem::take(&mut out.rooms).records(usize::MAX) {
        out.block(kind::OWN, &record);
    }

    let mut root = Vec::new();
    // The previous root: none (a new document's template has this entry too).
    root.extend(entry(USED, (0, 0)));
    root.extend([0; 8]);
    for slot in [
        (USED, main_index_at),
        (USED, hf_index_at),
        (USED, footnote_index_at),
        (UNUSED, (0, 0)),
        (USED_SETTINGS, settings_at),
        (USED, colors_at),
        (USED, styles_at),
        (USED_SETTINGS, fonts_at),
        (USED, unknown7_at),
        (UNUSED, (0, 0)),
    ] {
        root.extend(entry(slot.0, slot.1));
    }
    let root_len = HEADER + root.len() + ROOT_TAIL;
    let end = out.data.len() + root_len;
    root.extend(root_tail(place, ends, end, &doc.paper, &doc.numbering));
    let root_at = out.block(kind::ROOT, &root);

    let mut data = out.data;
    // The root's second header field holds its own offset, as in a root WriteNow writes when it
    // saves. WriteNow does not need it (F4), but libmwaw (used as a black box) does not read
    // the file without it.
    set_u32(&mut data, root_at.0 as usize + 4, root_at.0);
    data[0x10..0x20].copy_from_slice(&[entry(USED, root_at), vec![0; 4]].concat());
    // Nothing after the chain, as in a document that WriteNow has closed: more it would cut off when it
    // closes the document, and give the file a new date (ZE1).
    data
}

mod kind {
    pub const ROOT: u16 = 0;
    pub const INDEX: u16 = 1;
    pub const TEXT: u16 = 2;
    pub const SETTINGS: u16 = 3;
    pub const COLORS: u16 = 4;
    pub const STYLES: u16 = 5;
    pub const FONTS: u16 = 6;
    pub const UNKNOWN_7: u16 = 7;
    pub const SETTINGS_13: u16 = 13;
    pub const PICTURE: u16 = 14;
    pub const PRINT_RECORD: u16 = 15;
    /// WriteThen's own: "WT".
    pub const OWN: u16 = 0x5754;
}

fn put_u16(v: &mut Vec<u8>, n: u16) {
    v.extend(n.to_be_bytes());
}

fn put_u32(v: &mut Vec<u8>, n: u32) {
    v.extend(n.to_be_bytes());
}

fn set_u16(v: &mut [u8], at: usize, n: u16) {
    v[at..at + 2].copy_from_slice(&n.to_be_bytes());
}

fn set_u32(v: &mut [u8], at: usize, n: u32) {
    v[at..at + 4].copy_from_slice(&n.to_be_bytes());
}

/// An entry of the root, an index or the settings table: flags, offset, length.
fn entry(flags: u32, (offset, len): (u32, u32)) -> Vec<u8> {
    [flags, offset, len].iter().flat_map(|n| n.to_be_bytes()).collect()
}

/// The file being written: the 0x30 bytes of file header, then the chain of blocks.
struct Out {
    data: Vec<u8>,
    unicode: Written,
    rooms: rooms::Written,
}

impl Out {
    fn new() -> Out {
        let mut data = vec![0; 0x30];
        data[..8].copy_from_slice(b"WriteNow");
        data[8..12].copy_from_slice(&[0, 2, 0, 1]);
        Out { data, unicode: Written::default(), rooms: rooms::Written::default() }
    }

    /// Appends a block with characters that Mac OS Roman may lack, and with paragraphs that may have room around
    /// them.
    fn coded(&mut self, kind: u16, content: &Coded) -> (u32, u32) {
        let at = self.block(kind, &content.bytes);
        self.unicode.note(at.0, &content.bytes, &content.chars);
        self.rooms.text(at.0, &content.bytes, &content.rooms);
        at
    }

    /// Appends a block; returns its offset and length (header included).
    fn block(&mut self, kind: u16, content: &[u8]) -> (u32, u32) {
        let at = self.data.len();
        let len = HEADER + content.len();
        put_u32(&mut self.data, len as u32);
        // The header's second and third fields: WriteNow opens files with zeros there (F4).
        put_u32(&mut self.data, 0);
        put_u32(&mut self.data, 0);
        put_u16(&mut self.data, kind);
        put_u16(&mut self.data, 0);
        self.data.extend(content);
        (at as u32, len as u32)
    }
}

/// The fonts and colours the texts use, in the order of their first use, and their pictures.
#[derive(Clone)]
struct Tables {
    fonts: Vec<FontName>,
    colors: Vec<Rgb>,
    pictures: Vec<Arc<Graphic>>,
}

/// The first picture's number.
const FIRST_PICTURE: u16 = 8;

/// A new document's colour table: the eight classic QuickDraw colours.
const CLASSIC_COLORS: [Rgb; 8] = [
    Rgb { red: 0, green: 0, blue: 0 },
    Rgb { red: 0xffff, green: 0, blue: 0 },
    Rgb { red: 0, green: 0xffff, blue: 0 },
    Rgb { red: 0, green: 0, blue: 0xffff },
    Rgb { red: 0, green: 0xffff, blue: 0xffff },
    Rgb { red: 0xffff, green: 0, blue: 0xffff },
    Rgb { red: 0xffff, green: 0xffff, blue: 0 },
    Rgb { red: 0xffff, green: 0xffff, blue: 0xffff },
];

impl Tables {
    fn new() -> Tables {
        Tables {
            fonts: vec![CharFormat::default().font],
            colors: CLASSIC_COLORS.to_vec(),
            pictures: Vec::new(),
        }
    }

    fn font(&mut self, name: &str) -> u16 {
        let i = self.fonts.iter().position(|f| *f == *name).unwrap_or_else(|| {
            self.fonts.push(name.into());
            self.fonts.len() - 1
        });
        i as u16
    }

    fn color(&mut self, c: Rgb) -> u8 {
        let i = self.colors.iter().position(|&k| k == c).unwrap_or_else(|| {
            self.colors.push(c);
            self.colors.len() - 1
        });
        i as u8
    }

    /// A picture's number; copies share one (G2 copy).
    fn picture(&mut self, g: &Arc<Graphic>) -> u16 {
        let i = self.pictures.iter().position(|p| p.pict() == g.pict()).unwrap_or_else(|| {
            self.pictures.push(g.clone());
            self.pictures.len() - 1
        });
        FIRST_PICTURE + i as u16
    }

    fn font_table(&self) -> Coded {
        table(self.fonts.iter().map(|name| {
            let mut e = Vec::new();
            put_u16(&mut e, family_number(name));
            // Two zero bytes, four bytes that differ per font in saved documents (0 in a new
            // document's table), four zero bytes.
            e.extend([0; 10]);
            let mut e = Coded::from(e);
            e.append(Coded::name(name));
            (0, e)
        }))
    }

    fn color_table(&self) -> Vec<u8> {
        table(self.colors.iter().map(|c| {
            let mut e = Vec::new();
            for v in [c.red, c.green, c.blue, 0] {
                put_u16(&mut e, v);
            }
            e.push(0); // an empty name
            (0x0300_0000, e.into())
        }))
        .bytes
    }
}

/// The classic Mac OS font family number of a font, for the fonts whose number is fixed; 0 (the
/// system font) for others.
fn family_number(name: &str) -> u16 {
    match name {
        "Chicago" => 0,
        "New York" => 2,
        "Geneva" => 3,
        "Monaco" => 4,
        "Venice" => 5,
        "London" => 6,
        "Athens" => 7,
        "San Francisco" => 8,
        "Toronto" => 9,
        "Cairo" => 11,
        "Los Angeles" => 12,
        "Palatino" => 16,
        "Times" => 20,
        "Helvetica" => 21,
        "Courier" => 22,
        "Symbol" => 23,
        "Taliesin" => 24,
        _ => 0,
    }
}

/// A table block (fonts, colours, styles): the number of entries, 4 zero bytes, per entry its
/// flags and the offset of its record from the entry itself, then the records, each padded to
/// a multiple of 4 bytes. Entries with the same record share it when `records` repeats one.
/// An entry without a record (a deleted style) points at the end of the block (ES1).
fn table(records: impl Iterator<Item = (u32, Coded)>) -> Coded {
    let records: Vec<(u32, Coded)> = records.collect();
    let mut body = Coded::default();
    let mut starts = Vec::new();
    let mut stored: Vec<(&Coded, usize)> = Vec::new();
    for (_, r) in &records {
        if r.bytes.is_empty() {
            starts.push(usize::MAX);
            continue;
        }
        let start = match stored.iter().find(|(s, _)| *s == r) {
            Some(&(_, at)) => at,
            None => {
                let at = body.bytes.len();
                body.append(r.clone());
                body.bytes.resize(body.bytes.len().next_multiple_of(4), 0);
                stored.push((r, at));
                at
            }
        };
        starts.push(start);
    }
    let index_len = 8 + 8 * records.len();
    let starts: Vec<usize> = starts.into_iter().map(|s| s.min(body.bytes.len())).collect();
    let mut out = Vec::new();
    put_u32(&mut out, records.len() as u32);
    put_u32(&mut out, 0);
    for (i, ((flags, _), start)) in records.iter().zip(starts).enumerate() {
        put_u32(&mut out, *flags);
        put_u32(&mut out, (index_len + start - (8 + 8 * i)) as u32);
    }
    let mut out = Coded::from(out);
    out.append(body);
    out
}

/// The fields of a character format record, without the style numbers (10 bytes).
fn char_fields(f: &CharFormat, tables: &mut Tables) -> Vec<u8> {
    let mut v = Vec::new();
    put_u16(&mut v, tables.font(&f.font));
    put_u16(&mut v, f.size);
    v.extend(crate::style::style_bytes(f));
    v.push(tables.color(f.color));
    let shift: i16 = f.vertical.shift();
    v.extend(shift.to_be_bytes());
    v
}

/// Makes the rows of tables as high as their text needs in a file. There rulers are in whole points, and the text of a
/// cell that is a little narrower for that can take a line more. A document with only such rulers stays as it is.
pub(crate) fn fit_rows(doc: &mut Document, metrics: &dyn Metrics) {
    let metrics = &Widths::new(metrics, doc.paper.fractional);
    let whole = |t: Twips| Twips::points(points(t).into());
    let in_points = |f: &ParaFormat| ParaFormat {
        left_margin: whole(f.left_margin),
        first_line: whole(f.first_line),
        right_margin: whole(f.right_margin),
        line_spacing: match f.line_spacing {
            LineSpacing::Flexible(s) => LineSpacing::Flexible(whole(s)),
            LineSpacing::Fixed(s) => LineSpacing::Fixed(whole(s)),
        },
        tabs: f.tabs.iter().map(|tab| Tab { position: whole(tab.position), ..*tab }).collect(),
        ..f.clone()
    };
    let is_between = |p: &Paragraph| {
        let table = p.table_before.as_deref();
        let mut paragraphs =
            table.into_iter().flat_map(|t| &t.cells).flat_map(|cell| cell.story.paragraphs.iter());
        paragraphs.any(|p| !in_points(&p.format).same_ruler(&p.format))
    };
    let others = doc.headers.iter_mut().chain(&mut doc.footers).chain(&mut doc.footnotes);
    for story in others.chain([&mut doc.body]).filter(|story| story.paragraphs.iter().any(is_between)) {
        for p in story.paragraphs.iter_mut().filter(|p| is_between(p)) {
            let Some(table) = p.table_before.as_deref_mut() else { continue };
            for p in table.cells.iter_mut().flat_map(|cell| &mut cell.story.paragraphs) {
                p.format = in_points(&p.format);
            }
            crate::table::refit(table, metrics, &[]);
        }
    }
}

/// The whole points that a place in a ruler is in a file.
fn points(t: Twips) -> u16 {
    (t.as_points().round() as i32).clamp(0, i32::from(u16::MAX / 4)) as u16
}

/// The fields of a paragraph format record after the style number: 16 bytes and the tab stops. They are in
/// whole points: what comes from RTF may lie between, or be negative.
pub(crate) fn para_fields(p: &ParaFormat) -> Vec<u8> {
    let mut v = vec![0];
    put_u16(&mut v, points(p.left_margin));
    put_u16(&mut v, points(p.right_margin));
    put_u16(&mut v, points(p.first_line));
    let (spacing, fixed) = match p.line_spacing {
        LineSpacing::Flexible(s) => (s, 0),
        LineSpacing::Fixed(s) => (s, 0x80),
    };
    put_u16(&mut v, points(spacing));
    v.extend([0; 6]);
    v.push(
        fixed
            | match p.alignment {
                Alignment::Left => 0,
                Alignment::Justify => 1,
                Alignment::Center => 2,
                Alignment::Right => 3,
            },
    );
    v.push(0);
    for t in &p.tabs {
        let kind = match t.kind {
            TabKind::Left => 0,
            TabKind::Center => 1,
            TabKind::Right => 2,
            TabKind::Decimal => 3,
        };
        put_u16(&mut v, (points(t.position) << 2) | kind);
    }
    v
}

/// Appends a record's or a text's bytes, escaping bytes from 0xf0 up.
fn put_escaped(out: &mut Vec<u8>, bytes: &[u8]) {
    for &b in bytes {
        if b >= 0xf0 {
            out.extend([0xf0, b & 0x0f]);
        } else {
            out.push(b);
        }
    }
}

pub(crate) fn record(out: &mut Vec<u8>, start: u8, fields: &[u8]) {
    out.push(start);
    put_escaped(out, fields);
    out.push(0xf7);
}

/// A text block's content, and which kinds of format record it holds.
struct TextBlock {
    text: Coded,
    char_records: bool,
    para_records: bool,
    table: bool,
    /// Where in its bytes the selection's ends are, if they are in this block.
    found: [Option<usize>; 2],
}

impl TextBlock {
    /// Puts the selection's ends that are in this block, which is written at `at`, into `ends`.
    fn ends(&self, at: (u32, u32), ends: &mut [Option<(u32, u32)>; 2]) {
        for (end, found) in ends.iter_mut().zip(self.found) {
            *end = end.or(found.map(|n| (at.0, (HEADER + n) as u32)));
        }
    }

    /// The block's index entry: flags, offset, length, height in pixels.
    fn entry(&self, (at, len): (u32, u32), height: u32) -> Vec<u8> {
        let mut flags = USED;
        if self.char_records {
            flags |= HOLDS_CHAR_RECORDS;
        }
        if self.para_records {
            flags |= HOLDS_PARA_RECORDS;
        }
        if self.table {
            flags |= TABLE;
        }
        let mut e = entry(flags, (at, len));
        put_u32(&mut e, height);
        e
    }
}

/// Encodes the paragraphs of one story, block by block: a format record holds until the next
/// one, also in the next block, so the state carries over. Text in a header, footer or footnote starts
/// with a paragraph format record and a character format record, body text only with the records it
/// needs.
struct Encoder<'a> {
    style: u8,
    para: ParaFormat,
    /// The last character record's format, character style and paragraph style.
    chars: (CharFormat, u8, u8),
    first: bool,
    /// Right after a table or cell record: WriteNow then writes the character record before
    /// the paragraph record, also for an empty paragraph (T1).
    after_table: bool,
    /// The selection's ends: a paragraph and an offset in it.
    sought: [Option<(&'a Paragraph, usize)>; 2],
}

impl<'a> Encoder<'a> {
    /// Text before the first record has the story's style (ES1), so records are needed only
    /// where the text differs from it.
    fn new(style: u8, sheet: &StyleSheet, sought: [Option<(&'a Paragraph, usize)>; 2]) -> Encoder<'a> {
        let defaults = StyleSheet::default();
        let s = sheet.get(style).or(defaults.get(style)).expect("WriteNow's own styles");
        let para = s.para.clone().unwrap_or_default();
        Encoder { style, para, chars: (s.chars.clone(), 0, style), first: true, after_table: false, sought }
    }

    /// Notes where the selection's ends are that lie in `p` between `from` and what `text` adds to it,
    /// before that is written. The first place there is counts, before the records of what follows.
    fn seek(&self, p: &Paragraph, from: usize, text: &str, b: &mut TextBlock) {
        for (sought, found) in self.sought.iter().zip(&mut b.found) {
            let Some((paragraph, at)) = sought else { continue };
            if found.is_none() && std::ptr::eq(*paragraph, p) && (from..=from + text.len()).contains(at) {
                let mut before = Coded::default();
                let font = &p.format_at(from + 1).font;
                put_text(&mut before, text.get(..at - from).unwrap_or(text), font);
                *found = Some(b.text.bytes.len() + before.bytes.len());
            }
        }
    }

    /// The selection's ends at a place where typing has a format of its own come after its record.
    fn hold(&self, p: &Paragraph, held: usize, b: &mut TextBlock) {
        for (sought, found) in self.sought.iter().zip(&mut b.found) {
            if sought.is_some_and(|(paragraph, at)| std::ptr::eq(paragraph, p) && at == held) {
                *found = Some(b.text.bytes.len());
            }
        }
    }

    fn block(&mut self, paragraphs: &[Paragraph], tables: &mut Tables) -> TextBlock {
        let mut b = TextBlock {
            text: Coded::default(),
            char_records: false,
            para_records: false,
            table: paragraphs.iter().any(|p| p.table_before.is_some()),
            found: [None; 2],
        };
        for p in paragraphs {
            if let Some(t) = &p.table_before {
                self.table(t, &mut b, tables);
            }
            self.paragraph(p, &mut b, tables);
        }
        // A block's very start is before its records.
        for (sought, found) in self.sought.iter().zip(&mut b.found) {
            let start = paragraphs.first().filter(|p| p.table_before.is_none());
            if sought.zip(start).is_some_and(|((p, at), start)| at == 0 && std::ptr::eq(p, start)) {
                *found = Some(0);
            }
        }
        b
    }

    /// A table (T1): its own ruler (T7), its record, each cell's record and paragraphs, and the end
    /// record. The format records carry on from the text before into the cells and from cell to cell.
    fn table(&mut self, t: &Table, b: &mut TextBlock, tables: &mut Tables) {
        self.ruler(&t.ruler, b);
        b.text.room(t.ruler.room);
        record(&mut b.text.bytes, record_kind::TABLE, &cell_fields(1, &t.format, &t.rect, tables));
        for cell in &t.cells {
            record(&mut b.text.bytes, record_kind::TABLE, &cell_fields(2, &cell.format, &cell.rect, tables));
            self.after_table = true;
            for p in &cell.story.paragraphs {
                self.paragraph(p, b, tables);
            }
        }
        record(&mut b.text.bytes, record_kind::TABLE, &[0]);
        self.after_table = true;
    }

    fn char_record(&mut self, b: &mut TextBlock, t: &mut Tables, f: &CharFormat, char_style: u8, para: u8) {
        let mut fields = char_fields(f, t);
        fields.extend([char_style, f.style, para, 0]);
        record(&mut b.text.bytes, 0xff, &fields);
        b.char_records = true;
        self.chars = (f.clone(), char_style, para);
    }

    /// A paragraph format record, where the ruler is not the one before.
    fn ruler(&mut self, wanted: &ParaFormat, b: &mut TextBlock) {
        if (self.first && self.style != BODY) || !wanted.same_ruler(&self.para) {
            let mut fields = vec![if wanted.style == 0 { self.style } else { wanted.style }];
            fields.extend(para_fields(wanted));
            record(&mut b.text.bytes, 0xfc, &fields);
            b.para_records = true;
            self.para = wanted.clone();
        }
    }

    fn paragraph(&mut self, p: &Paragraph, b: &mut TextBlock, tables: &mut Tables) {
        let style = self.style;
        {
            let wanted = &p.format;
            // The paragraph's style: 0 in the model stands for the story's own.
            let para_style = if wanted.style == 0 { style } else { wanted.style };
            if std::mem::take(&mut self.after_table) {
                let first = p.held_at(0).unwrap_or(&p.runs()[0].format);
                let state = (first.clone(), 0, para_style);
                if state != self.chars {
                    self.char_record(b, tables, first, 0, para_style);
                }
            }
            self.ruler(wanted, b);
            let mut at = 0;
            // Places where typing gets a format of its own have a record before the text's (E6).
            let mut held = p.held().iter().peekable();
            for run in p.runs() {
                let end = at + run.len;
                while at < end {
                    while let Some((h, f)) = held.next_if(|(h, _)| *h == at) {
                        self.char_record(b, tables, f, 0, para_style);
                        self.hold(p, *h, b);
                    }
                    let stop = held.peek().map_or(end, |(h, _)| *h).min(end);
                    let text = &p.text()[at..stop];
                    // WriteNow gives a footnote reference the Footnote Reference Style and a
                    // footnote's number the Footnote Number Style (F3); the document model keeps
                    // no character styles, so the writer recognises the two.
                    let char_style = match text {
                        t if t == special::FOOTNOTE.to_string() => FOOTNOTE_REFERENCE_STYLE,
                        t if t == special::FOOTNOTE_NUMBER.to_string() => FOOTNOTE_NUMBER_STYLE,
                        _ => 0,
                    };
                    let state = (run.format.clone(), char_style, para_style);
                    if (self.first && style != BODY) || state != self.chars {
                        self.char_record(b, tables, &run.format, char_style, para_style);
                    }
                    self.first = false;
                    match (&run.graphic, run.leader) {
                        (Some(g), _) => text.char_indices().for_each(|(i, _)| {
                            self.seek(p, at + i, "", b);
                            let number = tables.picture(g);
                            record(&mut b.text.bytes, record_kind::GRAPHIC, &g.to_record(number));
                        }),
                        (None, Some(leader)) => text.char_indices().for_each(|(i, _)| {
                            self.seek(p, at + i, "", b);
                            put_leader(&mut b.text, record_kind::LEADER, leader, &run.format.font);
                        }),
                        (None, None) => {
                            self.seek(p, at, text, b);
                            put_text(&mut b.text, text, &run.format.font);
                        }
                    }
                    at = stop;
                }
            }
            for (h, f) in held {
                self.char_record(b, tables, f, 0, para_style);
                self.hold(p, *h, b);
            }
            // An empty paragraph has the format typing there gets before its mark's (E6
            // leave); a first one still names its style.
            if p.text().is_empty() {
                let empty = &p.runs()[0].format;
                // Also where the text before has the same format: with one record, the mark's
                // would be the one for typing.
                let marked = p.mark.as_ref().is_some_and(|m| m != empty);
                if (self.first && style != BODY) || marked || *empty != self.chars.0 {
                    self.char_record(b, tables, empty, 0, para_style);
                }
                if style != BODY {
                    self.first = false;
                }
            }
            self.seek(p, p.text().len(), "", b);
            if let Some(mark) = p.mark.as_ref().filter(|m| **m != self.chars.0) {
                self.char_record(b, tables, mark, 0, para_style);
            }
            b.text.room(p.format.room);
            b.text.bytes.push(0x0d);
        }
    }
}

mod record_kind {
    pub const TABLE: u8 = 0xfa;
    pub const LEADER: u8 = 0xfb;
    pub const GRAPHIC: u8 = 0xfe;
}

/// A table or cell record's fields (spec/file-format.md, T1).
fn cell_fields(kind: u8, f: &CellFormat, r: &CellRect, tables: &mut Tables) -> Vec<u8> {
    let mut v = vec![kind, f.state, f.byte2, tables.color(f.fill)];
    v.extend(f.borders.as_flattened());
    v.extend(&f.rest[..6]);
    for n in [r.top, r.left, r.bottom, r.right] {
        v.extend(n.to_be_bytes());
    }
    v.extend(&f.rest[6..]);
    v
}

/// A record for a tab whose room is filled with `leader`, with the start byte `start`.
pub(crate) fn put_leader(out: &mut Coded, start: u8, leader: char, font: &str) {
    out.bytes.push(start);
    let byte = out.code(font, leader);
    put_escaped(&mut out.bytes, &[byte]);
    out.bytes.push(0xf7);
}

/// Appends text in `font`.
pub(crate) fn put_text(out: &mut Coded, text: &str, font: &str) {
    for c in text.chars() {
        match c {
            '\u{ad}' => out.bytes.push(0xf3),
            special::FOOTNOTE => out.bytes.push(0xf4),
            special::HEADER => out.bytes.push(0xf5),
            special::FOOTER => out.bytes.push(0xf6),
            // Without its picture there is nothing to write.
            special::GRAPHIC => {}
            c if (special::FIELD_BASE..special::FIELD_BASE + 0x100).contains(&u32::from(c)) => {
                record(&mut out.bytes, 0xfd, &[(u32::from(c) - special::FIELD_BASE) as u8]);
            }
            c => {
                let byte = out.code(font, c);
                put_escaped(&mut out.bytes, &[byte]);
            }
        }
    }
}

/// The headers and footers as a file has them, each with its style: the first ones, and then those that markers in
/// the main text bring in, in the order of the markers.
fn bands(doc: &Document) -> Vec<(Cow<'_, Story>, u8)> {
    let default_header = || header_footer_default(HEADER_STYLE);
    let default_footer = || header_footer_default(FOOTER_STYLE);
    let mut stories = vec![
        (or_default(doc.headers.first(), default_header), HEADER_STYLE),
        (or_default(doc.footers.first(), default_footer), FOOTER_STYLE),
    ];
    let (mut headers, mut footers) = (doc.headers.iter().skip(1), doc.footers.iter().skip(1));
    for c in doc.body.markers() {
        match c {
            special::HEADER => stories.push((or_default(headers.next(), default_header), HEADER_STYLE)),
            special::FOOTER => stories.push((or_default(footers.next(), default_footer), FOOTER_STYLE)),
            _ => {}
        }
    }
    stories
}

fn or_default(story: Option<&Story>, default: impl Fn() -> Story) -> Cow<'_, Story> {
    story.map_or_else(|| Cow::Owned(default()), Cow::Borrowed)
}

/// A new document's default header or footer: four empty paragraphs in its style, centred.
fn header_footer_default(_style: u8) -> Story {
    Story::header_footer()
}

/// How tall a block of the main text gets at most, in pixels: half of what WriteNow opens (F9),
/// so that text can be added to it, and fonts that are taller there do no harm.
const BLOCK_HEIGHT: f64 = 16384.0;

/// The height of a story in pixels, of which the index blocks record the whole ones.
fn story_height(story: &Story, doc: &Document, metrics: &dyn Metrics, numbers: &Numbers) -> f64 {
    story.paragraphs.iter().map(|p| table_height(p) + lines_height(p, doc, metrics, numbers)).sum()
}

fn lines_height(p: &Paragraph, doc: &Document, metrics: &dyn Metrics, numbers: &Numbers) -> f64 {
    let lines = lay_out_in(p, metrics, &Frame::new(&p.format, doc.paper.width), numbers);
    lines.iter().map(|l| l.height).sum()
}

/// The table before a paragraph counts with its height in points (T1: 43 for two rows of one line).
fn table_height(p: &Paragraph) -> f64 {
    f64::from(p.table_before.as_ref().map_or(0, |t| t.rect.bottom.max(0)))
}

/// The style sheet (spec/file-format.md): entries 0 and 1 both Body Style's record, then one
/// per style. WriteNow's own styles keep a stored name (Table Style's) after the paragraph part;
/// a style made with New… has it first, from 0x24 (ST1).
fn style_sheet(styles: &StyleSheet, tables: &mut Tables) -> Coded {
    let records: Vec<(u32, Coded)> = styles
        .0
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let number = (i + 1) as u8;
            // An unused number's entry has flags 0x80000000 and no record (ES1).
            let Some(s) = s else { return (0x8000_0000, Coded::default()) };
            let next = if s.next == 0 { number } else { s.next };
            let mut r = vec![s.code, s.key, s.based_on, next, s.byte4, 0, 0, 0, 0, 0, 0, 0];
            put_u32(&mut r, s.char_sets);
            put_u32(&mut r, s.char_defines);
            put_u16(&mut r, s.para_sets);
            put_u16(&mut r, s.para_defines);
            r.extend([0; 4]);
            let mut para_part = Vec::new();
            if let Some(p) = &s.para {
                let fields = para_fields(p);
                put_u16(&mut para_part, (2 + 1 + fields.len()) as u16);
                para_part.push(s.origin);
                para_part.extend(fields);
            }
            let mut char_part = char_fields(&s.chars, tables);
            char_part.extend(s.tail);
            let name = s.stored_name.then(|| Coded::name(&s.name));
            let name_first = !s.name_last;
            let (name_at, char_at) = match &name {
                Some(n) if name_first => (0x24, 0x24 + n.bytes.len().next_multiple_of(4)),
                Some(_) => (0x24 + char_part.len() + para_part.len(), 0x24),
                None => (0, 0x24),
            };
            put_u16(&mut r, name_at as u16);
            put_u16(&mut r, char_at as u16);
            put_u16(&mut r, if s.para.is_some() { (char_at + char_part.len()) as u16 } else { 0 });
            put_u16(&mut r, 0);
            let mut r = Coded::from(r);
            let (first, last) = if name_first { (name, None) } else { (None, name) };
            r.append(first.unwrap_or_default());
            r.bytes.resize(char_at, 0);
            r.bytes.extend(char_part);
            r.bytes.extend(para_part);
            r.append(last.unwrap_or_default());
            (s.flags, r)
        })
        .collect();
    // Style numbers 0 and 1 are both Body Style, one record.
    table(records.first().cloned().into_iter().chain(records))
}

/// The settings block of type 15: 8 zero bytes and a Print Manager print record (`TPrint`,
/// 120 bytes) as LaserWriter 8 makes it for US Letter at 100 %, with the paper's rectangles and size. With
/// another size than the paper's WriteNow neither prints nor previews before Page Setup is chosen (HB2).
pub(crate) fn print_record(paper: &Paper) -> Vec<u8> {
    let mut v = vec![0; 8];
    let [top, left, bottom, right] = paper.reach;
    // Landscape changes a bit of wDev (F5).
    let device = if paper.full_width() > paper.height { 0x0345 } else { 0x0347 };
    let [high, wide] = paper.sheet();
    let words: &[i16] = &[
        3, // iPrVersion
        // prInfo: iDev, iVRes, iHRes, rPage (top, left, bottom, right): as far from the paper's
        // bottom and right edges as from the others
        0,
        72,
        72,
        0,
        0,
        bottom.saturating_sub(top),
        right.saturating_sub(left),
        // rPaper
        top.saturating_neg(),
        left.saturating_neg(),
        bottom,
        right,
        // prStl: wDev, iPageV, iPageH, then bPort and feed as bytes
        device,
        high,
        wide,
        0x0002, //
        // prInfoPT
        0,
        72,
        72,
        0,
        0,
        728,
        552, //
        // prXInfo: iRowBytes, iBandV, iBandH, iDevBytes, iBands, then bPatScale, bUlThick,
        // bUlOffset, bUlShadow, scan and bXInfoX as bytes
        1,
        0,
        paper.scale.min(1000) as i16,
        0,
        1,
        0x0003,
        0x0303,
        0x0000, //
        // prJob: iFstPage, iLstPage, iCopies, bJDocLoop and fFromUsr as bytes, pIdleProc,
        // pFileName (4 bytes each), iFileVol, bFileVers and bJobX as bytes
        1,
        9999,
        1,
        0x0001,
        0,
        0,
        0,
        0,
        0,
        0, //
        // printX: 19 words, the driver's own
        0x6008,
        0x0019,
        0x0190,
    ];
    for w in words {
        v.extend(w.to_be_bytes());
    }
    v.resize(128, 0);
    v
}

/// The settings block of type 13, as in every document seen: meaning unknown.
fn settings_13() -> Vec<u8> {
    let mut v = vec![0; 20];
    set_u16(&mut v, 10, 12);
    set_u16(&mut v, 14, 12);
    v
}

/// The bytes of the root after its slots.
const ROOT_TAIL: usize = 334;

/// The root's content after the slots, as a new document has it (spec/file-format.md, "The
/// root's tail"), with where the window is, the selection's `ends` (a text block and an offset in it)
/// and `end`, the end of the chain. Offsets below count from the start of the root's content.
fn root_tail(
    place: &WindowPlace,
    ends: [(u32, u32); 2],
    end: usize,
    paper: &Paper,
    numbering: &Numbering,
) -> Vec<u8> {
    const START: usize = 0x8c;
    let mut t = vec![0u8; START + ROOT_TAIL];
    set_u32(&mut t, 0xbc, 0xff80_7ef0);
    set_u16(&mut t, 0xc0, 0xf380);
    set_u16(&mut t, 0xec, 0x0900);
    // 0xfa and 0x1c2 stay 0. A new document has 0xff00 there, and with that at 0xfa WriteNow deletes the
    // file when the document is closed: it takes it for one that nobody has saved (MG5).
    // Where the window is (WP1): its rectangle on the pages, as high and as wide as in documents
    // WriteNow saved. Far down it goes in the longer number beside it.
    t[tail::VIEW] = match place.view {
        ViewKind::Document => 0,
        ViewKind::Footnotes => 1,
        ViewKind::HeaderFooter => 0xff,
    };
    let Switches { markers, invisibles, no_graphics } = place.switches;
    for (at, on) in
        [(tail::MARKERS, markers), (tail::INVISIBLES, invisibles), (tail::NO_GRAPHICS, no_graphics)]
    {
        t[at] = if on { 0xff } else { 0 };
    }
    let scroll = place.scroll.round().max(0.0) as u32;
    let top = scroll % 0x4000;
    set_u16(&mut t, tail::WINDOW, top as u16);
    set_u16(&mut t, tail::WINDOW + 4, top as u16 + 511);
    set_u16(&mut t, tail::WINDOW + 6, 612);
    set_u32(&mut t, tail::WINDOW_OFFSET, scroll - top);
    if place.view != ViewKind::Document {
        set_u32(&mut t, tail::MAIN_SCROLL, place.main_scroll.round().max(0.0) as u32);
    }
    // Footer and header height in points.
    set_u16(&mut t, 0x11e, paper.footer.as_points().round() as u16);
    set_u16(&mut t, 0x120, paper.header.as_points().round() as u16);
    if paper.fixed_bands {
        // WriteNow takes a set height from here (HB2).
        set_u16(&mut t, 0x14e, paper.footer.as_points().round() as u16);
        set_u16(&mut t, 0x152, paper.header.as_points().round() as u16);
    }
    // Page Setup: resolution, starting page number, flags, page size, paper rectangle in points,
    // Ruler Reduction.
    set_u16(&mut t, 0x12c, 72);
    set_u16(&mut t, 0x12e, 72);
    set_u16(&mut t, 0x142, paper.ruler);
    for (i, n) in paper.reach.into_iter().enumerate() {
        set_u16(&mut t, 0x13a + 2 * i, n as u16);
    }
    set_u16(&mut t, 0x130, numbering.first_page);
    let flags = [
        (numbering.auto_notes, 0x8000),
        (paper.fractional, 0x4000),
        (paper.alternate, 0x1000),
        (paper.fixed_bands, 0x0400),
    ];
    set_u16(&mut t, 0x132, flags.iter().filter(|(on, _)| *on).map(|(_, bit)| bit).sum());
    set_u16(&mut t, 0x144, numbering.first_note.saturating_sub(1));
    set_u16(&mut t, 0x134, paper.wrap.as_points().round() as u16);
    let width = paper.width.as_points().round() as u16;
    set_u16(&mut t, 0x136, paper.height.as_points().round() as u16);
    set_u16(&mut t, 0x138, width);
    set_u16(&mut t, 0x146, paper.binding[0].as_points().round() as u16);
    set_u16(&mut t, 0x14a, paper.binding[1].as_points().round() as u16);
    // Number of Columns and the column width; with two columns 0x16c held 306 as well, which
    // is written for more columns too (unchecked).
    let columns = paper.columns.max(1);
    t[0x168] = columns;
    set_u16(&mut t, 0x16a, width / u16::from(columns));
    if columns > 1 {
        set_u16(&mut t, 0x16c, width / u16::from(columns));
    }
    set_u16(&mut t, 0x18a, 0x4000);
    // The selection's two ends: block, byte offset in it (header included), y, x, height.
    for (at, (block, offset)) in [0x18e, 0x1a2].into_iter().zip(ends) {
        set_u32(&mut t, at, block);
        set_u32(&mut t, at + 4, offset);
        set_u16(&mut t, at + 8, 0x59);
        set_u16(&mut t, at + 10, 0x59);
        set_u16(&mut t, at + 14, 16);
    }
    set_u16(&mut t, 0x19e, 0x4000);
    set_u16(&mut t, 0x1b6, 0x0300);
    // The end of the chain, three times.
    for at in [0x1ca, 0x1ce, 0x1d2] {
        set_u32(&mut t, at, end as u32);
    }
    // The room for the chain, in pieces of 32 KB: WriteNow does not open a file whose chain
    // reaches past it (F8).
    set_u32(&mut t, 0x1d6, (end as u32 / 0x8000 + 1) * 0x8000);
    t.split_off(START)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::Position;
    use crate::format::{Tab, TabKind};
    use crate::navigate::Selection;
    use crate::print::Home;
    use crate::style::Style;

    const UNUSED_BIT: u32 = 0x8000_0000;

    struct Mono;
    impl Metrics for Mono {
        fn advance(&self, _: &CharFormat, _: char) -> f64 {
            7.0
        }
    }

    fn round_trip(doc: &Document) -> Document {
        crate::wn::read(&write(doc, &Mono)).expect("our own file reads back")
    }

    /// MG5: with 0xff00 at 0xfa, as in a new document, WriteNow deletes the file when it is closed. A new
    /// document, an opened one and one that came with 0xff00 are all written as a saved one.
    #[test]
    fn the_file_counts_as_saved() {
        let u32_at = |data: &[u8], i: usize| u32::from_be_bytes(data[i..i + 4].try_into().unwrap()) as usize;
        let flags = |data: &[u8]| -> [[u8; 2]; 2] {
            let root = u32_at(data, 0x14) + HEADER;
            [0xfa, 0x1c2].map(|at| [data[root + at], data[root + at + 1]])
        };
        let new = write(&Document::default(), &Mono);
        let text = write(&Document::from_text("Alpha", false), &Mono);
        let opened = write(&crate::wn::read(&text).unwrap(), &Mono);
        let mut old = text.clone();
        let root = u32_at(&old, 0x14) + HEADER;
        for at in [0xfa, 0x1c2] {
            old[root + at] = 0xff;
        }
        assert_eq!(flags(&old), [[0xff, 0]; 2]);
        let cured = write(&crate::wn::read(&old).unwrap(), &Mono);
        for data in [&new, &text, &opened, &cured] {
            assert_eq!(flags(data), [[0, 0]; 2]);
        }
    }

    /// HB2: WriteNow asks for Page Setup before it prints a document whose print record has another sheet.
    #[test]
    fn the_print_record_has_the_papers_own_sheet() {
        let sheet = |width, height, scale| {
            let record = print_record(&Paper::of_size(width, height, scale).unwrap());
            [26, 28].map(|at| i16::from_be_bytes([record[8 + at], record[9 + at]]))
        };
        for (paper, down, across) in
            [([612.0, 792.0], 1320, 1020), ([595.0, 842.0], 1403, 992), ([420.0, 595.0], 992, 700)]
        {
            for scale in [100, 80, 75] {
                assert_eq!(sheet(paper[0], paper[1], scale), [down, across], "{paper:?} at {scale} %");
                assert_eq!(sheet(paper[1], paper[0], scale), [down, across], "{paper:?} turned at {scale} %");
            }
        }
        let bound = Paper {
            width: Twips::points(558),
            binding: [Twips::points(36), Twips::points(18)],
            ..Paper::LETTER
        };
        assert_eq!(bound.sheet(), [1320, 1020]);
    }

    /// HB2: WriteNow takes the height of a header and a footer that is set in Page Setup from 0x152 and 0x14e.
    /// Where it is not set they stay 0, as in the documents it saved itself.
    #[test]
    fn a_set_height_is_written_where_writenow_looks() {
        let mut doc = Document::from_text("Alpha", false);
        (doc.paper.header, doc.paper.footer) = (Twips::points(129), Twips::points(93));
        for fixed in [true, false] {
            doc.paper.fixed_bands = fixed;
            let data = write(&doc, &Mono);
            let root = u32::from_be_bytes(data[0x14..0x18].try_into().unwrap()) as usize + HEADER;
            let at = |i: usize| u16::from_be_bytes([data[root + i], data[root + i + 1]]);
            assert_eq!([at(0x11e), at(0x120)], [93, 129]);
            assert_eq!([at(0x14e), at(0x152)], if fixed { [93, 129] } else { [0, 0] });
            assert_eq!(crate::wn::read(&data).unwrap().paper, doc.paper);
        }
    }

    /// Tabs with a leader, plain ones between them, also at a block's end and in characters that a
    /// file escapes.
    #[test]
    fn leaders_are_read_back() {
        let mut doc = Document::from_text("Alpha\tbravo\rcharlie", false);
        let bold = CharFormat { bold: true, ..CharFormat::default() };
        for (p, at, leader, format) in [
            (0, 0, '.', CharFormat::default()),
            (0, 1, '-', CharFormat::default()),
            (0, 4, '•', bold),
            (1, 7, '\u{f8ff}', CharFormat::default()),
            (1, 8, 'Ò', CharFormat::default()),
            (1, 9, '\r', CharFormat::default()),
        ] {
            doc.body.insert_leader(crate::document::Position::new(p, at), leader, &format);
        }
        let again = round_trip(&doc);
        assert_eq!(again.body, round_trip(&again).body);
        let leaders = |d: &Document| -> Vec<Vec<Option<char>>> {
            let of = |p: &Paragraph| p.text().char_indices().map(|(i, _)| p.leader_at(i)).collect();
            d.body.paragraphs.iter().map(of).collect()
        };
        assert_eq!((again.body.text(), leaders(&again)), (doc.body.text(), leaders(&doc)));
        assert_eq!(leaders(&doc)[1][7..], [Some('\u{f8ff}'), Some('Ò'), Some('\r')]);
    }

    /// DD1, WP1: the selection's place, in every paragraph of a text with styles, breaks, pictures and
    /// tables, in cells, headers, footers and notes, and how far the window is scrolled.
    #[test]
    fn the_place_is_found_again() {
        let mut doc = Document::from_text("Alpha caf\u{e9}\r\rbravo \u{fb01}ne\rcharlie\r\rend", false);
        let bold = CharFormat { bold: true, ..CharFormat::default() };
        doc.body.paragraphs[0].change_format(2..7, |_| bold.clone());
        doc.body.paragraphs[2].break_before = Break::Page;
        doc.body.paragraphs[2].mark = Some(bold.clone());
        doc.body.paragraphs[3].format.alignment = Alignment::Center;
        doc.body.paragraphs[3].hold(3, &bold);
        let plain = CharFormat::default();
        for (paragraph, marker) in [(0, special::FOOTNOTE), (1, special::HEADER), (3, special::FOOTER)] {
            doc.body.insert(Position::new(paragraph, 0), &marker.to_string(), &plain);
        }
        let story = |text: &str| Document::from_text(text, false).body;
        doc.footnotes = vec![story("a note")];
        doc.headers = vec![Story::header_footer(), story("one\rtwo")];
        doc.footers = vec![Story::header_footer(), story("below")];
        for (home, paragraph) in
            [(Home::Body, 0), (Home::Body, 4), (Home::Header(1), 1), (Home::Footnote(0), 0)]
        {
            let mut table = crate::table::new_table(
                2,
                2,
                crate::table::Format(1),
                100,
                &Story::default().paragraphs[0],
                &Mono,
            );
            table.cells[1].story = story("cell\r\rmore");
            table.cells[1].story.paragraphs[0].change_format(1..3, |_| bold.clone());
            table.cells[3].story = story("last");
            let story = match home {
                Home::Header(i) => &mut doc.headers[i],
                Home::Footnote(i) => &mut doc.footnotes[i],
                _ => &mut doc.body,
            };
            story.paragraphs[paragraph].table_before = Some(Box::new(table));
        }
        let doc = round_trip(&doc);
        let places = |story: &Story| -> Vec<Position> {
            let paragraphs = story.paragraphs.iter().enumerate();
            paragraphs
                .flat_map(|(k, p)| {
                    let ends = p.text().char_indices().map(|(at, _)| at).chain([p.text().len()]);
                    ends.map(move |at| Position::new(k, at)).collect::<Vec<_>>()
                })
                .collect()
        };
        let mut stories = Vec::new();
        for (view, home) in [
            (ViewKind::Document, Home::Body),
            (ViewKind::HeaderFooter, Home::Header(1)),
            (ViewKind::HeaderFooter, Home::Footer(1)),
            (ViewKind::Footnotes, Home::Footnote(0)),
        ] {
            let story = doc.story(home.into()).unwrap();
            stories.push((view, Part::from(home), story.clone()));
            for (p, paragraph) in story.paragraphs.iter().enumerate() {
                let cells = paragraph.table_before.iter().flat_map(|t| &t.cells).enumerate();
                stories.extend(cells.map(|(c, cell)| (view, Part::Cell(home, p, c), cell.story.clone())));
            }
        }
        assert_eq!(stories.len(), 20);
        for (view, part, story) in stories {
            let places = places(&story);
            for (i, &anchor) in places.iter().enumerate() {
                for &active in &places[i..] {
                    let selection = Selection { anchor, active, goal_x: None };
                    for scroll in [0.0, 85.0, 40000.0, 70000.0] {
                        let main_scroll = if view == ViewKind::Document { scroll } else { 40001.0 };
                        let [markers, invisibles] = [scroll == 0.0, main_scroll == 0.0];
                        let switches = Switches { markers, invisibles, no_graphics: markers != invisibles };
                        let place = WindowPlace { view, part, selection, scroll, main_scroll, switches };
                        let data = write_at(&doc, &Mono, &place);
                        assert_eq!(crate::wn::place(&data), Some(place));
                    }
                    let data = write_at(
                        &doc,
                        &Mono,
                        &WindowPlace { view, part, selection, ..WindowPlace::start(&doc.paper) },
                    );
                    assert_eq!(crate::wn::read(&data).unwrap(), doc);
                }
            }
        }
        for scroll in [85.0, 40000.0] {
            let place = WindowPlace { scroll, main_scroll: scroll, ..WindowPlace::start(&doc.paper) };
            let data = crate::wn2::write_at(&doc, &place).unwrap();
            assert_eq!(crate::wn2::place(&data, &doc), place);
        }
    }

    /// The cells of a new table and a note that was copied share their paragraphs, and are places of their own.
    #[test]
    fn the_place_is_found_among_copies() {
        let mut doc = Document::from_text("Alpha", false);
        doc.body.insert(
            Position::new(0, 1),
            &special::FOOTNOTE.to_string().repeat(3),
            &CharFormat::default(),
        );
        doc.footnotes = vec![Document::from_text("a note", false).body; 3];
        let empty = &Story::default().paragraphs[0];
        let table = crate::table::new_table(3, 2, crate::table::Format(1), 100, empty, &Mono);
        doc.body.paragraphs[0].table_before = Some(Box::new(table));
        let cells = (0..6).map(|c| (ViewKind::Document, Part::Cell(Home::Body, 0, c)));
        for (view, part) in cells.chain((0..3).map(|i| (ViewKind::Footnotes, Part::Footnote(i)))) {
            let place = WindowPlace { view, part, main_scroll: 0.0, ..WindowPlace::start(&doc.paper) };
            assert_eq!(crate::wn::place(&write_at(&doc, &Mono, &place)).map(|place| place.part), Some(part));
        }
    }

    /// A damaged file can say any size (BS1): what a page can hold stays, and what it cannot is 127.
    #[test]
    fn sizes_that_fit_a_page() {
        let letters = |sizes: &[u16]| {
            let mut doc = Document::from_text(&"x".repeat(sizes.len()), false);
            for (i, &size) in sizes.iter().enumerate() {
                doc.body.paragraphs[0].change_format(i..i + 1, |f| CharFormat { size, ..f.clone() });
            }
            doc
        };
        let sizes = |doc: &Document| -> Vec<u16> {
            round_trip(doc).body.paragraphs[0].runs().iter().map(|run| run.format.size).collect()
        };
        // 473 points give a line of 631, which is what a page of US Letter holds.
        let mut doc = letters(&[12, 128, 300, 473, 474, 24950]);
        assert_eq!(sizes(&doc), [12, 128, 300, 473, 127], "the last two are one run");
        // Wherever they are said.
        let huge = CharFormat { size: 24950, ..CharFormat::default() };
        doc.styles.get_mut(style::BODY).unwrap().chars.size = 1000;
        doc.body.paragraphs[0].mark = Some(huge.clone());
        doc.body.paragraphs.push(Paragraph::new("", huge, ParaFormat::default()));
        let back = round_trip(&doc);
        assert_eq!(back.styles.get(style::BODY).unwrap().chars.size, 127);
        assert_eq!(back.body.paragraphs[0].mark.as_ref().unwrap().size, 127);
        assert_eq!(back.body.paragraphs[1].runs()[0].format.size, 127);
        // However little a page holds, the sizes that WriteNow makes stay.
        doc.paper.height = Twips::inches(1);
        assert_eq!(sizes(&doc), [12, 127]);
        // Read again it is the same.
        assert_eq!(round_trip(&back), back);
    }

    #[test]
    fn plain_text_round_trips() {
        let mut doc = Document::default();
        doc.body.insert(crate::document::Position::new(0, 0), "Alpha bravo charlie.", &CharFormat::default());
        let back = round_trip(&doc);
        assert_eq!(back.body, doc.body);
        assert_eq!(back.headers.len(), 1);
        assert_eq!(back.footers.len(), 1);
    }

    /// F8 and F9: a long text comes in blocks WriteNow opens, and the file says how much room
    /// its chain needs.
    #[test]
    fn long_texts_come_in_blocks() {
        let mut doc = Document::default();
        let line =
            |i: usize| Paragraph::new(&format!("{i:04}"), CharFormat::default(), ParaFormat::default());
        doc.body = Story::new((0..8000).map(line).collect());
        // Read back, every paragraph but the last has its mark's format.
        for p in &mut doc.body.paragraphs[..7999] {
            p.mark = Some(CharFormat::default());
        }
        let data = write(&doc, &Mono);
        let blocks = crate::wn::main_text_blocks(&data).unwrap();
        assert!(blocks.len() > 1);
        assert!(blocks.iter().all(|b| b.0 == 0x4000_0000 && b.1 <= 16384), "{blocks:?}");
        let back = crate::wn::read(&data).unwrap().body;
        for (i, (ours, read)) in doc.body.paragraphs.iter().zip(&back.paragraphs).enumerate() {
            assert_eq!(ours, read, "{i}");
        }
        assert_eq!(back.paragraphs.len(), 8000);
        let u32_at = |at: usize| u32::from_be_bytes(data[at..at + 4].try_into().unwrap());
        let root = u32_at(0x14) as usize;
        let (end, room) = (u32_at(root + 0x10 + 0x1d2), u32_at(root + 0x10 + 0x1d6));
        assert!(end > 0x8000, "{end:#x}");
        assert_eq!((room % 0x8000, room / 0x8000), (0, end / 0x8000 + 1));
    }

    #[test]
    fn formats_round_trip() {
        let mut doc = Document::default();
        let bold = CharFormat { bold: true, font: "Times".into(), size: 14, ..CharFormat::default() };
        let red = CharFormat { color: Rgb { red: 0xffff, green: 0, blue: 0 }, ..CharFormat::default() };
        let odd = CharFormat {
            color: Rgb { red: 0xaaaa, green: 0, blue: 0 },
            underline: crate::format::Underline::Dotted,
            ..CharFormat::default()
        };
        let sup = CharFormat {
            vertical: crate::format::VerticalPosition::Superscript(4),
            strike: true,
            ..CharFormat::default()
        };
        let mut at = crate::document::Position::new(0, 0);
        at = doc.body.insert(at, "plain ", &CharFormat::default());
        at = doc.body.insert(at, "bold\r", &bold);
        at = doc.body.insert(at, "red ", &red);
        at = doc.body.insert(at, "odd ", &odd);
        at = doc.body.insert(at, "up\u{ad}per ˇ\tend", &sup);
        let _ = at;
        doc.body.paragraphs[1].format = ParaFormat {
            alignment: Alignment::Right,
            line_spacing: LineSpacing::Fixed(Twips::points(20)),
            tabs: vec![Tab { position: Twips::points(200), kind: TabKind::Decimal }],
            ..ParaFormat::default()
        };
        let back = round_trip(&doc);
        assert_eq!(back.body, doc.body);
    }

    /// A file whose styles are based on each other in a ring is read with all its styles, each of
    /// them in the menu, and the rest of what they are based on as it was.
    #[test]
    fn a_ring_of_styles_is_read_broken() {
        let mut doc = Document::default();
        for (name, based_on) in
            [("One", 9), ("Two", 10), ("Three", 8), ("Self", 11), ("Leaf", 9), ("Lost", 99)]
        {
            let style = Style::paragraph(name, &CharFormat::default(), &ParaFormat::default());
            doc.styles.add(Style { based_on, ..style });
        }
        let back = round_trip(&doc);
        let bases: Vec<u8> = (8..=13).map(|n| back.styles.get(n).unwrap().based_on).collect();
        assert_eq!(bases, [0, 10, 8, 0, 9, 0]);
        assert_eq!(back.styles.paragraph_menu().len(), 5 + 6);
        assert_eq!(round_trip(&back).styles, back.styles);
    }

    /// Rulers from RTF, in quarters of a point and with a negative margin.
    #[test]
    fn rulers_in_whole_points() {
        let tab = |position| Tab { position: Twips(position), kind: TabKind::Right };
        let ruler = |[left, first, right, spacing]: [i32; 4], tabs: &[i32]| ParaFormat {
            left_margin: Twips(left),
            first_line: Twips(first),
            right_margin: Twips(right),
            line_spacing: LineSpacing::Flexible(Twips(spacing)),
            tabs: tabs.iter().copied().map(tab).collect(),
            ..ParaFormat::default()
        };
        let mut doc = Document::from_text("one", false);
        doc.body.paragraphs[0].format = ruler([1435, 1444, -100, 295], &[2155, 2866, 1 << 20]);
        let back = round_trip(&doc);
        assert_eq!(
            back.body.paragraphs[0].format,
            ruler([1440, 1440, 0, 300], &[2160, 2860, 20 * i32::from(u16::MAX / 4)])
        );
    }

    #[test]
    fn breaks_round_trip() {
        let mut doc = Document::default();
        doc.body.insert(
            crate::document::Position::new(0, 0),
            "one\rtwo\rthree\rfour",
            &CharFormat::default(),
        );
        doc.body.paragraphs[1].break_before = Break::Page;
        doc.body.paragraphs[3].break_before = Break::Column;
        doc.body.paragraphs[2].format.alignment = Alignment::Center;
        let back = round_trip(&doc);
        assert_eq!(back.body, doc.body);
        assert_eq!(crate::wn::main_text_heights(&write(&doc, &Mono)).unwrap().len(), 3);
    }

    #[test]
    fn tables_share_records_and_point_at_them() {
        let t = table(
            [(1, vec![1, 2, 3]), (2, vec![1, 2, 3]), (3, vec![9])].map(|(f, r)| (f, r.into())).into_iter(),
        )
        .bytes;
        // Three entries, the first two sharing the padded record after the index.
        assert_eq!(&t[..8], &[0, 0, 0, 3, 0, 0, 0, 0]);
        assert_eq!(u32::from_be_bytes(t[12..16].try_into().unwrap()), 32 - 8);
        assert_eq!(u32::from_be_bytes(t[20..24].try_into().unwrap()), 32 - 16);
        assert_eq!(u32::from_be_bytes(t[28..32].try_into().unwrap()), 36 - 24);
        assert_eq!(&t[32..], &[1, 2, 3, 0, 9, 0, 0, 0]);
    }

    /// Every document in the lab, read, written and read again, gives the same document.
    #[test]
    fn lab_documents_round_trip() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let mut seen = 0;
        let mut failures = Vec::new();
        let Ok(dirs) = std::fs::read_dir(std::path::Path::new(&lab).join("docs")) else { return };
        let mut paths: Vec<_> = dirs
            .flatten()
            .filter_map(|d| std::fs::read_dir(d.path()).ok())
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e == "wn"))
            .collect();
        paths.sort();
        for path in paths {
            let Ok(doc) = crate::wn::read(&std::fs::read(&path).unwrap()) else { continue };
            let back = round_trip(&doc);
            let pages = |d: &Document, footer: bool| -> Vec<Pages> {
                let n = if footer { d.footers.len() } else { d.headers.len() };
                (0..n).map(|i| d.pages(footer, i)).collect()
            };
            let same = back.body == doc.body
                && back.footnotes == doc.footnotes
                && back.headers == doc.headers
                && back.footers == doc.footers
                && pages(&back, false) == pages(&doc, false)
                && pages(&back, true) == pages(&doc, true);
            if !same {
                failures.push(path.display().to_string());
            }
            seen += 1;
        }
        assert!(seen >= 100, "only {seen} documents");
        assert!(failures.is_empty(), "{} of {seen} differ:\n{}", failures.len(), failures.join("\n"));
    }

    /// ST1, ST2, CS1: paragraph and character styles. The style sheet and the paragraphs' styles read from
    /// T1's tables: the reader finds the cells' text and rectangles, and the writer gives back
    /// WriteNow's main text blocks byte for byte, flags and heights included, but where
    /// WriteNow repeated a character record (cellret, the formats with black cells).
    #[test]
    fn lab_tables() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = crate::layout::ScreenMetrics::parse(&metrics);
        let mut seen = 0;
        for name in
            ["default", "small", "f1", "f2", "f3", "f4", "f7", "cells", "midtext", "cellret", "f6", "f8"]
        {
            let Ok(data) = std::fs::read(lab.join("docs/T1").join(format!("{name}.wn"))) else { continue };
            let doc = crate::wn::read(&data).unwrap();
            let tables: Vec<&Table> =
                doc.body.paragraphs.iter().filter_map(|p| p.table_before.as_deref()).collect();
            assert_eq!(tables.len(), 1, "{name}");
            let t = tables[0];
            let cells = if name == "default" {
                15
            } else if ["f6", "f7", "f8"].contains(&name) {
                3
            } else {
                4
            };
            assert_eq!(t.cells.len(), cells, "{name}");
            // Each row's cells overlap the next row's by a point, as next columns do.
            let last = t.cells.last().unwrap().rect;
            assert_eq!((last.bottom, last.right), (t.rect.bottom, t.rect.right), "{name}");
            let texts: Vec<String> = t.cells.iter().map(|c| c.story.text()).collect();
            match name {
                "cells" => assert_eq!(texts, ["A1", "B1", "A2", "B2"]),
                "cellret" => assert_eq!(texts[0], "A1\rmore"),
                "midtext" => {
                    let body: Vec<&str> = doc.body.paragraphs.iter().map(|p| p.text()).collect();
                    assert_eq!(body, ["The quick ", "brown fox jumps."]);
                }
                _ => assert!(texts.iter().all(String::is_empty), "{name}"),
            }
            let back = crate::wn::main_text_blocks(&write(&doc, &metrics)).unwrap();
            let theirs = crate::wn::main_text_blocks(&data).unwrap();
            if ["cellret", "f6", "f8"].contains(&name) {
                assert_eq!(crate::wn::read(&write(&doc, &metrics)).unwrap().body, doc.body, "{name}");
            } else {
                assert_eq!(back, theirs, "{name}");
            }
            seen += 1;
        }
        eprintln!("{seen} T1 documents");
    }

    /// WriteNow's documents as the experiments made them, and the writer gives back the same
    /// style sheet, byte for byte but for the two bytes after a new style's name, which
    /// WriteNow leaves as they were in memory.
    #[test]
    fn lab_st_styles() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = crate::layout::ScreenMetrics::parse(&metrics);
        // The variant, the names of the styles beyond the defaults, the body's paragraph styles.
        let cases: [(&str, &str, &[&str], &[u8]); 13] = [
            ("ST1", "pheader", &[], &[style::HEADER]),
            ("ST1", "pfootnote", &[], &[style::FOOTNOTE]),
            ("ST1", "ptable", &[], &[style::TABLE]),
            ("ST1", "pbody", &[], &[0]),
            ("ST1", "pnew", &["Paragraph Style-1"], &[8, 8]),
            ("ST1", "papply", &["Paragraph Style-1"], &[8, 8]),
            ("ST1", "plain", &[], &[0]),
            ("ST2", "order", &["Aardvark"], &[8]),
            ("ST2", "headerbold", &[], &[style::HEADER]),
            ("ST2", "twopara", &["Paragraph Style-1"], &[8, 8]),
            ("CS1", "cnew", &["Character Style-1"], &[0]),
            ("CS1", "capply", &["Character Style-1"], &[0]),
            ("CS1", "cthenpara", &["Character Style-1"], &[style::HEADER]),
        ];
        let mut seen = 0;
        for (experiment, name, own, body) in cases {
            let Ok(data) = std::fs::read(lab.join("docs").join(experiment).join(format!("{name}.wn"))) else {
                continue;
            };
            let doc = crate::wn::read(&data).unwrap();
            let names: Vec<&str> = doc.styles.0[7..].iter().flatten().map(|s| s.name.as_str()).collect();
            assert_eq!(names, own, "{name}");
            let styles: Vec<u8> = doc.body.paragraphs.iter().map(|p| p.format.style).collect();
            assert_eq!(styles, body, "{name}");
            assert_eq!(doc.styles.0[..7], StyleSheet::default().0[..], "{name}");
            let back = crate::wn::read(&write(&doc, &metrics)).unwrap();
            assert_eq!(back.styles, doc.styles, "{name}");
            assert_eq!(back.body, doc.body, "{name}");
            // The style sheet's bytes.
            let sheet = |data: &[u8]| {
                let u32_at = |at: usize| u32::from_be_bytes(data[at..at + 4].try_into().unwrap());
                let root = u32_at(0x14) as usize;
                let at = u32_at(root + 16 + 0x14 + 12 * 6 + 4) as usize;
                data[at + 16..at + u32_at(at) as usize].to_vec()
            };
            let (mut theirs, ours) = (sheet(&data), sheet(&write(&doc, &metrics)));
            for (i, s) in doc.styles.0.iter().enumerate().skip(7) {
                let Some(s) = s else { continue };
                // The entry of style i + 1 is entry i + 1 of the table.
                let at = 8 + 8 * (i + 1);
                let start = at + u32::from_be_bytes(theirs[at + 4..at + 8].try_into().unwrap()) as usize;
                let end = start + 0x24 + (1 + s.name.len()).next_multiple_of(4);
                theirs[start + 0x24 + 1 + s.name.len()..end].fill(0);
            }
            assert_eq!(ours, theirs, "{name}");
            seen += 1;
        }
        eprintln!("checked {seen} ST1, ST2 and CS1 documents");
    }

    /// ES1-ES4: documents whose styles were edited or deleted are written back with the same
    /// style sheet, holes included.
    #[test]
    fn lab_es_styles() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = crate::layout::ScreenMetrics::parse(&metrics);
        let sheet = |data: &[u8]| {
            let u32_at = |at: usize| u32::from_be_bytes(data[at..at + 4].try_into().unwrap());
            let root = u32_at(0x14) as usize;
            let at = u32_at(root + 16 + 0x14 + 12 * 6 + 4) as usize;
            data[at + 16..at + u32_at(at) as usize].to_vec()
        };
        let mut seen = 0;
        for experiment in ["ES1", "ES2", "ES3", "ES4"] {
            let Ok(dir) = std::fs::read_dir(lab.join("docs").join(experiment)) else { continue };
            let mut paths: Vec<_> = dir
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|e| e == "wn"))
                .collect();
            paths.sort();
            for path in paths {
                let name = path.display().to_string();
                let data = std::fs::read(&path).unwrap();
                let doc = crate::wn::read(&data).unwrap();
                let written = write(&doc, &metrics);
                let back = crate::wn::read(&written).unwrap();
                assert_eq!(back.styles, doc.styles, "{name}");
                assert_eq!(back.body, doc.body, "{name}");
                // An edit leaves two bytes from memory at the end of a paragraph style's ruler
                // part (ES1-ES4); they do not count.
                let masked = |mut c: Vec<u8>| {
                    let u32_at =
                        |c: &[u8], at: usize| u32::from_be_bytes(c[at..at + 4].try_into().unwrap()) as usize;
                    let u16_at =
                        |c: &[u8], at: usize| u16::from_be_bytes(c[at..at + 2].try_into().unwrap()) as usize;
                    let mut starts: Vec<usize> = (0..u32_at(&c, 0))
                        .map(|i| 8 + 8 * i)
                        .filter(|&at| u32_at(&c, at) & 0x8000_0000 == 0)
                        .map(|at| at + u32_at(&c, at + 4))
                        .collect();
                    starts.sort_unstable();
                    starts.dedup();
                    for (k, &start) in starts.iter().enumerate() {
                        let end = starts.get(k + 1).copied().unwrap_or(c.len()) - start;
                        let (name_at, para_at) = (u16_at(&c, start + 0x1c), u16_at(&c, start + 0x20));
                        if c[start] != 0x30 || para_at == 0 {
                            continue;
                        }
                        let para_end = if name_at > para_at { name_at } else { end };
                        c[start + para_end - 2..start + para_end].fill(0);
                    }
                    c
                };
                let (theirs, ours) = (masked(sheet(&data)), masked(sheet(&written)));
                assert_eq!(ours, theirs, "{name}");
                seen += 1;
            }
        }
        eprintln!("checked {seen} ES documents");
    }

    /// V6: the Even and Odd check boxes, read from WriteNow's documents.
    #[test]
    fn lab_v6_pages() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let dir = std::path::Path::new(&lab).join("docs/V6");
        let read = |name: &str| {
            std::fs::read(dir.join(format!("{name}.wn"))).ok().map(|d| crate::wn::read(&d).unwrap())
        };
        let cases: [(&str, bool, &[Pages]); 5] = [
            ("both", false, &[Pages::Both, Pages::Both]),
            ("oddonly", false, &[Pages::Both, Pages::Odd]),
            ("evenonly", false, &[Pages::Both, Pages::Even]),
            ("pair", false, &[Pages::Both, Pages::Odd, Pages::Even]),
            ("footodd", true, &[Pages::Both, Pages::Odd]),
        ];
        for (name, footer, want) in cases {
            let Some(doc) = read(name) else { continue };
            let got: Vec<Pages> = (0..want.len()).map(|i| doc.pages(footer, i)).collect();
            assert_eq!(got, want, "{name}");
        }
    }

    /// libmwaw (`mwaw2text`, used as a black box) reads the same text from what the writer
    /// makes of each lab document as from WriteNow's original. Skipped without libmwaw.
    #[test]
    fn lab_libmwaw_reads_written() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = crate::layout::ScreenMetrics::parse(&metrics);
        let text = |path: &std::path::Path| {
            std::process::Command::new("mwaw2text").arg(path).output().ok().map(|o| o.stdout)
        };
        let temp = std::env::temp_dir().join(format!("writethen-mwaw-{}.wn", std::process::id()));
        let mut failures = Vec::new();
        let mut seen = 0;
        for experiment in ["F1", "F2", "F3", "F5"] {
            let Ok(entries) = std::fs::read_dir(lab.join("docs").join(experiment)) else { continue };
            for path in entries.flatten().map(|e| e.path()) {
                if path.extension().is_none_or(|e| e != "wn") {
                    continue;
                }
                let Some(want) = text(&path) else { return };
                let doc = crate::wn::read(&std::fs::read(&path).unwrap()).unwrap();
                std::fs::write(&temp, write(&doc, &metrics)).unwrap();
                if text(&temp) != Some(want) {
                    failures.push(format!("{experiment} {}", path.file_stem().unwrap().to_string_lossy()));
                }
                seen += 1;
            }
        }
        let _ = std::fs::remove_file(&temp);
        eprintln!("libmwaw read {seen} written documents");
        assert!(failures.is_empty(), "libmwaw reads differently: {failures:?}");
    }

    /// F7: WriteNow opened what WriteThen wrote with pictures, horizontal lines and raised text;
    /// what it saved reads as what WriteThen had written.
    #[test]
    fn lab_f7_pictures_opened_in_writenow() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(dir) = std::fs::read_dir(lab.join("docs/F7")) else { return };
        let mut failures = Vec::new();
        let mut seen = 0;
        for entry in dir {
            let path = entry.unwrap().path();
            if path.extension().is_none_or(|e| e != "wn") {
                continue;
            }
            let name = path.file_stem().unwrap().to_str().unwrap().to_owned();
            let written = std::fs::read(path.with_extension("written")).unwrap();
            let written = crate::wn::read(&written).unwrap();
            let saved = crate::wn::read(&std::fs::read(&path).unwrap()).unwrap();
            let pictures = |d: &Document| {
                d.body.paragraphs.iter().flat_map(|p| p.runs()).filter(|r| r.graphic.is_some()).count()
            };
            if saved.body != written.body {
                failures.push(format!(
                    "{name}: main text ({} pictures, {})",
                    pictures(&saved),
                    pictures(&written)
                ));
            }
            seen += 1;
        }
        assert!(failures.is_empty(), "{seen} documents: {failures:#?}");
        println!("{seen} documents");
    }

    /// F6: WriteNow opened what the writer made of earlier experiments' documents and saved it;
    /// what it saved reads as the document the writer started from.
    #[test]
    fn lab_f6_opened_in_writenow() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let sources = [
            ("plain", "F1/plain"),
            ("twofonts", "F1/twofonts"),
            ("red", "F1/red"),
            ("super", "F1/super"),
            ("size24", "F1/size24"),
            ("align3", "F2/align3"),
            ("tabdecimal300", "F2/tabdecimal300"),
            ("fixed", "F2/fixed"),
            ("header", "F3/header"),
            ("footnote", "F3/footnote"),
            ("pagenum", "F3/pagenum"),
            ("highchars", "F3/highchars"),
            ("softhyphen", "F3/softhyphen"),
            ("twopara", "F3/twopara"),
            ("zerotail", "F1/plain"),
            ("zeroprint", "F1/plain"),
            ("zeroheights", "F1/plain"),
            ("zerostyles", "F1/plain"),
            ("footer", "F3/footer"),
            ("twonotes", "F3/twonotes"),
            ("zerotailsel", "F1/plain"),
            ("scroll", "F1/plain"),
        ];
        let mut failures = Vec::new();
        let mut seen = 0;
        for (name, source) in sources {
            let Ok(saved) = std::fs::read(lab.join(format!("docs/F6/{name}.wn"))) else { continue };
            let saved = crate::wn::read(&saved).unwrap();
            let source =
                crate::wn::read(&std::fs::read(lab.join(format!("docs/{source}.wn"))).unwrap()).unwrap();
            for (what, same) in [
                ("main text", saved.body == source.body),
                ("headers", saved.headers == source.headers),
                ("footers", saved.footers == source.footers),
                ("footnotes", saved.footnotes == source.footnotes),
            ] {
                if !same {
                    failures.push(format!("{name}: {what}"));
                }
            }
            seen += 1;
        }
        assert!(failures.is_empty(), "{} of {seen} differ:\n{}", failures.len(), failures.join("\n"));
    }

    /// What a marker brings in comes after the block with that marker, before the next block (UC1).
    #[test]
    fn attached_entries_follow_their_block() {
        let mut doc = Document::from_text("one\rtwo\rthree", false);
        for (paragraph, marker) in [(0, special::FOOTNOTE), (0, special::HEADER), (1, special::FOOTNOTE)] {
            doc.body.insert(Position::new(paragraph, 0), &marker.to_string(), &CharFormat::default());
        }
        doc.footnotes = vec![Story::default(); 2];
        doc.headers = vec![Story::header_footer(); 2];
        doc.body.paragraphs[1].break_before = Break::Page;
        doc.body.paragraphs[2].keep = true;
        let data = write(&doc, &Mono);
        let u32_at = |at: usize| u32::from_be_bytes(data[at..at + 4].try_into().unwrap());
        let index = u32_at(u32_at(0x14) as usize + HEADER + 0x18) as usize;
        let entries = data[index + HEADER..index + u32_at(index) as usize].as_chunks::<16>().0;
        // 0 for a text block, else what the entry brings in.
        let kinds: Vec<u8> = entries.iter().map(|e| if e[0] & 0x80 == 0 { 0 } else { e[3] }).collect();
        assert_eq!(kinds, [0, 2, 1, 0, 1, 0]);
    }

    /// For F3's documents with breaks, footnotes, headers, footers and keeps, and MK1's and
    /// MK2's with keeps, the main text's index lists the same kinds of entry as WriteNow's.
    #[test]
    fn lab_main_index_as_writenow() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let mut seen = 0;
        for name in [
            "F3/footnote",
            "F3/twonotes",
            "F3/header",
            "F3/footer",
            "F3/pagebreak",
            "F3/columnbreak",
            "F3/keep",
            "F3/keepcross",
            "MK1/keep",
            "MK2/keep3",
            "MK2/keepall",
            "G1/box",
            "G1/own",
            "G2/pages",
            "H1/inline",
            // Several blocks with markers.
            "T6/print",
            "T6/between",
            "T6/header",
            "T11/header",
            "E5/cellnote",
            "MG3/notes",
            "MG3/oddheader",
            "SP3/stories",
        ] {
            let Ok(theirs) = std::fs::read(std::path::Path::new(&lab).join(format!("docs/{name}.wn"))) else {
                continue;
            };
            let ours = write(&crate::wn::read(&theirs).unwrap(), &Mono);
            let main_index = |d: &[u8]| -> Vec<u32> {
                let root = u32::from_be_bytes(d[0x14..0x18].try_into().unwrap()) as usize;
                let at =
                    u32::from_be_bytes(d[root + 16 + 0x18..root + 16 + 0x1c].try_into().unwrap()) as usize;
                let len = u32::from_be_bytes(d[at..at + 4].try_into().unwrap()) as usize;
                d[at + 16..at + len]
                    .chunks(16)
                    .map(|e| u32::from_be_bytes(e[..4].try_into().unwrap()))
                    .collect()
            };
            let flags = |d: &[u8]| -> Vec<u32> {
                // The text blocks' "holds records" bits depend on what the block holds.
                main_index(d)
                    .iter()
                    .map(|f| if f & UNUSED_BIT != 0 { *f } else { f & !0x2400_0000 })
                    .collect()
            };
            assert_eq!(flags(&ours), flags(&theirs), "{name}");
            seen += 1;
        }
        assert!(seen == 0 || seen >= 19);
    }

    /// A table and the paragraph after it are a block, with a flag of its own and Keep on Same Page, and nothing
    /// else is in it unless that was asked for (P20). WriteNow puts all of a kept block on one page.
    #[test]
    fn blocks_with_tables() {
        const PLAIN: u32 = USED;
        const KEPT: u32 = USED | KEEP;
        const WITH_TABLE: u32 = USED | KEEP | TABLE;
        let table = |rows: usize| {
            let empty = Paragraph::new("", CharFormat::default(), ParaFormat::default());
            Some(Box::new(crate::table::new_table(2, rows, crate::table::Format(1), 468, &empty, &Mono)))
        };
        let blocks = |doc: &Document| -> [Vec<u32>; 3] {
            let data = write(doc, &Mono);
            let again = crate::wn::read(&data).unwrap();
            let keeps = |doc: &Document| doc.body.paragraphs.iter().map(|p| p.keep).collect::<Vec<_>>();
            assert_eq!(keeps(&again), keeps(doc));
            let records = HOLDS_CHAR_RECORDS | HOLDS_PARA_RECORDS;
            text_entries(&data).map(|e| e.iter().map(|e| e.0 & !records).collect())
        };
        let mut doc = Document::from_text(&["line"; 60].join("\r"), false);
        doc.body.paragraphs[10].table_before = table(3);
        assert_eq!(blocks(&doc)[0], [PLAIN, WITH_TABLE, PLAIN]);
        // Two below each other; the second after a page break.
        doc.body.paragraphs[11].table_before = table(3);
        assert_eq!(blocks(&doc)[0], [PLAIN, WITH_TABLE, WITH_TABLE, PLAIN]);
        doc.body.paragraphs[11].break_before = Break::Page;
        assert_eq!(blocks(&doc)[0], [PLAIN, WITH_TABLE, WITH_TABLE | PAGE_BREAK, PLAIN]);
        // Kept with the lines beside it, or only beside kept ones.
        doc.body.paragraphs[11] = doc.body.paragraphs[12].clone();
        doc.body.paragraphs[8..12].iter_mut().for_each(|p| p.keep = true);
        assert_eq!(blocks(&doc)[0], [PLAIN, WITH_TABLE, PLAIN]);
        doc.body.paragraphs[10].keep = false;
        assert_eq!(blocks(&doc)[0], [PLAIN, KEPT, WITH_TABLE, KEPT, PLAIN]);
        // Too tall for a page with the paragraph after it.
        doc.body.paragraphs[8..12].iter_mut().for_each(|p| p.keep = false);
        doc.body.paragraphs[10].insert(0, &"word ".repeat(800), &CharFormat::default());
        assert_eq!(blocks(&doc)[0], [PLAIN, USED | TABLE, PLAIN]);
        // A table that is taller than a page by itself.
        doc.body.paragraphs[10] = doc.body.paragraphs[12].clone();
        doc.body.paragraphs[10].table_before = table(31);
        assert_eq!(blocks(&doc)[0], [PLAIN, WITH_TABLE, PLAIN]);
        // Headers, footers and notes are a block each.
        let mut doc = Document::from_text("text", false);
        doc.body.insert(Position::new(0, 4), &special::FOOTNOTE.to_string(), &CharFormat::default());
        doc.headers = vec![Story::header_footer()];
        doc.headers[0].paragraphs[2].table_before = table(2);
        let empty = Paragraph::new("", CharFormat::default(), ParaFormat::default());
        doc.footnotes = vec![Story::new(vec![empty; 3])];
        doc.footnotes[0].paragraphs[1].table_before = table(1);
        assert_eq!(blocks(&doc), [vec![PLAIN], vec![USED | TABLE, PLAIN], vec![USED | TABLE]]);
    }

    /// A file of the first WriteThen, with all the text after the table in the table's block, more than a page
    /// holds: nobody asked to keep that on one page. Less text is read as kept: somebody may have.
    #[test]
    fn text_after_a_table_was_not_kept() {
        let mut doc = Document::from_text("above\rbelow\rmore\rlast", false);
        let empty = Paragraph::new("", CharFormat::default(), ParaFormat::default());
        let table = crate::table::new_table(2, 1, crate::table::Format(1), 468, &empty, &Mono);
        doc.body.paragraphs[1].table_before = Some(Box::new(table));
        doc.body.paragraphs[1..].iter_mut().for_each(|p| p.keep = true);
        let read = crate::wn::read(&write(&doc, &Mono)).unwrap();
        assert_eq!(text_entries(&write(&doc, &Mono))[0].len(), 2);
        assert_eq!(
            read.body.paragraphs.iter().map(|p| p.keep).collect::<Vec<_>>(),
            [false, true, true, true]
        );
        let more = doc.body.paragraphs[3].clone();
        doc.body.paragraphs.extend(vec![more; 60]);
        let read = crate::wn::read(&write(&doc, &Mono)).unwrap();
        assert!(read.body.paragraphs.iter().all(|p| !p.keep));
    }

    /// The text blocks' entries in the three indexes, of the main text, the headers and footers and the notes:
    /// flags and height.
    fn text_entries(data: &[u8]) -> [Vec<(u32, u32)>; 3] {
        let u32_at = |at: usize| u32::from_be_bytes(data[at..at + 4].try_into().unwrap());
        let root = u32_at(0x14) as usize;
        [0, 1, 2].map(|slot| {
            let at = root + HEADER + 0x14 + 12 * slot;
            if u32_at(at) & UNUSED_BIT != 0 {
                return Vec::new();
            }
            let index = u32_at(at + 4) as usize;
            let entries = (index + HEADER..index + u32_at(index) as usize).step_by(16);
            entries.map(|e| (u32_at(e), u32_at(e + 12))).filter(|e| e.0 & UNUSED_BIT == 0).collect()
        })
    }

    /// Every document with a table that WriteNow saved in the lab: the same text blocks as WriteNow made, with
    /// the same flags, in each of the three indexes. One with a paragraph too tall for a page has no Keep, and
    /// newfull and newtall were made without it.
    #[test]
    fn lab_table_blocks_as_writenow() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let Ok(dirs) = std::fs::read_dir(std::path::Path::new(&lab).join("docs")) else { return };
        let (mut seen, mut failures) = (0, Vec::new());
        let mut paths: Vec<_> = dirs
            .flatten()
            .filter_map(|d| std::fs::read_dir(d.path()).ok())
            .flat_map(|d| d.flatten().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|e| e == "wn"))
            .collect();
        paths.sort();
        for path in paths {
            let theirs = std::fs::read(&path).unwrap();
            let Ok(doc) = crate::wn::read(&theirs) else { continue };
            // The blocks of the first WriteThen, which WriteNow left as they were.
            let name = path.with_extension("");
            if ["P20/written", "P20/writtenlow"].iter().any(|n| name.ends_with(n)) {
                continue;
            }
            let stories =
                [&doc.body].into_iter().chain(&doc.headers).chain(&doc.footers).chain(&doc.footnotes);
            if !stories.flat_map(|s| &s.paragraphs).any(|p| p.table_before.is_some()) {
                continue;
            }
            // Not the "holds records" bits, nor one whose meaning is unknown.
            let parted = ["P20/long", "P20/newfull", "P20/newtall"];
            let mask = if parted.iter().any(|n| name.ends_with(n)) { 0x2540_0000 } else { 0x2440_0000 };
            let flags = |d: &[u8]| text_entries(d).map(|e| e.iter().map(|e| e.0 & !mask).collect::<Vec<_>>());
            let (ours, theirs) = (flags(&write(&doc, &Mono)), flags(&theirs));
            if ours != theirs {
                failures.push(format!("{}: WriteNow {theirs:x?}, ours {ours:x?}", path.display()));
            }
            seen += 1;
        }
        assert!(failures.is_empty(), "{} of {seen} differ:\n{}", failures.len(), failures.join("\n"));
    }

    /// The blocks a new document starts with, which every document WriteNow saved keeps
    /// unchanged: our settings, print record, style sheet and unknown blocks must equal those
    /// of a document in the lab.
    #[test]
    fn lab_new_document_blocks() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let Ok(theirs) = std::fs::read(std::path::Path::new(&lab).join("docs/F1/plain.wn")) else { return };
        let mut doc = Document::default();
        doc.body.insert(crate::document::Position::new(0, 0), "Alpha bravo charlie.", &CharFormat::default());
        let ours = write(&doc, &Mono);
        let content = |d: &[u8], kind: u16| -> Vec<u8> {
            let mut at = 0x30;
            while at + 16 <= d.len() {
                let len = u32::from_be_bytes(d[at..at + 4].try_into().unwrap()) as usize;
                if len < 16 {
                    break;
                }
                if u16::from_be_bytes([d[at + 12], d[at + 13]]) == kind {
                    return d[at + 16..at + len].to_vec();
                }
                at += len;
            }
            panic!("no block of type {kind}");
        };
        for k in [kind::PRINT_RECORD, kind::SETTINGS_13, kind::COLORS, kind::STYLES, kind::UNKNOWN_7] {
            assert_eq!(content(&ours, k), content(&theirs, k), "block type {k}");
        }
        // The default header's text block, the first text block of the template.
        let header = |d: &[u8], skip: usize| -> Vec<u8> {
            let mut at = 0x30;
            let mut n = 0;
            while at + 16 <= d.len() {
                let len = u32::from_be_bytes(d[at..at + 4].try_into().unwrap()) as usize;
                if u16::from_be_bytes([d[at + 12], d[at + 13]]) == kind::TEXT {
                    if n == skip {
                        return d[at + 16..at + len].to_vec();
                    }
                    n += 1;
                }
                at += len;
            }
            panic!("no text block {skip}");
        };
        // Ours: main text, header, footer; theirs: header, footer, main text.
        assert_eq!(header(&ours, 1), header(&theirs, 0), "default header");
        assert_eq!(header(&ours, 2), header(&theirs, 1), "default footer");
    }
}
