//! Reading and writing documents of WriteNow 2.2 and older (spec/file-format-2.md).
//!
//! Such a file has a header, kept twice, that points at three indexes of text blocks: the main
//! text, the headers and footers, and the footnotes. The texts are coded much like WriteNow 4's,
//! with shorter records. So the reader rewrites them as WriteNow 4's and leaves the rest to its
//! reader.

use crate::cluster::Once;
use crate::document::{Break, Document, Numbering, Pages, Paper, Paragraph, Story, special};
use crate::format::{
    Alignment, CharFormat, FontName, LineSpacing, ParaFormat, Rgb, Room, Tab, TabKind, Underline,
};
use crate::graphic::Graphic;
use crate::mac_roman;
use crate::place::{Switches, WindowPlace};
use crate::rooms;
use crate::session::ViewKind;
use crate::style::style_bits;
use crate::unicode::{Coded, Recorded, Written};
use crate::units::Twips;
use crate::wn::{self, Block, ReadError, record};
use crate::wn_write::{para_fields, print_record, put_leader, put_text, record};
use crate::words::Language;

/// The two copies of the header, and how long each is. The blocks follow them.
const HEADERS: [usize; 2] = [0x008, 0x104];
const HEADER_LEN: usize = 0xfc;
const BLOCKS: usize = 0x200;

/// Where the header has what (from its own start).
mod at {
    pub const MAIN_TEXT: usize = 0x00;
    pub const BANDS: usize = 0x04;
    pub const NOTES: usize = 0x08;
    pub const PRINT_RECORD: usize = 0x10;
    /// The window's top, left, bottom and right on the pages, two bytes each, and what is to be added to
    /// top and bottom, four bytes (WP1).
    pub const WINDOW: usize = 0x46;
    pub const WINDOW_OFFSET: usize = 0x4e;
    /// Show Markers and Show Invisibles, 0xff for on (MK9).
    pub const MARKERS: usize = 0x3d;
    pub const INVISIBLES: usize = 0x41;
    pub const FOOTER_HEIGHT: usize = 0x52;
    pub const HEADER_HEIGHT: usize = 0x5c;
    /// The binding margins.
    pub const LEFT_BINDING: usize = 0x64;
    pub const RIGHT_BINDING: usize = 0x68;
    /// Auto-Number Footnotes, 0xff for on (O1 twonotes, O2, O3 twonotes).
    pub const AUTO_NOTES: usize = 0x62;
    /// Fractional Character Widths, 0xff for on (O1 fracwidths).
    pub const FRACTIONAL: usize = 0x63;
    /// Alternate binding margins, 0xff for on (O1 alternate).
    pub const ALTERNATE: usize = 0x6d;
    pub const COLUMNS: usize = 0x6e;
    /// Dots per inch, down and across. The page's width counts in the latter.
    pub const RESOLUTION: usize = 0x74;
    pub const FIRST_PAGE: usize = 0x78;
    pub const WRAP: usize = 0x7a;
    pub const HEIGHT: usize = 0x7c;
    pub const WIDTH: usize = 0x7e;
    /// How far the paper reaches around what the printer reaches: above, left, below, right.
    pub const REACH: usize = 0x80;
    pub const RULER: usize = 0x88;
    /// The footnotes' Starting Number less 1, times 32; the bits below that are not known.
    pub const FIRST_NOTE: usize = 0x8a;
}

/// An index entry's flags, the top byte of its first word.
mod flag {
    /// The entry says what a marker in the main text brings in: 1 a footnote, 2 a header, 3 a
    /// footer; the text itself is in the other index.
    pub const ATTACHED: u8 = 0x80;
    pub const PARA_RECORDS: u8 = 0x40;
    pub const CHAR_RECORDS: u8 = 0x20;
    pub const PAGE_BREAK: u8 = 0x10;
    pub const IN_USE: u8 = 0x04;
    pub const KEEP: u8 = 0x01;
    /// Of an attached entry: what it brings in, and on which pages.
    pub const KIND: u8 = 0x03;
    pub const FOOTNOTE: u8 = 1;
    pub const HEADER: u8 = 2;
    pub const FOOTER: u8 = 3;
    pub const BOTH_PAGES: u8 = 0x20;
    pub const ODD_PAGES: u8 = 0x40;
}

/// Records these versions have and WriteNow 4 has not, or has for something else.
mod old {
    /// A tab whose room is filled with a character, the record's one byte.
    pub const LEADER: u8 = 0xfa;
    /// How far the text is raised, in points; below 0 it is lowered.
    pub const SHIFT: u8 = 0xf9;
}

/// Mac OS font family numbers, which is how these versions name a font.
pub(crate) const FONTS: [(u8, &str); 24] = [
    (3, "Geneva"),
    (0, "Chicago"),
    // The application font: Geneva on every Mac of the time.
    (1, "Geneva"),
    (2, "New York"),
    (4, "Monaco"),
    (5, "Venice"),
    (6, "London"),
    (7, "Athens"),
    (8, "San Francisco"),
    (9, "Toronto"),
    (11, "Cairo"),
    (12, "Los Angeles"),
    (13, "Zapf Dingbats"),
    (14, "Bookman"),
    (15, "N Helvetica Narrow"),
    (16, "Palatino"),
    (18, "Zapf Chancery"),
    (20, "Times"),
    (21, "Helvetica"),
    (22, "Courier"),
    (23, "Symbol"),
    (24, "Taliesin"),
    (33, "Avant Garde"),
    (34, "New Century Schlbk"),
];

/// Whether this looks like a document of WriteNow 2.2 or older. They have no signature: the
/// first eight bytes are 0, and the header's pointers lead to blocks.
pub fn is_old(data: &[u8]) -> bool {
    data.starts_with(&[0; 8]) && HEADERS.iter().any(|&h| header(data, h).is_ok())
}

/// The header at `at`, if its indexes are there.
fn header(data: &[u8], at: usize) -> Result<&[u8], ReadError> {
    let header = data.get(at..at + HEADER_LEN).ok_or(ReadError::Truncated)?;
    for index in [at::MAIN_TEXT, at::BANDS, at::NOTES] {
        if !pointed(data, header, index)?.len().is_multiple_of(6) {
            return Err(ReadError::Missing("index"));
        }
    }
    match pointed(data, header, at::MAIN_TEXT)? {
        [] => Err(ReadError::Missing("text")),
        _ => Ok(header),
    }
}

/// A header's or footer's height in what WriteNow 4 writes, however high it is.
/// [`crate::session::Session::open_older`] works it out.
pub const NOT_MEASURED: Twips = Twips(66 * Twips::PER_POINT);

/// The content of the block that starts at `at` with its length.
fn block(data: &[u8], at: usize) -> Result<&[u8], ReadError> {
    if at < BLOCKS {
        return Err(ReadError::Missing("block the index points at"));
    }
    let len = usize::from(wn::u16_at(data, at)?);
    data.get(at + 2..at + 2 + len).ok_or(ReadError::Truncated)
}

/// The blocks one after the other, among them the records of what WriteNow does not have.
fn chain(data: &[u8]) -> impl Iterator<Item = (usize, u16, &[u8])> {
    let mut at = BLOCKS;
    std::iter::from_fn(move || {
        let (start, content) = (at, block(data, at).ok()?);
        at += 2 + content.len();
        Some((start, 0, content))
    })
}

/// The content of the block a header's pointer at `at` leads to: a byte of flags, then where the
/// block is.
fn pointed<'a>(data: &'a [u8], header: &[u8], at: usize) -> Result<&'a [u8], ReadError> {
    block(data, wn::u32_at(header, at)? as usize & 0xff_ffff)
}

/// An index's entries of six bytes: flags, where the block is, and the text's height.
fn entries(index: &[u8]) -> impl Iterator<Item = (u8, usize)> {
    index.as_chunks::<6>().0.iter().map(|e| (e[0], u32::from_be_bytes([0, e[1], e[2], e[3]]) as usize))
}

/// Reads a WriteNow document of any version.
pub fn read_any(data: &[u8]) -> Result<Document, ReadError> {
    if is_old(data) { read(data) } else { wn::read(data) }
}

/// Reads a document of WriteNow 2.2 or older.
pub fn read(data: &[u8]) -> Result<Document, ReadError> {
    if !data.starts_with(&[0; 8]) {
        return Err(ReadError::NotWriteNow);
    }
    // The second copy is the header of an earlier save, or the same.
    read_with(data, HEADERS[0]).or_else(|e| read_with(data, HEADERS[1]).map_err(|_| e))
}

/// Where the window was when such a document was saved (WP1). They do not say where the selection was,
/// as far as is known: WriteNow 4 puts the insertion point at the start.
pub fn place(data: &[u8], doc: &Document) -> WindowPlace {
    let start = WindowPlace::start(&doc.paper);
    let header = HEADERS.iter().find_map(|&at| header(data, at).ok());
    let scroll = header.and_then(|h| {
        let top = wn::u16_at(h, at::WINDOW).ok()? as i16;
        Some(f64::from(top) + f64::from(wn::u32_at(h, at::WINDOW_OFFSET).ok()? as i32))
    });
    let on = |at: usize| header.is_some_and(|h| h.get(at).is_some_and(|&b| b != 0));
    let switches =
        Switches { markers: on(at::MARKERS), invisibles: on(at::INVISIBLES), ..Switches::default() };
    let start = WindowPlace { switches, ..start };
    scroll.map_or(start, |scroll| WindowPlace { scroll, main_scroll: scroll, ..start })
}

fn read_with(data: &[u8], header_at: usize) -> Result<Document, ReadError> {
    let header = header(data, header_at)?;
    let main = pointed(data, header, at::MAIN_TEXT)?;
    let mut texts = Texts {
        data,
        unicode: Recorded::find(chain(data)),
        rooms: rooms::Recorded::find(chain(data)),
        paper: paper(data, header),
        across: match wn::u16_at(header, at::RESOLUTION + 2)? {
            n @ 36..=300 => n.into(),
            _ => 72,
        },
        fonts: Vec::new(),
        pictures: Vec::new(),
        read: 0,
    };

    let (page, column) = (band_width(&texts.paper), texts.paper.column_width());
    let mut state = State::new(column);
    let mut blocks = Vec::new();
    for (flags, at) in entries(main).filter(|(flags, _)| flags & flag::ATTACHED == 0) {
        let brk = if flags & flag::PAGE_BREAK == 0 { Break::None } else { Break::Page };
        blocks.push((brk, flags & flag::KEEP != 0, texts.translate(at, &mut state)?));
    }
    if blocks.is_empty() {
        return Err(ReadError::Missing("text"));
    }
    let mut doc = Document {
        body: texts.story(&blocks, Alignment::Left, &mut wn::Held::default())?,
        ..Document::default()
    };

    // Within an index the formatting holds from one text to the next.
    let mut stories = |index: usize, start: Alignment, width: Twips| -> Result<Vec<Story>, ReadError> {
        let (mut state, mut held) = (State::new(width), wn::Held::default());
        entries(pointed(data, header, index)?)
            .filter(|(flags, _)| flags & flag::ATTACHED == 0)
            .map(|(_, at)| {
                let text = texts.translate(at, &mut state)?;
                texts.story(&[(Break::None, false, text)], start, &mut held)
            })
            .collect()
    };
    // The first header and footer, then what the main text's markers bring in, in their order.
    let mut bands = stories(at::BANDS, Alignment::Center, page)?.into_iter();
    doc.headers.extend(bands.next());
    doc.footers.extend(bands.next());
    for c in doc.body.markers() {
        match c {
            special::HEADER => doc.headers.extend(bands.next()),
            special::FOOTER => doc.footers.extend(bands.next()),
            _ => {}
        }
    }
    doc.footnotes = stories(at::NOTES, Alignment::Left, column)?;
    // Which pages each is for, in the same order.
    let (mut headers, mut footers) = (0, 0);
    for (flags, _) in entries(main).filter(|(flags, _)| flags & flag::ATTACHED != 0) {
        let (footer, n) = match flags & flag::KIND {
            flag::HEADER => (false, &mut headers),
            flag::FOOTER => (true, &mut footers),
            _ => continue,
        };
        *n += 1;
        let pages = match flags & (flag::BOTH_PAGES | flag::ODD_PAGES) {
            0 => Pages::Even,
            flag::ODD_PAGES => Pages::Odd,
            _ => Pages::Both,
        };
        if let Some(p) = doc.pages_mut(footer).get_mut(*n) {
            *p = pages;
        }
    }
    doc.paper = texts.paper;
    doc.numbering = numbering(header);
    // WriteNow 4 writes "off" for every document without footnotes (O1), whose first one would get
    // no number.
    doc.numbering.auto_notes |= doc.footnotes.is_empty();
    doc.fit_stories();
    doc.fit_sizes();
    Ok(doc)
}

/// The formatting where the reader is: it holds from a record to the next, also from block to
/// block.
struct State {
    /// How wide the text's column is, or for a header or footer the page: a right margin counts
    /// from its left edge.
    width: Twips,
    font: u8,
    size: u8,
    style: u8,
    shift: i8,
    /// Not yet written as a WriteNow 4 record. Two such records in a row mean something (E6), and
    /// here font and shift have one each.
    changed: bool,
}

impl State {
    fn new(width: Twips) -> State {
        let (font, size) = (FONTS[0].0, 12);
        State { width, font, size, style: 0, shift: 0, changed: false }
    }
}

/// What is needed to turn the texts into WriteNow 4's.
struct Texts<'a> {
    data: &'a [u8],
    unicode: Recorded<'a>,
    rooms: rooms::Recorded<'a>,
    paper: Paper,
    /// Dots per inch across, which is what widths count in.
    across: i32,
    fonts: Vec<FontName>,
    pictures: Vec<Vec<u8>>,
    /// How many bytes of text were read. No more than the file has: entries that all lead to one
    /// long block would fill the memory.
    read: usize,
}

impl Texts<'_> {
    fn story<'b>(
        &self,
        blocks: &'b [(Break, bool, Coded)],
        alignment: Alignment,
        held: &mut wn::Held,
    ) -> Result<Story, ReadError> {
        let block = |(brk, keep, text): &'b (Break, bool, Coded)| Block {
            brk: *brk,
            keep: *keep,
            height: 0,
            long: false,
            text: &text.bytes,
            chars: text.chars.as_slice().into(),
            rooms: text.rooms.as_slice().into(),
        };
        let blocks: Vec<Block> = blocks.iter().map(block).collect();
        let picture = |n: u16| self.pictures.get(usize::from(n)).cloned().unwrap_or_default();
        // Five quarters of an inch, in the document's own dots: 90, or 100 where 80 go in an inch.
        // With more columns a sixteenth of one: 14 points of 234 (O1 columns2), 17 of 274 (O2) and
        // 19 of 306 (O3 columns2).
        let column = self.paper.column_width().0 / Twips::PER_POINT;
        let quarters = |n: i32| Twips::points(self.across * n / 4);
        let side = if self.paper.columns > 1 { Twips::points(column / 16) } else { quarters(5) };
        // The main text also has tabs at 1 1/2 and 5 1/2 inch (O2, Example_1 and Example_2).
        let tabs = match alignment {
            Alignment::Center => Vec::new(),
            _ => [6, 22].map(|n| Tab { position: quarters(n), kind: TabKind::Left }).into(),
        };
        let mut ruler = ParaFormat {
            left_margin: side,
            first_line: side,
            right_margin: side,
            alignment,
            tabs,
            ..ParaFormat::default()
        };
        if self.paper.columns <= 1 {
            // An inch of a reduced ruler has more points: 128 for the margins at 70 % (O3 ruler70).
            crate::ruler::reduce(&mut ruler, 100, self.paper.ruler);
        }
        wn::story(&blocks, &self.fonts, &[Rgb::BLACK], &picture, (ruler, CharFormat::default()), held)
    }

    /// The text of the block at `at` as WriteNow 4 would have it.
    fn translate(&mut self, at: usize, state: &mut State) -> Result<Coded, ReadError> {
        let text = block(self.data, at)?;
        let chars = self.unicode.chars(at, text);
        let mut roomy = self.rooms.text(at, text).into_iter().peekable();
        self.read += text.len();
        if self.read > self.data.len() {
            return Err(ReadError::Missing("text of its own for each index entry"));
        }
        let mut out = Vec::with_capacity(text.len());
        // Where the characters are that the bytes do not tell.
        let mut places = Vec::new();
        let mut rooms = Vec::new();
        let mut at = 0;
        while let Some(&b) = text.get(at) {
            if b < record::FIRST_START {
                if state.changed {
                    state.changed = false;
                    self.char_record(&mut out, state);
                }
                places.extend(wn::recorded(&chars, at).map(|c| (out.len(), c)));
                rooms.extend(roomy.next_if(|(place, _)| *place == at).map(|(_, room)| (out.len(), room)));
                out.push(b);
                at += 1;
                // An escaped character's second byte.
                if b == record::ESCAPE {
                    out.push(*text.get(at).ok_or(ReadError::Truncated)?);
                    at += 1;
                }
                continue;
            }
            at += 1;
            let leader = wn::recorded(&chars, at).filter(|_| b == old::LEADER);
            let mut fields = Vec::new();
            while *text.get(at).ok_or(ReadError::Truncated)? != record::END {
                fields.push(wn::next_byte(text, &mut at).ok_or(ReadError::Truncated)?);
            }
            at += 1;
            match (b, fields.as_slice()) {
                (record::CHAR, &[_, font, size, style, ..]) => {
                    (state.font, state.size, state.style) = (font, size, style);
                    state.changed = true;
                }
                (old::SHIFT, &[shift, ..]) => {
                    state.shift = shift as i8;
                    state.changed = true;
                }
                (record::PARA, f) if f.len() >= 8 => {
                    out.extend(para_record(f, state.width));
                }
                (record::FIELD | record::GRAPHIC | old::LEADER, f) => {
                    if std::mem::take(&mut state.changed) {
                        self.char_record(&mut out, state);
                    }
                    match (b, f) {
                        (old::LEADER, _) => {
                            places.extend(leader.map(|c| (out.len() + 1, c)));
                            record(&mut out, record::LEADER, f);
                        }
                        (record::GRAPHIC, &[h0, h1, w0, w1, ref pict @ ..]) => {
                            let (height, width) =
                                (u16::from_be_bytes([h0, h1]), u16::from_be_bytes([w0, w1]));
                            let g = Graphic::new(width, height, Vec::new());
                            let mut fields = g.to_record(self.pictures.len() as u16);
                            // Its own frame, which comes after its length and may differ.
                            if let Some(frame) = pict.get(2..10) {
                                fields[..8].copy_from_slice(frame);
                            }
                            record(&mut out, b, &fields);
                            self.pictures.push(pict.to_vec());
                        }
                        (record::GRAPHIC, _) => {}
                        _ => record(&mut out, b, f),
                    }
                }
                _ => {}
            }
        }
        Ok(Coded { bytes: out, chars: places, rooms })
    }

    fn char_record(&mut self, out: &mut Vec<u8>, state: &State) {
        let known = FONTS.iter().find(|(n, _)| *n == state.font);
        let name = known.map_or_else(|| CharFormat::default().font, |(_, name)| (*name).into());
        let font = self.fonts.iter().position(|f| *f == name).unwrap_or_else(|| {
            self.fonts.push(name);
            self.fonts.len() - 1
        });
        let mut fields = [0; 14];
        fields[1] = font as u8;
        fields[3] = state.size;
        fields[4] = state.style;
        fields[8..10].copy_from_slice(&i16::from(state.shift).to_be_bytes());
        record(out, record::CHAR, &fields);
    }
}

/// A paragraph record as WriteNow 4's. It has the left margin, the right margin from the left edge
/// and the first line, two bytes each, then the alignment with 0x80 for a fixed line spacing, the
/// spacing, and two bytes per tab.
fn para_record(f: &[u8], width: Twips) -> Vec<u8> {
    let width = (width.0 / Twips::PER_POINT) as u16;
    let right = width.saturating_sub(u16::from_be_bytes([f[2], f[3]])).to_be_bytes();
    let mut fields = [0; 18];
    fields[2..8].copy_from_slice(&[f[0], f[1], right[0], right[1], f[4], f[5]]);
    fields[9] = f[7];
    fields[16] = f[6];
    let mut out = Vec::new();
    record(&mut out, record::PARA, &[&fields, &f[8..]].concat());
    out
}

/// What a header's or footer's right margin is measured in: the columns together, in whole points
/// each. Three of 182 on 548 points are 546 (O2, 33_Labels).
fn band_width(paper: &Paper) -> Twips {
    let column = paper.column_width().0 / Twips::PER_POINT;
    Twips::points(column.saturating_mul(paper.columns.max(1).into()))
}

fn paper(data: &[u8], header: &[u8]) -> Paper {
    let word = |at: usize| wn::u16_at(header, at).unwrap_or(0);
    let points = |at: usize, default: Twips| match word(at) {
        0 => default,
        n => Twips::points(n.into()),
    };
    let band = |at: usize| points(at, NOT_MEASURED);
    let mut paper = Paper {
        header: band(at::HEADER_HEIGHT),
        footer: band(at::FOOTER_HEIGHT),
        width: points(at::WIDTH, Paper::LETTER.width),
        height: points(at::HEIGHT, Paper::LETTER.height),
        wrap: points(at::WRAP, Paper::LETTER.wrap),
        columns: header[at::COLUMNS].max(1),
        fractional: header[at::FRACTIONAL] != 0,
        alternate: header[at::ALTERNATE] != 0,
        ..Paper::LETTER
    };
    paper.binding = [at::LEFT_BINDING, at::RIGHT_BINDING].map(|at| points(at, Twips(0)));
    let reach: [i16; 4] = std::array::from_fn(|i| word(at::REACH + 2 * i) as i16);
    if reach != [0; 4] {
        paper.reach = reach;
    }
    if (10..=1000).contains(&word(at::RULER)) {
        paper.ruler = word(at::RULER);
    }
    // Reduce or Enlarge is in the Print Manager's record, as in WriteNow 4's.
    if let Some(scale) = pointed(data, header, at::PRINT_RECORD).ok().and_then(wn::laser_writer_scale) {
        paper.scale = scale;
    }
    paper
}

fn numbering(header: &[u8]) -> Numbering {
    let word = |at: usize| wn::u16_at(header, at).unwrap_or(0);
    Numbering {
        first_page: word(at::FIRST_PAGE),
        first_note: (word(at::FIRST_NOTE) >> 5) + 1,
        auto_notes: header[at::AUTO_NOTES] != 0,
    }
}

/// A new block of the main text starts after so many characters, as when WriteNow 4 cuts a long
/// text (F9), or once its lines reach this height, in points: no block may be taller than 32767.
const BLOCK_TEXT: usize = 500;
const BLOCK_HEIGHT: f64 = 16384.0;

/// Writes `doc` as WriteNow 2.2: its text, fonts, sizes, plain styles, rulers, breaks, headers,
/// footers, footnotes and pictures. Colours, tables and named styles do not exist there: a
/// table's cells come as paragraphs, as when WriteNow 4 writes this format. None if a paragraph,
/// with the pictures in it, or the whole is too long for the format's 16 and 24 bit lengths.
pub fn write(doc: &Document) -> Option<Vec<u8>> {
    write_at(doc, &WindowPlace::start(&doc.paper))
}

/// What WriteNow says of a document that `write` has no room for.
pub const TOO_LARGE: &str = "This operation cannot be completed because a picture or paragraph is too large.";

/// What the user is told once the copy is saved, if there is anything to tell: WriteNow has question marks for
/// the characters that Mac OS Roman lacks, though the file has a record of what they are.
pub fn said(doc: &Document, language: Language) -> Option<String> {
    let of = |stories: &[Story]| -> usize { stories.iter().flat_map(|s| &s.paragraphs).map(unknown).sum() };
    let own = of(std::slice::from_ref(&doc.body));
    let said = match own + of(&doc.headers) + of(&doc.footers) + of(&doc.footnotes) {
        0 => return None,
        1 => {
            "WriteNow shows question marks for 1 character that it does not have. WriteThen still shows it in the copy."
                .to_owned()
        }
        n => format!(
            "WriteNow shows question marks for {n} characters that it does not have. WriteThen still shows them in the copy."
        ),
    };
    Some(language.say(&said, ""))
}

/// How many characters of a paragraph, and of the table before it, Mac OS Roman lacks.
fn unknown(p: &Paragraph) -> usize {
    let cells = p.table_before.iter().flat_map(|table| &table.cells).flat_map(|cell| &cell.story.paragraphs);
    let (mut at, mut once) = (0, Once::new(p.text()));
    let mut own = 0;
    for run in p.runs() {
        for (i, c) in p.text()[at..at + run.len].char_indices() {
            let own_code = special::is_private(c) || c == special::SOFT_HYPHEN;
            let lacks = !own_code && mac_roman::code_in(&run.format.font, c).is_none();
            own += usize::from(lacks && once.is_new(at + i));
        }
        at += run.len;
    }
    own + cells.map(unknown).sum::<usize>()
}

/// The same with the window's place, of which these files keep how far it is scrolled.
pub fn write_at(doc: &Document, place: &WindowPlace) -> Option<Vec<u8>> {
    let mut out =
        Out { data: vec![0; BLOCKS], unicode: Written::default(), rooms: rooms::Written::default() };
    // A header, a footer or a note can have a table as well.
    let mut flat = doc.clone();
    let others = flat.headers.iter_mut().chain(&mut flat.footers).chain(&mut flat.footnotes);
    others.chain([&mut flat.body]).for_each(|story| story.flatten_tables(false));
    let doc = &flat;

    let first = |stories: &[Story]| stories.first().cloned().unwrap_or_else(Story::header_footer);
    let default = [&doc.headers, &doc.footers].map(|s| first(s)).map(|s| (is_default(&s), s));
    // Without records they are what a new document has. After a text with records they would take
    // over its formatting.
    let plain = default.iter().all(|(default, _)| *default);
    let mut bands = Vec::new();
    for (_, story) in &default {
        bands.push(match plain {
            true => (flag::IN_USE, out.block(b"\r\r\r\r")?),
            false => out.story(story, band_width(&doc.paper))?,
        });
    }

    let mut main = Vec::new();
    let mut encoder = Encoder::new(doc.paper.column_width());
    let length: usize = doc.body.paragraphs.iter().map(|p| p.text().len() + 1).sum();
    // An index has room for some ten thousand blocks.
    let most = BLOCK_TEXT.max(length / 5000);
    // The block being filled: its flags, its bytes, how many of them are text, how high it is.
    let mut now = (0, Coded::default(), 0, 0.0);
    let mut kept = false;
    let (mut notes, mut attached) = (Vec::new(), Vec::new());
    let (mut headers, mut footers) = (0, 0);
    let mut footnotes = doc.footnotes.iter();
    for (i, p) in doc.body.paragraphs.iter().enumerate() {
        let (flags, bytes) = encoder.paragraph(p);
        let (_, filled, text, height) = &now;
        let full = *text >= most
            || *height >= BLOCK_HEIGHT
            || filled.bytes.len() + bytes.bytes.len() > usize::from(u16::MAX);
        if i > 0 && (full || p.break_before != Break::None || p.keep != kept || p.keep && p.keep_anew) {
            let (flags, filled, ..) = std::mem::replace(&mut now, (0, Coded::default(), 0, 0.0));
            main.push((flags, out.coded(&filled)?));
            main.append(&mut attached);
        }
        if now.1.bytes.is_empty() {
            let brk = match p.break_before {
                Break::None => 0,
                // There is no column break; WriteNow 4 makes it a page break too (O1 columnbreak).
                Break::Page | Break::Column => flag::PAGE_BREAK,
            };
            now.0 = brk | if p.keep { flag::KEEP } else { 0 };
            kept = p.keep;
        }
        now.0 |= flags;
        now.1.append(bytes);
        now.2 += p.text().len() + 1;
        now.3 += rough_height(p, &doc.paper);
        // What the markers bring in: the text in its own index, and an entry in the main one after
        // the block with the marker. Elsewhere WriteNow 4 takes a header for odd pages to be for
        // all (O3 oddonly).
        for c in p.markers() {
            let (kind, story, pages) = match c {
                special::FOOTNOTE => (flag::FOOTNOTE, footnotes.next(), Pages::Even),
                special::HEADER => {
                    headers += 1;
                    (flag::HEADER, doc.headers.get(headers), doc.pages(false, headers))
                }
                special::FOOTER => {
                    footers += 1;
                    (flag::FOOTER, doc.footers.get(footers), doc.pages(true, footers))
                }
                _ => continue,
            };
            let note = kind == flag::FOOTNOTE;
            let width = if note { doc.paper.column_width() } else { band_width(&doc.paper) };
            let entry = out.story(story.unwrap_or(&Story::default()), width)?;
            let pages = match pages {
                Pages::Both => flag::BOTH_PAGES,
                Pages::Odd => flag::ODD_PAGES,
                Pages::Even => 0,
            };
            attached.push((flag::ATTACHED | flag::IN_USE | kind | pages, entry.1));
            if note { &mut notes } else { &mut bands }.push(entry);
        }
    }
    main.push((now.0, out.coded(&now.1)?));
    main.append(&mut attached);

    let pointers = [
        out.index(&main)?,
        out.index(&bands)?,
        out.index(&notes)?,
        // Four zero bytes and their length: words the spelling checker passed, perhaps.
        out.block(&[0, 8, 0, 0, 0, 0])?,
        out.block(&print_record(&doc.paper)[8..])?,
    ];
    // Nothing points at these, so they may lie anywhere (UC1).
    let mut data = out.data;
    let most = usize::from(u16::MAX);
    for record in out.unicode.records(most).into_iter().chain(out.rooms.records(most)) {
        data.extend((record.len() as u16).to_be_bytes());
        data.extend(record);
    }
    let header = make_header(doc, place, pointers, main[0].1, data.len() as u32);
    for at in HEADERS {
        data[at..at + HEADER_LEN].copy_from_slice(&header);
    }
    Some(data)
}

/// The header of a document just saved. What is not known in it is as WriteNow 4 writes it.
fn make_header(doc: &Document, place: &WindowPlace, pointers: [u32; 5], text: u32, end: u32) -> Vec<u8> {
    let (paper, numbering) = (&doc.paper, &doc.numbering);
    let points = |t: Twips| (t.0 / Twips::PER_POINT) as u16;
    let mut h = vec![0; HEADER_LEN];
    let mut put = |at: usize, words: &[u16]| {
        for (i, w) in words.iter().enumerate() {
            h[at + 2 * i..][..2].copy_from_slice(&w.to_be_bytes());
        }
    };
    let long = |n: u32| [(n >> 16) as u16, n as u16];
    for (i, at) in pointers.into_iter().enumerate() {
        put(4 * i, &long(u32::from(flag::IN_USE) << 24 | at));
    }
    put(0x38, &[0x0900]);
    // The part of the document the window shows, as in the root of WriteNow 4 (WP1).
    let scroll = match place.view {
        ViewKind::Document => place.scroll,
        _ => place.main_scroll,
    };
    let scroll = scroll.round().max(0.0) as u32;
    let top = (scroll % 0x4000) as u16;
    put(at::WINDOW, &[top, 86, top + 263, 581]);
    put(at::WINDOW_OFFSET, &long(scroll - u32::from(top)));
    // Fixed heights do not exist here: a header is as high as its text (O3, hfheight).
    let high = |set: Twips| points(if paper.fixed_bands { NOT_MEASURED } else { set });
    put(at::FOOTER_HEIGHT, &[high(paper.footer)]);
    put(at::HEADER_HEIGHT, &[high(paper.header)]);
    let columns = paper.columns.max(1);
    let width = points(paper.column_width());
    // The last word is where the last column starts, as in all eleven old documents with more than one.
    put(
        at::COLUMNS,
        &[u16::from_be_bytes([columns, 1]), width, width.saturating_mul(u16::from(columns - 1))],
    );
    for (at, margin) in [at::LEFT_BINDING, at::RIGHT_BINDING].into_iter().zip(paper.binding) {
        put(at, &[points(margin)]);
    }
    put(at::RESOLUTION, &[72, 72]);
    let on = |set: bool, byte: u16| if set { byte } else { 0 };
    put(at::AUTO_NOTES, &[on(numbering.auto_notes, 0xff00) | on(paper.fractional, 0x00ff)]);
    // It has no place for Hide Graphics.
    put(at::MARKERS - 1, &[on(place.switches.markers, 0x00ff)]);
    put(at::INVISIBLES - 1, &[on(place.switches.invisibles, 0x00ff)]);
    put(at::ALTERNATE - 1, &[on(paper.alternate, 0x00ff)]);
    put(
        at::FIRST_PAGE,
        &[numbering.first_page, points(paper.wrap), points(paper.height), points(paper.width)],
    );
    put(at::REACH, &paper.reach.map(|n| n as u16));
    put(at::RULER, &[paper.ruler, numbering.first_note.saturating_sub(1).min(0x7ff) << 5]);
    // Both ends of the selection: a text block, and a place in it that is worked out later.
    for at in [0x8e, 0x9a] {
        put(at, &long(u32::from(flag::IN_USE) << 24 | text));
        put(at + 4, &[8, 0x7fff]);
    }
    put(0xa6, &[0xffff]);
    put(0xb0, &[0x00ff]);
    for at in [0xb8, 0xbc, 0xc0, 0xc4] {
        put(at, &long(end));
    }
    h
}

/// Whether a header or footer is a new document's: four empty lines.
fn is_default(story: &Story) -> bool {
    let size = CharFormat::default().size;
    story.paragraphs.len() == 4
        && story.paragraphs.iter().all(|p| {
            p.text().is_empty()
                && p.format.alignment == Alignment::Center
                && p.format.room == Room::default()
                && p.runs()[0].format.size == size
        })
}

/// About how high a paragraph is, in points: a character is about half as wide as high.
fn rough_height(p: &Paragraph, paper: &Paper) -> f64 {
    let width = (paper.column_width().0 - p.format.left_margin.0 - p.format.right_margin.0) as f64 / 20.0;
    let size = p.runs().iter().map(|r| r.format.size).max().unwrap_or(12) as f64;
    let graphics: f64 = p.runs().iter().filter_map(|r| r.graphic.as_ref()).map(|g| g.ascent()).sum();
    let (LineSpacing::Flexible(line) | LineSpacing::Fixed(line)) = p.format.line_spacing;
    let lines = (p.text().chars().count() as f64 * size / 2.0 / width.max(size)).ceil().max(1.0);
    lines * (size * 1.5).max(f64::from(line.0) / 20.0) + graphics
}

/// The file being written: room for the headers, then the blocks.
struct Out {
    data: Vec<u8>,
    unicode: Written,
    rooms: rooms::Written,
}

impl Out {
    /// Adds a block; None if it is too long, or too far into the file, for the format.
    fn block(&mut self, content: &[u8]) -> Option<u32> {
        let at = u32::try_from(self.data.len()).ok().filter(|&at| at <= 0xff_ffff)?;
        self.data.extend(u16::try_from(content.len()).ok()?.to_be_bytes());
        self.data.extend(content);
        Some(at)
    }

    /// Adds a block of text.
    fn coded(&mut self, content: &Coded) -> Option<u32> {
        let at = self.block(&content.bytes)?;
        self.unicode.note(at, &content.bytes, &content.chars);
        self.rooms.text(at, &content.bytes, &content.rooms);
        Some(at)
    }

    fn story(&mut self, story: &Story, width: Twips) -> Option<(u8, u32)> {
        let mut encoder = Encoder::new(width);
        let (mut flags, mut text) = (0, Coded::default());
        for p in &story.paragraphs {
            let (more, bytes) = encoder.paragraph(p);
            flags |= more;
            text.append(bytes);
        }
        Some((flags, self.coded(&text)?))
    }

    fn index(&mut self, entries: &[(u8, u32)]) -> Option<u32> {
        let mut content = Vec::new();
        for &(flags, at) in entries {
            content.extend((u32::from(flags) << 24 | at).to_be_bytes());
            // The text's height, which WriteNow 4 does not work out: 64 for each.
            content.extend([0, 64]);
        }
        self.block(&content)
    }
}

/// Writes paragraphs with records where the formatting changes, also from block to block.
struct Encoder {
    /// What right margins are measured in, as in [`State`].
    width: Twips,
    para: Option<ParaFormat>,
    chars: Option<[u8; 4]>,
    shift: Option<i8>,
}

impl Encoder {
    fn new(width: Twips) -> Encoder {
        Encoder { width, para: None, chars: None, shift: None }
    }

    /// A paragraph's bytes, and the flags of an entry whose block has them.
    fn paragraph(&mut self, p: &Paragraph) -> (u8, Coded) {
        let (mut flags, mut out) = (flag::IN_USE, Coded::default());
        if !self.para.as_ref().is_some_and(|para| para.same_ruler(&p.format)) {
            self.para = Some(p.format.clone());
            record(&mut out.bytes, record::PARA, &self.para_fields(&p.format));
            flags |= flag::PARA_RECORDS;
        }
        let mut at = 0;
        for run in p.runs() {
            let text = &p.text()[at..at + run.len];
            at += run.len;
            flags |= self.chars(&mut out.bytes, &run.format);
            match (&run.graphic, run.leader) {
                (None, Some(leader)) => {
                    text.chars().for_each(|_| put_leader(&mut out, old::LEADER, leader, &run.format.font))
                }
                (None, None) => put_text(&mut out, text, &run.format.font),
                (Some(g), _) => text.chars().for_each(|_| {
                    // As large as it is drawn: a part cut off comes back (O1, rightin).
                    let [top, left, bottom, right] = g.picture();
                    let size = [bottom - top, right - left].map(|n| (n.max(1.0) as u16).to_be_bytes());
                    record(&mut out.bytes, record::GRAPHIC, &[size.as_flattened(), g.pict()].concat());
                }),
            }
        }
        if let Some(mark) = &p.mark {
            flags |= self.chars(&mut out.bytes, mark);
        }
        out.room(p.format.room);
        out.bytes.push(b'\r');
        (flags, out)
    }

    fn chars(&mut self, out: &mut Vec<u8>, f: &CharFormat) -> u8 {
        let number = FONTS.iter().find(|(_, name)| f.font == *name).unwrap_or(&FONTS[0]).0;
        // Every kind of underline becomes the plain one.
        let underline = if f.underline == Underline::None { 0 } else { 0x04 };
        let chars = [0, number, f.size.min(255) as u8, style_bits(f) | underline];
        let shift = f.vertical.shift().clamp(-128, 127) as i8;
        let mut flags = 0;
        if self.chars != Some(chars) {
            self.chars = Some(chars);
            record(out, record::CHAR, &chars);
            flags = flag::CHAR_RECORDS;
        }
        if self.shift != Some(shift) {
            self.shift = Some(shift);
            record(out, old::SHIFT, &[shift as u8]);
            flags = flag::CHAR_RECORDS;
        }
        flags
    }

    fn para_fields(&self, p: &ParaFormat) -> Vec<u8> {
        // WriteNow 4's fields: style, 0, left and right margin, first line, spacing, 6 zeros,
        // alignment, 0, tabs.
        let f = para_fields(p);
        let points = |t: Twips| t.0 / Twips::PER_POINT;
        let right = (points(self.width) - points(p.right_margin)) as u16;
        let mut v = f[1..3].to_vec();
        v.extend(right.to_be_bytes());
        v.extend([f[5], f[6], f[15], if f[7] > 0 { 255 } else { f[8] }]);
        v.extend(&f[17..]);
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::Position;
    use crate::format::VerticalPosition;
    use crate::layout::ScreenMetrics;
    use crate::session::Session;
    use std::sync::Arc;

    /// A document with something of everything the format has.
    fn full() -> Document {
        let plain = CharFormat::default();
        let mut doc = Document::default();
        let mut at = Position::new(0, 0);
        for (text, format) in [
            ("Alpha ", plain.clone()),
            ("bravo", CharFormat { bold: true, underline: Underline::Single, ..plain.clone() }),
            (
                "2",
                CharFormat {
                    font: "Times".into(),
                    size: 9,
                    vertical: VerticalPosition::Superscript(4),
                    ..plain.clone()
                },
            ),
            ("\t\u{f8ff}˙é\u{ad}\r\rKept", plain.clone()),
            ("\rA new page ", plain.clone()),
            ("\u{e010}\u{e000}\u{e001}\u{e002}", plain.clone()),
        ] {
            at = doc.body.insert(at, text, &format);
        }
        let graphic = Graphic::new(100, 60, vec![0, 0xf7, 0xff, 0xf0, 7]);
        doc.body.insert_graphic(Position::new(1, 0), Arc::new(graphic), &plain);
        for leader in ['.', '.', '•', '\r', '\u{f8ff}'] {
            doc.body.insert_leader(Position::new(3, 2), leader, &plain);
        }
        let p = &mut doc.body.paragraphs;
        p[1].format = ParaFormat {
            left_margin: Twips::points(100),
            first_line: Twips::points(120),
            right_margin: Twips::points(90),
            alignment: Alignment::Right,
            line_spacing: LineSpacing::Fixed(Twips::points(20)),
            tabs: vec![Tab { position: Twips::points(150), kind: TabKind::Decimal }],
            ..ParaFormat::default()
        };
        p[2].keep = true;
        p[3].break_before = Break::Page;
        let story = |text: &str| {
            let mut s = Story::default();
            s.insert(Position::new(0, 0), text, &CharFormat::default());
            s
        };
        doc.headers = vec![story("First header"), story("Later header")];
        doc.footers = vec![story("First footer"), story("Later footer")];
        *doc.pages_mut(false) = vec![Pages::Both, Pages::Odd];
        *doc.pages_mut(true) = vec![Pages::Both, Pages::Even];
        doc.footnotes = vec![story("\u{e013}A note")];
        doc.numbering = Numbering { first_page: 3, first_note: 5, auto_notes: false };
        doc.paper.binding = [Twips::points(36), Twips::points(18)];
        doc.paper.width = Twips::points(558);
        (doc.paper.fractional, doc.paper.alternate) = (true, true);
        doc
    }

    #[test]
    fn what_is_written_is_read_back() {
        let doc = full();
        let data = write(&doc).unwrap();
        assert!(is_old(&data));
        assert!(!is_old(&crate::wn_write::write(&doc, &crate::layout::ScreenMetrics::default())));
        assert_eq!(read_any(&data).unwrap(), doc);
        // An empty document's header and footer have no records.
        let empty = Document {
            headers: vec![Story::header_footer()],
            footers: vec![Story::header_footer()],
            ..Document::default()
        };
        let again = read(&write(&empty).unwrap()).unwrap();
        assert_eq!((again.body, again.paper), (empty.body, empty.paper));
        assert_eq!(again.headers[0].text(), "\r\r\r");
    }

    #[test]
    fn a_long_text_comes_in_blocks() {
        let mut doc = Document::default();
        let line = "Forty characters of text, one after one. ".repeat(10);
        let text = vec![line.as_str(); 200].join("\r");
        doc.body.insert(Position::new(0, 0), &text, &CharFormat::default());
        let data = write(&doc).unwrap();
        let header = header(&data, HEADERS[0]).unwrap();
        assert_eq!(entries(pointed(&data, header, at::MAIN_TEXT).unwrap()).count(), 100);
        assert_eq!(read(&data).unwrap().body, doc.body);
        // Pictures that do not fit in one block together, and then one that does not fit in any.
        for (size, fits) in [(40_000, true), (70_000, false)] {
            let mut doc = full();
            for n in 0..3 {
                let graphic =
                    Arc::new(Graphic::new(9, 9, [&[0, 0, 0, 0, 0, 0, 0, 9, 0, 9], &*vec![7; size]].concat()));
                doc.body.insert_graphic(Position::new(n, 0), graphic, &CharFormat::default());
            }
            assert_eq!(write(&doc).map(|data| read(&data).unwrap() == doc), fits.then_some(true));
        }
        // One paragraph too long for a block's length.
        doc.body.insert(Position::new(0, 0), &"x".repeat(70_000), &CharFormat::default());
        assert_eq!(write(&doc), None);
    }

    #[test]
    fn damaged_files_are_refused_or_read() {
        let data = write(&full()).unwrap();
        let watch = crate::watch::Watch::of_test();
        for cut in 0..data.len() {
            watch.on(format!("cut at {cut}"));
            assert!(read(&data[..cut]).is_err() || cut > data.len() - 200, "cut at {cut}");
        }
        // Every byte changed in a few ways: an error or some document, never a panic.
        for i in 0..data.len() {
            for value in [0, 0xff, 0xf0, 0xf7, data[i] ^ 0x80, data[i] ^ 1] {
                let mut bad = data.clone();
                bad[i] = value;
                watch.on(format!("byte {i} made {value:#x}"));
                // The second header would save the day.
                if i < BLOCKS {
                    bad.copy_within(HEADERS[0]..HEADERS[0] + HEADER_LEN, HEADERS[1]);
                }
                let _ = read_any(&bad);
            }
        }
        watch.on("entries that all lead to one block".to_owned());
        // An index whose entries all lead to one block does not fill the memory.
        let mut bomb = vec![0; BLOCKS];
        for (content, pointer) in [
            (vec![b'x'; 60_000], None),
            ([4, 0, 2, 0, 0, 64].repeat(10_000), Some(8)),
            (vec![], Some(12)),
            (vec![], Some(16)),
        ] {
            let at = bomb.len() as u32;
            bomb.extend((content.len() as u16).to_be_bytes());
            bomb.extend(content);
            if let Some(pointer) = pointer {
                bomb[pointer..pointer + 4].copy_from_slice(&at.to_be_bytes());
            }
        }
        assert!(matches!(read(&bomb), Err(ReadError::Missing(_))));
    }

    /// What the lab has of O1 to O3: each document of WriteNow 2.2 or older, and what WriteNow 4
    /// made of it. Both are read, and say the same about the text, its formatting and the page.
    #[test]
    fn lab_older_documents() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        let mut seen = 0;
        for (olds, end, news, new_end) in [
            ("docs/O1", ".wn2", "docs/O1", ".back.wn"),
            ("samples/old", "", "docs/O2", ".wn"),
            ("docs/O3", ".wn2", "docs/O3", ".back.wn"),
        ] {
            let Ok(entries) = std::fs::read_dir(lab.join(olds)) else { continue };
            for entry in entries.flatten() {
                let file = entry.file_name().to_string_lossy().into_owned();
                let Some(name) = file.strip_suffix(end) else { continue };
                let Ok(new) = std::fs::read(lab.join(news).join(format!("{name}{new_end}"))) else {
                    continue;
                };
                let old = std::fs::read(entry.path()).unwrap();
                assert!(is_old(&old) && !is_old(&new), "{name}");
                let ours = read_any(&old).unwrap_or_else(|e| panic!("{name}: {e}"));
                // WriteNow 4 does not write it in this format, but goes by it (MK9).
                assert_eq!(place(&old, &ours).switches, wn::place(&new).unwrap().switches, "{name}");
                let ours = described(Session::open_older(ours, &metrics).document());
                let theirs = described(read_any(&new).unwrap());
                for (ours, theirs) in ours.iter().zip(&theirs) {
                    assert_eq!(ours, theirs, "{olds}/{name}");
                }
                assert_eq!(ours.len(), theirs.len(), "{olds}/{name}");
                seen += 1;
            }
        }
        assert!(seen == 0 || seen > 100, "{seen} documents");
    }

    /// A document in lines that say what can be seen of it.
    fn described(mut doc: Document) -> Vec<String> {
        let stories = std::iter::once(&mut doc.body)
            .chain(&mut doc.headers)
            .chain(&mut doc.footers)
            .chain(&mut doc.footnotes);
        let mut lines = Vec::new();
        for (n, story) in stories.enumerate() {
            for p in &mut story.paragraphs {
                p.mark = None;
                p.forget_held();
                // Styles are WriteNow 4's: a footer that has the header's ruler has its style too.
                p.format.style = 0;
                // What is not known in a picture's record is chance in one document (O2, Example_2).
                let pictures: Vec<_> = p.runs().iter().filter_map(|r| r.graphic.clone()).collect();
                for g in pictures {
                    let record = g.to_record(0);
                    lines.push(format!("{:?} {:?}", &record[..24], g.pict()));
                }
                let runs = p.runs().iter().map(|r| (r.len, &r.format, r.graphic.is_some(), r.leader));
                let runs: Vec<_> = runs.collect();
                lines.push(format!("{n}: {:?} {runs:?} {:?}", p.text(), (&p.format, p.break_before, p.keep)));
            }
        }
        // Auto-Number Footnotes is off in what WriteNow 4 makes of a document without footnotes,
        // which would leave new ones without a number. WriteThen keeps it on.
        doc.numbering.auto_notes |= doc.footnotes.is_empty();
        // WriteNow 4 has 66 until it has laid the page out, and then 65.
        for band in [&mut doc.paper.header, &mut doc.paper.footer] {
            *band = if *band == NOT_MEASURED { Paper::LETTER.header } else { *band };
        }
        lines.push(format!("{:?} {:?}", doc.paper, doc.numbering));
        for footer in [false, true] {
            lines.push(format!("{:?}", doc.pages_mut(footer)));
        }
        lines
    }
}
