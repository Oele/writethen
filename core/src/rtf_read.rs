//! Reading RTF, as WriteNow writes it and as the programs of today do (spec/import.md; RT2, RT3).
//!
//! What a document cannot hold is left out without an error, and damaged files are read as far as
//! they go. Everything read is bounded by the file's own size, but for paragraphs, of which there
//! are at most [`MOST_PARAGRAPHS`].

mod bands;
pub(crate) mod sheet;
pub(crate) mod tables;
mod tokens;

use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;
use std::sync::Arc;

use crate::cluster;
use crate::code_page;
use crate::document::{
    Break, Document, LARGEST_MADE, Numbering, Pages, Paper, Paragraph, Story, Table, special,
};
use crate::format::{
    Alignment, CharFormat, Exact, FontName, Kerning, LineSpacing, ParaFormat, Rgb, Room, Tab, TabKind,
    Underline, VerticalPosition,
};
use crate::formula;
use crate::graphic::Graphic;
use crate::layout::{self, Metrics, Widths};
use crate::mac_roman;
use crate::of_word::table::OfPlace;
use crate::of_word::{Grid, Lines, OfWord, Unseen};
use crate::style;
use crate::table::line;
use crate::units::Twips;
pub(crate) use bands::from_second_page;
#[cfg(test)]
pub(crate) use bands::second_page;
use sheet::Entry;
use tables::{CellDef, Row, RowDef};
use tokens::{Token, Tokens};

/// Groups within groups beyond this many go on with the formats of the last one.
const DEEPEST: usize = 256;
/// What comes after this many paragraphs is left out.
pub(crate) const MOST_PARAGRAPHS: usize = 400_000;
/// Default tab stops this far apart are none: WriteNow writes so.
const NO_TABS: i32 = 31_680;
/// Nothing is farther from anything, in twips: 44 inches.
const FAR: i32 = 63_360;
/// Tab stops in one paragraph.
const MOST_TABS: usize = 64;
/// From the top of a header's or a footer's room to the text: the main text's first line starts this
/// much below the header (P1: 80 points from the paper's top with a header of 65).
const BELOW_BAND: i32 = 300;
/// The least room for one in a file of another program, however small the margin is.
const LEAST_ROOM: i32 = 400;

/// The number of a colour that is the text's own, black.
const NO_COLOR: i32 = -1;
/// The two fonts of signs that WriteNow's documents have, as numbers no font of a file has.
const SYMBOL: i32 = -1;
const DINGBATS: i32 = -2;
/// The names LibreOffice and its relatives go by.
const LIBRE_OFFICE: [&[u8]; 4] = [b"LibreOffice", b"OpenOffice", b"Collabora", b"NeoOffice"];
/// The distance between the lines WriteNow puts around a header's and a footer's text (RT2 bands).
pub(crate) const BLANK: Twips = Twips::points(16);

/// A picture a shell has decoded: four bytes a pixel, row by row from the top.
pub struct Image {
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
}

/// Whether a file is RTF, by how it begins.
pub fn is_rtf(data: &[u8]) -> bool {
    let data = data.strip_prefix(b"\xef\xbb\xbf").unwrap_or(data);
    data.trim_ascii_start().starts_with(b"{\\rtf")
}

/// The PNG and JPEG files in an RTF file, in the order in which [`read`] takes them decoded.
pub fn images(data: &[u8]) -> Vec<Vec<u8>> {
    let mut reader = Reader::new(data, &[], &NoMetrics);
    reader.reads = Reads::Images;
    reader.run();
    reader.found
}

/// Reads an RTF file; None if it is none. `images` are the pictures of [`images`], decoded; those
/// that are missing are left out.
pub fn read(data: &[u8], images: &[Option<Image>], metrics: &dyn Metrics) -> Option<Document> {
    is_rtf(data).then(|| {
        let mut reader = Reader::new(data, images, metrics);
        reader.run();
        reader.document()
    })
}

/// Reads RTF from another program's clipboard: with the styles of a new document, so that what the
/// text looks like counts as set by hand and stays wherever it is pasted.
pub fn read_clipping(data: &[u8], images: &[Option<Image>], metrics: &dyn Metrics) -> Option<Document> {
    is_rtf(data).then(|| {
        let mut reader = Reader::new(data, images, metrics);
        reader.reads = Reads::Clipping;
        reader.run();
        reader.document()
    })
}

/// For [`images`], which lays nothing out.
pub(crate) struct NoMetrics;

impl Metrics for NoMetrics {
    fn advance(&self, _: &CharFormat, _: char) -> f64 {
        0.0
    }
}

/// What a file is read for.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Reads {
    Document,
    Clipping,
    /// The pictures alone, which go into `found`.
    Images,
}

/// How characters look, in RTF's terms.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Chars {
    pub(crate) font: i32,
    /// In half points.
    pub(crate) size: i32,
    pub(crate) bold: bool,
    pub(crate) italic: bool,
    pub(crate) outline: bool,
    pub(crate) shadow: bool,
    pub(crate) strike: bool,
    pub(crate) hidden: bool,
    /// Taken out while changes were tracked: it is not there, as if the change were accepted.
    pub(crate) deleted: bool,
    pub(crate) capitals: bool,
    pub(crate) small_capitals: bool,
    pub(crate) underline: Underline,
    /// Space between letters, in twips.
    pub(crate) expand: i32,
    pub(crate) color: i32,
    /// How far up, in half points; down if negative.
    pub(crate) up: i32,
    /// 1 for superscript, -1 for subscript.
    pub(crate) script: i8,
    pub(crate) style: Option<i32>,
    /// The place of its language in [`Reader::languages`], counted from 1; 0 for the document's.
    pub(crate) language: i32,
    pub(crate) kerning: Kerning,
    /// As [`Exact`] has them, but for the font, which is a number and one more; 0 for none.
    pub(crate) line: u8,
    pub(crate) east_asian: i32,
    pub(crate) east_asian_signs: bool,
}

/// A paragraph's ruler, in RTF's terms.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Para {
    pub(crate) left: i32,
    pub(crate) first: i32,
    pub(crate) right: i32,
    pub(crate) alignment: Alignment,
    pub(crate) spacing: i32,
    /// The spacing is a multiple of a line's height, 240 being one.
    pub(crate) multiple: bool,
    pub(crate) tabs: Rc<Vec<Stop>>,
    /// The next tab stop.
    pub(crate) tab: Stop,
    pub(crate) style: Option<i32>,
    pub(crate) keep: bool,
    pub(crate) keep_next: bool,
    pub(crate) new_page: bool,
    pub(crate) in_table: bool,
    pub(crate) room: Room,
    /// The room above and below is as in a web page, whatever `room` says.
    pub(crate) as_in_web: [bool; 2],
    /// The number of the list that it is an item of, or 0.
    pub(crate) list: i32,
    pub(crate) unseen: Option<Arc<Unseen>>,
}

impl Default for Para {
    fn default() -> Para {
        Para {
            left: 0,
            first: 0,
            right: 0,
            alignment: Alignment::Left,
            spacing: 0,
            multiple: false,
            tabs: Rc::default(),
            tab: Stop::default(),
            style: None,
            keep: false,
            keep_next: false,
            new_page: false,
            in_table: false,
            room: Room::default(),
            as_in_web: [false; 2],
            list: 0,
            unseen: None,
        }
    }
}

/// The room above and below a paragraph as in a web page.
const IN_WEB: Twips = Twips::points(14);

impl Para {
    /// What it says of its lines, if it does.
    fn lines(&self) -> Option<Lines> {
        match self.spacing {
            0 => None,
            n if self.multiple && n > 0 => Some(Lines::Times(n)),
            n => Some(Lines::Twips(n)),
        }
    }

    fn room(&self, in_web: Twips) -> Room {
        let [above, below] = self.as_in_web.map(|web| web.then_some(in_web));
        let Room { above: own_above, below: own_below, .. } = self.room;
        Room { above: above.unwrap_or(own_above), below: below.unwrap_or(own_below), ..self.room }
    }
}

/// A tab stop, and what fills the room before it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Stop {
    at: i32,
    kind: TabKind,
    leader: Option<char>,
}

/// Where a group's text goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Dest {
    Text,
    Skip,
    Fonts,
    Colors,
    /// The style sheet, and a style in it.
    Styles,
    Style,
    Picture,
    /// A drawn object, of which only a picture and text are read, and the name of one of its properties.
    Shape,
    ShapeName,
    /// What a field is to show, and what it showed last.
    Instruction,
    Result,
    /// Text for old programs, with the same in Unicode in it.
    Upr,
    /// What a field of a form has been filled in with.
    Form,
    /// A formula of Word 2007 or later, whose parts are groups within groups.
    Formula,
}

/// What ends with a group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ends {
    Nothing,
    Picture,
    Field,
    Instruction,
    Note,
    /// Text in a drawn object.
    Box,
    /// The number before an item of a list.
    ListNumber,
    /// A formula or a part of one.
    Formula,
    Band {
        footer: bool,
        pages: Pages,
        first: bool,
    },
}

#[derive(Clone, Debug)]
pub(crate) struct State {
    pub(crate) dest: Dest,
    ends: Ends,
    pub(crate) chars: Chars,
    pub(crate) para: Para,
    /// How many characters stand after a `\u` for programs without Unicode.
    fallback: usize,
}

/// A font of the font table.
#[derive(Clone, Debug, Default)]
pub(crate) struct Font {
    pub(crate) name: String,
    /// Bold and italic as part of the font's name.
    pub(crate) bold: bool,
    pub(crate) italic: bool,
    /// Its codes stand for signs: `\fcharset2`.
    pub(crate) signs: bool,
    pub(crate) page: Option<i32>,
}

/// A stretch of text in one format, or a picture.
pub(crate) struct Piece {
    pub(crate) text: String,
    pub(crate) chars: Chars,
    graphic: Option<Arc<Graphic>>,
    pub(crate) of_word: Option<Arc<OfWord>>,
}

/// A paragraph that is read, with what only counts together with its neighbours.
struct Done {
    paragraph: Paragraph,
    keep: bool,
    keep_next: bool,
}

/// A story while it is read.
#[derive(Default)]
pub(crate) struct Builder {
    done: Vec<Done>,
    /// The paragraph being read.
    pub(crate) pieces: Vec<Piece>,
    /// What stands in the text boxes that hang on it.
    boxes: Vec<Paragraph>,
    break_before: Break,
    /// It goes on after a line break: its first line starts where the others do.
    goes_on: bool,
    /// The same, and it is no page that ended.
    after_line: bool,
    /// The list of the paragraph before it, or 0, if the room below that one is as in a web page.
    list: Option<i32>,
    /// The table rows before it, the cells of the row being read, and the paragraphs of the cell.
    rows: Vec<Row>,
    cells: Vec<Story>,
    cell: Vec<Paragraph>,
    /// What is said of the row that the story hangs on, as a note in a cell does: a table of its own has other ones.
    around: RowDef,
}

/// A part of a formula while it is read: its name, its own text, what its parts say, and the signs that its settings
/// name.
#[derive(Default)]
struct Part<'a> {
    name: &'a str,
    text: String,
    parts: Vec<(&'a str, String)>,
    signs: Vec<(&'a str, String)>,
}

/// A picture while it is read.
#[derive(Default)]
struct Picture {
    data: Vec<u8>,
    /// The first of two digits.
    digit: Option<u8>,
    kind: PictureKind,
    size: [i32; 2],
    goal: [i32; 2],
    scale: [Option<i32>; 2],
    /// At the top, left, bottom and right, in twips.
    crop: [i32; 4],
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum PictureKind {
    /// QuickDraw's.
    Pict,
    /// PNG or JPEG.
    Image,
    #[default]
    Unknown,
}

/// A header or footer that applies from its marker on; those of a title page's section but its own
/// from the second page on.
#[derive(Clone)]
pub(crate) struct Band {
    pub footer: bool,
    pub pages: Pages,
    pub story: Story,
}

/// A section's page, in twips.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Section {
    pub(crate) size: [i32; 2],
    pub(crate) left: i32,
    pub(crate) right: i32,
    pub(crate) gutter: i32,
    /// What of the right margin is the binding margin there, in a file of WriteThen that says it.
    pub(crate) outer: Option<i32>,
    pub(crate) top: Option<i32>,
    pub(crate) bottom: Option<i32>,
    /// From the paper's edge to the header and the footer.
    pub(crate) header: i32,
    pub(crate) footer: i32,
    /// In a file of WriteThen: the margins and these are as in the file of Word that the document was opened from.
    pub(crate) like_word: bool,
    /// The same of its tab stops, which can be beyond the end of the lines.
    pub(crate) tabs_of_word: bool,
    pub(crate) columns: i32,
    pub(crate) gap: i32,
    pub(crate) title_page: bool,
    pub(crate) starts: Break,
    pub(crate) first_page: i32,
    /// Which of the printer's trays has the paper of the first page, and that of the others.
    pub(crate) trays: [Option<u16>; 2],
    pub(crate) grid: Option<Grid>,
}

impl Default for Section {
    fn default() -> Section {
        Section {
            size: [12240, 15840],
            left: 1800,
            right: 1800,
            gutter: 0,
            outer: None,
            top: None,
            bottom: None,
            header: 720,
            footer: 720,
            like_word: false,
            tabs_of_word: false,
            columns: 1,
            // What WriteNow takes when nothing is said (RT2 page).
            gap: 360,
            title_page: false,
            starts: Break::Page,
            first_page: 1,
            trays: [None; 2],
            grid: None,
        }
    }
}

/// Which edge a line's words are about: one of a cell's (top, right, bottom, left) or of the row's,
/// after which come the level and the upright lines between its cells.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Edge {
    None,
    Cell(usize),
    Row(usize),
}

pub(crate) struct Reader<'a> {
    tokens: Tokens<'a>,
    images: &'a [Option<Image>],
    metrics: &'a dyn Metrics,
    pub(crate) reads: Reads,
    found: Vec<Vec<u8>>,
    /// How many images there have been.
    seen: usize,
    pub(crate) state: State,
    pub(crate) stack: Vec<State>,
    /// Open groups beyond the deepest.
    over: usize,
    /// The last thing read was `\*`: a destination that may be skipped.
    starred: bool,
    /// Characters still to skip after a `\u`, and the first half of one of two units.
    skip: usize,
    half: Option<u16>,
    /// The first bytes of a character of several.
    begun: Vec<u8>,
    page: i32,
    /// LibreOffice leaves out of the text what its style says.
    pub(crate) inherits: bool,
    /// WriteThen wrote it.
    pub(crate) ours: bool,
    /// WriteNow wrote it.
    of_writenow: bool,
    /// Characters stay what they are, also those that Mac OS Roman lacks: a .docx has a text of today.
    pub(crate) literal: bool,
    /// What is read is in a text box.
    pub(crate) in_box: bool,
    pub(crate) default_font: i32,
    pub(crate) default_tab: i32,
    /// The room above and below a paragraph as in a web page, where the file says that it is another than usual.
    pub(crate) in_web: Twips,
    pub(crate) facing: bool,
    /// On even pages the margins change places.
    pub(crate) mirrored: bool,
    /// Letters are as wide as their font has them, not in whole points.
    pub(crate) fractional: bool,
    pub(crate) first_note: i32,
    /// The document's section settings, the present section's and the first one's.
    document: Section,
    pub(crate) section: Section,
    first_section: Option<Section>,
    new_section: bool,
    pub(crate) fonts: BTreeMap<i32, Font>,
    font: Option<i32>,
    name: String,
    pub(crate) colors: Vec<Option<Rgb>>,
    /// The languages that text is in which has one of its own, by their names in Word.
    pub(crate) languages: Vec<FontName>,
    /// What there is at the text that is being read, in a document of Word.
    pub(crate) of_word: Option<Arc<OfWord>>,
    /// The line spacing in the file, by the document's number of the style that has it, and in text how often.
    pub(crate) lines_of_styles: BTreeMap<u8, Lines>,
    pub(crate) lines_of_text: BTreeMap<Lines, usize>,
    /// The styles that keep a paragraph with the next one, keep all of it on one page or begin a page.
    pub(crate) keeps_of_styles: BTreeMap<u8, [bool; 3]>,
    /// Where tab stops are and how wide indents are in the file, and how often.
    pub(crate) places: BTreeMap<i32, usize>,
    color: [Option<i32>; 3],
    pub(crate) entries: Vec<Entry<'a>>,
    /// The document's numbers of the file's styles, of characters or not, and their places in
    /// `entries`; and the next free number.
    numbers: HashMap<(bool, i32), (u8, usize)>,
    next_number: u8,
    /// The body, and a header, footer or footnote on top of it.
    stories: Vec<Builder>,
    pub(crate) paragraphs: usize,
    pub(crate) notes: Vec<Story>,
    bands: Vec<Band>,
    /// How many bands apply from the start of the next text.
    waiting: Vec<bool>,
    later: Vec<Band>,
    /// Those of sections that start where the one before ends, and their numbers.
    flowing: Vec<(bool, usize)>,
    /// How many of those with text there was no page for.
    pub(crate) lost_bands: usize,
    /// Rows of tables that are longer than a page, and so are text here.
    pub(crate) tall_rows: usize,
    /// Whether there were letters that no page can hold.
    pub(crate) too_large: bool,
    /// The format of a `\chftn` in the text that a note may follow.
    reference: Option<Chars>,
    pub(crate) fields: Vec<Option<char>>,
    instruction: String,
    /// What its first letter looks like.
    looks: Chars,
    /// Whether the box of a form is ticked, 1 if it is.
    ticked: Option<i32>,
    shape_name: String,
    /// The parts of a formula that are open, the outermost first.
    formula: Vec<Part<'a>>,
    picture: Option<Picture>,
    pub(crate) row: RowDef,
    cell: CellDef,
    edge: Edge,
    formats: HashMap<Chars, CharFormat>,
}

/// Line spacing in twips as RTF has it: at least, or exactly if it is less than 0.
fn in_twips(n: i32) -> LineSpacing {
    let twips = quarter(n.saturating_abs().clamp(20, 10_000));
    if n < 0 { LineSpacing::Fixed(twips) } else { LineSpacing::Flexible(twips) }
}

/// The line spacing for text whose tallest letters are in this format: WriteNow's is in points.
pub(crate) fn spaced(lines: Lines, format: &CharFormat, metrics: &dyn Metrics) -> LineSpacing {
    let lines = match lines {
        Lines::Times(lines) => lines,
        Lines::Twips(n) => return in_twips(n),
    };
    if lines <= 240 {
        return LineSpacing::Flexible(Twips::points(1));
    }
    let (up, down) = metrics.vertical(format);
    // A font that is not there has no height.
    let line = if up + down > 0.0 { up + down } else { f64::from(format.size) * 1.2 };
    let points = line * f64::from(lines.min(2400)) / 240.0;
    LineSpacing::Flexible(Twips::quarter_points((points * 4.0).round() as i32))
}

impl<'a> Reader<'a> {
    pub(crate) fn new(data: &'a [u8], images: &'a [Option<Image>], metrics: &'a dyn Metrics) -> Reader<'a> {
        let chars = plain(0);
        let generator = tokens::generator(data);
        Reader {
            tokens: Tokens::new(data),
            images,
            metrics,
            reads: Reads::Document,
            found: Vec::new(),
            seen: 0,
            state: State { dest: Dest::Text, ends: Ends::Nothing, chars, para: Para::default(), fallback: 1 },
            stack: Vec::new(),
            over: 0,
            starred: false,
            skip: 0,
            half: None,
            begun: Vec::new(),
            page: 1252,
            inherits: LIBRE_OFFICE.iter().any(|name| generator.starts_with(name)),
            ours: generator.starts_with(b"WriteThen"),
            of_writenow: data.starts_with(b"{\\rtf0"),
            literal: false,
            in_box: false,
            default_font: 0,
            default_tab: 720,
            in_web: IN_WEB,
            facing: false,
            mirrored: false,
            fractional: false,
            first_note: 1,
            document: Section::default(),
            section: Section::default(),
            first_section: None,
            new_section: false,
            fonts: BTreeMap::new(),
            font: None,
            name: String::new(),
            colors: Vec::new(),
            languages: Vec::new(),
            of_word: None,
            lines_of_styles: BTreeMap::new(),
            lines_of_text: BTreeMap::new(),
            keeps_of_styles: BTreeMap::new(),
            places: BTreeMap::new(),
            color: [None; 3],
            entries: Vec::new(),
            numbers: HashMap::new(),
            next_number: style::TABLE + 1,
            stories: vec![Builder::default()],
            paragraphs: 0,
            notes: Vec::new(),
            bands: Vec::new(),
            waiting: Vec::new(),
            flowing: Vec::new(),
            later: Vec::new(),
            lost_bands: 0,
            tall_rows: 0,
            too_large: false,
            reference: None,
            fields: Vec::new(),
            instruction: String::new(),
            looks: chars,
            ticked: None,
            shape_name: String::new(),
            formula: Vec::new(),
            picture: None,
            row: RowDef::default(),
            cell: CellDef::default(),
            edge: Edge::None,
            formats: HashMap::new(),
        }
    }

    fn run(&mut self) {
        while let Some(token) = self.tokens.next() {
            if self.skip > 0 && !matches!(token, Token::Open | Token::Close) {
                self.skip -= 1;
                continue;
            }
            let starred = std::mem::take(&mut self.starred);
            match token {
                Token::Open => self.open(),
                Token::Close => {
                    if !self.close() {
                        break;
                    }
                }
                Token::Word(word, n) => self.word(word, n, starred),
                Token::Symbol(b) => self.symbol(b),
                Token::Byte(b) => self.byte(b),
                Token::Data(data) => {
                    if let (Dest::Picture, Some(p)) = (self.state.dest, &mut self.picture) {
                        p.data.extend_from_slice(data);
                    }
                }
            }
            if self.paragraphs > MOST_PARAGRAPHS {
                break;
            }
        }
        self.over = 0;
        while !self.stack.is_empty() {
            self.close();
        }
    }

    // Groups.

    fn open(&mut self) {
        (self.skip, self.half) = (0, None);
        if self.stack.len() >= DEEPEST {
            self.over += 1;
            return;
        }
        self.stack.push(self.state.clone());
        self.state.ends = Ends::Nothing;
        if self.state.dest == Dest::Styles {
            self.state.dest = Dest::Style;
            self.entries.push(Entry::default());
        }
    }

    /// Ends a group. False when it was the outermost: whatever follows is no part of the document.
    fn close(&mut self) -> bool {
        (self.skip, self.half) = (0, None);
        if self.over > 0 {
            self.over -= 1;
            return true;
        }
        match self.state.ends {
            Ends::Nothing => {}
            Ends::Picture => self.end_picture(),
            Ends::Instruction => self.end_instruction(),
            Ends::Formula => self.end_formula(),
            Ends::Field => {
                if let Some(Some(c)) = self.fields.pop() {
                    // There was no result to take its place.
                    self.state.dest = Dest::Text;
                    self.piece(c, self.state.chars);
                }
            }
            Ends::Note => {
                let story = self.end_story();
                self.notes.push(story);
            }
            Ends::ListNumber => self.end_list_number(),
            Ends::Box => {
                let story = self.end_story();
                if story.shows() {
                    self.builder().boxes.extend(story.paragraphs);
                }
            }
            Ends::Band { footer, pages, first } => self.end_band(footer, pages, first),
        }
        if self.stack.len() == 1 && self.stories.len() == 1 {
            // The last paragraph needs no end of its own.
            self.end_text();
        }
        let Some(before) = self.stack.pop() else { return false };
        match (self.state.dest, before.dest) {
            (Dest::Fonts, _) => self.end_font(),
            (Dest::Styles, dest) if dest != Dest::Styles => self.number_styles(),
            _ => {}
        }
        self.state = before;
        !self.stack.is_empty()
    }

    /// The text of a group goes somewhere else, or nowhere.
    fn to(&mut self, dest: Dest) {
        self.state.dest = dest;
    }

    // Characters.

    fn byte(&mut self, b: u8) {
        if self.state.dest == Dest::Skip {
            return;
        }
        if let (Dest::Picture, Some(p)) = (self.state.dest, &mut self.picture) {
            if let Some(d) = char::from(b).to_digit(16) {
                match p.digit.take() {
                    Some(first) => p.data.push(first << 4 | d as u8),
                    None => p.digit = Some(d as u8),
                }
            }
            return;
        }
        let dest = self.state.dest;
        let font = if dest == Dest::Fonts { self.font } else { Some(self.state.chars.font) };
        let page = font.and_then(|n| self.fonts.get(&n)).and_then(|f| f.page).unwrap_or(self.page);
        if let Some(&first) = self.begun.first() {
            let goes_on = code_page::goes_on(page, b);
            self.begun.extend(goes_on.then_some(b));
            if goes_on && self.begun.len() < code_page::length(page, first) {
                return;
            }
            let bytes = std::mem::take(&mut self.begun);
            self.put(code_page::decode_all(page, &bytes));
            if goes_on {
                return;
            }
        }
        if dest == Dest::Text && b > b' ' && self.signs(self.state.chars.font).is_some() {
            return self.sign(b, self.state.chars.font);
        }
        if code_page::length(page, b) > 1 {
            return self.begun.push(b);
        }
        self.put(code_page::decode(page, b));
    }

    /// Whether a font has signs for its codes, and which of a WriteNow document's fonts has the same.
    fn signs(&self, font: i32) -> Option<i32> {
        let font = self.fonts.get(&font)?;
        font_of_signs(&font.name)
            .or_else(|| (font.signs || !self.ours && code_page::is_of_signs(&font.name)).then_some(0))
    }

    /// The sign a font of signs has for a code. WriteNow's documents keep the character with that code
    /// in Symbol and Zapf Dingbats (SY1); of other fonts' signs only some are in these too, and most
    /// of the rest stand before the items of a list.
    fn sign(&mut self, code: u8, font: i32) {
        let name = self.fonts.get(&font).map_or("", |f| &f.name);
        // Word's Unicode codes for signs are Symbol's unless the font says otherwise.
        let is_symbol = self.signs(font).is_none() && code_page::sign_in(name, code).is_none();
        let name = if is_symbol { "Symbol" } else { name }.to_owned();
        self.sign_of(code, &name);
    }

    /// The sign that the font of this name has for a code.
    fn sign_of(&mut self, code: u8, name: &str) {
        let chars = self.state.chars;
        if let Some(font) = font_of_signs(name) {
            return self.piece(mac_roman::decode_byte(code), Chars { font, ..chars });
        }
        // An apostrophe looks like the letters before it.
        let before = self.builder().pieces.last().map(|p| p.chars.font);
        let before = before.filter(|&font| font >= 0 && self.signs(font).is_none());
        let font = before.unwrap_or(self.default_font);
        self.letter(code_page::sign_in(name, code).unwrap_or('•'), Chars { font, ..chars });
    }

    /// A unit of UTF-16.
    fn unit(&mut self, n: i32) {
        self.skip = self.state.fallback;
        let unit = n as u16;
        let c = match (self.half.take(), unit) {
            (_, 0xd800..=0xdbff) => {
                self.half = Some(unit);
                return;
            }
            (Some(half), 0xdc00..=0xdfff) => {
                char::decode_utf16([half, unit]).next().and_then(Result::ok).unwrap_or('\u{fffd}')
            }
            _ => char::from_u32(u32::from(unit)).unwrap_or(char::REPLACEMENT_CHARACTER),
        };
        match c {
            // Where Word keeps the codes of fonts of signs.
            '\u{f020}'..='\u{f0ff}' if self.state.dest == Dest::Text => {
                self.sign(c as u8, self.state.chars.font);
            }
            c => self.put(c),
        }
    }

    pub(crate) fn put(&mut self, c: char) {
        self.put_in(c, self.state.chars);
    }

    fn put_in(&mut self, c: char, chars: Chars) {
        match self.state.dest {
            // As TextEdit writes `\line`.
            Dest::Text if matches!(c, '\u{2028}' | '\u{2029}') => return self.word("line", None, false),
            Dest::Text => {}
            Dest::Fonts if c == ';' => return self.end_font(),
            Dest::Fonts => return push_some(&mut self.name, c),
            Dest::Colors if c == ';' => return self.end_color(),
            Dest::Style => {
                if let Some(entry) = self.entries.last_mut().filter(|e| !e.ended) {
                    if c == ';' {
                        entry.ended = true;
                    } else {
                        push_some(&mut entry.name, c);
                    }
                }
                return;
            }
            Dest::Instruction => {
                if self.instruction.trim_start().is_empty() {
                    self.looks = chars;
                }
                return push_some(&mut self.instruction, c);
            }
            Dest::ShapeName => return push_some(&mut self.shape_name, c),
            Dest::Formula => {
                if let Some(part) = self.formula.last_mut() {
                    push_some(&mut part.text, c);
                }
                return;
            }
            Dest::Result => {
                // The field stands where its last result did, and looks the same.
                if let Some(c) = self.fields.last_mut().and_then(Option::take) {
                    self.piece(c, chars);
                }
                return;
            }
            _ => return,
        }
        // Control characters mean nothing, but a WriteNow document can have them; the model has uses of its
        // own for private ones.
        let private =
            if self.literal { special::is_private(c) } else { ('\u{e000}'..='\u{f8fe}').contains(&c) };
        let control = c.is_control() && c != '\t' && (!self.ours || matches!(c, '\0' | '\r' | '\n'));
        if private || control {
            return;
        }
        if (chars.capitals || chars.small_capitals) && c.is_lowercase() {
            let size = if chars.capitals { chars.size } else { small(chars.size) };
            let chars = Chars { size, ..chars };
            return c.to_uppercase().for_each(|c| self.letter(c, chars));
        }
        self.letter(c, chars);
    }

    /// A character of a .docx, which has codes in the place of letters where the font has signs, or something
    /// that is none.
    pub(crate) fn put_text(&mut self, c: char) {
        let chars = self.state.chars;
        let own = self.signs(chars.font);
        let code = match c {
            '\u{f020}'..='\u{f0ff}' => c as u8,
            '!'..='~' if own.is_some() => c as u8,
            c if special::is_private(c) => return self.piece(c, chars),
            c => return self.put(c),
        };
        let name = self.fonts.get(&chars.font).map_or("", |f| &f.name);
        match (own, code_page::sign_in(name, code)) {
            (Some(own), _) if own < 0 => {
                self.piece(mac_roman::decode_byte(code), Chars { font: own, ..chars })
            }
            (_, Some(sign)) => self.letter(sign, Chars { font: self.default_font, ..chars }),
            // Only its font can show it.
            _ => self.piece(c, chars),
        }
    }

    /// Puts a character in the paragraph as it is, or as the letter that stands for it in a font of signs.
    fn letter_as_is(&mut self, c: char, chars: Chars) {
        let name = self.fonts.get(&chars.font).map_or("", |f| &f.name);
        if name == "Chicago"
            && let Some(code) = mac_roman::in_chicago(c)
        {
            return self.piece(code, chars);
        }
        let (c, font) = match self.signs(chars.font) {
            None => (c, chars.font),
            Some(own) if own < 0 => match mac_roman::letter_of(name, c) {
                Some(letter) => (letter, own),
                // A letter that would be shown as another sign.
                None if mac_roman::shown_in(name, c) != c => (c, self.default_font),
                None => (c, own),
            },
            Some(_) => (c, self.default_font),
        };
        self.piece(c, Chars { font, ..chars });
    }

    /// Puts a paragraph after the ones that have been read.
    pub(crate) fn put_paragraph(&mut self, mut paragraph: Paragraph) {
        paragraph.end_with_mark();
        if self.in_cell() {
            // Its ruler was one between the margins of the page, and its style that of the main text.
            let ((left, right), ((of_cell, at_right), _)) = (self.origin(), self.width(true));
            let format = &mut paragraph.format;
            let left = quarter(left) - quarter(of_cell);
            for at in [&mut format.left_margin, &mut format.first_line] {
                *at = (*at - left).max(Twips(0));
            }
            format.right_margin = (format.right_margin - quarter(right) + quarter(at_right)).max(Twips(0));
            format.tabs.iter_mut().for_each(|tab| tab.position -= left);
            // The cell is as wide as it is, and not as the page.
            let end = self.cell_width().map_or(Twips(FAR), |width| width - format.right_margin);
            format.tabs.retain(|tab| tab.position > Twips(0) && tab.position <= end);
            if format.style == 0 {
                format.style = self.paragraph_style(None, true);
            }
            return self.builder().cell.push(paragraph);
        }
        self.builder().done.push(Done { paragraph, keep: false, keep_next: false });
    }

    /// Puts a character in the paragraph, in a font of signs if a WriteNow document has it only there:
    /// α is the `a` of Symbol (SY1). What WriteThen wrote is as it was in the document.
    fn letter(&mut self, c: char, chars: Chars) {
        if self.literal {
            return self.letter_as_is(c, chars);
        }
        if self.ours {
            let chicago = self.fonts.get(&chars.font).is_some_and(|f| f.name == "Chicago");
            return self.piece(mac_roman::in_chicago(c).filter(|_| chicago).unwrap_or(c), chars);
        }
        self.take_back_sign(c, chars);
        let c = match c {
            '\u{2000}'..='\u{200a}' | '\u{202f}' | '\u{205f}' | '\u{3000}' => ' ',
            '\u{2010}' | '\u{2011}' => '-',
            // Between two emoji it makes one of them, and in some scripts it shapes the letters.
            '\u{200c}' | '\u{200d}' if self.last_char().is_some_and(|before| before >= '\u{300}') => c,
            '\u{200b}'..='\u{200f}' | '\u{2060}' | '\u{feff}' => return,
            c => c,
        };
        if let Some(code) = mac_roman::in_chicago(c)
            && self.fonts.get(&chars.font).is_some_and(|f| f.name == "Chicago")
        {
            return self.piece(code, chars);
        }
        // ✈ behind a joiner is what somebody does, not a sign.
        if mac_roman::encode_char(c).is_none()
            && self.last_char() != Some('\u{200d}')
            && let Some((font, code)) = mac_roman::sign(c)
        {
            let font = if font == "Symbol" { SYMBOL } else { DINGBATS };
            return self.piece(code, Chars { font, ..chars });
        }
        // Letters in a font that has none are shown in another one.
        let font = match self.signs(chars.font) {
            Some(own) if own < 0 && (c <= ' ' || matches!(c, '\u{a0}' | special::SOFT_HYPHEN)) => own,
            Some(_) => self.default_font,
            None => chars.font,
        };
        self.piece(c, Chars { font, ..chars });
    }

    /// The last character put in the paragraph.
    fn last_char(&mut self) -> Option<char> {
        self.builder().pieces.last()?.text.chars().next_back()
    }

    /// If the last character was put in a font of signs and `c` goes on with it, such as an accent on α, a
    /// skin tone or what says that ❤ is an emoji: puts it in the text's own font as what it is.
    fn take_back_sign(&mut self, c: char, chars: Chars) {
        let Some(last) = self.builder().pieces.last_mut().filter(|_| c >= '\u{300}') else { return };
        let name = match last.chars.font {
            SYMBOL => "Symbol",
            DINGBATS => "Zapf Dingbats",
            _ => return,
        };
        let Some(sign) = last.text.chars().next_back().map(|letter| mac_roman::shown_in(name, letter)) else {
            return;
        };
        if cluster::is_edge(&String::from_iter([sign, c]), sign.len_utf8()) {
            return;
        }
        last.text.pop();
        if last.text.is_empty() {
            self.builder().pieces.pop();
        }
        self.piece(sign, chars);
    }

    /// Puts a character, or something that is none, in the paragraph.
    fn piece(&mut self, c: char, chars: Chars) {
        if self.state.dest == Dest::Skip || self.reads == Reads::Images {
            return;
        }
        // A note whose mark was taken out has a place all the same.
        if chars.deleted && c != special::FOOTNOTE {
            return;
        }
        let chars = Chars { capitals: false, small_capitals: false, ..chars };
        self.begin(chars);
        let of_word = self.of_word.clone();
        let builder = self.builder();
        match builder.pieces.last_mut() {
            Some(last) if last.chars == chars && last.graphic.is_none() && last.of_word == of_word => {
                cluster::push(&mut last.text, c)
            }
            _ => builder.pieces.push(Piece { text: c.into(), chars, graphic: None, of_word }),
        }
    }

    /// A `\chftn` in the text without a note is a note's number that stands there by itself (PA1
    /// notenum-text).
    fn end_reference(&mut self) {
        if let Some(chars) = self.reference.take() {
            self.piece(special::FOOTNOTE_NUMBER, chars);
        }
    }

    /// Before anything is put in a paragraph: a new section starts, and the headers and footers it
    /// has get their markers.
    fn begin(&mut self, chars: Chars) {
        if self.stories.len() > 1 {
            return;
        }
        self.end_reference();
        if self.first_section.is_none() {
            self.first_section = Some(self.section);
        }
        if std::mem::take(&mut self.new_section) && self.section.starts != Break::None {
            let starts = self.section.starts;
            if !self.builder().rows.is_empty() || self.builder().break_before != Break::None {
                self.end_nothing();
            }
            if !self.builder().done.is_empty() {
                self.builder().break_before = starts;
            }
        }
        for footer in std::mem::take(&mut self.waiting) {
            let c = if footer { special::FOOTER } else { special::HEADER };
            // Beside raised text one that is not would make the line higher.
            let chars = if self.ours { chars } else { Chars { up: 0, script: 0, ..chars } };
            self.builder().pieces.push(Piece { text: c.into(), chars, graphic: None, of_word: None });
        }
    }

    pub(crate) fn builder(&mut self) -> &mut Builder {
        self.stories.last_mut().expect("the body stays")
    }

    pub(crate) fn in_body(&self) -> bool {
        self.stories.len() == 1
    }

    // Paragraphs.

    /// Whether what is read is in a table's cell.
    pub(crate) fn in_cell(&self) -> bool {
        let builder = self.stories.last().expect("the body stays");
        self.state.para.in_table || !builder.cells.is_empty() || !builder.cell.is_empty()
    }

    pub(crate) fn end_paragraph(&mut self) {
        if self.reads == Reads::Images {
            return;
        }
        let chars = Chars { capitals: false, small_capitals: false, ..self.state.chars };
        self.begin(chars);
        self.paragraphs += 1;
        let in_cell = self.in_cell();
        let pieces = std::mem::take(&mut self.builder().pieces);
        let mut para = self.state.para.clone();
        if std::mem::take(&mut self.builder().goes_on) {
            (para.first, para.new_page) = (0, false);
            (para.room.above, para.as_in_web[0]) = (Twips(0), false);
        }
        self.room_in_web(&mut para, in_cell);
        let tallest = pieces.iter().map(|p| p.chars).max_by_key(|c| c.size).unwrap_or(chars);
        let paper = self.paper_here();
        let mark = self.format(self.readable(chars, paper));
        let mut format = self.ruler(&para, in_cell);
        if self.literal {
            self.count_places(&para);
        }
        if let Some(lines) = para.lines() {
            *self.lines_of_text.entry(lines).or_default() += 1;
            if let Lines::Times(_) = lines {
                format.line_spacing = spaced(lines, &self.format(tallest), self.metrics);
            }
        }
        format.style = self.paragraph_style(para.style, in_cell);
        if !in_cell && let Some(beyond) = self.beyond_the_lines(&mut format, &para) {
            let unseen = para.unseen.get_or_insert_default();
            Arc::make_mut(unseen).1 = Some(beyond);
        }
        let mut made = Vec::with_capacity(pieces.len());
        for piece in pieces {
            let format = self.format(self.readable(piece.chars, paper));
            made.push((piece.text, format, piece.graphic, piece.of_word));
        }
        let mut paragraph = Paragraph::from_word(made, mark, format);
        paragraph.unseen = para.unseen.take();
        if para.tabs.iter().any(|t| t.leader.is_some()) && paragraph.text().contains('\t') {
            self.fill_tabs(&mut paragraph, &para, in_cell);
        }
        paragraph.same_in_word = std::mem::take(&mut self.builder().after_line) && self.literal;
        if in_cell {
            let keeps = [para.keep_next, para.keep];
            paragraph.keeps_in_word = (self.literal && keeps != [false; 2]).then_some(keeps);
            self.builder().cell.push(paragraph);
            return self.put_boxes();
        }
        // The table stays on its page if the text below it begins another one.
        if self.literal && para.new_page && self.in_body() {
            self.end_rows();
        }
        if !self.builder().rows.is_empty() {
            paragraph = self.end_table(paragraph);
        }
        if self.in_body() {
            let new_page = para.new_page && !self.builder().done.is_empty();
            let breaks = std::mem::take(&mut self.builder().break_before);
            paragraph.break_before = if breaks == Break::None && new_page { Break::Page } else { breaks };
        }
        self.builder().done.push(Done { paragraph, keep: para.keep, keep_next: para.keep_next });
        self.put_boxes();
    }

    /// Word puts what stands at the right of a tab stop beyond the end of the lines out there, as often in headers whose
    /// page has other margins than the usual ones. In a document here a tab does not go so far: the stop is at the end
    /// of the lines. Returns where that is, and where the file has it.
    fn beyond_the_lines(&self, format: &mut ParaFormat, para: &Para) -> Option<(Twips, i32)> {
        let is_own = self.ours && !self.first_section.unwrap_or(self.section).tabs_of_word;
        if !self.literal || is_own {
            return None;
        }
        let ((left, _), width) = self.width(false);
        let end = crate::docx::end_of_lines(width, format);
        let near = format.tabs.iter().take_while(|tab| tab.position < end).count();
        let stop =
            format.tabs.get_mut(near).filter(|tab| tab.position > end && tab.kind == TabKind::Right)?;
        let there =
            para.tabs.iter().map(|t| t.at).find(|at| quarter(left.saturating_add(*at)) == stop.position)?;
        stop.position = end;
        Some((end, left.saturating_add(there)))
    }

    /// There is no room in a web page above what a page or a cell begins with, and none between the items of a list.
    fn room_in_web(&mut self, para: &mut Para, in_cell: bool) {
        if self.in_web != IN_WEB {
            return;
        }
        let builder = self.builder();
        let is_first = match in_cell {
            true => builder.cell.is_empty(),
            false => builder.done.is_empty() && builder.rows.is_empty(),
        };
        let before = builder.list.take().filter(|_| !is_first && (in_cell || builder.rows.is_empty()));
        let is_next_item = para.list != 0 && before == Some(para.list);
        if para.as_in_web[0] && (is_first || is_next_item) {
            (para.room.above, para.as_in_web[0]) = (Twips(0), false);
            let before = match in_cell {
                true => builder.cell.last_mut(),
                false => builder.done.last_mut().map(|done| &mut done.paragraph),
            };
            before.into_iter().for_each(|before| before.format.room.below = Twips(0));
        }
        builder.list = para.as_in_web[1].then_some(para.list);
    }

    /// Ends a paragraph that goes on below: there is no room between its parts.
    fn end_line(&mut self) {
        let para = &mut self.state.para;
        let below = (std::mem::take(&mut para.room.below), std::mem::take(&mut para.as_in_web[1]));
        self.end_paragraph();
        let para = &mut self.state.para;
        (para.room.below, para.as_in_web[1]) = below;
        self.builder().goes_on = true;
    }

    /// The text of a box stands behind the paragraph that it hangs on, as in a .docx.
    fn put_boxes(&mut self) {
        for paragraph in std::mem::take(&mut self.builder().boxes) {
            self.put_paragraph(paragraph);
        }
    }

    /// How wide its text is, with Fractional Widths if the document has them.
    fn widths(&self) -> Widths<&'a dyn Metrics> {
        Widths::new(self.metrics, self.fractional)
    }

    /// In RTF a leader belongs to a tab stop, in a WriteNow document to a tab (LD1): each tab gets the
    /// one of the stop it goes to.
    fn fill_tabs(&self, paragraph: &mut Paragraph, para: &Para, in_cell: bool) {
        let (origin, width) = self.width(in_cell);
        let width = if in_cell { self.cell_width().unwrap_or(width) } else { width };
        let stops = layout::stops_in_word(paragraph, &self.widths(), width);
        let beyond = paragraph.unseen.as_ref().and_then(|unseen| unseen.1);
        let leader = |stop: Twips| {
            let to = para.tabs.iter().find(|t| match beyond {
                Some((here, there)) if stop == here => origin.0.saturating_add(t.at) == there,
                _ => quarter(origin.0.saturating_add(t.at)) == stop,
            });
            to.and_then(|t| t.leader)
        };
        let filled = stops.into_iter().filter_map(|(at, stop)| Some((at, leader(stop?)?)));
        paragraph.set_leaders(&filled.collect::<Vec<_>>());
    }

    /// How wide the text on a page can be, in twips.
    pub(crate) fn text_width(&self) -> i32 {
        let (left, right) = self.origin();
        (self.paper().column_width().0 - left - right).max(20)
    }

    /// How wide the text of the cell being read is, if the row says so.
    fn cell_width(&self) -> Option<Twips> {
        let at = self.stories.last().map_or(0, |b| b.cells.len());
        let left =
            at.checked_sub(1).map_or(Some(self.row.left), |k| self.row.cells.get(k).map(|c| c.right))?;
        let mut right = self.row.cells.get(at)?.right;
        for cell in self.row.cells[at + 1..].iter().take_while(|c| c.goes_across) {
            right = right.max(cell.right);
        }
        // The cells share the line between them.
        let points = (right - left + 10).div_euclid(20) + 1 - 2 * crate::table::INSET as i32;
        Some(Twips::points(points.max(1)))
    }

    /// How high each note is that belongs to what is in these rows, the last that were read.
    fn heights_of_notes(&self, rows: &[tables::Row], paper: &Paper) -> Vec<f64> {
        let count: usize = rows.iter().flat_map(|row| &row.cells).map(Story::notes).sum();
        let footnotes = self.notes[self.notes.len().saturating_sub(count)..].to_vec();
        if footnotes.is_empty() {
            return Vec::new();
        }
        let of_them = Document { footnotes, paper: *paper, ..Document::default() };
        crate::print::note_heights(&of_them, self.metrics).iter().map(|lines| lines.iter().sum()).collect()
    }

    /// Turns the rows that were read into tables; the last stands before `paragraph`, the others
    /// before empty ones that hardly show.
    fn end_table(&mut self, mut paragraph: Paragraph) -> Paragraph {
        let rows = std::mem::take(&mut self.builder().rows);
        if !self.in_body() && !self.ours && (!self.literal || self.in_box) {
            // A table in a header or a note of RTF is text, as in WriteNow. In WriteThen's own files it is
            // what the document had there (PA1 table-head), and in a .docx a table too, but in a text box.
            for mut p in rows.into_iter().flat_map(|r| r.cells).flat_map(|c| c.paragraphs) {
                p.end_with_mark();
                self.builder().done.push(Done { paragraph: p, keep: false, keep_next: false });
            }
            return paragraph;
        }
        // Where the rows start, from the text's margin.
        let left = rows.iter().map(|r| r.def.left).min().unwrap_or(0);
        let alignment = rows.first().and_then(|r| r.def.alignment);
        let paper = self.paper();
        // Its own are as the document had them.
        let is_own = self.ours && rows.iter().all(|r| r.def.of_word.is_none());
        let like_word = rows.first().map_or([None; 2], |r| r.def.like_word);
        let [has_own_width, has_own_place] = like_word.map(|like_word| self.ours && like_word.is_none());
        let [width_here, place_here] = like_word.map(|here| here.filter(|here| *here != 1));
        let width = match width_here {
            _ if has_own_width => tables::WIDEST,
            Some(width) => width.clamp(1, tables::WIDEST),
            None => (paper.column_width().0 - 2 * self.origin().0) / 20,
        };
        let window =
            if is_own { tables::LONGEST } else { crate::paginate::PageFrame::of(&paper).window() as i32 };
        let notes = if is_own { Vec::new() } else { self.heights_of_notes(&rows, &paper) };
        // Where the file says how wide it is here, it is no wider.
        let beyond = if width_here.is_some() { 0 } else { tables::BEYOND };
        let parts = tables::build(rows, [width, beyond, window], &notes, self.ours, &self.widths());
        let mut parts = parts.into_iter().peekable();
        while let Some(part) = parts.next() {
            match part {
                tables::Part::Table(mut table) if parts.peek().is_none() => {
                    self.place(&mut table, left, alignment, has_own_place, place_here);
                    paragraph.table_before = Some(Box::new(table));
                }
                tables::Part::Table(mut table) => {
                    self.place(&mut table, left, alignment, has_own_place, place_here);
                    let mut between = self.between();
                    between.table_before = Some(Box::new(table));
                    self.done(between);
                }
                tables::Part::Text(paragraphs) => {
                    self.tall_rows += 1;
                    let origin = quarter(self.origin().0);
                    let has_more = self.default_tab < NO_TABS && !self.ours;
                    let (room, every) = (self.width(true).0.0, self.default_tab.max(100));
                    let is_filled = |tab: &Tab| {
                        let nth = (tab.position.0 - room + 2).div_euclid(every);
                        tab.kind == TabKind::Left && tab.position == quarter(room + nth * every)
                    };
                    // The page break before the table is that of its first line now.
                    for mut p in paragraphs {
                        let format = &mut p.format;
                        format.left_margin += origin;
                        format.first_line += origin;
                        format.right_margin += origin;
                        format.style = 0;
                        // Its line is longer now, and what the other program has by itself is counted from there.
                        if has_more {
                            let own = format.tabs.iter().rposition(|tab| !is_filled(tab));
                            format.tabs.truncate(own.map_or(0, |last| last + 1));
                        }
                        format.tabs.iter_mut().for_each(|tab| tab.position += origin);
                        if has_more {
                            let end = self.paper().column_width() - format.right_margin;
                            self.fill_with_tabs(&mut format.tabs, format.left_margin, origin.0, end);
                            format.tabs.truncate(MOST_TABS);
                        }
                        self.done(p);
                    }
                }
            }
        }
        paragraph
    }

    /// The table that was read ends here, whatever comes now.
    pub(crate) fn end_rows(&mut self) {
        // In a text box it is text.
        if self.in_box || self.builder().rows.is_empty() {
            return;
        }
        let between = self.between();
        let between = self.end_table(between);
        self.done(between);
    }

    fn done(&mut self, mut paragraph: Paragraph) {
        paragraph.break_before = std::mem::take(&mut self.builder().break_before);
        self.builder().done.push(Done { paragraph, keep: false, keep_next: false });
    }

    /// Puts a table where its rows start, `left` twips from the text's margin, or `here` in the column.
    fn place(
        &self,
        table: &mut Table,
        left: i32,
        alignment: Option<Alignment>,
        is_own: bool,
        here: Option<i32>,
    ) {
        table.ruler = self.table_ruler(left, alignment, table, is_own);
        if let Some(here) = here.filter(|_| alignment.is_none()) {
            table.ruler.left_margin = Twips(here.clamp(0, FAR));
            table.ruler.first_line = table.ruler.left_margin;
        }
        // All pages are as wide here as the first section's, and so is what is saved.
        let of = |page: &Section| (page.size[0], page.left, page.right);
        let is_on_its_page = of(&self.first_section.unwrap_or(self.section)) == of(&self.section);
        for of_word in table.cells.iter_mut().filter_map(|cell| cell.of_word.as_mut()) {
            let place = &mut Arc::make_mut(of_word).place;
            *place = match is_on_its_page {
                true => OfPlace { indent: left, ruler_here: OfPlace::of(&table.ruler), ..*place },
                false => OfPlace::default(),
            };
        }
    }

    /// Puts the tab stops that another program has by itself, counted from `origin`, behind those that there are.
    fn fill_with_tabs(&self, tabs: &mut Vec<Tab>, left_margin: Twips, origin: i32, end: Twips) {
        let after = tabs.last().map_or(left_margin, |t| t.position.max(left_margin));
        let every = self.default_tab.max(100);
        // It is rounded.
        let first = (after.0 - origin + 2).div_euclid(every) + 1;
        let more = (first..).map(|k| origin + k * every).take_while(|&x| x <= end.0);
        tabs.extend(more.map(|x| Tab { position: quarter(x), kind: TabKind::Left }));
    }

    /// The ruler of a table whose rows start `left` twips from the text's margin. In a file of another
    /// program it is never left of that, where Word puts a table by the room in its cells, and not so
    /// far right that the table leaves the text; a row in the middle or at the right stands between the
    /// text's margins. In WriteThen's own (`is_own`) the table stands where it was.
    fn table_ruler(
        &self,
        left: i32,
        alignment: Option<Alignment>,
        table: &Table,
        is_own: bool,
    ) -> ParaFormat {
        let mut ruler = self.ruler(&Para::default(), false);
        let (column, wide) = (self.paper().column_width(), Twips::points(i32::from(table.rect.right)));
        let text = self.origin().0;
        let at = left.clamp(-FAR, FAR) + text;
        let within = |n: i32| Twips(n.clamp(0, FAR));
        // There is no indent to the left of the column, but a table can stand out from one at its right.
        let sticks_out = if column.0 - at - wide.0 >= 0 { Alignment::Right } else { Alignment::Center };
        let alignment = alignment.or((is_own && at < 0).then_some(sticks_out));
        ruler.alignment = alignment.unwrap_or_default();
        match alignment {
            Some(_) if !is_own => {}
            Some(Alignment::Right) => ruler.right_margin = within(column.0 - at - wide.0),
            Some(_) => {
                // It stands whole points from its margin.
                let shift = 2 * at + wide.0 - column.0;
                let left = text.max(text + shift);
                ruler.left_margin = within(left + (at - left).rem_euclid(20));
                ruler.right_margin = within(ruler.left_margin.0 - shift);
            }
            None if is_own => ruler.left_margin = within(at),
            None => ruler.left_margin = within(at.min(column.0 - text - wide.0).max(text)),
        }
        ruler.first_line = ruler.left_margin;
        ruler
    }

    /// An empty paragraph a point high, to stand between two tables that follow each other.
    fn between(&mut self) -> Paragraph {
        let chars = Chars { size: 8, ..plain(self.default_font) };
        let mut format = self.ruler(&Para::default(), false);
        format.line_spacing = LineSpacing::Fixed(Twips::points(1));
        Paragraph::from_pieces([], self.format(chars), format)
    }

    /// A page or column break here: the paragraph goes on after it.
    pub(crate) fn page_break(&mut self, kind: Break) {
        if !self.in_body() || self.in_cell() {
            return;
        }
        // One that a new section starts with, too.
        let another = self.new_section && self.section.starts != Break::None;
        let builder = self.builder();
        if !builder.pieces.is_empty() || !builder.boxes.is_empty() {
            self.end_line();
        } else if another || !builder.rows.is_empty() || builder.break_before != Break::None {
            self.end_nothing();
        }
        self.builder().break_before = kind;
    }

    /// The text ends here. Word has no page behind a break after which nothing comes, not even a paragraph.
    pub(crate) fn forget_last_break(&mut self) {
        let builder = self.builder();
        if builder.pieces.is_empty() && builder.rows.is_empty() {
            builder.break_before = Break::None;
        }
    }

    /// The table that begins here starts a page.
    pub(crate) fn table_on_new_page(&mut self) {
        let in_body = self.in_body();
        let builder = self.builder();
        let first = builder.done.is_empty() || !builder.rows.is_empty();
        if in_body && !first && builder.break_before == Break::None {
            builder.break_before = Break::Page;
        }
    }

    pub(crate) fn end_section(&mut self) {
        if !self.in_body() {
            return;
        }
        if !self.builder().pieces.is_empty() || !self.builder().boxes.is_empty() {
            self.end_paragraph();
        }
        self.new_section = true;
    }

    /// Whether WriteThen wrote this RTF with sections as Word has them: a page has the headers and footers of the one
    /// at its top. Until December 2026 a section began at the marker, and its headers stood 15 points from the edge.
    fn is_by_page(&self) -> bool {
        self.ours && !self.literal && self.section.header == 0
    }

    /// An empty paragraph where the text has none: after a table or a page break that another one
    /// follows.
    fn end_nothing(&mut self) {
        let para = std::mem::take(&mut self.state.para);
        self.end_paragraph();
        self.state.para = para;
    }

    fn end_cell(&mut self) {
        self.state.para.in_table = true;
        self.end_paragraph();
        self.close_cell();
    }

    /// Whether the cell being read has a paragraph.
    pub(crate) fn has_cell(&self) -> bool {
        self.stories.last().is_some_and(|b| !b.cell.is_empty())
    }

    /// Ends a cell whose last paragraph has its end.
    pub(crate) fn close_cell(&mut self) {
        let builder = self.builder();
        let mut paragraphs = std::mem::take(&mut builder.cell);
        // Nor is there any below the last one.
        if builder.list.take().is_some()
            && let Some(last) = paragraphs.last_mut()
        {
            last.format.room.below = Twips(0);
        }
        if !paragraphs.is_empty() {
            builder.cells.push(story_of(paragraphs));
        }
    }

    pub(crate) fn end_row(&mut self) {
        if self.reads == Reads::Images {
            return;
        }
        if !self.builder().pieces.is_empty() || !self.builder().cell.is_empty() {
            self.end_cell();
        }
        let def = self.row.clone();
        let cells = std::mem::take(&mut self.builder().cells);
        if !cells.is_empty() {
            self.builder().rows.push(Row { def, cells });
        }
        self.state.para.in_table = false;
    }

    /// Ends the story on top and takes it off.
    pub(crate) fn end_story(&mut self) -> Story {
        self.end_text();
        let mut builder = self.stories.pop().expect("a story");
        self.row = std::mem::take(&mut builder.around);
        if self.stories.is_empty() {
            self.stories.push(Builder::default());
        }
        let mut paragraphs: Vec<Paragraph> = Vec::with_capacity(builder.done.len());
        let (mut kept, mut kept_with) = (false, false);
        let mut done = builder.done.into_iter().peekable();
        while let Some(Done { paragraph: mut p, keep: whole, keep_next }) = done.next() {
            // With a line break between them a paragraph that is kept whole is several here, which are kept together.
            let next = done.peek().map(|next| &next.paragraph);
            let has_more = next.is_some_and(|p| p.same_in_word && p.break_before == Break::None);
            let keep_next = keep_next || whole && has_more;
            if p.break_before != Break::None {
                (kept, kept_with) = (false, false);
            }
            let keep = keep_next || kept_with || whole;
            // The file has no place for Keep on Same Page after a table.
            p.keep = keep && p.table_before.is_none() && self.stories.len() == 1 && self.last_story();
            p.keep_anew = p.keep && kept && !kept_with;
            p.keeps_in_word = self.literal.then_some([keep_next, whole]);
            (kept, kept_with) = (p.keep, keep_next);
            paragraphs.push(p);
        }
        for i in 0..paragraphs.len() {
            let together = paragraphs.get(i + 1).is_some_and(|next| next.keep && !next.keep_anew);
            let p = &mut paragraphs[i];
            p.keeps_in_word = p.keeps_in_word.filter(|said| *said != [p.keep && together, p.keep]);
        }
        story_of(paragraphs)
    }

    /// Whether the body has just been taken off.
    fn last_story(&self) -> bool {
        self.stories[0].done.is_empty() && self.stories[0].pieces.is_empty() && self.stack.is_empty()
    }

    /// Ends what is open in the story on top: a paragraph without an end, and one after a table. The
    /// end of the last paragraph starts none.
    fn end_text(&mut self) {
        let builder = self.builder();
        if !builder.cells.is_empty() || !builder.cell.is_empty() {
            self.end_row();
        }
        let builder = self.builder();
        let open = !builder.pieces.is_empty()
            || !builder.boxes.is_empty()
            || !builder.rows.is_empty()
            || builder.break_before != Break::None
            || builder.done.is_empty();
        self.state.para.in_table &= !open;
        if open {
            self.end_paragraph();
        }
    }

    // Formats.

    /// A font's name and whether the name says that it is bold or italic.
    fn font_named(&self, font: i32) -> (&str, bool, bool) {
        match font {
            SYMBOL => return ("Symbol", false, false),
            DINGBATS => return ("Zapf Dingbats", false, false),
            _ => {}
        }
        let named = |n: i32| self.fonts.get(&n).filter(|f| !f.name.is_empty());
        named(font)
            .or_else(|| named(0))
            .or_else(|| named(self.default_font))
            .map_or(("Geneva", false, false), |f| (&f.name, f.bold, f.italic))
    }

    pub(crate) fn format(&mut self, chars: Chars) -> CharFormat {
        if let Some(f) = self.formats.get(&chars) {
            return f.clone();
        }
        let format = self.make_format(&chars);
        // Only a damaged file has so many.
        if self.formats.len() < 10_000 {
            self.formats.insert(chars, format.clone());
        }
        format
    }

    fn make_format(&self, c: &Chars) -> CharFormat {
        let (font, bold, italic) = self.font_named(c.font);
        // RT2 sizes: half points are dropped, and sizes go from 4 to 127. WriteThen's own come back as they were, and
        // those of Word come as they are: a poster has larger ones, which a document can have too (BS1).
        let (least, most) = if self.ours || self.literal { (1, 5000) } else { (4, LARGEST_MADE) };
        let size = (c.size / 2).clamp(least, most.into()) as u16;
        let mut format = CharFormat {
            font: font.into(),
            size,
            bold: c.bold || bold,
            italic: c.italic || italic,
            underline: match c.underline {
                // Word showed hidden text so, and so does WriteNow (RT2 look).
                Underline::None if c.hidden => Underline::Dotted,
                underline => underline,
            },
            outline: c.outline,
            shadow: c.shadow,
            condense: c.expand <= -5,
            extend: c.expand >= 5,
            strike: c.strike,
            color: self.color_of(c.color).unwrap_or(Rgb::BLACK),
            vertical: VerticalPosition::Normal,
            style: self.number_of(c.style, true),
            exact: self.exact(c, size),
        };
        let raised = match c.script {
            0 => i32::from((c.up / 2) as i16),
            // As Superscript in the Style menu moves it (L9).
            script => {
                let by = (self.metrics.vertical(&format).0 * 3.0 / 8.0).floor().clamp(1.0, 100.0);
                i32::from(script) * by as i32
            }
        };
        format.vertical = VerticalPosition::from_shift(raised.clamp(-255, 255) as i16);
        format
    }

    /// What a file says more finely than a format has it.
    fn exact(&self, c: &Chars, size: u16) -> Exact {
        if !self.literal {
            return Exact::default();
        }
        let half = u16::try_from(c.size).ok().filter(|half| half / 2 == size);
        let exact = Exact::of(half.unwrap_or(0), i16::try_from(c.expand).unwrap_or(0));
        let language = usize::try_from(c.language - 1).ok().and_then(|at| self.languages.get(at));
        let east_asian = c.east_asian.checked_sub(1).and_then(|font| self.fonts.get(&font));
        Exact {
            language: language.cloned(),
            kerning: c.kerning,
            line: c.line,
            east_asian: east_asian.map(|font| font.name.as_str().into()),
            east_asian_signs: c.east_asian_signs,
            ..exact
        }
    }

    /// What is behind the paragraph: the colour of its cell. In a .docx docx_read.rs knows it.
    fn paper_here(&self) -> Rgb {
        if !self.literal && !self.in_cell() {
            return Rgb::WHITE;
        }
        let at = if self.literal { usize::MAX } else { self.stories.last().map_or(0, |b| b.cells.len()) };
        self.row.cells.get(at).map_or(Rgb::BLACK, tables::fill)
    }

    /// Text that is as light as what is behind it is black: it stood on a colour that there is no place for here, of
    /// its paragraph or of a box around it.
    pub(crate) fn readable(&self, chars: Chars, paper: Rgb) -> Chars {
        // The brightness that the eye sees.
        let is_light = |c: Rgb| {
            let [red, green, blue] = [c.red, c.green, c.blue].map(|c| f64::from(c) / 65535.0);
            0.3 * red + 0.59 * green + 0.11 * blue > 0.9
        };
        // WriteNow has no such place either: what it wrote was so.
        let kept = self.ours || self.of_writenow;
        let unseen = !kept && is_light(paper) && self.color_of(chars.color).is_some_and(is_light);
        if unseen { Chars { color: NO_COLOR, ..chars } } else { chars }
    }

    pub(crate) fn color_of(&self, n: i32) -> Option<Rgb> {
        usize::try_from(n).ok().and_then(|n| self.colors.get(n).copied().flatten())
    }

    /// Where a paragraph's margins start, left and right.
    fn origin(&self) -> (i32, i32) {
        if self.reads == Reads::Clipping {
            // The page is none of the clipping's.
            return (1440, 1440);
        }
        let page = self.first_section.unwrap_or(self.section);
        if page.columns > 1 {
            let gap = page.gap / 2;
            return (gap.min(page.left), gap.min(page.right));
        }
        (self.section.left, self.section.right - self.outer(&self.section))
    }

    /// The binding margin at the right: what is more there than an inch, if WriteThen's own file does not say.
    fn outer(&self, page: &Section) -> i32 {
        if !self.ours {
            return 0;
        }
        page.outer.unwrap_or(page.right - 1440).clamp(0, page.right.max(0))
    }

    /// Where a paragraph's margins start in a cell or on the page, and how wide that is.
    fn width(&self, in_cell: bool) -> ((i32, i32), Twips) {
        if in_cell {
            // From the edge of a cell to its text there are the 3 points every cell has and Table
            // Style's 4 (RT2 table), or what the table asks for.
            let gap = (self.row.gap.unwrap_or(if self.ours { 60 } else { 140 }) - 60).clamp(0, 2000);
            return ((gap, gap), Twips(FAR));
        }
        (
            self.origin(),
            if self.reads == Reads::Clipping { Paper::LETTER.width } else { self.paper().column_width() },
        )
    }

    /// Remembers the places of a ruler, which a document has rounded.
    fn count_places(&mut self, p: &Para) {
        for at in p.tabs.iter().map(|t| t.at).chain([p.left, p.right, p.first]).filter(|&at| at != 0) {
            *self.places.entry(at).or_default() += 1;
        }
    }

    fn ruler(&self, p: &Para, in_cell: bool) -> ParaFormat {
        let ((left, right), width) = self.width(in_cell);
        let farthest = if self.ours { FAR } else { width.0 };
        let within = |n: i32| quarter(n.clamp(0, farthest));
        let own = ParaFormat::default();
        let clipping = self.reads == Reads::Clipping;
        let mut format = ParaFormat {
            style: 0,
            left_margin: within(left.saturating_add(p.left)),
            first_line: within(left.saturating_add(p.left).saturating_add(p.first)),
            right_margin: within(right.saturating_add(p.right)),
            alignment: p.alignment,
            line_spacing: match p.spacing {
                // What the other program does by itself is what WriteThen does so.
                0 if clipping => own.line_spacing,
                // Another way to say that the text decides, in the first versions of RTF.
                1000 if !self.ours && !self.literal => LineSpacing::Flexible(Twips::points(1)),
                0 => LineSpacing::Flexible(Twips::points(1)),
                n => in_twips(n),
            },
            tabs: Vec::new(),
            room: p.room(self.in_web),
        };
        // The text needs some room.
        if !in_cell && !self.ours && width - format.left_margin - format.right_margin < Twips::points(36) {
            format.right_margin = Twips(0);
            format.left_margin = format.left_margin.min(width - Twips::points(72)).max(Twips(0));
            format.first_line = format.first_line.min(width - Twips::points(72)).max(Twips(0));
        }
        if clipping && p.tabs.is_empty() && (p.left, p.first) == (0, 0) {
            format.tabs = own.tabs;
            return format;
        }
        let tabs = p.tabs.iter().map(|t| (left.saturating_add(t.at), t.kind));
        let tabs = tabs.filter(|(x, _)| (1..=farthest).contains(x));
        let mut tabs: Vec<Tab> = tabs.map(|(x, kind)| Tab { position: quarter(x), kind }).collect();
        tabs.sort_by_key(|t| t.position);
        tabs.dedup_by_key(|t| t.position);
        let end = if in_cell { self.cell_width() } else { Some(width) };
        if let Some(end) = end.filter(|_| self.default_tab < NO_TABS) {
            // WriteNow has tab stops where the ruler shows them and nowhere else, so those that other
            // programs have at equal distances after a paragraph's own become some (RT2 tabs).
            self.fill_with_tabs(&mut tabs, format.left_margin, left, end - format.right_margin);
        }
        tabs.truncate(MOST_TABS);
        format.tabs = tabs;
        format
    }

    // The page.

    fn paper(&self) -> Paper {
        let page = self.first_section.unwrap_or(self.section);
        let points = |n: i32| f64::from(n) / 20.0;
        let mut paper = Paper::of_size(points(page.size[0]).round(), points(page.size[1]).round(), 100)
            .unwrap_or(Paper::LETTER);
        // A margin at the top or the bottom is the room for a header or a footer. It is an inch if a file says
        // nothing, but WriteNow's own never do: then the text decides (RT2 X1-date).
        let usual = (!self.of_writenow && !self.ours && !self.literal).then_some(1440);
        let given = |margin: Option<i32>| {
            margin.or(usual).map(i32::saturating_abs).filter(|&n| n > 0 || usual.is_some())
        };
        let margins = [page.top, page.bottom].map(given);
        if margins != [None, None] {
            // WriteThen's own can be of any height.
            let [least, most] =
                if self.has_own_bands() { [0, FAR] } else { [LEAST_ROOM, paper.height.0 / 3] };
            let band = |margin: Option<i32>| band_room(margin.unwrap_or(1440), least, most);
            (paper.header, paper.footer) = (band(margins[0]), band(margins[1]));
            paper.fixed_bands = true;
        }
        let most = paper.width.0 * 2 / 5;
        let room = |margin: i32| Twips(margin.clamp(0, most) / 20 * 20);
        paper.binding = [room(page.gutter), room(self.outer(&page))];
        (paper.alternate, paper.fractional) = (self.mirrored, self.fractional);
        if page.columns > 1 {
            // The margins of a page with columns are its binding margins but for half the room between
            // two columns (RT2 sections, page).
            let gap = page.gap / 2;
            paper.binding = [room(page.gutter + page.left - gap), room(page.right - gap)];
            paper.columns = page.columns.clamp(1, 40) as u8;
        }
        paper.width = paper.width - paper.binding[0] - paper.binding[1];
        paper
    }

    // Headers, footers and footnotes.

    /// Whether the margins, headers and footers are as WriteThen has them, and not as Word.
    fn has_own_bands(&self) -> bool {
        self.ours && !self.first_section.unwrap_or(self.section).like_word
    }

    pub(crate) fn begin_story(&mut self, ends: Ends) {
        self.state.ends = ends;
        self.state.dest = Dest::Text;
        self.state.para = Para::default();
        self.state.chars = plain(self.default_font);
        self.stories.push(Builder { around: std::mem::take(&mut self.row), ..Builder::default() });
    }

    fn begin_band(&mut self, footer: bool, pages: Pages, first: bool) {
        // One in a note or a table's cell is out of place.
        if self.state.dest != Dest::Text || !self.in_body() || self.in_cell() {
            return self.to(Dest::Skip);
        }
        self.begin_story(Ends::Band { footer, pages, first });
    }

    pub(crate) fn end_band(&mut self, footer: bool, pages: Pages, first: bool) {
        let mut story = self.end_story();
        if self.reads != Reads::Document {
            // Its pictures had to be counted all the same.
            return;
        }
        let empty = !story.shows();
        let same = |b: &Band| b.footer == footer;
        let nothing = empty && story.paragraphs.len() == 1 && !first && !self.ours;
        if nothing && !self.bands.iter().chain(&self.later).any(same) {
            return;
        }
        // RT2 bands: empty lines keep the text from the paper's edge. WriteThen's own files have them.
        let from_edge = if footer { self.section.footer } else { self.section.header };
        let count = blanks(from_edge);
        if count > 0 && !empty && !self.has_own_bands() {
            let blank = Paragraph::from_pieces(
                [],
                self.format(plain(self.default_font)),
                ParaFormat {
                    line_spacing: LineSpacing::Fixed(BLANK),
                    alignment: Alignment::Center,
                    ..self.ruler(&Para::default(), false)
                },
            );
            let at = if footer { story.paragraphs.len() } else { 0 };
            if footer && let Some(last) = story.paragraphs.last_mut() {
                last.end_with_mark();
            }
            story.paragraphs.splice(at..at, std::iter::repeat_n(blank, count));
            if let Some(last) = story.paragraphs.last_mut() {
                last.mark = None;
            }
        }
        let band = Band { footer, pages, story };
        let titled = self.section.title_page && self.first_section.is_none();
        if self.is_by_page() {
            let is_same = |b: &Band| b.footer == footer && b.story == band.story;
            let is_later = titled && !first;
            // One that the first page has too is there from the start.
            if is_later && self.bands.iter().any(is_same) {
                return;
            }
            // One for left and right pages is there twice.
            let of_section = is_later || self.waiting.last() == Some(&footer);
            let list = if is_later { &mut self.later } else { &mut self.bands };
            if let Some(left) = list.last_mut().filter(|b| is_same(b))
                && of_section
                && (left.pages, pages) == (Pages::Even, Pages::Odd)
            {
                left.pages = Pages::Both;
                return;
            }
        }
        match (first, titled) {
            // A first page's of another section, or where it is not asked for.
            (true, false) => {}
            (false, true) => self.later.push(band),
            _ => {
                self.bands.push(band);
                self.waiting.push(footer);
                // RTF's are where WriteNow puts them (RT2 bands).
                if (self.literal || self.is_by_page())
                    && self.first_section.is_some()
                    && self.section.starts != Break::Page
                {
                    self.flowing.push((footer, self.bands.iter().filter(|b| b.footer == footer).count()));
                }
            }
        }
    }

    fn begin_note(&mut self) {
        let reference = self.reference.take().unwrap_or(self.state.chars);
        if self.state.dest != Dest::Text || !self.in_body() {
            return self.to(Dest::Skip);
        }
        self.piece(special::FOOTNOTE, reference);
        self.begin_story(Ends::Note);
    }

    // Fields.

    fn end_instruction(&mut self) {
        let instruction = std::mem::take(&mut self.instruction);
        if let Some(c) = field_kind(&instruction) {
            if let Some(field) = self.fields.last_mut() {
                *field = Some(c);
            }
            return;
        }
        let mut words = instruction.split_whitespace();
        let kind = words.next().unwrap_or_default();
        self.state.chars = self.looks;
        if kind.eq_ignore_ascii_case("FORMCHECKBOX") {
            self.state.dest = Dest::Text;
            self.put(if self.ticked == Some(1) { '☒' } else { '☐' });
        }
        if kind.eq_ignore_ascii_case("SYMBOL")
            && let Some(code) = words.next().and_then(|n| n.parse::<u8>().ok())
        {
            // Unless it is another font's.
            let font = instruction.split_once("\\f").map(|(_, font)| font.trim_start());
            let font = font.map(|font| match font.strip_prefix('"') {
                Some(quoted) => quoted.split('"').next().unwrap_or_default(),
                None => font.split_whitespace().next().unwrap_or_default(),
            });
            self.state.dest = Dest::Text;
            self.sign_of(code, font.unwrap_or("Symbol"));
        }
    }

    // Formulas.

    fn begin_formula(&mut self, word: &'a str) {
        self.state.dest = Dest::Formula;
        self.state.ends = Ends::Formula;
        // RTF has an m before the names of a .docx.
        self.formula.push(Part { name: &word[1..], ..Part::default() });
    }

    fn end_formula(&mut self) {
        let Some(mut part) = self.formula.pop() else { return };
        if !part.text.is_empty() {
            part.parts.push(("t", part.text));
        }
        let settings = part.name.ends_with("Pr");
        if let (Some(around), true) = (self.formula.last_mut(), settings) {
            return around.signs.append(&mut part.parts);
        }
        let said = formula::in_a_line(part.name, part.parts, &part.signs);
        if let Some(around) = self.formula.last_mut() {
            // What came before it.
            let text = std::mem::take(&mut around.text);
            around.parts.extend((!text.is_empty()).then_some(("t", text)));
            return around.parts.push((part.name, said));
        }
        let chars = self.stack.last().map_or(self.state.chars, |s| s.chars);
        self.state.dest = Dest::Text;
        said.chars().for_each(|c| self.put_in(c, chars));
    }

    // Pictures.

    fn begin_picture(&mut self) {
        let wanted = match self.state.dest {
            Dest::Text => true,
            Dest::Shape => self.shape_name.trim() == "pib",
            _ => false,
        };
        if !wanted {
            return self.to(Dest::Skip);
        }
        self.state.dest = Dest::Picture;
        self.state.ends = Ends::Picture;
        self.picture = Some(Picture::default());
    }

    fn end_picture(&mut self) {
        let Some(picture) = self.picture.take() else { return };
        if picture.data.is_empty() {
            return;
        }
        let graphic = match picture.kind {
            PictureKind::Unknown => None,
            PictureKind::Pict => {
                let own = crate::pict::size(&picture.data).map(|(w, h)| [w, h].map(|n| n as f64));
                let own = own.unwrap_or(picture.size.map(f64::from));
                let size = picture.points(own);
                let whole = size.map(|n| n as u16);
                Some(Graphic::new(whole[0], whole[1], picture.data.clone()))
            }
            PictureKind::Image => {
                self.seen += 1;
                if self.reads == Reads::Images {
                    self.found.push(picture.data);
                    return;
                }
                self.images.get(self.seen - 1).and_then(Option::as_ref).and_then(|image| {
                    // Without a size on paper a pixel is three quarters of a point, as today.
                    let own = [image.width, image.height].map(|n| n as f64 * 0.75);
                    let size = picture.points(own).map(|n| n as u16);
                    Graphic::from_rgba(image.width, image.height, &image.rgba, (size[0], size[1]))
                })
            }
        };
        if self.reads == Reads::Images {
            return;
        }
        let Some(graphic) = graphic else { return };
        let graphic = if picture.crop == [0; 4] { graphic } else { graphic.cropped(picture.cropped()) };
        // It goes in the text around the group.
        let chars = self.stack.last().map_or(self.state.chars, |s| s.chars);
        self.put_graphic(graphic, chars);
    }

    pub(crate) fn put_graphic(&mut self, graphic: Graphic, chars: Chars) {
        if self.reads == Reads::Images {
            return;
        }
        self.begin(chars);
        let text = special::GRAPHIC.to_string();
        let of_word = self.of_word.clone();
        self.builder().pieces.push(Piece { text, chars, graphic: Some(Arc::new(graphic)), of_word });
    }

    // The tables at the file's start.

    fn end_font(&mut self) {
        let name = std::mem::take(&mut self.name);
        let Some(n) = self.font else { return };
        if !name.trim().is_empty() {
            let font = self.fonts.entry(n).or_default();
            let name = name.trim();
            (font.name, font.bold, font.italic) =
                if self.ours { (name.to_owned(), false, false) } else { family(of_all(name, font.page)) };
            // A font of letters, whatever is said of its codes.
            font.signs &=
                !["Times New Roman", "Arial", "Courier New"].iter().any(|n| font.name.starts_with(n));
        }
    }

    fn end_color(&mut self) {
        let parts = std::mem::take(&mut self.color);
        // WriteNow and Word have the text's own colour, black, for an entry without parts.
        let whole = |n: Option<i32>| n.unwrap_or(0).clamp(0, 255) as u16 * 257;
        let [red, green, blue] = parts.map(whole);
        self.colors.push(parts.iter().any(Option::is_some).then_some(Rgb { red, green, blue }));
    }

    // Words.

    fn symbol(&mut self, b: u8) {
        match b {
            b'*' => self.starred = true,
            b'~' => self.put('\u{a0}'),
            b'-' => self.put(special::SOFT_HYPHEN),
            // A hyphen that does not break, which WriteNow makes an en dash (RT2 text).
            b'_' => self.put(if self.of_writenow { '–' } else { '\u{2011}' }),
            b'\r' | b'\n' => self.word("par", None, false),
            b'\t' => self.put('\t'),
            b'\\' | b'{' | b'}' => self.byte(b),
            _ => {}
        }
    }

    pub(crate) fn word(&mut self, word: &'a str, n: Option<i32>, starred: bool) {
        let dest = self.state.dest;
        if dest == Dest::Upr && word == "ud" {
            return self.to(Dest::Text);
        }
        if dest == Dest::Skip || dest == Dest::Upr && word != "u" {
            return;
        }
        if self.destination(word, starred) {
            return;
        }
        let on = n != Some(0);
        match (dest, word) {
            (_, "uc") => self.state.fallback = usize::try_from(n.unwrap_or(1)).unwrap_or(0).min(16),
            (_, "u") => self.unit(n.unwrap_or(0)),
            (Dest::Fonts, _) => self.font_word(word, n),
            (Dest::Colors, "red") => self.color[0] = n,
            (Dest::Colors, "green") => self.color[1] = n,
            (Dest::Colors, "blue") => self.color[2] = n,
            (Dest::Style, _) => {
                if let Some(entry) = self.entries.last_mut() {
                    entry.word(word, n);
                }
            }
            (Dest::Picture, _) => self.picture_word(word, n),
            // 25 stands for nothing: then it is as the form had it.
            (Dest::Form, "ffres") => self.ticked = n.filter(|&n| n != 25).or(self.ticked),
            (Dest::Form, "ffdefres") => self.ticked = self.ticked.or(n),
            // The first formats of what a field showed last are the field's.
            (Dest::Text | Dest::Result | Dest::Instruction, _) if self.format_word(word, n) => {}
            (Dest::Text, _) if self.table_word(word, n) || self.page_word(word, n) => {}
            (Dest::Text, "deff") => self.set_default_font(n.unwrap_or(0)),
            (Dest::Text, "ansi") => self.page = 1252,
            (Dest::Text, "mac") => self.page = code_page::MAC,
            (Dest::Text, "pc") => self.page = 437,
            (Dest::Text, "pca") => self.page = 850,
            (Dest::Text, "ansicpg") => self.page = code_page::of_number(n.filter(|&n| n > 0).unwrap_or(1252)),
            (Dest::Text, "par" | "line") if self.state.chars.deleted => {}
            (Dest::Text, "par") if self.in_cell() => {
                self.state.para.in_table = true;
                self.end_paragraph();
            }
            (Dest::Text, "par") => self.end_paragraph(),
            // A document has no lines that end within a paragraph (RT2 breaks).
            (Dest::Text, "line") => {
                self.end_line();
                self.builder().after_line = true;
            }
            (Dest::Text, "page") => self.page_break(Break::Page),
            (Dest::Text, "column") => self.page_break(Break::Column),
            (Dest::Text, "sect") => self.end_section(),
            (Dest::Text, "cell") => self.end_cell(),
            (Dest::Text, "row") => self.end_row(),
            // Tables within tables come as paragraphs.
            (Dest::Text, "nestcell") => {
                self.state.para.in_table = true;
                self.end_paragraph();
            }
            (Dest::Text, "chftn") if self.in_body() => {
                self.end_reference();
                self.reference = Some(self.state.chars);
            }
            (Dest::Text, "chftn") => {
                self.piece(special::FOOTNOTE_NUMBER, self.state.chars);
            }
            (Dest::Text, "chpgn") => self.piece(special::PAGE_NUMBER, self.state.chars),
            (Dest::Text, "chdate" | "chdpl" | "chdpa") => self.piece(special::DATE, self.state.chars),
            (Dest::Text, "chtime") => self.piece(special::TIME, self.state.chars),
            (Dest::Text, "facingp") => self.facing = on,
            (Dest::Text, "fracwidth") => self.fractional = on,
            (_, "tab") => self.put('\t'),
            (_, "lquote") => self.put('‘'),
            (_, "rquote") => self.put('’'),
            (_, "ldblquote") => self.put('“'),
            (_, "rdblquote") => self.put('”'),
            (_, "bullet") => self.put('•'),
            (_, "endash") => self.put('–'),
            (_, "emdash") => self.put('—'),
            // Mac OS Roman has one space.
            (_, "emspace" | "enspace" | "qmspace") => self.put(' '),
            _ => {}
        }
    }

    /// Which story the text is in.
    pub(crate) fn innermost(&self) -> Ends {
        let story = |ends: &Ends| matches!(ends, Ends::Note | Ends::Band { .. });
        let open = std::iter::once(&self.state).chain(self.stack.iter().rev()).map(|s| s.ends);
        open.into_iter().find(story).unwrap_or(Ends::Nothing)
    }

    /// A word that says what its group is.
    fn destination(&mut self, word: &'a str, starred: bool) -> bool {
        let both = Pages::Both;
        match word {
            "moMath" | "moMathPara" if self.state.dest == Dest::Text => self.begin_formula(word),
            _ if self.state.dest == Dest::Formula
                && self.state.ends == Ends::Nothing
                && word.starts_with('m') =>
            {
                self.begin_formula(word);
            }
            "fonttbl" => self.to(Dest::Fonts),
            "colortbl" => self.to(Dest::Colors),
            "stylesheet" => self.to(Dest::Styles),
            "header" => self.begin_band(false, both, false),
            "footer" => self.begin_band(true, both, false),
            "headerl" if self.facing => self.begin_band(false, Pages::Even, false),
            "headerr" => self.begin_band(false, if self.facing { Pages::Odd } else { both }, false),
            "footerl" if self.facing => self.begin_band(true, Pages::Even, false),
            "footerr" => self.begin_band(true, if self.facing { Pages::Odd } else { both }, false),
            // Left from when there were left and right pages.
            "headerl" | "footerl" => self.to(Dest::Skip),
            "headerf" => self.begin_band(false, both, true),
            "footerf" => self.begin_band(true, both, true),
            "footnote" => self.begin_note(),
            "pict" => self.begin_picture(),
            "field" if self.state.dest == Dest::Text => {
                self.state.ends = Ends::Field;
                self.fields.push(None);
            }
            "fldinst" if self.state.dest == Dest::Text && !self.fields.is_empty() => {
                self.state.ends = Ends::Instruction;
                self.instruction.clear();
                self.ticked = None;
                self.to(Dest::Instruction);
            }
            "formfield" if self.state.dest == Dest::Instruction => self.to(Dest::Form),
            "fldrslt" => {
                if self.fields.last().is_some_and(Option::is_some) {
                    self.to(Dest::Result);
                }
            }
            "upr" => self.to(Dest::Upr),
            // WriteThen's own pictures come as PNG too, for other programs: what they are is in the second.
            "shppict" if self.ours => self.to(Dest::Skip),
            "nonshppict" if self.ours => {}
            // Text, though programs of today know better where it comes from.
            "listtext" | "pntext" => self.state.ends = Ends::ListNumber,
            "shppict" | "result" | "ud" => {}
            // The second is how Word 6 has them; for programs that know no other it stands in \shprslt too.
            "shpinst" | "do" if matches!(self.state.dest, Dest::Text | Dest::Shape) => {
                self.shape_name.clear();
                self.to(Dest::Shape);
            }
            "sn" if self.state.dest == Dest::Shape => {
                self.shape_name.clear();
                self.to(Dest::ShapeName);
            }
            "shptxt" | "dptxbxtext" if self.state.dest == Dest::Shape => self.begin_story(Ends::Box),
            // A style's own words may be starred too, and WordPerfect does it in the text.
            "cs" | "ds" | "ts" | "tsrowd" if matches!(self.state.dest, Dest::Style | Dest::Text) => {
                return false;
            }
            _ if starred || skipped(word) => self.to(Dest::Skip),
            _ => return false,
        }
        true
    }

    /// WordPerfect ends the number with a tab and the letters "ab", where it means `\tab`.
    fn end_list_number(&mut self) {
        if let Some(last) = self.builder().pieces.last_mut()
            && last.text.ends_with("\tab")
        {
            last.text.truncate(last.text.len() - 2);
        }
    }

    fn set_default_font(&mut self, n: i32) {
        self.default_font = n;
        self.state.chars.font = n;
        // The text begins in it, also when the table of fonts was in a group of its own before.
        for state in &mut self.stack {
            state.chars.font = n;
        }
    }

    fn font_word(&mut self, word: &str, n: Option<i32>) {
        match (word, n) {
            ("f", Some(n)) => {
                self.end_font();
                self.font = Some(n);
                self.fonts.insert(n, Font::default());
            }
            ("fcharset", Some(n)) => {
                if let Some(font) = self.font.and_then(|f| self.fonts.get_mut(&f)) {
                    font.signs = n == 2;
                    font.page = font.page.or(code_page::of_charset(n));
                }
            }
            ("cpg", Some(n)) => {
                if let Some(font) = self.font.and_then(|f| self.fonts.get_mut(&f)) {
                    font.page = Some(code_page::of_number(n));
                }
            }
            _ => {}
        }
    }

    fn picture_word(&mut self, word: &str, n: Option<i32>) {
        let Some(p) = &mut self.picture else { return };
        let value = n.unwrap_or(0);
        match word {
            "macpict" => p.kind = PictureKind::Pict,
            "pngblip" | "jpegblip" => p.kind = PictureKind::Image,
            "picw" => p.size[0] = value,
            "pich" => p.size[1] = value,
            "picwgoal" => p.goal[0] = value,
            "pichgoal" => p.goal[1] = value,
            "picscalex" => p.scale[0] = n,
            "picscaley" => p.scale[1] = n,
            "piccropt" => p.crop[0] = value,
            "piccropl" => p.crop[1] = value,
            "piccropb" => p.crop[2] = value,
            "piccropr" => p.crop[3] = value,
            _ => {}
        }
    }

    /// The words for characters and paragraphs.
    fn format_word(&mut self, word: &'a str, n: Option<i32>) -> bool {
        match word {
            "plain" => self.state.chars = plain(self.default_font),
            "pard" => self.state.para = Para::default(),
            "s" | "cs" if self.inherits && n.is_some() => {
                let chars = self.state.chars;
                let paragraph = word == "s";
                let under = if paragraph { plain(self.default_font) } else { chars };
                let in_table = self.state.para.in_table;
                let (chars, para) = self.styled(n, !paragraph, (under, self.state.para.clone()));
                self.state.chars = chars;
                if paragraph {
                    self.state.para = Para { style: n, in_table, ..para };
                } else {
                    self.state.chars.style = n;
                }
            }
            _ => return apply(word, n, &mut self.state.chars, &mut self.state.para),
        }
        true
    }

    /// The words for a section and the page.
    fn page_word(&mut self, word: &str, n: Option<i32>) -> bool {
        let value = n.unwrap_or(0).clamp(-FAR, FAR);
        let started = self.first_section.is_some();
        let both = |reader: &mut Self, set: &dyn Fn(&mut Section)| {
            set(&mut reader.document);
            // What is said of the document holds for the section that is open.
            set(&mut reader.section);
        };
        match word {
            "paperw" => both(self, &|s| s.size[0] = value),
            "paperh" => both(self, &|s| s.size[1] = value),
            "margl" => both(self, &|s| s.left = value.max(0)),
            "margr" => both(self, &|s| s.right = value.max(0)),
            "gutter" => both(self, &|s| s.gutter = value.max(0)),
            "guttersxn" => self.section.gutter = value.max(0),
            "margmirror" => self.mirrored = n != Some(0),
            "margt" => both(self, &|s| s.top = Some(value)),
            "margb" => both(self, &|s| s.bottom = Some(value)),
            "pgwsxn" => self.section.size[0] = value,
            "pghsxn" => self.section.size[1] = value,
            "marglsxn" => self.section.left = value.max(0),
            "margrsxn" => self.section.right = value.max(0),
            "margtsxn" => self.section.top = Some(value),
            "margbsxn" => self.section.bottom = Some(value),
            "deftab" => self.default_tab = value,
            "pgnstart" => both(self, &|s| s.first_page = value),
            "pgnstarts" => self.section.first_page = value,
            "ftnstart" if !started => self.first_note = value,
            "sectd" => {
                self.section = self.document;
                self.section.starts = Break::Page;
            }
            "cols" => self.section.columns = value.max(1),
            "colsx" => self.section.gap = value.max(0),
            "headery" => self.section.header = value.max(0),
            "footery" => self.section.footer = value.max(0),
            "titlepg" => self.section.title_page = true,
            "sbknone" => self.section.starts = Break::None,
            "sbkcol" => self.section.starts = Break::Column,
            "sbkpage" | "sbkodd" | "sbkeven" => self.section.starts = Break::Page,
            _ => return false,
        }
        true
    }

    fn table_word(&mut self, word: &str, n: Option<i32>) -> bool {
        let value = n.unwrap_or(0).clamp(-FAR, FAR);
        // Top, right, bottom and left, as a cell has them.
        let side = |c: Option<char>| c.and_then(|c| "trblhv".find(c));
        match word {
            "trowd" => (self.row, self.cell, self.edge) = (RowDef::default(), CellDef::default(), Edge::None),
            "trgaph" => self.row.gap = Some(value.max(0)),
            "trleft" => self.row.left = value,
            "trql" => self.row.alignment = None,
            "trqc" => self.row.alignment = Some(Alignment::Center),
            "trqr" => self.row.alignment = Some(Alignment::Right),
            "trrh" => self.row.height = n.unwrap_or(0).saturating_abs().min(600_000),
            "cellx" => {
                let cell = std::mem::take(&mut self.cell);
                self.edge = Edge::None;
                if self.row.cells.len() < tables::MOST_COLUMNS {
                    self.row.cells.push(CellDef { right: value, ..cell });
                }
            }
            "clvmrg" => self.cell.goes_down = true,
            "clmgf" => self.cell.first_across = true,
            "clmrg" => self.cell.goes_across = true,
            "clcbpat" => self.cell.back = self.color_of(value),
            "clcfpat" => self.cell.fore = self.color_of(value),
            "clshdng" => self.cell.shade = value.clamp(0, 10_000),
            "brdrt" | "brdrb" | "brdrl" | "brdrr" | "brdrbtw" | "brdrbar" | "box" => self.edge = Edge::None,
            _ => {
                if let Some(rest) = word.strip_prefix("clbrdr") {
                    self.edge = side(rest.chars().next()).filter(|&s| s < 4).map_or(Edge::None, Edge::Cell);
                    return true;
                }
                if let Some(rest) = word.strip_prefix("trbrdr") {
                    self.edge = side(rest.chars().next()).map_or(Edge::None, Edge::Row);
                    return true;
                }
                return self.line_word(word, n);
            }
        }
        true
    }

    /// What a line along an edge is like.
    fn line_word(&mut self, word: &str, n: Option<i32>) -> bool {
        let Some(kind) = word.strip_prefix("brdr") else { return false };
        let edge = match self.edge {
            Edge::None => return true,
            Edge::Cell(side) => &mut self.cell.borders[side],
            Edge::Row(side) => &mut self.row.borders[side],
        };
        *edge = match kind {
            "none" | "nil" | "tbl" => Some(line::NONE),
            "hair" => Some(line::HAIRLINE),
            "th" => Some(line::THICK),
            "db" | "triple" | "tnthsg" | "thtnsg" | "tnthtnsg" => Some(line::DOUBLE),
            "dot" | "dash" | "dashsm" | "dashd" | "dashdd" => Some(line::DOTTED),
            // The width of a plain line: up to three eighths of a point and from a point and a half on
            // it is no longer one.
            "w" => match (*edge, n.unwrap_or(0)) {
                (Some(line::SINGLE), 1..=7) => Some(line::HAIRLINE),
                (Some(line::SINGLE), 30..) => Some(line::THICK),
                (edge, _) => edge,
            },
            "cf" | "sp" | "art" | "sh" | "frame" => *edge,
            _ => Some(line::SINGLE),
        };
        true
    }

    // The document.

    pub(crate) fn document(&mut self) -> Document {
        let paper = self.paper();
        let page = self.first_section.unwrap_or(self.section);
        let body = self.end_story();
        if self.reads == Reads::Clipping {
            let notes = std::mem::take(&mut self.notes);
            let mut document = Document { body, footnotes: notes, ..Document::default() };
            unstyle(&mut document);
            document.fit_sizes();
            return document;
        }
        let styles = self.sheet();
        let mut document = Document {
            body,
            headers: vec![self.empty_band(&styles, style::HEADER)],
            footers: vec![self.empty_band(&styles, style::FOOTER)],
            footnotes: std::mem::take(&mut self.notes),
            paper,
            header_pages: Vec::new(),
            footer_pages: Vec::new(),
            numbering: Numbering {
                first_page: page.first_page.clamp(0, 9999) as u16,
                first_note: self.first_note.clamp(0, 9999) as u16,
                ..Numbering::default()
            },
            styles,
            word: None,
        };
        for Band { footer, pages, story } in std::mem::take(&mut self.bands) {
            let (stories, list) = if footer {
                (&mut document.footers, &mut document.footer_pages)
            } else {
                (&mut document.headers, &mut document.header_pages)
            };
            // The one that applies before any marker is for both.
            if list.is_empty() {
                list.push(Pages::Both);
            }
            stories.push(story);
            list.push(pages);
        }
        self.too_large = document.fit_sizes();
        // All that there are count for the height, and so for what the pages have.
        let later = std::mem::take(&mut self.later);
        let own = [document.headers.len(), document.footers.len()];
        for band in &later {
            let stories = if band.footer { &mut document.footers } else { &mut document.headers };
            stories.push(band.story.clone());
        }
        self.fit_bands(&mut document);
        document.headers.truncate(own[0]);
        document.footers.truncate(own[1]);
        self.lost_bands =
            bands::to_next_page(&mut document, &std::mem::take(&mut self.flowing), self.metrics);
        if !later.is_empty() {
            let with_text = later.iter().filter(|band| band.story.shows()).count();
            if !from_second_page(&mut document, later, self.metrics) {
                self.lost_bands += with_text;
            }
            self.fit_bands(&mut document);
        }
        document
    }

    /// Gives headers and footers the height their text needs, or more if the margins say so.
    fn fit_bands(&self, document: &mut Document) {
        let (paper, given) = (document.paper, self.paper());
        let fit = |stories: &mut [Story], given_height: Twips| {
            fit_band(stories, given.fixed_bands.then_some(given_height), &paper, self.metrics)
        };
        let need = (fit(&mut document.headers, given.header), fit(&mut document.footers, given.footer));
        let paper = &mut document.paper;
        paper.fixed_bands = given.fixed_bands && need != (given.header, given.footer);
        (paper.header, paper.footer) = need;
        if self.has_own_bands() {
            (paper.header, paper.footer) = (given.header, given.footer);
        } else if paper.fixed_bands {
            (paper.header, paper.footer) = (need.0.max(given.header), need.1.max(given.footer));
        }
    }
}

/// How many empty lines keep a header or a footer so far from the paper's edge.
pub(crate) fn blanks(from_edge: i32) -> usize {
    usize::try_from(from_edge.clamp(0, 7200) / BLANK.0).unwrap_or(0)
}

/// How much room the headers and the footers have in a document of Word with these margins at the top and at the
/// bottom.
pub(crate) fn rooms_of_word(doc: &Document, margins: [i32; 2], metrics: &dyn Metrics) -> [Twips; 2] {
    let room = |stories: &[Story], margin: i32| {
        let given = band_room(margin.saturating_abs(), LEAST_ROOM, doc.paper.height.0 / 3);
        fit_band(&mut stories.to_vec(), Some(given), &doc.paper, metrics).max(given)
    };
    [room(&doc.headers, margins[0]), room(&doc.footers, margins[1])]
}

/// The room for a header or a footer in a margin.
fn band_room(margin: i32, least: i32, most: i32) -> Twips {
    Twips((margin - BELOW_BAND).clamp(least, most) / 20 * 20)
}

/// How high the headers or the footers need to be. The empty lines of the first one, which no marker
/// brings in, take no more room than there is for the others (RT2 bands) or than `most`.
pub(crate) fn fit_band(
    stories: &mut [Story],
    most: Option<Twips>,
    paper: &Paper,
    metrics: &dyn Metrics,
) -> Twips {
    let metrics = &Widths::new(metrics, paper.fractional);
    // Two fifths of the page, in whole points as a document has it.
    let highest = Twips::points(paper.height.0 / 50);
    let tall = |story: &Story| {
        let height = crate::navigate::Layout::new(story, metrics, paper.column_width()).height() + 1.0;
        Twips(height.round().min(10_000.0) as i32 * 20).min(highest)
    };
    let most = most.or_else(|| stories[1..].iter().map(tall).max());
    while let Some(most) = most
        && stories[0].paragraphs.len() > 1
        && tall(&stories[0]) > most
    {
        stories[0].paragraphs.pop();
        stories[0].paragraphs.last_mut().expect("one of several").mark = None;
    }
    stories.iter().map(tall).max().unwrap_or_default()
}

/// What a document has for a field with this instruction, if it is one that is kept up to date.
pub(crate) fn field_kind(instruction: &str) -> Option<char> {
    let kind = instruction.split_whitespace().next()?.to_ascii_uppercase();
    Some(match kind.as_str() {
        "PAGE" => special::PAGE_NUMBER,
        // A date in letters that ask for hours is a time.
        "DATE" if instruction.contains(['h', 'H']) && !instruction.contains(['d', 'y']) => special::TIME,
        "DATE" => special::DATE,
        "TIME" if instruction.contains(['d', 'y']) => special::DATE,
        "TIME" => special::TIME,
        _ => return None,
    })
}

/// The name of a font without the alphabet that Word adds to it, as in "Arial CE", for a set of that.
fn of_all(name: &str, page: Option<i32>) -> &str {
    let alphabet = match page {
        Some(874) => " (Thai)",
        Some(1250) => " CE",
        Some(1251) => " Cyr",
        Some(1253) => " Greek",
        Some(1254) => " Tur",
        Some(1255) => " (Hebrew)",
        Some(1256) => " (Arabic)",
        Some(1257) => " Baltic",
        Some(1258) => " (Vietnamese)",
        _ => return name,
    };
    name.strip_suffix(alphabet).unwrap_or(name)
}

/// Which of a WriteNow document's fonts of signs one of this name is.
fn font_of_signs(name: &str) -> Option<i32> {
    match name {
        "Symbol" => Some(SYMBOL),
        "Zapf Dingbats" | "ITC Zapf Dingbats" | "ZapfDingbats" => Some(DINGBATS),
        _ => None,
    }
}

/// Takes the styles off all text, for a document whose style sheet has not got them.
fn unstyle(document: &mut Document) {
    let own = [
        (std::slice::from_mut(&mut document.body), style::BODY),
        (&mut document.headers[..], style::HEADER),
        (&mut document.footers[..], style::FOOTER),
        (&mut document.footnotes[..], style::FOOTNOTE),
    ];
    let mut plain = |p: &mut Paragraph| {
        p.change_format_on(0, |f| CharFormat { style: 0, ..f.clone() });
        if p.format.style != style::TABLE {
            p.format.style = 0;
        }
    };
    for p in own.into_iter().flat_map(|(stories, _)| stories).flat_map(|s| &mut s.paragraphs) {
        plain(p);
        p.table_before.iter_mut().for_each(|t| t.ruler.style = 0);
        let cells = p.table_before.iter_mut().flat_map(|t| &mut t.cells);
        cells.flat_map(|c| &mut c.story.paragraphs).for_each(&mut plain);
    }
}

/// The nearest quarter of a point, in which WriteNow keeps rulers.
pub(crate) fn quarter(n: i32) -> Twips {
    Twips((n + if n < 0 { -2 } else { 2 }) / 5 * 5)
}

/// A story of these paragraphs: the last has no mark, and there is at least one.
fn story_of(mut paragraphs: Vec<Paragraph>) -> Story {
    match paragraphs.last_mut() {
        Some(last) => last.mark = None,
        None => return Story::default(),
    }
    Story::new(paragraphs)
}

/// The characters after `\plain`: 12 points in the default font.
pub(crate) fn plain(font: i32) -> Chars {
    Chars {
        font,
        size: 24,
        bold: false,
        italic: false,
        outline: false,
        shadow: false,
        strike: false,
        hidden: false,
        deleted: false,
        capitals: false,
        small_capitals: false,
        underline: Underline::None,
        expand: 0,
        color: 0,
        up: 0,
        script: 0,
        style: None,
        language: 0,
        kerning: Kerning::default(),
        line: 0,
        east_asian: 0,
        east_asian_signs: false,
    }
}

/// The size of small capitals, both in half points: 10 points in text of 12, 18 in 24 and 8 in 9 and 10
/// (RT2 smallcaps).
fn small(size: i32) -> i32 {
    size.min(2 * (size / 3 + 2))
}

/// Adds to a name, which nothing needs longer than this.
fn push_some(text: &mut String, c: char) {
    if text.len() < 1000 {
        text.push(c);
    }
}

/// The groups that hold no text of the document though nothing at their start says so.
fn skipped(word: &str) -> bool {
    const SKIPPED: [&str; 47] = [
        "info",
        "author",
        "title",
        "subject",
        "operator",
        "keywords",
        "comment",
        "doccomm",
        "creatim",
        "revtim",
        "printim",
        "buptim",
        "nonshppict",
        "nonesttables",
        "nesttableprops",
        "xe",
        "tc",
        "tcn",
        "rxe",
        "txe",
        "bkmkstart",
        "bkmkend",
        "pn",
        "pnseclvl",
        "pntxta",
        "pntxtb",
        "ftnsep",
        "ftnsepc",
        "ftncn",
        "aftnsep",
        "aftnsepc",
        "aftncn",
        "list",
        "listtable",
        "listoverridetable",
        "revtbl",
        "filetbl",
        "template",
        "objdata",
        "objclass",
        "annotation",
        "do",
        // Of Word since 2003 and 2007, for itself: some files have lost the sign that says so.
        "xmlnstbl",
        "themedata",
        "colorschememapping",
        "latentstyles",
        "datastore",
    ];
    SKIPPED.contains(&word)
        || matches!(word, "mmathPr" | "mmathPict" | "shprslt" | "generator" | "falt" | "panose" | "sv")
}

/// The words for characters and paragraphs that do not depend on anything else, in the text and in a
/// style.
pub(crate) fn apply(word: &str, n: Option<i32>, c: &mut Chars, p: &mut Para) -> bool {
    let on = n != Some(0);
    let value = n.unwrap_or(0).clamp(-FAR, FAR);
    let underline = |kind: Underline| if on { kind } else { Underline::None };
    match word {
        "f" => c.font = n.unwrap_or(0).max(0),
        "fs" => c.size = n.unwrap_or(24).clamp(0, 10_000),
        "b" => c.bold = on,
        "i" => c.italic = on,
        "outl" => c.outline = on,
        "shad" => c.shadow = on,
        "strike" | "striked" => c.strike = on,
        "v" => c.hidden = on,
        "deleted" | "mvf" => c.deleted = on,
        "caps" => c.capitals = on,
        "scaps" => c.small_capitals = on,
        "ul" | "ulw" | "ulwave" | "ululdbwave" => c.underline = underline(Underline::Single),
        "uldb" => c.underline = underline(Underline::Double),
        "uld" | "ulthd" => c.underline = underline(Underline::Dotted),
        "ulth" | "ulhwave" => c.underline = underline(Underline::Thick),
        "uldash" | "uldashd" | "uldashdd" | "ulldash" | "ulthdash" | "ulthldash" | "ulthdashd"
        | "ulthdashdd" => c.underline = underline(Underline::Dashed),
        "ulnone" => c.underline = Underline::None,
        // Words of our own, as docx_read.rs has them: Word's two underlines in grey, and a tab stop that a style
        // has and this has not.
        "ulgray" => c.underline = Underline::Gray,
        "ulcharcoal" => c.underline = Underline::Charcoal,
        "txclear" => Rc::make_mut(&mut p.tabs).retain(|t| t.at != value),
        "expnd" => c.expand = value * 5,
        "expndtw" => c.expand = value,
        "kerning" => c.kerning.from = value.clamp(0, 10_000) as u16,
        // Not RTF's.
        "ligatures" => c.kerning.ligatures = value.clamp(0, 15) as u8,
        "ulkind" => c.line = value.clamp(0, 255) as u8,
        "eastasian" => c.east_asian = value.max(0),
        "eastasiansigns" => c.east_asian_signs = on,
        "cf" => c.color = value,
        // A word of docx_read.rs too.
        "langname" => c.language = value,
        "up" => c.up = value,
        "dn" => c.up = -value,
        "super" => c.script = i8::from(on),
        "sub" => c.script = -i8::from(on),
        "nosupersub" => (c.script, c.up) = (0, 0),
        "cs" => c.style = n,
        "s" => p.style = n,
        "li" | "lin" => p.left = value,
        "fi" => p.first = value,
        "ri" | "rin" => p.right = value,
        "ql" => p.alignment = Alignment::Left,
        "qc" => p.alignment = Alignment::Center,
        "qr" => p.alignment = Alignment::Right,
        "qj" | "qd" => p.alignment = Alignment::Justify,
        "sl" => p.spacing = value,
        "slmult" => p.multiple = n == Some(1),
        "tqc" => p.tab.kind = TabKind::Center,
        "tqr" => p.tab.kind = TabKind::Right,
        "tqdec" => p.tab.kind = TabKind::Decimal,
        "tldot" => p.tab.leader = Some('.'),
        "tlmdot" => p.tab.leader = Some('·'),
        "tlhyph" => p.tab.leader = Some('-'),
        "tlul" | "tlth" => p.tab.leader = Some('_'),
        "tleq" => p.tab.leader = Some('='),
        "tx" => {
            let stop = Stop { at: value, ..std::mem::take(&mut p.tab) };
            if p.tabs.len() < MOST_TABS {
                Rc::make_mut(&mut p.tabs).push(stop);
            }
        }
        // An upright line at a tab stop, which is none.
        "tb" => p.tab = Stop::default(),
        "keep" => p.keep = on,
        "keepn" => p.keep_next = on,
        "pagebb" => p.new_page = on,
        "intbl" => p.in_table = on,
        "sb" => p.room.above = Twips(value.clamp(0, Room::MOST.0)),
        "sa" => p.room.below = Twips(value.clamp(0, Room::MOST.0)),
        // As much as a web page has between its paragraphs.
        "sbauto" => p.as_in_web[0] = on,
        "saauto" => p.as_in_web[1] = on,
        "contextualspace" => p.room.none_between = on,
        _ => return false,
    }
    true
}

/// A font's family, and whether its name says bold or italic. TextEdit gives the names that fonts have
/// in PostScript, "Helvetica-BoldOblique"; WriteNow's menu has families.
fn family(name: &str) -> (String, bool, bool) {
    let (family, look) = match name.rsplit_once('-') {
        Some((family, look)) if !name.contains(' ') && !family.is_empty() => (family, look),
        _ => (name, ""),
    };
    let look = look.strip_suffix("MT").unwrap_or(look);
    let known = |part: &str| matches!(part, "Bold" | "Italic" | "Oblique" | "Regular" | "Roman");
    let mut rest = look;
    let (mut bold, mut italic) = (false, false);
    while let Some(part) =
        ["Bold", "Italic", "Oblique", "Regular", "Roman"].iter().find(|p| rest.starts_with(**p))
    {
        bold |= *part == "Bold";
        italic |= matches!(*part, "Italic" | "Oblique");
        rest = &rest[part.len()..];
    }
    let whole =
        if !look.is_empty() && !rest.is_empty() || look.is_empty() && !known(look) { name } else { family };
    if whole == name && !look.is_empty() {
        (bold, italic) = (false, false);
    }
    let whole = match whole {
        "TimesNewRomanPSMT" | "TimesNewRomanPS" => "Times New Roman",
        "ArialMT" => "Arial",
        "CourierNewPSMT" | "CourierNewPS" => "Courier New",
        "HelveticaNeue" => "Helvetica Neue",
        "Times-Roman" => "Times",
        whole => whole,
    };
    (whole.to_owned(), bold, italic)
}

impl Picture {
    /// Its size on paper in points, whole and without what is cut off; `own` is what it has itself.
    fn points(&self, own: [f64; 2]) -> [i32; 2] {
        let one = |k: usize| {
            let goal = if self.goal[k] > 0 { f64::from(self.goal[k]) / 20.0 } else { own[k] };
            (goal * self.scaled(k)).round().clamp(1.0, 5000.0) as i32
        };
        [one(0), one(1)]
    }

    fn scaled(&self, k: usize) -> f64 {
        self.scale[k].filter(|&n| n > 0).map_or(1.0, |n| f64::from(n) / 100.0)
    }

    /// What is cut off, in points, at the top, left, bottom and right.
    fn cropped(&self) -> [i32; 4] {
        let side = |i: usize, k: usize| {
            (f64::from(self.crop[i].clamp(-FAR, FAR)) / 20.0 * self.scaled(k)).round() as i32
        };
        [side(0, 1), side(1, 0), side(2, 1), side(3, 0)]
    }
}

#[cfg(test)]
pub(crate) mod tests;
