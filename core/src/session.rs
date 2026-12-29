//! An editing session on one story: the selection, what a click started, the format typing
//! uses, and the actions a user makes, as the lab's harness logs them (`harness/m` with
//! `M_LOG`). The lab tests replay those logs and compare the text with WriteNow's.

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use crate::clock::Clock;
use crate::cluster::{self, clusters, compose};
use crate::definition::Definition;
use crate::document::{Attached, Break, Document, Marks, Pages, Paper, Paragraph, Position, Story, special};
use crate::find::{self, FindOptions, Place};
use crate::format::{
    Alignment, CharFormat, Exact, FontName, LineSpacing, ParaFormat, Rgb, SomeRoom, TabKind, Underline,
    VerticalPosition,
};
use crate::graphic::{Graphic, Handle, HorizontalLine};
use crate::layout::{Metrics, Numbers, Widths};
use crate::navigate::{self, Click, Layout, Move, Past, Selection, Unit};
use crate::place::{Switches, WindowPlace};
use crate::print::{Home, Part};
use crate::screen::{self, Beside, BlockKind, PageView, Stack};
use crate::spelling::{self, Words};
use crate::style::{self, Style, StyleKind, StyleSheet};
use crate::units::Twips;
use history::{History, Typed};
use kept::Kept;

mod clipboard;
mod columns;
#[cfg(test)]
mod columns_tests;
mod export;
#[cfg(test)]
mod find_tests;
mod history;
#[cfg(test)]
mod history_tests;
mod kept;
#[cfg(test)]
mod keys_tests;
mod languages;
mod menus;
#[cfg(test)]
mod notes_tests;
mod pointed;
mod reader;
#[cfg(test)]
mod scroll_tests;
#[cfg(test)]
mod table_tests;
mod window;

pub use history::Habits;
pub use kept::Work;
pub use reader::{Reading, Reads};

/// The lab's window: the paper's left edge is at screen x 1, and the page view (`screen.rs`)
/// starts at screen y 60, below the ruler (spec/mouse.md, spec/screen.md).
const SCREEN_X: i32 = 1;
const CONTENT_TOP: i32 = 60;
const RULER_BOTTOM: i32 = CONTENT_TOP;
/// Where the window's title bar starts, below the inactive ruler's scale.
const TITLE_BAR_TOP: i32 = 41;
/// How far a document opens scrolled down: a new document's first line then lies at screen
/// y 64 (V1).
const OPENING_SCROLL: f64 = 85.0;
/// How tall the lab's window shows the page view, from below the ruler to above the
/// horizontal scroll bar; a shell sets its own.
pub const WINDOW_HEIGHT: f64 = 521.0;
/// What one click on a scroll arrow scrolls (V1).
pub const SCROLL_STEP: f64 = 16.0;

/// Where a document opens scrolled: 85 points down, less whole steps until its first line's
/// top is in the window (V1: 69 with a Page Wrap Factor of 6, 53 with header and footer of
/// 30 points).
pub fn opening_scroll(paper: &Paper) -> f64 {
    let first = paper.header.as_points() + paper.wrap.as_points();
    let mut scroll = OPENING_SCROLL;
    while scroll > first && scroll >= SCROLL_STEP {
        scroll -= SCROLL_STEP;
    }
    scroll
}

/// What the document window shows (the View menu): the pages, or the headers and footers that
/// markers bring in, or the footnotes (spec/screen.md, V2c).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ViewKind {
    #[default]
    Document,
    HeaderFooter,
    Footnotes,
}

impl ViewKind {
    /// The view that has a story.
    fn of(part: Part) -> ViewKind {
        match part.home() {
            Home::Body => ViewKind::Document,
            Home::Header(_) | Home::Footer(_) => ViewKind::HeaderFooter,
            Home::Footnote(_) => ViewKind::Footnotes,
        }
    }
}

/// What waits for an alert's OK.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Pending {
    /// Delete (forward or not) with the selection as it is.
    Delete { forward: bool },
    /// Type this over the selection (E5 typeover, retover).
    Type(String),
    /// The same for a page number, a date or a soft hyphen (untested: as typing).
    Insert(String),
    /// Put a page or column break in its place (untested: as Return).
    Break(Break),
    /// Remove the table before this paragraph (T3c delrow, delcol), with the step's name.
    DeleteTable(usize, &'static str),
}

/// The alert that deleting a marker brings (V3).
pub const DELETE_MARKER_ALERT: &str = "This operation will delete a header, footer, or footnote marker.";

/// The same in today's habits, which say what goes with the text.
pub const FOOTNOTE_GOES: &str = "This also deletes the footnote that belongs to this text.";
pub const HEADER_GOES: &str = "This also deletes the header that begins here, on every page that has it.";
pub const FOOTER_GOES: &str = "This also deletes the footer that begins here, on every page that has it.";
pub const SEVERAL_GO: &str = "This also deletes the headers, footers and footnotes that belong to this text.";

/// The alert for pasting text with notes, headers or footers into one (PA1 note-head to
/// tablenote-head).
pub const MARKERS_ONLY_IN_TEXT: &str = "Text containing header, footer, or footnote definitions cannot be inserted in views other than Document View.";

/// The alert for adding columns to a table that would not fit (T3, T3c addcol).
/// WriteThen's own words, for what WriteNow refuses too (SA1).
pub const SEVERAL_STORIES: &str = "The selection goes over more than one header, footer or footnote. Delete or replace the text of one at a time.";
/// OK with a name that another style of the kind has (ST13 renametaken, newtaken); the dialog stays.
pub const STYLE_NAME_TAKEN: &str =
    "There is another style with this name. Please give this one a name of its own.";
pub const TABLE_TOO_WIDE: &str = "The selected columns cannot be added to the table, because it would make the table too wide to fit on the current page.";

/// The alert for removing rows or columns where that would remove the whole table (T3, T3c,
/// T3e selrow); its OK removes the table (T3c delrow, delcol).
pub const TABLE_DELETE_ALL: &str =
    "This operation will delete the entire table, because an entire row or column is selected.";
/// The same in today's habits.
pub const ALL_COLUMNS: &str = "This deletes the whole table, as cells in all of its columns are chosen.";
pub const ALL_ROWS: &str = "This deletes the whole table, as cells in all of its rows are chosen.";

/// The alert for a table taller than a page (T2 long).
pub const TABLE_TOO_TALL: &str =
    "This operation cannot be completed, because it would make the table too tall to fit on the page.";

/// The alert for more rows than a page has room for (T20 rowsup).
pub const ROWS_TOO_TALL: &str = "The selected rows cannot be added to the table, because it would make the table too tall to fit on the current page.";

/// The Insert Table dialog (D1, T1): the format picked, 1 to 8, and the two fields, one of
/// which takes typing; `all` while its text is selected, so that typing replaces it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableDialog {
    pub format: u8,
    /// The dialog of Text to Table, which has the formats alone (T16).
    pub text: bool,
    pub columns: String,
    pub rows: String,
    pub rows_field: bool,
    pub all: bool,
}

impl Default for TableDialog {
    fn default() -> Self {
        let (columns, rows) = ("5".into(), "3".into());
        TableDialog { format: 1, text: false, columns, rows, rows_field: false, all: true }
    }
}

/// What the Format menu offers for tables where the insertion point is (T9, T16): Insert Table;
/// Text to Table in its place with text selected; Table to Text in a table, Insert Table then
/// dimmed. In headers, footers and notes as in the main text (TH1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TableItem {
    Insert,
    FromText,
    ToText,
}

/// The Borders dialog (T4 to T4e), the table palette's tool 9: which lines take the style
/// picked next (solid marks) and the styles picked so far, both for the top, right, bottom
/// and left edges and, with several cells chosen, the level and the upright lines inside.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BordersDialog {
    pub several: bool,
    pub marks: [bool; 6],
    pub styles: [Option<u8>; 6],
}

pub struct Session<M: Metrics> {
    /// The story being edited: the main text, or in the Header/Footer and Footnote views the
    /// header, footer or note the insertion point is in (`target`).
    pub story: Story,
    pub selection: Selection,
    click: Click,
    /// The selection the last click or drag made; None once the text changed.
    clicked: Option<Selection>,
    /// The story `click` was in.
    click_home: Home,
    across: Option<Across>,
    /// The selection as the movement keys with Shift last left it: from it the other keys go on from the
    /// end that moved.
    keyed: Option<Selection>,
    /// The format the next typed character gets, when it was chosen with the insertion point
    /// where it is (⌘B and the like); otherwise typing takes the format before the insertion
    /// point.
    typing: Option<CharFormat>,
    metrics: Widths<M>,
    /// The rest of the document the story is the main text of: kept for saving.
    rest: Document,
    paper: Paper,
    /// The paragraphs a ruler change applies to, while the ruler is active (spec/ruler.md).
    ruler: Option<std::ops::RangeInclusive<usize>>,
    /// The "Line spacing:" dialog a click on the active ruler's value opens: what is typed.
    spacing_dialog: Option<String>,
    habits: Habits,
    /// What Undo can take back, and what was undone.
    history: History,
    /// Whether the next typed character continues the Typing step: true until the selection
    /// is moved or another command runs.
    typing_open: bool,
    clipboard: Option<Clip>,
    /// What Copy Font-Size-Style (⌘3) and Copy Ruler (⌘1) took.
    copied_chars: Option<CharFormat>,
    copied_ruler: Option<ParaFormat>,
    /// The selection the last ⇧⌘L, C, R or J left: another one goes on with its step.
    aligned: Option<Selection>,
    /// The step for the next change of the ruler has begun already.
    ruler_step: bool,
    /// How far the window is scrolled: the page view's y at the window's top.
    pub scroll: f64,
    /// How much of the page view the window shows: the pages' headers, footers and notes are
    /// laid out only for the pages that reach into it.
    pub window_height: f64,
    /// How much of the window is above the first page while it is scrolled to the start: grey that a shell shows
    /// there, and below the last page as well.
    pub above: f64,
    /// How much of the text a screen reader is given, and in what form.
    pub reads: Reads,
    /// How much of that shows, where a shell has scrolled over some of it.
    over: Option<f64>,
    /// Where the lines and pages are, as worked out last.
    kept: std::cell::RefCell<Kept>,
    work: std::cell::Cell<Work>,
    seen: window::Seen,
    /// The last thing to happen was ⌘↓, and it left its line at the window's bottom, or typing that
    /// came to a tall line near it.
    low: bool,
    /// The Change Case dialog is up (replays only).
    change_case_dialog: bool,
    /// The Go to Page dialog's field, and whether all of it is selected.
    page_dialog: Option<(String, bool)>,
    /// The Paragraph Style or Character Style dialog of New…, while it is open (D1, ST1b).
    pub style_dialog: Option<StyleDialog>,
    /// The Edit/Delete Style dialog while it is open: the style selected in its list.
    pub style_list: Option<u8>,
    /// View ▸ Show Markers (⌘Y): markers show as icons and take room (MK1). Off in a new
    /// window.
    pub show_markers: bool,
    /// View ▸ Show Invisibles (⌘;): spaces, tabs and paragraph ends shown (MK2; how they look
    /// is not modelled yet).
    pub show_invisibles: bool,
    /// View ▸ Hide Graphics: every picture shows as a grey box as large as it is (G2 hide).
    pub hide_graphics: bool,
    /// WriteNow Preferences…: straight quotation marks are typed as they are, and the ruler is in
    /// centimetres (D3). They are the shell's to keep, and the same for every document.
    pub straight_quotes: bool,
    pub centimetres: bool,
    /// Another one, "Preserve … after Editing Custom Style" turned off: when a style is edited, its
    /// text loses what was changed by hand (PR1).
    pub drop_changes: bool,
    /// The language of what is shown: of dates and times, and of what the core says of styles. A document has nothing
    /// of it.
    language: crate::words::Language,
    /// The Insert Date/Time… dialog's choices: open while `date_time_open`, and kept for the
    /// next time (MK1: it opened with Updating Marker chosen after a marker was inserted).
    pub date_time: DateTimeChoice,
    pub date_time_open: bool,
    /// The Insert Table dialog, while it is open.
    pub table_dialog: Option<TableDialog>,
    pub borders_dialog: Option<BordersDialog>,
    /// The marks the Borders dialog had at its last OK, which it opens with (T4c mixed; not
    /// at a Cancel, T4f marks).
    border_marks: [bool; 6],
    /// File ▸ Save As…'s dialog, while it is open.
    pub save_dialog: bool,
    /// The selection a double click made, or a drag after one, as long as it is still this one.
    words: Option<Selection>,
    /// What the texts of the table's cells needed before the edit going on.
    needs: Vec<i32>,
    /// The selection that takes along the mark of the paragraph it ends in, where that has no
    /// position of its own: a cell's last paragraph, or one before a table (T11). It holds as
    /// long as the selection is still this one.
    marked: Option<Selection>,
    /// The selection whose moving end shows at the end of its line, though the next line begins at the same place:
    /// there is no space between them, and End or a click went there. As long as it is still this one.
    line_end: Option<Selection>,
    /// What Find or Replace selected, for as long as it is: nobody chose that for Replace All to stay in.
    found: Option<Selection>,
    /// The selection that starts with a table, at the end of the paragraph above it, whose mark it does not
    /// take along (T20 dragup); as long as it is still this one.
    tabled: Option<Selection>,
    /// The cell from which arrows with Shift chose others, and the last one, which the next such arrow moves;
    /// as long as the cells between them are still the ones chosen.
    grown: Option<(usize, usize)>,
    /// The picture a double click chose, as long as it is still the selection: it shows with a
    /// frame and handles (G2 dclick).
    framed: Option<Selection>,
    /// The drag of a chosen picture's handle going on.
    scaling: Option<Scaling>,
    /// The drag of a line between two columns of a table going on.
    column: Option<columns::Drag>,
    /// The Insert Horizontal Line… dialog's choices: open while `line_open`, and kept for the next
    /// time (H2 mixed).
    pub line: HorizontalLine,
    pub line_open: bool,
    /// Whether the Tab key is held: what is typed meanwhile gives tabs their leaders (LD1).
    pub tab_held: bool,
    /// The mouse button is down: what [`Self::extend_view`] does then is a drag, else a
    /// Shift-click.
    pressed: bool,
    /// It went down on a header, footer or footnote on the pages: a drag from there does nothing
    /// (V10 headdrag).
    beside: bool,
    /// The Find/Replace window. Its fields and check boxes keep their state while WriteNow
    /// runs, also from one document to the next.
    pub find: FindWindow,
    pub spelling: SpellingWindow,
    /// The message of an alert that waits for its OK button.
    pub alert: Option<String>,
    /// What the alert's OK does.
    pending: Option<Pending>,
    pub view_kind: ViewKind,
    /// Which of the document's stories `story` is; its slot in `rest` holds an empty story
    /// meanwhile.
    target: Part,
    /// The main text's selection and scroll while another view shows.
    main_selection: Selection,
    /// Where it is: the main text or a table's cell.
    main_part: Part,
    main_scroll: f64,
}

/// A drag of a chosen picture's handle: from where, and how far so far.
#[derive(Clone, Copy, Debug)]
struct Scaling {
    handle: Handle,
    from: (f64, f64),
    by: (i32, i32),
}

/// What Insert Date/Time… inserts: the date or the time, as text or as a marker that shows
/// the current one. A new session starts with Date and Fixed Text (D1, MK1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DateTimeChoice {
    pub time: bool,
    pub marker: bool,
}

/// A style dialog of New… or Edit…: which kind of style it makes, the name in its Name field,
/// and whether all of the name is still selected, as when the dialog opens (D1, ST1b).
#[derive(Clone, Debug, PartialEq)]
pub struct StyleDialog {
    pub kind: StyleKind,
    pub name: String,
    pub all: bool,
    /// The style being edited (Edit… in Edit/Delete Style), or none for New….
    pub editing: Option<u8>,
    /// What the Affects boxes check, as the masks of what the style sets itself (ES3, ES4);
    /// none for a paragraph style based on none, which sets everything and has no boxes (a
    /// character style has them always, ST8).
    pub affects: Option<(u32, u16)>,
    /// The definition so far: the Font, Size and Style menus and the ruler change it while the
    /// dialog is open (D1).
    pub chars: CharFormat,
    pub para: Option<ParaFormat>,
    /// The ⌘ Key pop-up: the key as a style record holds it (see [`style::KEYS`]), 0 for None.
    pub key: u8,
    /// The Next paragraph use pop-up: a paragraph style's number, 0 for This Style.
    pub next: u8,
    /// The Base this style on pop-up: a style's number, 0 for None.
    pub based_on: u8,
    /// Transparent rather than Opaque in a character style's Style menu (ST6 transparent).
    pub transparent: bool,
    /// Whether a style was chosen from the Style menu since the dialog opened.
    pub restyled: bool,
}

impl StyleDialog {
    /// Whether the name cannot be changed: that of a style of WriteNow's own (ES1, ST13 rename).
    pub fn fixed_name(&self) -> bool {
        self.editing.is_some_and(|n| n <= style::TABLE)
    }
}

/// What File ▸ Page Setup sets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PageSetup {
    pub paper: Paper,
    pub numbering: crate::document::Numbering,
}

/// The alert after a Page Setup that makes the columns narrower (P8, P12).
const NARROWER: &str = "The column width is narrower than it used to be.  You may want to reduce your left \
                        and right ruler margins.";
/// What is told instead in today's habits, and only where something has to be done (docs/deviations.md).
const NO_ROOM: &str = "There is hardly any room left for the text between its margins. Drag the margins on the ruler \
                       further apart, or choose fewer columns or larger paper.";
const BEYOND_THE_PAPER: &str = "A table or a picture is wider than this paper, and what is beyond the edge will not be \
                                printed. Make it narrower, or choose larger paper.";

/// The Find/Replace window (spec/dialogs.md, spec/find.md).
#[derive(Clone, Debug, Default)]
pub struct FindWindow {
    pub find_text: String,
    pub replace_text: String,
    pub options: FindOptions,
    /// Whether the window is in front, so that keys go to its fields.
    pub front: bool,
    /// The field that typing goes to: false the Find text field, true Replace with.
    replace_focused: bool,
}

/// A selection, the format that typing takes there, and how far the window is scrolled.
type Before = (history::Spot, Option<CharFormat>, f64);

const NOTHING_WRONG: &str = "No more misspelled words were found.";

/// The Check Spelling window (spec/dialogs.md, spec/spelling.md).
#[derive(Clone, Debug)]
pub struct SpellingWindow {
    pub open: bool,
    /// Its check box: a guess put in goes on to the next word.
    pub check_after_replace: bool,
    /// The guesses for the word found last, as buttons.
    pub guesses: Vec<String>,
    /// How many of them, from the first, are dimmed: all after one was put in and the search did not
    /// go on, the first when it is the word itself, which is right.
    pub dimmed: usize,
    /// What the window says instead of guesses, or nothing.
    pub message: &'static str,
    /// What was selected when it was last used.
    at: Option<(Part, Selection)>,
    /// Where the insertion point was, and the window, when the check began by itself, until something else is
    /// done.
    before: Option<Box<Before>>,
    /// Where there are more than one, each paragraph goes by the one that knows more of its words.
    lists: Vec<Arc<Words>>,
    learned: BTreeSet<String>,
    /// The words of the lists that Forget has taken away.
    forgotten: BTreeSet<String>,
    ignored: BTreeSet<String>,
}

impl Default for SpellingWindow {
    fn default() -> Self {
        SpellingWindow {
            open: false,
            check_after_replace: true,
            guesses: Vec::new(),
            dimmed: 0,
            message: "",
            at: None,
            before: None,
            lists: vec![Arc::default()],
            learned: BTreeSet::new(),
            forgotten: BTreeSet::new(),
            ignored: BTreeSet::new(),
        }
    }
}

/// Where the Find/Replace window's controls are on the lab's 800 by 600 screen.
mod find_window {
    pub const TOP: i32 = 486;
    pub const LEFT: i32 = 174;
    pub const RIGHT: i32 = 628;
    pub const FIND_FIELD: std::ops::RangeInclusive<i32> = 507..=528;
    pub const REPLACE_FIELD: std::ops::RangeInclusive<i32> = 532..=553;
    pub const BUTTONS: std::ops::RangeInclusive<i32> = 560..=579;
    pub const BOXES: std::ops::RangeInclusive<i32> = 585..=600;
}

/// Takes a style's number from a story's text, whose format stays. Its paragraphs get the number `to`: 0, for
/// the story's own style, or Body Style in a table's cell, where each names one (as ST9 delstyle).
fn forget_style(story: &mut Story, number: u8, to: u8) {
    story.rulers_mut().filter(|r| r.style == number).for_each(|r| r.style = to);
    for p in &mut story.paragraphs {
        p.change_format_on(0, |f| {
            if f.style == number { CharFormat { style: 0, ..f.clone() } } else { f.clone() }
        });
        let cells = p.table_before.as_deref_mut().into_iter().flat_map(|t| &mut t.cells);
        cells.for_each(|c| forget_style(&mut c.story, number, style::BODY));
    }
}

/// Cut or copied text, with what its markers bring in.
#[derive(Clone)]
struct Clip {
    story: Story,
    attached: Attached,
    /// Cells of a table, copied or cut with several chosen: `story` is an empty paragraph, a
    /// table of the cells and the paragraph after it.
    cells: bool,
    /// Words selected by a double click, which get spaces round them when pasted (E9).
    words: bool,
    /// The style of a paragraph that names none: its story's own.
    own: u8,
    source: clipboard::Source,
}

/// The document's stories besides the main text.
#[derive(Clone)]
struct Stories {
    headers: Vec<Story>,
    footers: Vec<Story>,
    footnotes: Vec<Story>,
    header_pages: Vec<Pages>,
    footer_pages: Vec<Pages>,
}

impl Stories {
    fn of(doc: &Document) -> Stories {
        Stories {
            headers: doc.headers.clone(),
            footers: doc.footers.clone(),
            footnotes: doc.footnotes.clone(),
            header_pages: doc.header_pages.clone(),
            footer_pages: doc.footer_pages.clone(),
        }
    }

    fn are_of(&self, doc: &Document) -> bool {
        let Stories { headers, footers, footnotes, header_pages, footer_pages } = self;
        (headers, footers, footnotes) == (&doc.headers, &doc.footers, &doc.footnotes)
            && (header_pages, footer_pages) == (&doc.header_pages, &doc.footer_pages)
    }

    fn put_in(self, doc: &mut Document) {
        (doc.headers, doc.footers, doc.footnotes) = (self.headers, self.footers, self.footnotes);
        (doc.header_pages, doc.footer_pages) = (self.header_pages, self.footer_pages);
    }
}

/// Where a selection that goes from one header, footer or note into another began (SA1). The session's
/// own selection is then what it has of the story its other end is in.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Across {
    home: Home,
    anchor: Position,
    /// The story being edited and the selection in it: with another one there it is over.
    with: (Part, Selection),
}

/// Edit ▸ Change Case…: the dialog's three buttons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Case {
    /// Capitalize Words.
    Capitalize,
    Lower,
    /// The default button.
    Upper,
}

/// A change of character format that a Style menu item makes. All of them are one "Style
/// Change" for Undo (E3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StyleCommand {
    /// Plain Text (⌘T): every style off; font, size, colour and Superscript stay (E3 plain, plainup).
    Plain,
    Bold,
    Italic,
    /// ⌘U: single underline.
    Underline,
    /// A kind from the Underline submenu (E3: Double, Dotted). Choosing the kind the first
    /// character already has takes it off, like ⌘U (dunder2).
    UnderlineAs(Underline),
    Outline,
    Shadow,
    Condense,
    Extend,
    Strike,
    /// Superscript and Subscript move text up or down from where it is, None puts it back. In today's habits
    /// they go from the line, and the one that the first character already has puts it back too.
    Superscript,
    NoScript,
    Subscript,
    /// So many points up, or down if negative: ⌘H and ⌘L on selected text (L10).
    Shift(i8),
    /// A swatch of the Color palette.
    Color(Rgb),
}

/// Where the text of a table's cell begins in the story that the table stands in, above its paragraph `p`.
fn cell_corner(table: &crate::document::Table, c: usize, layout: &Layout, p: usize) -> (f64, f64) {
    let r = table.cells[c].rect;
    let (left, top) = (table.left(layout.width), layout.table_top(p, table));
    (left + f64::from(r.left) + crate::table::INSET, top + f64::from(r.top) + crate::table::INSET)
}

impl<M: Metrics> Session<M> {
    /// A new, empty document.
    pub fn new(metrics: M) -> Session<M> {
        Session::open(Document { paper: Paper::LETTER, ..Document::default() }, metrics)
    }

    /// Opens a document of WriteNow 2.2 or older ([`crate::wn2`]). Where the file does not say how
    /// high the header or the footer is, it is as high as its text (O1, G2 header).
    pub fn open_older(document: Document, metrics: M) -> Session<M> {
        let Paper { header, footer, .. } = document.paper;
        let mut session = Session::open(document, metrics);
        session.fit_bands(true, true);
        for (band, said) in [(&mut session.paper.header, header), (&mut session.paper.footer, footer)] {
            if said != crate::wn2::NOT_MEASURED {
                *band = said;
            }
        }
        session
    }

    /// A session on a document, with the insertion point at the start of its main text.
    pub fn open(mut document: Document, metrics: M) -> Session<M> {
        let roomy = document.has_rooms();
        let start = Position::new(0, 0);
        let mut story = std::mem::take(&mut document.body);
        if story.paragraphs.is_empty() {
            story = Story::default();
        }
        let paper = document.paper;
        let mut session = Session {
            story,
            selection: Selection::caret(start),
            click: Click { unit: Unit::Char, from: start, to: start },
            clicked: None,
            click_home: Home::Body,
            across: None,
            keyed: None,
            typing: None,
            paper,
            rest: document,
            metrics: Widths::new(metrics, paper.fractional),
            ruler: None,
            spacing_dialog: None,
            habits: Habits::default(),
            history: History::default(),
            typing_open: false,
            clipboard: None,
            copied_chars: None,
            copied_ruler: None,
            aligned: None,
            ruler_step: false,
            scroll: opening_scroll(&paper),
            window_height: WINDOW_HEIGHT,
            above: 0.0,
            reads: Reads::default(),
            over: None,
            seen: window::Seen::default(),
            kept: Default::default(),
            work: Default::default(),
            low: false,
            change_case_dialog: false,
            page_dialog: None,
            style_dialog: None,
            style_list: None,
            show_markers: false,
            show_invisibles: false,
            hide_graphics: false,
            straight_quotes: false,
            drop_changes: false,
            centimetres: false,
            language: crate::words::Language::default(),
            date_time: DateTimeChoice::default(),
            date_time_open: false,
            framed: None,
            scaling: None,
            column: None,
            line: HorizontalLine::default(),
            line_open: false,
            tab_held: false,
            table_dialog: None,
            borders_dialog: None,
            marked: None,
            line_end: None,
            found: None,
            grown: None,
            tabled: None,
            words: None,
            needs: Vec::new(),
            border_marks: [true, true, true, true, false, false],
            save_dialog: false,
            pressed: false,
            beside: false,
            find: FindWindow::default(),
            spelling: SpellingWindow::default(),
            alert: None,
            pending: None,
            view_kind: ViewKind::Document,
            target: Part::Body,
            main_selection: Selection::caret(start),
            main_part: Part::Body,
            main_scroll: opening_scroll(&paper),
        };
        if roomy {
            session.make_room();
        }
        session
    }

    /// Opens a text file that is to look like the user's default document, whose selection is `at`: with its paper and
    /// styles, and in the font and with the ruler that typing there would have. Its words, headers and notes stay out.
    pub fn open_text_like(document: Document, at: &WindowPlace, text: Document, metrics: M) -> Session<M> {
        let mut like = Session::open_at(document, metrics, at);
        let chars = like.typing_format();
        let format = like.story.paragraphs[like.selection.start().paragraph].format.clone();
        let mut doc =
            Document { paper: like.paper, styles: like.rest.styles, body: text.body, ..Document::default() };
        doc.numbering = like.rest.numbering;
        if !doc.paper.fixed_bands {
            // They were as high as its own needed.
            (doc.paper.header, doc.paper.footer) = (Paper::LETTER.header, Paper::LETTER.footer);
        }
        for p in &mut doc.body.paragraphs {
            p.format = format.clone();
            p.change_format_on(0, |_| chars.clone());
        }
        like.metrics.fractional = doc.paper.fractional;
        Session::open(doc, like.metrics.metrics)
    }

    /// File ▸ Page Setup's settings.
    pub fn page_setup(&self) -> PageSetup {
        PageSetup { paper: self.paper, numbering: self.rest.numbering }
    }

    /// OK in File ▸ Page Setup. False, with nothing changed, for a Page Wrap Factor that WriteNow
    /// refuses (P9: 6 to 64 points are taken) or a Ruler Reduction (D3 clean: 25 to 400). A narrower column brings an
    /// alert (P8, P12); in today's habits only one that leaves too little room.
    /// Header and footer keep the height that they need, also when Set Header/Footer Height goes off again (P17
    /// unsethf, HB1 setupsame to setupoff). It is a step for Undo (US1 nsetup, US4).
    pub fn set_page_setup(&mut self, mut setup: PageSetup) -> bool {
        let wrap = setup.paper.wrap.as_points();
        // One the document came with may stay.
        let ruler = setup.paper.ruler;
        if ruler != self.paper.ruler && !(25..=400).contains(&ruler) {
            return false;
        }
        if !(6.0..=64.0).contains(&wrap) || setup.paper.width.0 <= 0 || setup.paper.height.0 <= 0 {
            return false;
        }
        setup.paper.columns = setup.paper.columns.max(1);
        let before = self.paper;
        self.begin_styles("Page Setup");
        if let Some(before) = self.history.before() {
            before.setup = Some((self.paper, self.rest.numbering));
        }
        if !setup.paper.fixed_bands {
            (setup.paper.header, setup.paper.footer) = if before.fixed_bands {
                (Paper::LETTER.header, Paper::LETTER.footer)
            } else {
                (before.header, before.footer)
            };
        }
        (self.paper, self.rest.numbering) = (setup.paper, setup.numbering);
        self.metrics.fractional = self.paper.fractional;
        if self.paper.ruler != before.ruler {
            self.reduce_rulers(before.ruler, self.paper.ruler);
        } else if self.paper.fractional != before.fractional {
            // The rows grow with their text (T23).
            self.for_each_story(|_, _, _| {});
        }
        // On other paper their lines break elsewhere.
        if self.paper != before {
            self.fit_bands(true, true);
        }
        if self.paper.column_width() < before.column_width() {
            self.alert = match self.habits {
                Habits::WriteNow => Some(NARROWER.to_owned()),
                Habits::Today => {
                    let (now, then) = (self.paper.column_width(), before.column_width());
                    self.too_narrow(now).filter(|told| self.too_narrow(then) != Some(told)).map(str::to_owned)
                }
            };
        }
        self.end_step();
        true
    }

    /// What is wrong with the main text in columns of this width: margins with less than an inch between them, or a
    /// table or a picture that goes beyond the column.
    fn too_narrow(&self, column: Twips) -> Option<&'static str> {
        let story = self.now(Home::Body);
        let paragraphs = &story.paragraphs;
        let room = |f: &ParaFormat| (column - f.left_margin - f.right_margin).0;
        if paragraphs.iter().any(|p| room(&p.format) < Twips::inches(1).0) {
            return Some(NO_ROOM);
        }
        let column = column.as_points();
        let beyond = |p: &Paragraph| {
            let table =
                p.table_before.as_deref().is_some_and(|t| t.left(column) + f64::from(t.rect.right) > column);
            let left = p.format.left_margin.min(p.format.first_line).as_points();
            table || p.runs().iter().any(|r| r.graphic.as_ref().is_some_and(|g| left + g.width() > column))
        };
        paragraphs.iter().any(beyond).then_some(BEYOND_THE_PAPER)
    }

    /// Another Ruler Reduction: every ruler goes along, the styles' too (D3 again, mixed).
    fn reduce_rulers(&mut self, from: u16, to: u16) {
        for n in 1..=u8::MAX {
            if let Some(para) = self.rest.styles.get_mut(n).and_then(|s| s.para.as_mut()) {
                crate::ruler::reduce(para, from, to);
            }
        }
        self.for_each_story(|story, _, _| {
            story.rulers_mut().for_each(|r| crate::ruler::reduce(r, from, to));
        });
        if let Some(copied) = &mut self.copied_ruler {
            crate::ruler::reduce(copied, from, to);
        }
        self.ruler = None;
    }

    /// The marks on the ruler.
    pub fn ruler_scale(&self) -> crate::ruler::Scale {
        crate::ruler::Scale { reduction: self.paper.ruler, centimetres: self.centimetres }
    }

    /// The stories Find and Replace All go through, as one text in this order: the main text with
    /// its tables' cells, where the main text or a cell is worked on; all footnotes, or all
    /// headers and footers in view, where one of them is (S2; for headers and footers S2 had
    /// only one, the rest is by analogy). In today's habits all of the document.
    fn searched(&self) -> Vec<(Part, std::ops::Range<usize>)> {
        match self.target.home() {
            _ if self.habits == Habits::Today => self.all_places(),
            Home::Body => self.places(Home::Body),
            Home::Footnote(_) => {
                (0..self.rest.footnotes.len()).flat_map(|i| self.places(Home::Footnote(i))).collect()
            }
            home => {
                let homes = self.homes_of(ViewKind::HeaderFooter);
                let homes = if homes.contains(&home) { homes } else { vec![home] };
                homes.into_iter().flat_map(|h| self.places(h)).collect()
            }
        }
    }

    /// The main text with its tables' cells, then the headers and footers, then the notes.
    fn all_places(&self) -> Vec<(Part, std::ops::Range<usize>)> {
        let views = [ViewKind::Document, ViewKind::HeaderFooter, ViewKind::Footnotes];
        views.into_iter().flat_map(|v| self.homes_of(v)).flat_map(|home| self.places(home)).collect()
    }

    /// A story and its tables' cells in the order of the text.
    fn places(&self, home: Home) -> Vec<(Part, std::ops::Range<usize>)> {
        let story = self.story_at(home);
        let mut out = Vec::new();
        let mut from = 0;
        for (i, p) in story.paragraphs.iter().enumerate() {
            if let Some(t) = &p.table_before {
                out.push((home.into(), from..i));
                out.extend((0..t.cells.len()).map(|c| {
                    let cell = Part::Cell(home, i, c);
                    (cell, 0..self.story_of(cell).paragraphs.len())
                }));
                from = i;
            }
        }
        out.push((home.into(), from..story.paragraphs.len()));
        out
    }

    /// Find, and Edit ▸ Find Again: selects the next match of the Find text, or says "Text not
    /// found." (S1, S2). In today's habits it goes on at the other end by itself, and into the other
    /// views, so that it finds the text if it is anywhere.
    pub fn find_next(&mut self) {
        let (start, end) = (self.selection.start(), self.selection.end());
        let searched = self.searched();
        let at = searched
            .iter()
            .position(|(part, range)| *part == self.target && range.contains(&start.paragraph))
            .unwrap_or(0);
        let places: Vec<find::Place> = searched
            .iter()
            .map(|(part, range)| find::Place { story: self.story_of(*part), paragraphs: range.clone() })
            .collect();
        let mut options = self.find.options;
        options.wrap_around |= self.habits == Habits::Today;
        match find::find(&places, at, start, end, &self.find.find_text, &options) {
            Some((place, a, b)) => {
                let part = searched[place].0;
                self.show(ViewKind::of(part));
                self.retarget(part);
                self.select(Selection { anchor: a, active: b, goal_x: None });
                self.found = Some(self.selection);
                self.typing = None;
                self.typing_open = false;
                self.reveal(a);
            }
            None => self.alert = Some("Text not found.".to_owned()),
        }
    }

    /// Replace: the selection becomes the Replace with text, which stays selected (S1 "one"),
    /// whether or not it is a match (S2 mismatch). With an insertion point it does nothing
    /// (S1 "nosel").
    pub fn replace(&mut self) {
        if !self.refuses_pieces() && !self.selection.is_empty() {
            self.replace_selection(&find::field(&self.find.replace_text));
            self.found = Some(self.selection);
        }
    }

    /// Puts a text in the place of the selection and selects it. A note whose reference is in the
    /// selection stays, behind it, where WriteNow drops it without a word (S3 notefind, notein, headin).
    fn replace_selection(&mut self, text: &str) {
        self.begin("Replace");
        let format = self.typing_format_for_selection();
        self.take_table();
        let (start, mut to) = (self.selection.start(), self.selection.end());
        // A table goes with the notes in it.
        let mut paragraphs = self.story.paragraphs[start.paragraph + 1..=to.paragraph].iter();
        if paragraphs.any(|p| p.table_before.is_some()) {
            self.delete_selected();
            to = start;
        }
        let (end, _) = self.story.replace(start, to, &compose(text), &format);
        self.caret(end);
        self.select(Selection { anchor: start, active: end, goal_x: None });
        self.finish();
    }

    /// Replace All: every match in what Find goes through, from its start and whatever is
    /// selected (S2 middle, selected, allback), each in its first character's format (S2 bold);
    /// the insertion point ends after the last replacement, and an alert says how many were
    /// replaced (S1). Undo takes all of it back. In today's habits it is every match in the document, or in
    /// the selection if that is more than a word, no match itself and not what Find or Replace selected; the
    /// selection stays where it is.
    pub fn replace_all(&mut self) {
        let searched = self.searched();
        let mut hits = Vec::new();
        for (part, range) in searched {
            let place = find::Place { story: self.story_of(part), paragraphs: range };
            let found = find::all_matches(&place, &self.find.find_text, &self.find.options);
            hits.extend(found.into_iter().map(|(a, b)| (part, a, b)));
        }
        let today = self.habits == Habits::Today;
        let own = (self.target, self.selection.start(), self.selection.end());
        let found = self.found == Some(self.selection) || hits.contains(&own);
        let selected = today && self.selects_words() && !found;
        if selected {
            let selection = self.selected_text();
            hits.retain(|&hit| selection.iter().any(|&(part, s)| takes(part, s, hit)));
        }
        let Some(&(last, ..)) = hits.last() else {
            let nothing = if selected { "Text not found in the selection." } else { "Text not found." };
            self.alert = Some(nothing.to_owned());
            return;
        };
        self.begin("Replace");
        let mut doc = self.document();
        let text = compose(&find::field(&self.find.replace_text)).into_owned();
        let mut end = None;
        // Where the selection is, and the one in the main text while another view shows.
        let (anchor, main) = (self.anchor(), self.main_selection);
        let anchor = (if anchor.0 == self.target.home() { self.target } else { anchor.0.into() }, anchor.1);
        let mut kept = [
            anchor,
            (self.target, self.selection.active),
            (self.main_part, main.anchor),
            (self.main_part, main.active),
        ];
        // Where paragraphs came or went in a story, and how many: a table below has another place then.
        let mut shifts: Vec<(Part, usize, isize)> = Vec::new();
        // From the last to the first, so that the places of those still to do stay right.
        for &(part, a, b) in hits.iter().rev() {
            let story = slot(&mut doc, part);
            let paragraph = &story.paragraphs[a.paragraph];
            let first = paragraph.text()[a.offset..].chars().next().map_or(0, char::len_utf8);
            let format = paragraph.format_at(a.offset + first).clone();
            let (after, behind) = story.replace(a, b, &text, &format);
            if behind.paragraph != b.paragraph {
                shifts.push((part, b.paragraph, behind.paragraph as isize - b.paragraph as isize));
            }
            end = Some(match end {
                None => after,
                Some(e) if part == last => moved(e, b, behind),
                Some(e) => e,
            });
            for (_, at) in kept.iter_mut().filter(|(p, at)| *p == part && *at > a) {
                *at = if *at < b { after } else { moved(*at, b, behind) };
            }
        }
        let bands = doc.headers.iter_mut().chain(&mut doc.footers);
        for story in bands.chain(&mut doc.footnotes).chain([&mut doc.body]) {
            for t in story.paragraphs.iter_mut().filter_map(|p| p.table_before.as_deref_mut()) {
                crate::table::refit(t, &self.metrics, &[]);
            }
        }
        let now = |part: Part| match part {
            Part::Cell(home, p, c) => {
                let here = shifts.iter().filter(|(part, ..)| *part == home.into());
                let p = here.fold(p, |p, &(_, at, by)| if p > at { p.strict_add_signed(by) } else { p });
                Part::Cell(home, p, c)
            }
            part => part,
        };
        (self.target, self.main_part) = (now(self.target), now(self.main_part));
        self.story = std::mem::take(slot(&mut doc, self.target));
        self.rest = doc;
        self.caret(Position::new(0, 0));
        self.note_needs();
        let any = |band: fn(Home) -> bool| hits.iter().any(|(part, ..)| band(part.home()));
        self.fit_bands(any(|h| matches!(h, Home::Header(_))), any(|h| matches!(h, Home::Footer(_))));
        if today {
            let [anchor, active, main_anchor, main_active] = kept;
            self.main_selection = Selection { anchor: main_anchor.1, active: main_active.1, goal_x: None };
            if anchor.0.home() == active.0.home() {
                self.select(Selection { anchor: anchor.1, active: active.1, goal_x: None });
            } else {
                self.select_over((anchor.0.home(), anchor.1), (active.0.home(), active.1), None);
            }
            self.found = found.then_some(self.selection);
        } else {
            self.retarget(now(last));
            self.caret(end.expect("a match"));
        }
        self.finish();
        self.alert = Some(match hits.len() {
            1 if selected => "1 occurrence was replaced in the selection.".to_owned(),
            1 if today => "1 occurrence was replaced.".to_owned(),
            n if selected => format!("{n} occurrences were replaced in the selection."),
            n => format!("{n} occurrences were replaced."),
        });
    }

    /// Whether the selection is more than a word: Replace All then stays in it.
    fn selects_words(&self) -> bool {
        self.pieces().is_some()
            || self.chosen_cells() > 1
            || self.selection.anchor.paragraph != self.selection.active.paragraph
            || {
                let text = self.story.paragraphs[self.selection.start().paragraph].text();
                let text = &text[self.selection.start().offset..self.selection.end().offset];
                text.trim().contains(char::is_whitespace)
            }
    }

    /// What is selected in each story or cell.
    fn selected_text(&self) -> Vec<(Part, Selection)> {
        if let Some(pieces) = self.pieces() {
            return pieces.into_iter().map(|(home, selection)| (home.into(), selection)).collect();
        }
        let Part::Cell(home, p, _) = self.target else { return vec![(self.target, self.selection)] };
        if self.chosen_cells() < 2 {
            return vec![(self.target, self.selection)];
        }
        let cells = self.table().into_iter().flat_map(|t| t.cells.iter().enumerate());
        let chosen = cells.filter(|(_, cell)| cell.is_chosen()).map(|(c, _)| Part::Cell(home, p, c));
        let whole = |part| {
            let (start, end) = (Position::new(0, 0), self.story_of(part).end());
            (part, Selection { anchor: start, active: end, goal_x: None })
        };
        chosen.map(whole).collect()
    }

    /// What Learn and Forget have done to the lists, for the shell to keep and give to its other
    /// documents, where WriteNow knows it too (SP1 forget, SP4 forgetnew): the words Learn has added,
    /// and with a hyphen before them those that Forget has taken away.
    pub fn learned_words(&self) -> impl Iterator<Item = String> {
        let (learned, forgotten) = (self.spelling.learned.iter(), self.spelling.forgotten.iter());
        learned.cloned().chain(forgotten.map(|w| format!("-{w}")))
    }

    pub fn set_learned_words<'a>(&mut self, words: impl Iterator<Item = &'a str>) {
        let plain = |w: &&str| spelling::plain(w.trim_start_matches('-'));
        let (forgotten, learned): (Vec<_>, Vec<_>) =
            words.filter(|w| !plain(w).is_empty()).partition(|w| w.starts_with('-'));
        self.spelling.learned = learned.iter().map(plain).collect();
        self.spelling.forgotten = forgotten.iter().map(plain).collect();
    }

    /// Edit ▸ Check Spelling… (⌘E): opens the window. In today's habits it begins with Check, but where one
    /// word is selected, which it shows as WriteNow does.
    pub fn open_spelling(&mut self) {
        if self.checks_next() {
            return self.check_spelling();
        }
        // With several cells chosen it only shows the first word.
        let begins = self.habits == Habits::Today && self.chosen_cells() < 2;
        let before = begins.then(|| self.as_before());
        self.look_up(before);
    }

    /// Looks up again what is selected, after a change of the lists. A check that began by itself goes on where
    /// the word is right after all, and one that found nothing wrong begins again.
    pub fn look_up_again(&mut self) {
        let goes_on = self.checks_next();
        let ended = goes_on && self.habits == Habits::Today && self.spelling.message == NOTHING_WRONG;
        let before = self.spelling.before.take().or_else(|| ended.then(|| self.as_before()));
        self.look_up(before.filter(|_| goes_on));
    }

    fn as_before(&self) -> Box<Before> {
        Box::new((self.spot(), self.typing.clone(), self.scroll))
    }

    /// Shows the selected word. With `before` it begins to check, but where one word was selected, and it can be
    /// stopped as if nothing had been done.
    fn look_up(&mut self, before: Option<Box<Before>>) {
        self.look_up_selected();
        let Some(before) = before else { return };
        let (part, was) = before.0.place();
        let now = self.selection;
        let one =
            part == self.target && !was.is_empty() && now.start() <= was.start() && was.end() <= now.end();
        let nothing = self.spelling.guesses.is_empty() && self.spelling.message.is_empty();
        if nothing || self.spelling.dimmed == 1 && !one {
            self.check_spelling();
        }
        if self.spelling.message == NOTHING_WRONG {
            self.go_back(*before);
            self.spelling.at = Some((self.target, self.selection));
        } else if (self.target, self.selection) != (part, was) {
            self.spelling.before = Some(before);
        }
    }

    fn go_back(&mut self, (spot, typing, scroll): Before) {
        self.go_to_spot(spot);
        (self.typing, self.scroll) = (typing, scroll);
    }

    /// Whether the check has begun by itself and nothing was done since: whoever goes on typing then does that
    /// where the insertion point was, and not in the place of a word.
    pub fn check_began(&self) -> bool {
        self.spelling.before.is_some() && self.checks_next()
    }

    /// Ends such a check, everything being as it was before. Whether there was one.
    fn stop_check(&mut self) -> bool {
        let began = self.check_began();
        if let Some(before) = self.spelling.before.take().filter(|_| began) {
            self.go_back(*before);
            self.spelling.message = "";
            self.spelling.guesses.clear();
        }
        began
    }

    /// The window opens. With text selected it takes the first word that has some of it, right or wrong, and
    /// shows its guesses; a right one is itself the first, dimmed (SP1 selected, SP4 closed, notesall, chosen,
    /// rightfirst, rightpart).
    fn look_up_selected(&mut self) {
        let s = &mut self.spelling;
        (s.open, s.message, s.dimmed) = (true, "", 0);
        s.at = Some((self.target, self.selection));
        s.guesses.clear();
        if self.selection.is_empty() && self.pieces().is_none() && self.chosen_cells() < 2 {
            return;
        }
        let first = self.selected_text().into_iter().find_map(|(part, selection)| {
            let (from, to) = (selection.start(), selection.end());
            let mut paragraphs = from.paragraph..=to.paragraph;
            let first = paragraphs.find_map(|p| {
                self.words_in(part, p).into_iter().find(|(start, end, _)| *end > from && *start < to)
            });
            first.map(|(start, end, word)| (part, start, end, word))
        });
        let right = first
            .as_ref()
            .filter(|(part, start, _, word)| self.is_spelled(word, self.list_at(*part, start.paragraph)))
            .map(|(.., word)| word.clone());
        self.show_wrong(first);
        if let Some(word) = right {
            (self.spelling.message, self.spelling.dimmed) = ("", 1);
            self.spelling.guesses.insert(0, word.trim_end_matches('-').to_owned());
        }
    }

    /// Whether ⌘E is Check Next, as it is in WriteNow with the window in front (M5 spelling). A shell's
    /// window may leave the keyboard to the text: here it is until something else is selected.
    pub fn checks_next(&self) -> bool {
        self.spelling.open && self.spelling.at == Some((self.target, self.selection))
    }

    pub fn close_spelling(&mut self) {
        self.stop_check();
        self.spelling.open = false;
    }

    /// Check: selects the next word that is in none of the lists, after the selection or the
    /// insertion point, on past the end of the text to the same place again: the main text with
    /// its tables' cells, then the headers and footers, then the notes, each in its view (SP3
    /// stories, with one header and one note; footers by analogy).
    pub fn check_spelling(&mut self) {
        self.spelling.before = None;
        let places = self.all_places();
        let from = self.selection.end();
        let at = places
            .iter()
            .position(|(part, range)| *part == self.target && range.contains(&from.paragraph))
            .unwrap_or(0);
        let mut lists = self.lists_in(&places);
        let mut wrong_in = |k: usize, near: &dyn Fn(Position) -> bool| {
            let (part, mut paragraphs) = places[k].clone();
            paragraphs.find_map(|p| {
                if ![0, usize::MAX].iter().any(|&offset| near(Position::new(p, offset))) {
                    return None;
                }
                let words = self.words_in(part, p);
                if !words.iter().any(|(_, end, _)| near(*end)) {
                    return None;
                }
                let list = lists.of(k, p, &words);
                words
                    .into_iter()
                    .find(|(_, end, word)| near(*end) && !self.is_spelled(word, list))
                    .map(|(start, end, word)| (part, start, end, word))
            })
        };
        let others = (at + 1..places.len()).chain(0..at);
        let found = wrong_in(at, &|end| end > from)
            .or_else(|| others.into_iter().find_map(|k| wrong_in(k, &|_| true)))
            .or_else(|| wrong_in(at, &|end| end <= from));
        self.show_wrong(found);
    }

    /// Selects a wrong word and gives its guesses, or says that there is none.
    fn show_wrong(&mut self, found: Option<(Part, Position, Position, String)>) {
        let Some((part, start, end, word)) = found else {
            (self.spelling.message, self.spelling.dimmed) = (NOTHING_WRONG, 0);
            self.spelling.guesses.clear();
            self.spelling.at = Some((self.target, self.selection));
            return;
        };
        self.show(ViewKind::of(part));
        self.retarget(part);
        self.select(Selection { anchor: start, active: end, goal_x: None });
        self.typing = None;
        self.typing_open = false;
        let guesses = self.guesses_for(&word, self.list_at(part, start.paragraph));
        self.spelling.message = if guesses.is_empty() { "No guesses." } else { "" };
        (self.spelling.guesses, self.spelling.dimmed) = (guesses, 0);
        self.spelling.at = Some((self.target, self.selection));
        self.reveal(start);
    }

    /// A guess's button: it takes the place of the selected word, and with Check after replace
    /// the search goes on; without, it stays selected and the guesses are dimmed (SP3 guess,
    /// guessoff). Undo calls it "Replace" (guessundo).
    pub fn use_guess(&mut self, i: usize) {
        let Some(guess) = self.spelling.guesses.get(i).cloned() else { return };
        if i < self.spelling.dimmed || self.selection.is_empty() {
            return;
        }
        // With something else selected, as after Undo, the guesses are another word's.
        if self.habits == Habits::Today && !self.checks_next() {
            return self.look_up_selected();
        }
        self.replace_selection(&guess);
        if self.spelling.check_after_replace {
            self.check_spelling();
        } else {
            self.spelling.dimmed = self.spelling.guesses.len();
            self.spelling.at = Some((self.target, self.selection));
        }
    }

    /// Ignore: passes over the selected word in this document from now on, and goes on (SP1
    /// ignore; in the next document it was wrong again, SP3 ignored).
    pub fn ignore_word(&mut self) {
        if let Some(word) = self.word_to_check() {
            self.spelling.ignored.insert(word);
            self.check_spelling();
        }
    }

    /// Learn: the same for good, however it is written (SP1 learn).
    pub fn learn_word(&mut self) {
        if let Some(word) = self.word_to_check() {
            self.spelling.forgotten.remove(&word);
            self.spelling.learned.insert(word);
            self.check_spelling();
        }
    }

    /// Forget: the word counts as wrong from now on, one that Learn added and one of the lists' own,
    /// also in other documents; the window then says nothing (SP1 forget, with the insertion point
    /// before the word; SP4 forgetword, forgetnew).
    pub fn forget_word(&mut self) {
        let Some(word) = self.word_to_check() else { return };
        let s = &mut self.spelling;
        s.learned.remove(&word);
        s.ignored.remove(&word);
        if s.lists.iter().any(|list| list.has(&word)) {
            s.forgotten.insert(word);
        }
        (s.message, s.dimmed, s.before) = ("", 0, None);
        s.guesses.clear();
    }

    /// The word that starts the selection or has the insertion point in it or at its end.
    fn word_to_check(&self) -> Option<String> {
        let at = self.selection.start();
        let place = Place { story: &self.story, paragraphs: at.paragraph..at.paragraph + 1 };
        let words = spelling::words(&place);
        let after = words.iter().find(|(start, end, _)| *start <= at && at < *end);
        let word = after.or_else(|| words.iter().find(|(_, end, _)| *end == at));
        word.map(|(_, _, word)| spelling::plain(word))
    }

    /// A click in the Find/Replace window.
    fn find_window_click(&mut self, x: i32, y: i32) {
        use find_window::*;
        self.find.front = true;
        if FIND_FIELD.contains(&y) {
            self.find.replace_focused = false;
        } else if REPLACE_FIELD.contains(&y) {
            self.find.replace_focused = true;
        } else if BUTTONS.contains(&y) {
            match x {
                ..=240 => self.find_next(),
                241..=335 => self.replace(),
                336..=500 => {
                    self.replace();
                    self.find_next();
                }
                _ => self.replace_all(),
            }
        } else if BOXES.contains(&y) {
            let o = &mut self.find.options;
            let flag = match x {
                ..=300 => &mut o.backward,
                301..=415 => &mut o.wrap_around,
                416..=520 => &mut o.whole_word,
                _ => &mut o.match_case,
            };
            *flag = !*flag;
        }
    }

    fn find_field(&mut self) -> &mut String {
        if self.find.replace_focused { &mut self.find.replace_text } else { &mut self.find.find_text }
    }

    /// The end of a step: tables, headers and the window follow what it did.
    fn finish(&mut self) {
        self.fit_all();
        self.end_step();
    }

    fn fit_all(&mut self) {
        self.settle();
        if matches!(self.target, Part::Cell(..)) {
            let before = std::mem::take(&mut self.needs);
            self.edit_table(|t, m| {
                crate::table::refit(t, m, &before);
                crate::table::show_chosen(t);
            });
        }
        // The bands follow the text typed in a header or footer, and markers that came or went (HB1
        // markgone), also where another header came for each that went.
        let homes = self.pieces().map_or(vec![self.target.home()], |p| p.iter().map(|p| p.0).collect());
        let edited = [
            homes.iter().any(|h| matches!(h, Home::Header(_))),
            homes.iter().any(|h| matches!(h, Home::Footer(_))),
        ];
        let [headers, footers] = self.history.bands_changed(&self.rest);
        self.fit_bands(edited[0] || headers, edited[1] || footers);
        self.clicked = None;
        self.show_step();
    }

    /// Takes the selection's ends out of what a reader sees as one character: an edit may have put an
    /// accent of its own behind another letter, and a file may say anything.
    fn settle(&mut self) {
        let edge = |at: Position, on: bool| {
            let Some(p) = self.story.paragraphs.get(at.paragraph) else { return at };
            let offset = if cluster::is_edge(p.text(), at.offset) {
                at.offset
            } else if on {
                cluster::next_edge(p.text(), at.offset)
            } else {
                cluster::start(p.text(), at.offset)
            };
            Position { offset, ..at }
        };
        let Selection { anchor, active, .. } = self.selection;
        (self.selection.anchor, self.selection.active) =
            (edge(anchor, anchor >= active), edge(active, active >= anchor));
    }

    /// Before an edit in a table: what its cells' texts need, so that [`Self::finish`] can tell
    /// which rows may shrink.
    fn note_needs(&mut self) {
        self.needs = self.edit_table(|t, m| crate::table::needs(t, m)).unwrap_or_default();
    }

    /// Opens a document with its window where it was when it was saved (WP1): what it showed, the
    /// selection, and how far it was scrolled, as far as the pages go now.
    pub fn open_at(document: Document, metrics: M, at: &WindowPlace) -> Session<M> {
        let mut session = Session::open(document, metrics);
        session.go_to(at);
        session
    }

    /// Puts the window of a document just opened where `at` says, or as near as there is something.
    pub fn go_to(&mut self, at: &WindowPlace) {
        let Switches { markers, invisibles, no_graphics } = at.switches;
        (self.show_markers, self.show_invisibles, self.hide_graphics) = (markers, invisibles, no_graphics);
        self.scroll_to(at.main_scroll);
        self.show(at.view);
        if self.view_kind != at.view {
            return;
        }
        let there = self.homes_of(at.view).contains(&at.part.home())
            && match at.part {
                Part::Cell(home, p, c) => {
                    let paragraph = self.story_at(home).paragraphs.get(p);
                    paragraph.and_then(|p| p.table_before.as_ref()).is_some_and(|t| c < t.cells.len())
                }
                _ => true,
            };
        if there {
            self.retarget(at.part);
            self.choose_cell();
            let ends = [at.selection.anchor, at.selection.active];
            let paragraphs = &self.story.paragraphs;
            let known = |p: &Position| {
                paragraphs.get(p.paragraph).is_some_and(|q| q.text().is_char_boundary(p.offset))
            };
            if ends.iter().all(known) {
                self.select(at.selection);
                self.settle();
            }
        }
        self.scroll_to(at.scroll);
    }

    /// Where the window is: a document is saved with that.
    pub fn place(&self) -> WindowPlace {
        let main_scroll = match self.view_kind {
            ViewKind::Document => self.scroll,
            _ => self.main_scroll,
        };
        let (part, selection) = (self.target, self.selection);
        let (view, scroll, switches) = (self.view_kind, self.scroll, self.switches());
        WindowPlace { view, part, selection, scroll, main_scroll, switches }
    }

    pub fn switches(&self) -> Switches {
        let (markers, invisibles) = (self.show_markers, self.show_invisibles);
        Switches { markers, invisibles, no_graphics: self.hide_graphics }
    }

    /// The selection in the main text, for [`Self::revert`] and the default document: its start while the insertion point is
    /// in a table's cell.
    pub fn main_place(&self) -> Selection {
        let (part, selection) = match self.view_kind {
            ViewKind::Document => (self.target, self.selection),
            _ => (self.main_part, self.main_selection),
        };
        if part == Part::Body { selection } else { Selection::caret(Position::new(0, 0)) }
    }

    /// File ▸ Revert to Saved or Revert to Backup, as one step (B1): the document `to` that was saved,
    /// with the selection `at` it had then. The view stays, if the document has one like it (B1 header).
    pub fn revert(&mut self, to: Document, at: Selection) {
        self.begin_styles("Revert");
        if let Some(before) = self.history.before() {
            before.setup = Some((self.paper, self.rest.numbering));
        }
        let view = self.view_kind;
        self.show(ViewKind::Document);
        self.style_dialog = None;
        self.style_list = None;
        let from = self.paper.ruler;
        (self.paper, self.metrics.fractional) = (to.paper, to.paper.fractional);
        // What was copied has the styles of the document as it was.
        if let Some(clip) = &mut self.clipboard {
            clip.leave(&self.rest.styles);
        }
        if let Some(copied) = &mut self.copied_ruler {
            crate::ruler::reduce(copied, from, self.paper.ruler);
        }
        let before = std::mem::replace(&mut self.rest, to).styles;
        self.leave_copied_looks(&before);
        self.target = Part::Body;
        self.story = std::mem::take(&mut self.rest.body);
        self.select(at);
        (self.typing, self.ruler) = (None, None);
        self.fit_all();
        self.show(view);
        self.end_step();
    }

    /// The selection as a story of its own, for the clipboard.
    fn selected(&self) -> Clip {
        if let Some(pieces) = self.pieces() {
            // The headers' or notes' paragraphs one after the other (SA1 copy).
            let last = pieces.len() - 1;
            let mut paragraphs = Vec::new();
            for (k, (home, selection)) in pieces.into_iter().enumerate() {
                let (start, end) = (selection.start(), selection.end());
                let mut part = self.story_at(home).paragraphs[start.paragraph..=end.paragraph].to_vec();
                part[end.paragraph - start.paragraph].split_off(end.offset);
                part[0].delete(0..start.offset);
                part[0].table_before = None;
                if k < last {
                    part.last_mut().expect("a paragraph").end_with_mark();
                }
                paragraphs.append(&mut part);
            }
            let (own, source) = (self.own_style(), clipboard::Source::Here);
            let story = Story::new(paragraphs);
            return Clip { story, attached: Attached::default(), cells: false, words: false, own, source };
        }
        let (start, end) = (self.selection.start(), self.selection.end());
        let mut paragraphs = self.story.paragraphs[start.paragraph..=end.paragraph].to_vec();
        let last = paragraphs.len() - 1;
        paragraphs[last].split_off(end.offset);
        paragraphs[0].delete(0..start.offset);
        // A table before the first one is not in the selection.
        paragraphs[0].table_before = None;
        // The mark of a cell's last paragraph gives one more (T11 past, triple, tab); that of a
        // paragraph before a table does not (T11 maindrag).
        if self.takes_mark() && matches!(self.target, Part::Cell(..)) {
            let last = paragraphs.len() - 1;
            let format = paragraphs[last].format_typed_at(paragraphs[last].text().len());
            let ruler = paragraphs[last].format.clone();
            paragraphs[last].mark = Some(format.clone());
            paragraphs.push(Paragraph::new("", format, ruler));
        }
        let attached = self.attached(start, end);
        let (words, source) = (self.takes_words(), clipboard::Source::Here);
        Clip { story: Story::new(paragraphs), attached, cells: false, words, own: self.own_style(), source }
    }

    /// Whether the selection takes a paragraph's mark along (see `marked`). The main text's last
    /// paragraph has none (V7 last).
    fn takes_mark(&self) -> bool {
        let end = self.selection.end().paragraph;
        self.marked == Some(self.selection)
            && (matches!(self.target, Part::Cell(..)) || end + 1 < self.story.paragraphs.len())
    }

    /// The chosen cells, if there are several, for the clipboard (T5 cellcut, cellcopy).
    fn selected_cells(&self) -> Option<Clip> {
        let Part::Cell(home, p, _) = self.target else { return None };
        if self.chosen_cells() < 2 {
            return None;
        }
        let story = self.now(home);
        let table = story.paragraphs[p].table_before.as_deref()?;
        let mut attached = Attached::default();
        for (i, cell) in table.cells.iter().enumerate() {
            if cell.is_chosen() && home == Home::Body {
                let first = story.marks_before(p, Some(i));
                let own = self.rest.attached(first, first + cell.story.marks());
                attached.headers.extend(own.headers);
                attached.footers.extend(own.footers);
                attached.notes.extend(own.notes);
            }
        }
        let empty = self.table_paragraph();
        let mut after = empty.clone();
        // They stand by Body Style, wherever their table stood and they are pasted (T18 cellsmoved).
        let body = self.rest.styles.get(style::BODY).and_then(|s| s.para.clone()).unwrap_or_default();
        after.table_before =
            Some(Box::new(crate::table::chosen_cells(table, ParaFormat { style: 0, ..body })?));
        let (story, source) = (Story::new(vec![empty, after]), clipboard::Source::Here);
        Some(Clip { story, attached, cells: true, words: false, own: style::BODY, source })
    }

    /// What a selection that goes over several headers, footers or notes takes of each, in their order.
    fn pieces(&self) -> Option<Vec<(Home, Selection)>> {
        let across = self.across.filter(|a| a.with == (self.target, self.selection))?;
        let homes = self.homes_of(self.view_kind);
        let place = |home: Home| homes.iter().position(|&h| h == home);
        let (from, to) = (place(across.home)?, place(self.target.home())?);
        let piece = |&home: &Home| {
            let (start, end) = (Position::new(0, 0), self.story_at(home).end());
            let (anchor, active) = match home {
                _ if home == across.home && from < to => (across.anchor, end),
                _ if home == across.home => (start, across.anchor),
                _ if home == self.target.home() => (self.selection.start(), self.selection.end()),
                _ => (start, end),
            };
            (home, Selection { anchor, active, goal_x: None })
        };
        Some(homes[from.min(to)..=from.max(to)].iter().map(piece).collect())
    }

    /// Selects from a place in one story of the view to a place in another, or in the same.
    fn select_over(&mut self, anchor: (Home, Position), active: (Home, Position), goal_x: Option<f64>) {
        self.retarget(active.0.into());
        if anchor.0 == active.0 {
            self.select(Selection { anchor: anchor.1, active: active.1, goal_x });
            return;
        }
        let homes = self.homes_of(self.view_kind);
        let place = |home: Home| homes.iter().position(|&h| h == home);
        let edge = if place(anchor.0) < place(active.0) { Position::new(0, 0) } else { self.story.end() };
        self.selection = Selection { anchor: edge, active: active.1, goal_x };
        self.across = Some(Across { home: anchor.0, anchor: anchor.1, with: (self.target, self.selection) });
    }

    /// Runs `change` with the selection or, when it goes over several headers, footers or notes, with
    /// what it takes of each one after the other (SA1); what `change` selects is then selected.
    fn on_pieces(&mut self, change: impl Fn(&mut Self)) {
        let Some(pieces) = self.pieces() else { return change(self) };
        let forward = pieces[0].0 != self.target.home();
        let ruler = self.ruler.take();
        let last = pieces.len() - 1;
        let mut ends = Vec::with_capacity(pieces.len());
        for (k, (home, selection)) in pieces.into_iter().enumerate() {
            self.retarget(home.into());
            self.selection = selection;
            // The very start of the last one is not in the selection.
            if k < last || !selection.is_empty() {
                change(self);
            }
            ends.push((home, self.selection.start(), self.selection.end()));
        }
        let (from, to) = ((ends[0].0, ends[0].1), (ends[last].0, ends[last].2));
        if forward {
            self.select_over(from, to, None)
        } else {
            self.select_over(to, from, None)
        }
        self.ruler = ruler;
    }

    /// Whether the selection goes over several headers, footers or notes, which no command deletes or
    /// replaces: an alert says so (SA1 type, back, cut).
    fn refuses_pieces(&mut self) -> bool {
        let several = self.pieces().is_some();
        if several {
            self.alert = Some(SEVERAL_STORIES.to_owned());
        }
        several
    }

    /// The story the selection starts in, and where.
    fn first_selected(&self) -> (Part, Selection) {
        self.pieces().map_or((self.target, self.selection), |pieces| (pieces[0].0.into(), pieces[0].1))
    }

    /// Empties the chosen cells, the stories their markers bring in going with the text (T5
    /// cellbs, celltype).
    fn clear_cells(&mut self) {
        let Part::Cell(home, p, _) = self.target else { return };
        let gone: Vec<(Marks, Marks)> = {
            let story = self.now(home);
            let Some(table) = story.paragraphs[p].table_before.as_deref() else { return };
            let chosen = table.cells.iter().enumerate().filter(|(_, c)| c.is_chosen() && home == Home::Body);
            chosen.map(|(i, c)| (story.marks_before(p, Some(i)), c.story.marks())).collect()
        };
        for (first, own) in gone.into_iter().rev() {
            self.rest.detach(first, first + own);
        }
        self.edit_table(|t, m| {
            for cell in t.cells.iter_mut().filter(|c| c.is_chosen()) {
                let last = cell.story.paragraphs.len() - 1;
                let end = Position::new(last, cell.story.paragraphs[last].text().len());
                cell.story.delete(Position::new(0, 0), end);
            }
            crate::table::refit(t, m, &[]);
        });
        self.caret(Position::new(0, 0));
    }

    /// The insertion point goes to the start of the first chosen cell, or to the end of the last,
    /// which is then the only one chosen.
    fn leave_chosen(&mut self, first: bool) {
        let Part::Cell(home, p, _) = self.target else { return };
        let to = self.edit_table(|t, _| {
            let mut chosen = (0..t.cells.len()).filter(|&i| t.cells[i].is_chosen());
            if first { chosen.next() } else { chosen.next_back() }
        });
        let Some(to) = to.flatten() else { return };
        self.retarget(Part::Cell(home, p, to));
        self.choose_cell();
        self.marked = None;
        self.caret(if first { Position::new(0, 0) } else { self.story.end() });
        self.show_line();
    }

    /// Puts the insertion point into the first chosen cell, which is then the only one.
    fn go_to_first_chosen(&mut self) {
        let Part::Cell(home, p, _) = self.target else { return };
        let Some(first) = self.table().and_then(|t| t.cells.iter().position(|c| c.format.state != 0)) else {
            return;
        };
        self.retarget(Part::Cell(home, p, first));
        self.choose_cell();
        self.caret(Position::new(0, 0));
    }

    /// A selection that starts with a table (see `tabled`) is about to go: the table goes, and the selection
    /// starts behind it, so that the paragraph above it stays one of its own (T20 dragup). Returns whether.
    fn take_table(&mut self) -> bool {
        if self.tabled.take() != Some(self.selection) || self.selection.is_empty() {
            return false;
        }
        let (above, end) = (self.selection.start(), self.selection.end());
        let start = Position::new(above.paragraph + 1, 0);
        if self.target.in_main_text() {
            self.rest.detach(self.marks_to(above), self.marks_to(start));
        }
        self.story.paragraphs[start.paragraph].table_before = None;
        self.select(Selection { anchor: start, active: end, goal_x: None });
        true
    }

    /// Deletes the selection, with the headers, footers and notes whose markers it holds.
    fn delete_selected(&mut self) {
        if !self.selection.is_empty() {
            self.drop_marked_stories(false);
            self.story.delete(self.selection.start(), self.selection.end());
        }
    }

    /// With several cells chosen, changes the text of each with `change` and refits the rows.
    fn on_chosen(&mut self, change: impl Fn(&Self, &mut Story)) {
        let Part::Cell(home, p, _) = self.target else { return };
        let mut stories: Vec<(usize, Story)> = match self.now(home).paragraphs[p].table_before.as_deref() {
            Some(t) => t.cells.iter().map(|c| c.story.clone()).enumerate().collect(),
            None => return,
        };
        self.edit_table(|t, _| stories.retain(|&(i, _)| t.cells[i].is_chosen()));
        for (_, story) in &mut stories {
            change(self, story);
        }
        self.edit_table(|t, m| {
            for (i, story) in stories {
                t.cells[i].story = story;
            }
            crate::table::refit(t, m, &[]);
        });
    }

    /// ⌘C: a step, which Undo takes back with the clipboard as it was (US1 ncopy, US4 copytwo).
    /// With nothing selected it does nothing (US1 bcopy). In today's habits it is no step.
    pub fn copy(&mut self) {
        let any = !self.selection.is_empty() || self.pieces().is_some();
        let copied = self.selected_cells().or_else(|| any.then(|| self.selected()));
        if let Some(copied) = copied {
            if self.habits == Habits::WriteNow {
                self.begin("Copy");
            }
            self.put_on_clipboard(copied);
        }
    }

    /// A step has started that Undo is to take back with the clipboard as it was: Copy, Cut. In today's habits
    /// what was copied last stays.
    fn put_on_clipboard(&mut self, clip: Clip) {
        let copied = self.clipboard.replace(clip);
        if self.habits == Habits::WriteNow
            && let Some(before) = self.history.before()
        {
            before.clipboard = Some(copied);
        }
    }

    /// Edit ▸ Clear: Cut without the clipboard, a step of its own (US1 nclear, jclear). Several chosen
    /// cells stay chosen (T12 clear).
    pub fn clear(&mut self) {
        if self.refuses_pieces() {
            return;
        }
        if self.chosen_cells() > 1 {
            self.begin("Clear");
            self.clear_cells();
            self.needs.clear(); // The rows stay as high as they were (US2 undoclear, cut).
            self.finish();
        } else if !self.selection.is_empty() {
            self.begin("Clear");
            self.cut_text();
        }
    }

    /// ⌘X. Undo brings back what was on the clipboard too (US4 copycut).
    pub fn cut(&mut self) {
        if self.refuses_pieces() {
            return;
        }
        // Several cells are emptied and stay chosen (T5 cellcut).
        if let Some(cells) = self.selected_cells() {
            self.begin("Cut");
            self.put_on_clipboard(cells);
            self.clear_cells();
            self.needs.clear(); // The rows stay as high as they were (US2 undoclear, cut).
            self.finish();
            return;
        }
        if self.selection.is_empty() {
            return;
        }
        let selected = self.selected();
        self.begin("Cut");
        self.put_on_clipboard(selected);
        self.cut_text();
    }

    /// The selected text goes, with a space where it is words.
    fn cut_text(&mut self) {
        self.take_space();
        self.take_table();
        self.drop_marked_stories(false);
        self.story.take_out(self.selection.start(), self.selection.end());
        self.caret(self.selection.start());
        self.finish();
    }

    /// ⌘V: the clipboard takes the place of the selection, its paragraphs as in `put_in`. The
    /// headers, footers and notes of markers in it come along into the main text (E5) and a cell
    /// (T6 copy); into a header, footer or note such text is refused (PA1 note-head, note-note).
    pub fn paste(&mut self) {
        self.stop_check();
        // Over several headers or notes nothing happens (SA2 paste).
        let Some(mut clip) = self.clipboard.clone().filter(|_| self.pieces().is_none()) else { return };
        if !clip.attached.is_empty() && !self.target.in_main_text() {
            self.alert = Some(MARKERS_ONLY_IN_TEXT.to_owned());
            return;
        }
        if clip.brings_styles() {
            self.begin_styles("Paste");
        } else {
            self.begin("Paste");
        }
        if self.chosen_cells() > 1 {
            self.paste_in_cells(clip);
            self.finish();
            return;
        }
        if matches!(self.target, Part::Cell(..)) {
            clip.story.flatten_tables(clip.cells);
        }
        // Into a cell only the text comes from elsewhere: words without a space before them, a last paragraph
        // without its mark (T21 clickword, mainline). From a cell all is as in the main text (cellword, celltab).
        let only_text = matches!(self.target, Part::Cell(..)) && clip.own != style::TABLE;
        clip.words &= !only_text;
        self.take_table();
        let mut at = self.selection.start();
        self.delete_selected();
        // Markers also into the main text's cells (T6 copy; a header's or footer's assumed).
        let body = self.target == Part::Body;
        // Words get a space before them after anything but a space or an opening bracket, and
        // one after them before a letter (E9).
        let paragraph = &self.story.paragraphs[at.paragraph];
        let format = paragraph.format_typed_at(at.offset);
        let before = paragraph.text()[..at.offset].chars().next_back();
        let ruler = paragraph.format.clone();
        // The paragraph it comes in gets its style's ruler then (clicklines, pastefit).
        if only_text {
            let width = self.ruler_width(self.target);
            self.story.paragraphs[at.paragraph].format =
                as_styled(&ruler, &self.rest.styles, self.own_style(), width);
        }
        self.own_clip(&mut clip, &format, &ruler);
        clip.story.name_styles(clip.own, self.own_style());
        if self.target.in_main_text() {
            self.rest.attach(self.marks_to(at), std::mem::take(&mut clip.attached));
        }
        if clip.words && before.is_some_and(|c| !c.is_whitespace() && !matches!(c, '(' | '[' | '{')) {
            at = self.story.insert(at, " ", &format);
        }
        let mut parts = std::mem::take(&mut clip.story.paragraphs);
        if only_text && parts.len() > 1 && parts[parts.len() - 1].text().is_empty() {
            parts.pop();
        }
        if clip.cells {
            // The empty paragraph before the cells is only there to hold them (T13 cut).
            parts[0].format = self.story.paragraphs[at.paragraph].format.clone();
            if self.habits == Habits::Today
                && let Some(last) = parts.last_mut()
            {
                // The text behind the cells stays as it was: in Table Style, which WriteNow gives it (T5 cellcut),
                // it would begin at the paper's edge.
                last.format = ruler;
                last.set_empty_format(&format);
            }
        }
        let from_cell = clip.own == style::TABLE && !matches!(self.target, Part::Cell(..));
        if self.habits == Habits::Today && from_cell {
            // Paragraphs out of a cell get the ruler there too, for the same reason.
            let here = self.story.paragraphs[at.paragraph].format.clone();
            let own = self.own_style();
            let of_cell = parts.iter_mut().filter(|p| p.format.style == style::TABLE);
            of_cell.for_each(|p| fit(p, &here, &self.rest.styles, own));
        }
        // Keep on Same Page stays as it is around the text in its first block (E10 kept); those after it bring
        // their own (MK7 copy). The file has no place for it after a table.
        let first_block =
            1 + (1..parts.len()).take_while(|&i| !body || !parts[i].starts_block(&parts[i - 1])).count();
        for (i, p) in parts.iter_mut().enumerate() {
            if i < first_block {
                (p.keep, p.keep_anew) = (self.story.paragraphs[at.paragraph].keep, false);
            }
            p.keep &= p.table_before.is_none();
            p.keep_anew &= p.keep;
            if !body {
                p.break_before = Break::None;
            }
        }
        at = self.put_in(at, parts.into_vec(), only_text);
        let after = self.story.paragraphs[at.paragraph].text()[at.offset..].chars().next();
        if clip.words && after.is_some_and(char::is_alphanumeric) {
            at = self.story.insert(at, " ", &format);
        }
        self.caret(at);
        self.finish();
    }

    /// A Style command on the selection, or on what will be typed at the insertion point. Bold,
    /// Italic and Underline switch off when the first selected character has them and on
    /// otherwise (E1).
    pub fn style(&mut self, command: StyleCommand) {
        let first = match &self.style_dialog {
            Some(d) => d.chars.clone(),
            None => self.typing_format_for_selection(),
        };
        let today = self.habits == Habits::Today;
        // The toggles go by the first selected character (E1): on if it is off, else off. Choosing
        // Outline twice gave plain text again (E3 "outline2").
        self.change_chars("Style Change", move |metrics, f| match command {
            StyleCommand::Plain => *f = f.plain(),
            StyleCommand::Bold => f.bold = !first.bold,
            StyleCommand::Italic => f.italic = !first.italic,
            StyleCommand::Outline => f.outline = !first.outline,
            StyleCommand::Shadow => f.shadow = !first.shadow,
            StyleCommand::Condense => f.condense = !first.condense,
            StyleCommand::Extend => f.extend = !first.extend,
            StyleCommand::Strike => f.strike = !first.strike,
            StyleCommand::Underline | StyleCommand::UnderlineAs(_) => {
                let kind = if let StyleCommand::UnderlineAs(k) = command { k } else { Underline::Single };
                f.underline = if first.underline == kind { Underline::None } else { kind };
            }
            StyleCommand::Superscript | StyleCommand::Subscript => {
                // Three eighths of the font's ascent, rounded down (L9: Geneva and Times from 9
                // to 72 points), and from where the text already is (L10).
                let by = (metrics.vertical(f).0 * 3.0 / 8.0).floor().clamp(1.0, 100.0) as i16;
                let by = if command == StyleCommand::Superscript { by } else { -by };
                f.vertical = VerticalPosition::from_shift(match first.vertical.shift().signum() {
                    _ if !today => f.vertical.shift() + by,
                    has if has == by.signum() => 0,
                    _ => by,
                });
            }
            StyleCommand::NoScript => f.vertical = VerticalPosition::Normal,
            StyleCommand::Shift(by) => {
                f.vertical = VerticalPosition::from_shift(f.vertical.shift() + i16::from(by));
            }
            StyleCommand::Color(rgb) => f.color = rgb,
        });
    }

    /// ⌘H and ⌘L, the keys of Superscript and Subscript: they move selected text a single point, and
    /// what a style's dialog defines (D2), but do what the menu does to what will be typed (L9 key, L10).
    /// In today's habits they always do that.
    fn shift_by_key(&mut self, up: bool) {
        let selected = !self.selection.is_empty() || self.chosen_cells() > 1 || self.pieces().is_some();
        let by_a_point = self.habits == Habits::WriteNow && (selected || self.style_dialog.is_some());
        self.style(match (by_a_point, up) {
            (true, true) => StyleCommand::Shift(1),
            (true, false) => StyleCommand::Shift(-1),
            (false, true) => StyleCommand::Superscript,
            (false, false) => StyleCommand::Subscript,
        });
    }

    /// Edit ▸ Change Case…: the selected letters in capitals, in small letters, or with each
    /// word's first letter a capital and the others as they were, as "Change Case" (E4: "alpha
    /// BRAVO charlie-delta o'neil 3d" became "Alpha BRAVO Charlie-Delta O’neil 3d"). A word
    /// starts after anything but a letter, a digit or an apostrophe. Formats stay. At an
    /// insertion point the command is dimmed (M5).
    pub fn change_case(&mut self, case: Case) {
        // Several chosen cells change whole (T12 case).
        if self.chosen_cells() > 1 {
            self.begin("Change Case");
            self.on_chosen(|_, story| {
                let last = story.paragraphs.len() - 1;
                let end = Position::new(last, story.paragraphs[last].text().len());
                change_case_in(story, Position::new(0, 0), end, case);
            });
            self.finish();
            return;
        }
        if self.selection.is_empty() && self.pieces().is_none() {
            return;
        }
        self.begin("Change Case");
        self.on_pieces(|s| change_case_in(&mut s.story, s.selection.start(), s.selection.end(), case));
        self.finish();
    }

    /// Custom ▸ Copy Font-Size-Style (⌘3): the format of the first selected character, or the
    /// one typing would use.
    pub fn copy_chars(&mut self) {
        self.copied_chars = Some(self.typing_format_for_selection());
        self.end_typing(); // US1 bcopyfss
    }

    /// Custom ▸ Paste Font-Size-Style (⌘4): the copied font, size and styles on the selection,
    /// as "Paste Font-Size-Style" (E4 "copyfss": Times 18 bold onto Geneva 12). Colour, Superscript and
    /// Subscript come along too (copyfssred, copyfssonred, copyfssup, copyfssonup).
    pub fn paste_chars(&mut self) {
        let Some(from) = self.copied_chars.clone() else { return };
        self.change_chars("Paste Font-Size-Style", move |_, f| *f = from.clone());
    }

    /// The paragraph style a paragraph of the story being edited has when its ruler names none.
    fn own_style(&self) -> u8 {
        own_style(self.target)
    }

    /// The paragraph style of the paragraph where the selection starts.
    pub fn paragraph_style(&self) -> u8 {
        match self.first_ruler().style {
            0 => own_style(self.first_selected().0),
            n => n,
        }
    }

    /// The ruler of the paragraph where the selection starts; that of the first of several chosen cells,
    /// also after a drag back to it (T25 copyback).
    fn first_ruler(&self) -> ParaFormat {
        if self.chosen_cells() > 1
            && let Part::Cell(home, p, _) = self.target
            && let Some(table) = self.now(home).paragraphs[p].table_before.as_deref()
            && let Some(first) = table.cells.iter().find(|c| c.is_chosen())
        {
            return first.story.paragraphs[0].format.clone();
        }
        let (part, selection) = self.first_selected();
        self.story_of(part).paragraphs[selection.start().paragraph].format.clone()
    }

    /// The Paragraph Styles submenu's styles, in its order: number, name, indentation depth,
    /// and whether it is checked (the style of the paragraph where the selection starts).
    pub fn paragraph_styles_menu(&self) -> Vec<(u8, String, usize, bool)> {
        let current = self.paragraph_style();
        let styles = &self.rest.styles;
        styles
            .paragraph_menu_in(self.language())
            .into_iter()
            .map(|(n, depth)| (n, self.style_name(n), depth, n == current))
            .collect()
    }

    /// The character style of the first selected character, or of what typing would give.
    pub fn character_style(&self) -> u8 {
        self.typing_format_for_selection().style
    }

    /// The Character Styles submenu's styles after New… and Remove: No Character Style (0),
    /// then the document's own, each with its name and whether it is checked (CS1).
    pub fn character_styles_menu(&self) -> Vec<(u8, String, bool)> {
        let current = self.character_style();
        let own = self.rest.styles.character_menu(self.language());
        std::iter::once((0, self.language().style_name("No Character Style"), current == 0))
            .chain(own.into_iter().map(|n| (n, self.style_name(n), n == current)))
            .collect()
    }

    /// What the style pop-ups at the bottom of the window show, in a document with a style of
    /// its own (ST1, ST2, CS1): the paragraph style's name, and the character style's of the
    /// first selected character, in WriteNow's habits empty for none.
    pub fn style_bar(&self) -> Option<(String, String)> {
        let character = match self.character_style() {
            0 if self.habits == Habits::Today => self.language().style_name("No Character Style"),
            number => self.style_name(number),
        };
        self.rest.styles.has_own().then(|| (self.style_name(self.paragraph_style()), character))
    }

    /// What a style is called on the screen, empty for none.
    pub fn style_name(&self, number: u8) -> String {
        self.rest.styles.get(number).map_or(String::new(), |s| self.language().style_name(&s.name))
    }

    /// The format a character gets in paragraph style `para`: the style's characters, or, for
    /// a character in a character style, that style's (CS1: a bold 18-point word in Character
    /// Style-1 stayed so under Header Style). Footnote references and numbers keep their
    /// footnote style's size and position.
    fn styled_format(&self, para: &Style, c: char, current: &CharFormat) -> CharFormat {
        let styles = &self.rest.styles;
        if current.style != 0
            && let Some(own) = styles.get(current.style)
        {
            return CharFormat { style: current.style, ..own.over(&para.chars) };
        }
        let mut f = para.chars.clone();
        if let Some(n) = marker_style(c).and_then(|n| styles.get(n)) {
            f = CharFormat { style: f.style, ..n.over(&f) };
        }
        f
    }

    /// A paragraph as it becomes in a paragraph style, whose ruler is `format`.
    fn restyled(&self, style: &style::Style, format: &ParaFormat, old: &Paragraph) -> Paragraph {
        let mut p = old.clone();
        p.format = format.clone();
        p.forget_held();
        p.set_empty_format(&self.styled_format(style, '\r', old.format_at(0)));
        p.mark = old.mark.as_ref().map(|m| self.styled_format(style, '\r', m));
        for (at, c) in old.text().char_indices() {
            let f = self.styled_format(style, c, old.format_at(at + c.len_utf8()));
            p.change_format(at..at + c.len_utf8(), |_| f.clone());
        }
        p
    }

    /// Custom ▸ Paragraph Styles ▸ a style: the paragraphs of the selection take the style's
    /// ruler, and their characters its character format, so bold and other sizes go (ST2:
    /// with Body Style and with Header Style), except where a character style holds (CS1).
    /// Then the paragraphs are selected with their marks (ST10).
    pub fn apply_paragraph_style(&mut self, number: u8) {
        if self.rest.styles.get(number).is_some_and(|s| s.para.is_some()) {
            self.begin("Style Change");
            self.on_pieces(|s| s.put_paragraph_style(number));
            self.finish();
        }
    }

    /// What applying a paragraph style does, without a step for Undo.
    fn put_paragraph_style(&mut self, number: u8) {
        let Some(style) = self.rest.styles.get(number).cloned() else { return };
        let Some(para) = style.para.clone() else { return };
        // The paragraphs of cells name their style, also Table Style; elsewhere the model has 0
        // for the story's own.
        let in_cell = matches!(self.target, Part::Cell(..));
        let own = !in_cell && number == self.own_style();
        let para = crate::ruler::fitted(&para, self.margins_width());
        let format = ParaFormat { style: if own { 0 } else { number }, ..para };
        // All the text of several chosen cells (T12 parastyle).
        if self.chosen_cells() > 1 {
            self.on_chosen(|s, story| {
                for p in &mut story.paragraphs {
                    *p = s.restyled(&style, &format, p);
                }
            });
            self.typing = None;
            return;
        }
        let (chosen, short) = (self.ruler_paragraphs(), self.selection.stops_short());
        for i in chosen.clone() {
            self.story.paragraphs[i] = self.restyled(&style, &format, &self.story.paragraphs[i]);
        }
        self.story.rulers_of(chosen.clone(), short).for_each(|r| *r = format.clone());
        self.typing = None;
        self.select_paragraphs(chosen);
    }

    /// Selects paragraphs with their marks; the story's last has none. In today's habits the selection, or the
    /// insertion point, stays as it is: what is typed next goes on there and takes no paragraph's place.
    fn select_paragraphs(&mut self, chosen: std::ops::RangeInclusive<usize>) {
        if self.habits == Habits::Today {
            return;
        }
        let last = *chosen.end();
        let end = if last + 1 < self.story.paragraphs.len() {
            Position::new(last + 1, 0)
        } else {
            Position::new(last, self.story.paragraphs[last].text().len())
        };
        self.select(Selection { anchor: Position::new(*chosen.start(), 0), active: end, goal_x: None });
        self.typing = None;
    }

    /// Custom ▸ Character Styles ▸ a style, or No Character Style (0): the selected characters
    /// take the style's format, every attribute of it (CS1: Character Style-1 made "charlie"
    /// Geneva 18 bold); a transparent one's leaves the styles they have on (ST7 tbold,
    /// tselect), but those of the character style they were in (ST7 tover). With none, what the
    /// character style gave them goes back to their paragraph style's (CS1: back to Geneva 12),
    /// and what they have otherwise stays (ST7 toff, osize, thand, nostyle: the italic or the 24
    /// points given by hand). The selection stays; at an insertion point it is the format typing
    /// gets (assumed, as for the Style menu).
    pub fn apply_character_style(&mut self, number: u8) {
        if number != 0 && self.rest.styles.get(number).is_none() {
            return;
        }
        let several = self.chosen_cells() > 1;
        if self.selection.is_empty() && self.pieces().is_none() && !several {
            return self.put_character_style(number);
        }
        self.begin("Style Change");
        self.on_pieces(|s| {
            if !s.selection.is_empty() || several {
                s.put_character_style(number);
            }
        });
        self.finish();
    }

    /// What applying a character style does, without a step for Undo.
    fn put_character_style(&mut self, number: u8) {
        let sheet = self.rest.styles.clone();
        let own = self.own_style();
        let restyle = |para: u8, f: &CharFormat| -> CharFormat {
            let para = sheet.get(if para == 0 { own } else { para });
            let without = match (sheet.get(f.style), para) {
                (Some(was), Some(now)) => follow_chars(f, &was.over(&now.chars), &now.chars),
                _ => f.clone(),
            };
            CharFormat { style: number, ..sheet.get(number).map_or(without.clone(), |s| s.over(&without)) }
        };
        // All the text of several chosen cells (T25).
        if self.chosen_cells() > 1 {
            self.on_chosen(|_, story| {
                for p in &mut story.paragraphs {
                    let para = p.format.style;
                    p.change_format_on(0, |f| restyle(para, f));
                }
            });
            return;
        }
        if self.selection.is_empty() {
            let para = self.story.paragraphs[self.selection.start().paragraph].format.style;
            self.typing = Some(restyle(para, &self.typing_format()));
            return;
        }
        let (start, end) = (self.selection.start(), self.selection.end());
        self.story.change_format(start, end, restyle);
    }

    /// Custom ▸ Paragraph Styles ▸ New… (⇧⌘Y): opens the Paragraph Style dialog, its name
    /// Paragraph Style-1 selected and its definition the ruler of the paragraph where the
    /// selection starts and the format of the first selected character, or of what typing would
    /// give (D1, ST1b; ST2: of two paragraphs, the first's 14 points; ST7 tpitalic: at the end
    /// of a paragraph with a bold last word, bold).
    pub fn new_paragraph_style(&mut self) {
        let name = self.rest.styles.new_paragraph_name();
        let chars = CharFormat { style: 0, ..self.typing_format_for_selection() };
        let para = Some(self.first_ruler());
        self.style_dialog = Some(StyleDialog {
            kind: StyleKind::Paragraph,
            name,
            all: true,
            editing: None,
            affects: None,
            chars,
            para,
            key: 0,
            next: 0,
            based_on: 0,
            transparent: false,
            restyled: false,
        });
    }

    /// Custom ▸ Character Styles ▸ New…: opens the Character Style dialog, its name Character
    /// Style-1, its definition the first selected character's format (D1, CS1).
    pub fn new_character_style(&mut self) {
        let name = self.rest.styles.new_character_name();
        let chars = self.typing_format_for_selection();
        self.style_dialog = Some(StyleDialog {
            kind: StyleKind::Character,
            name,
            all: true, // US3 takenchar, kindchar
            editing: None,
            affects: Some((style::ALL_CHAR, 0)),
            chars,
            para: None,
            key: 0,
            next: 0,
            based_on: 0,
            transparent: false,
            restyled: false,
        });
    }

    /// Whether the open style dialog is a footnote style's, which has the Affects boxes but no
    /// key and no base (ST8 footnumber).
    pub fn marker_dialog(&self) -> bool {
        let edited = self.style_dialog.as_ref().and_then(|d| d.editing);
        edited.and_then(|n| self.rest.styles.get(n)).is_some_and(Style::is_marker)
    }

    /// Opaque or Transparent, the first items of the Style menu while the Character Style
    /// dialog is open (ST6 transparent).
    pub fn set_transparent(&mut self, transparent: bool) {
        if let Some(d) = self.style_dialog.as_mut().filter(|d| d.kind == StyleKind::Character) {
            d.transparent = transparent;
        }
    }

    /// The name in a style's dialog, as if typed over (that of WriteNow's own styles is fixed, ES1).
    pub fn name_style(&mut self, name: &str) {
        if let Some(d) = self.style_dialog.as_mut().filter(|d| !d.fixed_name()) {
            (d.name, d.all) = (name.replace(special::is_private, ""), false);
        }
    }

    /// The open style dialog's definition in words, or the one of the style selected in
    /// Edit/Delete Style (spec/dialogs.md); a dotted line is `None`.
    pub fn style_definition(&self) -> Vec<Option<String>> {
        let styles = &self.rest.styles;
        let name = |n: u8| styles.get(n).map(|s| s.name.as_str());
        if let Some(d) = &self.style_dialog {
            let edited = d.editing.and_then(|n| styles.get(n)).map(|s| (s.char_sets, s.para_sets));
            let sets = d.affects.or(edited).unwrap_or((style::ALL_CHAR, style::ALL_PARA));
            return Definition {
                chars: &d.chars,
                para: d.para.as_ref(),
                sets,
                base: name(d.based_on),
                transparent: d.transparent,
                scale: self.ruler_scale(),
                language: self.language(),
            }
            .lines();
        }
        let Some(s) = self.style_list.and_then(|n| styles.get(n)) else { return Vec::new() };
        Definition {
            chars: &s.chars,
            para: s.para.as_ref(),
            sets: (s.char_sets, s.para_sets),
            base: name(s.based_on),
            transparent: s.transparent(),
            scale: self.ruler_scale(),
            language: self.language(),
        }
        .lines()
    }

    /// The style dialog's OK. A new style is based on none; a paragraph style goes to every
    /// selected paragraph (ST1, ST2), a character style to the selection (CS1). An edited style
    /// changes the text in it (see `edit_style`).
    fn make_style(&mut self) {
        // A shell may have changed the styles under the open dialog. A base that has gone is none:
        // its number may be the new style's own.
        if self.style_dialog.as_ref().is_some_and(|d| !self.offers_base(d, d.based_on)) {
            self.choose_base(0);
        }
        // Without a name OK is grey (ST13 noname).
        if self.style_dialog.as_ref().is_some_and(|d| d.name.is_empty()) {
            return;
        }
        let sheet = &self.rest.styles;
        let taken = |d: &StyleDialog| sheet.0.iter().flatten().any(|s| s.kind == d.kind && s.name == d.name);
        // A style keeps the name it has, also where another in a file has the same.
        let kept = |d: &StyleDialog| d.editing.and_then(|n| sheet.get(n)).is_some_and(|s| s.name == d.name);
        if self.style_dialog.as_ref().is_some_and(|d| !kept(d) && taken(d)) {
            self.alert = Some(STYLE_NAME_TAKEN.to_owned());
            return;
        }
        let Some(mut dialog) = self.style_dialog.take() else { return };
        if self.rest.styles.get(dialog.next).is_none() {
            dialog.next = 0;
        }
        if let Some(number) = dialog.editing {
            if self.rest.styles.get(number).is_none() {
                return;
            }
            self.begin_styles("Edit Style");
            let old = self.rest.styles.clone();
            let base = self.rest.styles.get(dialog.based_on).cloned();
            if let Some(s) = self.rest.styles.get_mut(number) {
                // Another base (ST13 moved, otherbase, nobase), or none any more: then it sets all
                // itself (tonone).
                if s.based_on != dialog.based_on {
                    if dialog.affects.is_none() {
                        (s.char_sets, s.para_sets) = (style::ALL_CHAR, style::ALL_PARA);
                    }
                    s.based_on = dialog.based_on;
                    s.origin = base.as_ref().map_or(s.origin, |b| b.origin);
                }
                if let Some((c, p)) = dialog.affects {
                    (s.char_sets, s.para_sets) = (c, p);
                    if s.kind == StyleKind::Character {
                        s.char_defines = c | base.as_ref().map_or(0, |b| b.char_defines);
                    }
                }
                (s.key, s.next) = (dialog.key, dialog.next);
                s.name = dialog.name;
                if s.kind == StyleKind::Paragraph || s.listed_character() {
                    if dialog.transparent {
                        s.make_transparent();
                    } else if s.transparent() || (dialog.restyled && dialog.based_on == 0) {
                        s.make_opaque();
                    }
                }
            }
            self.edit_style(old, number, dialog.chars, dialog.para);
            self.finish();
            return;
        }
        self.begin_styles("New Style");
        let mut style = match dialog.kind {
            StyleKind::Paragraph => {
                Style::paragraph(&dialog.name, &dialog.chars, &dialog.para.unwrap_or_default())
            }
            StyleKind::Character => Style::character(&dialog.name, &dialog.chars),
        };
        (style.key, style.next) = (dialog.key, dialog.next);
        // A style chosen in the dialog of one based on none: fe ff ff (ST7 opaque, tpitalic),
        // and fe 80 7e when the text had the style (CS1). One based on another has its base's
        // form (ST5 cbase, ST8 based).
        let base = self.rest.styles.get(dialog.based_on);
        let full = base.map_or(dialog.restyled, |b| b.tail[2] == 0xff);
        if dialog.transparent {
            style.make_transparent();
        } else if full {
            style.make_opaque();
        } else {
            style.refresh_tail();
        }
        if let Some((c, p)) = dialog.affects {
            style.char_sets = c;
            match dialog.kind {
                StyleKind::Paragraph => style.para_sets = p,
                StyleKind::Character => style.char_defines = c | base.map_or(0, |b| b.char_defines),
            }
        }
        // One based on none holds the style of the paragraph it was made from (ST1; ST12 twokeys),
        // one based on another what its base holds (ST5, ST13).
        style.based_on = dialog.based_on;
        if style.kind == StyleKind::Paragraph {
            style.origin = base.map_or_else(|| self.paragraph_style(), |b| b.origin);
        }
        if let Some(number) = self.rest.styles.add(style) {
            match dialog.kind {
                StyleKind::Paragraph => self.on_pieces(|s| s.put_paragraph_style(number)),
                StyleKind::Character => self.on_pieces(|s| s.put_character_style(number)),
            }
        }
        self.finish();
    }

    /// A choice from one of the style dialog's pop-ups, pressed at `x`,`y` and released at
    /// `y2` (ST4a: the chosen item opens where the pop-up is, the others 16 pixels apart, a
    /// line taking a place): ⌘ Key at 265,229 and, in the Paragraph Style dialog, Next
    /// paragraph use at 383,251 and Base this style on at 383,272; in the Character Style
    /// dialog Base this style on at 347,251.
    fn style_dialog_pick(&mut self, x: i32, y: i32, y2: i32) -> Result<(), String> {
        let menu: Vec<u8> =
            self.rest.styles.paragraph_menu_in(self.language()).into_iter().map(|(n, _)| n).collect();
        let steps = (y2 - y + 8).div_euclid(16);
        let base_pick = matches!(
            (self.style_dialog.as_ref().map(|d| d.kind), x, y),
            (Some(StyleKind::Paragraph), 318..=448, 263..=281)
                | (Some(StyleKind::Character), 318..=378, 242..=260)
        );
        if base_pick {
            // None, a line, then the styles as their submenu lists them.
            let list = self.bases_offered();
            let d = self.style_dialog.as_ref().expect("a style dialog");
            let current = match list.iter().position(|&n| n == d.based_on) {
                Some(i) if d.based_on != 0 => i + 2,
                _ => 0,
            };
            let base = match current as i32 + steps {
                0 => 0,
                1 => return Ok(()),
                i => *list.get(i as usize - 2).ok_or_else(|| format!("no style at {y2}"))?,
            };
            self.choose_base(base);
            return Ok(());
        }
        let taken = self.taken_keys();
        let Some(d) = self.style_dialog.as_mut() else { return Err("no style dialog".into()) };
        match (x, y) {
            (250..=300, 220..=238) => {
                let current = style::KEYS.iter().position(|k| *k == Some(d.key)).unwrap_or(0);
                let chosen = usize::try_from(current as i32 + steps).ok().and_then(|i| style::KEYS.get(i));
                match chosen {
                    Some(Some(key)) if taken.contains(key) => {}
                    Some(Some(key)) => d.key = *key,
                    Some(None) => {}
                    None => return Err(format!("no ⌘ Key item at {y2}")),
                }
            }
            (318..=448, 242..=260) if d.kind == StyleKind::Paragraph => {
                // This Style, a line, then the paragraph styles as their submenu lists them.
                let current = match menu.iter().position(|&n| n == d.next) {
                    Some(i) if d.next != 0 => i + 2,
                    _ => 0,
                };
                let next = match current as i32 + steps {
                    0 => 0,
                    1 => return Ok(()),
                    i => *menu.get(i as usize - 2).ok_or_else(|| format!("no style at {y2}"))?,
                };
                self.choose_next(next);
            }
            _ => return Err(format!("pop-up at {x},{y}")),
        }
        Ok(())
    }

    /// Whether a style dialog's Base this style on has style `base`, or None (0): the styles of its
    /// kind, but for the edited one and those based on it (ST13 pops). Body Style's is grey (own).
    fn offers_base(&self, dialog: &StyleDialog, base: u8) -> bool {
        let sheet = &self.rest.styles;
        match dialog.editing {
            Some(style::BODY) => base == 0,
            Some(number) => sheet.can_base(number, base),
            None => base == 0 || sheet.get(base).is_some_and(|b| b.kind == dialog.kind),
        }
    }

    /// The styles that the open dialog's Base this style on has after None and a line, in the order
    /// of their submenu.
    pub fn bases_offered(&self) -> Vec<u8> {
        let Some(dialog) = &self.style_dialog else { return Vec::new() };
        let mut menu: Vec<u8> = match dialog.kind {
            StyleKind::Paragraph => {
                self.rest.styles.paragraph_menu_in(self.language()).into_iter().map(|(n, _)| n).collect()
            }
            StyleKind::Character => self.rest.styles.character_menu(self.language()),
        };
        menu.retain(|&n| self.offers_base(dialog, n));
        menu
    }

    /// Base this style on in a style's dialog: with a base, the Affects boxes appear,
    /// checked for what the definition so far has otherwise than the base, and the definition
    /// stays (ST5 pheader: a left-aligned paragraph's style based on Header Style had
    /// Alignment checked, "Alignment = Left"; pbody: based on Body Style, none checked, and
    /// Size ▸ 18 then changed nothing; cbase: a plain 12-point word's style based on a bold
    /// 18-point one had Size and Style checked). None takes the boxes away. A style that is there
    /// already gets another base in the same way (ST13).
    pub fn choose_base(&mut self, base: u8) {
        if self.style_dialog.as_ref().is_none_or(|d| !self.offers_base(d, base)) {
            return;
        }
        let base_style = self.rest.styles.get(base).cloned();
        let Some(d) = self.style_dialog.as_mut() else { return };
        d.based_on = base;
        let none = (d.kind == StyleKind::Character).then_some((style::ALL_CHAR, 0));
        d.affects = base_style.map(|b| {
            let para = match (&d.para, &b.para) {
                (Some(p), Some(bp)) => style::differing_para(p, bp),
                _ => 0,
            };
            (style::differing_chars(&d.chars, &b.chars), para)
        });
        d.affects = d.affects.or(none);
    }

    /// Next paragraph use in a style's dialog: a paragraph style, but not the edited one, which is
    /// grey there (ST13 pops), or This Style (0).
    pub fn choose_next(&mut self, next: u8) {
        let there = self.rest.styles.get(next).is_some_and(|s| s.kind == StyleKind::Paragraph);
        let dialog = self.style_dialog.as_mut().filter(|d| d.kind == StyleKind::Paragraph);
        if let Some(d) = dialog.filter(|d| next == 0 || there && d.editing != Some(next)) {
            d.next = next;
        }
    }

    /// The keys other styles than the open dialog's have: its ⌘ Key pop-up shows them grey (ST12
    /// twokeys).
    pub fn taken_keys(&self) -> Vec<u8> {
        let own = self.style_dialog.as_ref().and_then(|d| d.editing);
        let sheet = &self.rest.styles;
        let others = sheet.numbers().filter(|&n| Some(n) != own);
        others.filter_map(|n| sheet.get(n)).map(|s| s.key).filter(|&k| k != 0).collect()
    }

    /// A key that applies a style: the ⌘ Key a style was given (ST4 cmdkey: ⌘5 gave the
    /// paragraph with the insertion point Paragraph Style-1), or opens it to `edit` it. Returns
    /// whether a style has it.
    fn style_key(&mut self, key: u8, edit: bool) -> bool {
        let Some(number) =
            self.rest.styles.numbers().find(|&n| self.rest.styles.get(n).is_some_and(|s| s.key == key))
        else {
            return false;
        };
        match self.rest.styles.get(number).map(|s| s.kind) {
            Some(_) if edit => self.open_style(number),
            Some(StyleKind::Paragraph) => self.apply_paragraph_style(number),
            Some(StyleKind::Character) => self.apply_character_style(number),
            None => return false,
        }
        true
    }

    /// A click in the dialog of a style based on another: on an Affects box (ES3, ES4), which
    /// it checks or clears. A cleared attribute goes back to the base style's.
    fn affects_click(&mut self, x: i32, y: i32) {
        // The first box is lower the more there is above it: only the name in the footnote
        // styles' dialog, the key and the base in a character style's (ST8).
        let top = match self.style_dialog.as_ref().map(|d| d.kind) {
            Some(StyleKind::Paragraph) => 290,
            _ if self.marker_dialog() => 225,
            _ => 268,
        };
        if !(top + 2..=top + 94).contains(&y) || (y - top) % 16 > 12 {
            return;
        }
        let row = ((y - top) / 16) as usize;
        match x {
            232..=245 if row < style::affects::CHAR_BOXES.len() => self.toggle_affects(row),
            328..=341 if top == 290 && row < style::affects::PARA_BOXES.len() => {
                self.toggle_affects(style::affects::CHAR_BOXES.len() + row);
            }
            _ => {}
        }
    }

    /// An Affects box of the style dialog clicked: 0 to 4 are Font, Size, Style, Color and
    /// Super/Sub, 5 to 10 Left Margin, First Line Indent, Right Margin, Alignment, Line Spacing
    /// and Tabs (ES3, ES4). A cleared box gives the attribute back to the base style.
    pub fn toggle_affects(&mut self, index: usize) {
        let base = self.style_dialog.as_ref().and_then(|d| self.rest.styles.get(d.based_on)).cloned();
        let Some(d) = self.style_dialog.as_mut() else { return };
        let Some((char_sets, para_sets)) = d.affects.as_mut() else { return };
        match index {
            0..5 => {
                let bit = style::affects::CHAR_BOXES[index];
                *char_sets ^= bit;
                if *char_sets & bit == 0
                    && let Some(b) = &base
                {
                    d.chars = style::masked_chars(&b.chars, &d.chars, bit);
                }
            }
            5..11 => {
                let bit = style::affects::PARA_BOXES[index - 5];
                *para_sets ^= bit;
                if *para_sets & bit == 0
                    && let (Some(b), Some(p)) = (base.as_ref().and_then(|b| b.para.as_ref()), d.para.as_mut())
                {
                    *p = style::masked_para(b, p, bit);
                }
            }
            _ => {}
        }
    }

    /// The rows of the Edit/Delete Style dialog's list (D1, ES1, ES2): the paragraph styles as
    /// their submenu lists them, a dotted line, the document's own character styles and another
    /// dotted line if there are any, then the two footnote styles. `None` is a dotted line.
    pub fn style_list_rows(&self) -> Vec<Option<u8>> {
        let styles = &self.rest.styles;
        let mut rows: Vec<Option<u8>> =
            styles.paragraph_menu_in(self.language()).into_iter().map(|(n, _)| Some(n)).collect();
        rows.push(None);
        let own = styles.character_menu(self.language());
        if !own.is_empty() {
            rows.extend(own.into_iter().map(Some));
            rows.push(None);
        }
        let mut notes: Vec<u8> = styles
            .numbers()
            .filter(|&n| {
                styles.get(n).is_some_and(|s| s.kind == StyleKind::Character && !s.listed_character())
            })
            .collect();
        notes.sort_by_key(|&n| styles.get(n).map(|s| s.in_order(self.language())));
        rows.extend(notes.into_iter().map(Some));
        rows
    }

    /// Custom ▸ Edit/Delete Style… (⇧⌘E): the dialog opens with the style of the paragraph
    /// where the selection starts selected (ES1, ES2).
    pub fn edit_delete_style(&mut self) {
        self.style_list = Some(self.paragraph_style());
    }

    /// A click in the Edit/Delete Style dialog, at screen coordinates: on a row of the list (the
    /// first at y 173, 16 apart; a dotted line selects nothing), or on Cancel, Delete (not for
    /// WriteNow's own styles: it was dimmed for Body Style, ES2) or Edit….
    fn style_list_click(&mut self, x: i32, y: i32) {
        match (x, y) {
            (190..=430, 165..=340) => {
                let row = ((y - 165) / 16) as usize;
                if let Some(Some(n)) = self.style_list_rows().get(row) {
                    self.select_listed_style(*n);
                }
            }
            (195..=255, 342..=362) => self.style_list = None,
            (295..=355, 342..=362) => self.delete_listed_style(),
            (365..=430, 342..=362) => self.edit_listed_style(),
            _ => {}
        }
    }

    /// The document's style sheet.
    pub fn styles(&self) -> &StyleSheet {
        &self.rest.styles
    }

    /// A row of the Edit/Delete Style dialog's list chosen.
    pub fn select_listed_style(&mut self, number: u8) {
        if self.style_list.is_some() && self.rest.styles.get(number).is_some() {
            self.style_list = Some(number);
        }
    }

    /// Whether the Edit/Delete Style dialog's Delete button works: not for WriteNow's own
    /// styles (ES2: dimmed for Body Style).
    pub fn listed_style_deletable(&self) -> bool {
        self.style_list.is_some_and(|n| n > style::TABLE)
    }

    /// Delete in the Edit/Delete Style dialog.
    pub fn delete_listed_style(&mut self) {
        if let Some(n) = self.style_list.filter(|_| self.listed_style_deletable()) {
            self.style_list = None;
            self.begin_styles("Delete Style(s)");
            self.delete_style(n);
            self.finish();
        }
    }

    /// Cancel in the Edit/Delete Style dialog.
    pub fn cancel_style_list(&mut self) {
        self.style_list = None;
    }

    /// Edit… in the Edit/Delete Style dialog: the style's own dialog, its name fixed and its
    /// definition the style's (ES1).
    pub fn edit_listed_style(&mut self) {
        if let Some(n) = self.style_list.take() {
            self.open_style(n);
        }
    }

    /// Opens a style's dialog, to change it: also with Option held when it is chosen in its submenu
    /// (ST12 optionmenu).
    pub fn open_style(&mut self, n: u8) {
        let Some(s) = self.rest.styles.get(n) else { return };
        self.style_dialog = Some(StyleDialog {
            kind: s.kind,
            name: s.name.clone(),
            all: n > style::TABLE, // ST13 rename
            editing: Some(n),
            affects: (s.based_on != 0 || s.para.is_none()).then_some((s.char_sets, s.para_sets)),
            chars: s.chars.clone(),
            para: s.para.clone(),
            key: s.key,
            next: s.next,
            based_on: s.based_on,
            transparent: s.listed_character() && s.transparent(),
            restyled: false,
        });
    }

    /// Every story of the document with the paragraph style its paragraphs have when their
    /// ruler names none and the width its margins count in, changed by `change` and put back.
    fn for_each_story(&mut self, mut change: impl FnMut(&mut Story, (u8, Twips), &StyleSheet)) {
        let mut doc = self.document();
        // The first header and footer of a new document, which the model leaves out, change with
        // their styles too (ES1 editbody).
        for list in [&mut doc.headers, &mut doc.footers] {
            if list.is_empty() {
                list.push(Story::header_footer());
            }
        }
        let sheet = doc.styles.clone();
        let (column, paper) = (self.paper.column_width(), self.paper.width);
        // What was chosen for the next letter follows too, as a line of its own in the paragraph's format.
        if let Some(chars) = self.typing.take() {
            let format = self.story.paragraphs[self.selection.start().paragraph].format.clone();
            let mut next = Story::new(vec![Paragraph::new("", chars, format)]);
            change(&mut next, (self.own_style(), column), &sheet);
            self.typing = Some(next.paragraphs[0].runs()[0].format.clone());
        }
        change(&mut doc.body, (style::BODY, column), &sheet);
        // A table pasted into a header, a footer or a note is there too.
        let others = doc.headers.iter_mut().chain(&mut doc.footers).chain(&mut doc.footnotes);
        let paragraphs = std::iter::once(&mut doc.body).chain(others).flat_map(|s| &mut s.paragraphs);
        for t in paragraphs.filter_map(|p| p.table_before.as_deref_mut()) {
            for c in &mut t.cells {
                let width = crate::table::ruler_width(c);
                change(&mut c.story, (style::TABLE, width), &sheet);
            }
            // The rows grow with the text (ST9 body18) but do not shrink (ST9 bodyless).
            crate::table::refit(t, &self.metrics, &[]);
        }
        for s in &mut doc.headers {
            change(s, (style::HEADER, paper), &sheet);
        }
        for s in &mut doc.footers {
            change(s, (style::FOOTER, paper), &sheet);
        }
        for s in &mut doc.footnotes {
            change(s, (style::FOOTNOTE, column), &sheet);
        }
        self.story = slot(&mut doc, self.target).clone();
        self.rest = doc;
        self.fit_bands(true, true);
    }

    /// OK in an edited style's dialog: the style gets the new definition, the styles based on
    /// it follow where they had its old values, and so does all text in any of them, keeping
    /// what was changed by hand (ES1: Body Style made 18 point changed the whole text to 18
    /// points, a bold word staying bold, and Header Style, based on Body Style, became 18 point
    /// too).
    /// `old` is the style sheet before the change.
    fn edit_style(&mut self, old: StyleSheet, number: u8, chars: CharFormat, para: Option<ParaFormat>) {
        // WriteNow leaves unused numbers after the others: one for the style and one for each based
        // on it, but two at least (ES1, ES2, ST4 addchar, ST7 edit, ST13).
        let family: Vec<u8> =
            old.numbers().filter(|&n| n == number || old.bases(n).contains(&number)).collect();
        self.rest.styles.reserve(family.len().max(2));
        self.redefine_style(number, chars, para);
        self.follow_styles(&old, if self.drop_changes { &family } else { &[] });
    }

    /// Gives style `number` a new definition; the styles based on it, and on those, follow
    /// in what they do not set themselves (ES1), also where that is as it was in the base (ST13
    /// setsame: 18 points stayed 18 when the base's 18 became 14).
    fn redefine_style(&mut self, number: u8, chars: CharFormat, para: Option<ParaFormat>) {
        let old = self.rest.styles.clone();
        let Some(s) = self.rest.styles.get_mut(number) else { return };
        s.name_last = false;
        s.chars = CharFormat { style: 0, ..chars };
        s.refresh_tail();
        s.para = para.map(|p| ParaFormat { style: 0, ..p });
        // Each style once, whatever the sheet holds.
        let mut left: Vec<u8> = old.numbers().filter(|&n| n != number).collect();
        let mut changed = vec![number];
        while let Some(base) = changed.pop() {
            let Some(now) = self.rest.styles.get(base).cloned() else { continue };
            for n in left.extract_if(.., |&mut n| old.get(n).is_some_and(|s| s.based_on == base)) {
                if let Some(child) = self.rest.styles.get_mut(n) {
                    child.name_last = false;
                    child.chars = style::masked_chars(&child.chars, &now.chars, child.char_sets);
                    // With the base's form (ST7 obody: fd ff ff in all of them).
                    if now.tail[1..3] != [0x80, 0x7e] && child.kind == StyleKind::Paragraph {
                        child.make_opaque();
                    }
                    child.refresh_tail();
                    if let (Some(p), Some(of_base)) = (&child.para, &now.para) {
                        child.origin = now.origin;
                        child.para = Some(style::masked_para(p, of_base, child.para_sets));
                    }
                    changed.push(n);
                }
            }
        }
    }

    /// All text follows its styles' new definitions where it had their `old` values, keeping
    /// what was changed by hand (ES1), but in the styles `anew`, whose text becomes as they are (PR1).
    /// Margins that a cell has no room for come into it as they are (T21 edited).
    fn follow_styles(&mut self, old: &StyleSheet, anew: &[u8]) {
        self.for_each_story(|story, (own, _), sheet| {
            for ruler in story.rulers_mut() {
                let n = if ruler.style == 0 { own } else { ruler.style };
                let of = |sheet: &StyleSheet| sheet.get(n).and_then(|s| s.para.clone());
                let (Some(was), Some(now)) = (of(old), of(sheet)) else { continue };
                *ruler = if anew.contains(&n) {
                    ParaFormat { style: ruler.style, ..now }
                } else {
                    follow_para(ruler, &was, &now)
                };
            }
            for p in &mut story.paragraphs {
                let n = if p.format.style == 0 { own } else { p.format.style };
                let (Some(was), Some(now)) = (old.get(n), sheet.get(n)) else { continue };
                follow_text(p, (old, was), (sheet, now), |n| n, |s| anew.contains(&n) || anew.contains(&s));
            }
        });
    }

    /// Custom ▸ Import Styles… from a document with the style sheet `source` (ST4, ST4b). Each
    /// of its styles takes a new number at the end of the table: a style whose name a style of the
    /// same kind in the document already has gives that style its definition and leaves its own
    /// number unused (ST4b importclash: "Imported" of 14 points became the imported 18 points, and
    /// the text in it followed; WriteNow's own styles too, alike or not); the others are added,
    /// also beside one of the other kind with their name (US3 kindpara, kindchar), before the
    /// unused numbers, the source's last first (US3 order; ST4 import: Character Style-1 and
    /// Imported, then seven unused).
    pub fn import_styles(&mut self, source: &StyleSheet) {
        let old = self.rest.styles.clone();
        let named = |sheet: &StyleSheet, like: &Style| {
            sheet
                .numbers()
                .find(|&n| sheet.get(n).is_some_and(|s| s.name == like.name && s.kind == like.kind))
        };
        self.begin_styles("Import Styles");
        // The styles of both get the source's bases, further on (ST13 importring): until then they
        // do not follow each other.
        let same: Vec<(u8, u8)> =
            source.numbers().filter_map(|n| Some((named(&old, source.get(n)?)?, n))).collect();
        for &(here, _) in &same {
            if let Some(t) = self.rest.styles.get_mut(here) {
                t.based_on = 0;
            }
        }
        let mut added: Vec<(u8, Style)> = Vec::new();
        for n in source.numbers() {
            let Some(s) = source.get(n) else { continue };
            match named(&old, s) {
                Some(here) => {
                    if let Some(t) = self.rest.styles.get_mut(here) {
                        (t.char_sets, t.para_sets, t.key) = (s.char_sets, s.para_sets, s.key);
                        (t.char_defines, t.origin) = (s.char_defines, s.origin);
                    }
                    self.redefine_style(here, s.chars.clone(), s.para.clone());
                }
                None => added.push((n, s.clone())),
            }
        }
        added.reverse();
        // The new styles' numbers: after the last, and then the unused ones. A style for which there
        // is no number is left out.
        let len = self.rest.styles.0.len();
        let unused = (1..=len).filter(|n| self.rest.styles.0[n - 1].is_none());
        let numbers: Vec<usize> = (len + 1..=style::MOST_STYLES).chain(unused).take(added.len()).collect();
        added.truncate(numbers.len());
        // Numbers in the source become numbers here: by name.
        let number_of = |n: u8, sheet: &StyleSheet| -> u8 {
            if let Some(i) = added.iter().position(|(m, _)| *m == n) {
                return numbers[i] as u8;
            }
            source.get(n).and_then(|s| named(sheet, s)).unwrap_or(0)
        };
        let mapped: Vec<Style> = added
            .iter()
            .map(|(_, s)| {
                let mut s = s.clone();
                (s.based_on, s.next) = (number_of(s.based_on, &old), number_of(s.next, &old));
                s
            })
            .collect();
        let sheet = &mut self.rest.styles.0;
        for (n, s) in numbers.iter().zip(mapped) {
            sheet.resize(sheet.len().max(*n), None);
            sheet[n - 1] = Some(s);
        }
        sheet.resize((sheet.len() + same.len()).min(style::MOST_STYLES).max(sheet.len()), None);
        for &(here, n) in &same {
            let Some((based_on, next)) = source.get(n).map(|s| (s.based_on, s.next)) else { continue };
            let base = number_of(based_on, &old);
            // Two styles of the source with one name are one here: no ring comes of that.
            let base = if self.rest.styles.can_base(here, base) { base } else { 0 };
            if let Some(t) = self.rest.styles.get_mut(here) {
                // And what follows them (ST13 importnext). Itself is none.
                (t.based_on, t.next) =
                    (base, Some(number_of(next, &old)).filter(|&n| n != here).unwrap_or(0));
            }
        }
        // A key that came along is no longer that of another style (ST13 importkey).
        let theirs = |n: usize| numbers.contains(&n) || same.iter().any(|&(here, _)| usize::from(here) == n);
        let sheet = &mut self.rest.styles.0;
        let came = (1..=sheet.len()).filter(|&n| theirs(n)).filter_map(|n| sheet[n - 1].as_ref());
        let keys: Vec<u8> = came.map(|s| s.key).filter(|&key| key != 0).collect();
        for (i, s) in sheet.iter_mut().enumerate() {
            if let Some(s) = s.as_mut().filter(|s| !theirs(i + 1) && keys.contains(&s.key)) {
                s.key = 0;
            }
        }
        self.follow_styles(&old, &[]);
        self.finish();
    }

    /// Custom ▸ Paragraph Styles ▸ Remove: the paragraphs the selection touches lose what was
    /// changed by hand, their characters going back to their paragraph style's, or to their
    /// character style's (ST4 premovelocal, ST4b removesize: an 18-point word in Header Style
    /// became 12 points; premovechar: an italic word in Character Style-1 lost its italic and
    /// kept the style). Then the paragraphs are selected with their paragraph marks, but for
    /// the story's last (the saved selections of ST4 premove and ST4b premovechar). Whether
    /// the ruler goes back too is not yet seen; the core takes the style's ruler.
    pub fn remove_paragraph_changes(&mut self) {
        self.begin("Remove");
        self.on_pieces(Self::take_paragraph_changes);
        self.finish();
    }

    fn take_paragraph_changes(&mut self) {
        let (own, width) = (self.own_style(), self.margins_width());
        // All the text of several chosen cells (T25).
        if self.chosen_cells() > 1 {
            self.on_chosen(|s, story| {
                for p in &mut story.paragraphs {
                    p.format = as_styled(&p.format, &s.rest.styles, own, width);
                    *p = s.as_its_style(p, own);
                }
            });
            return;
        }
        let (chosen, short) = (self.ruler_paragraphs(), self.selection.stops_short());
        for ruler in self.story.rulers_of(chosen.clone(), short) {
            *ruler = as_styled(ruler, &self.rest.styles, own, width);
        }
        for i in chosen.clone() {
            self.story.paragraphs[i] = self.as_its_style(&self.story.paragraphs[i], own);
        }
        self.typing = None;
        self.select_paragraphs(chosen);
    }

    /// A paragraph without what was changed by hand in its characters. `own` is its story's own style.
    fn as_its_style(&self, old: &Paragraph, own: u8) -> Paragraph {
        let number = if old.format.style == 0 { own } else { old.format.style };
        let mut p = old.clone();
        let Some(style) = self.rest.styles.get(number) else { return p };
        for (at, c) in old.text().char_indices() {
            let f = self.styled_format(style, c, old.format_at(at + c.len_utf8()));
            p.change_format(at..at + c.len_utf8(), |_| f.clone());
        }
        p.mark = old.mark.as_ref().map(|m| self.styled_format(style, '\r', m));
        if self.habits == Habits::Today {
            // Typing goes on there, and what was chosen for it goes too.
            p.forget_held();
            p.set_empty_format(&self.styled_format(style, '\r', old.format_at(0)));
        }
        p.tidy_held();
        p
    }

    /// Custom ▸ Character Styles ▸ Remove: the selected characters lose what was changed by
    /// hand: those in a character style go back to its format (ST4b cremovelocal: an italic
    /// word in Character Style-1 lost its italic), the others to their paragraph style's
    /// (ST4c cremoveplain: a bold word became plain). The selection stays.
    pub fn remove_character_changes(&mut self) {
        if self.selection.is_empty() && self.pieces().is_none() && self.chosen_cells() < 2 {
            return;
        }
        self.begin("Remove");
        self.on_pieces(Self::take_character_changes);
        self.finish();
    }

    fn take_character_changes(&mut self) {
        let styles = self.rest.styles.clone();
        let own = self.own_style();
        let bare = |style: u8, f: &CharFormat| {
            let chars = styles
                .get(if style == 0 { own } else { style })
                .map_or_else(CharFormat::default, |s| CharFormat { style: 0, ..s.chars.clone() });
            match styles.get(f.style).filter(|_| f.style != 0) {
                Some(c) => CharFormat { style: f.style, ..c.over(&chars) },
                None => chars,
            }
        };
        // All the text of several chosen cells (T25).
        if self.chosen_cells() > 1 {
            self.on_chosen(|_, story| {
                for p in &mut story.paragraphs {
                    let para = p.format.style;
                    p.change_format_on(0, |f| bare(para, f));
                }
            });
            return;
        }
        let (start, end) = (self.selection.start(), self.selection.end());
        self.story.change_format(start, end, bare);
    }

    /// Whether the active ruler disables the Format, Custom, Font, Size and Style menus: outside
    /// a style dialog, where the ruler and those menus define the style (ST4b).
    fn ruler_blocks_menus(&self) -> bool {
        self.ruler.is_some() && self.style_dialog.is_none()
    }

    /// Custom ▸ Add to Style (⇧⌘Z): the style of the selection takes the selection's format,
    /// and the text in the style follows as after Edit… (ST4: Header Style took the 18 points
    /// a triple-clicked paragraph had been given, and the other paragraph in it became 18
    /// points too; Character Style-1 took the italic added to a word in it, and another word
    /// in it became italic). With the first selected character in a character style that style
    /// takes what it defines, if that differs (ST8 addboth). Otherwise the first selected
    /// paragraph's style takes its ruler and the character format, but for what a character
    /// style gave (ST8 addsize: a character style without Size on a 24-point word, and Body
    /// Style became 24 points; addtrans). A style based on another then also sets what differs
    /// from its base (ST4: Header Style's Affects gained Size).
    pub fn add_to_style(&mut self) {
        // ST4b addruler: ⇧⌘Z with the ruler active did nothing.
        if self.ruler_blocks_menus() {
            return;
        }
        let chars = self.typing_format_for_selection();
        let (of_paragraph, ruler) = (self.paragraph_style(), self.first_ruler());
        let (number_of_character, character) = (chars.style, self.rest.styles.get(chars.style).cloned());
        let chars = CharFormat { style: 0, ..chars };
        let (number, chars, para) = match character {
            Some(c) if CharFormat { style: 0, ..c.over(&chars) } != chars => {
                (number_of_character, c.taking(&chars), None)
            }
            c => {
                let Some(style) = self.rest.styles.get(of_paragraph) else { return };
                (of_paragraph, c.map_or(chars.clone(), |c| c.beside(&chars, &style.chars)), Some(ruler))
            }
        };
        let Some(style) = self.rest.styles.get(number).cloned() else { return };
        self.begin_styles("Add to Style");
        let old = self.rest.styles.clone();
        if let Some(base) = self.rest.styles.get(style.based_on).cloned()
            && let Some(s) = self.rest.styles.get_mut(number)
        {
            s.char_sets |= style::differing_chars(&chars, &base.chars);
            if let (Some(p), Some(b)) = (&para, &base.para) {
                s.para_sets |= style::differing_para(p, b);
            }
        }
        self.edit_style(old, number, chars, para);
        self.finish();
    }

    /// Delete in the Edit/Delete Style dialog: the style's number becomes unused (ES1). Text in
    /// a deleted paragraph style takes its story's own style, ruler and characters (ES2 del14:
    /// a centred 14-point paragraph became Body Style's left-aligned 12 points); text in a
    /// deleted character style takes its paragraph style's characters (ES2 delchar: a word in
    /// Geneva 18 bold went back to Geneva 12). What was changed by hand stays (T21 gone, gonechar), and
    /// in a cell the margins become what there is room for (deletefit).
    fn delete_style(&mut self, number: u8) {
        let old = self.rest.styles.clone();
        let Some(gone) = old.get(number).cloned() else { return };
        // What was copied keeps its look but not the number, which a new style may get (what
        // WriteNow does with it is not known).
        if let Some(clip) = &mut self.clipboard {
            let Attached { headers, footers, notes, .. } = &mut clip.attached;
            let stories = headers.iter_mut().chain(footers).map(|(s, _)| s).chain(notes);
            stories.chain([&mut clip.story]).for_each(|s| forget_style(s, number, 0));
        }
        if let Some(f) = self.copied_chars.as_mut().filter(|f| f.style == number) {
            f.style = 0;
        }
        self.rest.styles.0[usize::from(number) - 1] = None;
        for s in self.rest.styles.0.iter_mut().flatten() {
            if s.based_on == number {
                s.based_on = gone.based_on;
                // It keeps its look, also when the new base gets another: what it had from the old one it sets itself.
                s.char_sets |= gone.char_sets;
                s.para_sets |= gone.para_sets;
            }
            // Next paragraph use becomes This Style (ST13 nextgone).
            if s.next == number {
                s.next = 0;
            }
        }
        self.for_each_story(|story, (own, width), sheet| {
            // A cell's text goes to Body Style, as the text around the table (ST9 delstyle).
            let in_cell = own == style::TABLE;
            let own = if in_cell { style::BODY } else { own };
            let Some(own_style) = sheet.get(own) else { return };
            for p in &mut story.paragraphs {
                if p.format.style == number {
                    follow_text(p, (&old, &gone), (sheet, own_style), |n| n, |_| false);
                }
                let n = if p.format.style == 0 || p.format.style == number { own } else { p.format.style };
                let chars = sheet.get(n).map_or_else(CharFormat::default, |s| s.chars.clone());
                // What was changed by hand stays (T21 gonechar, gone).
                let plain = |f: &CharFormat| follow_chars(f, &gone.over(&chars), &chars);
                let follow = |f: &CharFormat| CharFormat { style: 0, ..plain(f) };
                p.change_format_on(0, |f| if f.style == number { follow(f) } else { f.clone() });
            }
            let (Some(was), Some(now)) = (&gone.para, &own_style.para) else { return };
            for ruler in story.rulers_mut().filter(|r| r.style == number) {
                let followed = crate::ruler::fitted(&follow_para(ruler, was, now), width);
                *ruler = ParaFormat { style: if in_cell { own } else { 0 }, ..followed };
            }
        });
        self.needs.clear(); // The rows stay as high as they were (T21 deletefit).
    }

    /// A key while a style dialog is open: Return is OK, ⌘. Cancel, Delete edits the name.
    fn style_dialog_key(&mut self, key: &str) -> Result<(), String> {
        match key {
            "Return" | "KP_Enter" => self.make_style(),
            "alt+period" | "Escape" => self.style_dialog = None,
            // The Style menu's keys work in the dialog as the menu does (ST5 cbase: ⌘I).
            "alt+b" => self.style(StyleCommand::Bold),
            "alt+i" => self.style(StyleCommand::Italic),
            "alt+u" => self.style(StyleCommand::Underline),
            "alt+t" => self.style(StyleCommand::Plain),
            // A point at a time each (D2).
            "alt+k" => self.grow(1),
            "alt+j" => self.grow(-1),
            "alt+h" => self.shift_by_key(true),
            "alt+l" => self.shift_by_key(false),
            "BackSpace" => {
                if let Some(d) = self.style_dialog.as_mut().filter(|d| !d.fixed_name()) {
                    if d.all {
                        d.name.clear();
                    } else {
                        d.name.truncate(cluster::start(&d.name, d.name.len()));
                    }
                    d.all = false;
                }
            }
            // A style's key applies nothing here (ST12 dialog).
            _ if function_key(key).is_some() => {}
            _ => return Err(format!("key {key} in the style dialog")),
        }
        Ok(())
    }

    /// Custom ▸ Copy Ruler (⌘1): the ruler of the paragraph where the selection starts.
    pub fn copy_ruler(&mut self) {
        self.copied_ruler = Some(self.first_ruler());
        self.end_typing(); // US1 bcopyruler
    }

    /// Custom ▸ Paste Ruler (⌘2): the copied ruler on every paragraph the selection touches, as
    /// "Paste Ruler". Those paragraphs are selected afterwards, their marks included (E4 and MK5
    /// ruler: "#" typed next replaced the paragraph). They keep their styles (T21 pasteline).
    pub fn paste_ruler(&mut self) {
        let Some(ruler) = self.copied_ruler.clone() else { return };
        self.begin("Paste Ruler");
        self.on_pieces(|s| {
            let ruler = crate::ruler::fitted(&ruler, s.margins_width());
            let paste = |r: &mut ParaFormat| *r = ParaFormat { style: r.style, ..ruler.clone() };
            // All the text of several chosen cells (T21 chosen).
            if s.chosen_cells() > 1 {
                return s.on_chosen(|_, story| story.rulers_mut().for_each(paste));
            }
            let (chosen, short) = (s.ruler_paragraphs(), s.selection.stops_short());
            s.story.rulers_of(chosen.clone(), short).for_each(paste);
            s.select_paragraphs(chosen);
        });
        self.finish();
    }

    /// A Font menu item: "Font Change" (E3).
    pub fn font(&mut self, name: &str) {
        let name = FontName::from(name);
        self.change_chars("Font Change", move |_, f| {
            f.font = name.clone();
            // It is the font of all letters now.
            f.exact.east_asian = f.exact.east_asian.is_some().then(|| name.clone());
        });
    }

    /// A Size menu item or Size ▸ Other…: "Size Change" (E3).
    pub fn size(&mut self, points: u16) {
        self.change_chars("Size Change", move |_, f| (f.size, f.exact.half_points) = (points, 0));
    }

    /// Size ▸ Larger (⌘K) and Smaller (⌘J): one point more or less for every character, not
    /// the next size in the menu (E3: 12 to 13, three times to 15; 12 to 11; 9 to 8). Nothing
    /// gets smaller than 4 (E3 smallest) or larger than 127
    /// (BS1 largest).
    pub fn grow(&mut self, by: i16) {
        // A file can have others, which stay as they are where they would go the other way.
        let to = move |size: u16| match size.saturating_add_signed(by) {
            larger if by > 0 => larger.min(127).max(size),
            smaller => smaller.max(4).min(size),
        };
        self.change_chars("Size Change", move |_, f| f.size = to(f.size));
    }

    /// Changes the selected characters' formats as one undoable step, or, at an insertion
    /// point, the format the next typed character gets.
    fn change_chars(&mut self, name: &'static str, change: impl Fn(&dyn Metrics, &mut CharFormat)) {
        // With a style dialog open, the menus define the style (D1, ES1), in what its Affects
        // boxes check (ES3).
        if let Some(d) = &mut self.style_dialog {
            let old = d.chars.clone();
            change(&self.metrics, &mut d.chars);
            d.restyled |= style::style_bytes(&old) != style::style_bytes(&d.chars);
            if let Some((sets, _)) = &mut d.affects {
                // In today's habits what is set is what the style affects.
                if self.habits == Habits::Today {
                    *sets |= style::differing_chars(&old, &d.chars);
                }
                d.chars = style::masked_chars(&d.chars, &old, *sets);
            }
            return;
        }
        let apply = |metrics: &dyn Metrics, f: &CharFormat| {
            let mut f = f.clone();
            change(metrics, &mut f);
            f
        };
        if self.selection.is_empty() && self.chosen_cells() < 2 && self.pieces().is_none() {
            let format = apply(&self.metrics, &self.typing_format());
            // The place keeps it when the insertion point leaves, and it is a step of its own,
            // "Undo Style Change" (E6 leave, back, word, menu, undo, undoaway).
            let at = self.selection.start();
            self.begin(name);
            self.story.paragraphs[at.paragraph].hold(at.offset, &format);
            self.finish();
            self.typing = Some(format);
            return;
        }
        self.begin(name);
        // Several chosen cells change whole (T8 bold).
        if self.chosen_cells() > 1 {
            self.edit_table(|t, m| {
                for cell in t.cells.iter_mut().filter(|c| c.is_chosen()) {
                    cell.story.paragraphs.iter_mut().for_each(|p| p.change_format_on(0, |f| apply(m, f)));
                }
                crate::table::refit(t, m, &[]);
            });
            self.finish();
            return;
        }
        self.on_pieces(|s| {
            let (start, end) = (s.selection.start(), s.selection.end());
            if start == end {
                // The end of a note, with the one behind it: what is typed there next takes the format
                // (SA2 shiftright).
                let format = apply(&s.metrics, &s.typing_format());
                s.story.paragraphs[end.paragraph].hold(end.offset, &format);
                return;
            }
            s.story.change_format(start, end, |_, f| apply(&s.metrics, f));
        });
        self.finish();
    }

    /// The format of the first selected character, or what typing would use.
    fn typing_format_for_selection(&self) -> CharFormat {
        if let Part::Cell(home, p, _) = self.target
            && self.chosen_cells() > 1
        {
            let story = self.now(home);
            let mut cells = story.paragraphs[p].table_before.iter().flat_map(|t| &t.cells);
            if let Some(first) = cells.find(|c| c.is_chosen()) {
                let paragraph = &first.story.paragraphs[0];
                let one = paragraph.text().chars().next().map_or(0, char::len_utf8);
                return paragraph.format_at(one).clone();
            }
        }
        let (part, selection) = self.first_selected();
        if selection.is_empty() && part == self.target {
            return self.typing_format();
        }
        let start = selection.start();
        let paragraph = &self.story_of(part).paragraphs[start.paragraph];
        if start.offset < paragraph.text().len() {
            let next =
                start.offset + paragraph.text()[start.offset..].chars().next().map_or(0, char::len_utf8);
            paragraph.format_at(next).clone()
        } else {
            paragraph.format_at(start.offset).clone()
        }
    }

    /// The format the menus' check marks show: that of the first selected character, or of the
    /// text typed next; the style's while its dialog is open.
    pub fn current_format(&self) -> CharFormat {
        if let Some(d) = &self.style_dialog {
            return d.chars.clone();
        }
        self.typing_format_for_selection()
    }

    /// The paragraphs a change of the ruler applies to: those the selection touches. One that
    /// ends at a paragraph's start, as a triple-click's does, does not reach into that paragraph
    /// (ST4b addruler: only the clicked paragraph became right-aligned).
    fn ruler_paragraphs(&self) -> std::ops::RangeInclusive<usize> {
        self.selection.paragraphs()
    }

    /// The ruler shown: the first of those paragraphs' (spec/ruler.md); the style's while a
    /// paragraph style's dialog is open.
    pub fn shown_ruler(&self) -> ParaFormat {
        if let Some(para) = self.style_dialog.as_ref().and_then(|d| d.para.as_ref()) {
            return para.clone();
        }
        self.first_ruler()
    }

    /// What the rulers to which a change goes have in common of the room around their paragraphs.
    pub fn shown_room(&self) -> SomeRoom {
        if let Some(para) = self.style_dialog.as_ref().and_then(|d| d.para.as_ref()) {
            return SomeRoom::common([para.room]);
        }
        if self.chosen_cells() > 1
            && let Part::Cell(home, p, _) = self.target
            && let Some(table) = self.now(home).paragraphs[p].table_before.as_deref()
        {
            let chosen = table.cells.iter().filter(|c| c.is_chosen());
            return SomeRoom::common(chosen.flat_map(|c| c.story.paragraphs.iter().map(|p| p.format.room)));
        }
        let Some(pieces) = self.pieces() else {
            return SomeRoom::common(self.story.rooms_of(&self.selection));
        };
        // As a change does, without the very start of the last one.
        let last = pieces.len() - 1;
        let some = pieces.iter().enumerate().filter(|(k, (_, piece))| *k < last || !piece.is_empty());
        SomeRoom::common(some.flat_map(|(_, (home, piece))| self.story_at(*home).rooms_of(piece)))
    }

    /// The width between a story's margins and its rulers' 0 on the other side: a cell's counts from line to
    /// line, five points more than its text has (T21 edges; H2 cell).
    fn ruler_width(&self, part: Part) -> Twips {
        match part {
            Part::Cell(home, p, c) => {
                let table = self.story_at(home).paragraphs[p].table_before.as_ref().expect("a table");
                crate::table::ruler_width(&table.cells[c])
            }
            _ => self.width_of(part),
        }
    }

    /// The width that a change of rulers goes by: with several cells chosen the first one's, for all of them
    /// (T21 mixed).
    fn margins_width(&self) -> Twips {
        if self.chosen_cells() > 1
            && let Part::Cell(home, p, _) = self.target
            && let Some(table) = self.now(home).paragraphs[p].table_before.as_deref()
            && let Some(first) = table.cells.iter().find(|c| c.is_chosen())
        {
            return crate::table::ruler_width(first);
        }
        self.ruler_width(self.target)
    }

    /// Where the ruler's 0 is in the view, and how wide the page or cell is that it measures:
    /// from the paper's left edge, or a cell's box, as its text's margins are.
    pub fn ruler_place(&self) -> (f64, f64) {
        let width = self.width_of(self.target).as_points();
        let Part::Cell(home, _, c) = self.target else { return (0.0, width) };
        let room = self.width_of(home.into()).as_points();
        let left = self.table().map_or(0.0, |t| t.left(room) + f64::from(t.cells[c].rect.left));
        (left + crate::table::INSET, width)
    }

    /// ⇧⌘L, ⇧⌘C, ⇧⌘R and ⇧⌘J, which only WriteNow's help tells of: another alignment for the
    /// paragraphs the selection touches, which are selected first. More of them in a row are one
    /// step for Undo, which leaves the paragraphs selected (US1 ncenter, ncenterright; US4 align…); each is one
    /// in today's habits.
    fn align_by_key(&mut self, alignment: Alignment) {
        let open = self.habits == Habits::WriteNow
            && self.aligned == Some(self.selection)
            && self.history.last_is("Ruler Change");
        if !open {
            if self.chosen_cells() < 2 {
                self.on_pieces(|s| s.select_paragraphs(s.ruler_paragraphs()));
            }
            self.begin("Ruler Change");
        }
        self.ruler_step = true;
        self.change_ruler(crate::ruler::Change::Align(alignment), crate::ruler::DragKey::None);
        self.ruler_step = false;
        self.aligned = Some(self.selection);
    }

    /// Changes the ruler of the paragraphs the selection touches, or of all in the chosen cells
    /// (T12 center, left150). What changes while WriteNow's ruler is active is one step to undo
    /// (R2 undo, undotwo); for a shell that draws its own ruler each change is one.
    fn on_rulers(&mut self, change: impl Fn(&mut Story, std::ops::RangeInclusive<usize>, bool, Twips)) {
        // With a paragraph style's dialog open the ruler defines the style, in what its Affects
        // boxes check (D1, ES3); with a character style's it does nothing.
        if self.style_dialog.is_some() {
            let width = self.margins_width();
            let Some(d) = self.style_dialog.as_mut() else { return };
            let Some(old) = &d.para else { return };
            let mut story = Story::default();
            story.paragraphs[0].format = old.clone();
            change(&mut story, 0..=0, false, width);
            let new = std::mem::take(&mut story.paragraphs[0].format);
            d.para = Some(match &mut d.affects {
                Some((_, sets)) => {
                    if self.habits == Habits::Today {
                        *sets |= style::differing_para(old, &new);
                    }
                    style::masked_para(&new, old, *sets)
                }
                None => new,
            });
            return;
        }
        let open =
            self.habits == Habits::WriteNow && self.ruler.is_some() && self.history.last_is("Ruler Change");
        if !open && !self.ruler_step {
            self.begin("Ruler Change");
        }
        if self.chosen_cells() > 1 {
            let width = self.margins_width();
            self.edit_table(|t, m| {
                for cell in t.cells.iter_mut().filter(|c| c.is_chosen()) {
                    let count = cell.story.paragraphs.len();
                    change(&mut cell.story, 0..=count - 1, false, width);
                }
                crate::table::refit(t, m, &[]);
            });
        } else {
            self.on_pieces(|s| {
                let (paragraphs, short) = (s.ruler_paragraphs(), s.selection.stops_short());
                let width = s.ruler_width(s.target);
                change(&mut s.story, paragraphs, short, width);
            });
        }
        self.finish();
    }

    /// Makes a change on the ruler for those paragraphs, the key held (see [`crate::ruler::change`]).
    pub fn change_ruler(&mut self, change: crate::ruler::Change, key: crate::ruler::DragKey) {
        let shown = self.shown_ruler();
        self.on_rulers(|story, paragraphs, beyond, width| {
            crate::ruler::change(story.rulers_of(paragraphs, beyond), &shown, change, key, width);
        });
    }

    /// A press on the ruler's button for a point less or more line spacing. `going_on` for what a
    /// button held down does after its first point: all of it is one step for Undo, as whatever is
    /// done while WriteNow's ruler is active is (R2 undotwo).
    pub fn space_by(&mut self, by: Twips, key: crate::ruler::DragKey, going_on: bool) {
        let active = self.ruler.clone();
        if going_on {
            self.ruler = Some(self.ruler_paragraphs());
        }
        self.ruler_step = going_on && self.habits == Habits::Today && self.history.last_is("Ruler Change");
        self.change_ruler(crate::ruler::Change::SpaceBy(by), key);
        self.ruler_step = false;
        self.ruler = active;
    }

    /// A click on the ruler at screen coordinates (spec/ruler.md): the first activates it for
    /// the paragraphs of the selection; then its second row has the alignment buttons, those for
    /// less and more line spacing, the spacing's value and the Fixed/Flexible switch.
    fn ruler_click(&mut self, x: i32, y: i32, key: crate::ruler::DragKey) -> Result<(), String> {
        use crate::ruler::Change;
        // With a paragraph style's dialog open the ruler is active and defines the style (D1).
        let in_dialog = self.style_dialog.as_ref().is_some_and(|d| d.para.is_some());
        if self.ruler.is_none() && !in_dialog {
            // Inactive, the ruler shows only its scale; below it is the window's title bar,
            // where a click does nothing (ST4 addruler: two clicks at y 53 changed nothing).
            if y < TITLE_BAR_TOP {
                self.ruler = Some(self.ruler_paragraphs());
            }
            return Ok(());
        }
        // The buttons on the second row: left, justify, centre, right (F2).
        let alignment = match (x, y) {
            (70..=90, 45..=60) => Some(Alignment::Left),
            (100..=120, 45..=60) => Some(Alignment::Justify),
            (129..=149, 45..=60) => Some(Alignment::Center),
            (158..=178, 45..=60) => Some(Alignment::Right),
            _ => None,
        };
        let change = match (alignment, x, y) {
            (Some(alignment), ..) => Change::Align(alignment),
            // One point less or more a click (R2 lessspace, morespace).
            (_, 347..=366, 45..=60) => Change::SpaceBy(Twips::points(-1)),
            (_, 368..=387, 45..=60) => Change::SpaceBy(Twips::points(1)),
            (_, 390..=421, 45..=60) => {
                self.spacing_dialog = Some(String::new());
                return Ok(());
            }
            // Whichever the ruler shown is not (G2 fixed, R3 plainflip).
            (_, 425..=460, 45..=60) => {
                Change::Fixed(matches!(self.shown_ruler().line_spacing, LineSpacing::Flexible(_)))
            }
            _ => return Err(format!("ruler click at {x} {y}")),
        };
        self.change_ruler(change, key);
        Ok(())
    }

    /// Return in the "Line spacing:" dialog (R2 value).
    fn set_line_spacing(&mut self) -> Result<(), String> {
        let typed = self.spacing_dialog.take().unwrap_or_default();
        let points: i32 = typed.parse().map_err(|_| format!("line spacing {typed}"))?;
        self.change_ruler(crate::ruler::Change::Space(Twips::points(points)), crate::ruler::DragKey::None);
        Ok(())
    }

    /// A drag on the active ruler at screen coordinates, with the key held (R1, R2): of a
    /// margin's or the first line's marker, a tab, or a new tab out of its well. What is grabbed
    /// moves as far as the pointer.
    fn ruler_drag(&mut self, (x, y): (i32, i32), (to_x, to_y): (i32, i32), key: &str) -> Result<(), String> {
        use crate::ruler::{Change, DragKey, Marker};
        let scale = self.ruler_scale();
        // In a cell the ruler's 0 is the cell's left line, not where its margins count from.
        let origin = match self.target {
            Part::Cell(..) => self.ruler_place().0 - crate::table::INSET,
            _ => 0.0,
        } + f64::from(SCREEN_X);
        let drop = |points: f64| if key == "super" { points } else { scale.snap(points) };
        let land = |points: f64| Twips::points(drop(points) as i32);
        let off = to_y >= 60;
        // With Shift and Command both it goes as with Shift (R3 both).
        let held = match key {
            "shift" | "shift+alt" | "alt+shift" => DragKey::Shift,
            "alt" => DragKey::Command,
            _ => DragKey::None,
        };
        const WELLS: [(i32, TabKind); 4] =
            [(227, TabKind::Left), (251, TabKind::Center), (278, TabKind::Right), (299, TabKind::Decimal)];
        if y >= 45 && (x, y) == (to_x, to_y) {
            // A button held as long as a drag takes: those for the spacing go on, five times in
            // that time (R3 hold, cmdspace).
            for _ in 0..if (347..=387).contains(&x) { 5 } else { 1 } {
                self.ruler_click(x, y, held)?;
            }
            return Ok(());
        }
        if y >= 45 {
            let well = WELLS.iter().find(|w| (w.0 - x).abs() <= 8);
            let &(_, kind) = well.ok_or_else(|| format!("ruler drag at {x} {y}"))?;
            if !off {
                let to = land(f64::from(to_x) - origin);
                self.change_ruler(Change::Tab { from: None, to: Some(to), kind }, held);
            }
            return Ok(());
        }
        let shown = self.shown_ruler();
        let width = self.margins_width();
        let at = f64::from(x) - origin;
        let near = |t: Twips| (t.as_points() - at).abs() <= 3.0;
        let moved = |t: Twips| land(t.as_points() + f64::from(to_x - x));
        let right = width - shown.right_margin;
        if y >= 40 && near(shown.first_line) {
            self.change_ruler(Change::Margin(Marker::FirstLine, moved(shown.first_line)), held);
        } else if near(shown.left_margin) {
            self.change_ruler(Change::Margin(Marker::LeftMargin, moved(shown.left_margin)), held);
        } else if near(right) {
            self.change_ruler(Change::Margin(Marker::RightMargin, width - moved(right)), held);
        } else if let Some(tab) = shown.tabs.iter().find(|t| near(t.position)).copied() {
            let to = (!off).then(|| moved(tab.position));
            self.change_ruler(Change::Tab { from: Some(tab.position), to, kind: tab.kind }, held);
        } else {
            return Err(format!("ruler drag at {x} {y}"));
        }
        Ok(())
    }

    /// The document as it is now, for saving.
    pub fn document(&self) -> Document {
        let mut doc = Document { paper: self.paper, ..self.rest.clone() };
        let home = self.target.home();
        *slot(&mut doc, home.into()) = self.now(home).into_owned();
        doc
    }

    /// The main text.
    fn main_story(&self) -> &Story {
        self.story_at(Home::Body)
    }

    /// One of the document's own stories. A cell being edited is empty in it: [`Self::now`] has it.
    fn story_at(&self, home: Home) -> &Story {
        match home {
            _ if self.target == home.into() => &self.story,
            Home::Body => &self.rest.body,
            Home::Header(i) => &self.rest.headers[i],
            Home::Footer(i) => &self.rest.footers[i],
            Home::Footnote(i) => &self.rest.footnotes[i],
        }
    }

    /// One of the document's stories as it is now.
    fn story_of(&self, part: Part) -> &Story {
        match part {
            _ if part == self.target => &self.story,
            Part::Cell(home, p, c) => {
                &self.story_at(home).paragraphs[p].table_before.as_ref().expect("a table").cells[c].story
            }
            _ => self.story_at(part.home()),
        }
    }

    /// The table whose cell is being edited, that cell without its text.
    fn table(&self) -> Option<&crate::document::Table> {
        let Part::Cell(home, p, _) = self.target else { return None };
        self.story_at(home).paragraphs[p].table_before.as_deref()
    }

    /// The width a story is laid out in: the main text and a note a column's (P18 notethree), a cell its
    /// box's, a header or footer the paper's.
    fn width_of(&self, part: Part) -> Twips {
        match part {
            Part::Body => self.paper.column_width(),
            Part::Cell(home, p, c) => {
                let story = self.story_at(home);
                let r = story.paragraphs[p].table_before.as_ref().expect("a table").cells[c].rect;
                Twips::points(i32::from(r.right - r.left) - 2 * crate::table::INSET as i32)
            }
            Part::Footnote(_) => self.paper.column_width(),
            _ => self.paper.width,
        }
    }

    /// One of the document's own stories with the cell being edited in its place, its table's rows
    /// fitted to it.
    fn now(&self, home: Home) -> std::borrow::Cow<'_, Story> {
        let story = self.story_at(home);
        let Part::Cell(_, p, c) = self.target else { return std::borrow::Cow::Borrowed(story) };
        if self.target.home() != home {
            return std::borrow::Cow::Borrowed(story);
        }
        std::borrow::Cow::Owned(self.kept_cell(story, || {
            let mut story = story.clone();
            if let Some(t) = story.paragraphs[p].table_before.as_deref_mut() {
                t.cells[c].story = self.story.clone();
                crate::table::refit(t, &self.metrics, &[]);
            }
            story
        }))
    }

    /// The main text as it is now (see [`Self::now`]).
    fn main_now(&self) -> std::borrow::Cow<'_, Story> {
        self.now(Home::Body)
    }

    /// Format ▸ Insert Table (⇧⌘T): opens its dialog with the first format, 5 columns and 3
    /// rows, Columns selected (D1, T1). With text selected the item is Text to Table, whose
    /// dialog has the formats alone (T16).
    pub fn open_table_dialog(&mut self) {
        let text = match self.table_item() {
            TableItem::Insert => false,
            TableItem::FromText => true,
            TableItem::ToText => return,
        };
        self.table_dialog = Some(TableDialog { text, ..TableDialog::default() });
    }

    /// A click in the Insert Table dialog (T1): a format's picture (two rows of four at x
    /// 315, 375, 435, 495 and y 175, 203), a field (Columns at 368,331, Rows at 505,331),
    /// Cancel (418,365) or OK (494,365).
    fn table_dialog_click(&mut self, x: i32, y: i32, clicks: u8) {
        let Some(d) = self.table_dialog.as_mut() else { return };
        let near = |at: i32, r: i32, v: i32| (at - r..=at + r).contains(&v);
        // Text to Table's dialog is lower and stands lower (T16): its pictures are 41 pixels
        // further down, its buttons at y 283.
        let y = match () {
            _ if !d.text => y,
            _ if y > 260 => y + 82,
            _ => y - 41,
        };
        if let Some(k) = [315, 375, 435, 495].iter().position(|&cx| near(cx, 28, x))
            && let Some(row) = [175, 203].iter().position(|&cy| near(cy, 12, y))
        {
            d.format = (row * 4 + k + 1) as u8;
            return;
        }
        match (x, y) {
            (350..=386, 320..=342) if !d.text => (d.rows_field, d.all) = (false, clicks >= 2),
            (487..=524, 320..=342) if !d.text => (d.rows_field, d.all) = (true, clicks >= 2),
            (388..=449, 355..=376) => self.table_dialog = None,
            (463..=528, 355..=376) => self.insert_table(),
            _ => {}
        }
    }

    fn table_dialog_key(&mut self, key: &str) -> Result<(), String> {
        let Some(d) = self.table_dialog.as_mut() else { return Ok(()) };
        match key {
            "Return" | "KP_Enter" => self.insert_table(),
            "alt+period" | "Escape" => self.table_dialog = None,
            "Tab" | "shift+Tab" => (d.rows_field, d.all) = (!d.rows_field, true),
            "BackSpace" => {
                let field = if d.rows_field { &mut d.rows } else { &mut d.columns };
                if d.all {
                    field.clear();
                } else {
                    field.pop();
                }
                d.all = false;
            }
            _ => return Err(format!("key {key} in the Insert Table dialog")),
        }
        Ok(())
    }

    /// The Insert Table dialog's OK: the table goes in at the insertion point, which splits
    /// its paragraph, the table standing before the second half (T1 midtext; in an empty
    /// paragraph an empty one follows the table). Its columns share the paragraph's width
    /// (T1c). A table taller than a page is refused with an alert (T2 long). Afterwards
    /// typing goes to the first cell (T1 cells), where the core puts the insertion point;
    /// WriteNow selects all the cells.
    fn insert_table(&mut self) {
        let Some(d) = self.table_dialog.take() else { return };
        if d.text {
            return self.text_to_table(d.format);
        }
        self.stop_check();
        let (Ok(columns), Ok(rows)) = (d.columns.trim().parse::<usize>(), d.rows.trim().parse::<usize>())
        else {
            return;
        };
        if columns == 0 || rows == 0 || self.table().is_some() || self.refuses_pieces() {
            return;
        }
        let empty = self.table_paragraph();
        let at = self.selection.start();
        let frame = crate::layout::Frame::new(
            &self.story.paragraphs[at.paragraph].format,
            self.width_of(self.target),
        );
        let width = (frame.right - frame.left).round() as i32;
        self.caret(at);
        let format = crate::table::Format(d.format);
        let table = crate::table::new_table(columns, rows, format, width, &empty, &self.metrics);
        self.place_table("Insert Table", table, &[]);
    }

    /// Format ▸ Text to Table: the selected text becomes a table in one of the eight formats, a
    /// row for each paragraph and a cell for each piece between its tabs, as many columns as the
    /// paragraph with most pieces has (T16 tabs, ragged, blank). In a cell that takes the place
    /// of several (the heading of formats 5 to 8) the pieces are paragraphs (T16 format). What
    /// is left of the first and last paragraph stays before and after the table (T16 word).
    /// A table in the text goes in as the lines Table to Text makes of it (T20 table).
    pub fn text_to_table(&mut self, format: u8) {
        if self.refuses_pieces() || self.table().is_some() || self.selection.is_empty() {
            return;
        }
        let (start, end) = (self.selection.start(), self.selection.end());
        let mut lines = self.story.paragraphs[start.paragraph..=end.paragraph].to_vec();
        let last = lines.len() - 1;
        lines[last].split_off(end.offset);
        lines[0].delete(0..start.offset);
        lines[0].table_before = None;
        // A last paragraph of which only the start is reached gives no row.
        let reached = if last > 0 && end.offset == 0 { last } else { last + 1 };
        let empty = self.table_paragraph();
        let lines = lines.into_iter().enumerate().flat_map(|(i, mut p)| {
            let table = p.table_before.take().map_or_else(Vec::new, |t| t.into_lines());
            table.into_iter().chain((i < reached).then_some(p))
        });
        let rows: Vec<Vec<Paragraph>> = lines.map(Paragraph::split_at_tabs).collect();
        let columns = rows.iter().map(Vec::len).max().unwrap_or(1);
        let frame = crate::layout::Frame::new(
            &self.story.paragraphs[start.paragraph].format,
            self.width_of(self.target),
        );
        let width = (frame.right - frame.left).round() as i32;
        let format = crate::table::Format(format.clamp(1, 8));
        let mut table = crate::table::new_table(columns, rows.len(), format, width, &empty, &self.metrics);
        let pieces: Vec<Marks> = rows.iter().flatten().map(|piece| piece.marks()).collect();
        let order = crate::table::fill(&mut table, columns, rows, &empty);
        let order: Vec<(usize, Marks)> = order.into_iter().map(|k| (k, pieces[k])).collect();
        crate::table::refit(&mut table, &self.metrics, &[]);
        self.place_table("Text to Table", table, &order);
        // The text of a table of one cell is selected. In today's habits one is chosen of any number.
        if self.chosen_cells() == 1 && self.habits == Habits::WriteNow {
            self.select_cell_text();
            self.finish();
        }
    }

    /// Puts a new table in the selection's place, or gives the alert that it is too tall. The pieces of the
    /// selected text are in its cells in this `order`, with what each has of markers.
    fn place_table(
        &mut self,
        name: &'static str,
        mut table: crate::document::Table,
        order: &[(usize, Marks)],
    ) {
        // WriteNow chooses them all. In today's habits the first word goes into the first cell, and shows it.
        if self.habits == Habits::Today {
            crate::table::choose(&mut table, 0..1);
        } else {
            table.cells.iter_mut().for_each(|cell| cell.format.state = crate::table::state::SHOWN);
        }
        if table.height() > crate::paginate::PageFrame::of(&self.paper).between() {
            self.alert = Some(TABLE_TOO_TALL.to_owned());
            return;
        }
        let (at, end) = (self.selection.start(), self.selection.end());
        // It stands where the paragraph's first line starts, and stays there (T7 both, first).
        table.ruler = self.story.paragraphs[at.paragraph].format.clone();
        self.begin(name);
        if self.target == Part::Body && !order.is_sorted_by_key(|piece| piece.0) {
            // The notes go where their references go.
            let first = self.story.marks_before(at.paragraph, None)
                + self.story.paragraphs[at.paragraph].marks_to(at.offset);
            let mut sorted: Vec<&(usize, Marks)> = order.iter().collect();
            sorted.sort_by_key(|piece| piece.0);
            let taken = |(k, marks): &(usize, Marks)| (*k, self.rest.detach(first, first + *marks));
            let mut attached: HashMap<usize, Attached> = sorted.into_iter().map(taken).collect();
            let mut next = first;
            for (k, marks) in order {
                self.rest.attach(next, attached.remove(k).unwrap_or_default());
                next = next + *marks;
            }
        }
        // Text to Table: what is left of the first paragraph and of the last keep their own ruler
        // and, when empty, the format of the text beside them (T16 bold, times). Notes in the
        // text went into the table with it.
        if at != end {
            let paragraphs = &mut self.story.paragraphs;
            let mut tail = if end.offset == 0 {
                paragraphs[end.paragraph].clone()
            } else {
                let format = paragraphs[end.paragraph].format_typed_at(end.offset);
                let mut tail = paragraphs[end.paragraph].split_off(end.offset);
                tail.set_empty_format(&format);
                tail
            };
            tail.table_before = None;
            paragraphs.drain(at.paragraph + 1..=end.paragraph);
            let head = &mut paragraphs[at.paragraph];
            let end = head.text().len();
            head.delete(at.offset..end);
            let left = at.offset > 0 || at.paragraph == 0 || head.table_before.is_some();
            if !left {
                paragraphs.remove(at.paragraph);
            }
            paragraphs.insert(at.paragraph + usize::from(left), tail);
            self.place_table_before(at.paragraph + usize::from(left), table);
            return;
        }
        // At a paragraph's start the table goes between it and the one before (T6: in the empty
        // line after "above"); in the first paragraph an empty line stays above it (T1c).
        let paragraphs = &mut self.story.paragraphs;
        let p = if at.offset == 0 && at.paragraph > 0 && paragraphs[at.paragraph].table_before.is_none() {
            at.paragraph
        } else {
            let tail = paragraphs[at.paragraph].split_off(at.offset);
            paragraphs.insert(at.paragraph + 1, tail);
            at.paragraph + 1
        };
        self.place_table_before(p, table);
    }

    /// A new table before paragraph `p` of the story being edited, its cells chosen: the end of the step.
    fn place_table_before(&mut self, p: usize, table: crate::document::Table) {
        let paragraph = &mut self.story.paragraphs[p];
        paragraph.table_before = Some(Box::new(table));
        (paragraph.keep, paragraph.keep_anew) = (false, false);
        self.caret(Position::new(p, 0));
        self.retarget(Part::Cell(self.target.home(), p, 0));
        self.caret(Position::new(0, 0));
        self.finish();
    }

    /// An empty paragraph in Table Style, as a new table's cells have.
    fn table_paragraph(&self) -> Paragraph {
        let defaults = style::StyleSheet::default();
        let sheet = &self.rest.styles;
        let table_style = sheet.get(style::TABLE).or(defaults.get(style::TABLE)).expect("Table Style");
        let ruler = ParaFormat { style: style::TABLE, ..table_style.para.clone().unwrap_or_default() };
        Paragraph::new("", CharFormat { style: 0, ..table_style.chars.clone() }, ruler)
    }

    /// Removes the table before paragraph `p`; the insertion point goes to the start of that
    /// paragraph (T3c delrow: the document then empty).
    fn delete_table(&mut self, p: usize, name: &'static str) {
        self.begin(name); // US2 undowhole: Undo chooses the cells again
        self.retarget(self.target.home().into());
        self.caret(Position::new(p, 0));
        if let Some(table) = self.story.paragraphs[p].table_before.take()
            && self.target == Part::Body
        {
            // The notes of its cells go with it (T6 row).
            let first = self.story.marks_before(p, None);
            self.rest.detach(first, first + table.marks());
        }
        self.finish();
    }

    /// Format ▸ Table to Text: the table with the insertion point becomes lines of text, all of
    /// it selected (T9 cell, pair). A row gives a line, a tab between its cells; a cell of more
    /// paragraphs breaks the line at each (T9 lines). The lines are in Body Style, whatever the
    /// rulers in the cells and round the table (T9 rulers). Dimmed outside a table (T9 text).
    pub fn table_to_text(&mut self) {
        let Part::Cell(home, p, _) = self.target else { return };
        self.begin("Table to Text");
        self.retarget(home.into());
        let Some(table) = self.story.paragraphs[p].table_before.take() else { return };
        let body = self.rest.styles.get(style::BODY).and_then(|s| s.para.clone());
        let named = if self.own_style() == style::BODY { 0 } else { style::BODY }; // TH1 totext
        let ruler = ParaFormat { style: named, ..body.unwrap_or_default() };
        let mut lines = table.into_lines();
        for line in &mut lines {
            line.format = ruler.clone();
            line.end_with_mark();
        }
        let after = p + lines.len();
        self.story.paragraphs.splice(p..p, lines);
        self.selection =
            Selection { anchor: Position::new(p, 0), active: Position::new(after, 0), goal_x: None };
        self.finish();
    }

    /// Makes the cell being edited the chosen one (see [`crate::table::state`]).
    fn choose_cell(&mut self) {
        if let Part::Cell(_, _, c) = self.target {
            self.edit_table(|t, _| crate::table::choose(t, c..c + 1));
        }
    }

    /// Runs `f` on the table whose cell is being edited, that cell's text in its place.
    fn edit_table<R>(&mut self, f: impl FnOnce(&mut crate::document::Table, &dyn Metrics) -> R) -> Option<R> {
        let Part::Cell(home, p, c) = self.target else { return None };
        let table = slot(&mut self.rest, home.into()).paragraphs[p].table_before.as_deref_mut()?;
        table.cells[c].story = std::mem::take(&mut self.story);
        let result = f(table, &self.metrics);
        self.story = std::mem::take(&mut table.cells[c].story);
        Some(result)
    }

    /// The table palette, which stands at the window's right while the insertion point is in a
    /// table (T3c: gone after a click below the table): which tool is at `y` when `x` is on it.
    /// Its nine tools are 26 pixels apart, the first from y 76 (T3).
    fn palette_tool(&self, x: i32, y: i32) -> Option<i32> {
        let on = matches!(self.target, Part::Cell(..)) && (458..=485).contains(&x) && (76..310).contains(&y);
        on.then(|| (y - 76) / 26 + 1)
    }

    /// A click on the table palette's tool (T3 to T3e, T10): the tools act on the chosen cells.
    /// Tool 9 opens the Borders dialog.
    fn palette_click(&mut self, tool: i32) -> Result<(), String> {
        let Part::Cell(home, p, _) = self.target else { return Ok(()) };
        let Some(table) = self.table() else { return Ok(()) };
        let span = crate::table::chosen_span(table).unwrap_or(table.rect);
        match tool {
            // New columns as wide as the chosen ones; a table already as wide as the column
            // leaves no room (T3, T3c, T3e).
            1 => {
                let width = i32::from(table.rect.right) + i32::from(span.right - span.left) - 1;
                let today = self.habits == Habits::Today;
                if let Some(room) = today.then(|| self.with_columns(home, table, span)).flatten() {
                    self.begin("Duplicate Column");
                    self.restructure(|t, _| crate::table::add_columns_right(t, span));
                    self.edit_table(|t, metrics| crate::table::squeeze(t, room, metrics));
                    self.go_to_one_new();
                    self.finish();
                } else if today || width > self.width_of(home.into()).as_points().round() as i32 {
                    self.alert = Some(TABLE_TOO_WIDE.to_owned());
                    // It leaves the whole columns chosen (T14 toowide; T10 add).
                    self.edit_table(|t, _| crate::table::choose_columns(t));
                } else {
                    self.begin("Duplicate Column");
                    self.restructure(|t, _| crate::table::add_columns_right(t, span));
                    self.go_to_one_new();
                    self.finish();
                }
            }
            2 if self.many_rows(span) => self.alert = Some(ROWS_TOO_TALL.to_owned()),
            2 => {
                self.begin("Duplicate Row"); // the names: T5 undoadd to undofill
                self.restructure(|t, m| crate::table::add_rows_below(t, span, m));
                self.go_to_one_new();
                self.finish();
            }
            3 | 4 if crate::table::removal_takes_all(table, tool == 3) => {
                let today = if tool == 3 { ALL_COLUMNS } else { ALL_ROWS };
                let told = if self.habits == Habits::Today { today } else { TABLE_DELETE_ALL };
                self.alert = Some(told.to_owned());
                self.pending =
                    Some(Pending::DeleteTable(p, if tool == 3 { "Delete Column" } else { "Delete Row" }));
            }
            3 | 4 => {
                self.begin(if tool == 3 { "Delete Column" } else { "Delete Row" });
                let mut needs = Vec::new();
                self.restructure(|t, m| {
                    if tool == 3 {
                        needs = crate::table::needs_beside(t, m);
                        crate::table::remove_columns(t);
                    } else {
                        crate::table::remove_rows(t);
                    }
                });
                self.needs = needs;
                if self.habits == Habits::Today {
                    // Typing goes on in the cell that has come in their place, or in the last one before it.
                    let before =
                        |c: &crate::document::Cell| c.rect.top <= span.top && c.rect.left <= span.left;
                    let beside = self.table().and_then(|t| t.cells.iter().rposition(before)).unwrap_or(0);
                    self.retarget(Part::Cell(home, p, beside));
                    self.choose_cell();
                    self.caret(Position::new(0, 0));
                } else {
                    // The first cell's text is selected (T3 tool3, tool4; T14 delrow).
                    self.choose_cell();
                    self.select_cell_text();
                }
                self.finish();
            }
            5 | 6 => {
                self.begin(if tool == 5 { "Split Cells Horizontally" } else { "Split Cells Vertically" });
                let goes_on = self.habits == Habits::Today && self.chosen_cells() == 1;
                self.restructure(|t, m| {
                    if tool == 5 { crate::table::split_rows(t, m) } else { crate::table::split_columns(t) }
                });
                if goes_on {
                    // With both halves chosen the next letter would take the place of the text.
                    self.choose_cell();
                }
                self.finish();
            }
            // The tape is dimmed then.
            7 if !crate::table::can_join(table) => {}
            7 => {
                self.begin("Merge Cells");
                self.restructure(crate::table::join);
                if self.habits == Habits::Today {
                    self.caret(self.story.end());
                } else {
                    // Its text is selected (T10 type).
                    self.select_cell_text();
                }
                self.finish();
            }
            9 => {
                self.borders_dialog = Some(BordersDialog {
                    several: crate::table::chosen(table) > 1,
                    marks: self.border_marks,
                    styles: [None; 6],
                });
            }
            _ => return Err(format!("table tool {tool} is not modelled")),
        }
        Ok(())
    }

    /// A click in the Borders dialog (T4, T4c): near a line of the picture of the chosen
    /// cells (x 322 to 443, y 196 to 283) it turns the line's mark over; Cancel (396,322); OK
    /// (468,322).
    fn borders_click(&mut self, x: i32, y: i32) {
        let Some(d) = self.borders_dialog.as_mut() else { return };
        match (x, y) {
            (366..=427, 312..=333) => self.borders_dialog = None,
            (437..=500, 310..=335) => {
                let styles = d.styles;
                self.border_marks = d.marks;
                self.borders_dialog = None;
                self.apply_borders(styles);
            }
            _ => {
                let near = |at: i32, v: i32| (at - 5..=at + 5).contains(&v);
                let across = (322..=443).contains(&x);
                let down = (196..=283).contains(&y);
                let line = match () {
                    _ if across && near(196, y) => 0,
                    _ if across && near(283, y) => 2,
                    _ if down && near(322, x) => 3,
                    _ if down && near(443, x) => 1,
                    _ if d.several && across && near(239, y) => 4,
                    _ if d.several && down && near(382, x) => 5,
                    _ => return,
                };
                d.marks[line] = !d.marks[line];
            }
        }
    }

    /// The dialog's pop-up of line styles, its items 16 pixels apart from y 222 (T4b): the
    /// lines with solid marks take the style.
    fn borders_pick(&mut self, y: i32) -> Result<(), String> {
        let Some(d) = self.borders_dialog.as_mut() else { return Ok(()) };
        let style = usize::try_from((y - 214).div_euclid(16))
            .ok()
            .and_then(|k| crate::table::line::STYLES.get(k))
            .ok_or_else(|| format!("no line style at y {y}"))?;
        for (mark, picked) in d.marks.iter().zip(&mut d.styles) {
            if *mark {
                *picked = Some(*style);
            }
        }
        Ok(())
    }

    /// The Borders dialog's OK with these styles (see [`crate::table::set_borders`]), without
    /// the dialog: for a shell that draws its own. It is an edit also when no style was
    /// picked (T4f ok2).
    pub fn set_borders(&mut self, styles: [Option<u8>; 6]) {
        if !self.palette_shown() {
            return;
        }
        self.apply_borders(styles);
    }

    fn apply_borders(&mut self, styles: [Option<u8>; 6]) {
        if !matches!(self.target, Part::Cell(..)) {
            return;
        }
        self.begin("Set Cell Border");
        self.edit_table(|t, _| crate::table::set_borders(t, styles));
        // The one cell's text is selected (T4 top, T4b s3, T4c undo), but in today's habits typing goes on.
        if self.chosen_cells() == 1 && self.habits == Habits::WriteNow {
            self.select_cell_text();
        }
        self.finish();
    }

    /// Edit ▸ Count…: the selected text, or without a selection what the view shows: the main text, all
    /// headers and footers, or all notes (N1 note, N2 head, headview, noteview). The paragraphs in a
    /// table's cells count like others (N1 table); of several chosen cells, theirs with their ends (N2
    /// cells).
    pub fn count(&self) -> crate::count::Count {
        use crate::count::Counted;
        fn add(pieces: &mut Vec<(String, bool)>, story: &Story) {
            for p in &story.paragraphs {
                for cell in p.table_before.iter().flat_map(|t| &t.cells) {
                    add(pieces, &cell.story);
                }
                pieces.push((p.counted_text(), true));
            }
        }
        let mut pieces = Vec::new();
        let of = if let (true, Part::Cell(home, p, _)) = (self.chosen_cells() > 1, self.target) {
            let story = self.now(home);
            let table = story.paragraphs[p].table_before.iter();
            table.flat_map(|t| &t.cells).filter(|c| c.is_chosen()).for_each(|c| add(&mut pieces, &c.story));
            Counted::Selection
        } else if self.selection.is_empty() && self.pieces().is_none() {
            self.homes_of(self.view_kind).into_iter().for_each(|h| add(&mut pieces, &self.now(h)));
            match self.view_kind {
                ViewKind::Document => Counted::Document,
                ViewKind::HeaderFooter => Counted::HeadersAndFooters,
                ViewKind::Footnotes => Counted::Footnotes,
            }
        } else {
            add(&mut pieces, &self.selected().story);
            // The selection's end is a paragraph's when it takes the mark along (N2 triple).
            if let Some(last) = pieces.last_mut() {
                last.1 = self.takes_mark() && !matches!(self.target, Part::Cell(..));
            }
            Counted::Selection
        };
        crate::count::Count { of, ..crate::count::count(pieces.iter().map(|(t, end)| (t.as_str(), *end))) }
    }

    /// The lines that the chosen cells have ([`crate::table::borders`]).
    pub fn borders(&self) -> [Option<u8>; 6] {
        self.table().map_or([None; 6], crate::table::borders)
    }

    /// How many cells are chosen in the table the insertion point is in; 0 outside a table.
    pub fn chosen_cells(&self) -> usize {
        self.table().map_or(0, crate::table::chosen)
    }

    /// Whether the table palette's tape works: with several cells chosen that no other lies between.
    pub fn can_join(&self) -> bool {
        self.table().is_some_and(crate::table::can_join)
    }

    /// A new column in a table of one row, or a new row in one of one column, is a single cell. It is the chosen one,
    /// so what is typed goes there, as it goes into the first of several.
    fn go_to_one_new(&mut self) {
        if self.chosen_cells() == 1 {
            self.go_to_first_chosen();
        }
    }

    /// Runs `f`, which may add, move or remove cells, on the table whose cell is being edited,
    /// and goes on editing that cell where it went; or, when there are fewer, the one that others were joined
    /// into (T22 mid), or the first.
    fn restructure(&mut self, f: impl FnOnce(&mut crate::document::Table, &dyn Metrics)) {
        let Part::Cell(home, p, c) = self.target else { return };
        let in_text = home == Home::Body;
        let first = if in_text { self.rest.body.marks_before(p, Some(0)) } else { Marks::default() };
        let marks = |story: &Story| if in_text { story.marks() } else { Marks::default() };
        let Some(mut table) = slot(&mut self.rest, home.into()).paragraphs[p].table_before.take() else {
            return;
        };
        table.cells[c].story = std::mem::take(&mut self.story);
        let corner = (table.cells[c].rect.top, table.cells[c].rect.left);
        let count = table.cells.len();
        // The stories the cells' markers bring in go where the cells go, or away with them
        // (assumed): meanwhile the cells carry their old number in the record's spare bytes.
        let mut attached: Vec<Attached> = Vec::new();
        let spare: Vec<[u8; 8]> = table.cells.iter().map(|c| c.format.rest).collect();
        for (i, cell) in table.cells.iter_mut().enumerate() {
            cell.format.rest = (i as u64).to_le_bytes();
            attached.push(self.rest.detach(first, first + marks(&cell.story)));
        }
        let chosen: Vec<usize> = (0..count).filter(|&i| table.cells[i].is_chosen()).collect();
        f(&mut table, &self.metrics);
        // Cells joined with others bring theirs along.
        if let Some((&into, joined)) = chosen.split_first().filter(|_| table.cells.len() < count) {
            let left: Vec<usize> =
                table.cells.iter().map(|c| u64::from_le_bytes(c.format.rest) as usize).collect();
            if left.contains(&into) {
                for &i in joined.iter().filter(|i| !left.contains(i)) {
                    let more = std::mem::take(&mut attached[i]);
                    attached[into].append(more);
                }
            }
        }
        let mut at = first;
        for cell in &mut table.cells {
            let old = u64::from_le_bytes(cell.format.rest) as usize;
            cell.format.rest = spare[old];
            let own = marks(&cell.story);
            if own != Marks::default() {
                self.rest.attach(at, std::mem::take(&mut attached[old]));
                at = at + own;
            }
        }
        let same = table.cells.len() >= count;
        let at = table.cells.iter().position(|cell| match same {
            true => (cell.rect.top, cell.rect.left) == corner,
            false => cell.is_chosen(),
        });
        let c = at.unwrap_or(0);
        if at != Some(0) {
            self.select(Selection::caret(Position::new(0, 0)));
        }
        self.story = std::mem::take(&mut table.cells[c].story);
        slot(&mut self.rest, home.into()).paragraphs[p].table_before = Some(table);
        self.target = Part::Cell(home, p, c);
    }

    /// Insert Table's OK with these choices (the dialog's format 1 to 8, columns and rows),
    /// without the dialog: for a shell that draws its own.
    pub fn insert_table_with(&mut self, format: u8, columns: usize, rows: usize) {
        self.table_dialog = Some(TableDialog {
            format: format.clamp(1, 8),
            text: false,
            columns: columns.to_string(),
            rows: rows.to_string(),
            rows_field: false,
            all: false,
        });
        self.insert_table();
    }

    /// The Format menu's item for tables.
    pub fn table_item(&self) -> TableItem {
        match self.target {
            Part::Cell(..) => TableItem::ToText,
            _ if self.selection.is_empty() && self.pieces().is_none() => TableItem::Insert,
            _ => TableItem::FromText,
        }
    }

    /// Whether the table palette shows: while the insertion point is in a table (T3c).
    pub fn palette_shown(&self) -> bool {
        self.table().is_some()
    }

    /// A tool of the table palette, 1 to 7 (see `palette_click`): Err for what is not
    /// modelled. Alerts come up in `alert`.
    pub fn table_tool(&mut self, tool: i32) -> Result<(), String> {
        if !self.palette_shown() {
            return Ok(());
        }
        self.palette_click(tool)
    }

    /// The colour tool 8's palette shows as the present one: the first chosen cell's.
    pub fn cells_fill(&self) -> Option<Rgb> {
        self.table()?.cells.iter().find(|c| c.is_chosen()).map(|c| c.format.fill)
    }

    /// Tool 8's colour for the chosen cells (see `palette_fill`).
    pub fn fill_cells(&mut self, rgb: crate::format::Rgb) {
        if !self.palette_shown() {
            return;
        }
        self.begin("Set Cell Background");
        self.edit_table(|t, _| {
            for cell in t.cells.iter_mut().filter(|cell| cell.is_chosen()) {
                cell.format.fill = rgb;
            }
        });
        // The one cell's text is selected (T4f filltype), but in today's habits typing goes on.
        if self.chosen_cells() == 1 && self.habits == Habits::WriteNow {
            self.select_cell_text();
        }
        self.finish();
    }

    /// Tool 8's pop-up, the Color palette's swatches 9 pixels apart from 485,265 (T3b): the
    /// colour fills the chosen cells, also in a table just inserted (T3b fill8: A1 clicked; T3e
    /// fill4: four cells dragged across).
    fn palette_fill(&mut self, x: i32, y: i32) -> Result<(), String> {
        let rgb = palette((y - 265).div_euclid(9), (x - 485).div_euclid(9))
            .ok_or_else(|| format!("no swatch at {x},{y}"))?;
        self.fill_cells(rgb);
        Ok(())
    }

    /// Tab and ⇧Tab in a cell: the next cell or the one before, in rows from left to right,
    /// with its text selected (T1 cells, T2 shifttab: "<" typed after ⇧Tab replaced "A1").
    /// Tab in the last cell adds a row and goes to its first cell (T3 tabend); ⇧Tab in the first
    /// does nothing yet.
    fn tab_to_cell(&mut self, back: bool) {
        // From several chosen cells it goes on from the last (T12 tab), back from the first
        // (assumed).
        if self.chosen_cells() > 1 {
            self.leave_chosen(back);
        }
        let Part::Cell(home, p, c) = self.target else { return };
        let count = self.table().map_or(0, |t| t.cells.len());
        if !back && c + 1 == count {
            let last = self.table().map(|t| t.cells[c].rect);
            if last.is_some_and(|last| self.many_rows(last)) {
                self.alert = Some(ROWS_TOO_TALL.to_owned());
                return;
            }
            self.begin("Duplicate Row"); // T17 tabend, typeend, endtwice
            let first = self.edit_table(crate::table::add_last_row).unwrap_or(0);
            self.retarget(Part::Cell(home, p, first));
            self.choose_cell();
            self.select_cell_text();
            // The band of a header or footer grows with its table.
            self.finish();
            return;
        }
        let next = if back { c.checked_sub(1) } else { Some(c + 1).filter(|&n| n < count) };
        let Some(next) = next else { return };
        self.retarget(Part::Cell(home, p, next));
        self.choose_cell();
        self.select_cell_text();
        self.typing = None;
    }

    /// Whether a page has no room for copies of the rows in `span` (T20 rowsup).
    fn many_rows(&self, span: crate::document::CellRect) -> bool {
        let height = self.table().map_or(0.0, |t| t.height()) + f64::from(span.bottom - 1 - span.top);
        height > crate::paginate::PageFrame::of(&self.paper).window()
    }

    /// Selects all the text of the cell being edited, its last mark included (T11 tab).
    fn select_cell_text(&mut self) {
        let end = self.story.end();
        self.select(Selection { anchor: Position::new(0, 0), active: end, goal_x: None });
        self.marked = Some(self.selection);
    }

    /// Where the lines of a part are now.
    fn layout_of(&self, part: Part) -> Arc<Layout> {
        let whole = (!matches!(part, Part::Cell(..))).then(|| self.now(part.home()));
        let story = whole.as_deref().unwrap_or_else(|| self.story_of(part));
        let layout = self.kept_layout(part, story, self.width_of(part), self.numbers_at(part));
        if part == Part::Body && !self.show_markers { self.number_pages(story, layout) } else { layout }
    }

    /// The numbers a story's first paragraph shows. The page is that at the document's start, but for a
    /// cell's text that shows it.
    fn numbers_at(&self, part: Part) -> Numbers {
        let mut numbers = Numbers::of(&self.rest.numbering);
        match (part, part.home()) {
            (Part::Cell(_, p, c), Home::Body) => {
                if self.story_of(part).paragraphs.iter().any(|p| p.has(special::PAGE_NUMBER)) {
                    let before = self.layout_of(Part::Body).before(p).lines;
                    numbers.page += self.pages().page_of(crate::view::Place::TableBefore(before));
                }
                numbers.after(self.story_at(Home::Body).notes_before(p, Some(c)))
            }
            (_, Home::Footnote(i)) => Numbers { note: numbers.note + i, ..numbers },
            _ => numbers,
        }
    }

    /// Moves what stands behind page numbers in the main text by the digits of the page it is on.
    fn number_pages(&self, story: &Story, layout: Arc<Layout>) -> Arc<Layout> {
        if layout.before(story.paragraphs.len()).page_numbers == 0 {
            return layout;
        }
        self.kept_numbered(layout, |layout, notes| {
            let mut numbered = Layout::clone(layout);
            let (date, time) =
                (self.clock().date_text(self.language()), self.clock().time_text(self.language()));
            let metrics = &self.shown(false, &date, &time);
            let doc = self.document();
            let view = PageView::of_layout(&doc.body, layout, &self.paper, notes);
            let mut n = 0;
            for (p, lines) in numbered.paragraphs.iter_mut().enumerate() {
                for l in 0..lines.len() {
                    let page = view.page_of_line(n) + usize::from(self.rest.numbering.first_page);
                    if let Some(line) = crate::print::on_page(&doc, p, &lines[l], page, metrics) {
                        Arc::make_mut(lines)[l] = line;
                    }
                    n += 1;
                }
            }
            numbered
        })
    }

    /// What the text shows in the window: with `page_icons` a page number is an icon whatever Show Markers is.
    fn shown<'a>(&'a self, page_icons: bool, date: &'a str, time: &'a str) -> crate::layout::Shown<'a> {
        crate::layout::Shown { metrics: &self.metrics, markers: self.show_markers, page_icons, date, time }
    }

    /// View ▸ Show Markers or Hide Markers (⌘Y; MK1).
    pub fn toggle_markers(&mut self) {
        self.show_markers = !self.show_markers;
    }

    /// Format ▸ Page Break (⇧⌘B) or Column Break, in the main text: the paragraph is split at
    /// the insertion point as by Return (a selection is replaced), and the new paragraph starts
    /// on a new page or column, the insertion point at its start (MK1: "Alpha" then the break
    /// then "Bravo"; with the insertion point before "bravo." in "Alpha bravo.", "Alpha " stayed
    /// on the first page). A column break in a one-column document also starts a new page.
    pub fn insert_break(&mut self, kind: Break) {
        self.stop_check();
        if self.target != Part::Body {
            return;
        }
        if !self.selection.is_empty() && self.deletes_marker(false) {
            self.alert = Some(self.marker_alert(false));
            self.pending = Some(Pending::Break(kind));
            return;
        }
        self.type_break(kind);
    }

    fn type_break(&mut self, kind: Break) {
        self.end_typing();
        let here = &self.story.paragraphs[self.selection.end().paragraph..];
        let kept = here[0].keep;
        let rest = here.windows(2).take_while(|p| !p[1].starts_block(&p[0])).count();
        self.type_in("\r");
        let p = self.selection.start().paragraph;
        self.story.paragraphs[p].break_before = kind;
        if kept {
            // The rest of a kept run is not kept behind it (MK7 broken, brokenmid, brokentwo, brokenend).
            self.story.allow_to_cross(p..=p + rest);
        }
        self.finish();
        self.name_typed(if kind == Break::Page { "Page Break" } else { "Column Break" }); // US1 npage, ncolumn
        self.typing_open &= self.habits == Habits::WriteNow;
    }

    /// Format ▸ Keep on Same Page (⇧⌘K) or, with `keep` false, Allow to Cross Page (⇧⌘A), in
    /// the main text: every paragraph the selection touches; they are selected afterwards with
    /// their marks, as after choosing a paragraph style (MK1: "#" typed next replaced "Alpha
    /// bravo."; MK2, MK4 joindown, MK5).
    pub fn keep_on_page(&mut self, keep: bool) {
        if self.target != Part::Body {
            return;
        }
        let chosen = self.ruler_paragraphs();
        self.begin(if keep { "Keep on Same Page" } else { "Allow to Cross Page" });
        if keep {
            self.story.keep_on_page(chosen.clone());
        } else {
            self.story.allow_to_cross(chosen.clone());
        }
        self.select_paragraphs(chosen);
        self.finish();
    }

    /// Format ▸ Insert Page # and Insert Soft Hyphen (⌘-): the character typed in (MK1), a step of
    /// its own (US1 nhyphen, npagenum, bhyphen).
    pub fn insert_special(&mut self, c: char) {
        self.insert_text(c.to_string());
    }

    /// What a command of the Format menu types.
    fn insert_text(&mut self, text: String) {
        self.end_typing();
        self.type_text(&text);
        if matches!(self.pending, Some(Pending::Type(_))) {
            self.pending = Some(Pending::Insert(text));
            return;
        }
        self.name_inserted(&text);
    }

    fn name_inserted(&mut self, text: &str) {
        self.name_typed(if text.starts_with(special::SOFT_HYPHEN) { "Soft Hyphen" } else { "Insert" });
        // What is typed after a date or time, which a dialog put in, is another step (US1 jdate), and in
        // today's habits after any command.
        let goes_on = text.starts_with([special::SOFT_HYPHEN, special::PAGE_NUMBER]);
        if !goes_on || self.habits == Habits::Today {
            self.end_typing();
        }
    }

    /// Format ▸ Insert Date/Time…: opens its dialog with the choices made last time (MK1).
    pub fn open_date_time(&mut self) {
        self.date_time_open = true;
    }

    /// OK in the Insert Date/Time… dialog: the date or time as text ("Wed, Dec 23, 2026",
    /// "7:27 AM"), or a marker showing the current one (MK1).
    pub fn insert_date_time(&mut self) {
        self.date_time_open = false;
        let DateTimeChoice { time, marker } = self.date_time;
        let text = match (time, marker) {
            (false, false) => self.clock().date_text(self.language()),
            (true, false) => self.clock().time_text(self.language()),
            (false, true) => special::DATE.to_string(),
            (true, true) => special::TIME.to_string(),
        };
        self.insert_text(text);
    }

    /// A date or time in a form of the shell's, as text: WriteNow has one of each, and so has a marker.
    pub fn insert_dated(&mut self, text: &str) {
        self.date_time_open = false;
        // The narrow space that Unicode has before "PM" is no character of WriteNow's.
        self.insert_text(text.replace('\u{202f}', " "));
    }

    /// A click in the Insert Date/Time… dialog (D1, MK1): the radio buttons Date (y 186), Time
    /// (203), Fixed Text (227) and Updating Marker (244) at x 357 to 420; Cancel and OK.
    fn date_time_click(&mut self, x: i32, y: i32) {
        let row = |at: i32| (at - 7..=at + 7).contains(&y);
        match x {
            357..=420 if row(186) => self.date_time.time = false,
            357..=420 if row(203) => self.date_time.time = true,
            357..=440 if row(227) => self.date_time.marker = false,
            357..=460 if row(244) => self.date_time.marker = true,
            360..=420 if row(278) => self.date_time_open = false,
            435..=495 if row(278) => self.insert_date_time(),
            _ => {}
        }
    }

    /// Makes another of the document's stories the one being edited. The step to undo stays: ⌘Z goes
    /// back to its story (T17, E11).
    fn retarget(&mut self, to: Part) {
        if to == self.target {
            return;
        }
        // An alert still unanswered was about the story left.
        (self.alert, self.pending) = (None, None);
        let current = std::mem::take(&mut self.story);
        *slot(&mut self.rest, self.target) = current;
        // A cell left behind sets its row's height (T1 cellret). Left for the text around it, a
        // table just inserted keeps every cell chosen (T1c: state 1); left for another view, the
        // cells stay as they were (TH1 chosen, tool2).
        let stays = ViewKind::of(self.target) != ViewKind::of(to);
        if let Part::Cell(home, p, _) = self.target {
            let paragraphs = &mut slot(&mut self.rest, home.into()).paragraphs;
            if let Some(t) = paragraphs[p].table_before.as_deref_mut() {
                crate::table::refit(t, &self.metrics, &[]);
                let shown = |c: &&mut crate::document::Cell| c.format.state == crate::table::state::SHOWN;
                for cell in t.cells.iter_mut().filter(|_| !stays).filter(shown) {
                    cell.format.state = crate::table::state::CHOSEN;
                }
            }
        }
        self.story = std::mem::take(slot(&mut self.rest, to));
        self.target = to;
        self.typing = None;
        self.typing_open = false;
        self.ruler = None;
        self.across = None;
    }

    /// The stories the current view shows, in order: in Header/Footer View the headers and
    /// footers that markers bring in, in the order of the markers; in Footnote View the notes.
    fn view_parts(&self) -> Vec<Part> {
        self.view_parts_of(self.view_kind)
    }

    /// The stories a view shows.
    fn view_parts_of(&self, kind: ViewKind) -> Vec<Part> {
        self.homes_of(kind).into_iter().map(Part::from).collect()
    }

    fn homes_of(&self, kind: ViewKind) -> Vec<Home> {
        match kind {
            ViewKind::Document => vec![Home::Body],
            ViewKind::HeaderFooter => {
                let (mut headers, mut footers) = (0, 0);
                let mut homes = Vec::new();
                for c in self.main_now().markers() {
                    if c == special::HEADER {
                        headers += 1;
                        homes.push(Home::Header(headers));
                    } else if c == special::FOOTER {
                        footers += 1;
                        homes.push(Home::Footer(footers));
                    }
                }
                homes
            }
            ViewKind::Footnotes => (0..self.rest.footnotes.len()).map(Home::Footnote).collect(),
        }
    }

    /// The current view's stories and where they lie (`screen::stack`).
    fn stack(&self) -> (Vec<Part>, Stack) {
        let parts = self.view_parts();
        let stories: Vec<(BlockKind, f64)> = parts
            .iter()
            .map(|&part| {
                let kind = match part {
                    Part::Header(_) => BlockKind::Header,
                    Part::Footer(_) => BlockKind::Footer,
                    _ => BlockKind::Note,
                };
                (kind, self.layout_of(part).height())
            })
            .collect();
        let stack = screen::stack(&stories, self.paper.width.as_points());
        (parts, stack)
    }

    /// Behind the marker in the main text that brings in a header, footer or note.
    fn behind_marker(&self, home: Home) -> Option<(Part, Position)> {
        let (marker, mut before) = match home {
            Home::Header(i) => (special::HEADER, i.checked_sub(1)?),
            Home::Footer(i) => (special::FOOTER, i.checked_sub(1)?),
            Home::Footnote(i) => (special::FOOTNOTE, i),
            Home::Body => return None,
        };
        for (part, range) in self.places(Home::Body) {
            for p in range {
                for (at, _) in self.story_of(part).paragraphs[p].text().match_indices(marker) {
                    if before == 0 {
                        return Some((part, Position::new(p, at + marker.len_utf8())));
                    }
                    before -= 1;
                }
            }
        }
        None
    }

    /// View ▸ Document View, Header/Footer View or Footnote View. Document View brings back the main
    /// text where it was scrolled to (V2), with the insertion point behind the marker of the header,
    /// footer or note it was in (TH2 at-back to far-back); in today's habits it is where it was before a header
    /// or footer, which has its marker pages away. Another view opens with the insertion point in
    /// the story of the first marker behind the main text's, or of the last one: at the end of a header
    /// or note, at the start of a footer, wherever it was there before (TH2). Without notes, or
    /// without headers and footers brought in by markers, their view cannot be chosen (V2).
    pub fn show(&mut self, kind: ViewKind) {
        if kind == self.view_kind || self.view_parts_of(kind).is_empty() {
            return;
        }
        if kind == ViewKind::Document {
            (self.alert, self.pending) = (None, None);
            self.view_kind = kind;
            let home = self.target.home();
            let stays = self.habits == Habits::Today && !matches!(home, Home::Footnote(_));
            if let Some((part, at)) = self.behind_marker(home).filter(|_| !stays) {
                (self.main_part, self.main_selection) = (part, Selection::caret(at));
            }
            self.retarget(self.main_part);
            self.select(self.main_selection);
            self.scroll = self.main_scroll;
            return;
        }
        let (part, at) = match self.view_kind {
            ViewKind::Document => (self.target, self.selection.start()),
            _ => (self.main_part, self.main_selection.start()),
        };
        let marks = self.marks_at(part, at);
        let before = if kind == ViewKind::Footnotes { marks.notes } else { marks.headers + marks.footers };
        let homes = self.homes_of(kind);
        self.open_in_view(homes[before.min(homes.len() - 1)]);
    }

    /// A header, footer or note in its view, with the insertion point at its end, in a footer at its start.
    fn open_in_view(&mut self, home: Home) {
        (self.alert, self.pending) = (None, None);
        if self.view_kind == ViewKind::Document {
            self.main_selection = self.selection;
            self.main_part = self.target;
            self.main_scroll = self.scroll;
        }
        self.view_kind = ViewKind::of(home.into());
        self.retarget(home.into());
        self.caret(match home {
            Home::Footer(_) => Position::new(0, 0),
            _ => self.story.end(),
        });
        self.show_from_quarter();
    }

    /// Before a note or a header goes in: only the start of the selection counts, for Undo too (IS1
    /// noteundo, headundo).
    fn leave_selection(&mut self) {
        if !self.selection.is_empty() {
            self.caret(self.selection.start());
        }
    }

    /// Format ▸ Insert New Footnote (⇧⌘N): a reference at the insertion point, or before the selected
    /// text, which stays (IS1 note), raised and in 10 point, and a note that starts with its number,
    /// raised and in 9 point, where typing goes on in 10 point (V3, F3); the window shows the notes.
    pub fn insert_footnote(&mut self) {
        self.stop_check();
        // With several cells chosen it goes in the first, before its text (T12 note).
        if self.chosen_cells() > 1 {
            self.leave_chosen(true);
        }
        // Dimmed in a header, footer or note, in a cell there too (TH1 notein).
        if !self.target.in_main_text() {
            return;
        }
        let at = self.selection.start();
        self.leave_selection();
        let text = self.typing_format();
        let raised = CharFormat { size: 10, vertical: VerticalPosition::Superscript(4), ..text.clone() };
        let format = self.in_note_style(style::FOOTNOTE_REFERENCE, &text).unwrap_or(raised);
        let index = self.marks_to(at).notes;
        self.begin("Insert"); // E11 noteins, noteinsdoc
        let held = self.story.paragraphs[at.paragraph].held_at(at.offset).cloned();
        let after = self.story.insert(at, &special::FOOTNOTE.to_string(), &format);
        // Typing after the reference goes on as before it (E5 undonote: a record there), also between
        // two of them (PA1 notenum-note).
        if let Some(held) = held {
            self.story.paragraphs[at.paragraph].hold(at.offset, &held);
        }
        self.story.paragraphs[after.paragraph].hold(after.offset, &text);
        let (note, typed) = self.new_note(index);
        self.rest.footnotes.insert(index, note);
        self.main_selection = Selection::caret(after);
        self.main_part = self.target;
        self.main_scroll = self.scroll;
        self.view_kind = ViewKind::Footnotes;
        self.retarget(Part::Footnote(index));
        self.select(Selection::caret(Position::new(0, special::FOOTNOTE_NUMBER.len_utf8())));
        self.typing = Some(typed);
        self.show_from_quarter();
        self.end_step();
    }

    /// What a character style of the notes, as it is now, makes of a text (NS1 numsize, refsize).
    fn in_note_style(&self, number: u8, text: &CharFormat) -> Option<CharFormat> {
        let style = self.rest.styles.get(number)?;
        Some(CharFormat { style: text.style, ..style::masked_chars(&style.chars, text, style.char_sets) })
    }

    /// A new note with its number, and the format that is typed in behind it: those of its styles as they are now (V3,
    /// F3, NS1). In today's habits it has the ruler, the font and the size of the note before it, or else of the one
    /// after it.
    fn new_note(&self, index: usize) -> (Story, CharFormat) {
        let mut typed = CharFormat { size: 10, ..CharFormat::default() };
        let mut note = Story::default();
        let own = self.rest.styles.get(style::FOOTNOTE);
        if let Some((s, para)) = own.and_then(|s| Some((s, s.para.as_ref()?))) {
            typed = CharFormat { style: 0, ..s.chars.clone() };
            note.paragraphs[0].format = ParaFormat { style: 0, ..para.clone() };
        }
        let raised = CharFormat { size: 9, vertical: VerticalPosition::Superscript(4), ..typed.clone() };
        let mut number = self.in_note_style(style::FOOTNOTE_NUMBER, &typed).unwrap_or(raised);
        let behind = special::FOOTNOTE_NUMBER.len_utf8();
        let beside = index.checked_sub(1).unwrap_or(index);
        if let Some(beside) = self.rest.footnotes.get(beside).filter(|_| self.habits == Habits::Today) {
            let first = &beside.paragraphs[0];
            note.paragraphs[0].format = first.format.clone();
            let mut text = 0;
            if first.text().starts_with(special::FOOTNOTE_NUMBER) {
                (number, text) = (first.format_at(0).clone(), behind);
            }
            let CharFormat { font, size, .. } = if text < first.text().len() {
                first.format_after(text).clone()
            } else {
                first.format_typed_at(text)
            };
            typed = CharFormat { font, size, ..typed };
        }
        note.paragraphs[0].insert(0, &special::FOOTNOTE_NUMBER.to_string(), &number);
        note.paragraphs[0].hold(behind, &typed);
        (note, typed)
    }

    /// Format ▸ Insert New Header (⇧⌘H) or Insert New Footer (⇧⌘F): a marker at the insertion
    /// point and a header (footer) of four empty centred paragraphs, with the insertion point
    /// in its last (first) paragraph, in Header/Footer View (V2c, V2d).
    pub fn insert_header_footer(&mut self, footer: bool) {
        self.stop_check();
        // Also in a table's cell (T6 header).
        if !self.target.in_main_text() {
            return;
        }
        let marker = if footer { special::FOOTER } else { special::HEADER };
        let at = self.selection.start();
        self.leave_selection();
        let marks = self.marks_to(at);
        let index = if footer { marks.footers } else { marks.headers } + 1;
        let format = self.typing_format();
        self.begin("Insert"); // E11 headins
        let after = self.story.insert(at, &marker.to_string(), &format);
        let own = vec![(self.new_band(footer), Pages::Both)];
        let attached = if footer {
            Attached { footers: own, ..Attached::default() }
        } else {
            Attached { headers: own, ..Attached::default() }
        };
        self.rest.attach(marks, attached);
        self.main_selection = Selection::caret(after);
        self.main_part = self.target;
        self.main_scroll = self.scroll;
        self.view_kind = ViewKind::HeaderFooter;
        self.retarget(if footer { Part::Footer(index) } else { Part::Header(index) });
        let paragraph = if footer { 0 } else { self.story.paragraphs.len() - 1 };
        self.caret(Position::new(paragraph, 0));
        self.show_from_quarter();
        self.end_step();
    }

    /// A new header or footer: four empty paragraphs in its style.
    fn new_band(&self, footer: bool) -> Story {
        let mut story = Story::header_footer();
        let style = self.rest.styles.get(if footer { style::FOOTER } else { style::HEADER });
        if let Some((s, para)) = style.and_then(|s| Some((s, s.para.as_ref()?))) {
            for p in &mut story.paragraphs {
                p.format = ParaFormat { style: 0, ..para.clone() };
                p.change_format_on(0, |_| CharFormat { style: 0, ..s.chars.clone() });
            }
        }
        story
    }

    /// Whether a table lies right before the insertion point, or after it (`forward`).
    fn meets_table(&self, forward: bool) -> bool {
        let at = self.selection.active;
        let paragraphs = &self.story.paragraphs;
        self.selection.is_empty()
            && if forward {
                at.offset == paragraphs[at.paragraph].text().len()
                    && paragraphs.get(at.paragraph + 1).is_some_and(|p| p.table_before.is_some())
            } else {
                at.offset == 0 && paragraphs[at.paragraph].table_before.is_some()
            }
    }

    /// Whether deleting (forward or not) now would delete a header or footer marker or a
    /// footnote reference from the main text.
    fn deletes_marker(&self, forward: bool) -> bool {
        self.marks_deleted(forward) != Marks::default()
    }

    /// Which ones those are.
    fn marks_deleted(&self, forward: bool) -> Marks {
        if !self.target.in_main_text() {
            return Marks::default();
        }
        if let Part::Cell(home, p, _) = self.target
            && self.chosen_cells() > 1
        {
            // The markers in all of them (assumed).
            let story = self.now(home);
            let cells = story.paragraphs[p].table_before.iter().flat_map(|t| &t.cells);
            return cells.filter(|c| c.format.state != 0).map(|c| c.story.marks()).sum();
        }
        let (from, to) = self.delete_range(forward);
        self.marks_to(to) - self.marks_to(from)
    }

    /// What is said before that: WriteNow's words, or in today's habits what goes with the text.
    fn marker_alert(&self, forward: bool) -> String {
        if self.habits == Habits::WriteNow {
            return DELETE_MARKER_ALERT.to_owned();
        }
        match self.marks_deleted(forward) {
            Marks { headers: 0, footers: 0, notes: 1 } => FOOTNOTE_GOES.to_owned(),
            Marks { headers: 0, footers: 0, notes } => {
                format!("This also deletes the {notes} footnotes that belong to this text.")
            }
            Marks { headers: 1, footers: 0, notes: 0 } => HEADER_GOES.to_owned(),
            Marks { headers: 0, footers: 1, notes: 0 } => FOOTER_GOES.to_owned(),
            _ => SEVERAL_GO.to_owned(),
        }
    }

    /// What deleting would take: the selection, or the character before (after) the insertion
    /// point.
    fn delete_range(&self, forward: bool) -> (Position, Position) {
        let (start, end) = (self.selection.start(), self.selection.end());
        if start != end {
            return (start, end);
        }
        let story = &self.story;
        if forward {
            let p = &story.paragraphs[start.paragraph];
            match cluster::end(p.text(), start.offset) {
                end if end > start.offset => (start, Position::new(start.paragraph, end)),
                _ if start.paragraph + 1 < story.paragraphs.len() => {
                    (start, Position::new(start.paragraph + 1, 0))
                }
                _ => (start, start),
            }
        } else if start.offset > 0 {
            let p = &story.paragraphs[start.paragraph];
            (Position::new(start.paragraph, cluster::start(p.text(), start.offset)), start)
        } else if start.paragraph > 0 {
            let prev = start.paragraph - 1;
            (Position::new(prev, story.paragraphs[prev].text().len()), start)
        } else {
            (start, start)
        }
    }

    /// Deletes the headers, footers and notes whose markers deleting would take with it.
    fn drop_marked_stories(&mut self, forward: bool) {
        if !self.target.in_main_text() {
            return;
        }
        let (from, to) = self.delete_range(forward);
        self.rest.detach(self.marks_to(from), self.marks_to(to));
    }

    /// How many markers come before a place in the main text, or in the cell being edited:
    /// which header, footer or note one there would bring in.
    fn marks_to(&self, at: Position) -> Marks {
        self.marks_at(self.target, at)
    }

    /// How many come before a place in the main text or one of its cells.
    fn marks_at(&self, part: Part, at: Position) -> Marks {
        let before = match part {
            Part::Cell(Home::Body, p, c) => self.main_story().marks_before(p, Some(c)),
            _ => Marks::default(),
        };
        let story = self.story_of(part);
        before + story.marks_before(at.paragraph, None) + story.paragraphs[at.paragraph].marks_to(at.offset)
    }

    /// Copies of the headers, footers and notes that the markers between two places of the main
    /// text, or of the cell being edited, bring in.
    fn attached(&self, from: Position, to: Position) -> Attached {
        if !self.target.in_main_text() {
            return Attached::default();
        }
        self.rest.attached(self.marks_to(from), self.marks_to(to))
    }

    /// Whether the selection is one of words, made by a double click.
    fn takes_words(&self) -> bool {
        let start = self.selection.start();
        let first = self.story.paragraphs[start.paragraph].text()[start.offset..].chars().next();
        self.words == Some(self.selection)
            && !self.selection.is_empty()
            && first.is_some_and(|c| c.is_alphanumeric() || c == special::GRAPHIC)
    }

    /// With words cut or deleted (or a chosen picture: G3 delete) goes the space before them, or where there
    /// is none the one after them (E9 cut, cutfirst, cutlast, delete, cutbracket, cutquote, cutslash).
    fn take_space(&mut self) {
        if !self.takes_words() {
            return;
        }
        let (mut start, mut end) = (self.selection.start(), self.selection.end());
        let before = self.story.paragraphs[start.paragraph].text()[..start.offset].chars().next_back();
        if before == Some(' ') {
            start.offset -= 1;
        } else if !before.is_some_and(char::is_whitespace)
            && self.story.paragraphs[end.paragraph].text()[end.offset..].starts_with(' ')
        {
            end.offset += 1;
        }
        self.select(Selection { anchor: start, active: end, goal_x: None });
    }

    /// Delete and ⌦, or ⌥Delete.
    fn delete_by_key(&mut self, forward: bool) {
        let homes = self.homes_of(self.view_kind);
        let more = homes.last() != Some(&self.target.home());
        if self.refuses_pieces() {
        } else if forward && more && self.table().is_none() && self.selection.start() == self.story.end() {
            // Before the next header or note (SA2 delend, headend); Backspace behind one does
            // nothing (backstart, headback).
            self.alert = Some(SEVERAL_STORIES.to_owned());
        } else if self.chosen_cells() > 1 {
            // The chosen cells are emptied, and the first one stays chosen (T5 cellbs).
            self.begin_typing(Typed::deleted(None));
            self.clear_cells();
            self.go_to_first_chosen();
            self.finish();
            self.typing_open = true;
        } else if self.meets_table(forward) {
            // A table is not deleted that way, nor the text around it joined (T5).
        } else if self.deletes_marker(forward) {
            self.alert = Some(self.marker_alert(forward));
            self.pending = Some(Pending::Delete { forward });
        } else {
            let place = self.place_in_window();
            self.delete(forward);
            self.keep_place(place);
        }
    }

    /// Deletes all up to where one of today's movements goes from the insertion point, or the selection if
    /// there is one: a step by itself in today's habits.
    fn delete_to(&mut self, mv: Move) {
        let forward = !mv.back();
        if !self.selection.is_empty() || self.pieces().is_some() || self.chosen_cells() > 1 {
            return self.delete_by_key(forward);
        }
        let from = self.selection.active;
        let to = navigate::move_selection(&self.story, &self.layout(), self.selection, mv, false).active;
        if to == from {
            // At a paragraph's end that goes too.
            if mv == Move::ThisParagraphEnd {
                self.delete_by_key(forward);
            }
            return;
        }
        let range = Selection { anchor: from, active: to, goal_x: None };
        self.select(range);
        if self.deletes_marker(forward) {
            // What the alert is about stays selected.
            return self.delete_by_key(forward);
        }
        self.caret(from);
        let place = self.place_in_window();
        self.begin_typing(Typed::deleted(None));
        self.select(range);
        self.take_out(forward);
        self.keep_place(place);
    }

    /// Deletes (forward or not), as Delete and ⌦ do.
    fn delete(&mut self, forward: bool) {
        let at = self.selection.active;
        let (before, behind) = self.story.paragraphs[at.paragraph].text().split_at(at.offset);
        let next = if forward { behind.chars().next() } else { before.chars().next_back() };
        let gone = self.selection.is_empty().then_some(next.unwrap_or('\r'));
        self.begin_typing(Typed::deleted(gone));
        self.take_out(forward);
    }

    /// What deleting does in a step that has begun.
    fn take_out(&mut self, forward: bool) {
        self.take_space();
        // The table alone, or the mark of the paragraph above it, which stays (assumed).
        if (self.take_table() || self.takes_mark()) && self.selection.is_empty() {
            self.marked = None;
            self.finish();
            self.typing_open = true;
            return;
        }
        self.drop_marked_stories(forward);
        let at = navigate::delete(&mut self.story, self.selection, forward);
        self.caret(at);
        self.finish();
        self.typing_open = true;
    }

    /// Makes rows, header and footer higher where their text does not fit with the room between its paragraphs:
    /// WriteNow, which does not know of it, may have made them as high as the text needs without (UC2 header).
    fn make_room(&mut self) {
        let others =
            self.rest.headers.iter_mut().chain(&mut self.rest.footers).chain(&mut self.rest.footnotes);
        let tables = others.chain([&mut self.story]).flat_map(|story| &mut story.paragraphs);
        for t in tables.filter_map(|p| p.table_before.as_deref_mut()) {
            if t.cells.iter().any(|cell| cell.story.has_rooms()) {
                crate::table::refit(t, &self.metrics, &[]);
            }
        }
        let [header, footer] =
            [&self.rest.headers, &self.rest.footers].map(|s| s.iter().any(Story::has_rooms));
        let before = self.paper;
        self.fit_bands(header, footer);
        self.paper.header = self.paper.header.max(before.header);
        self.paper.footer = self.paper.footer.max(before.footer);
    }

    /// Makes the headers' band, the footers' or both as high as the highest of them, one point more than
    /// its lines (V3: 97 points for six lines of Geneva 12), also lower than before (HB1; ST8 editgrown:
    /// Body Style of 24 points and then of 10 left them at 65 points), unless Page Setup sets their
    /// heights (P17 fixgrow). The one that every document has from the start, which no marker brings
    /// in, counts when there is no other (HB1 headshort, headtwoback), or has text.
    fn fit_bands(&mut self, header: bool, footer: bool) {
        if self.paper.fixed_bands {
            return;
        }
        let needed = |stories: &[Story], part: fn(usize) -> Part| {
            let empty =
                |s: &Story| s.paragraphs.iter().all(|p| p.text().is_empty() && p.table_before.is_none());
            let first = usize::from(stories.len() > 1 && empty(&stories[0]));
            let heights = (first..stories.len()).map(|i| self.layout_of(part(i)).height() + 1.0);
            // A file has 16 bits for it, and long before that a page has no room for more.
            heights.reduce(f64::max).map(|h| Twips::points(i32::from(h.round() as u16)))
        };
        let headers = needed(&self.rest.headers, Part::Header).filter(|_| header);
        let footers = needed(&self.rest.footers, Part::Footer).filter(|_| footer);
        self.paper.header = headers.unwrap_or(self.paper.header);
        self.paper.footer = footers.unwrap_or(self.paper.footer);
        if self.habits == Habits::WriteNow {
            // The rest is cut off (NS1 tallhead, tallboth, tallwide, a4tall, thirteen).
            let quarter = Twips::points((self.paper.height.as_points() / 4.0) as i32);
            self.paper.header = headers.map_or(self.paper.header, |h| h.min(quarter));
            self.paper.footer = footers.map_or(self.paper.footer, |f| f.min(quarter));
        } else if header || footer {
            // More than a page has room for would push the text off the paper. It is cut off instead.
            let room = (crate::paginate::PageFrame::of(&self.paper).for_bands() as i32).max(0);
            let beside = (Twips::points(room) - self.paper.header).max(Twips::points(room / 2));
            self.paper.footer = self.paper.footer.min(beside);
            self.paper.header = self.paper.header.min(Twips::points(room) - self.paper.footer);
        }
    }

    /// The metrics the session lays out with.
    pub fn metrics(&self) -> &Widths<M> {
        &self.metrics
    }

    /// The date and time that Insert Date/Time… uses and updating ones show.
    pub fn clock(&self) -> Clock {
        self.metrics.now.map_or_else(Clock::default, |now| now.0)
    }

    pub fn language(&self) -> crate::words::Language {
        self.language
    }

    /// The shell keeps the clock current, and sets it before anything shows: until then nobody knows how wide a date is.
    /// Whether rows of tables have grown with it.
    pub fn set_clock(&mut self, clock: Clock) -> bool {
        self.show_now(clock, self.language())
    }

    /// Tells which language to speak. Whether rows of tables have grown with that.
    pub fn speak(&mut self, language: crate::words::Language) -> bool {
        self.language = language;
        let clock = self.metrics.now.map(|(clock, _)| clock);
        clock.is_some_and(|clock| self.show_now(clock, language))
    }

    fn show_now(&mut self, clock: Clock, language: crate::words::Language) -> bool {
        let now = Some((clock, language));
        std::mem::replace(&mut self.metrics.now, now) != now && self.fit_dated_tables()
    }

    /// Makes the rows of tables as high as they must be for the updating dates and times in them. WriteNow does so when
    /// it opens a document (T24 open).
    fn fit_dated_tables(&mut self) -> bool {
        let is_dated = |p: &Paragraph| p.has(special::DATE) || p.has(special::TIME);
        let in_cells = |table: &crate::document::Table| {
            table.cells.iter().any(|cell| cell.story.paragraphs.iter().any(is_dated))
        };
        let mut doc = self.document();
        let mut grows = false;
        let others = doc.headers.iter_mut().chain(&mut doc.footers).chain(&mut doc.footnotes);
        for p in std::iter::once(&mut doc.body).chain(others).flat_map(|story| &mut story.paragraphs) {
            let Some(mut table) = p.table_before.as_deref().filter(|table| in_cells(table)).cloned() else {
                continue;
            };
            let height = table.height();
            crate::table::refit(&mut table, &self.metrics, &[]);
            if table.height() != height {
                p.table_before = Some(table.into());
                grows = true;
            }
        }
        if grows {
            self.story = slot(&mut doc, self.target).clone();
            self.rest = doc;
            self.fit_bands(true, true);
        }
        grows
    }

    /// All that the view has (`view.rs`), in the page view's coordinates (`screen.rs`), or in the
    /// Header/Footer and Footnote views from the top of the window's text area; the headers, footers and
    /// notes are those of the pages in the window.
    pub fn view(&self) -> crate::view::View {
        self.view_of(&crate::view::EVERYWHERE)
    }

    /// What a shell draws: what the pages that the window reaches show, or its headers, footers and notes.
    /// The pages themselves are all there. As long as the window shows the same of them, it is the same.
    pub fn window_view(&self) -> crate::view::View {
        #[cfg(debug_assertions)]
        self.check_kept();
        self.view_of(&(self.scroll..self.scroll + self.window_height))
    }

    /// The view with the lines of the pages, or other stories, that reach into a stretch of it.
    fn view_of(&self, visible: &std::ops::Range<f64>) -> crate::view::View {
        let mut view = match self.view_kind {
            ViewKind::Document => self.document_view(visible),
            _ => self.stories_view(visible),
        };
        self.frame_chosen(&mut view);
        self.show_columns(&mut view, visible);
        view
    }

    /// The picture a double click chose, if it is still the selection.
    fn chosen_graphic(&self) -> Option<&Arc<Graphic>> {
        let at = self.selection.start();
        self.framed.filter(|s| *s == self.selection)?;
        self.story.paragraphs.get(at.paragraph)?.graphic_at(at.offset)
    }

    /// Whether a selection that ends at a line's start leaves that line's margin as it is: in today's habits, and
    /// where a frame stands for the highlight, also while the picture itself is out of view.
    fn leaves_margin(&self) -> bool {
        self.habits == Habits::Today || self.chosen_graphic().is_some()
    }

    /// Gives a chosen picture its frame and handles in place of the highlight. During a drag the
    /// frame shows the size it will get, without handles, and the text and the picture stay as
    /// they were; only a picture dragged within its frame moves along (G3 during).
    fn frame_chosen(&self, view: &mut crate::view::View) {
        let Some(graphic) = self.chosen_graphic() else { return };
        let Some(at) = view.highlight.first() else { return };
        let dragged = match self.scaling {
            Some(Scaling { handle, by, .. }) if by != (0, 0) => {
                Some((handle, graphic.dragged(handle, by.0, by.1)))
            }
            _ => None,
        };
        let sized = dragged.as_ref().map_or(&**graphic, |(_, g)| g);
        let (width, height) = (sized.width(), sized.ascent() + sized.descent());
        let near = |a: f64, b: f64| (a - b).abs() < 0.5;
        let frame = view.lines.iter_mut().filter(|l| near(l.top, at.y)).find_map(|l| {
            let piece = l.pieces.iter_mut().find(|p| p.graphic.is_some() && near(p.x, at.x))?;
            let g = piece.graphic.as_mut()?;
            let y = l.top + l.baseline - f64::from(piece.format.vertical.shift()) - g.ascent();
            if let Some((Handle::Inside, moved)) = &dragged {
                *g = Arc::new(moved.clone());
            }
            Some(crate::view::Rect { x: piece.x, y, width, height })
        });
        if let Some(frame) = frame {
            view.highlight.clear();
            view.chosen = Some(match dragged {
                Some(_) => crate::view::Chosen { frame, handles: Vec::new() },
                None => crate::view::Chosen::new(frame),
            });
        }
    }

    /// A press on a chosen picture takes hold of it or of one of its handles; one pixel outside its
    /// frame it is a press in the text (G4 near…). Whether it did.
    fn press_chosen(&mut self, x: f64, y: f64) -> bool {
        if self.chosen_graphic().is_none() {
            return false;
        }
        let view = self.view_of(&(y..y + 1.0));
        let Some(chosen) = view.chosen else { return false };
        let Some(handle) = chosen.handle_at(x, y) else { return false };
        self.scaling = Some(Scaling { handle, from: (x, y), by: (0, 0) });
        true
    }

    /// The end of a drag of a chosen picture's handle, a step of its own for Undo (G3 undo,
    /// names).
    fn finish_scaling(&mut self) {
        let Some(Scaling { handle, by, .. }) = self.scaling.take() else { return };
        let Some(graphic) = self.chosen_graphic().filter(|_| by != (0, 0)) else { return };
        let after = graphic.dragged(handle, by.0, by.1);
        if after == **graphic {
            return;
        }
        let at = self.selection.start();
        self.begin(match handle {
            Handle::Corner => "Scaling",
            Handle::Right | Handle::Bottom => "Cropping",
            Handle::Inside => "Picture Positioning",
        });
        self.story.paragraphs[at.paragraph].set_graphic(at.offset, Arc::new(after));
        self.finish();
    }

    fn document_view(&self, visible: &std::ops::Range<f64>) -> crate::view::View {
        let main = self.main_now();
        let layout = self.layout_of(Part::Body);
        let pages = self.pages();
        let within = &pages.column_in(visible);
        // In a cell the selection is drawn in the cell (below); the main text shows none.
        let in_cell = self.table().is_some();
        let selection = if in_cell { Selection::caret(Position::new(0, 0)) } else { self.selection };
        // Footnote references show their notes' numbers, and the page number field its page's
        // (V2).
        let numbering = self.rest.numbering;
        let first_note = usize::from(numbering.first_note.max(1));
        let (date, time) = (self.clock().date_text(self.language()), self.clock().time_text(self.language()));
        let markers = self.show_markers;
        self.worked(|work| work.looked += layout.paragraphs_in(within).len());
        let mut view = crate::view::view_with(
            (&main, &layout),
            &selection,
            within,
            |_| markers,
            self.show_invisibles,
            |place, note, c| match c {
                crate::document::special::FOOTNOTE if !numbering.auto_notes => Some(String::new()),
                crate::document::special::FOOTNOTE => Some((first_note + note).to_string()),
                crate::document::special::PAGE_NUMBER => {
                    Some((pages.page_of(place) + usize::from(numbering.first_page)).to_string())
                }
                special::DATE => Some(date.clone()),
                special::TIME => Some(time.clone()),
                // Markers show nothing unless Show Markers is on (V2c).
                special::HEADER | special::FOOTER => Some(String::new()),
                _ => None,
            },
            Some((&self.shown(false, &date, &time), Numbers::of(&self.rest.numbering))),
        );
        view.highlight_rooms((&main, &layout), &selection, |r| pages.is_whole(r.y, r.y + r.height));
        if !in_cell && self.leaves_margin() {
            view.leave_margin(&layout, &selection);
        }
        if !in_cell {
            self.show_line_end(&mut view, &layout);
        }
        if !in_cell && self.takes_mark() {
            view.take_mark(&layout, &selection);
        } else if self.tabled == Some(selection) {
            view.leave_mark(&layout, &selection);
        }
        for line in &mut view.lines {
            let (dx, y) = pages.place(line.top);
            line.top = y;
            for piece in &mut line.pieces {
                piece.x += dx;
            }
            for icon in &mut line.icons {
                icon.rect.x += dx;
            }
            line.invisibles.iter_mut().for_each(|sign| sign.shift(dx));
        }
        if in_cell {
            self.cell_selection(&mut view, &main, &layout);
        }
        view.highlight_within(within);
        for rect in view.highlight.iter_mut().chain(view.caret.as_mut()) {
            let (dx, y) = pages.place(rect.y);
            rect.x += dx;
            rect.y = y;
        }
        let shown = crate::layout::Shown {
            metrics: &self.metrics,
            markers: self.show_markers,
            page_icons: false,
            date: &date,
            time: &time,
        };
        // The tables' cells: their fills and lines, placed as the text is.
        let fills = view.fills.iter_mut().map(|(r, _)| r);
        for rect in fills.chain(view.rules.iter_mut()).chain(view.dotted.iter_mut()) {
            let (dx, y) = pages.place(rect.y);
            rect.x += dx;
            rect.y = y;
        }
        let visible = self.scroll..self.scroll + self.window_height;
        let shown = pages.decorations(&self.document(), &shown, self.show_invisibles, visible.clone());
        view.decorations = shown.lines;
        if self.show_invisibles {
            view.guides = pages.guides(
                (&main, &layout),
                (&self.paper, self.rest.numbering.first_page),
                &visible,
                within,
            );
        }
        view.rules.extend(shown.rules);
        shown.tables.iter().for_each(|t| view.draw_cells(t));
        view.pages = pages
            .pages
            .iter()
            .map(|&y| crate::view::Rect {
                x: 0.0,
                y,
                width: self.paper.width.as_points(),
                height: pages.page_height,
            })
            .collect();
        view
    }

    /// The insertion point or highlight in the cell being edited, or on the chosen cells, in the place of
    /// those of the view of `story`, in which its table stands.
    fn cell_selection(&self, view: &mut crate::view::View, story: &Story, layout: &Layout) {
        let Part::Cell(_, p, c) = self.target else { return };
        let table = story.paragraphs[p].table_before.as_deref().expect("a table");
        let (left, top) = (table.left(layout.width), layout.table_top(p, table));
        // Chosen cells other than the one being typed in show inverted inside their lines, 3 pixels in
        // from the cell's edges, and the insertion point does not show (T3c: after Insert Table, a drag
        // across cells, tool 2).
        let chosen = |cell: &crate::document::Cell| {
            matches!(cell.format.state, crate::table::state::CHOSEN | crate::table::state::SHOWN)
        };
        if table.cells.iter().enumerate().any(|(i, cell)| chosen(cell) && i != c) {
            view.caret = None;
            let cells = table.cells.iter().filter(|cell| chosen(cell));
            view.highlight = cells.map(|cell| crate::view::cell_box(cell, left, top)).collect();
            return;
        }
        let cell = &table.cells[c];
        let (x, y) = cell_corner(table, c, layout, p);
        let text = self.layout_of(self.target);
        let mut inner = crate::view::view(&cell.story, &text, &self.selection);
        inner.highlight_rooms((&cell.story, &text), &self.selection, |_| true);
        if self.leaves_margin() {
            inner.leave_margin(&text, &self.selection);
        }
        if self.takes_mark() {
            inner.take_mark(&text, &self.selection);
        }
        self.show_line_end(&mut inner, &text);
        let moved = |r: crate::view::Rect| crate::view::Rect { x: r.x + x, y: r.y + y, ..r };
        view.caret = inner.caret.map(moved);
        view.highlight = inner.highlight.into_iter().map(moved).collect();
    }

    /// Puts the insertion point at its line's end, if it is there (`line_end`).
    fn show_line_end(&self, view: &mut crate::view::View, layout: &Layout) {
        if let Some(caret) = view.caret.as_mut().filter(|_| self.at_line_end()) {
            let at = self.selection.active;
            *caret = crate::view::caret_on(layout, at, self.line_shown(at));
        }
    }

    /// The layout of the story being edited.
    pub fn layout(&self) -> Arc<Layout> {
        self.layout_of(self.target)
    }

    /// Selects in the story being edited only.
    pub(crate) fn select(&mut self, selection: Selection) {
        self.selection = selection;
        self.line_end = None;
        self.found = None;
        self.across = None;
        self.spelling.before = None;
    }

    /// Whether the moving end of the selection shows at the end of a line where the next one begins (`line_end`).
    fn at_line_end(&self) -> bool {
        let at = self.selection.active;
        self.line_end == Some(self.selection) && {
            let layout = self.layout();
            let line = layout.line_of(at).checked_sub(1);
            line.and_then(|line| layout.unspaced_end(&self.story, at.paragraph, line)) == Some(at)
        }
    }

    /// From there a key goes on as from within that line, across from its end; what it selects begins there.
    fn take_from_line_end(&mut self, mv: Move, shift: bool) {
        use Move::*;
        if !matches!(
            mv,
            LineStart | LineEnd | Up | Down | WordUp | WordDown | Top | Bottom | PageUp | PageDown
        ) || !self.at_line_end()
        {
            return;
        }
        let (layout, was) = (self.layout(), self.selection);
        let edges = &layout.paragraphs[was.active.paragraph][self.line_shown(was.active)].edges;
        let active = Position::new(was.active.paragraph, edges.get(edges.len() - 2).0);
        let anchor = if was.is_empty() && !shift { active } else { was.anchor };
        self.selection = Selection { anchor, active, goal_x: Some(edges.get(edges.len() - 1).1) };
        if self.keyed == Some(was) {
            self.keyed = Some(self.selection);
        }
    }

    pub(crate) fn caret(&mut self, at: Position) {
        self.select(Selection::caret(at));
        self.typing = None;
    }

    /// The Merge Helper's Insert Command and Insert Fieldname: a text in the place of the
    /// selection, with the insertion point behind it (MG4 selected, within). Undo calls it
    /// "Replace" (undo).
    pub fn insert_merge_text(&mut self, text: &str) {
        self.stop_check();
        self.replace_selection(text);
        self.caret(self.selection.end());
        self.end_step();
    }

    /// The name in the letter's DATA command: the Merge Helper asks for no document then (MG4
    /// named).
    pub fn data_command(&self) -> Option<String> {
        crate::merge::data_command(self.main_story()).map(|(_, _, name)| name)
    }

    /// The Merge Helper's data document: the command that names it goes in the place of the one
    /// the letter has (MG4 dataagain), or to the start of the main text (fields). Without a
    /// name, for Cancel, the insertion point goes to the start all the same (cancel).
    pub fn insert_data_command(&mut self, name: Option<&str>) {
        self.show(ViewKind::Document);
        self.retarget(Part::Body);
        self.caret(Position::new(0, 0));
        let Some(name) = name else { return };
        if let Some((start, end, _)) = crate::merge::data_command(&self.story) {
            self.select(Selection { anchor: start, active: end, goal_x: None });
        }
        self.insert_merge_text(&format!("«DATA {name}»"));
    }

    /// Types text over the selection. Straight quotes become curly ones, as WriteNow's Smart
    /// Quotes (on in a new document) makes them. While Tab is held, the text gives tabs their leaders.
    pub fn type_text(&mut self, text: &str) {
        if self.types_in_text() {
            self.stop_check();
        }
        if !self.find.front && self.refuses_pieces() {
            return;
        }
        let text = &compose(text);
        if self.tab_held { self.type_leaders(text) } else { self.type_usual(text) }
    }

    fn type_usual(&mut self, text: &str) {
        if self.find.front {
            self.find_field().push_str(text);
            return;
        }
        if let Some((field, all)) = &mut self.page_dialog {
            if std::mem::take(all) {
                field.clear();
            }
            field.push_str(text);
            return;
        }
        if let Some(d) = &mut self.table_dialog {
            let field = if d.rows_field { &mut d.rows } else { &mut d.columns };
            if d.all {
                field.clear();
                d.all = false;
            }
            field.push_str(text);
            return;
        }
        if let Some(d) = &mut self.style_dialog {
            // The name of a style of WriteNow's own is fixed (ES1).
            if !d.fixed_name() {
                if d.all {
                    d.name.clear();
                    d.all = false;
                }
                // The file has a byte for its length, and a name no page number or date in it.
                let mut room = 255usize.saturating_sub(d.name.chars().count());
                let text = text.replace(special::is_private, "");
                for c in clusters(&text) {
                    let Some(left) = room.checked_sub(c.text().chars().count()) else { break };
                    d.name.push_str(c.text());
                    room = left;
                }
            }
            return;
        }
        if self.alert.is_some() {
            return;
        }
        // Typing over a marker or a footnote reference asks first, as deleting it does, Return
        // too; OK types the character (E5 typeover, retover). Cut does not ask (E5 cut).
        if let Some(c) = clusters(text).next()
            && !self.selection.is_empty()
            && self.deletes_marker(false)
        {
            self.alert = Some(self.marker_alert(false));
            // WriteNow has the keys after the first one for the alert. In today's habits a text may come at once,
            // dictated or from an input method.
            let typed = if self.habits == Habits::Today { text } else { c.text() };
            self.pending = Some(Pending::Type(typed.to_owned()));
            return;
        }
        let place = self.place_in_window();
        self.insert_typed(text);
        self.keep_place(place);
    }

    fn insert_typed(&mut self, text: &str) {
        self.type_in(text);
        self.end_step();
    }

    /// Types a text in a step that does not end with it.
    fn type_in(&mut self, text: &str) {
        self.begin_typing(Typed::text(text));
        self.put_typed(text);
    }

    fn put_typed(&mut self, text: &str) {
        self.choose_place();
        text.chars().for_each(|c| self.put(c, None));
        self.fit_all();
        self.typing_open = true;
    }

    /// No dialog, alert or Find has what is typed.
    fn types_in_text(&self) -> bool {
        !self.find.front
            && self.alert.is_none()
            && self.page_dialog.is_none()
            && self.table_dialog.is_none()
            && self.style_dialog.is_none()
    }

    /// Types text while the Tab key is still held (LD1): right after a tab its first character
    /// becomes that tab's leader, which fills its room, and each further one that of a tab more
    /// (three, word). Anywhere else, as after Tab went to the next cell, it is typed as usual
    /// (cell, left).
    fn type_leaders(&mut self, text: &str) {
        for typed in clusters(text) {
            let c = typed.head;
            let at = self.selection.active;
            let line = self.story.paragraphs.get(at.paragraph).map_or("", |p| p.text());
            let after_tab = self.selection.is_empty() && line[..at.offset].ends_with('\t');
            // A leader is one code point: an emoji of several is typed.
            if !self.types_in_text() || !after_tab || c == '\t' || typed.is_several() {
                self.type_usual(typed.text());
                continue;
            }
            let place = self.place_in_window();
            self.begin_typing(Typed::text(typed.text()));
            let (tab, format) = (at.offset - 1, self.typing_format());
            // A space becomes a non-breaking one (space).
            let leader = if c == ' ' { '\u{a0}' } else { c };
            let paragraph = &mut self.story.paragraphs[at.paragraph];
            let end = if paragraph.leader_at(tab).is_none() {
                let own = paragraph.format_after(tab).clone();
                paragraph.delete(tab..at.offset);
                paragraph.insert_leader(tab, leader, &own);
                at.offset
            } else {
                paragraph.insert_leader(at.offset, leader, &format);
                at.offset + 1
            };
            self.select(Selection::caret(Position::new(at.paragraph, end)));
            self.typing = Some(format);
            self.finish();
            self.typing_open = true;
            self.keep_place(place);
        }
    }

    /// In a table: what is typed or inserted goes into one cell.
    fn choose_place(&mut self) {
        if matches!(self.target, Part::Cell(..)) {
            // With several cells chosen it goes in the first, and all are emptied (T5 celltype).
            if self.chosen_cells() > 1 {
                self.clear_cells();
                self.go_to_first_chosen();
            }
            self.choose_cell();
        }
    }

    /// Puts a character, or a picture for `special::GRAPHIC`, in the place of the selection.
    fn put(&mut self, c: char, graphic: Option<Arc<Graphic>>) {
        // Over a selection, the text takes the format of the first selected character (E1).
        let typing = self.typing_format_for_selection();
        let mut format = typing.clone();
        if graphic.is_some() {
            // A picture stands on the line though Superscript was chosen (L8 picture), and has the
            // size chosen (H2 size24).
            format.vertical = VerticalPosition::Normal;
        }
        self.take_table();
        let mut at = self.selection.start();
        // Over the text from a paragraph's start to the story's end, the first paragraph's ruler
        // stays too (PA1 over-tail, intable-head; with Delete the last one's does: gone-tail).
        let to_end = self.story.end();
        let ruler = (at.offset == 0 && self.selection.end() == to_end)
            .then(|| self.story.paragraphs[at.paragraph].format.clone());
        self.delete_selected();
        if let Some(ruler) = ruler {
            self.story.paragraphs[at.paragraph].format = ruler;
        }
        let before = self.story.paragraphs[at.paragraph].text()[..at.offset].chars().next_back();
        // An accent typed by itself goes on the letter before it.
        let joined = cluster::joined(before, c);
        if let (Some(before), Some(_)) = (before, joined) {
            let paragraph = &mut self.story.paragraphs[at.paragraph];
            let letter = at.offset - before.len_utf8()..at.offset;
            format = paragraph.format_after(letter.start).clone();
            at.offset = letter.start;
            paragraph.delete(letter);
        }
        if self.habits == Habits::Today && !self.straight_quotes && joined.is_none() {
            self.mend_apostrophe(at, c);
        }
        let c = joined.unwrap_or(if self.straight_quotes { c } else { smart_quote(before, c) });
        at = match graphic {
            Some(g) => self.story.insert_graphic(at, g, &format),
            None => self.story.insert(at, c.encode_utf8(&mut [0; 4]), &format),
        };
        self.select(Selection::caret(at));
        self.typing = Some(typing);
        if c == '\r' {
            self.next_paragraph_style(at.paragraph);
        }
    }

    /// The mark before a letter that stands alone is an apostrophe: ’s morgens, ’t is, hij heeft ’m. So is the one
    /// before a year's last two digits: de jaren ’50. That shows when `next` comes behind them, which is no letter or
    /// digit then and no mark that closes.
    fn mend_apostrophe(&mut self, at: Position, next: char) {
        let paragraph = &mut self.story.paragraphs[at.paragraph];
        let text = &paragraph.text()[..at.offset];
        let Some((start, sign)) = text.char_indices().rev().take(3).find(|&(_, c)| c == '‘') else {
            return;
        };
        let mark = start..start + sign.len_utf8();
        let word = &text[mark.end..];
        let is_year = word.len() == 2 && word.bytes().all(|c| c.is_ascii_digit());
        let alone = is_year || matches!(word, "k" | "m" | "n" | "r" | "s" | "t");
        if !alone || next.is_alphanumeric() || matches!(next, '\'' | '"') {
            return;
        }
        let format = paragraph.format_after(mark.start).clone();
        // Both marks have as many bytes: nothing behind them moves.
        paragraph.delete(mark.clone());
        self.story.insert(Position::new(at.paragraph, mark.start), "’", &format);
    }

    /// File ▸ Insert Document/Graphic… with a picture: it takes the selection's place, and its
    /// paragraph is kept on one page (G1).
    pub fn insert_graphic(&mut self, graphic: Graphic) {
        self.stop_check();
        if self.refuses_pieces() {
            return;
        }
        self.begin("Insert");
        self.choose_place();
        self.put(special::GRAPHIC, Some(Arc::new(graphic)));
        if matches!(self.target, Part::Cell(..)) && self.habits == Habits::WriteNow {
            // The cell is left chosen, and what is typed next replaces its text (G2 cell). In today's habits it
            // goes behind the picture, as elsewhere.
            let end = self.story.end();
            self.select(Selection { anchor: Position::new(0, 0), active: end, goal_x: None });
        }
        if self.target == Part::Body {
            // A run of its own (P21 two), unless its paragraph is in one (MK7 picture).
            let p = self.selection.active.paragraph;
            self.story.keep_on_page(p..=p);
        }
        self.finish();
    }

    /// The same with an image's pixels (`Graphic::from_rgba`), to show at `points` across and down, or smaller where a
    /// page has no room for that, as what is beyond it would be on no paper: a picture of a telephone's screen is
    /// higher than a page when it is as wide as the text. Returns whether the numbers fit each other.
    pub fn insert_image(&mut self, width: usize, height: usize, rgba: &[u8], points: (u16, u16)) -> bool {
        let graphic = Graphic::from_rgba(width, height, rgba, self.with_room(points));
        let made = graphic.is_some();
        graphic.into_iter().for_each(|g| self.insert_graphic(g));
        made
    }

    /// These points across and down, or as many as a page's text has room for at the insertion point.
    fn with_room(&self, (across, down): (u16, u16)) -> (u16, u16) {
        let margins = &self.story.paragraphs[self.selection.start().paragraph].format;
        let left = margins.left_margin.max(margins.first_line);
        let wide = (self.paper.column_width() - left).as_points();
        // It stands on the line, which has letters below that too: a new document's line for those.
        let high = crate::paginate::PageFrame::of(&self.paper).window() - 16.0;
        let (across, down) = (f64::from(across), f64::from(down));
        let part = (wide.max(1.0) / across).min(high / down).min(1.0);
        ((across * part).round().max(1.0) as u16, (down * part).round().max(1.0) as u16)
    }

    /// File ▸ Insert Document/Graphic… with a document (I1): its text takes the selection's place.
    ///
    /// The first paragraph's text goes on in the paragraph it is put in, the last one's is
    /// followed by the rest of that paragraph, which gets the last one's style and ruler; at the
    /// start of a paragraph the first keeps its own too, unless it is the only one. Text follows
    /// the style it comes in, or this document's style of the same name, and keeps what was
    /// changed by hand; other styles are added. Notes, headers and footers that markers bring in
    /// come along; Page Setup and the first header and footer do not.
    pub fn insert_document(&mut self, mut source: Document) {
        self.stop_check();
        if !self.target.in_main_text() && source.body.marks() != Marks::default() {
            self.alert = Some(MARKERS_ONLY_IN_TEXT.to_owned()); // I1 notesnote, noteshead
            return;
        }
        if self.refuses_pieces() {
            return;
        }
        self.begin_styles("Insert");
        self.choose_place();
        let in_cell = matches!(self.target, Part::Cell(..));
        let in_body = self.target == Part::Body;
        let from = std::mem::take(&mut source.styles);
        let numbers = self.adopt_styles(&from);
        let number = |n: u8| numbers[usize::from(n)];
        if source.body.paragraphs.is_empty() {
            source.body = Story::default();
        }
        let last = source.body.paragraphs.len() - 1;
        let marks = source.body.marks_before(last, None)
            + source.body.paragraphs[last].marks_to(source.body.paragraphs[last].text().len());
        let mut attached = source.attached(Marks::default(), marks);
        let sheet = self.rest.styles.clone();
        adopt_attached(&mut attached, (&from, &sheet), &number, &self.metrics);
        let mut body = source.body;
        if in_cell {
            body.tables_to_text();
        }
        if !in_body {
            for p in &mut body.paragraphs {
                (p.break_before, p.keep, p.keep_anew) = (Break::None, false, false);
            }
        }
        if !self.target.in_main_text() {
            body.paragraphs.iter_mut().for_each(Paragraph::remove_markers);
        }
        adopt_story(
            &mut body,
            (&from, style::BODY),
            (&sheet, if in_cell { 0 } else { self.own_style() }),
            &number,
        );
        fit_tables(&mut body, &self.metrics);

        self.take_table();
        let at = self.selection.start();
        self.delete_selected();
        if self.target.in_main_text() {
            self.rest.attach(self.marks_to(at), attached);
        }
        // A file's blocks (spec/file-format.md) decide what Keep on Same Page holds for: the text
        // around goes on in the first and the last one of the source (I1 keptin, breakskept,
        // breaks). The paragraphs after this one do only if its ruler and characters where the
        // two meet are the source's (breaksright, breakstimes, breaksbold, breaksallbold; what
        // comes further on does not matter: breaksthird).
        let paragraphs = &mut self.story.paragraphs;
        let (keep, here) = (paragraphs[at.paragraph].keep, paragraphs[at.paragraph].format.clone());
        let starts =
            |ps: &[Paragraph]| (1..ps.len()).filter(|&i| ps[i].starts_block(&ps[i - 1])).collect::<Vec<_>>();
        let block_end = at.paragraph
            + 1
            + (at.paragraph + 1..paragraphs.len())
                .take_while(|&i| !paragraphs[i].starts_block(&paragraphs[i - 1]))
                .count();
        let inner = starts(&body.paragraphs);
        let mut parts = body.paragraphs;
        for p in &mut parts[..inner.first().copied().unwrap_or(last + 1).min(last + 1)] {
            (p.keep, p.keep_anew) = (keep, false);
        }
        if in_body
            && let Some(&start) = inner.last()
            && parts[last].format == here
            && parts[last].format_at(parts[last].text().len())
                == paragraphs[at.paragraph].format_after(at.offset)
        {
            let keep = parts[start].keep;
            for p in &mut paragraphs[at.paragraph + 1..block_end] {
                p.keep = keep;
            }
        }
        let end = self.put_in(at, parts.into_vec(), matches!(self.target, Part::Cell(..)));
        self.caret(end);
        self.finish();
    }

    /// Puts paragraphs in at `at`, for Paste and Insert Document/Graphic…; returns the place after
    /// them. The first one goes on in the paragraph there, with its style and ruler, unless there
    /// are more and it comes at that paragraph's start; the others keep their own, and the text
    /// after `at` goes on in the last one. If that is empty, as after a paragraph's mark, the text
    /// after `at` keeps its own, or, at the end of the story with none, those of the one before
    /// (E10, I1). With `one_ruler`, as for a cell's text that comes from elsewhere, all get the ruler there.
    fn put_in(&mut self, at: Position, mut parts: Vec<Paragraph>, one_ruler: bool) -> Position {
        let own = self.own_style();
        let sheet = &self.rest.styles;
        let fit = |p: &mut Paragraph, to: &ParaFormat| fit(p, to, sheet, own);
        // The main text's last paragraph has no mark; a cell's has one (T21 celltab).
        let in_cell = matches!(self.target, Part::Cell(..));
        let story_ends = at.paragraph + 1 == self.story.paragraphs.len() && !in_cell;
        let paragraphs = &mut self.story.paragraphs;
        let here = paragraphs[at.paragraph].format.clone();
        let count = parts.len();
        let after_number =
            paragraphs[at.paragraph].text()[..at.offset].chars().eq([special::FOOTNOTE_NUMBER]);
        parts[..count - 1].iter_mut().for_each(Paragraph::end_with_mark);
        if one_ruler {
            parts.iter_mut().for_each(|p| fit(p, &here));
        } else if count > 1 && after_number {
            // At a note's start the first of several keeps its characters, but not its ruler (PA1
            // rulers-note, usual-note).
            parts[0].format = here.clone();
        } else if count == 1 || at.offset > 0 {
            fit(&mut parts[0], &here);
        }
        let mut tail = paragraphs[at.paragraph].split_off(at.offset);
        let first = parts.remove(0);
        let head = &mut paragraphs[at.paragraph];
        head.format = first.format.clone();
        if head.text().is_empty() && first.text().is_empty() {
            head.set_empty_format(first.format_at(0));
        }
        head.join(first);
        let mut before = head.format.clone();
        if let [.., p, _] = &parts[..] {
            before = p.format.clone();
        }
        let end = match parts.last_mut() {
            None => {
                let end = Position::new(at.paragraph, head.text().len());
                head.join(tail);
                end
            }
            Some(last) => {
                head.end_with_mark();
                let end = Position::new(at.paragraph + count - 1, last.text().len());
                if !last.text().is_empty() || last.table_before.is_some() {
                    fit(&mut tail, &last.format.clone());
                } else if story_ends && tail.text().is_empty() {
                    fit(&mut tail, &before);
                    last.format = before;
                } else {
                    last.format = tail.format.clone();
                }
                last.join(tail);
                end
            }
        };
        paragraphs.splice(at.paragraph + 1..at.paragraph + 1, parts);
        end
    }

    /// The numbers another document's styles have here, by theirs: this document's style of the
    /// same name, whose definition stays (I1 clash, clashchars, editbody), or a new one.
    fn adopt_styles(&mut self, source: &StyleSheet) -> Vec<u8> {
        let mut numbers = vec![0; 256];
        let here = &self.rest.styles;
        let same = |s: &Style| {
            here.numbers().find(|&n| here.get(n).is_some_and(|h| h.name == s.name && h.kind == s.kind))
        };
        let mut added = Vec::new();
        for n in source.numbers() {
            match source.get(n).map(|s| (s, same(s))) {
                Some((_, Some(number))) => numbers[usize::from(n)] = number,
                Some((s, None)) => {
                    // Its key may be that of a style here, which keeps it (ST13 pastekey).
                    let is_taken = here.numbers().any(|n| here.get(n).is_some_and(|h| h.key == s.key));
                    added.push((n, Style { key: if is_taken { 0 } else { s.key }, ..s.clone() }));
                }
                None => {}
            }
        }
        for (n, s) in &added {
            numbers[usize::from(*n)] = self.rest.styles.add(s.clone()).unwrap_or(0);
        }
        for (n, _) in &added {
            if let Some(s) = self.rest.styles.get_mut(numbers[usize::from(*n)]) {
                (s.based_on, s.next) = (numbers[usize::from(s.based_on)], numbers[usize::from(s.next)]);
            }
        }
        numbers
    }

    /// Format ▸ Insert Horizontal Line…: opens its dialog with the choices made last time.
    pub fn open_horizontal_line(&mut self) {
        self.line_open = true;
    }

    /// A click in the Insert Horizontal Line… dialog on the lab's screen: Cancel or OK (H1).
    fn line_click(&mut self, x: i32, y: i32) {
        match x {
            375..=435 if (284..=304).contains(&y) => self.line_open = false,
            450..=510 if (284..=304).contains(&y) => self.insert_horizontal_line(),
            _ => {}
        }
    }

    /// A choice in the dialog's Line pop-up (at y 207) or its Fill pop-up (234): each opens with
    /// the current item under the mouse, the items 16 pixels apart (H2).
    fn line_pick(&mut self, from: i32, to: i32) {
        let items = (to - from + 8).div_euclid(16);
        let moved = |now: u8, count: u8| (i32::from(now) + items).clamp(0, i32::from(count) - 1) as u8;
        if from < 220 {
            self.line.line = moved(self.line.line, HorizontalLine::LINES);
        } else {
            self.line.fill = moved(self.line.fill, HorizontalLine::FILLS);
        }
    }

    /// OK in the Insert Horizontal Line… dialog: a line from margin to margin in a paragraph of
    /// its own, after a Return, also in an empty paragraph, and with one after it (H1, H2).
    pub fn insert_horizontal_line(&mut self) {
        self.stop_check();
        self.line_open = false;
        if self.refuses_pieces() {
            return;
        }
        let line = self.line;
        self.begin("Insert");
        self.choose_place();
        self.put('\r', None);
        let format = &self.story.paragraphs[self.selection.active.paragraph].format;
        // In a table's cell the line is 5 points longer than the text is wide (H2 cell; the cell was
        // 234 points wide and the line 225).
        let frame = crate::layout::Frame::new(format, self.ruler_width(self.target));
        let width = (frame.right - frame.first).clamp(1.0, 2000.0) as u16;
        self.put(special::GRAPHIC, Some(Arc::new(line.graphic(width))));
        self.put('\r', None);
        self.finish();
    }

    /// After Return at the end of a paragraph whose style names another for the next
    /// paragraph ("Next paragraph use"), the new paragraph `p` takes that style: its ruler, and
    /// its characters for what is typed (ST4 nextuse: after a paragraph in a style of 18 points
    /// with Header Style next, "Bravo" was centred Geneva 12 in Header Style). What was changed by hand
    /// goes on in it, as when a style is edited (ST13 nexthand: bold and right-aligned).
    fn next_paragraph_style(&mut self, p: usize) {
        if p == 0 || !self.story.paragraphs[p].text().is_empty() {
            return;
        }
        let own = self.own_style();
        let before = match self.story.paragraphs[p - 1].format.style {
            0 => own,
            n => n,
        };
        let sheet = &self.rest.styles;
        let next = sheet.get(before).map_or(0, |s| s.next);
        let Some((was, now)) = sheet.get(before).zip(sheet.get(next)).filter(|_| next != before) else {
            return;
        };
        let (Some(was_para), Some(now_para)) = (&was.para, &now.para) else { return };
        let width = self.ruler_width(self.target);
        let follow = |f: &CharFormat| match f.style {
            0 => follow_chars(f, &was.chars, &now.chars),
            _ => CharFormat { style: 0, ..now.chars.clone() },
        };
        let chars = follow(&self.typing_format());
        let paragraph = &mut self.story.paragraphs[p];
        paragraph.format = crate::ruler::fitted(&follow_para(&paragraph.format, was_para, now_para), width);
        // The paragraphs of cells name their style, also Table Style (ST13 nextcell).
        let in_cell = matches!(self.target, Part::Cell(..));
        paragraph.format.style = if next == own && !in_cell { 0 } else { next };
        // Its mark too, where another paragraph follows (ST13 nextbetween).
        let mark = paragraph.mark.as_ref().map(follow);
        paragraph.mark = mark;
        paragraph.forget_held();
        paragraph.set_empty_format(&chars);
        self.typing = Some(chars);
    }

    /// The format typed text gets: the one chosen at the insertion point, or the format before
    /// it, skipping footnote references (V4: text typed right after a reference took the
    /// format of the text before it, in four variants).
    fn typing_format(&self) -> CharFormat {
        if let Some(f) = &self.typing {
            return f.clone();
        }
        let at = self.selection.start();
        self.story.paragraphs[at.paragraph].format_typed_at(at.offset)
    }

    /// One key as xdotool names it, with modifiers: `alt` is ⌘, `super` is ⌥. Returns an
    /// error for keys the model does not know yet.
    pub fn key(&mut self, key: &str) -> Result<(), String> {
        let mut parts: Vec<&str> = key.split('+').collect();
        let name = parts.pop().unwrap_or("");
        let has = |m: &str| parts.contains(&m);
        let (shift, command, option) = (has("shift"), has("alt"), has("super"));
        if self.alert.is_some() {
            // Return is the alert's OK, ⌘. its Cancel; other keys are not modelled while it is
            // up.
            match key {
                "Return" => {
                    self.alert = None;
                    match self.pending.take() {
                        Some(Pending::Delete { forward }) => self.delete(forward),
                        Some(Pending::Type(c)) => self.insert_typed(&c),
                        Some(Pending::Insert(text)) => {
                            self.insert_typed(&text);
                            self.name_inserted(&text);
                        }
                        Some(Pending::Break(kind)) => self.type_break(kind),
                        Some(Pending::DeleteTable(p, name)) => self.delete_table(p, name),
                        None => {}
                    }
                }
                "alt+period" => {
                    self.alert = None;
                    self.pending = None;
                }
                _ => return Err(format!("key {key} over an alert")),
            }
            return Ok(());
        }
        if self.style_dialog.is_some() {
            return self.style_dialog_key(key);
        }
        if self.table_dialog.is_some() {
            return self.table_dialog_key(key);
        }
        if self.borders_dialog.is_some() {
            match key {
                "Return" | "KP_Enter" => self.borders_click(468, 322),
                "alt+period" | "Escape" => self.borders_dialog = None,
                _ => return Err(format!("key {key} in the Borders dialog")),
            }
            return Ok(());
        }
        if matches!(self.target, Part::Cell(..)) && matches!(key, "Tab" | "shift+Tab") {
            self.tab_to_cell(key == "shift+Tab");
            self.show_line();
            return Ok(());
        }
        // Only there does it repeat while it is held (LD1 holdtab, cellhold).
        if self.tab_held && name == "Tab" {
            return Ok(());
        }
        if key == "alt+shift+t" {
            self.open_table_dialog();
            return Ok(());
        }
        if self.style_list.is_some() {
            // Edit… is the default button.
            match key {
                "Return" | "KP_Enter" => self.edit_listed_style(),
                "alt+period" | "Escape" => self.style_list = None,
                _ => return Err(format!("key {key} in the Edit/Delete Style dialog")),
            }
            return Ok(());
        }
        if self.line_open {
            match key {
                "Return" | "KP_Enter" => self.insert_horizontal_line(),
                "alt+period" | "Escape" => self.line_open = false,
                _ => return Err(format!("key {key} in the Insert Horizontal Line dialog")),
            }
            return Ok(());
        }
        if self.date_time_open {
            match key {
                "Return" | "KP_Enter" => self.insert_date_time(),
                "alt+period" | "Escape" => self.date_time_open = false,
                _ => return Err(format!("key {key} in the Insert Date/Time dialog")),
            }
            return Ok(());
        }
        if let Some((field, _)) = &self.page_dialog {
            match key {
                "Return" => {
                    let page = field.parse().unwrap_or(1);
                    self.page_dialog = None;
                    self.go_to_page(page);
                }
                "alt+period" | "Escape" => self.page_dialog = None,
                _ => return Err(format!("key {key} in the Go to Page dialog")),
            }
            return Ok(());
        }
        if matches!(key, "alt+shift+g" | "shift+alt+g") && self.view_kind == ViewKind::Document {
            self.page_dialog = Some((self.next_page().to_string(), true));
            return Ok(());
        }
        if self.change_case_dialog {
            if key != "Return" {
                return Err(format!("key {key} in the Change Case dialog"));
            }
            self.change_case_dialog = false;
            self.change_case(Case::Upper);
            return Ok(());
        }
        if key == "shift+alt+w" {
            self.change_case_dialog = true;
            return Ok(());
        }
        if key == "alt+f" {
            // With the window in front it is Find Next (S3 findnext).
            if self.find.front {
                self.find_next();
            }
            self.find.front = true;
            return Ok(());
        }
        if key == "alt+e" {
            self.open_spelling();
            return Ok(());
        }
        if self.find.front {
            match key {
                // The fields are edited at their end, where the harness clicks.
                "BackSpace" => {
                    let field = self.find_field();
                    field.truncate(cluster::start(field, field.len()));
                }
                "Return" | "alt+g" => self.find_next(),
                "alt+w" => self.find.front = false,
                _ => return Err(format!("key {key} in the Find/Replace window")),
            }
            return Ok(());
        }
        // Find Again; before anything was looked for it opens the window (S2 unused).
        if key == "alt+g" {
            if self.find.find_text.is_empty() {
                self.find.front = true;
            } else {
                self.find_next();
            }
            return Ok(());
        }
        let mv = match (name, command, option) {
            ("Left", false, false) => Some(Move::Left),
            ("Right", false, false) => Some(Move::Right),
            ("Up", false, false) => Some(Move::Up),
            ("Down", false, false) => Some(Move::Down),
            ("Left", false, true) => Some(Move::WordLeft),
            ("Right", false, true) => Some(Move::WordRight),
            ("Up", false, true) => Some(Move::WordUp),
            ("Down", false, true) => Some(Move::WordDown),
            ("Left", true, false) => Some(Move::LineStart),
            ("Right", true, false) => Some(Move::LineEnd),
            ("Up", true, false) => Some(Move::Top),
            ("Down", true, false) => Some(Move::Bottom),
            (name, false, false) => Move::named(name),
            _ => None,
        };
        // From several chosen cells ← goes to the start of the first, → to the end of the last
        // (T12 left, right), and ↑ and ↓ a line on from there (T20 chosenup, chosendown).
        if shift && mv.is_some_and(|mv| self.grow_cells(mv)) {
            return Ok(());
        }
        if let Some(mv) = mv.filter(|_| self.chosen_cells() > 1) {
            self.leave_chosen(mv.back());
            if !matches!(mv, Move::Up | Move::Down) && !mv.leaves() {
                return Ok(());
            }
        }
        if let Some(mv) = mv {
            // From a selection made with Shift the keys go on from the end that moved (K7 wordback, K4
            // shiftup); ← and → always end it at its start or end. Today's keys go on from there.
            self.take_from_line_end(mv, shift);
            let goes_on = self.keyed == Some(self.selection) && !mv.level() && !mv.of_today();
            if let Some(pieces) = self.pieces().filter(|_| !shift) {
                // From one over several headers or notes too (SA1 left, right, down).
                let (home, at) = match pieces[if mv.back() { 0 } else { pieces.len() - 1 }] {
                    _ if goes_on => (self.target.home(), self.selection.active),
                    (home, piece) => (home, piece.leave(mv)),
                };
                self.retarget(home.into());
                self.caret(at);
                if mv.level() {
                    self.show_line();
                    return Ok(());
                }
            } else if goes_on && !shift {
                self.select(Selection { anchor: self.selection.active, ..self.selection });
            } else if mv.of_today() && !shift {
                self.marked = None;
                if !self.selection.is_empty() {
                    self.caret(self.selection.leave(mv));
                }
            }
            self.reveal(if shift { self.selection.active } else { self.selection.leave(mv) });
            if self.cross_story(mv, shift)
                || self.cross_table(mv, shift)
                || shift && self.extend_past_table(mv)
            {
                self.show_line();
                self.keyed = shift.then_some(self.selection);
                return Ok(());
            }
            let in_table = self.table().is_some();
            match window::to_edge(mv).filter(|_| !in_table) {
                Some(down) => self.move_to_edge(down, shift),
                None if mv.pages() => self.go_a_page(!mv.back(), shift),
                // With Shift a selection in a cell ends there.
                None if mv.leaves() && !(shift && in_table) => self.go_to_end(!mv.back(), shift),
                None => {
                    let layout = self.layout();
                    let mut moved = navigate::move_selection(&self.story, &layout, self.selection, mv, shift);
                    let to = moved.active;
                    let end = Some(mv)
                        .filter(|&mv| mv == Move::LineEnd && self.habits == Habits::Today)
                        .and_then(|_| layout.unspaced_end(&self.story, to.paragraph, layout.line_of(to)));
                    if let Some(end) = end {
                        moved.active = end;
                        moved.anchor = if shift { moved.anchor } else { end };
                    }
                    if self.pieces().is_some() {
                        let active = (self.target.home(), moved.active);
                        self.select_over(self.anchor(), active, moved.goal_x);
                    } else {
                        self.select(moved);
                    }
                    self.line_end = end.map(|_| self.selection);
                    self.show_line();
                }
            }
            self.keyed = shift.then_some(self.selection);
            self.framed = None;
            self.typing = None;
            self.typing_open = false;
            return Ok(());
        }
        // A style's ⌘ Key (ST4 cmdkey: ⌘5; ST4b keyshift: ⇧⌘M; ST12: F5 and on, with Shift too).
        // With Option a function key opens the style to be changed (option) and ⌘5 does nothing
        // (optiondigit).
        let style = match (name.as_bytes(), command, option, shift) {
            ([digit @ (b'0' | b'5'..=b'9')], true, false, false) => Some(*digit),
            ([letter @ (b'm' | b'q' | b's' | b'v')], true, false, true) => Some(letter.to_ascii_uppercase()),
            (_, false, _, _) => function_key(name).map(|n| 0xe0 + n),
            _ => None,
        };
        if style.is_some_and(|k| self.style_key(k, option)) {
            return Ok(());
        }
        // Of a check that began by itself they delete nothing.
        let deletes = !command && matches!(name, "BackSpace" | "Delete") || name.starts_with("delete-");
        if deletes && self.stop_check() {
            return Ok(());
        }
        match (name, command, option, shift) {
            // They do not move the insertion point (K1, K2, K4).
            (key, false, false, false) if self.scroll_key(key) => {}
            // F1 to F4 are Undo, Cut, Copy and Paste (ST12 edit); the others do nothing but as a
            // style's key (unused), nor with Command (command).
            ("F1", false, false, _) => self.undo(),
            ("F2", false, false, _) => self.cut(),
            ("F3", false, false, _) => self.copy(),
            ("F4", false, false, _) => self.paste(),
            _ if function_key(name).is_some() => {}
            ("delete-word-left", false, false, false) => self.delete_to(Move::PreviousWord),
            ("delete-word-right", false, false, false) => self.delete_to(Move::WordEnd),
            ("delete-word-next", false, false, false) => self.delete_to(Move::NextWord),
            ("delete-line-start", false, false, false) => self.delete_to(Move::LineStart),
            ("delete-paragraph-end", false, false, false) => self.delete_to(Move::ThisParagraphEnd),
            ("0" | "5" | "6" | "7" | "8" | "9", true, true, _) => {}
            // Page Setup… is the shell's.
            ("u", true, false, true) => {}
            // Deleting belongs to the Typing step (E2). Deleting a marker asks first (V3).
            // ⌥Delete deletes forward, like ⌦ (K1, K2).
            // Shift changes nothing for the keys that type or delete (K6).
            ("BackSpace", false, _, _) | ("Delete", false, false, _) => {
                self.delete_by_key(name == "Delete" || option);
            }
            ("d", true, false, false) => self.show(ViewKind::Document),
            ("h", true, false, true) => self.insert_header_footer(false),
            ("f", true, false, true) => self.insert_header_footer(true),
            ("n", true, false, true) => self.insert_footnote(),
            ("y", true, false, true) => self.new_paragraph_style(),
            ("e", true, false, true) => self.edit_delete_style(),
            ("z", true, false, true) => self.add_to_style(),
            ("y", true, false, false) => self.toggle_markers(),
            ("semicolon", true, false, false) => self.show_invisibles = !self.show_invisibles,
            ("b", true, false, true) => self.insert_break(Break::Page),
            ("k", true, false, true) => self.keep_on_page(true),
            ("a", true, false, true) => self.keep_on_page(false),
            ("minus", true, false, false) => self.insert_special(special::SOFT_HYPHEN),
            ("l", true, false, true) => self.align_by_key(Alignment::Left),
            ("c", true, false, true) => self.align_by_key(Alignment::Center),
            ("r", true, false, true) => self.align_by_key(Alignment::Right),
            ("j", true, false, true) => self.align_by_key(Alignment::Justify),
            // ⌘. with nothing to cancel does nothing (ES2 cancel).
            ("period", true, false, false) => {}
            ("z", true, false, false) => self.undo(),
            ("x", true, false, false) => self.cut(),
            ("c", true, false, false) => self.copy(),
            ("v", true, false, false) => self.paste(),
            // ⇧, ⌥ or neither: the same (K6). With ⌘ Return does nothing, nor does Enter ever.
            ("Return", false, _, _) => self.type_text("\r"),
            ("Return", true, ..) | ("KP_Enter", ..) => {}
            ("b", true, false, false) => self.style(StyleCommand::Bold),
            ("i", true, false, false) => self.style(StyleCommand::Italic),
            ("u", true, false, false) => self.style(StyleCommand::Underline),
            ("t", true, false, false) => self.style(StyleCommand::Plain),
            ("t", true, false, true) => self.open_table_dialog(),
            ("h", true, false, false) => self.shift_by_key(true),
            ("k", true, false, false) => self.grow(1),
            ("1", true, false, false) => self.copy_ruler(),
            ("2", true, false, false) => self.paste_ruler(),
            ("3", true, false, false) => self.copy_chars(),
            ("4", true, false, false) => self.paste_chars(),
            ("j", true, false, false) => self.grow(-1),
            ("l", true, false, false) => self.shift_by_key(false),
            ("Tab", false, _, _) => self.type_text("\t"),
            ("a", true, false, false) => {
                // The window goes to the start of the text (PA1 break-all). In a cell too it selects the whole main text, the table with it (T11 all).
                // Of the headers and footers, or the notes, it selects all (SA1).
                let homes = self.homes_of(self.view_kind);
                let (first, last) = (homes[0], homes[homes.len() - 1]);
                self.retarget(last.into());
                self.select_over((first, Position::new(0, 0)), (last, self.story.end()), None);
                self.typing = None;
                self.typing_open = false;
                self.reveal(Position::new(0, 0));
            }
            _ => return Err(format!("key {key}")),
        }
        Ok(())
    }

    /// The Header/Footer or Footnote view: its stories one below the other, the insertion
    /// point or highlight in the one being edited.
    fn stories_view(&self, visible: &std::ops::Range<f64>) -> crate::view::View {
        let (parts, stack) = self.stack();
        let shown = |k: usize| {
            let white = &stack.white[k];
            white.y < visible.end && white.y + white.height > visible.start
        };
        let shown: Vec<bool> = (0..parts.len()).map(shown).collect();
        let mut out = crate::view::View {
            lines: Vec::new(),
            highlight: Vec::new(),
            caret: None,
            pages: stack.white,
            decorations: Vec::new(),
            rules: stack.black,
            bars: stack.bars,
            fills: Vec::new(),
            dotted: Vec::new(),
            guides: Vec::new(),
            columns: Vec::new(),
            chosen: None,
            selected: false,
        };
        for (bar, &part) in out.bars.iter_mut().zip(&parts) {
            let pages = match part {
                Part::Header(i) => self.rest.pages(false, i),
                Part::Footer(i) => self.rest.pages(true, i),
                _ => Pages::Both,
            };
            (bar.even, bar.odd) = (pages != Pages::Odd, pages != Pages::Even);
        }
        let pieces = self.pieces().unwrap_or_default();
        for (k, &part) in parts.iter().enumerate() {
            let piece = pieces.iter().position(|(home, _)| *home == part.home());
            let edited = part.home() == self.target.home();
            if !(shown[k] || edited || piece.is_some()) {
                continue;
            }
            let story = &*self.now(part.home());
            self.worked(|work| work.looked += story.paragraphs.len());
            let layout = self.layout_of(part);
            let number = match part {
                Part::Footnote(i) => (i + usize::from(self.rest.numbering.first_note.max(1))).to_string(),
                _ => String::new(),
            };
            let none = Selection::caret(Position::new(0, 0));
            let in_cell = edited && self.table().is_some();
            // Nothing of a story outside the window is drawn, but it may have the insertion point.
            let within = &if shown[k] { crate::view::EVERYWHERE } else { f64::INFINITY..f64::INFINITY };
            let selection = match piece {
                Some(k) => &pieces[k].1,
                None if edited && !in_cell => &self.selection,
                None => &none,
            };
            let auto = self.rest.numbering.auto_notes;
            let (date, time) =
                (self.clock().date_text(self.language()), self.clock().time_text(self.language()));
            let markers = self.show_markers;
            // In the Header/Footer View a page number field is always an icon (MK2).
            let iconic = |c: char| markers || c == special::PAGE_NUMBER;
            let mut view = crate::view::view_with(
                (story, &layout),
                selection,
                within,
                iconic,
                self.show_invisibles,
                |_, _, c| match c {
                    special::FOOTNOTE_NUMBER if !auto => Some(String::new()),
                    special::FOOTNOTE_NUMBER => Some(number.clone()),
                    special::DATE => Some(date.clone()),
                    special::TIME => Some(time.clone()),
                    special::HEADER | special::FOOTER => Some(String::new()),
                    _ => None,
                },
                Some((&self.shown(true, &date, &time), self.numbers_at(part))),
            );
            view.highlight_rooms((story, &layout), selection, |_| true);
            if in_cell {
                self.cell_selection(&mut view, story, &layout);
            } else if self.leaves_margin() {
                view.leave_margin(&layout, selection);
            }
            if edited && !in_cell {
                self.show_line_end(&mut view, &layout);
            }
            // The highlight runs on to the paper's edge where the next story is selected too.
            if piece.is_some_and(|k| k + 1 < pieces.len()) {
                view.take_mark(&layout, selection);
            }
            view.highlight_within(within);
            out.selected |= view.selected;
            let top = stack.tops[k];
            view.lines.iter_mut().for_each(|line| line.top += top);
            out.lines.append(&mut view.lines);
            let rects = view.fills.iter_mut().map(|(rect, _)| rect).chain(&mut view.rules);
            for rect in rects.chain(&mut view.dotted).chain(&mut view.highlight).chain(view.caret.as_mut()) {
                rect.y += top;
            }
            out.fills.append(&mut view.fills);
            out.rules.append(&mut view.rules);
            out.dotted.append(&mut view.dotted);
            if piece.is_some() {
                out.highlight.append(&mut view.highlight);
            } else if edited {
                (out.highlight, out.caret) = (view.highlight, view.caret);
            }
        }
        out
    }

    /// A click on the Even or Odd check box of a header's or footer's bar (V6: Even at screen x
    /// 114 to 125, Odd at 172 to 183, 3 to 14 pixels below the bar's top). Unchecking the one
    /// box still checked is refused (untested). Returns whether the click was on a box.
    fn toggle_pages(&mut self, x: f64, y: f64) -> bool {
        let (parts, stack) = self.stack();
        for (bar, &part) in stack.bars.iter().zip(&parts) {
            if !(bar.rect.y + 3.0..=bar.rect.y + 14.0).contains(&y) {
                continue;
            }
            let even_box = (113.0..=124.0).contains(&x);
            if !even_box && !(171.0..=182.0).contains(&x) {
                return false;
            }
            let (footer, i) = match part {
                Part::Header(i) => (false, i),
                Part::Footer(i) => (true, i),
                _ => return false,
            };
            // The only one that is checked goes over to the other (V10 neither).
            let next = match (self.rest.pages(footer, i), even_box) {
                (Pages::Both | Pages::Even, true) => Pages::Odd,
                (Pages::Both | Pages::Odd, false) => Pages::Even,
                _ => Pages::Both,
            };
            // No step of its own in WriteNow: ⌘Z for the one before brings the box back too (V10 boxundo).
            if self.habits == Habits::Today {
                self.begin("Even/Odd Change");
            }
            self.rest.pages_mut(footer)[i] = next;
            self.end_step();
            return true;
        }
        false
    }

    /// In the Header/Footer or Footnote view, the story a point at the view's `y` is in, and
    /// the point's place from the story's top.
    fn stories_at(&self, y: f64) -> Option<(Part, f64)> {
        let (parts, stack) = self.stack();
        let k = stack.spans.iter().rposition(|&(top, _)| top <= y).unwrap_or(0);
        Some((*parts.get(k)?, y - stack.tops.get(k)?))
    }

    /// The page view of the main text as it is laid out now.
    pub fn page_view(&self) -> PageView {
        PageView::clone(&self.pages())
    }

    /// A click (`count` in a row) at screen coordinates, in the text.
    pub fn click(&mut self, x: i32, y: i32, mut count: u8) {
        if self.find.front {
            // The document's window comes to the front again; the click goes no further when it
            // was on its title bar, as the harness's are.
            self.find.front = false;
            if y < RULER_BOTTOM {
                return;
            }
        }
        // While the ruler is active, a click in the text only makes it inactive, and leaves the
        // insertion point at the start of the paragraphs it applied to (E1).
        if let Some(paragraphs) = self.ruler.take() {
            self.end_typing(); // US5 keyclick
            self.caret(Position::new(*paragraphs.start(), 0));
            // At the start of the text the window scrolls to the top of the page (E1, E4), at the
            // third paragraph it stayed (R2 paste), and with a cell below a line of text too (T25 rulercell).
            if *paragraphs.start() == 0 && !matches!(self.target, Part::Cell(..)) {
                self.scroll = 0.0;
            }
            // The second of a double click is the first one in the text (T25 rulerword, rulercell).
            if count < 2 {
                return;
            }
            count = 1;
        }
        self.click_view(f64::from(x - SCREEN_X), f64::from(y - CONTENT_TOP) + self.scroll, count);
    }

    /// A click (`count` in a row) at the view's coordinates (`view`): in the page view, or in
    /// the Header/Footer or Footnote view in the story clicked.
    pub fn click_view(&mut self, x: f64, y: f64, count: u8) {
        if self.view_kind == ViewKind::Document && self.click_beside(x, y, count) {
            return;
        }
        self.low = false;
        self.click_story(x, y, count);
        // A line that showed in part shows whole then (K5 part, parttop).
        if self.view_kind == ViewKind::Document && self.chosen_cells() < 2 {
            self.show_line();
        }
    }

    /// A click on a header, footer or footnote on the pages does nothing. A double click opens it in
    /// its view, with the insertion point where [`Self::show`] puts it, wherever it was clicked (V10).
    fn click_beside(&mut self, x: f64, y: f64, count: u8) -> bool {
        let view = self.pages();
        let Some(beside) = view.beside_text(x, y, &self.paper) else { return false };
        (self.pressed, self.beside) = (true, true);
        if count > 1 {
            let marked = |i: usize| (i > 0).then_some(i);
            let doc = self.document();
            let home = match beside {
                Beside::Header(page) => marked(view.band_on(&doc, false, page)).map(Home::Header),
                Beside::Footer(page) => marked(view.band_on(&doc, true, page)).map(Home::Footer),
                Beside::Note(note) => Some(Home::Footnote(note)),
            };
            if let Some(home) = home {
                self.open_in_view(home);
            }
        }
        true
    }

    fn click_story(&mut self, x: f64, y: f64, count: u8) {
        (self.pressed, self.beside) = (true, false);
        // A drag whose end was never told, as another window came between, is over.
        (self.scaling, self.column) = (None, None);
        if count == 1 && (self.press_chosen(x, y) || self.press_column(x, y)) {
            return;
        }
        if self.view_kind == ViewKind::HeaderFooter && self.toggle_pages(x, y) {
            return;
        }
        self.click_at(x, y, count);
    }

    fn click_at(&mut self, x: f64, y: f64, count: u8) {
        let Some((part, x, y)) = self.text_at(x, y) else { return };
        self.retarget(part);
        if matches!(part, Part::Cell(..)) {
            self.choose_cell();
        }
        self.click_text(x, y, count);
    }

    /// The text at a point of the view, a cell's or a story's own, and where in it that is, from its left
    /// edge and its top; none on a header, footer or footnote of the pages.
    fn text_at(&self, x: f64, y: f64) -> Option<(Part, f64, f64)> {
        let (home, x, y) = if self.view_kind == ViewKind::Document {
            let view = self.pages();
            if view.beside_text(x, y, &self.paper).is_some() {
                return None;
            }
            // Between the header band and the text a click puts the insertion point at the start of the
            // page's text, wherever it was across (C1, C1b: on the first page; other pages are assumed to
            // be alike), and a double click selects the first word (ST8 editnew).
            if let Some(grid) = view.above_text(y) {
                return Some((Part::Body, 0.0, grid));
            }
            let (x, y) = view.to_column(x, y);
            (Home::Body, x, y)
        } else {
            let (part, y) = self.stories_at(y)?;
            (part.home(), x, y)
        };
        Some(match self.cell_at(home, x, y) {
            Some((p, c, x, y)) => (Part::Cell(home, p, c), x, y),
            None => (home.into(), x, y),
        })
    }

    /// Where what is dragged over the text would go into it: the insertion point that a click there gives, as
    /// [`Self::view`] places it. Nothing changes.
    pub fn insertion_at(&self, x: f64, y: f64) -> Option<crate::view::Rect> {
        let (part, x, y) = self.text_at(x, y)?;
        let (story, layout) = (self.story_of(part), self.layout_of(part));
        match self.past_line_end(story, &layout, x, y) {
            Some((at, line)) => self.caret_on(part, at, line),
            None => self.caret_at(part, navigate::click(story, &layout, x, y, 1).0.active),
        }
    }

    /// The end of a line without a space there, for a click behind its last character, and that line. In WriteNow such
    /// a click goes before that character.
    fn past_line_end(&self, story: &Story, layout: &Layout, x: f64, y: f64) -> Option<(Position, usize)> {
        if self.habits == Habits::WriteNow || y >= layout.height() {
            return None;
        }
        let (p, l) = layout.line_at(y);
        let end = layout.unspaced_end(story, p, l)?;
        let edges = &layout.paragraphs[p][l].edges;
        let [before, last] = [2, 1].map(|n| edges.get(edges.len() - n).1);
        (x - before >= last - x).then_some((end, l))
    }

    /// Where the insertion point shows, or would show, at a place in the text; none if its view is not the one there.
    fn caret_at(&self, part: Part, at: Position) -> Option<crate::view::Rect> {
        self.caret_on(part, at, self.layout_of(part).line_of(at))
    }

    fn caret_on(&self, part: Part, at: Position, line: usize) -> Option<crate::view::Rect> {
        let mut caret = crate::view::caret_on(&self.layout_of(part), at, line);
        if let Part::Cell(home, p, c) = part {
            let story = self.now(home);
            let table = story.paragraphs[p].table_before.as_deref().expect("a table");
            let (left, top) = cell_corner(table, c, &self.layout_of(home.into()), p);
            (caret.x, caret.y) = (caret.x + left, caret.y + top);
        }
        let (right, top) = if self.view_kind == ViewKind::Document {
            self.pages().place(caret.y)
        } else {
            let (parts, stack) = self.stack();
            (0.0, caret.y + stack.tops[parts.iter().position(|shown| shown.home() == part.home())?])
        };
        Some(crate::view::Rect { x: caret.x + right, y: top, ..caret })
    }

    /// The insertion point goes to where [`Self::insertion_at`] says, for what is let go there. Unlike a click
    /// this takes no hold of a chosen picture, and changes no check box.
    pub fn drop_at(&mut self, x: f64, y: f64) {
        self.low = false;
        self.click_at(x, y, 1);
    }

    /// The table cell at a point of a story (in the main text's column as `PageView::to_column` gives
    /// it), if any: its paragraph, its number, and the point from the top left of its text.
    fn cell_at(&self, home: Home, x: f64, y: f64) -> Option<(usize, usize, f64, f64)> {
        let story = self.now(home);
        let layout = self.layout_of(home.into());
        story.paragraphs.iter().enumerate().find_map(|(p, paragraph)| {
            let table = paragraph.table_before.as_deref()?;
            let (left, top) = (table.left(layout.width), layout.table_top(p, table));
            // On the line between two cells it is the one at the right (T18 cellsbody).
            table
                .cells
                .iter()
                .rposition(|c| {
                    let r = c.rect;
                    (left + f64::from(r.left)..left + f64::from(r.right)).contains(&x)
                        && (top + f64::from(r.top)..top + f64::from(r.bottom)).contains(&y)
                })
                .map(|c| {
                    let r = table.cells[c].rect;
                    let inset = crate::table::INSET;
                    (p, c, x - left - f64::from(r.left) - inset, y - top - f64::from(r.top) - inset)
                })
        })
    }

    /// A click (`count` in a row) in the text, at pixels from the paper's left edge and the
    /// top of the first line.
    pub fn click_text(&mut self, x: f64, y: f64, count: u8) {
        self.click_home = self.target.home();
        let layout = self.layout();
        let (mut selection, mark, mut click) = navigate::click(&self.story, &layout, x, y, count);
        let end = self.past_line_end(&self.story, &layout, x, y).filter(|_| count < 2);
        if let Some((at, _)) = end {
            selection = Selection::caret(at);
            click = Click { unit: Unit::Char, from: at, to: at };
        }
        let chosen = |at: &Position| {
            let graphic = self.story.paragraphs[at.paragraph].graphic_at(at.offset);
            let left = layout.x_of(*at);
            graphic.is_some_and(|g| x >= left && x < left + g.width())
        };
        // A double click on a picture chooses it (G2 dclick; more clicks assumed).
        if let Some(at) = Some(layout.char_at(x, y)).filter(|at| count > 1 && chosen(at)) {
            let to = Position::new(at.paragraph, at.offset + special::GRAPHIC.len_utf8());
            self.select(Selection { anchor: at, active: to, goal_x: None });
            self.click = Click { unit: Unit::Char, from: at, to };
            (self.framed, self.words) = (Some(self.selection), Some(self.selection));
            (self.marked, self.clicked, self.typing) = (None, Some(self.selection), None);
            self.typing_open = false;
            return;
        }
        self.framed = None;
        self.select(selection);
        self.line_end = end.map(|_| selection);
        self.click = click;
        self.marked = mark.then_some(selection);
        self.words = self.click.by_words().then_some(selection);
        self.clicked = Some(selection);
        self.typing = None;
        self.typing_open = false;
    }

    /// The mouse button goes up: `extend_to` is a Shift-click from here on, no longer a drag.
    pub fn release(&mut self) {
        self.finish_scaling();
        self.finish_column();
        (self.pressed, self.beside) = (false, false);
    }

    /// Shift-click, or the end of a drag, at screen coordinates.
    pub fn extend_to(&mut self, x: i32, y: i32) {
        self.extend_view(f64::from(x - SCREEN_X), f64::from(y - CONTENT_TOP) + self.scroll);
    }

    /// Shift-click, or where a drag is, at the view's coordinates (see `click_view`).
    pub fn extend_view(&mut self, x: f64, y: f64) {
        if self.beside {
            return;
        }
        self.extend_story(x, y);
        self.follow_pointer(y);
        // A press with Shift goes on as a drag (M4 shift).
        self.pressed = true;
    }

    fn extend_story(&mut self, x: f64, y: f64) {
        if let Some(s) = &mut self.scaling {
            s.by = ((x - s.from.0).round() as i32, (y - s.from.1).round() as i32);
            return;
        }
        if self.drag_column(x) {
            return;
        }
        let home = self.target.home();
        let (x, y) = if self.view_kind == ViewKind::Document {
            self.pages().to_column(x, y)
        } else if self.table().is_some() {
            // Only within the table (into another header or note untested).
            let (parts, stack) = self.stack();
            let Some(k) = parts.iter().position(|&p| p == home.into()) else { return };
            (x, y - stack.tops[k])
        } else {
            if let Some((part, y)) = self.stories_at(y) {
                self.extend_into(part.home(), x, y);
            }
            return;
        };
        // Within a cell a drag selects its text. From one cell into another it chooses the
        // cells of the rectangle they span, drawn inverted (T3c drag, dragrow); the text
        // selection stays (not modelled). Past the table's bottom it keeps the last ones (T15 uneven).
        if let Part::Cell(_, p, c) = self.target {
            let cell = self.cell_at(home, x, y);
            match cell {
                Some((q, d, x, y)) if (q, d) == (p, c) => self.extend_text(x, y),
                Some((q, d, _, _)) if q == p => {
                    self.choose_from(c, d);
                    self.grown = None;
                }
                _ => {}
            }
            return;
        }
        self.extend_text(x, y);
    }

    /// Shift-click, or where a drag is, in the Header/Footer or Footnote view, at a point of one of its
    /// stories: from another one the selection goes over all between them (SA1 drag to headdrag).
    fn extend_into(&mut self, home: Home, x: f64, y: f64) {
        self.take_up_click();
        let from = self.click_home;
        if home == from {
            self.retarget(home.into());
            self.across = None;
            self.clicked = Some(self.selection);
            return self.extend_text(x, y);
        }
        let homes = self.homes_of(self.view_kind);
        let place = |home: Home| homes.iter().position(|&h| h == home);
        let on = place(from) < place(home);
        self.retarget(home.into());
        let edge = if on { Position::new(0, 0) } else { self.story.end() };
        let click = Click { unit: self.click.unit, from: edge, to: edge };
        let layout = self.layout();
        let to = navigate::extend(&self.story, &layout, &click, x, y, self.pressed).0.active;
        let anchor = if on { self.click.from } else { self.click.to };
        self.select_over((from, anchor), (home, to), None);
        (self.marked, self.words) = (None, None);
        self.clicked = Some(self.selection);
        self.typing = None;
        self.typing_open = false;
    }

    /// After typing, keys or a command the last click's place no longer counts, but its unit does: the
    /// selection there is now grows by words after a double click, by paragraphs after a triple one
    /// (US1 s…, sixteen variants).
    fn take_up_click(&mut self) {
        if self.clicked == Some(self.selection) {
            return;
        }
        let (home, from, to) = match self.across.filter(|_| self.pieces().is_some()) {
            Some(a) => (a.home, a.anchor, a.anchor),
            None => (self.target.home(), self.selection.start(), self.selection.end()),
        };
        self.click = Click { unit: self.click.unit, from, to };
        self.click_home = home;
    }

    /// Shift-click, or where a drag is, in the text's coordinates (see `click_text`).
    pub fn extend_text(&mut self, x: f64, y: f64) {
        let layout = self.layout();
        self.take_up_click();
        let (selection, past) = navigate::extend(&self.story, &layout, &self.click, x, y, self.pressed);
        self.select(selection);
        self.marked = (past == Past::Mark).then_some(selection);
        self.tabled = (past == Past::Table).then_some(selection);
        self.words = self.click.by_words().then_some(selection);
        self.clicked = Some(self.selection);
        self.typing = None;
        self.typing_open = false;
    }

    /// Where the selection was begun.
    fn anchor(&self) -> (Home, Position) {
        match self.across.filter(|_| self.pieces().is_some()) {
            Some(a) => (a.home, a.anchor),
            None => (self.target.home(), self.selection.anchor),
        }
    }

    /// In the Header/Footer or Footnote view the arrows go on from a story into the one above or below,
    /// with Shift too: ↑ and ↓ from its first or last line, keeping the horizontal position (V3), ← and →
    /// from its start or end, with ⌥ to the next word (SA2). Returns whether it did.
    fn cross_story(&mut self, mv: Move, shift: bool) -> bool {
        if self.view_kind == ViewKind::Document
            || self.table().is_some()
            || !(mv.along() || matches!(mv, Move::Up | Move::Down))
            || (mv.level() && !shift && !self.selection.is_empty())
        {
            return false;
        }
        let layout = self.layout();
        let from = if shift { self.selection.active } else { self.selection.leave(mv) };
        let back = mv.back();
        let goes = if mv.along() {
            from == if back { Position::new(0, 0) } else { self.story.end() }
        } else {
            layout.step(from.paragraph, layout.line_of(from), if back { -1 } else { 1 }).is_none()
        };
        let homes = self.homes_of(self.view_kind);
        let Some(k) = homes.iter().position(|&h| h == self.target.home()).filter(|_| goes) else {
            return false;
        };
        let next = if back { k.checked_sub(1) } else { Some(k + 1).filter(|&j| j < homes.len()) };
        let Some(next) = next.map(|j| homes[j]) else { return false };
        let there = self.layout_of(next.into());
        let (at, goal_x) = if mv.along() {
            let story = self.story_at(next);
            (navigate::enter(story, if back { story.paragraphs.len() - 1 } else { 0 }, mv), None)
        } else {
            let x = self.selection.goal_x.unwrap_or_else(|| layout.x_of(from));
            let p = if back { there.paragraphs.len() - 1 } else { 0 };
            let l = if back { there.paragraphs[p].len() - 1 } else { 0 };
            (there.nearest(p, l, x), Some(x))
        };
        self.select_over(if shift { self.anchor() } else { (next, at) }, (next, at), goal_x);
        true
    }

    /// ⇧→ from the end of a paragraph above a table takes that one's mark first, and ⇧← from the start of the
    /// one below takes the table alone (T20 keyright, keyleft); from there on, and back, the other of the two
    /// (assumed). Returns whether it did.
    fn extend_past_table(&mut self, mv: Move) -> bool {
        let Selection { anchor, active, .. } = self.selection;
        let p = match mv {
            Move::Right => active.paragraph + 1,
            Move::Left => active.paragraph,
            _ => return false,
        };
        let table = |p: usize| self.story.paragraphs.get(p).is_some_and(|p| p.table_before.is_some());
        let end = |p: usize| Position::new(p, self.story.paragraphs[p].text().len());
        // Between the paragraph's mark and the table, where no place in the text is.
        let between = self.marked == Some(self.selection) || self.tabled == Some(self.selection);
        let to = match mv {
            Move::Right if table(p) && active == end(p - 1) => between.then_some(Position::new(p, 0)),
            Move::Left if between && table(p + 1) => Some(active),
            Move::Left if p > 0 && table(p) && active.offset == 0 => None,
            _ => return false,
        };
        let place = to.unwrap_or_else(|| if mv == Move::Right { active } else { end(p - 1) });
        let selection = Selection { anchor, active: place, goal_x: None };
        self.select(selection);
        (self.marked, self.tabled) = (None, None);
        if to.is_none() {
            *(if anchor > place { &mut self.tabled } else { &mut self.marked }) = Some(selection);
        }
        true
    }

    /// Chooses the cells of the rectangle that two cells span; the insertion point is in the first.
    fn choose_from(&mut self, from: usize, to: usize) {
        self.edit_table(|t, _| {
            let span = crate::table::span(t.cells[from].rect, t.cells[to].rect);
            for cell in &mut t.cells {
                let inside = crate::table::span(cell.rect, span) == span;
                cell.format.state = if inside { crate::table::state::CHOSEN } else { 0 };
            }
            crate::table::show_chosen(t);
        });
    }

    /// An arrow with Shift, or with Shift and ⌥, where a cell's text ends, or its first or last line:
    /// chooses the cell and the next one in that direction, and the next one after that, never beyond the
    /// row or the column (T20 grow…). Of cells chosen with the mouse it moves the side it points to (dragright,
    /// dragleft, shiftclickleft). Returns whether it did.
    fn grow_cells(&mut self, mv: Move) -> bool {
        let Part::Cell(_, _, c) = self.target else { return false };
        let Some(table) = self.table() else { return false };
        let chosen = crate::table::chosen_span(table).filter(|_| self.chosen_cells() > 1);
        let (from, last) = match (chosen, self.grown) {
            (Some(chosen), Some((from, last)))
                if from.max(last) < table.cells.len()
                    && crate::table::span(table.cells[from].rect, table.cells[last].rect) == chosen =>
            {
                (from, last)
            }
            (Some(_), _) => {
                let chosen = || (0..table.cells.len()).filter(|&i| table.cells[i].is_chosen());
                let place = |&i: &usize| (table.cells[i].rect.bottom, table.cells[i].rect.right);
                let (Some(first), Some(last)) = (chosen().min_by_key(place), chosen().max_by_key(place))
                else {
                    return false;
                };
                if mv.back() { (last, first) } else { (first, last) }
            }
            (None, _) => {
                let active = self.selection.active;
                let layout = self.layout();
                let paragraph = active.paragraph;
                let end = self.story.paragraphs.len() - 1;
                let at_edge = match mv {
                    Move::Left | Move::WordLeft | Move::PreviousWord => active == Position::new(0, 0),
                    Move::Right | Move::WordRight | Move::WordEnd | Move::NextWord => {
                        active == self.story.end()
                    }
                    Move::Up | Move::WordUp => paragraph == 0 && layout.line_of(active) == 0,
                    Move::Down | Move::WordDown => {
                        paragraph == end && layout.line_of(active) + 1 == layout.paragraphs[end].len()
                    }
                    _ => false,
                };
                if !at_edge {
                    return false;
                }
                (c, c)
            }
        };
        let f = table.cells[last].rect;
        let cells = table.cells.iter().enumerate();
        let in_row = |r: &crate::document::CellRect| r.top <= f.top && f.top < r.bottom - 1;
        let in_column = |r: &crate::document::CellRect| r.left <= f.left && f.left < r.right - 1;
        let next = match mv {
            Move::Left | Move::WordLeft | Move::PreviousWord => cells
                .filter(|(_, n)| in_row(&n.rect) && n.rect.left < f.left)
                .max_by_key(|(_, n)| n.rect.left),
            Move::Right | Move::WordRight | Move::WordEnd | Move::NextWord => cells
                .filter(|(_, n)| in_row(&n.rect) && n.rect.left > f.left)
                .min_by_key(|(_, n)| n.rect.left),
            Move::Up | Move::WordUp => cells
                .filter(|(_, n)| in_column(&n.rect) && n.rect.top < f.top)
                .max_by_key(|(_, n)| n.rect.top),
            Move::Down | Move::WordDown => cells
                .filter(|(_, n)| in_column(&n.rect) && n.rect.top > f.top)
                .min_by_key(|(_, n)| n.rect.top),
            _ => return false,
        };
        if let Some(next) = next.map(|(i, _)| i) {
            self.choose_from(from, next);
            self.grown = Some((from, next));
        }
        self.keyed = None;
        true
    }

    /// An arrow at the edge of the text before or after a table goes into the table, one at the
    /// edge of a cell to the next cell, and out of the last one into the text: → and ← in the
    /// cells' order, ↓ and ↑ to the cell below or above at the same horizontal position (T5
    /// right, down). ⌥→ and ⌥↓ do so too, ⌥← goes on to the last word's start (T20 cellopt,
    /// celloptdown, optleftword); with ⌘ they stay in the cell (cellcmd). For ⇧ see `grow_cells`. Returns whether it did.
    fn cross_table(&mut self, mv: Move, shift: bool) -> bool {
        let (level, back) = match mv {
            Move::Left | Move::WordLeft => (true, true),
            Move::Right | Move::WordRight => (true, false),
            Move::Up | Move::WordUp => (false, true),
            Move::Down | Move::WordDown => (false, false),
            _ if mv.along() => (true, mv.back()),
            _ => return false,
        };
        if shift || !self.selection.is_empty() {
            return false;
        }
        // The mark at a cell's end is a selection too: the arrow only ends it (T15 uneven).
        if self.takes_mark() {
            self.marked = None;
            return true;
        }
        let layout = self.layout();
        let from = self.selection.active;
        let last_line = layout.paragraphs[from.paragraph].len() - 1;
        let at_edge = match (level, back) {
            (true, true) => from.offset == 0,
            (true, false) => from.offset == self.story.paragraphs[from.paragraph].text().len(),
            (false, true) => layout.line_of(from) == 0,
            (false, false) => layout.line_of(from) == last_line,
        };
        // The table, by the paragraph after it, and the cell left.
        let (p, c) = match self.target {
            Part::Cell(_, p, c) if back && from.paragraph == 0 => (p, Some(c)),
            Part::Cell(_, p, c) if !back && from.paragraph + 1 == self.story.paragraphs.len() => (p, Some(c)),
            Part::Cell(..) => return false,
            _ if back => (from.paragraph, None),
            _ => (from.paragraph + 1, None),
        };
        let home = self.target.home();
        let story = self.now(home);
        let Some(after) = story.paragraphs.get(p).filter(|_| at_edge) else { return false };
        let Some(table) = after.table_before.as_deref() else { return false };
        let inset = crate::table::INSET;
        let table_left = table.left(self.width_of(home.into()).as_points());
        // Where a cell's text starts, from the paper's left edge.
        let left = |c: usize| table_left + f64::from(table.cells[c].rect.left) + inset;
        let x = self.selection.goal_x.unwrap_or_else(|| layout.x_of(from)) + c.map_or(0.0, left);
        let cells = table.cells.iter().enumerate();
        let next = if level {
            let mut cells = cells.map(|(i, _)| i);
            match (c, back) {
                (None, true) => cells.next_back(),
                (None, false) => cells.next(),
                (Some(c), true) => cells.rfind(|&i| i < c),
                (Some(c), false) => cells.find(|&i| i > c),
            }
        } else {
            let across = (x - table_left).clamp(0.0, f64::from(table.rect.right) - 1.0);
            let from = c.map(|c| table.cells[c].rect);
            let there = cells.filter(|(_, cell)| {
                let r = cell.rect;
                (f64::from(r.left)..f64::from(r.right)).contains(&across)
                    && from.is_none_or(|f| if back { r.bottom <= f.top + 1 } else { r.top >= f.bottom - 1 })
            });
            // Lines shared by two cells belong to the right one.
            if back {
                there.max_by_key(|(i, cell)| (cell.rect.bottom, *i)).map(|(i, _)| i)
            } else {
                there.min_by_key(|(i, cell)| (cell.rect.top, usize::MAX - i)).map(|(i, _)| i)
            }
        };
        let (to, x) = match next {
            Some(next) => (Part::Cell(home, p, next), x - left(next)),
            None => (home.into(), x),
        };
        // Out of the table: to the end of the text before it, or the start of that after it.
        if next.is_none() && back && p == 0 {
            return true;
        }
        drop(story);
        self.retarget(to);
        self.choose_cell();
        let paragraph = match (next, back) {
            (None, true) => p - 1,
            (None, false) => p,
            (_, true) => self.story.paragraphs.len() - 1,
            (_, false) => 0,
        };
        self.select(if level {
            // ⌥← on to the last word's start (T20 optleft, optleftword), but ⌥→ only into the cell (cellopt).
            let mv = if mv == Move::WordRight { Move::Right } else { mv };
            Selection::caret(navigate::enter(&self.story, paragraph, mv))
        } else {
            let layout = self.layout();
            let line = if back { layout.paragraphs[paragraph].len() - 1 } else { 0 };
            let mut at = layout.nearest(paragraph, line, x);
            if matches!(mv, Move::WordUp | Move::WordDown) {
                at = navigate::snap_to_word(&self.story, at); // T20 celloptdown
            }
            Selection { anchor: at, active: at, goal_x: Some(x) }
        });
        self.typing = None;
        self.typing_open = false;
        true
    }

    /// A menu item chosen in the lab: the menu title's x, and the item's x and y on the 800 by
    /// 600 screen (spec/menus.md; items 16 pixels apart from y 27).
    fn menu(&mut self, title: i32, _x: i32, y: i32) -> Result<(), String> {
        // Opaque, Transparent and a line come before the Style menu's other items while the
        // Character Style dialog is open (ST6 transparent).
        let character = self.style_dialog.as_ref().is_some_and(|d| d.kind == StyleKind::Character);
        let y = match y {
            31 | 43 if title == 336 && character => {
                self.set_transparent(y == 43);
                return Ok(());
            }
            _ if title == 336 && character => y - 48,
            _ => y,
        };
        const FONTS: [&str; 9] = [
            "Chicago",
            "Courier",
            "Geneva",
            "Helvetica",
            "Monaco",
            "New York",
            "Palatino",
            "Symbol",
            "Times",
        ];
        const SIZES: [u16; 10] = [9, 10, 12, 14, 18, 24, 36, 48, 60, 72];
        let unknown = || format!("menu item at {title} {y}");
        // The first item is chosen by a drag to y 31 too (at 27 in some menus by none).
        let y = if y == 31 && matches!(title, 252 | 293) { 27 } else { y };
        match title {
            252 => self.font(item(&FONTS, 27, y).ok_or_else(unknown)?),
            293 => self.size(item(&SIZES, 27, y).ok_or_else(unknown)?),
            336 => {
                let command = match y {
                    27 | 31 => StyleCommand::Plain,
                    43 => StyleCommand::Bold,
                    59 => StyleCommand::Italic,
                    91 => StyleCommand::Outline,
                    107 => StyleCommand::Shadow,
                    123 => StyleCommand::Condense,
                    139 => StyleCommand::Extend,
                    155 => StyleCommand::Strike,
                    219 => StyleCommand::Superscript,
                    235 => StyleCommand::NoScript,
                    251 => StyleCommand::Subscript,
                    _ => return Err(unknown()),
                };
                self.style(command);
            }
            // File ▸ Save As…: its dialog takes the clicks, keys and typing until Return or ⌘.;
            // saving itself is the shell's.
            53 if y == 123 => self.save_dialog = true,
            382 => match y {
                27 => self.show(ViewKind::Document),
                43 => self.show(ViewKind::HeaderFooter),
                59 => self.show(ViewKind::Footnotes),
                123 => self.toggle_markers(),
                139 => self.show_invisibles = !self.show_invisibles,
                155 => self.hide_graphics = !self.hide_graphics,
                187 => self.go_to_selection(),
                _ => return Err(unknown()),
            },
            // Custom: Edit/Delete Style… at 171, Add to Style at 187 (ST4).
            200 => match y {
                171 => self.edit_delete_style(),
                187 => self.add_to_style(),
                _ => return Err(unknown()),
            },
            // Edit ▸ Clear (T12 clear).
            90 | 91 if y == 107 => self.clear(),
            135 | 139 => match y {
                91 => self.open_table_dialog(),
                107 => self.table_to_text(),
                139 => self.insert_special(special::PAGE_NUMBER),
                155 => self.open_date_time(),
                171 => self.insert_special(special::SOFT_HYPHEN),
                203 => self.open_horizontal_line(),
                235 => self.insert_break(Break::Page),
                251 => self.insert_break(Break::Column),
                267 => self.keep_on_page(true),
                283 => self.keep_on_page(false),
                _ => return Err(unknown()),
            },
            _ => return Err(unknown()),
        }
        Ok(())
    }

    /// One line of a harness log: a command, a tab, its arguments.
    pub fn apply(&mut self, line: &str) -> Result<(), String> {
        self.release();
        let (command, args) = line.split_once('\t').unwrap_or((line, ""));
        let numbers: Vec<i32> = args.split(' ').filter_map(|a| a.parse().ok()).collect();
        let n = |i: usize| numbers.get(i).copied().ok_or_else(|| format!("bad line {line}"));
        // While the ruler is active, the Format, Custom, Font, Size and Style menus are disabled
        // (ST4b removeruler: Paragraph Styles ▸ Remove did nothing, the menu titles grey).
        if matches!(command, "menu" | "submenu" | "color")
            && self.ruler_blocks_menus()
            && matches!(numbers.first(), Some(135 | 200 | 252 | 293 | 336))
        {
            return Ok(());
        }
        if self.save_dialog {
            match (command, args) {
                ("key", "Return" | "KP_Enter" | "alt+period" | "Escape") => self.save_dialog = false,
                ("type" | "key" | "click" | "dclick", _) => {}
                _ => return Err(format!("{command} {args} in the Save dialog")),
            }
            return Ok(());
        }
        match command {
            // The "Line spacing:" dialog (R2 value).
            "type" if self.spacing_dialog.is_some() => {
                self.spacing_dialog = Some(args.to_owned());
            }
            "key" if self.spacing_dialog.is_some() && args == "Return" => self.set_line_spacing()?,
            _ if self.spacing_dialog.is_some() => return Err(format!("{line} in the Line spacing dialog")),
            // Typing makes the ruler inactive and goes in at the start of its first paragraph,
            // which stays (R2 typing).
            // The first character is a step of its own for Undo (US5 key2, click2).
            "type" if self.ruler_blocks_menus() => {
                self.click(0, CONTENT_TOP, 1);
                self.end_typing();
                let first = args.chars().next().map_or(0, char::len_utf8);
                self.type_text(&args[..first]);
                if first < args.len() {
                    self.end_typing();
                    self.type_text(&args[first..]);
                }
            }
            // ⌘R brings the ruler to the front, as a click on it does (US5). Undo has nothing to do then
            // but changes made with it, and ⌘B does nothing; Return, Backspace and the arrows act from
            // the start of its first paragraph.
            "key" if args == "alt+r" && self.style_dialog.is_none() => {
                let paragraphs = self.ruler_paragraphs();
                self.ruler.get_or_insert(paragraphs);
            }
            "key" if args == "alt+b" && self.ruler_blocks_menus() => {}
            "key" if args == "alt+z" && self.ruler_blocks_menus() && self.history.is_typing() => {}
            "key" if self.ruler_blocks_menus() && matches!(args, "BackSpace" | "Return" | "Left") => {
                self.click(0, CONTENT_TOP, 1);
                self.end_typing();
                self.key(args)?;
            }
            "type" => self.type_text(args),
            "key" => {
                for key in args.split(' ').filter(|k| !k.is_empty()) {
                    match typed_by(key).filter(|_| key.starts_with("super+")) {
                        Some(c) => self.type_text(c.encode_utf8(&mut [0; 4])),
                        None => self.key(key)?,
                    }
                }
            }
            // Tab, or Tab with another key, and what is pressed before it is let go (LD1).
            "lead" => {
                let mut keys = args.split(' ').filter(|k| !k.is_empty()).peekable();
                self.key(keys.next_if(|k| k.ends_with("+Tab")).unwrap_or("Tab"))?;
                self.tab_held = true;
                let mut keys = keys.filter(|key| *key != "wait");
                let pressed = keys.try_for_each(|key| match typed_by(key) {
                    Some(c) => {
                        self.type_text(c.encode_utf8(&mut [0; 4]));
                        Ok(())
                    }
                    None => self.key(key),
                });
                self.tab_held = false;
                pressed?;
            }
            // The Change Case dialog's buttons (E4).
            "click" if self.change_case_dialog => {
                let case = match (n(0)?, n(1)?) {
                    (380..=510, 206..=226) => Case::Capitalize,
                    (380..=510, 240..=260) => Case::Lower,
                    (380..=510, 272..=292) => Case::Upper,
                    _ => return Err(format!("click outside the Change Case buttons: {line}")),
                };
                self.change_case_dialog = false;
                self.change_case(case);
            }
            "click"
                if self.find.front
                    && n(1)? >= find_window::TOP
                    && (find_window::LEFT..=find_window::RIGHT).contains(&n(0)?) =>
            {
                self.find_window_click(n(0)?, n(1)?)
            }
            // Above the text: the ruler (from y 30 to 60 in the lab's window).
            "click" if self.style_list.is_some() => self.style_list_click(n(0)?, n(1)?),
            "click" if self.date_time_open => self.date_time_click(n(0)?, n(1)?),
            "click" if self.line_open => self.line_click(n(0)?, n(1)?),
            "pick" if self.line_open => self.line_pick(n(1)?, n(3)?),
            "click" if self.table_dialog.is_some() => self.table_dialog_click(n(0)?, n(1)?, 1),
            "click" if self.borders_dialog.is_some() => self.borders_click(n(0)?, n(1)?),
            "pick" if self.borders_dialog.is_some() && (n(0)?, n(1)?) == (483, 229) => {
                self.borders_pick(n(3)?)?
            }
            "click" if self.palette_tool(n(0)?, n(1)?).is_some() => {
                self.palette_click(self.palette_tool(n(0)?, n(1)?).unwrap_or(0))?
            }
            "pick" if self.palette_tool(n(0)?, n(1)?) == Some(8) => self.palette_fill(n(2)?, n(3)?)?,
            "dclick" if self.table_dialog.is_some() => self.table_dialog_click(n(0)?, n(1)?, 2),
            "click"
                if self.style_dialog.as_ref().is_some_and(|d| d.affects.is_some())
                    && n(1)? >= RULER_BOTTOM =>
            {
                self.affects_click(n(0)?, n(1)?)
            }
            "click" if n(1)? < RULER_BOTTOM && !self.find.front => {
                self.ruler_click(n(0)?, n(1)?, crate::ruler::DragKey::None)?
            }
            "click" => self.click(n(0)?, n(1)?, 1),
            "dclick" if n(1)? < RULER_BOTTOM && self.ruler_blocks_menus() => {
                self.ruler_click(n(0)?, n(1)?, crate::ruler::DragKey::None)?
            }
            "dclick" => self.click(n(0)?, n(1)?, 2),
            "tclick" => self.click(n(0)?, n(1)?, 3),
            "sclick" if n(1)? < RULER_BOTTOM && self.ruler_blocks_menus() => {
                self.ruler_click(n(0)?, n(1)?, crate::ruler::DragKey::Shift)?
            }
            "sclick" => self.extend_to(n(0)?, n(1)?),
            "pick" => self.style_dialog_pick(n(0)?, n(1)?, n(3)?)?,
            "menu" => self.menu(n(0)?, n(2)?, n(3)?)?,
            // Custom ▸ Paragraph Styles: New… at y 123, Remove at 139, then the styles from 171,
            // 16 apart, in the menu's order (ST1b, ST2).
            // Custom ▸ Character Styles: New… at y 139, Remove at 155, No Character Style at
            // 187, then the document's own from 203 (CS1).
            "submenu" if (n(0)?, n(3)?) == (200, 139) => match n(5)? {
                139 => self.new_character_style(),
                155 => self.remove_character_changes(),
                y if y >= 187 && (y - 187) % 16 == 0 => {
                    let menu = self.character_styles_menu();
                    let (number, _, _) = menu
                        .get(((y - 187) / 16) as usize)
                        .cloned()
                        .ok_or_else(|| format!("bad line {line}"))?;
                    self.apply_character_style(number);
                }
                _ => return Err(format!("{command} {args}")),
            },
            "submenu" if (n(0)?, n(3)?) == (200, 123) => match n(5)? {
                123 => self.new_paragraph_style(),
                139 => self.remove_paragraph_changes(),
                y if y >= 171 && (y - 171) % 16 == 0 => {
                    let menu = self.rest.styles.paragraph_menu_in(self.language());
                    let (number, _) = menu
                        .get(((y - 171) / 16) as usize)
                        .copied()
                        .ok_or_else(|| format!("bad line {line}"))?;
                    self.apply_paragraph_style(number);
                }
                _ => return Err(format!("{command} {args}")),
            },
            // A style chosen with Option held (ST12 optionmenu).
            "osubmenu" if (n(0)?, n(3)?) == (200, 123) && n(5)? >= 171 => {
                let menu = self.rest.styles.paragraph_menu_in(self.language());
                let (number, _) = menu
                    .get(((n(5)? - 171) / 16) as usize)
                    .copied()
                    .ok_or_else(|| format!("bad line {line}"))?;
                self.open_style(number);
            }
            // Style ▸ Underline ▸ a kind.
            "submenu" if n(0)? == 336 && matches!(n(3)?, 75 | 123) => {
                let kinds = [
                    Underline::Single,
                    Underline::Double,
                    Underline::Thick,
                    Underline::Gray,
                    Underline::Charcoal,
                    Underline::Dashed,
                    Underline::Dotted,
                ];
                let kind = item(&kinds, n(3)?, n(5)?).ok_or_else(|| format!("bad line {line}"))?;
                self.style(StyleCommand::UnderlineAs(kind));
            }
            "color" => {
                let rgb = palette(n(0)?, n(1)?).ok_or_else(|| format!("no colour for {line}"))?;
                self.style(StyleCommand::Color(rgb));
            }
            // Press, move there at once, release.
            "jump" => {
                self.click(n(0)?, n(1)?, 1);
                self.extend_to(n(2)?, n(3)?);
            }
            "drag" if n(1)? < RULER_BOTTOM && self.ruler_blocks_menus() => {
                let key = args.split(' ').nth(4).unwrap_or("");
                self.ruler_drag((n(0)?, n(1)?), (n(2)?, n(3)?), key)?;
            }
            "drag" | "ddrag" | "tdrag" | "drag2" => {
                // A drag with ⌘ or ⌥ held is a plain drag (M2, M4 opt, G4), one with Shift goes on
                // from the selection there is (M4 shift).
                let modifier = args.split(' ').nth(4).filter(|_| command != "drag2").unwrap_or("");
                if !["", "alt", "super", "shift"].contains(&modifier) {
                    return Err(format!("drag with {modifier}"));
                }
                let count = match command {
                    "ddrag" => 2,
                    "tdrag" => 3,
                    _ => 1,
                };
                match modifier {
                    "shift" => self.extend_to(n(0)?, n(1)?),
                    _ => self.click(n(0)?, n(1)?, count),
                }
                // The harness moves the mouse in ten steps, drag2 on to a third place.
                let mut from = (n(0)?, n(1)?);
                let mut stops = vec![(n(2)?, n(3)?)];
                if command == "drag2" {
                    stops.push((n(4)?, n(5)?));
                }
                for to in stops {
                    if from != to {
                        for i in 1..=10 {
                            self.extend_to(
                                from.0 + (to.0 - from.0) * i / 10,
                                from.1 + (to.1 - from.1) * i / 10,
                            );
                        }
                    }
                    from = to;
                }
                self.finish_scaling();
            }
            _ => return Err(format!("{command} {args}")),
        }
        Ok(())
    }
}

/// Changes the case of the text from `start` to `end`. A letter whose other form Mac OS Roman lacks stays,
/// but not beside a letter that it lacks too: µ alone is a unit, and in Greek π is a letter like the others.
fn change_case_in(story: &mut Story, start: Position, end: Position, case: Case) {
    let paragraphs = &mut story.paragraphs[start.paragraph..=end.paragraph];
    for (k, paragraph) in paragraphs.iter_mut().enumerate() {
        let p = start.paragraph + k;
        let from = if p == start.paragraph { start.offset } else { 0 };
        let to = if p == end.paragraph { end.offset } else { paragraph.text().len() };
        let mut previous = paragraph.text()[..from].chars().next_back();
        // An accent of its own stays as it is.
        let chars: Vec<(usize, char)> =
            clusters(&paragraph.text()[from..to]).map(|c| (c.at, c.head)).collect();
        for (i, c) in chars {
            let at = from + i;
            let starts_word = !previous.is_some_and(|p| p.is_alphanumeric() || p == '\'' || p == '’');
            let before = previous.replace(c);
            let after = paragraph.text()[at + c.len_utf8()..].chars().next();
            let is_letter = |c: Option<char>| c.is_some_and(char::is_alphabetic);
            let mapped: Vec<char> = match case {
                // Greek has another small one for a word's end.
                Case::Lower if c == 'Σ' && is_letter(before) && !is_letter(after) => vec!['ς'],
                Case::Upper => c.to_uppercase().collect(),
                Case::Lower => c.to_lowercase().collect(),
                Case::Capitalize if starts_word => c.to_uppercase().collect(),
                Case::Capitalize => continue,
            };
            let [new] = mapped[..] else { continue };
            let lacks = |c: char| crate::mac_roman::encode_char(c).is_none();
            let foreign = |c: Option<char>| is_letter(c) && c.is_some_and(lacks);
            let stays = lacks(new) && !(lacks(c) || foreign(before) || foreign(after));
            if new == c || new.len_utf8() != c.len_utf8() || stays {
                continue;
            }
            let format = paragraph.format_after(at).clone();
            paragraph.correct(at..at + c.len_utf8(), &new.to_string(), &format);
        }
    }
}

/// A story's slot in a document.
/// The style of a footnote's reference in the text or of its number in the note.
fn marker_style(c: char) -> Option<u8> {
    match c {
        special::FOOTNOTE => Some(style::FOOTNOTE_REFERENCE),
        special::FOOTNOTE_NUMBER => Some(style::FOOTNOTE_NUMBER),
        _ => None,
    }
}

/// A format that follows its style's change: each attribute it had as the style had it takes
/// the style's new value; one changed by hand stays (ES1).
fn follow_chars(f: &CharFormat, was: &CharFormat, now: &CharFormat) -> CharFormat {
    let of = |f: &CharFormat| (f.half_points(), f.spacing());
    let exact = if of(f) == of(was) { &now.exact } else { &f.exact };
    let line = |f: &CharFormat| (f.underline, f.exact.line);
    let font = |f: &CharFormat| (f.exact.east_asian.clone(), f.exact.east_asian_signs);
    let (east_asian, east_asian_signs) = font(if font(f) == font(was) { now } else { f });
    let exact = Exact {
        language: f.exact.language.clone(),
        line: if line(f) == line(was) { now.exact.line } else { f.exact.line },
        east_asian,
        east_asian_signs,
        ..exact.clone()
    };
    macro_rules! follow {
        ($($field:ident),*) => {
            CharFormat {
                $($field: if f.$field == was.$field { now.$field.clone() } else { f.$field.clone() },)*
                style: f.style,
                exact,
            }
        };
    }
    follow!(font, size, bold, italic, underline, outline, shadow, condense, extend, strike, color, vertical)
}

/// Gives a paragraph the style and the ruler of another; its text follows the style. `own` is the style
/// of rulers that name none.
fn fit(p: &mut Paragraph, to: &ParaFormat, sheet: &StyleSheet, own: u8) {
    let style = |f: &ParaFormat| sheet.get(if f.style == 0 { own } else { f.style });
    if let (Some(was), Some(now)) = (style(&p.format), style(to)) {
        follow_text(p, (sheet, was), (sheet, now), |n| n, |_| false);
    }
    p.format = to.clone();
}

/// A paragraph's ruler without what was changed by hand: its style's, or that of its story's own style `own`,
/// as it comes to `width` (T21 remove, paste…).
fn as_styled(format: &ParaFormat, sheet: &StyleSheet, own: u8, width: Twips) -> ParaFormat {
    let style = if format.style == 0 { own } else { format.style };
    match sheet.get(style).and_then(|s| s.para.as_ref()) {
        Some(para) => ParaFormat { style: format.style, ..crate::ruler::fitted(para, width) },
        None => format.clone(),
    }
}

/// A paragraph's characters when its style changes from `was` in the sheet `old` to `now` in
/// `new`: each attribute they had as their paragraph and character styles had it follows.
/// `number` gives a character style's number in the new sheet, and `anew` says for which character
/// style, 0 for none, the text takes the new format as it is.
fn follow_text(
    p: &mut Paragraph,
    (old, was): (&StyleSheet, &Style),
    (new, now): (&StyleSheet, &Style),
    number: impl Fn(u8) -> u8,
    anew: impl Fn(u8) -> bool,
) {
    let follow = |f: &CharFormat, style: u8| {
        let f = match (old.get(style), new.get(number(style))) {
            _ if style == 0 && anew(0) => CharFormat { style: f.style, ..now.chars.clone() },
            (_, Some(b)) if anew(style) => CharFormat { style: f.style, ..b.over(&now.chars) },
            _ if style == 0 => follow_chars(f, &was.chars, &now.chars),
            (Some(a), Some(b)) => follow_chars(f, &a.over(&was.chars), &b.over(&now.chars)),
            _ => f.clone(),
        };
        CharFormat { style: number(f.style), ..f }
    };
    // Footnote references and numbers follow their own styles (ST8 footsize).
    let markers: Vec<_> = p
        .text()
        .char_indices()
        .filter_map(|(at, c)| Some((at..at + c.len_utf8(), marker_style(c)?)))
        .map(|(range, style)| (follow(p.format_at(range.end), style), range))
        .collect();
    p.change_format_on(0, |f| follow(f, f.style));
    for (f, range) in markers {
        p.change_format(range, |_| f.clone());
    }
}

/// The same for a ruler.
fn follow_para(p: &ParaFormat, was: &ParaFormat, now: &ParaFormat) -> ParaFormat {
    macro_rules! follow {
        ($($field:ident),*) => {
            ParaFormat { $($field: if p.$field == was.$field { now.$field.clone() } else { p.$field.clone() },)* style: p.style }
        };
    }
    let room = p.room.follow(&was.room, &now.room);
    ParaFormat { room, ..follow!(left_margin, first_line, right_margin, alignment, line_spacing, tabs, room) }
}

/// A story from another document in this one's styles: `from` and `to` are the documents' style
/// sheets and the style a paragraph has that names none (0 in `to`: every paragraph names it, as
/// in a table's cell), `number` a style's number here.
fn adopt_story(
    story: &mut Story,
    from: (&StyleSheet, u8),
    to: (&StyleSheet, u8),
    number: &impl Fn(u8) -> u8,
) {
    let theirs = |ruler: &ParaFormat| if ruler.style == 0 { from.1 } else { ruler.style };
    for p in &mut story.paragraphs {
        let theirs = theirs(&p.format);
        if let (Some(was), Some(now)) = (from.0.get(theirs), to.0.get(number(theirs))) {
            follow_text(p, (from.0, was), (to.0, now), number, |_| false);
        }
    }
    for ruler in story.rulers_mut() {
        let theirs = theirs(ruler);
        let ours = number(theirs);
        let para = |s: (&StyleSheet, u8), n: u8| s.0.get(n).and_then(|s| s.para.clone());
        if let (Some(was), Some(now)) = (para(from, theirs), para(to, ours)) {
            *ruler = follow_para(ruler, &was, &now);
        }
        ruler.style = if ours == to.1 { 0 } else { ours };
    }
    for p in &mut story.paragraphs {
        for cell in p.table_before.as_deref_mut().into_iter().flat_map(|t| &mut t.cells) {
            adopt_story(&mut cell.story, (from.0, style::TABLE), (to.0, 0), number);
        }
    }
}

/// The same for the headers, footers and notes that come with it.
/// Their tables' rows become as high as the text needs in the styles here.
fn adopt_attached(
    attached: &mut Attached,
    (from, to): (&StyleSheet, &StyleSheet),
    number: &impl Fn(u8) -> u8,
    metrics: &dyn Metrics,
) {
    for (story, own) in (attached.headers.iter_mut().map(|(s, _)| (s, style::HEADER)))
        .chain(attached.footers.iter_mut().map(|(s, _)| (s, style::FOOTER)))
        .chain(attached.notes.iter_mut().map(|s| (s, style::FOOTNOTE)))
    {
        adopt_story(story, (from, own), (to, own), number);
        fit_tables(story, metrics);
    }
}

/// Makes the rows of all a story's tables as high as their text needs.
fn fit_tables(story: &mut Story, metrics: &dyn Metrics) {
    for t in story.paragraphs.iter_mut().filter_map(|p| p.table_before.as_deref_mut()) {
        crate::table::refit(t, metrics, &[]);
    }
}

/// Whether a selection in a story takes that whole piece of text, there or in the cell of a table that the
/// selection goes over.
fn takes(part: Part, selection: Selection, (there, from, to): (Part, Position, Position)) -> bool {
    let (start, end) = (selection.start(), selection.end());
    match there {
        _ if there == part => start <= from && to <= end,
        Part::Cell(home, p, _) => part == home.into() && start.paragraph < p && p <= end.paragraph,
        _ => false,
    }
}

/// Where a position at or after `from` lies once the text up to `from` ends at `to`.
fn moved(at: Position, from: Position, to: Position) -> Position {
    if at.paragraph == from.paragraph {
        Position::new(to.paragraph, to.offset + at.offset - from.offset)
    } else {
        Position::new(at.paragraph + to.paragraph - from.paragraph, at.offset)
    }
}

/// For merging (spec/merge.md): `document` with `source` put in at a place, as Insert
/// Document/Graphic… does it.
pub(crate) fn document_put_in(
    document: Document,
    (part, at): (Part, Position),
    source: Document,
    metrics: &impl Metrics,
) -> Document {
    let mut session = Session::open(document, metrics);
    session.retarget(part);
    session.caret(at);
    session.insert_document(source);
    session.document()
}

pub(crate) fn slot(doc: &mut Document, part: Part) -> &mut Story {
    match part {
        Part::Body => &mut doc.body,
        Part::Header(i) => &mut doc.headers[i],
        Part::Footer(i) => &mut doc.footers[i],
        Part::Footnote(i) => &mut doc.footnotes[i],
        Part::Cell(home, p, c) => {
            let story = slot(doc, home.into());
            &mut story.paragraphs[p].table_before.as_mut().expect("a table").cells[c].story
        }
    }
}

/// The paragraph style a paragraph of a story has when its ruler names none.
fn own_style(part: Part) -> u8 {
    match part {
        Part::Body => style::BODY,
        Part::Header(_) => style::HEADER,
        Part::Footer(_) => style::FOOTER,
        Part::Footnote(_) => style::FOOTNOTE,
        Part::Cell(..) => style::TABLE,
    }
}

/// The entry of a menu whose items are 16 pixels apart from `first`, at `y`.
fn item<T: Copy>(items: &[T], first: i32, y: i32) -> Option<T> {
    let i = (y - first).checked_div(16).filter(|_| (y - first) % 16 == 0)?;
    items.get(usize::try_from(i).ok()?).copied()
}

/// The Style ▸ Color palette, row by row, as 8-bit RGB; WriteNow stores each component as the
/// byte twice (0x44 as 0x4444). Measured in E3 "palette" (spec/menus.md).
pub const PALETTE: [[u32; 8]; 11] = [
    [0x000000, 0xffffff, 0x222222, 0x555555, 0x888888, 0xbbbbbb, 0xdddddd, 0xeeeeee],
    [0x440000, 0x770000, 0xaa0000, 0xff0000, 0xff3333, 0xff6666, 0xff9999, 0xffcccc],
    [0x663300, 0x993300, 0xcc3300, 0xff3300, 0xff6600, 0xff6633, 0xff9966, 0xffcc99],
    [0x996600, 0xcc9900, 0xffcc00, 0xffff00, 0xffff33, 0xffff66, 0xffff99, 0xffffcc],
    [0x004400, 0x006600, 0x00bb00, 0x00ff00, 0x66ff66, 0x99ff66, 0x99ff99, 0xccffcc],
    [0x003333, 0x336666, 0x006666, 0x009999, 0x00cccc, 0x66cccc, 0x66ffcc, 0x99ffcc],
    [0x0033ff, 0x0066ff, 0x00ccff, 0x00ffff, 0x33ffff, 0x66ffff, 0x99ffff, 0xccffff],
    [0x000055, 0x000077, 0x0000aa, 0x0000ff, 0x3366ff, 0x3399ff, 0x66ccff, 0x99ccff],
    [0x330066, 0x660099, 0x663399, 0x9900cc, 0x9933ff, 0x9966ff, 0x9999ff, 0xccccff],
    [0x660066, 0x990066, 0xcc0099, 0xff00ff, 0xff33cc, 0xff66ff, 0xff99ff, 0xffccff],
    [0x550000, 0x990000, 0x663333, 0x666633, 0x996633, 0xcc9933, 0xff9900, 0xcc9966],
];

/// The Color palette's swatch in a row and column, both from 0.
pub fn palette(row: i32, column: i32) -> Option<Rgb> {
    let rgb = *PALETTE.get(usize::try_from(row).ok()?)?.get(usize::try_from(column).ok()?)?;
    let wide = |shift: u32| ((rgb >> shift) & 0xff) as u16 * 257;
    Some(Rgb { red: wide(16), green: wide(8), blue: wide(0) })
}

/// The number in a function key's name: 5 for "F5".
fn function_key(name: &str) -> Option<u8> {
    name.strip_prefix('F')?.parse().ok().filter(|n| (1..=15).contains(n))
}

/// What a typed character becomes with Smart Quotes: a straight quote opens after the start of
/// a paragraph, a space, a tab, an opening bracket or an opening mark of the other kind, and
/// closes anywhere else (K9 signs, nested).
pub fn smart_quote(before: Option<char>, c: char) -> char {
    let opening = before.is_none_or(|b| {
        b.is_whitespace()
            || matches!(b, '(' | '[' | '{' | '<')
            || matches!((b, c), ('\u{201c}', '\'') | ('\u{2018}', '"'))
    });
    match (c, opening) {
        ('"', true) => '\u{201c}',
        ('"', false) => '\u{201d}',
        ('\'', true) => '\u{2018}',
        ('\'', false) => '\u{2019}',
        _ => c,
    }
}

/// The character a key types, by its name in the harness's logs.
fn typed_by(key: &str) -> Option<char> {
    let (shift, name) = key.strip_prefix("shift+").map_or((false, key), |name| (true, name));
    let mut letters = name.chars();
    Some(match (key, letters.next(), letters.next()) {
        ("period", ..) => '.',
        ("minus", ..) => '-',
        ("space", ..) => ' ',
        ("super+8", ..) => '•',
        ("super+minus", ..) => '–',
        ("super+shift+minus", ..) => '—',
        ("super+space", ..) => '\u{a0}',
        ("shift+super+k", ..) => '\u{f8ff}',
        (_, Some(letter), None) if shift => letter.to_ascii_uppercase(),
        (_, Some(letter), None) => letter,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::Story;
    use crate::layout::ScreenMetrics;

    /// The first table WriteNow makes after it is started has no margins in its cells if Text to Table makes it
    /// (T20 tablenew, tabletwicenew); WriteThen's have Table Style's, as WriteNow's next one.
    fn with_margins(doc: &mut Document) {
        let others = doc.headers.iter_mut().chain(&mut doc.footers).chain(&mut doc.footnotes);
        let paragraphs = others.chain([&mut doc.body]).flat_map(|s| &mut s.paragraphs);
        let tables = paragraphs.filter_map(|p| p.table_before.as_mut());
        for p in tables.flat_map(|t| &mut t.cells).flat_map(|c| &mut c.story.paragraphs) {
            let f = &mut p.format;
            if (f.left_margin, f.first_line, f.right_margin) == (Twips(0), Twips(0), Twips(0)) {
                (f.left_margin, f.first_line, f.right_margin) = (Twips(80), Twips(80), Twips(80));
            }
        }
    }

    /// A copied text does not take a style made after its own was deleted, whose number the new
    /// one gets (found by the fuzzer).
    #[test]
    fn copied_text_forgets_a_deleted_style() {
        let mut s = Session::new(ScreenMetrics::default());
        s.type_text("alpha bravo");
        s.key("alt+a").unwrap();
        s.new_character_style();
        s.key("Return").unwrap();
        let made = s.typing_format().style;
        assert_ne!(made, 0);
        s.key("alt+c").unwrap();
        s.edit_delete_style();
        s.select_listed_style(made);
        s.delete_listed_style();
        s.key("Return").unwrap();
        s.key("Right").unwrap();
        s.new_paragraph_style();
        s.key("Return").unwrap();
        s.key("alt+v").unwrap();
        for p in &s.document().body.paragraphs {
            assert!(p.runs().iter().all(|r| r.format.style != made), "{p:?}");
        }
    }

    /// Nor does what was chosen for typing at the end of a line, without anything typed there (found by the fuzzer):
    /// Add to Style there took the ruler from the paragraph style that had the number by then.
    #[test]
    fn what_was_chosen_for_typing_forgets_a_deleted_style() {
        let mut s = Session::new(ScreenMetrics::default());
        s.type_text("alpha\rbravo");
        s.select(Selection::caret(Position::new(0, 5)));
        s.new_character_style();
        s.style(StyleCommand::Bold);
        s.key("Return").unwrap();
        let made = s.typing_format().style;
        assert_ne!(made, 0);
        s.style(StyleCommand::Italic);
        s.select(Selection::caret(Position::new(1, 0)));
        assert_eq!(s.story.paragraphs[0].held().iter().map(|(_, f)| f.style).collect::<Vec<_>>(), [made]);
        s.edit_delete_style();
        s.select_listed_style(made);
        s.delete_listed_style();
        s.key("Return").unwrap();
        s.new_paragraph_style();
        s.key("Return").unwrap();
        assert_eq!(s.styles().get(made).map(|s| s.kind), Some(StyleKind::Paragraph));
        s.select(Selection::caret(Position::new(0, 5)));
        assert_eq!((s.typing_format().style, s.typing_format().italic), (0, true));
        s.add_to_style();
        assert!(s.styles().get(made).unwrap().para.is_some());

        // And while the insertion point is still there.
        s.new_character_style();
        s.key("Return").unwrap();
        let made = s.typing_format().style;
        assert!(made != 0 && s.typing.is_some());
        s.edit_delete_style();
        s.select_listed_style(made);
        s.delete_listed_style();
        s.type_text("!");
        assert!(s.story.paragraphs[0].runs().iter().all(|r| r.format.style == 0));
    }

    /// A copied table's cells name Body Style once the style of their text is deleted, as those in the
    /// document do (ST9 delstyle).
    #[test]
    fn copied_cells_name_a_style_after_theirs_is_deleted() {
        let mut s = Session::new(ScreenMetrics::default());
        s.insert_table_with(1, 2, 1);
        s.select(Selection::caret(Position::new(0, 0)));
        s.new_paragraph_style();
        s.key("Return").unwrap();
        let made = s.shown_ruler().style;
        assert!(made > style::TABLE, "{made}");
        let Part::Cell(..) = s.target else { panic!("{:?}", s.target) };
        s.retarget(Part::Body);
        s.key("alt+a").unwrap();
        s.key("alt+c").unwrap();
        s.edit_delete_style();
        s.select_listed_style(made);
        s.delete_listed_style();
        s.key("alt+v").unwrap();
        let doc = s.document();
        let tables: Vec<_> = doc.body.paragraphs.iter().filter_map(|p| p.table_before.as_ref()).collect();
        assert!(!tables.is_empty());
        for c in tables.iter().flat_map(|t| &t.cells) {
            assert!(c.story.paragraphs.iter().all(|p| [style::BODY, style::TABLE].contains(&p.format.style)));
        }
        assert_eq!(tables[0].cells[0].story.paragraphs[0].format.style, style::BODY);
    }

    /// Body Style's inch in a cell 94 points wide (T21): chosen there, pasted with a ruler, and left by a
    /// style that is deleted. A pasted ruler does not bring its style along, in the main text neither.
    #[test]
    fn margins_a_cell_has_no_room_for() {
        let margins = |s: &Session<_>| {
            let f = s.shown_ruler();
            (f.style, [f.left_margin, f.first_line, f.right_margin].map(|t| t.0 / 20))
        };
        let mut s = Session::new(ScreenMetrics::default());
        s.copy_ruler();
        s.key("shift+alt+t").unwrap();
        s.key("Return").unwrap();
        assert_eq!(margins(&s), (style::TABLE, [4, 4, 4]));
        s.apply_paragraph_style(style::BODY);
        assert_eq!(margins(&s), (style::BODY, [21, 72, 21]));
        s.undo();
        assert_eq!(margins(&s), (style::TABLE, [4, 4, 4]));
        s.paste_ruler();
        assert_eq!(margins(&s), (style::TABLE, [21, 72, 21]));
        s.undo();
        s.new_paragraph_style();
        s.key("Return").unwrap();
        let made = margins(&s).0;
        assert!(made > style::TABLE);
        s.edit_delete_style();
        s.select_listed_style(made);
        s.delete_listed_style();
        s.key("Return").unwrap();
        assert_eq!(margins(&s), (style::BODY, [21, 72, 21]));
    }

    /// Text pasted in a cell (T21): from the main text it comes without a space before a word, a mark at its
    /// end and a ruler, and the cell's own gives way to its style's; from another cell as everywhere.
    #[test]
    fn text_pasted_in_a_cell() {
        let mut s = Session::new(ScreenMetrics::default());
        s.type_text("alpha bravo");
        s.key("Return").unwrap();
        s.key("shift+alt+t").unwrap();
        s.key("Return").unwrap();
        s.type_text("x");
        s.key("shift+alt+r").unwrap();
        s.key("Tab").unwrap();
        s.type_text("y");
        let cell = |s: &Session<_>, i: usize| {
            let doc = s.document();
            let table = doc.body.paragraphs.iter().find_map(|p| p.table_before.clone()).expect("a table");
            let paragraphs = &table.cells[i].story.paragraphs;
            paragraphs.iter().map(|p| (p.text().to_owned(), p.format.alignment)).collect::<Vec<_>>()
        };
        let copied = |s: &mut Session<_>, whole: bool| {
            let mut clip = s.selected();
            clip.words = !whole;
            if whole {
                clip.story.paragraphs.push(Paragraph::new("", CharFormat::default(), ParaFormat::default()));
            }
            clip
        };
        // "y", from a cell, behind "x": as a word, then as a paragraph with its mark.
        s.key("shift+Left").unwrap();
        let (word, line) = (copied(&mut s, false), copied(&mut s, true));
        s.key("shift+Tab").unwrap();
        s.key("Right").unwrap();
        let right = |text: &str| (text.to_owned(), Alignment::Right);
        s.clipboard = Some(word.clone());
        s.paste();
        assert_eq!(cell(&s, 0), [right("x y")]);
        s.undo();
        s.clipboard = Some(line.clone());
        s.paste();
        assert_eq!(cell(&s, 0), [right("xy"), right("")]);
        s.undo();
        // The same from the main text.
        for mut clip in [word, line] {
            clip.own = style::BODY;
            s.clipboard = Some(clip);
            s.paste();
            assert_eq!(cell(&s, 0), [("xy".to_owned(), Alignment::Left)]);
            s.undo();
            assert_eq!(cell(&s, 0), [right("x")]);
        }
    }

    /// Deleting a style leaves what was changed by hand (T21 gone, gonechar).
    #[test]
    fn a_deleted_style_leaves_what_was_changed_by_hand() {
        let delete = |s: &mut Session<_>, n: u8| {
            s.edit_delete_style();
            s.select_listed_style(n);
            s.delete_listed_style();
            s.key("Return").unwrap();
        };
        let mut s = Session::new(ScreenMetrics::default());
        s.type_text("alpha bravo");
        s.new_paragraph_style();
        s.key("Return").unwrap();
        s.key("alt+a").unwrap();
        s.key("alt+b").unwrap();
        s.key("shift+alt+r").unwrap();
        let made = s.shown_ruler().style;
        assert!(made > style::TABLE);
        delete(&mut s, made);
        let p = s.document().body.paragraphs[0].clone();
        assert_eq!((p.format.style, p.format.alignment), (0, Alignment::Right));
        assert!(p.runs().iter().all(|r| r.format.bold));
        s.key("alt+a").unwrap();
        s.new_character_style();
        s.key("Return").unwrap();
        s.key("alt+i").unwrap();
        let made = s.typing_format().style;
        assert_ne!(made, 0);
        delete(&mut s, made);
        let p = s.document().body.paragraphs[0].clone();
        // The bold had become the new style's own.
        assert!(p.runs().iter().all(|r| r.format.italic && !r.format.bold && r.format.style == 0));
    }

    /// The styles of another document can have a key that one here has: with Import Styles that loses it, with Paste it does not.
    #[test]
    fn one_style_for_each_key() {
        let with = |name: &str, key: u8| {
            let mut s = Session::new(ScreenMetrics::default());
            s.type_text("alpha");
            s.new_paragraph_style();
            s.name_style(name);
            s.style_dialog.as_mut().unwrap().key = key;
            s.key("Return").unwrap();
            s
        };
        let keys = |s: &Session<ScreenMetrics>| {
            let styles = s.styles();
            let mut keys: Vec<_> =
                styles.numbers().filter_map(|n| styles.get(n)).map(|s| (s.name.clone(), s.key)).collect();
            keys.retain(|(name, _)| ["One", "Uno"].contains(&name.as_str()));
            keys
        };
        let mut other = with("One", 0x35);
        let mut s = with("Uno", 0x35);
        s.import_styles(other.styles());
        assert_eq!(keys(&s), [("Uno".to_owned(), 0), ("One".to_owned(), 0x35)]);
        s.undo();
        assert_eq!(keys(&s), [("Uno".to_owned(), 0x35)]);
        other.key("alt+a").unwrap();
        other.copy();
        s.set_clipboard(&other.clipboard().unwrap());
        s.paste();
        assert_eq!(keys(&s), [("Uno".to_owned(), 0x35), ("One".to_owned(), 0)]);
        s.undo();
        s.insert_document(other.document());
        assert_eq!(keys(&s), [("Uno".to_owned(), 0x35), ("One".to_owned(), 0)]);
        // One that nobody has comes along.
        let mut s = with("Uno", 0x36);
        s.set_clipboard(&other.clipboard().unwrap());
        s.paste();
        assert_eq!(keys(&s), [("Uno".to_owned(), 0x36), ("One".to_owned(), 0x35)]);
    }

    /// A style keeps what it had from its base when that is deleted, whatever becomes of the next one.
    #[test]
    fn a_style_keeps_its_look_when_its_base_is_deleted() {
        let mut s = Session::new(ScreenMetrics::default());
        s.type_text("alpha");
        let mut made = Vec::new();
        for size in [18, 0] {
            s.new_paragraph_style();
            s.name_style(["One", "Two"][made.len()]);
            s.choose_base(made.last().copied().unwrap_or(style::BODY));
            if size > 0 {
                s.toggle_affects(1);
                s.size(size);
            }
            s.key("Return").unwrap();
            made.push(s.paragraph_style());
        }
        s.edit_delete_style();
        s.select_listed_style(made[0]);
        s.delete_listed_style();
        s.open_style(style::BODY);
        s.style(StyleCommand::Bold);
        s.key("Return").unwrap();
        let two = s.styles().get(made[1]).unwrap();
        assert_eq!((two.based_on, two.chars.size, two.chars.bold), (style::BODY, 18, true));
        let run = s.document().body.paragraphs[0].format_at(0).clone();
        assert_eq!((run.size, run.bold), (18, true));
    }

    /// A new style whose base has gone when its dialog's OK comes, by whatever a shell let through, is
    /// based on none: not on itself, whose number that is by then. After that a change of the style
    /// went round for ever.
    #[test]
    fn a_base_that_has_gone() {
        let mut s = Session::new(ScreenMetrics::default());
        s.type_text("alpha bravo");
        s.key("alt+a").unwrap();
        let named = |s: &mut Session<_>, name: &str, base: u8| {
            s.new_character_style();
            s.name_style(name);
            s.choose_base(base);
        };
        named(&mut s, "One", 0);
        s.key("Return").unwrap();
        let one = s.typing_format().style;
        named(&mut s, "Two", one);
        assert_eq!(s.style_dialog.as_ref().map(|d| d.based_on), Some(one));
        // A base that the pop-up does not have.
        s.choose_base(style::BODY);
        s.choose_base(99);
        assert_eq!(s.style_dialog.as_ref().map(|d| d.based_on), Some(one));
        s.edit_delete_style();
        s.select_listed_style(one);
        s.delete_listed_style();
        s.key("Return").unwrap();
        let two = s.styles().get(one).unwrap();
        assert_eq!((two.name.as_str(), two.based_on), ("Two", 0));
        s.open_style(one);
        s.style(StyleCommand::Bold);
        s.key("Return").unwrap();
        assert!(s.typing_format().bold);
        // And one that goes while it is edited stays away.
        s.open_style(one);
        s.edit_delete_style();
        s.select_listed_style(one);
        s.delete_listed_style();
        s.key("Return").unwrap();
        assert!(s.styles().get(one).is_none() && s.style_dialog.is_none());
    }

    /// A style that is there gets another base, or none; not itself or one based on it (ST13).
    #[test]
    fn an_edited_style_changes_its_base() {
        let mut s = Session::new(ScreenMetrics::default());
        s.type_text("alpha");
        let mut made = Vec::new();
        for (name, base) in [("One", style::BODY), ("Two", 8), ("Tre", 9)] {
            s.new_paragraph_style();
            s.name_style(name);
            s.choose_base(base);
            s.key("Return").unwrap();
            made.push(s.paragraph_style());
        }
        assert_eq!(made, [8, 9, 10]);
        let depths = |s: &Session<_>| -> Vec<(u8, usize)> {
            s.styles().paragraph_menu().into_iter().filter(|(n, _)| *n > style::TABLE).collect()
        };
        assert_eq!(depths(&s), [(8, 1), (9, 2), (10, 3)]);
        s.open_style(8);
        assert_eq!(s.bases_offered(), [1, 3, 4, 2, 7]);
        for refused in [8, 9, 10] {
            s.choose_base(refused);
        }
        s.choose_next(8);
        assert_eq!(s.style_dialog.as_ref().map(|d| (d.based_on, d.next)), Some((1, 0)));
        s.choose_base(0);
        s.choose_next(10);
        s.key("Return").unwrap();
        assert_eq!(depths(&s), [(8, 0), (9, 1), (10, 2)]);
        // Body Style is based on none, and leaves it alone now.
        s.open_style(style::BODY);
        s.choose_base(8);
        assert!(s.bases_offered().is_empty() && s.style_dialog.as_ref().is_some_and(|d| d.based_on == 0));
        s.size(24);
        s.key("Return").unwrap();
        assert_eq!(s.styles().get(10).unwrap().chars.size, 12);
        // The one after it goes with Delete.
        s.edit_delete_style();
        s.select_listed_style(10);
        s.delete_listed_style();
        assert_eq!(s.styles().get(8).unwrap().next, 0);
    }

    /// The menus and the ruler change the style whose dialog is open in what its boxes check (ES3 hsize, ST5 pbody).
    /// In today's habits they check the box of what they change.
    #[test]
    fn what_is_set_in_a_styles_dialog_is_affected() {
        for habits in [Habits::WriteNow, Habits::Today] {
            let mut s = Session::new(ScreenMetrics::default());
            s.set_habits(habits);
            s.type_text("Alpha");
            s.new_paragraph_style();
            s.name_style("One");
            s.choose_base(style::BODY);
            s.size(18);
            s.change_ruler(crate::ruler::Change::Align(Alignment::Center), crate::ruler::DragKey::None);
            let affects = s.style_dialog.as_ref().unwrap().affects;
            s.key("Return").unwrap();
            let p = &s.document().body.paragraphs[0];
            let looks = (p.runs()[0].format.size, p.format.alignment);
            if habits == Habits::Today {
                assert_eq!(affects, Some((style::affects::SIZE, style::affects::ALIGNMENT)));
                assert_eq!(looks, (18, Alignment::Center));
            } else {
                assert_eq!((affects, looks), (Some((0, 0)), (12, Alignment::Left)));
            }
            // What it does not affect goes on following its base.
            s.open_style(style::BODY);
            s.size(24);
            s.font("Times");
            s.key("Return").unwrap();
            let run = s.document().body.paragraphs[0].runs()[0].format.clone();
            assert_eq!((&*run.font, run.size), ("Times", if habits == Habits::Today { 18 } else { 24 }));
        }
    }

    /// Return behind a paragraph gives the style that its own names for the next one, with what was changed
    /// by hand (ST4, ST13); the new paragraph's mark has it too, and in a cell the paragraph names it.
    #[test]
    fn style_of_the_next_paragraph() {
        let mut s = Session::new(ScreenMetrics::default());
        s.type_text("alpha\rcharlie");
        s.select(Selection::caret(Position::new(0, 5)));
        s.new_paragraph_style();
        s.type_text("One");
        s.size(18);
        s.choose_next(style::HEADER);
        s.key("Return").unwrap();
        s.style(StyleCommand::Bold);
        s.change_ruler(crate::ruler::Change::Align(Alignment::Right), crate::ruler::DragKey::None);
        s.select(Selection::caret(Position::new(0, 5)));
        s.key("Return").unwrap();
        let p = &s.story.paragraphs[1];
        assert_eq!((p.format.style, p.format.alignment), (style::HEADER, Alignment::Right));
        assert_eq!((p.format_at(0).size, p.format_at(0).bold), (12, true));
        assert!(p.mark.as_ref().is_some_and(|m| m.size == 12));
        // Table Style next, in a cell.
        s.open_style(8);
        s.choose_next(style::TABLE);
        s.key("Return").unwrap();
        s.key("alt+Down").unwrap();
        s.insert_table_with(1, 2, 2);
        s.type_text("a");
        s.apply_paragraph_style(8);
        s.key("Right").unwrap();
        s.key("Return").unwrap();
        let Part::Cell(..) = s.target else { panic!("{:?}", s.target) };
        let styles: Vec<u8> = s.story.paragraphs.iter().map(|p| p.format.style).collect();
        assert_eq!(styles, [8, style::TABLE]);
    }

    /// A style of the document's own can get another name, one that no other of its kind has (ST13).
    #[test]
    fn names_of_styles() {
        let mut s = Session::new(ScreenMetrics::default());
        s.type_text("alpha");
        let names = |s: &Session<_>| -> Vec<String> {
            let sheet = s.styles();
            let own = sheet.numbers().filter(|&n| n > style::TABLE);
            own.map(|n| sheet.get(n).unwrap().name.clone()).collect()
        };
        for name in ["One", "Two"] {
            s.new_paragraph_style();
            s.type_text(name);
            s.key("Return").unwrap();
        }
        s.new_paragraph_style();
        s.type_text("One");
        s.key("Return").unwrap();
        assert_eq!(s.alert.as_deref(), Some(STYLE_NAME_TAKEN));
        s.key("Return").unwrap();
        s.key("BackSpace").unwrap();
        s.key("BackSpace").unwrap();
        s.key("BackSpace").unwrap();
        s.key("Return").unwrap();
        assert!(s.style_dialog.is_some() && s.alert.is_none(), "no name");
        s.key("alt+period").unwrap();
        // One of the other kind can have the same name.
        s.key("alt+a").unwrap();
        s.new_character_style();
        s.type_text("One");
        s.key("Return").unwrap();
        s.open_style(8);
        s.type_text("Two");
        s.key("Return").unwrap();
        assert_eq!(s.alert.as_deref(), Some(STYLE_NAME_TAKEN));
        s.key("Return").unwrap();
        s.type_text("Uno");
        s.key("Return").unwrap();
        assert_eq!(names(&s), ["TwoUno", "Two", "One"]);
        // WriteNow's own keep theirs, and a style can be changed under the name it has.
        s.open_style(style::BODY);
        s.type_text("Two");
        s.key("Return").unwrap();
        s.open_style(9);
        s.style(StyleCommand::Bold);
        s.key("Return").unwrap();
        assert_eq!(s.styles().get(style::BODY).unwrap().name, "Body Style");
        assert!(s.alert.is_none() && s.styles().get(9).unwrap().chars.bold);
    }

    /// Styles that both documents have get the bases of the source (ST13 importring), whatever order
    /// they come in and whatever bases they had; two of one name there make no ring here.
    #[test]
    fn imported_bases() {
        let sheet = |styles: &[(&str, u8, u16)]| {
            let mut sheet = StyleSheet::default();
            for &(name, based_on, size) in styles {
                let chars = CharFormat { size, ..CharFormat::default() };
                let style = Style::paragraph(name, &chars, &ParaFormat::default());
                sheet.add(Style { based_on, ..style });
            }
            sheet
        };
        let of = |s: &Session<_>, name: &str| {
            let style = s.styles().0.iter().flatten().find(|s| s.name == name).unwrap().clone();
            (s.styles().get(style.based_on).map_or("", |b| b.name.as_str()).to_owned(), style.chars.size)
        };
        let mut doc = Document::from_text("Alpha", false);
        doc.styles = sheet(&[("Kid", 9, 18), ("Par", 0, 18), ("Own", 9, 18)]);
        let mut s = Session::open(doc, ScreenMetrics::default());
        s.import_styles(&sheet(&[("Kid", 0, 18), ("New", 8, 10), ("Par", 9, 14)]));
        assert_eq!(of(&s, "Kid"), (String::new(), 18));
        assert_eq!(of(&s, "Par"), ("New".into(), 14));
        assert_eq!(of(&s, "New"), ("Kid".into(), 10));
        assert_eq!(of(&s, "Own"), ("Par".into(), 18));
        s.import_styles(&sheet(&[("Kid", 0, 9), ("Kid", 10, 9), ("Par", 8, 9)]));
        assert_eq!(s.styles().paragraph_menu().len(), 9);
        // Nor does one follow itself then, for which 0 stands.
        let mut two = sheet(&[("Kid", 0, 9), ("Kid", 0, 9)]);
        two.get_mut(8).unwrap().next = 9;
        two.get_mut(9).unwrap().next = 8;
        s.import_styles(&two);
        let follows =
            |(n, s): (usize, &Option<Style>)| s.as_ref().is_some_and(|s| usize::from(s.next) == n + 1);
        assert!(!s.styles().0.iter().enumerate().any(follows));
    }

    /// Whatever the style sheet holds, all that can be done with styles ends. (The readers break a ring,
    /// so no document that is opened has one.)
    #[test]
    fn a_ring_of_styles_ends() {
        let mut doc = Document::from_text("Alpha\rBravo\rCharlie", false);
        for based_on in [9, 10, 8, 11, 9, 99] {
            let style = Style::paragraph("Made", &CharFormat::default(), &ParaFormat::default());
            doc.styles.add(Style { based_on, next: 8, ..style });
        }
        doc.styles.get_mut(style::BODY).unwrap().based_on = style::HEADER;
        for number in 1..=13 {
            let mut s = Session::open(doc.clone(), ScreenMetrics::default());
            s.key("alt+a").unwrap();
            s.apply_paragraph_style(number);
            s.open_style(number);
            s.name_style("One");
            s.style(StyleCommand::Bold);
            s.size(24);
            s.key("Return").unwrap();
            s.size(18);
            s.add_to_style();
            s.key("alt+c").unwrap();
            s.key("alt+v").unwrap();
            assert!(s.paragraph_styles_menu().len() <= 11);
            let written = crate::wn_write::write(&s.document(), &ScreenMetrics::default());
            let read = crate::wn::read(&written).unwrap();
            assert_eq!(read.styles.paragraph_menu().len(), 11);
            crate::rtf::to_rtf(&s.document(), &ScreenMetrics::default());
            let mut other = Session::new(ScreenMetrics::default());
            other.import_styles(&doc.styles);
            other.insert_document(doc.clone());
            s.edit_delete_style();
            s.select_listed_style(number);
            s.delete_listed_style();
            s.cancel_style_list();
            s.key("alt+z").unwrap();
        }
    }

    /// Two documents with more styles together than there are numbers: Import Styles… takes what has room.
    #[test]
    fn more_styles_than_numbers() {
        let sheet = |stem: &str, n: u8| {
            let mut sheet = StyleSheet::default();
            for i in 0..n {
                let style = Style::paragraph(
                    &format!("{stem} {i:03}"),
                    &CharFormat::default(),
                    &ParaFormat::default(),
                );
                sheet.add(Style {
                    based_on: if i == 0 { 0 } else { sheet.numbers().last().unwrap() },
                    ..style
                });
            }
            sheet
        };
        let mut doc = Document::from_text("Alpha", false);
        doc.styles = sheet("Here", 200);
        doc.styles.0[7] = None;
        doc.styles.mend_bases();
        let mut s = Session::open(doc, ScreenMetrics::default());
        s.import_styles(&sheet("There", 100));
        let sheet = s.styles();
        assert_eq!((sheet.0.len(), sheet.numbers().count()), (style::MOST_STYLES, style::MOST_STYLES));
        let there = sheet.0.iter().flatten().filter(|s| s.name.starts_with("There")).count();
        assert_eq!(there, style::MOST_STYLES - 7 - 199);
        assert_eq!(sheet.paragraph_menu().len(), style::MOST_STYLES - 2);
    }

    /// Each letter keeps its own format, also the first of a stretch.
    #[test]
    fn change_case_keeps_formats() {
        let mut s = Session::new(ScreenMetrics::default());
        s.type_text("a ");
        s.style(StyleCommand::Bold);
        s.type_text("b");
        s.style(StyleCommand::Plain);
        s.type_text(" c");
        s.key("alt+a").unwrap();
        s.change_case(Case::Upper);
        let p = &s.document().body.paragraphs[0];
        let bold: Vec<(usize, bool)> = p.runs().iter().map(|r| (r.len, r.format.bold)).collect();
        assert_eq!((p.text(), bold), ("A B C", vec![(2, false), (1, true), (2, false)]));
    }

    /// Every program has its own line ends in a text; none of them joins two words.
    #[test]
    fn line_ends_of_a_text() {
        let mut s = Session::new(ScreenMetrics::default());
        s.set_clipboard_text("1\n2\r3\r\n4\u{b}5\u{85}6\u{2028}7\u{2029}8\u{7}");
        s.key("alt+v").unwrap();
        assert_eq!(s.document().body.text(), "1\r2\r3\r4\r5\r6\r7\r8");
    }

    /// Copy, Clear and the alignment's keys are steps; Undo gives the clipboard back as well; a dialog
    /// ends a Typing step (US1, US4).
    #[test]
    fn steps_of_undo() {
        let mut s = Session::new(ScreenMetrics::default());
        let keys =
            |s: &mut Session<ScreenMetrics>, keys: &[&str]| keys.iter().for_each(|k| s.key(k).unwrap());
        s.type_text("Alpha");
        s.end_typing();
        s.type_text(" bravo");
        keys(&mut s, &["alt+z"]);
        assert_eq!(s.document().body.text(), "Alpha");
        keys(&mut s, &["alt+z", "alt+a", "alt+c"]);
        assert_eq!(s.undo_item(), "Undo Copy");
        keys(&mut s, &["shift+super+Left", "alt+c", "alt+z"]);
        assert_eq!(s.clipboard_text().as_deref(), Some("Alpha bravo"));
        s.clear();
        assert_eq!(s.undo_item(), "Undo Clear");
        keys(&mut s, &["alt+z", "alt+shift+c", "alt+shift+r"]);
        assert_eq!(s.document().body.paragraphs[0].format.alignment, Alignment::Right);
        keys(&mut s, &["alt+z"]);
        assert_eq!(s.document().body.paragraphs[0].format.alignment, Alignment::Left);
        assert_eq!(s.undo_item(), "Redo Ruler Change");
    }

    /// F5 and on apply the style that has them, and open it with Option; another style cannot get
    /// the same key (ST12).
    #[test]
    fn function_keys_are_styles_keys() {
        let mut s = Session::new(ScreenMetrics::default());
        s.type_text("Alpha\rBravo");
        s.key("F7").unwrap();
        s.new_paragraph_style();
        s.apply("menu\t293 9 320 91").unwrap();
        s.apply("pick\t265 229 265 452").unwrap();
        s.key("Return").unwrap();
        s.click(80, 70, 1);
        let size = |s: &Session<_>| s.document().body.paragraphs[0].format_at(0).size;
        assert_eq!(size(&s), 12);
        s.key("F7").unwrap();
        assert_eq!(size(&s), 18);
        s.key("super+F7").unwrap();
        assert_eq!(s.style_dialog.as_ref().map(|d| (d.key, d.editing.is_some())), Some((0xe7, true)));
        assert!(s.taken_keys().is_empty());
        s.key("alt+period").unwrap();
        s.new_paragraph_style();
        assert_eq!(s.taken_keys(), [0xe7]);
        s.apply("pick\t265 229 265 452").unwrap();
        assert_eq!(s.style_dialog.as_ref().map(|d| d.key), Some(0));
        s.key("alt+period").unwrap();
        // F1 to F4 are Undo, Cut, Copy and Paste.
        s.key("alt+a").unwrap();
        for (key, text) in
            [("F2", ""), ("F1", "Alpha\rBravo"), ("F3", "Alpha\rBravo"), ("F4", "Alpha\rBravo")]
        {
            s.key(key).unwrap();
            assert_eq!(s.document().body.text(), text, "{key}");
        }
    }

    /// T17, E11, E2 clickredo: ⌘Z from another cell, view or place goes back to the step's, and once
    /// more to where it was chosen.
    #[test]
    fn undo_from_elsewhere() {
        let mut s = Session::new(ScreenMetrics::default());
        s.type_text("Alpha");
        s.insert_footnote();
        s.type_text("One");
        s.show(ViewKind::Document);
        let (there, selection) = (s.document(), s.selection);
        s.undo();
        assert_eq!((s.view_kind, s.undo_item()), (ViewKind::Footnotes, "Redo Typing".to_owned()));
        assert!(!s.story.text().contains("One"));
        s.undo();
        assert_eq!((s.view_kind, s.selection, s.document()), (ViewKind::Document, selection, there));

        let mut s = Session::new(ScreenMetrics::default());
        s.type_text("Alpha");
        s.insert_header_footer(true);
        assert_eq!(s.undo_item(), "Undo Insert");
        s.show(ViewKind::Document);
        s.undo();
        assert_eq!((s.view_kind, s.story.text()), (ViewKind::Document, "Alpha".to_owned()));
        assert_eq!(s.document().footers.len(), Document::default().footers.len());

        let mut s = Session::new(ScreenMetrics::default());
        s.insert_table_with(1, 2, 1);
        s.type_text("a");
        s.key("Tab").unwrap();
        s.type_text("b");
        s.undo();
        let cells = |s: &Session<ScreenMetrics>| -> Vec<String> {
            let doc = s.document();
            let tables = doc.body.paragraphs.iter().filter_map(|p| p.table_before.as_ref());
            tables.flat_map(|t| &t.cells).map(|c| c.story.text()).collect()
        };
        assert_eq!(cells(&s), ["a", ""], "what was typed in the next cell is a step of its own");
        s.key("Tab").unwrap();
        assert_eq!((cells(&s).len(), s.undo_item()), (4, "Undo Duplicate Row".to_owned()));
        s.undo();
        assert_eq!(cells(&s), ["a", ""]);
    }

    /// LD1: what is typed while Tab is held gives tabs their leaders; a held Tab repeats in a cell only.
    #[test]
    fn a_held_tab_gets_a_leader() {
        let mut s = Session::new(ScreenMetrics::default());
        let leaders = |s: &Session<ScreenMetrics>| -> Vec<Option<char>> {
            let doc = s.document();
            let p = &doc.body.paragraphs[0];
            p.text().char_indices().filter(|(_, c)| *c == '\t').map(|(i, _)| p.leader_at(i)).collect()
        };
        s.apply("lead\tperiod minus").unwrap();
        s.apply("type\t.").unwrap();
        assert_eq!((s.story.text(), leaders(&s)), ("\t\t.".to_owned(), vec![Some('.'), Some('-')]));
        assert_eq!((s.count().words, s.count().characters), (0, 2), "Count… passes over them");
        s.key("BackSpace").unwrap();
        s.key("BackSpace").unwrap();
        assert_eq!(leaders(&s), [Some('.')]);
        assert_eq!(s.undo_item(), "Undo Typing");
        s.undo();
        assert_eq!(s.story.text(), "");
        for key in ["Tab", "Tab", "Tab"] {
            s.key(key).unwrap();
            s.tab_held = true;
        }
        assert_eq!(leaders(&s), [None], "it does not repeat");
        s.tab_held = false;
        s.key("Tab").unwrap();
        assert_eq!(leaders(&s), [None, None]);
    }

    /// WP1: a document opens where its window was, or as near as there is something.
    #[test]
    fn a_document_opens_where_it_was() {
        let mut s = Session::new(ScreenMetrics::default());
        s.type_text(&(1..=80).map(|n| format!("Line {n}")).collect::<Vec<_>>().join("\r"));
        s.key("shift+Left").unwrap();
        s.scroll_to(700.0);
        let (doc, at) = (s.document(), s.place());
        let open = |doc: &Document, at: &WindowPlace| {
            let s = Session::open_at(doc.clone(), ScreenMetrics::default(), at);
            assert_eq!(s.document(), *doc, "opening changes nothing");
            s
        };
        assert_eq!(open(&doc, &at).place(), at);
        let scrolled = |scroll: f64| open(&doc, &WindowPlace { scroll, main_scroll: scroll, ..at }).scroll;
        assert_eq!((scrolled(20000.0), scrolled(-100.0)), (3.0 * 802.0 - WINDOW_HEIGHT, 0.0)); // far, minus
        let nowhere = Selection::caret(Position::new(90, 0));
        let opened = open(&doc, &WindowPlace { selection: nowhere, ..at }).place();
        assert_eq!((opened.selection, opened.scroll), (Selection::caret(Position::new(0, 0)), 700.0));
        // The document has no notes to show.
        let notes = WindowPlace { view: ViewKind::Footnotes, part: Part::Footnote(0), scroll: 0.0, ..at };
        let opened = open(&doc, &notes).place();
        assert_eq!((opened.view, opened.part, opened.scroll), (ViewKind::Document, Part::Body, 700.0));

        s.caret(Position::new(3, 0));
        s.insert_header_footer(false);
        s.type_text("Head");
        let (doc, at) = (s.document(), s.place());
        assert_eq!((at.view, at.part, at.main_scroll), (ViewKind::HeaderFooter, Part::Header(1), 700.0));
        let mut again = open(&doc, &at);
        assert_eq!(again.place(), at);
        again.show(ViewKind::Document);
        assert_eq!((again.scroll, again.target), (700.0, Part::Body));
    }

    /// B1 header: Revert to Saved in Header/Footer View, and Undo there.
    #[test]
    fn revert_in_a_header() {
        let mut s = Session::new(ScreenMetrics::default());
        let new = s.document();
        s.type_text("One ");
        s.insert_header_footer(false);
        s.type_text("Two ");
        let (saved, at) = (s.document(), s.main_place());
        s.type_text("Three");
        let changed = s.document();
        s.revert(saved.clone(), at);
        assert_eq!((s.view_kind, s.document()), (ViewKind::HeaderFooter, saved));
        s.undo();
        assert_eq!((s.view_kind, s.document()), (ViewKind::HeaderFooter, changed.clone()));
        // The empty document has no headers to show.
        s.revert(new.clone(), Selection::caret(Position::new(0, 0)));
        assert_eq!((s.view_kind, s.document()), (ViewKind::Document, new));
        s.undo();
        assert_eq!((s.view_kind, s.document()), (ViewKind::HeaderFooter, changed));
    }

    /// Text cut before Revert to Saved brings the style it had, though the saved document has none of that
    /// name, or another one with its number.
    #[test]
    fn copied_text_keeps_its_style_after_revert() {
        for other in [false, true] {
            let mut s = Session::new(ScreenMetrics::default());
            if other {
                s.new_paragraph_style();
                s.name_style("Other");
                s.key("Return").unwrap();
            }
            let saved = s.document();
            let mut s = Session::new(ScreenMetrics::default());
            s.type_text("Alpha\rBravo");
            s.key("alt+a").unwrap();
            s.new_paragraph_style();
            s.name_style("Mine");
            s.size(18);
            s.key("Return").unwrap();
            s.key("alt+x").unwrap();
            s.revert(saved, Selection::caret(Position::new(0, 0)));
            s.type_text("x\r");
            s.paste();
            let doc = s.document();
            let pasted = &doc.body.paragraphs[1];
            assert_eq!((pasted.text(), pasted.format_at(1).size), ("Alpha", 18));
            let style = doc.styles.get(pasted.format.style).expect("a style");
            assert_eq!(style.name, "Mine", "with another there: {other}");
        }
    }

    #[test]
    fn smart_quotes() {
        assert_eq!(smart_quote(None, '"'), '\u{201c}');
        assert_eq!(smart_quote(Some('!'), '"'), '\u{201d}');
        assert_eq!(smart_quote(Some('n'), '\''), '\u{2019}');
        // K9 nested.
        let mut s = Session::new(ScreenMetrics::default());
        s.type_text("\"'a' 'b'\" '\"c\" \"d\"' <\"e\"> \"\"");
        assert_eq!(s.story.paragraphs[0].text(), "“‘a’ ‘b’” ‘“c” “d”’ <“e”> “”");
    }

    /// In today's habits a letter that stands alone has an apostrophe, whichever way its mark curled at first, and so
    /// has a year without its century.
    #[test]
    fn apostrophes() {
        let typed = "'s morgens at 't kind 'n ei, zag 'm (of 'r?) in 's-Hertogenbosch: ''t is goed.' 'stil' 'n' 'k\r'90";
        let text = |habits, typed: &str| {
            let mut s = Session::new(ScreenMetrics::default());
            s.set_habits(habits);
            typed.chars().for_each(|c| s.type_text(&c.to_string()));
            s.document().body.text()
        };
        assert_eq!(
            text(Habits::Today, typed),
            "’s morgens at ’t kind ’n ei, zag ’m (of ’r?) in ’s-Hertogenbosch: ‘’t is goed.’ ‘stil’ ‘n’ ’k\r‘90"
        );
        assert!(text(Habits::WriteNow, typed).starts_with("‘s morgens at ‘t kind"));
        let typed = "de jaren '50, '60-'70 en ('80) '90\r'50 mensen' '1984' '19' '5 '555 '12a '50";
        assert_eq!(
            text(Habits::Today, typed),
            "de jaren ’50, ’60-’70 en (’80) ’90\r’50 mensen’ ‘1984’ ‘19’ ‘5 ‘555 ‘12a ‘50"
        );
        assert!(text(Habits::WriteNow, typed).starts_with("de jaren ‘50, ‘60"));
        // Undo takes back what was typed, and nothing of the mark by itself.
        for (typed, left) in [("de jaren '50 en", "de jaren ’50 "), ("nu 's avonds", "nu ’s ")] {
            let mut s = Session::new(ScreenMetrics::default());
            s.set_habits(Habits::Today);
            typed.chars().for_each(|c| s.type_text(&c.to_string()));
            s.undo();
            assert_eq!(s.document().body.text(), left);
        }
        // Bold as it was, and with straight marks nothing is mended.
        let mut s = Session::new(ScreenMetrics::default());
        s.set_habits(Habits::Today);
        s.key("alt+b").unwrap();
        s.type_text("'s");
        s.key("alt+b").unwrap();
        s.type_text(" ");
        let paragraph = &s.story.paragraphs[0];
        assert_eq!((paragraph.text(), paragraph.format_after(0).bold), ("’s ", true));
        s.straight_quotes = true;
        s.type_text("'s ");
        assert_eq!(s.story.paragraphs[0].text(), "’s 's ");
    }

    /// Replays E1's logs and compares text, rulers' alignment and character formats with the
    /// WriteNow documents it saved.
    #[test]
    fn lab_replay_formats() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        let Ok(entries) = std::fs::read_dir(lab.join("docs/E1")) else { return };
        let mut paths: Vec<_> = entries.flatten().map(|e| e.path()).collect();
        paths.sort();
        let mut failures = Vec::new();
        let mut seen = 0;
        for path in paths.iter().filter(|p| p.extension().is_some_and(|e| e == "log")) {
            let name = path.file_stem().unwrap().to_string_lossy().into_owned();
            let Ok(data) = std::fs::read(path.with_extension("wn")) else { continue };
            let want = crate::wn::read(&data).unwrap();
            let mut session = Session::new(&metrics);
            let log = std::fs::read_to_string(path).unwrap();
            if let Err(e) = log.lines().try_for_each(|line| session.apply(line)) {
                failures.push(format!("E1 {name}: cannot replay {e}"));
                continue;
            }
            let describe = |story: &Story| -> Vec<String> {
                story
                    .paragraphs
                    .iter()
                    .map(|p| {
                        let mut at = 0;
                        let runs: Vec<String> = p
                            .runs()
                            .iter()
                            .map(|r| {
                                let text = &p.text()[at..at + r.len];
                                at += r.len;
                                let f = &r.format;
                                format!(
                                    "{text:?}{}{}",
                                    if f.bold { " bold" } else { "" },
                                    if f.italic { " italic" } else { "" }
                                )
                            })
                            .collect();
                        format!("{:?} {}", p.format.alignment, runs.join(" "))
                    })
                    .collect()
            };
            let (w, g) = (describe(&want.body), describe(&session.story));
            if w != g {
                failures.push(format!("E1 {name}:\n  WriteNow: {w:?}\n  ours:     {g:?}"));
            }
            seen += 1;
        }
        eprintln!("replayed {seen} E1 logs");
        assert!(failures.is_empty(), "{} of {seen} differ:\n{}", failures.len(), failures.join("\n"));
    }

    /// Replays E5's logs (typing, cutting and pasting over text with footnotes and headers), T6's
    /// (footnotes in a table's cells), E11's (Undo from another story or view), US2's (the notes of
    /// cells that go, and Undo), IS1's (notes and headers with text selected) and others, and
    /// compares every story of the document with the one WriteNow saved: text, formats, rulers.
    #[test]
    fn lab_replay_notes() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        let mut paths: Vec<_> = Vec::new();
        for experiment in
            ["E5", "T6", "E11", "US2", "PA1", "HB1", "TH1", "TH2", "SA1", "SA2", "V10", "IS1", "NS1"]
        {
            let Ok(entries) = std::fs::read_dir(lab.join("docs").join(experiment)) else { continue };
            paths.extend(entries.flatten().map(|e| e.path()));
        }
        paths.sort();
        let (mut seen, mut failures) = (0, Vec::new());
        for path in paths.iter().filter(|p| p.extension().is_some_and(|e| e == "log")) {
            let name = path.file_stem().unwrap().to_string_lossy();
            // A double click takes the note's number along (docs/deviations.md). The heights that Page Setup proposes
            // in HB1 setupon are a point less than the bands have.
            if ["word2", "setupon"].contains(&&*name) {
                continue;
            }
            let Ok(data) = std::fs::read(path.with_extension("wn")) else { continue };
            let mut want = crate::wn::read(&data).unwrap();
            with_margins(&mut want);
            let mut session = Session::new(&metrics);
            let log = std::fs::read_to_string(path).unwrap();
            // PA1 opens E10's documents, or pastes in a new one. Some have the day in their text.
            let day = crate::clock::Clock { year: 2026, month: 12, day: 24, hour: 2, minute: 30 };
            session.set_clock(day);
            // Page Setup, while its dialog is open (HB1 setupsame to setupoff, NS1 tallwide to a4tall).
            let mut setup: Option<PageSetup> = None;
            let step = |line: &str| {
                if let Some(s) = &mut setup {
                    match line {
                        "click\t427 159" => std::mem::swap(&mut s.paper.width, &mut s.paper.height),
                        "drag\t385 65 385 99" => {
                            (s.paper.width, s.paper.height) = (Twips(11900), Twips(16840));
                        }
                        "click\t165 264" => s.paper.fixed_bands ^= true,
                        "click\t603 44" => {
                            assert!(session.set_page_setup(*s));
                            setup = None;
                        }
                        _ => return Err(format!("{line} in Page Setup")),
                    }
                    return Ok(());
                }
                let next = match line.split_once('\t') {
                    Some(("opendoc", source)) => {
                        let source = std::fs::read(lab.join("sources/E10").join(source)).unwrap();
                        Session::open(crate::wn::read(&source).unwrap(), &metrics)
                    }
                    Some(("new", _)) => Session::new(&metrics),
                    Some(("key", "alt+shift+u")) => {
                        setup = Some(session.page_setup());
                        return Ok(());
                    }
                    _ => return session.apply(line),
                };
                let clip = std::mem::replace(&mut session, next).clipboard();
                session.set_clock(day);
                assert!(clip.is_none_or(|c| session.set_clipboard(&c)));
                Ok(())
            };
            if let Err(e) = log.lines().try_for_each(step) {
                failures.push(format!("{name}: cannot replay {e}"));
                continue;
            }
            // E11's pictures: ⌘Z shows the story of the step, and here that is the notes or headers.
            let view = match &*name {
                "notedoc" => ViewKind::Footnotes,
                "headdoc" => ViewKind::HeaderFooter,
                _ => session.view_kind,
            };
            assert_eq!(session.view_kind, view, "{name}");
            let got = session.document();
            for w in &mut want.body.paragraphs {
                // The paragraph after a removed table was left with Keep on Same Page set: not
                // copied (docs/deviations.md).
                if matches!(&*name, "row" | "whole" | "totext" | "across" | "gone-main") {
                    w.keep = false;
                }
            }
            // A header or footer that nobody touched has no story in a session.
            let stories = |d: &Document| -> Vec<(String, Story)> {
                let mut out = vec![("body".to_owned(), d.body.clone())];
                for (name, list) in
                    [("header", &d.headers), ("footer", &d.footers), ("footnote", &d.footnotes)]
                {
                    let mut list = list.clone();
                    if list.is_empty() && name != "footnote" {
                        list.push(Story::header_footer());
                    }
                    out.extend(list.into_iter().enumerate().map(|(i, s)| (format!("{name} {i}"), s)));
                }
                out
            };
            let chars = |f: &CharFormat| {
                let CharFormat { font, size, bold, vertical, style, .. } = f;
                format!("{font} {size}{} {vertical:?} {style}", if *bold { " bold" } else { "" })
            };
            // Each paragraph as text: its runs, the places with a format of their own, its mark.
            let shown = |s: &Story| -> Vec<String> {
                let paragraph = |p: &Paragraph| {
                    let runs: Vec<String> =
                        p.runs().iter().map(|r| format!("{}: {}", r.len, chars(&r.format))).collect();
                    let held: Vec<String> =
                        p.held().iter().map(|(at, f)| format!("{at}: {}", chars(f))).collect();
                    let (mark, table) = (p.mark.as_ref().map(chars), p.table_before.is_some());
                    format!("{:?} {runs:?} held {held:?} mark {mark:?} table {table}", p.text())
                };
                s.paragraphs.iter().map(paragraph).collect()
            };
            // The bands: a header with a table in it takes more room (PA1 table-head).
            let bands = |d: &Document| (d.paper.header, d.paper.footer);
            if bands(&want) != bands(&got) {
                failures.push(format!("{name}: WriteNow's {:?}, ours {:?}", bands(&want), bands(&got)));
            }
            // Even and Odd.
            let boxes = |d: &Document| -> Vec<Pages> {
                let bands = [(false, d.headers.len()), (true, d.footers.len())];
                bands.iter().flat_map(|&(footer, n)| (1..n).map(move |i| d.pages(footer, i))).collect()
            };
            if boxes(&want) != boxes(&got) {
                failures.push(format!("{name}: WriteNow's {:?}, ours {:?}", boxes(&want), boxes(&got)));
            }
            let (want, got) = (stories(&want), stories(&got));
            for i in 0..want.len().max(got.len()) {
                let (w, g) = (want.get(i), got.get(i));
                if w != g {
                    let shown = |s: Option<&(String, Story)>| {
                        s.map(|(n, s)| format!("{n} {}", shown(s).join("\n            ")))
                    };
                    let (all_w, all_g) = (format!("{w:?}"), format!("{g:?}"));
                    let (w, g) = (shown(w).unwrap_or_default(), shown(g).unwrap_or_default());
                    if w != g {
                        failures.push(format!("{name}:\n  WriteNow {w}\n  ours     {g}"));
                        continue;
                    }
                    // What `shown` leaves out: rulers, tables. The first difference.
                    let at = all_w.bytes().zip(all_g.bytes()).take_while(|(a, b)| a == b).count();
                    let near = |s: &str| s.chars().skip(at.saturating_sub(120)).take(240).collect::<String>();
                    let (w, g) = (near(&all_w), near(&all_g));
                    failures.push(format!("{name}:\n  WriteNow …{w}…\n  ours     …{g}…"));
                }
            }
            seen += 1;
        }
        assert!(failures.is_empty(), "{} of {seen} differ:\n{}", failures.len(), failures.join("\n"));
    }

    /// Replays a log with the dialogs that are the shell's, Page Setup, Count… and Preferences…, and
    /// gives what the Edit menu's first item says before and after each ⌘Z.
    fn replay_with_dialogs<M: Metrics>(session: &mut Session<M>, log: &str) -> Result<Vec<String>, String> {
        let mut items = Vec::new();
        let mut setup: Option<(PageSetup, &str)> = None;
        let mut other = false; // another dialog
        for line in log.lines() {
            let (command, args) = line.split_once('\t').unwrap_or((line, ""));
            if let Some((new, field)) = &mut setup {
                let paper = &mut new.paper;
                let inches = |args: &str| Twips((args.parse::<f64>().unwrap() * 1440.0).round() as i32);
                match (command, args, *field) {
                    ("click", "427 159", _) => std::mem::swap(&mut paper.width, &mut paper.height),
                    ("click", "165 264", _) => paper.fixed_bands = !paper.fixed_bands,
                    ("click", "264 286", _) => *field = "header",
                    ("click", "528 310", _) => *field = "ruler",
                    ("key", "BackSpace", _) => {}
                    ("type", _, "header") => paper.header = inches(args),
                    ("type", _, "ruler") => paper.ruler = args.parse().unwrap(),
                    ("click", "603 44", _) => {
                        assert!(session.set_page_setup(*new), "{line}");
                        setup = None;
                    }
                    ("key", "alt+period", _) => setup = None,
                    _ => return Err(format!("{line} in Page Setup")),
                }
                continue;
            }
            if other {
                other = !matches!(args, "Return" | "alt+period");
                continue;
            }
            match (command, args) {
                ("key", "alt+shift+u") => {
                    session.end_typing();
                    setup = Some((session.page_setup(), ""));
                }
                ("menu", "91 9 150 219" | "53 9 80 283") => {
                    session.end_typing();
                    other = true;
                }
                // Show Clipboard, closed by ⌘W; Save As; another document.
                ("menu", "91 9 150 267") | ("elsewhere", _) => session.end_typing(),
                // Find, Insert Date/Time…: the keyboard is the dialog's.
                ("key", "alt+f") | ("menu", "135 9 180 155") => {
                    session.end_typing();
                    session.apply(line)?;
                }
                ("key", "alt+w") if !session.find.front => {}
                ("key", "alt+z") => {
                    items.push(session.undo_item());
                    session.apply(line)?;
                    items.push(session.undo_item());
                }
                _ => session.apply(line)?,
            }
        }
        Ok(items)
    }

    /// US1 and US4: the text after each command, ⌘Z and "#", and what the Edit menu says before ⌘Z
    /// (read in the pictures).
    #[test]
    fn lab_undo_steps() {
        const NAMES: [(&str, &[&str]); 18] = [
            ("Allow to Cross Page", &["nallow"]),
            ("Clear", &["nclear"]),
            ("Column Break", &["ncolumn"]),
            ("Copy", &["ncopy", "copymove", "copyredo", "copytwo", "copywindow"]),
            ("Cut", &["copycut"]),
            ("Insert", &["ndate", "nfooter", "npagenum"]),
            ("Insert Table", &["ntable"]),
            ("Keep on Same Page", &["nkeep"]),
            ("Page Break", &["npage"]),
            ("Page Setup", &["nsetup", "setupbands", "setupredo"]),
            ("Ruler Change", &["ncenter", "ncenterright"]),
            ("Size Change", &["nlarger2"]),
            ("Soft Hyphen", &["nhyphen", "jhyphen1", "jhyphen2"]),
            ("Style Change", &["nbold2", "nraise2"]),
            ("Typing", &["ndelstart", "nnothing", "nselall", "nsetuptyping", "sundo", "aligntyped"]),
            ("Typing", &["jbackhyphen", "jbold", "jcenter", "jclear", "jcolumn", "jcopy", "jcut", "jdate"]),
            ("Typing", &["jkeep", "jnote", "jpaste", "copytyped", "finder"]),
            // Where WriteThen differs (docs/deviations.md): WriteNow can undo nothing after Save, Copy
            // Ruler and typing in another document.
            ("", &["saveundo", "copyrulers", "nother", "setupruler"]),
        ];
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        let (mut seen, mut failures) = (0, Vec::new());
        for experiment in ["US1", "US4", "US5"] {
            let Ok(entries) = std::fs::read_dir(lab.join("docs").join(experiment)) else { continue };
            let mut paths: Vec<_> = entries.flatten().map(|e| e.path()).collect();
            paths.sort();
            for path in paths.iter().filter(|p| p.extension().is_some_and(|e| e == "log")) {
                let variant = path.file_stem().unwrap().to_string_lossy();
                let name = format!("{experiment} {variant}");
                let known = NAMES.iter().find(|(_, variants)| variants.contains(&&*variant)).map(|n| n.0);
                let Ok(data) = std::fs::read(path.with_extension("wn")) else { continue };
                if known == Some("") {
                    continue;
                }
                let want = crate::wn::read(&data).unwrap();
                let mut session = Session::new(&metrics);
                session.set_clock(crate::clock::Clock {
                    year: 2026,
                    month: 12,
                    day: 24,
                    hour: 2,
                    minute: 30,
                });
                let mut log = std::fs::read_to_string(path).unwrap();
                if matches!(&*variant, "bsave" | "bwindow") {
                    log = log.replacen('\n', "\nelsewhere\n", 1); // Not in the log.
                }
                seen += 1;
                let items = match replay_with_dialogs(&mut session, &log) {
                    Ok(items) => items,
                    Err(e) => {
                        failures.push(format!("{name}: {e}"));
                        continue;
                    }
                };
                // WriteNow saves a header and footer without text for each kind of page.
                let texts = |d: &Document| {
                    let others = d.footnotes.iter().chain(&d.headers).chain(&d.footers).map(|s| s.text());
                    let others: Vec<_> = others.filter(|t| !t.trim_matches('\r').is_empty()).collect();
                    let rulers: Vec<_> = d.body.paragraphs.iter().map(|p| p.format.clone()).collect();
                    // Not what the printer can reach, which its driver tells.
                    (d.body.text(), others, rulers, Paper { reach: Paper::LETTER.reach, ..d.paper })
                };
                let (got, want) = (texts(&session.document()), texts(&want));
                if got != want {
                    failures.push(format!("{name}: {items:?}\n  WriteNow {want:?}\n  ours     {got:?}"));
                }
                // Those that begin with b were made to see where the typing before ⌘Z starts.
                let step = known.unwrap_or("Typing");
                let first = [format!("Undo {step}"), format!("Redo {step}")];
                // With the ruler in front it has nothing to undo, which only the menu says (US5 keyundo).
                if !items.is_empty() && items[..2] != first && variant != "keyundo" {
                    failures.push(format!("{name}: {items:?} instead of {first:?}"));
                }
            }
        }
        eprintln!("replayed {seen} US1, US4 and US5 logs");
        assert!(failures.is_empty(), "{} of {seen} differ:\n{}", failures.len(), failures.join("\n"));
    }

    /// Replays E3's, E4's and E6's logs (Font, Size and Style menus, keys; empty lines) and
    /// compares every run's full character format with the document WriteNow saved.
    #[test]
    fn lab_replay_char_menus() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        let mut failures = Vec::new();
        let mut seen = 0;
        for experiment in ["E3", "E4", "E6"] {
            let Ok(entries) = std::fs::read_dir(lab.join("docs").join(experiment)) else { continue };
            let mut paths: Vec<_> = entries.flatten().map(|e| e.path()).collect();
            paths.sort();
            for path in paths.iter().filter(|p| p.extension().is_some_and(|e| e == "log")) {
                let name = format!("{experiment} {}", path.file_stem().unwrap().to_string_lossy());
                let Ok(data) = std::fs::read(path.with_extension("wn")) else { continue };
                let want = crate::wn::read(&data).unwrap();
                let mut session = Session::new(&metrics);
                let log = std::fs::read_to_string(path).unwrap();
                if let Err(e) = log.lines().try_for_each(|line| session.apply(line)) {
                    failures.push(format!("{name}: cannot replay {e}"));
                    continue;
                }
                let runs = |story: &Story| -> Vec<(String, CharFormat)> {
                    let mut out: Vec<(String, CharFormat)> = Vec::new();
                    for p in &story.paragraphs {
                        let mut at = 0;
                        if p.text().is_empty() {
                            out.push(("(empty)".to_owned(), p.format_at(0).clone()));
                        }
                        for r in p.runs() {
                            let text = p.text()[at..at + r.len].to_owned();
                            at += r.len;
                            match out.last_mut() {
                                Some(last) if last.1 == r.format => last.0.push_str(&text),
                                _ => out.push((text, r.format.clone())),
                            }
                        }
                        out.push(("\r".to_owned(), p.mark.clone().unwrap_or_default()));
                    }
                    out.into_iter().filter(|(t, _)| !t.is_empty()).collect()
                };
                let (w, g) = (runs(&want.body), runs(&session.story));
                if w != g {
                    failures.push(format!("{name}:\n  WriteNow: {w:?}\n  ours:     {g:?}"));
                }
                let rulers =
                    |story: &Story| story.paragraphs.iter().map(|p| p.format.clone()).collect::<Vec<_>>();
                let (w, g) = (rulers(&want.body), rulers(&session.story));
                // Under study: WriteNow left the second paragraph as it was (E4b looks closer).
                if w != g {
                    failures.push(format!("{name} rulers:\n  WriteNow: {w:?}\n  ours:     {g:?}"));
                }
                seen += 1;
            }
        }
        eprintln!("replayed {seen} E3, E4 and E6 logs");
        assert!(failures.is_empty(), "{} of {seen} differ:\n{}", failures.len(), failures.join("\n"));
    }

    /// C1, C1b and ST3: clicks above the text and inside a selection, replayed from the logs;
    /// the main text must be what WriteNow saved. C1 headertext starts from the document it
    /// opened.
    #[test]
    fn lab_replay_clicks() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        let mut failures = Vec::new();
        let mut seen = 0;
        for experiment in ["C1", "C1b", "K7", "K9", "ST3", "M4"] {
            let Ok(entries) = std::fs::read_dir(lab.join("docs").join(experiment)) else { continue };
            let mut paths: Vec<_> = entries.flatten().map(|e| e.path()).collect();
            paths.sort();
            for path in paths.iter().filter(|p| p.extension().is_some_and(|e| e == "log")) {
                let stem = path.file_stem().unwrap().to_string_lossy().into_owned();
                let name = format!("{experiment} {stem}");
                let Ok(data) = std::fs::read(path.with_extension("wn")) else { continue };
                let want = crate::wn::read(&data).unwrap();
                let log = std::fs::read_to_string(path).unwrap();
                // They do not have how long the pointer was held below or above the window.
                if experiment == "M4" && stem.starts_with("scroll") {
                    continue;
                }
                // M4's logs name the document they opened.
                let opened = log.lines().find_map(|l| l.strip_prefix("opendoc\t"));
                let source = lab.join("sources").join(experiment).join(opened.unwrap_or(&stem));
                let mut session = match std::fs::read(&source) {
                    Ok(d) => Session::open(crate::wn::read(&d).unwrap(), &metrics),
                    Err(_) => Session::new(&metrics),
                };
                let before = session.document().body.text();
                let mut steps = log.lines().filter(|l| !l.starts_with("opendoc"));
                if let Err(e) = steps.try_for_each(|line| session.apply(line)) {
                    failures.push(format!("{name}: cannot replay {e}"));
                    continue;
                }
                let (mut w, mut g) = (want.body.text(), session.document().body.text());
                // WriteNow took thirty letters for signs, which split a word (docs/deviations.md):
                // those between the letters of M4's lines "mm?mm", and "Êle".
                if experiment == "M4" && (stem.starts_with("chars") || stem.starts_with("on")) {
                    let letters = "ÄÅÇÉÑÖÜáàâäãåçéèêëíìîïñóòôöõúùûüßÆØªºæøÀÃÕŒœÿ";
                    let sign = |line: &str| {
                        let c = line.chars().nth(2).unwrap();
                        c.is_alphabetic() && !letters.contains(c) && !"ˆˇ".contains(c)
                    };
                    let line = |(w, before): (&str, &str)| {
                        if sign(before) {
                            assert_ne!(w, "#", "{name}: {before}");
                        }
                        if sign(before) { "#".to_owned() } else { w.to_owned() }
                    };
                    let mut lines: Vec<String> = w.split('\r').zip(before.split('\r')).map(line).collect();
                    // The clicks after the last of on6's lines went on in that.
                    if stem == "on6" {
                        lines.pop();
                        g.truncate(g.rfind('\r').unwrap());
                    }
                    w = lines.join("\r");
                }
                let w = w.replace("Ê#le", "#Êle");
                if w != g {
                    failures.push(format!("{name}: WriteNow {w:?}, ours {g:?}"));
                }
                seen += 1;
            }
        }
        eprintln!("replayed {seen} C1, C1b, K7, K9, ST3 and M4 logs");
        assert!(failures.is_empty(), "{} of {seen} differ:\n{}", failures.len(), failures.join("\n"));
    }

    /// ST1, ST2, CS1: paragraph and character styles applied and made, replayed from the logs;
    /// the text's formats (with their character styles), the rulers (with their styles) and the
    /// style sheet must be what WriteNow saved.
    #[test]
    fn lab_replay_styles() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        let mut failures = Vec::new();
        let mut seen = 0;
        for experiment in [
            "ST1", "ST2", "CS1", "ES1", "ES2", "ES3", "ES4", "ST4", "ST4b", "ST4c", "ST5", "ST7", "ST8",
            "ST10", "ST12", "ST13", "M3", "D2", "K6", "PR1", "US3", "NS1",
        ] {
            let Ok(entries) = std::fs::read_dir(lab.join("docs").join(experiment)) else { continue };
            let mut paths: Vec<_> = entries.flatten().map(|e| e.path()).collect();
            paths.sort();
            for path in paths.iter().filter(|p| p.extension().is_some_and(|e| e == "log")) {
                let name = format!("{experiment} {}", path.file_stem().unwrap().to_string_lossy());
                // Import Styles… reads another document: see `lab_import_styles`.
                let of_import = ["US3 redo", "US3 order", "US3 kindpara", "US3 kindchar"];
                // The document of ST13 ringfile is made of another's, and the other two have two.
                let of_two = ["ST13 ringfile", "ST13 pastekey", "ST13 insertkey"].contains(&&*name);
                // `lab_replay_notes` has Page Setup too.
                let of_setup = ["NS1 tallwide", "NS1 widetall", "NS1 a4tall"].contains(&&*name);
                if name.contains("import") || of_import.contains(&&*name) || of_two || of_setup {
                    continue;
                }
                let Ok(data) = std::fs::read(path.with_extension("wn")) else { continue };
                let want = crate::wn::read(&data).unwrap();
                let mut session = Session::new(&metrics);
                session.drop_changes = experiment == "PR1" && name != "PR1 on";
                let log = std::fs::read_to_string(path).unwrap();
                if let Err(e) = log.lines().try_for_each(|line| session.apply(line)) {
                    failures.push(format!("{name}: cannot replay {e}"));
                    continue;
                }
                let got = session.document();
                let paragraphs = |story: &Story| -> Vec<String> {
                    story
                        .paragraphs
                        .iter()
                        .map(|p| {
                            let mut at = 0;
                            let runs: Vec<String> = p
                                .runs()
                                .iter()
                                .filter(|r| r.len > 0)
                                .map(|r| {
                                    let text = &p.text()[at..at + r.len];
                                    at += r.len;
                                    format!(
                                        "{text:?} {} {} {:+}{}{} style {}",
                                        r.format.font,
                                        r.format.size,
                                        r.format.vertical.shift(),
                                        if r.format.bold { " bold" } else { "" },
                                        if r.format.italic { " italic" } else { "" },
                                        r.format.style
                                    )
                                })
                                .collect();
                            format!("{:?} {}", p.format, runs.join(", "))
                        })
                        .collect()
                };
                // The first header and footer, which a session leaves out while nothing changed
                // them, and how high they are.
                let band = |list: &[Story], height: Twips| -> Vec<String> {
                    let first = list.first().cloned().unwrap_or_else(Story::header_footer);
                    let mut out = paragraphs(&first);
                    out.push(format!("{height:?} high"));
                    out
                };
                let all = |doc: &Document| -> Vec<String> {
                    let mut out: Vec<String> =
                        std::iter::once(&doc.body).chain(&doc.footnotes).flat_map(paragraphs).collect();
                    out.extend(band(&doc.headers, doc.paper.header));
                    out.extend(band(&doc.footers, doc.paper.footer));
                    out
                };
                let (w, g) = (all(&want), all(&got));
                if w != g {
                    failures.push(format!("{name}:\n  WriteNow: {w:?}\n  ours:     {g:?}"));
                }
                // The last two bytes of a record's tail are left from memory after an edit
                // (ES1: 03 e6): they do not count.
                let masked = |sheet: &StyleSheet| {
                    let mut sheet = sheet.clone();
                    for s in sheet.0.iter_mut().flatten() {
                        s.tail[4..].fill(0);
                    }
                    sheet
                };
                let (want_styles, got_styles) = (masked(&want.styles), masked(&got.styles));
                if want_styles != got_styles {
                    let (want, got) = (&want_styles, &got_styles);
                    let differ: Vec<String> = (0..want.0.len().max(got.0.len()))
                        .filter(|&i| want.0.get(i) != got.0.get(i))
                        .map(|i| {
                            format!(
                                "style {}:\n    WriteNow: {:?}\n    ours:     {:?}",
                                i + 1,
                                want.0.get(i),
                                got.0.get(i)
                            )
                        })
                        .collect();
                    failures.push(format!("{name} styles:\n  {}", differ.join("\n  ")));
                }
                seen += 1;
            }
        }
        eprintln!("replayed {seen} logs of styles and M3");
        assert!(failures.is_empty(), "{} of {seen} differ:\n{}", failures.len(), failures.join("\n"));
    }

    /// ST4 import, ST4b importclash and US3's five, with Undo: the log from "Alpha" on (the source document's steps
    /// before it), then Import Styles… from the source WriteNow saved; the text's formats and
    /// the style sheet as WriteNow saved the document (the tails' left-over bytes aside).
    #[test]
    fn lab_import_styles() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        let mut seen = 0;
        for (experiment, name, source) in [
            ("ST4", "import", "source"),
            ("ST4b", "importclash", "source"),
            ("US3", "import", "import-source"),
            ("US3", "redo", "redo-source"),
            ("US3", "order", "order-source"),
            ("US3", "kindpara", "kindpara-source"),
            ("US3", "kindchar", "kindchar-source"),
            ("ST13", "importring", "source-importring"),
            ("ST13", "importnext", "source-importnext"),
            ("ST13", "importkey", "source-importkey"),
        ] {
            let dir = lab.join("docs").join(experiment);
            let (Ok(log), Ok(want), Ok(source)) = (
                std::fs::read_to_string(dir.join(format!("{name}.log"))),
                std::fs::read(dir.join(format!("{name}.wn"))),
                std::fs::read(dir.join(format!("{source}.wn"))),
            ) else {
                continue;
            };
            let (want, source) = (crate::wn::read(&want).unwrap(), crate::wn::read(&source).unwrap());
            let lines: Vec<&str> = log.lines().collect();
            let from = lines.iter().position(|l| *l == "type\tAlpha").expect("the target's text");
            // Custom ▸ Import Styles… (logged by the harness that opens its dialog).
            let import = lines.iter().position(|l| *l == "menu\t200 9 240 203").expect("Import Styles…");
            let mut session = Session::new(&metrics);
            lines[from..import].iter().try_for_each(|line| session.apply(line)).unwrap();
            // What follows is the dialog's way to the source document.
            session.import_styles(&source.styles);
            assert_eq!(session.undo_item(), "Undo Import Styles"); // US3 import-menu
            let after = lines[import..].iter().filter(|l| ["key\talt+z", "key\talt+5"].contains(l));
            after.for_each(|line| session.apply(line).unwrap());
            let got = session.document();
            let formats = |story: &Story| -> Vec<(ParaFormat, Vec<CharFormat>)> {
                story
                    .paragraphs
                    .iter()
                    .map(|p| (p.format.clone(), p.runs().iter().map(|r| r.format.clone()).collect()))
                    .collect()
            };
            assert_eq!(formats(&got.body), formats(&want.body), "{experiment} {name}");
            let masked = |sheet: &StyleSheet| {
                let mut sheet = sheet.clone();
                for s in sheet.0.iter_mut().flatten() {
                    s.tail[4..].fill(0);
                }
                sheet
            };
            let (w, g) = (masked(&want.styles), masked(&got.styles));
            for i in 0..w.0.len().max(g.0.len()) {
                assert_eq!(g.0.get(i), w.0.get(i), "{experiment} {name}: style {}", i + 1);
            }
            seen += 1;
        }
        eprintln!("imported styles in {seen} documents");
    }

    /// Replays E10's logs: paragraphs copied and pasted in the document they are from or in
    /// another one, and compares the main text and the styles with what WriteNow saved.
    #[test]
    fn lab_replay_paste() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        let Ok(entries) = std::fs::read_dir(lab.join("docs/E10")) else { return };
        let mut paths: Vec<_> = entries.flatten().map(|e| e.path()).collect();
        paths.sort();
        let (mut seen, mut failures) = (0, Vec::new());
        for path in paths.iter().filter(|p| p.extension().is_some_and(|e| e == "log")) {
            let name = path.file_stem().unwrap().to_string_lossy();
            let Ok(data) = std::fs::read(path.with_extension("wn")) else { continue };
            let want = crate::wn::read(&data).unwrap();
            let mut session = Session::new(&metrics);
            let log = std::fs::read_to_string(path).unwrap();
            // The window of a new document stood 10 pixels lower when that of "rulers" was open,
            // and the click before "yankee" came above its text.
            let lower = log.starts_with("opendoc\trulers");
            let log = if lower { log.replace("click\t107 72", "click\t107 62") } else { log };
            for line in log.lines() {
                let next = match line.split_once('\t') {
                    Some(("opendoc", source)) => {
                        let source = std::fs::read(lab.join("sources/E10").join(source)).unwrap();
                        Session::open(crate::wn::read(&source).unwrap(), &metrics)
                    }
                    Some(("new", _)) => Session::new(&metrics),
                    _ => {
                        session.apply(line).unwrap();
                        continue;
                    }
                };
                let clip = std::mem::replace(&mut session, next).clipboard();
                assert!(clip.is_none_or(|c| session.set_clipboard(&c)));
            }
            let got = session.document();
            let shown = |d: &Document| -> Vec<String> {
                let runs = |p: &Paragraph| {
                    let run = |r: &crate::document::Run| {
                        format!("{} {} {} {}", r.len, r.format.size, r.format.bold, r.format.style)
                    };
                    p.runs().iter().map(run).collect::<Vec<_>>().join(", ")
                };
                let paragraph = |p: &Paragraph| {
                    let f = &p.format;
                    let kept = (f.style, f.alignment, f.left_margin.0, p.break_before, p.keep);
                    let mark = p.mark.as_ref().map(|m| (m.size, m.bold, m.style));
                    format!("{:?} [{}] {kept:?} mark {mark:?}", p.text(), runs(p))
                };
                let styles = d.styles.numbers().skip(7).filter_map(|n| d.styles.get(n));
                let styles = styles.map(|s| format!("{} {:?} {}", s.name, s.kind, s.chars.size));
                d.body.paragraphs.iter().map(paragraph).chain(styles).collect()
            };
            let (want, got) = (shown(&want), shown(&got));
            if want != got {
                let lines = |l: &[String]| l.join("\n            ");
                failures.push(format!("{name}:\n  WriteNow {}\n  ours     {}", lines(&want), lines(&got)));
            }
            seen += 1;
        }
        eprintln!("replayed {seen} E10 logs");
        assert!(failures.is_empty(), "{} of {seen} differ:\n{}", failures.len(), failures.join("\n"));
    }

    /// Replays K5's logs and compares where the window's lines and the insertion point are after
    /// each step with the pictures, as `seen.txt` has them: the variant, the step, the lines of
    /// the log it took so far, then the lines' numbers and the insertion point with their y.
    #[test]
    fn lab_replay_scrolling() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        let Ok(seen) = std::fs::read_to_string(lab.join("docs/K5/seen.txt")) else { return };
        let (mut steps, mut failures) = (0, Vec::new());
        let mut session = Session::new(&metrics);
        let (mut name, mut log, mut done) = (String::new(), Vec::new(), 0);
        for picture in seen.lines() {
            let mut words = picture.split(' ');
            let variant = words.next().unwrap();
            let step: usize = words.next().unwrap().parse().unwrap();
            let upto: usize = words.next().unwrap().parse().unwrap();
            if variant != name {
                let text = std::fs::read_to_string(lab.join(format!("docs/K5/{variant}.log"))).unwrap();
                log = text.lines().map(str::to_owned).collect();
                (name, done) = (variant.to_owned(), 0);
                session = if log[0].starts_with("new") {
                    Session::new(&metrics)
                } else {
                    let source = std::fs::read(lab.join("sources/K4/long")).unwrap();
                    Session::open(crate::wn::read(&source).unwrap(), &metrics)
                };
            }
            for line in &log[done + 1..=upto] {
                // The scroll bar is the shell's: a click on it scrolls as the keys do, or a line.
                match line.as_str() {
                    "click\t621 480" => session.key("Page_Down").unwrap(),
                    "click\t621 80" => session.key("Page_Up").unwrap(),
                    "click\t621 574" => session.scroll_to(session.scroll + SCROLL_STEP),
                    "click\t621 67" => session.scroll_to(session.scroll - SCROLL_STEP),
                    line => session.apply(line).unwrap(),
                }
            }
            done = upto;
            let view = session.view();
            let on_screen = |y: f64| y - session.scroll + f64::from(CONTENT_TOP);
            let mut ours: Vec<String> = view
                .lines
                .iter()
                .filter_map(|l| {
                    let text: String = l.pieces.iter().map(|p| p.text.as_str()).collect();
                    let number: u32 = text.split("Line ").nth(1)?.get(..2)?.parse().ok()?;
                    Some(format!("{number}:{}", on_screen(l.top) + 3.0))
                })
                .collect();
            ours.extend(view.caret.map(|c| format!("caret:{}", on_screen(c.y))));
            // The edge of a selection can look like an insertion point.
            let shown = |w: &&str| view.caret.is_some() || !w.starts_with("caret");
            let missing: Vec<&str> = words.filter(shown).filter(|w| !ours.iter().any(|o| o == w)).collect();
            if !missing.is_empty() {
                failures.push(format!("{variant} {step}: scroll {} without {missing:?}", session.scroll));
            }
            steps += 1;
        }
        eprintln!("compared {steps} pictures of K5");
        assert!(failures.is_empty(), "{} of {steps} differ:\n{}", failures.len(), failures.join("\n"));
    }

    /// Types what K8 did and compares where the lines are with its pictures (docs/K8/seen.txt: variant,
    /// step, the baselines of the lines with an "x" that show whole).
    #[test]
    fn lab_replay_tall_lines() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        let Ok(seen) = std::fs::read_to_string(lab.join("docs/K8/seen.txt")) else { return };
        let (mut steps, mut failures) = (0, Vec::new());
        let mut session = Session::new(&metrics);
        let lines = |session: &mut Session<_>, n: usize| {
            for _ in 0..n {
                session.type_text("x");
                session.key("Return").unwrap();
            }
        };
        for picture in seen.lines() {
            let mut words = picture.split(' ');
            let (variant, step) = (words.next().unwrap(), words.next().unwrap());
            let number: f64 = variant.trim_start_matches(char::is_alphabetic).parse().unwrap();
            if step == "0" || step == "1" && !variant.starts_with("mid") && !variant.starts_with("back") {
                session = Session::new(&metrics);
                if variant.starts_with(['s', 'm']) {
                    session.size(number as u16);
                } else if !variant.starts_with("down") {
                    let mut spaced = vec!["click\t73 36".to_owned(), "dclick\t405 53".to_owned()];
                    spaced.extend([format!("type\t{number}"), "key\tReturn".to_owned()]);
                    spaced.extend(["click\t400 300".to_owned(), "click\t400 300".to_owned()]);
                    if variant.starts_with('f') {
                        let fixed = ["click\t73 36", "click\t440 53", "click\t400 300", "click\t400 300"];
                        spaced.extend(fixed.map(str::to_owned));
                    }
                    spaced.iter().for_each(|line| session.apply(line).unwrap());
                }
                if variant.starts_with("mid") || variant.starts_with("back") {
                    lines(&mut session, 14);
                    let y = if variant.starts_with("mid") { 200.0 } else { 64.0 + 7.0 * number + 10.0 };
                    session.apply(&format!("click\t300 {y}")).unwrap();
                }
            }
            match variant {
                _ if step == "0" => {}
                "back32" | "back20" => (0..2).for_each(|_| session.key("BackSpace").unwrap()),
                "down24" | "down12" => {
                    session.size(number as u16);
                    session.type_text("x");
                    session.size(36 - number as u16);
                    session.key("Return").unwrap();
                }
                _ => lines(&mut session, 2),
            }
            let ours: Vec<String> = session
                .view()
                .lines
                .iter()
                .filter(|l| l.pieces.iter().any(|p| p.text.starts_with('x')))
                .map(|l| format!("{}", l.top + l.baseline - session.scroll + f64::from(CONTENT_TOP)))
                .collect();
            let missing: Vec<&str> = words.filter(|w| !ours.iter().any(|o| o == w)).collect();
            if !missing.is_empty() {
                failures.push(format!(
                    "{variant} {step}: scroll {} without {missing:?}, but {ours:?}",
                    session.scroll
                ));
            }
            steps += 1;
        }
        eprintln!("compared {steps} pictures of K8");
        assert!(failures.is_empty(), "{} of {steps} differ:\n{}", failures.len(), failures.join("\n"));
    }

    /// The text and the text with line breaks of X1's documents, as WriteNow saved them.
    #[test]
    fn lab_export() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        for name in ["table", "date", "line", "page", "breaks", "hyphen", "quotes"] {
            let read = |end: &str| std::fs::read(lab.join(format!("docs/X1/{name}{end}"))).unwrap();
            let session = Session::open(crate::wn::read(&read(".wn")).unwrap(), &metrics);
            for (end, line_breaks) in [(".txt", false), (".lb.txt", true)] {
                let theirs = crate::mac_roman::decode(&read(end)).replace('\r', "\n");
                assert_eq!(session.export_text(line_breaks), theirs, "{name}{end}");
            }
        }
    }

    /// Replays K4's logs, moves in a document longer than the window and what keeps the
    /// horizontal position, and compares the text with what WriteNow saved.
    #[test]
    fn lab_replay_long() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        let Ok(entries) = std::fs::read_dir(lab.join("docs/K4")) else { return };
        let mut paths: Vec<_> = entries.flatten().map(|e| e.path()).collect();
        paths.sort();
        let (mut seen, mut failures) = (0, Vec::new());
        for path in paths.iter().filter(|p| p.extension().is_some_and(|e| e == "log")) {
            let name = path.file_stem().unwrap().to_string_lossy();
            let Ok(data) = std::fs::read(path.with_extension("wn")) else { continue };
            let texts = |d: Document| -> Vec<String> {
                d.body.paragraphs.iter().map(|p| p.text().to_owned()).collect()
            };
            let want = texts(crate::wn::read(&data).unwrap());
            let log = std::fs::read_to_string(path).unwrap();
            let mut session = if log.starts_with("opendoc") {
                let source = std::fs::read(lab.join("sources/K4/long")).unwrap();
                Session::open(crate::wn::read(&source).unwrap(), &metrics)
            } else {
                Session::new(&metrics)
            };
            let opened = |l: &&str| !l.starts_with("opendoc") && !l.starts_with("new");
            for line in log.lines().filter(opened) {
                session.apply(line).unwrap();
            }
            let got = texts(session.document());
            if got != want {
                let differ: Vec<_> = want.iter().zip(&got).filter(|(a, b)| a != b).take(3).collect();
                failures.push(format!("{name}: {} and {} paragraphs, {differ:?}", want.len(), got.len()));
            }
            seen += 1;
        }
        eprintln!("replayed {seen} K4 logs");
        assert!(failures.is_empty(), "{} of {seen} differ:\n{}", failures.len(), failures.join("\n"));
    }

    /// Replays S1's and S2's logs in the order they ran, with the Find/Replace window's state
    /// carried from one document to the next as WriteNow carries it.
    #[test]
    fn lab_replay_find() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        // Each list ran in one session of WriteNow, whose Find/Replace window keeps its state.
        let runs: [(&str, &[&str]); 6] = [
            (
                "S1",
                &[
                    "start", "twice", "word", "case", "caseword", "back", "backcase", "end", "wrap",
                    "atmatch", "sel", "none", "all", "allword", "allcase", "one", "thenfind", "nosel",
                ],
            ),
            (
                "S2",
                &[
                    "unused",
                    "again",
                    "againback",
                    "againend",
                    "againopen",
                    "overlap",
                    "mismatch",
                    "mismatchf",
                    "middle",
                    "selected",
                    "nothing",
                ],
            ),
            ("S2", &["allback", "empty", "emptyfind", "words", "lines"]),
            ("S2", &["bold", "undo", "notefront", "cell"]),
            ("S2", &["cellbody", "docnote", "docall", "notes"]),
            ("S2", &["header", "quotes", "single"]),
        ];
        let mut failures = Vec::new();
        let mut seen = 0;
        for (experiment, names) in runs {
            let mut window = FindWindow::default();
            for name in names {
                let path = lab.join("docs").join(experiment).join(format!("{name}.log"));
                let Ok(log) = std::fs::read_to_string(&path) else { continue };
                let name = format!("{experiment} {name}");
                let mut session = Session::new(&metrics);
                session.find = FindWindow { front: false, ..window.clone() };
                if let Err(e) = log.lines().try_for_each(|line| session.apply(line)) {
                    failures.push(format!("{name}: cannot replay {e}"));
                    continue;
                }
                let (want, got) = if experiment == "S1" {
                    let Ok(want) = std::fs::read(path.with_extension("txt")) else { continue };
                    (vec![crate::mac_roman::decode(&want)], vec![session.story.text()])
                } else {
                    let Ok(want) = std::fs::read(path.with_extension("wn")) else { continue };
                    (runs_of(&crate::wn::read(&want).unwrap()), runs_of(&session.document()))
                };
                if got != want {
                    failures.push(format!("{name}:\n  WriteNow: {want:?}\n  ours:     {got:?}"));
                }
                window = session.find.clone();
                seen += 1;
            }
        }
        eprintln!("replayed {seen} S1 and S2 logs");
        assert!(seen >= 45, "only {seen} logs");
        assert!(failures.is_empty(), "{} of {seen} differ:\n{}", failures.len(), failures.join("\n"));
    }

    /// Every story of a document, its tables' cells after the story they are in: each paragraph's text and
    /// the lengths of its runs, bold ones marked.
    fn runs_of(doc: &Document) -> Vec<String> {
        let mut stories = Vec::new();
        let bands = doc.headers.iter().skip(1).chain(doc.footers.iter().skip(1));
        for story in std::iter::once(&doc.body).chain(&doc.footnotes).chain(bands) {
            stories.push(story);
            for p in &story.paragraphs {
                stories.extend(p.table_before.iter().flat_map(|t| &t.cells).map(|c| &c.story));
            }
        }
        let paragraph = |p: &Paragraph| {
            let runs: Vec<String> = p
                .runs()
                .iter()
                .map(|r| format!("{}{}", r.len, if r.format.bold { "b" } else { "" }))
                .collect();
            format!("{:?} {}", p.text(), runs.join(" "))
        };
        stories.iter().map(|s| s.paragraphs.iter().map(paragraph).collect::<Vec<_>>().join(" / ")).collect()
    }

    /// Replays S3's logs, each from a window that was not used yet, and compares the documents.
    #[test]
    fn lab_replay_find_everywhere() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        let Ok(logs) = std::fs::read_dir(lab.join("docs/S3")) else { return };
        let mut logs: Vec<_> =
            logs.map(|f| f.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "log")).collect();
        logs.sort();
        let mut failures = Vec::new();
        let mut seen = 0;
        for path in logs {
            let name = path.file_stem().unwrap().to_string_lossy().into_owned();
            // The note stays here (replacing_keeps_notes), and so does the end of a cell (find::tests::signs).
            if ["notein", "notecase", "notefind", "headin", "retcell"].contains(&name.as_str()) {
                continue;
            }
            let want = std::fs::read(path.with_extension("wn"));
            let mut session = match std::fs::read(lab.join("sources/K4/long")) {
                Ok(source) if name == "far" => Session::open(crate::wn::read(&source).unwrap(), &metrics),
                _ => Session::new(&metrics),
            };
            let log = std::fs::read_to_string(&path).unwrap();
            let done = log.lines().try_for_each(|line| {
                let typed = match line {
                    "key\tsuper+s" => "ß",
                    "key\tsuper+q" => "œ",
                    "key\tsuper+shift+5" => "ﬁ",
                    "key\tsuper+space" => "\u{a0}",
                    "key\tsuper+shift+bracketright" => "’",
                    "key\tsuper+backslash" => "«",
                    "key\tsuper+shift+backslash" => "»",
                    "key\tsuper+shift+w" => "„",
                    "key\tsuper+shift+0" => "‚",
                    "key\tEnd" => "",
                    "key\talt+v" if session.find.front => {
                        let text = session.clipboard_text().unwrap_or_default();
                        let text = text.replace('\u{ad}', "").replace('\u{a0}', " ").replace('^', "^^");
                        &text.replace('\t', "^T").replace(['\r', '\n'], "^R")
                    }
                    _ => return session.apply(line).inspect(|()| session.alert = None),
                };
                session.type_text(typed);
                Ok(())
            });
            if let Err(e) = done {
                failures.push(format!("{name}: cannot replay {e}"));
                continue;
            }
            if name == "far" {
                // "Line 10", which was above the window, a quarter of it down.
                let lines = session.view().lines;
                let first = lines.iter().find(|l| l.top >= session.scroll).unwrap();
                assert_eq!(first.pieces[0].text, "Line 02 alpha bravo charlie delta");
            }
            let Ok(want) = want else { continue };
            let (want, got) = (runs_of(&crate::wn::read(&want).unwrap()), runs_of(&session.document()));
            if got != want {
                failures.push(format!("{name}:\n  WriteNow: {want:?}\n  ours:     {got:?}"));
            }
            seen += 1;
        }
        eprintln!("replayed {seen} S3 logs");
        assert!(failures.is_empty(), "{} of {seen} differ:\n{}", failures.len(), failures.join("\n"));
    }

    /// Replays every action log of the keyboard and mouse experiments in the lab and compares
    /// the text with what WriteNow saved.
    #[test]
    fn lab_replay_logs() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        let mut failures = Vec::new();
        let mut unsupported = Vec::new();
        let mut seen = 0;
        for experiment in ["K1", "K2", "K3", "M1", "M2", "E2", "E9"] {
            let Ok(entries) = std::fs::read_dir(lab.join("docs").join(experiment)) else { continue };
            let mut paths: Vec<_> = entries.flatten().map(|e| e.path()).collect();
            paths.sort();
            for path in paths {
                if path.extension().is_none_or(|e| e != "log") {
                    continue;
                }
                let Ok(want) = std::fs::read(path.with_extension("txt")) else { continue };
                let name = format!("{experiment} {}", path.file_stem().unwrap().to_string_lossy());
                let want: String = crate::mac_roman::decode(&want).chars().filter(|&c| c != '\r').collect();
                let mut session = Session::new(&metrics);
                let log = std::fs::read_to_string(&path).unwrap();
                if let Err(e) = log.lines().try_for_each(|line| session.apply(line)) {
                    unsupported.push(format!("{name}: {e}"));
                    continue;
                }
                let got: String = session.story.text().chars().filter(|&c| c != '\r').collect();
                if got != want {
                    failures.push(format!("{name}:\n  WriteNow: {want}\n  ours:     {got}"));
                }
                seen += 1;
            }
        }
        eprintln!("replayed {seen} action logs");
        assert!(seen >= 159, "only {seen} logs replayed");
        assert!(unsupported.is_empty(), "not replayable:\n{}", unsupported.join("\n"));
        assert!(failures.is_empty(), "{} of {seen} differ:\n{}", failures.len(), failures.join("\n"));
    }

    /// Replays LD1's logs, characters typed while Tab is held, and compares the tabs and their
    /// leaders, in cells and headers too, with the documents WriteNow saved. Not the logs that use
    /// what the replay does not know, and the one where Tab repeats.
    #[test]
    fn lab_replay_leaders() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        let shown = |story: &Story| -> String {
            let paragraph = |p: &Paragraph| -> String {
                let leader = |i| p.leader_at(i).map(|l| format!("<{l}>")).unwrap_or_default();
                p.text().char_indices().map(|(i, c)| format!("{c}{}", leader(i))).collect()
            };
            let cells = |p: &Paragraph| -> String {
                let cells = p.table_before.iter().flat_map(|t| &t.cells);
                cells.flat_map(|c| &c.story.paragraphs).map(|p| paragraph(p) + "|").collect()
            };
            story.paragraphs.iter().map(|p| cells(p) + &paragraph(p) + "\n").collect()
        };
        let all = |doc: &Document| -> Vec<String> {
            std::iter::once(&doc.body).chain(doc.headers.iter().skip(1)).map(shown).collect()
        };
        let Ok(entries) = std::fs::read_dir(lab.join("docs/LD1")) else { return };
        let (mut failures, mut seen) = (Vec::new(), 0);
        for path in entries.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "log"))
        {
            let Ok(saved) = std::fs::read(path.with_extension("wn")) else { continue };
            let name = path.file_stem().unwrap().to_string_lossy();
            if matches!(&*name, "count" | "find" | "cellhold" | "holdx") {
                continue;
            }
            let mut session = Session::new(&metrics);
            let log = std::fs::read_to_string(&path).unwrap();
            seen += 1;
            if let Err(e) = log.lines().try_for_each(|line| session.apply(line)) {
                failures.push(format!("{name}: {e}"));
                continue;
            }
            let (want, got) = (all(&crate::wn::read(&saved).unwrap()), all(&session.document()));
            if got != want {
                failures.push(format!("{name}:\n  WriteNow {want:?}\n  ours     {got:?}"));
            }
        }
        eprintln!("replayed {seen} logs with leaders");
        assert!(failures.is_empty(), "of {seen} differ:\n{}", failures.join("\n"));
    }

    /// LD1: where the dots of a tab without a stop stand in the cells of a table, measured in the shots,
    /// and in the main text.
    #[test]
    fn lab_leaders_on_screen() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        let row = |from: i32, to: i32| (from..=to).step_by(15).map(f64::from).collect::<Vec<_>>();
        for (name, want) in [
            ("dot", row(180, 405)),
            ("over", row(120, 120)),
            ("cellopt", row(105, 135)),
            ("cell2", row(195, 225)),
            ("cell3", row(285, 330)),
            ("center", Vec::new()),
        ] {
            let Ok(log) = std::fs::read_to_string(lab.join(format!("docs/LD1/{name}.log"))) else { continue };
            let mut session = Session::new(&metrics);
            log.lines().try_for_each(|line| session.apply(line)).unwrap();
            let view = session.view();
            let drawn = view.lines.iter().flat_map(|l| &l.pieces).flat_map(crate::view::Piece::drawn);
            let dots: Vec<f64> = drawn.filter(|p| p.text == ".").map(|p| p.x).collect();
            assert_eq!(dots, want, "{name}");
        }
    }

    /// Replays the ruler's experiments (R2, R3) and compares each paragraph's ruler and text with the
    /// documents WriteNow saved.
    #[test]
    fn lab_replay_ruler() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        let folder = |name| std::fs::read_dir(lab.join("docs").join(name)).into_iter().flatten().flatten();
        let mut paths: Vec<_> = ["R2", "R3"].into_iter().flat_map(folder).map(|e| e.path()).collect();
        paths.sort();
        let describe = |story: &Story| -> Vec<String> {
            let line = |p: &Paragraph| {
                let f = &p.format;
                let tabs: Vec<_> = f.tabs.iter().map(|t| format!("{} {:?}", t.position.0, t.kind)).collect();
                let margins = (f.left_margin.0, f.first_line.0, f.right_margin.0);
                format!("{:?} {margins:?} {:?} {:?} {tabs:?}", p.text(), f.alignment, f.line_spacing)
            };
            story.paragraphs.iter().map(line).collect()
        };
        let (mut failures, mut seen) = (Vec::new(), 0);
        for path in paths.iter().filter(|p| p.extension().is_some_and(|e| e == "log")) {
            let Ok(saved) = std::fs::read(path.with_extension("wn")) else { continue };
            let name = path.strip_prefix(lab).unwrap().display().to_string();
            let want = describe(&crate::wn::read(&saved).unwrap().body);
            let mut session = Session::new(&metrics);
            let log = std::fs::read_to_string(path).unwrap();
            seen += 1;
            if let Err(e) = log.lines().try_for_each(|line| session.apply(line)) {
                failures.push(format!("{name}: {e}"));
                continue;
            }
            let got = describe(&session.document().body);
            for (w, g) in want.iter().zip(&got).filter(|(w, g)| w != g) {
                failures.push(format!("{name}:\n  WriteNow {w}\n  ours     {g}"));
            }
        }
        eprintln!("replayed {seen} ruler logs");
        assert!(failures.is_empty(), "of {seen} differ:\n{}", failures.join("\n"));
    }

    /// Replays MK1's and MK2's logs (Show Markers, breaks, inserted fields, Keep on Same Page)
    /// and compares the main text's paragraphs, their breaks and keeps with the documents
    /// WriteNow saved. The clock is set to the experiment's day.
    #[test]
    fn lab_replay_markers() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        let mut paths: Vec<_> = ["MK1", "MK2"]
            .iter()
            .filter_map(|e| std::fs::read_dir(lab.join("docs").join(e)).ok())
            .flat_map(|d| d.flatten().map(|e| e.path()))
            .collect();
        paths.sort();
        let describe = |story: &Story| -> Vec<String> {
            story
                .paragraphs
                .iter()
                .map(|p| format!("{:?}{} {:?}", p.break_before, if p.keep { " keep" } else { "" }, p.text()))
                .collect()
        };
        let mut failures = Vec::new();
        let mut seen = 0;
        for path in paths.iter().filter(|p| p.extension().is_some_and(|e| e == "log")) {
            let name = path.display().to_string();
            let Ok(data) = std::fs::read(path.with_extension("wn")) else { continue };
            let want = crate::wn::read(&data).unwrap();
            let mut session = Session::new(&metrics);
            session.set_clock(crate::clock::Clock { year: 2026, month: 12, day: 23, hour: 7, minute: 27 });
            let log = std::fs::read_to_string(path).unwrap();
            if let Err(e) = log.lines().try_for_each(|line| session.apply(line)) {
                failures.push(format!("MK1 {name}: cannot replay {e}"));
                continue;
            }
            let invisibles = name.ends_with("invisibles.log");
            assert!(session.show_markers != invisibles, "{name}: markers shown at the end");
            let (w, g) = (describe(&want.body), describe(&session.document().body));
            if w != g {
                failures.push(format!("MK1 {name}:\n  WriteNow {w:?}\n  ours     {g:?}"));
            }
            seen += 1;
        }
        eprintln!("replayed {seen} MK1 and MK2 logs");
        assert!(failures.is_empty(), "{} of {seen} differ:\n{}", failures.len(), failures.join("\n"));
    }

    /// G1's pictures: a frame, a grey quarter and a line.
    fn lab_picture(name: &str) -> Graphic {
        let (h, w): (u16, u16) = match name {
            "box" => (60, 100),
            "wide" => (40, 600),
            "high" => (300, 200),
            "thin" => (9, 100),
            _ => panic!("no picture {name}"),
        };
        let rect = |t: u16, l: u16, b: u16, r: u16| [t, l, b, r].map(u16::to_be_bytes).concat();
        let mut body = rect(0, 0, h, w);
        body.extend([0x11, 0x01, 0x01, 0, 10]);
        body.extend(rect(0, 0, h, w));
        body.push(0x30);
        body.extend(rect(0, 0, h, w));
        body.push(0x0a);
        body.extend([0xaa, 0x55].repeat(4));
        body.push(0x34);
        body.extend(rect(0, 0, h / 2, w / 2));
        body.push(0x20);
        body.extend(rect(h / 2, w / 2, h - 1, w - 1));
        body.push(0xff);
        let mut pict = (body.len() as u16 + 2).to_be_bytes().to_vec();
        pict.extend(body);
        Graphic::new(w, h, pict)
    }

    /// Replays the experiments with pictures, horizontal lines, Keep on Same Page and raised text
    /// (G1, G2, G3, H1, H2, MK4 to MK7, P21, L8, L9, L10) and compares the main text, its formats, kept
    /// runs and pictures with the documents WriteNow saved.
    #[test]
    fn lab_replay_graphics() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        let mut paths: Vec<_> =
            ["G1", "G2", "G3", "G4", "G5", "H1", "H2", "MK4", "MK5", "MK6", "MK7", "P21", "L8", "L9", "L10"]
                .iter()
                .filter_map(|e| std::fs::read_dir(lab.join("docs").join(e)).ok())
                .flat_map(|d| d.flatten().map(|e| e.path()))
                .collect();
        paths.sort();
        fn describe(story: &Story, out: &mut Vec<String>) {
            for (i, p) in story.paragraphs.iter().enumerate() {
                for cell in p.table_before.iter().flat_map(|t| &t.cells) {
                    out.push(format!("cell {:?}", cell.rect));
                    describe(&cell.story, out);
                }
                // The bytes of a picture differ in how its rows are packed; what it shows does not.
                let picture = |g: &Graphic| {
                    let shown = crate::pict::draw(g.pict()).expect("a picture that can be drawn");
                    let sum = shown.rgba.iter().fold(7u64, |a, &b| a.wrapping_mul(31).wrapping_add(b.into()));
                    format!("{:?} {:?} {}x{} {sum:x}", g.frame(), g.picture(), shown.width, shown.height)
                };
                let runs: Vec<String> = p
                    .runs()
                    .iter()
                    .map(|r| {
                        let f = &r.format;
                        let graphic = r.graphic.as_deref().map(picture);
                        format!("{}:{} {} {:?} {graphic:?}", r.len, f.font, f.size, f.vertical)
                    })
                    .collect();
                let apart = i > 0 && p.starts_block(&story.paragraphs[i - 1]);
                let keep = if p.keep { [" keep", " keep anew"][usize::from(apart)] } else { "" };
                out.push(format!("{:?}{keep} {:?} {runs:?}", p.break_before, p.text()));
            }
        }
        let (mut failures, mut seen) = (Vec::new(), 0);
        for path in paths.iter().filter(|p| p.extension().is_some_and(|e| e == "log")) {
            let name = path.strip_prefix(lab.join("docs")).unwrap().display().to_string();
            let Ok(data) = std::fs::read(path.with_extension("wn")) else { continue };
            let want = crate::wn::read(&data).unwrap();
            let mut session = if name.starts_with("P21") {
                let source = std::fs::read(lab.join("sources/P8/lines100")).unwrap();
                Session::open(crate::wn::read(&source).unwrap(), &metrics)
            } else {
                Session::new(&metrics)
            };
            let log = std::fs::read_to_string(path).unwrap();
            seen += 1;
            let replayed = log.lines().try_for_each(|line| match line.strip_prefix("insert\t") {
                Some(name) => {
                    session.insert_graphic(lab_picture(name));
                    Ok(())
                }
                None => session.apply(line),
            });
            if let Err(e) = replayed {
                failures.push(format!("{name}: cannot replay {e}"));
                continue;
            }
            let (mut w, mut g) = (Vec::new(), Vec::new());
            describe(&want.body, &mut w);
            describe(&session.document().body, &mut g);
            // WriteNow's further fills are its own artwork (graphic.rs): only how many there are.
            let known = match name.as_str() {
                "H2/fills.log" => 2 * usize::from(HorizontalLine::FILLS),
                "H2/morefills.log" => 0,
                _ => usize::MAX,
            };
            assert_eq!(w.len(), g.len(), "{name}");
            w.truncate(known);
            g.truncate(known);
            // Superscript moved Times 12 by 4 points as often as by the 3 that its ascent gives (L8
            // times, L10 times12).
            for line in w.iter_mut().filter(|_| name.contains("/times")) {
                *line = line.replace("Times 12 Superscript(4)", "Times 12 Superscript(3)");
                *line = line.replace("Times 12 Subscript(4)", "Times 12 Subscript(3)");
            }
            if w != g {
                let differ = w.iter().zip(&g).find(|(w, g)| w != g);
                let (a, b) = (w.len(), g.len());
                failures.push(format!("{name}: {a} and {b} paragraphs, first difference {differ:#?}"));
            }
        }
        eprintln!("replayed {seen} logs with pictures, lines and keeps");
        assert!(failures.is_empty(), "{} of {seen} differ:\n{}", failures.len(), failures.join("\n"));
    }

    fn spelling(text: &str) -> Session<ScreenMetrics> {
        let list = "a\nand\nthe\nquick\nbrown\njumps\namps\nimps\nhere\none\ntwo\nthree\nfour\nfox\nrun\n";
        let mut s = Session::new(ScreenMetrics::default());
        s.set_words(Arc::new(Words::parse(list)));
        s.type_text(text);
        s.caret(Position::new(0, 0));
        s.key("alt+e").unwrap();
        s
    }

    fn selected_word(s: &Session<ScreenMetrics>) -> &str {
        let (a, b) = (s.selection.start(), s.selection.end());
        &s.story.paragraphs[a.paragraph].text()[a.offset..b.offset]
    }

    /// The steps of SP3 guess, guessoff, guessundo and guesscap, and SP1 clean.
    #[test]
    fn spelling_guesses() {
        let mut s = spelling("The quikc brown jmps here.");
        assert_eq!((s.spelling.message, s.selection.is_empty()), ("", true));
        s.check_spelling();
        assert_eq!((selected_word(&s), s.spelling.guesses.clone()), ("quikc", vec!["quick".to_owned()]));
        s.use_guess(0);
        assert_eq!((selected_word(&s), s.spelling.guesses.len()), ("jmps", 3));
        s.undo();
        assert_eq!((selected_word(&s), s.undo_item()), ("quikc", "Redo Replace".to_owned()));
        s.undo();
        s.check_spelling();
        s.use_guess(1);
        assert_eq!(selected_word(&s), "amps");
        assert_eq!(s.spelling.message, "No more misspelled words were found.");
        assert_eq!(s.story.paragraphs[0].text(), "The quick brown amps here.");

        let mut s = spelling("The quikc brown jmps here.");
        s.spelling.check_after_replace = false;
        s.check_spelling();
        s.use_guess(0);
        assert_eq!((selected_word(&s), s.spelling.dimmed), ("quick", 1));
        s.use_guess(0);
        s.check_spelling();
        assert_eq!((selected_word(&s), s.spelling.dimmed), ("jmps", 0));

        let mut s = spelling("Quikc and QUIKC run.");
        s.check_spelling();
        s.use_guess(0);
        s.use_guess(0);
        assert_eq!(s.story.paragraphs[0].text(), "Quick and QUICK run.");
    }

    /// In today's habits the command begins with Check, but for one word that is selected.
    #[test]
    fn spelling_begins_at_once() {
        let mut s = spelling("The quikc brown jmps here.");
        s.set_habits(Habits::Today);
        s.close_spelling();
        s.open_spelling();
        assert_eq!((selected_word(&s), s.spelling.guesses.clone()), ("quikc", vec!["quick".to_owned()]));
        assert!(s.checks_next());
        s.open_spelling();
        assert_eq!(selected_word(&s), "jmps");
        // Text typed in its place goes on as text.
        s.type_text("j");
        assert!(!s.checks_next());
        let select = |s: &mut Session<ScreenMetrics>, from, to| {
            s.close_spelling();
            s.select(Selection {
                anchor: Position::new(0, from),
                active: Position::new(0, to),
                goal_x: None,
            });
            s.open_spelling();
        };
        // One word shows its guesses, right as it may be; of more the first that is wrong is found.
        select(&mut s, 10, 15);
        assert_eq!((selected_word(&s), s.spelling.dimmed), ("brown", 1));
        select(&mut s, 0, 15);
        assert_eq!((selected_word(&s), s.spelling.dimmed), ("quikc", 0));
        // Another list of words looks at the same word again, and at nothing where nothing is selected.
        s.look_up_again();
        assert_eq!(selected_word(&s), "quikc");
        s.caret(Position::new(0, 0));
        s.look_up_again();
        assert!(s.selection.is_empty());
    }

    /// The guesses for one word do not take the place of another that was selected since.
    #[test]
    fn spelling_guesses_are_for_their_word() {
        let mut s = spelling("The quikc brown jmps here.");
        s.set_habits(Habits::Today);
        s.check_spelling();
        s.use_guess(0);
        assert_eq!((selected_word(&s), s.spelling.guesses.len()), ("jmps", 3));
        s.undo();
        assert_eq!(selected_word(&s), "quikc");
        s.use_guess(0);
        assert_eq!((selected_word(&s), s.spelling.guesses.clone()), ("quikc", vec!["quick".to_owned()]));
        s.use_guess(0);
        assert_eq!(s.story.paragraphs[0].text(), "The quick brown jmps here.");
        s.select(Selection { anchor: Position::new(0, 0), active: Position::new(0, 15), goal_x: None });
        s.use_guess(0);
        assert_eq!(s.story.paragraphs[0].text(), "The quick brown jmps here.");
    }

    /// Who did not mean to check goes on where the insertion point was, and no word is lost.
    #[test]
    fn spelling_stops_at_once() {
        let end = "The quikc brown jmps here.".len();
        let begun = || {
            let mut s = spelling("The quikc brown jmps here.");
            s.set_habits(Habits::Today);
            s.close_spelling();
            s.caret(Position::new(0, end));
            s.open_spelling();
            assert_eq!((selected_word(&s), s.check_began()), ("quikc", true));
            s
        };
        let text = |s: &Session<ScreenMetrics>| s.story.paragraphs[0].text().to_owned();
        let mut s = begun();
        s.type_text(" And");
        assert_eq!(text(&s), "The quikc brown jmps here. And");
        assert!(!s.check_began() && s.spelling.guesses.is_empty() && s.spelling.open);
        s.undo();
        assert_eq!((text(&s).len(), s.selection), (end, Selection::caret(Position::new(0, end))));
        // These only go back, as does closing the window.
        for key in ["BackSpace", "Delete", "delete-word-left"] {
            let mut s = begun();
            s.key(key).unwrap();
            assert_eq!((text(&s).len(), s.selection.active.offset, s.selection.is_empty()), (end, end, true));
            s.key("BackSpace").unwrap();
            assert_eq!(text(&s).len(), end - 1);
        }
        // What a command puts in the text takes no word's place either.
        let commands: [fn(&mut Session<ScreenMetrics>); 6] = [
            |s| s.insert_break(Break::Page),
            |s| s.insert_horizontal_line(),
            |s| s.insert_table_with(1, 2, 2),
            |s| s.insert_footnote(),
            |s| s.insert_dated("today"),
            |s| s.paste(),
        ];
        for (n, command) in commands.into_iter().enumerate() {
            let mut s = begun();
            s.copy();
            command(&mut s);
            s.show(ViewKind::Document);
            s.retarget(Part::Body);
            assert!(text(&s).starts_with("The quikc brown jmps here."), "{n}: {}", text(&s));
        }
        let mut s = begun();
        s.close_spelling();
        assert_eq!(s.selection, Selection::caret(Position::new(0, end)));
        // Bold that was chosen before is still chosen.
        let mut s = spelling("The quikc");
        s.set_habits(Habits::Today);
        s.close_spelling();
        s.style(StyleCommand::Bold);
        s.open_spelling();
        s.type_text("A");
        assert!(s.story.paragraphs[0].format_at(0).bold);
        // Once something was done, or the word was selected by hand, typing takes its place.
        let found = |s: &Session<ScreenMetrics>| s.selection;
        let mut s = begun();
        s.check_spelling();
        s.type_text("jumps");
        assert_eq!(text(&s), "The quikc brown jumps here.");
        let mut s = begun();
        s.select(found(&s));
        assert!(s.checks_next() && !s.check_began());
        s.type_text("quick");
        assert_eq!(text(&s), "The quick brown jmps here.");
        // With nothing wrong everything stays, also what was selected.
        let mut s = spelling("The quick brown");
        s.set_habits(Habits::Today);
        s.close_spelling();
        let all = Selection { anchor: Position::new(0, 0), active: Position::new(0, 15), goal_x: None };
        for selection in [all, Selection::caret(Position::new(0, 7))] {
            s.close_spelling();
            s.select(selection);
            s.open_spelling();
            assert_eq!((s.selection, s.spelling.message), (selection, NOTHING_WRONG));
            assert!(s.checks_next());
            // Another list that comes in later leaves it so, unless a word is wrong by it.
            s.look_up_again();
            assert_eq!((s.selection, s.spelling.message), (selection, NOTHING_WRONG));
            s.set_words(Arc::new(Words::parse("the\nquick")));
            s.look_up_again();
            assert_eq!(selected_word(&s), "brown");
            s.key("BackSpace").unwrap();
            assert_eq!(s.selection, selection);
            s.set_words(Arc::new(Words::parse("the\nquick\nbrown")));
        }
    }

    /// SP1 ignore, learn, forget, selected and SP3 ignored.
    #[test]
    fn spelling_lists() {
        let mut s = spelling("A quikc fox and a quikc fox jmps.");
        s.check_spelling();
        s.ignore_word();
        assert_eq!(selected_word(&s), "jmps");
        s.ignore_word();
        assert_eq!(s.spelling.message, "No more misspelled words were found.");

        let mut s = spelling("Smorf and smorf SMORF.");
        s.check_spelling();
        assert_eq!((selected_word(&s), s.spelling.message), ("Smorf", "No guesses."));
        s.learn_word();
        assert_eq!(s.spelling.message, "No more misspelled words were found.");
        let learned: Vec<String> = s.learned_words().collect();
        assert_eq!(learned, ["smorf"]);

        let mut s = spelling("Smorf and");
        s.set_learned_words(learned.iter().map(String::as_str));
        s.check_spelling();
        assert_eq!(s.spelling.message, "No more misspelled words were found.");
        s.forget_word();
        assert_eq!((s.spelling.message, s.learned_words().count()), ("", 0));
        s.check_spelling();
        s.check_spelling();
        assert_eq!(selected_word(&s), "Smorf");

        let mut s = spelling("The quikc fox jmps teh");
        s.selection = Selection { anchor: Position::new(0, 14), active: Position::new(0, 18), goal_x: None };
        s.open_spelling();
        assert_eq!(selected_word(&s), "jmps");
        s.check_spelling();
        assert_eq!(selected_word(&s), "teh");
        s.check_spelling();
        assert_eq!(selected_word(&s), "quikc");
    }

    /// SP4: ⌘E with text selected takes the first word that has some of it, right or wrong; a right one
    /// is itself the first of the guesses, dimmed. Forget goes for the list's own words, also in another
    /// document, and Learn takes that back.
    #[test]
    fn spelling_from_a_selection() {
        let at = |a: usize, b: usize| Selection {
            anchor: Position::new(0, a),
            active: Position::new(0, b),
            goal_x: None,
        };
        let mut s = spelling("The brown quikc jmps");
        for selection in [at(0, 15), at(1, 2)] {
            s.selection = selection;
            s.open_spelling();
            assert_eq!((selected_word(&s), s.spelling.dimmed), ("The", 1));
            assert_eq!(s.spelling.guesses[0], "The");
        }
        s.use_guess(0);
        assert_eq!(s.story.paragraphs[0].text(), "The brown quikc jmps");
        // ⌘E once more is Check Next, until something else is selected.
        s.open_spelling();
        assert_eq!((selected_word(&s), s.checks_next()), ("quikc", true));
        s.selection = at(16, 20);
        assert!(!s.checks_next());
        s.open_spelling();
        assert_eq!(selected_word(&s), "jmps");
        s.selection = at(9, 16);
        s.open_spelling();
        assert_eq!((selected_word(&s), s.spelling.guesses.clone()), ("quikc", vec!["quick".to_owned()]));
        s.ignore_word();
        s.close_spelling();
        s.selection = at(10, 15);
        s.open_spelling();
        assert_eq!(
            (s.spelling.guesses.clone(), s.spelling.dimmed),
            (vec!["quikc".into(), "quick".into()], 1)
        );

        let mut s = spelling("The quick fox");
        s.selection = at(4, 4);
        s.forget_word();
        s.check_spelling();
        assert_eq!(selected_word(&s), "quick");
        let kept: Vec<String> = s.learned_words().collect();
        assert_eq!(kept, ["-quick"]);
        let mut other = spelling("The quick fox");
        other.set_learned_words(kept.iter().map(String::as_str));
        other.check_spelling();
        assert_eq!(selected_word(&other), "quick");
        other.learn_word();
        assert_eq!(other.spelling.message, "No more misspelled words were found.");
        assert_eq!(other.learned_words().collect::<Vec<_>>(), ["quick"]);

        let mut s = spelling("quikc");
        s.set_learned_words(["-quick"].into_iter());
        s.check_spelling();
        assert_eq!((s.spelling.guesses.len(), s.spelling.message), (0, "No guesses."));
    }

    /// SP3 stories: from a table's cell to the header, the note, the main text and the cell.
    #[test]
    fn spelling_in_all_stories() {
        let mut s = spelling("");
        s.close_spelling();
        s.type_text("Onne ");
        s.key("shift+alt+h").unwrap();
        s.type_text("Twwo");
        s.show(ViewKind::Document);
        s.key("shift+alt+n").unwrap();
        s.type_text("Threee");
        s.show(ViewKind::Document);
        s.key("alt+Down").unwrap();
        s.key("Return").unwrap();
        s.insert_table_with(1, 2, 2);
        s.type_text("Fourr");
        s.open_spelling();
        let mut seen = Vec::new();
        for _ in 0..5 {
            s.check_spelling();
            seen.push((selected_word(&s).to_owned(), s.view_kind));
        }
        let want = [
            ("Twwo", ViewKind::HeaderFooter),
            ("Threee", ViewKind::Footnotes),
            ("Onne", ViewKind::Document),
            ("Fourr", ViewKind::Document),
            ("Twwo", ViewKind::HeaderFooter),
        ];
        assert_eq!(seen, want.map(|(w, v)| (w.to_owned(), v)));
    }

    /// The first paragraph goes on in the one it is put in, the last one takes the rest of it, and
    /// styles go by their names.
    #[test]
    fn documents_put_in() {
        let mut source = Session::new(ScreenMetrics::default());
        source.type_text("One");
        source.new_paragraph_style();
        source.size(18);
        source.key("Return").unwrap();
        source.caret(Position::new(0, 3));
        source.type_text("\rTwo");
        let mut s = Session::new(ScreenMetrics::default());
        s.type_text("Alpha bravo\rCharlie");
        s.caret(Position::new(0, 5));
        s.insert_document(source.document());
        s.type_text("#");
        let doc = s.document();
        let texts: Vec<_> = doc.body.paragraphs.iter().map(|p| p.text().to_owned()).collect();
        assert_eq!(texts, ["AlphaOne", "Two# bravo", "Charlie"]);
        let formats: Vec<_> =
            doc.body.paragraphs.iter().map(|p| (p.format.style, p.format_at(1).size)).collect();
        assert_eq!(formats, [(0, 12), (8, 18), (0, 12)]);
        assert_eq!(doc.styles.get(8).unwrap().name, "Paragraph Style-1");
        // Here the style has another definition, which the text takes.
        let mut s = Session::new(ScreenMetrics::default());
        s.new_paragraph_style();
        s.size(24);
        s.key("Return").unwrap();
        s.insert_document(source.document());
        let doc = s.document();
        assert_eq!(doc.body.paragraphs[0].format_at(1).size, 24);
        assert_eq!(doc.styles.numbers().count(), 8);
        s.undo();
        assert_eq!(s.document().body.paragraphs[0].text(), "");
    }

    /// The rows of a table from another document are as high as its text needs in the styles here, pasted
    /// or put in.
    #[test]
    fn rows_of_a_table_from_another_document() {
        let mut from = Session::new(ScreenMetrics::default());
        from.type_text("A\tB\rC\tD");
        from.key("alt+a").unwrap();
        from.text_to_table(0);
        from.key("alt+d").unwrap();
        from.key("alt+a").unwrap();
        from.copy();
        for pasted in [true, false] {
            let mut s = Session::new(ScreenMetrics::default());
            s.open_style(style::BODY);
            s.change_ruler(crate::ruler::Change::Space(Twips::points(30)), crate::ruler::DragKey::None);
            s.key("Return").unwrap();
            if pasted {
                assert!(s.set_clipboard(&from.clipboard().unwrap()));
                s.paste();
            } else {
                s.insert_document(from.document());
            }
            let doc = s.document();
            let table = doc.body.paragraphs.iter().find_map(|p| p.table_before.as_deref()).expect("a table");
            let heights = table.cells.iter().map(|c| i32::from(c.rect.bottom - c.rect.top) - 1);
            // A line of 30 points and 6 around it, less the line that two rows share.
            assert_eq!(heights.collect::<Vec<_>>(), [35; 4], "pasted: {pasted}");
        }
    }

    /// PA1 and I1: a table goes into a header, where it shows and prints, and as lines of text into a
    /// cell. Text with a footnote goes into neither a header nor a note, and that is no step.
    #[test]
    fn tables_and_notes_in_a_header() {
        let mut table = Session::new(ScreenMetrics::default());
        table.type_text("A\tB\rC\tD\r");
        table.key("alt+a").unwrap();
        table.text_to_table(0);
        let table = table.document();
        let tables = |s: &Story| s.paragraphs.iter().filter(|p| p.table_before.is_some()).count();
        assert_eq!(tables(&table.body), 1);
        let mut s = Session::new(ScreenMetrics::default());
        s.type_text("Alpha");
        s.key("shift+alt+h").unwrap();
        s.type_text("x");
        s.insert_document(table.clone());
        s.key("alt+d").unwrap();
        let doc = s.document();
        assert_eq!(tables(&doc.headers[1]), 1);
        let printed = crate::print::print(&doc, &ScreenMetrics::default());
        let cells: Vec<_> = printed[0].lines.iter().filter(|l| matches!(l.part, Part::Cell(..))).collect();
        let texts: Vec<_> = cells.iter().map(|l| l.story(&doc).paragraphs[l.paragraph].text()).collect();
        assert_eq!(texts, ["A", "B", "C", "D"]);
        assert!(
            cells.iter().all(|l| l.part.home() == Home::Header(1) && l.top < doc.paper.header.as_points())
        );
        assert!(!s.view().fills.is_empty());

        let mut s = Session::new(ScreenMetrics::default());
        s.type_text("1\t2");
        s.key("alt+a").unwrap();
        s.text_to_table(0);
        s.key("Tab").unwrap();
        s.insert_document(table);
        let doc = s.document();
        let table = doc.body.paragraphs.iter().find_map(|p| p.table_before.as_ref()).unwrap();
        let texts: Vec<_> = table.cells.iter().map(|c| c.story.text()).collect();
        assert_eq!(texts, ["1", "2", "\rA\tB\rC\tD\r", ""]);

        let mut noted = Session::new(ScreenMetrics::default());
        noted.type_text("Alpha");
        noted.key("shift+alt+n").unwrap();
        for view in ["shift+alt+h", "shift+alt+n"] {
            let mut s = Session::new(ScreenMetrics::default());
            s.key(view).unwrap();
            s.type_text("Own");
            let (before, undo) = (s.document(), s.undo_item());
            s.insert_document(noted.document());
            assert_eq!(s.alert.take().as_deref(), Some(MARKERS_ONLY_IN_TEXT));
            assert!(s.document() == before && s.undo_item() == undo);
        }
    }

    /// HB1: the headers' band is as high as the highest header, and gets lower again; Undo and a marker
    /// that goes take it along.
    #[test]
    fn the_headers_band_follows_them() {
        let mut s = Session::new(ScreenMetrics::default());
        s.type_text("Alpha");
        let line = s.layout().paragraphs[0][0].height;
        let lines = |s: &Session<_>| ((s.paper.header.as_points() - 1.0) / line).round();
        assert_eq!(lines(&s), 4.0);
        s.key("shift+alt+h").unwrap();
        s.type_text("\r\r");
        assert_eq!(lines(&s), 6.0);
        s.key("alt+a").unwrap();
        s.type_text("x");
        assert_eq!(lines(&s), 1.0);
        s.undo();
        assert_eq!(lines(&s), 6.0);
        s.undo();
        s.key("alt+d").unwrap();
        s.key("BackSpace").unwrap();
        s.key("Return").unwrap();
        assert_eq!(s.document().body.text(), "Alpha");
        assert_eq!(lines(&s), 4.0);
    }

    /// A document that takes the place of the text with a header brings another header, and its height.
    #[test]
    fn the_headers_band_is_that_of_the_new_header() {
        let made = |header: &str| {
            let mut s = Session::new(ScreenMetrics::default());
            s.set_habits(Habits::Today);
            s.insert_header_footer(false);
            s.key("alt+a").unwrap();
            s.type_text(header);
            s.show(ViewKind::Document);
            s.type_text("Alpha");
            s
        };
        for (before, after) in [("one", "one\rtwo\rthree\rfour\rfive\rsix"), ("one\rtwo\rthree", "one")] {
            let (mut s, other) = (made(before), made(after));
            let had = s.paper.header;
            s.key("alt+a").unwrap();
            s.insert_document(other.document());
            assert_eq!(s.document().headers[1].text(), after);
            assert_eq!(s.paper.header, other.paper.header);
            s.undo();
            assert_eq!(s.paper.header, had);
        }
    }

    /// In WriteNow no header or footer is higher than a quarter of the paper (NS1). In today's habits one of thirteen
    /// lines shows whole.
    #[test]
    fn a_header_of_a_quarter_page() {
        for (habits, lines, points) in
            [(Habits::WriteNow, 11, 193), (Habits::WriteNow, 12, 198), (Habits::Today, 12, 209)]
        {
            let mut s = Session::new(ScreenMetrics::default());
            s.set_habits(habits);
            s.type_text("Alpha");
            s.insert_header_footer(false);
            s.key("alt+a").unwrap();
            s.type_text(&"Head\r".repeat(lines));
            assert_eq!(s.paper.header, Twips::points(points), "{habits:?}, {lines}");
        }
    }

    /// Headers and footers higher than the page leave room for the text in today's habits, on the paper.
    #[test]
    fn a_header_higher_than_the_page_leaves_the_text_on_it() {
        for footer in [false, true] {
            let mut s = Session::new(ScreenMetrics::default());
            s.set_habits(Habits::Today);
            s.type_text("Alpha\rBravo");
            s.insert_header_footer(false);
            s.type_text(&"Head\r".repeat(60));
            s.show(ViewKind::Document);
            if footer {
                s.insert_header_footer(true);
                s.type_text(&"Foot\r".repeat(60));
                s.show(ViewKind::Document);
            }
            let doc = s.document();
            assert!(crate::paginate::PageFrame::of(&doc.paper).has_room());
            let back = crate::wn::read(&crate::wn_write::write(&doc, s.metrics())).expect("a document");
            assert_eq!(back.paper, doc.paper);
            let pages = crate::print::print(&doc, s.metrics());
            let body = pages[0].lines.iter().filter(|l| l.part == Part::Body);
            assert!(body.clone().count() == 2 && body.clone().all(|l| l.top + l.height < 792.0), "{footer}");
            s.undo();
            s.undo();
            assert!(footer || s.paper.header == Paper::LETTER.header);
        }
    }

    /// What a file has of a header as long as a book is what the window has.
    #[test]
    fn a_header_is_no_higher_than_a_file_can_say() {
        let mut s = Session::new(ScreenMetrics::default());
        s.type_text("Alpha");
        s.insert_header_footer(false);
        s.type_text(&"\r".repeat(40));
        s.key("alt+a").unwrap();
        let room = SomeRoom { above: Some(Twips::points(2000)), ..SomeRoom::default() };
        s.change_ruler(crate::ruler::Change::Room(room), crate::ruler::DragKey::None);
        assert!(s.layout().height() > 65_535.0);
        let doc = s.document();
        let back = crate::wn::read(&crate::wn_write::write(&doc, s.metrics())).expect("a document");
        assert_eq!(back.paper, doc.paper);
    }

    /// A text file with lines broken by hand and without (I1 quirks, quirksyes).
    #[test]
    fn text_files() {
        let texts = |breaks| -> Vec<String> {
            let doc = Document::from_text("one\ntwo \r\nthree\r\r\rfour\r", breaks);
            doc.body.paragraphs.iter().map(|p| p.text().to_owned()).collect()
        };
        assert_eq!(texts(false), ["one", "two ", "three", "", "", "four", ""]);
        assert_eq!(texts(true), ["one two three", "", "", "four", ""]);
    }

    /// Replays experiment I1, documents and text files put in with Insert Document, and compares
    /// all stories, their formats and styles with the documents WriteNow saved.
    #[test]
    fn lab_insert_document_i1() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        let Ok(dir) = std::fs::read_dir(lab.join("docs/I1")) else { return };
        let mut paths: Vec<_> = dir.flatten().map(|e| e.path()).collect();
        paths.sort();
        fn describe(name: &str, story: &Story, out: &mut Vec<String>) {
            for p in &story.paragraphs {
                for cell in p.table_before.iter().flat_map(|t| &t.cells) {
                    out.push(format!("{name}: cell {:?}", cell.rect));
                    describe(name, &cell.story, out);
                }
                let mut at = 0;
                let runs = p.runs().iter().map(|r| {
                    at += r.len;
                    format!("{:?} {:?}", &p.text()[at - r.len..at], r.format)
                });
                let runs: Vec<_> = runs.collect();
                out.push(format!("{name}: {:?} {} {:?} {runs:?}", p.break_before, p.keep, p.format));
            }
        }
        let everything = |doc: &Document| {
            let mut out = Vec::new();
            describe("body", &doc.body, &mut out);
            doc.headers.iter().skip(1).for_each(|s| describe("header", s, &mut out));
            doc.footers.iter().skip(1).for_each(|s| describe("footer", s, &mut out));
            doc.footnotes.iter().for_each(|s| describe("note", s, &mut out));
            out.extend(doc.styles.numbers().filter(|&n| n > style::TABLE).filter_map(|n| {
                doc.styles
                    .get(n)
                    .map(|s| format!("style {n} {:?} {} {:?} {:?}", s.name, s.based_on, s.chars, s.para))
            }));
            out
        };
        let (mut failures, mut seen) = (Vec::new(), 0);
        for path in paths.iter().filter(|p| p.extension().is_some_and(|e| e == "log")) {
            let name = path.file_stem().unwrap().to_string_lossy().into_owned();
            let Ok(data) = std::fs::read(path.with_extension("wn")) else { continue };
            let want = crate::wn::read(&data).unwrap();
            let mut session = Session::new(&metrics);
            let log = std::fs::read_to_string(path).unwrap();
            let mut lines = log.lines();
            seen += 1;
            while let Some(line) = lines.next() {
                let Some(source) = line.strip_prefix("insertdoc\t") else {
                    session.apply(line).unwrap_or_else(|e| panic!("{name}: cannot replay {e}"));
                    continue;
                };
                let data = std::fs::read(lab.join("sources/I1").join(source)).unwrap();
                let doc = crate::wn::read(&data).unwrap_or_else(|_| {
                    // The question whether it has line breaks: Return for No, a click on Yes.
                    let breaks = lines.next().is_some_and(|l| l.starts_with("click"));
                    Document::from_text(&crate::mac_roman::decode(&data), breaks)
                });
                session.insert_document(doc);
            }
            session.release();
            let (w, g) = (everything(&want), everything(&session.document()));
            if w != g {
                let differ = w.iter().zip(&g).find(|(w, g)| w != g);
                failures.push(format!("{name}: {} and {} lines, first {differ:#?}", w.len(), g.len()));
            }
        }
        eprintln!("replayed {seen} logs with documents put in");
        assert!(failures.is_empty(), "{} of {seen} differ:\n{}", failures.len(), failures.join("\n"));
    }

    /// A sign of Show Invisibles on the screen: its kind, its left column and its top row.
    type Sign = (char, f64, f64);

    /// Those of each line, in a window that is scrolled so far.
    fn signs<'a>(lines: impl IntoIterator<Item = &'a crate::view::ViewLine>, scroll: f64) -> Vec<Vec<Sign>> {
        use crate::view::Invisible;
        let of = |l: &crate::view::ViewLine| {
            let screen =
                |x: f64, y: f64| (x + f64::from(SCREEN_X), l.top + y - scroll + f64::from(CONTENT_TOP));
            let sign = |i: &Invisible| {
                let (kind, (x, y)) = match *i {
                    Invisible::Space { x, y } => ('s', screen(x, y)),
                    Invisible::Tab { rect } => ('t', screen(rect.x, rect.y)),
                    Invisible::Paragraph { rect } => ('p', screen(rect.x, rect.y)),
                };
                (kind, x, y)
            };
            l.invisibles.iter().map(sign).collect()
        };
        lines.into_iter().map(of).collect()
    }

    /// MK2, MK3: where Show Invisibles' signs lie on the screen, measured in the shots: per
    /// line, each sign's kind, its left column and its top row (the space's dot itself).
    #[test]
    fn lab_invisibles() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        let cases: [(&str, &[&[Sign]]); 5] = [
            ("MK3/tab", &[&[('t', 84.0, 73.0), ('p', 117.0, 68.0)]]),
            (
                "MK3/lines",
                &[&[('s', 82.0, 73.0), ('p', 92.0, 68.0)], &[('p', 74.0, 84.0)], &[('p', 81.0, 100.0)]],
            ),
            (
                "MK3/big",
                &[&[('s', 99.0, 97.0), ('t', 129.0, 97.0), ('p', 166.0, 92.0)], &[('p', 96.0, 137.0)]],
            ),
            (
                "MK2/invisibles",
                &[&[('s', 145.0, 73.0), ('s', 149.0, 73.0), ('p', 152.0, 68.0)], &[('p', 118.0, 84.0)]],
            ),
            ("MK3/both", &[&[('t', 84.0, 73.0), ('s', 129.0, 73.0), ('p', 139.0, 68.0)]]),
        ];
        let mut seen = 0;
        for (name, want) in cases {
            let Ok(log) = std::fs::read_to_string(lab.join("docs").join(format!("{name}.log"))) else {
                continue;
            };
            let mut session = Session::new(&metrics);
            log.lines().try_for_each(|line| session.apply(line)).unwrap();
            assert!(session.show_invisibles, "{name}");
            let view = session.view();
            let got = signs(&view.lines, session.scroll);
            let want: Vec<Vec<Sign>> = want.iter().map(|l| l.to_vec()).collect();
            assert_eq!(got, want, "{name}");
            seen += 1;
        }
        eprintln!("checked the invisibles of {seen} documents");
    }

    /// MK8: the signs in cells, headers and notes, held against the shots as those of `lab_invisibles`: line by line
    /// those in the window of what is not the main text's.
    #[test]
    fn lab_invisibles_elsewhere() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        let arrows = |at: &[(f64, f64)]| at.iter().map(|&(x, y)| vec![('p', x, y)]).collect::<Vec<_>>();
        let line = |y: f64, spaces: &[f64], end: (f64, f64)| {
            spaces.iter().map(|&x| ('s', x, y)).chain([('p', end.0, end.1)]).collect::<Vec<Sign>>()
        };
        let first =
            line(91.0, &[95.0, 121.0, 144.0, 170.0, 190.0, 213.0, 236.0, 259.0, 282.0], (295.0, 86.0));
        let (header, note) = (ViewKind::HeaderFooter, ViewKind::Footnotes);
        let cases: [(&str, ViewKind, f64, Vec<Vec<Sign>>); 5] = [
            (
                "tabbed",
                ViewKind::Document,
                85.0,
                [
                    vec![first, vec![('t', 321.0, 91.0)], line(107.0, &[319.0], (328.0, 102.0))],
                    arrows(&[(86.0, 123.0), (320.0, 123.0)]),
                ]
                .concat(),
            ),
            (
                "headtable",
                header,
                0.0,
                [
                    arrows(&[(308.0, 64.0), (308.0, 80.0), (308.0, 96.0)]),
                    vec![line(117.0, &[307.0], (317.0, 112.0)), line(136.0, &[89.0], (99.0, 131.0))],
                    arrows(&[(314.0, 131.0), (81.0, 152.0), (314.0, 152.0), (308.0, 171.0)]),
                ]
                .concat(),
            ),
            (
                "headtable",
                ViewKind::Document,
                0.0,
                [
                    arrows(&[(308.0, 64.0), (308.0, 80.0), (308.0, 96.0)]),
                    vec![line(117.0, &[307.0], (317.0, 112.0)), line(136.0, &[89.0], (99.0, 131.0))],
                    arrows(&[(314.0, 131.0), (81.0, 152.0), (314.0, 152.0), (308.0, 171.0)]),
                ]
                .concat(),
            ),
            ("note", note, 0.0, vec![line(71.0, &[85.0], (94.0, 66.0))]),
            (
                "first",
                ViewKind::Document,
                0.0,
                arrows(&[(308.0, 64.0), (308.0, 80.0), (308.0, 96.0), (308.0, 112.0)]),
            ),
        ];
        let mut seen = 0;
        for (name, kind, scroll, want) in cases {
            let Ok(data) = std::fs::read(lab.join("docs/MK8").join(format!("{name}.wn"))) else { continue };
            let mut session = Session::open(crate::wn::read(&data).unwrap(), &metrics);
            session.show(kind);
            (session.scroll, session.show_invisibles) = (scroll, true);
            let view = session.window_view();
            // The main text's first line, and the one after the table.
            let main = if name == "tabbed" { vec![68.0, 143.0] } else { Vec::new() };
            let lines = if kind == ViewKind::Document && name != "tabbed" { &[][..] } else { &view.lines };
            let mut got = signs(lines.iter().chain(&view.decorations), session.scroll);
            got.retain(|line| line.iter().all(|&(_, _, y)| (60.0..545.0).contains(&y) && !main.contains(&y)));
            got.sort_by(|a, b| a[0].2.total_cmp(&b[0].2).then(a[0].1.total_cmp(&b[0].1)));
            let mut want = want;
            want.sort_by(|a, b| a[0].2.total_cmp(&b[0].2).then(a[0].1.total_cmp(&b[0].1)));
            assert_eq!(got, want, "{name} {kind:?}");
            seen += 1;
        }
        eprintln!("checked the invisibles of {seen} views with cells, headers and notes");
    }

    /// Nothing is worked out for Show Invisibles while it is off, and then only for the pages in the window.
    #[test]
    fn invisibles_round_text() {
        use crate::view::GuideKind::*;
        let mut s = Session::new(ScreenMetrics::default());
        s.type_text(&"line\r".repeat(150));
        s.key("alt+shift+k").unwrap();
        s.selection = Selection { anchor: Position::new(1, 0), active: Position::new(2, 1), goal_x: None };
        s.key("alt+shift+k").unwrap();
        let kinds = |s: &Session<ScreenMetrics>| -> Vec<_> {
            s.window_view().guides.iter().map(|g| g.kind).collect()
        };
        assert!(kinds(&s).is_empty());
        s.show_invisibles = true;
        s.key("Home").unwrap();
        s.scroll = 0.0;
        // Not those of the last line, far below.
        assert_eq!(kinds(&s), [Edge, Edge, Edge, Edge, Band, Band, KeptFrom, KeptTo]);
        let view = s.window_view();
        let (from, to) = (view.guides[6].rect, view.guides[7].rect);
        assert_eq!((from.y, to.y + to.height), (view.lines[1].top, view.lines[2].top + view.lines[2].height));
        assert_eq!((from.x, from.width), (0.0, 612.0));
        assert!(view.decorations.iter().all(|l| l.invisibles.len() == 1));
        s.show_invisibles = false;
        let view = s.window_view();
        assert!(view.guides.is_empty() && view.decorations.iter().all(|l| l.invisibles.is_empty()));
    }

    /// MK8: what Show Invisibles shows besides the signs, measured in the shots of documents as WriteNow saved
    /// them: for each line in the window its kind, and its first and last black dot on the screen.
    #[test]
    fn lab_invisibles_round_text() {
        use crate::view::{GuideKind, GuideKind::*};
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        type Seen = (GuideKind, [f64; 2], [f64; 2]);
        // Below it are the window's scroll bar and buttons.
        const CONTENT_BOTTOM: f64 = 545.0;
        // Those over a whole page, by their first row.
        let from = |y: f64| (KeptFrom, [4.0, y], [606.0, y]);
        let to = |y: f64| (KeptTo, [4.0, y + 1.0], [606.0, y + 1.0]);
        // Along the first cell of the table.
        let cell = |y: f64| (KeptFrom, [76.0, y], [302.0, y]);
        // The upper one of the printer's edges, and the header's end.
        let above = (Edge, [32.0, 91.0], [582.0, 91.0]);
        let header = |y: f64| (Band, [1.0, y], [609.0, y]);
        let cases: Vec<(&str, f64, Vec<Seen>)> = vec![
            ("MK8/keep", 85.0, vec![from(96.0), to(126.0)]),
            ("MK8/apart", 85.0, vec![from(80.0), to(94.0), from(96.0), to(110.0)]),
            ("MK8/first", 0.0, vec![above, header(124.0), from(149.0), to(163.0)]),
            ("MK8/cells", 85.0, vec![cell(83.0), to(137.0)]),
            ("MK8/typed", 85.0, vec![cell(83.0), to(153.0)]),
            ("MK8/above", 85.0, vec![from(64.0), to(78.0), cell(83.0), to(137.0)]),
            ("MK8/headtable", 0.0, vec![(Edge, [31.0, 91.0], [581.0, 91.0]), header(183.0)]),
            ("MK8/pages", 0.0, vec![above, header(124.0), from(295.0), to(325.0)]),
            (
                "MK8/pages",
                501.0,
                vec![
                    (Edge, [31.0, 319.0], [581.0, 319.0]),
                    (Band, [3.0, 286.0], [611.0, 286.0]),
                    (Edge, [32.0, 392.0], [582.0, 392.0]),
                    header(425.0),
                    from(450.0),
                    to(512.0),
                ],
            ),
            (
                "MK8/columns",
                85.0,
                vec![
                    (KeptFrom, [4.0, 208.0], [302.0, 208.0]),
                    (KeptTo, [4.0, 239.0], [302.0, 239.0]),
                    (KeptFrom, [308.0, 137.0], [606.0, 137.0]),
                    (KeptTo, [308.0, 152.0], [606.0, 152.0]),
                ],
            ),
        ];
        let mut seen = 0;
        for (name, scroll, mut want) in cases {
            let Ok(data) = std::fs::read(lab.join("docs").join(format!("{name}.wn"))) else { continue };
            let mut session = Session::open(crate::wn::read(&data).unwrap(), &metrics);
            session.scroll = scroll;
            assert!(session.window_view().guides.is_empty(), "{name}");
            session.show_invisibles = true;
            let mut sides = Vec::new();
            let mut got: Vec<Seen> = Vec::new();
            for guide in session.window_view().guides {
                let r = guide.rect;
                // The last of the dots that lie `step` apart from the first on.
                let last = |from: f64, end: f64, step: f64| from + ((end - 1.0 - from) / step).floor() * step;
                let (x, y) = (r.x + f64::from(SCREEN_X), r.y - scroll + f64::from(CONTENT_TOP));
                let right = x + r.width;
                let dots = match guide.kind {
                    Edge if r.width == 1.0 => {
                        sides.push((Edge, [x, y], [x, last(y, y + r.height, 2.0)]));
                        continue;
                    }
                    Edge => ([x, y], [last(x, right, 2.0), y]),
                    Band => ([x, y], [last(x, right, 4.0), y]),
                    KeptFrom | KeptTo => {
                        let wide = if guide.kind == KeptFrom { y } else { y + 1.0 };
                        // On the paper at 3 and 5 of every 8.
                        let first = ((r.x - 3.0) / 8.0).ceil() * 8.0 + 3.0;
                        let end = ((r.x + r.width - 6.0) / 8.0).floor() * 8.0 + 5.0;
                        ([first + 1.0, wide], [end + 1.0, wide])
                    }
                };
                // Those of the page's part below or above the window.
                if (f64::from(CONTENT_TOP)..CONTENT_BOTTOM).contains(&dots.0[1]) {
                    got.push((guide.kind, dots.0, dots.1));
                }
            }
            let order = |a: &Seen, b: &Seen| a.1[1].total_cmp(&b.1[1]).then(a.1[0].total_cmp(&b.1[0]));
            got.sort_by(order);
            want.sort_by(order);
            assert_eq!(got, want, "{name} at {scroll}");
            // Beside the text of each page, from corner to corner.
            let page = f64::from(CONTENT_TOP) - scroll;
            let pages = if scroll > 500.0 { vec![page, page + 802.0] } else { vec![page] };
            let odd = if name == "MK8/headtable" { [31.0, 32.0] } else { [32.0, 31.0] };
            let want = pages.iter().flat_map(|page| {
                [(31.0, odd[0]), (582.0, odd[1])]
                    .map(|(x, first)| (Edge, [x, page + first], [x, page + first + 728.0]))
            });
            assert_eq!(sides, want.collect::<Vec<Seen>>(), "{name} at {scroll}");
            seen += 1;
        }
        eprintln!("checked what Show Invisibles shows round the text of {seen} documents");
    }

    /// MK8: where the printer's edges, the header's end and the footer's beginning are with binding margins and on
    /// other paper: the kind of each line in the shots, and the place of its first black dot in the window.
    #[test]
    fn lab_invisibles_on_other_paper() {
        use crate::view::GuideKind::{self, Band, Edge};
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        // The window's width on the lab's screen, and its height as far as the lines were measured.
        let (width, height) = (612.0, 575.0_f64);
        let row = |kind, y: i32, x: i32| (kind, true, x, y);
        let column = |x: i32, y: i32| (Edge, false, x, y);
        let cases = [
            ("bind", 0.0, vec![row(Edge, 91, 2), row(Band, 124, 1), column(546, 91)]),
            (
                "bind",
                501.0,
                vec![
                    row(Band, 286, 3),
                    row(Edge, 319, 1),
                    row(Edge, 392, 2),
                    row(Band, 425, 1),
                    column(546, 60),
                    column(546, 392),
                ],
            ),
            ("alternate", 0.0, vec![row(Edge, 91, 2), row(Band, 124, 1), column(546, 91)]),
            (
                "alternate",
                501.0,
                vec![
                    row(Band, 286, 3),
                    row(Edge, 319, 1),
                    row(Edge, 392, 14),
                    row(Band, 425, 1),
                    column(546, 60),
                    column(13, 393),
                ],
            ),
            ("alternate", 1002.0, vec![column(13, 60)]),
            (
                "alternate",
                1503.0,
                vec![
                    row(Band, 86, 3),
                    row(Edge, 119, 13),
                    row(Edge, 192, 2),
                    row(Band, 225, 1),
                    column(13, 61),
                    column(546, 192),
                ],
            ),
            ("landscape", 0.0, vec![row(Edge, 90, 33), row(Band, 124, 1), column(32, 91)]),
            (
                "landscape",
                501.0,
                vec![
                    row(Band, 106, 3),
                    row(Edge, 140, 32),
                    row(Edge, 211, 33),
                    row(Band, 245, 1),
                    column(32, 60),
                    column(32, 212),
                ],
            ),
            (
                "landscape",
                1002.0,
                vec![
                    row(Band, 227, 3),
                    row(Edge, 261, 32),
                    row(Edge, 332, 33),
                    row(Band, 366, 1),
                    column(32, 61),
                    column(32, 333),
                ],
            ),
            ("a4", 0.0, vec![row(Edge, 91, 30), row(Band, 124, 1), column(29, 92), column(566, 91)]),
            ("a4", 331.0, vec![row(Band, 506, 3), row(Edge, 540, 30), column(29, 61), column(566, 60)]),
            (
                "landpages",
                501.0,
                vec![
                    row(Band, 89, 1),
                    row(Edge, 125, 33),
                    row(Edge, 193, 33),
                    row(Band, 228, 3),
                    column(32, 60),
                    column(32, 194),
                ],
            ),
            (
                "landpages",
                1002.0,
                vec![
                    row(Band, 193, 3),
                    row(Edge, 229, 32),
                    row(Edge, 297, 32),
                    row(Band, 332, 1),
                    column(32, 61),
                    column(32, 297),
                ],
            ),
            ("landpages", 1294.0, vec![row(Band, 506, 1), row(Edge, 542, 33), column(32, 61)]),
            ("hfheight", 0.0, vec![row(Edge, 91, 32), row(Band, 167, 3), column(31, 92), column(582, 91)]),
            ("hfheight", 281.0, vec![row(Band, 535, 1), row(Edge, 539, 31), column(31, 61), column(582, 60)]),
            ("headopen", 0.0, vec![row(Edge, 91, 31), row(Band, 183, 1), column(31, 91), column(582, 92)]),
            ("reduce75", 0.0, vec![row(Edge, 101, 42), row(Band, 124, 1), column(41, 102)]),
            ("reduce75", 501.0, vec![row(Band, 550, 3), row(Edge, 572, 42), column(41, 61)]),
        ];
        let mut seen = 0;
        for (name, scroll, mut want) in cases {
            let Ok(data) = std::fs::read(lab.join("docs/MK8").join(format!("{name}.wn"))) else { continue };
            let mut session = Session::open(crate::wn::read(&data).unwrap(), &metrics);
            (session.scroll, session.show_invisibles) = (scroll, true);
            let mut got = Vec::new();
            for guide in session.window_view().guides {
                let r = guide.rect;
                let (x, y) = (r.x + f64::from(SCREEN_X), r.y - scroll + f64::from(CONTENT_TOP));
                let is_row = r.height == 1.0;
                // Every second row from the first on, as far down as the window begins.
                let above = (f64::from(CONTENT_TOP) - y).max(0.0);
                let y = if is_row { y } else { y + (above / 2.0).ceil() * 2.0 };
                let is_seen = y >= f64::from(CONTENT_TOP) && y < height.min(y + above + r.height);
                if x < width && is_seen {
                    got.push((guide.kind, is_row, x as i32, y as i32));
                }
            }
            let order = |a: &(GuideKind, bool, i32, i32)| (!a.1, a.3, a.2);
            got.sort_by_key(order);
            want.sort_by_key(order);
            assert_eq!(got, want, "{name} at {scroll}");
            seen += 1;
        }
        eprintln!("checked the printer's edges in {seen} photographs");
    }

    /// T1, T1c and T2: replaying Insert Table and the typing in the cells gives the tables
    /// WriteNow saved: the main text's paragraphs, and each cell's text, rectangle, fill and
    /// lines (not the state bytes).
    #[test]
    fn lab_replay_tables() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        type Cell = (String, crate::document::CellRect, u8, crate::format::Rgb, [[u8; 2]; 4]);
        type Cells = (crate::document::CellRect, Vec<Cell>);
        let shape = |doc: &Document| -> Vec<(String, Option<Cells>)> {
            doc.body
                .paragraphs
                .iter()
                .map(|p| {
                    let cells = p.table_before.as_ref().map(|t| {
                        let cells = t
                            .cells
                            .iter()
                            .map(|c| {
                                (c.story.text(), c.rect, c.format.state, c.format.fill, c.format.borders)
                            })
                            .collect();
                        (t.rect, cells)
                    });
                    (p.text().to_owned(), cells)
                })
                .collect()
        };
        let (mut seen, mut skipped) = (0, Vec::new());
        let mut failures = Vec::new();
        // T3e's logs start in the document WriteNow opened, which WriteThen had made.
        // So do T4's to T5's: T4d's to T4f's in T4c's, T4g's in larger and smaller tables.
        let opened = |experiment: &str, name: &str| {
            let (source, file) = match experiment {
                "T4d" | "T4e" | "T4f" | "T4h" => ("T4c", "table3"),
                "T4g" if name.ends_with('2') => ("T4g", "table2"),
                "T4g" => ("T4g", "table4"),
                "T8" if ["whole", "again"].contains(&name) => ("T8", "one"),
                "T8" => ("T8", "two"),
                "T9" if name == "rulers" => ("T9", "rulers"),
                "T17" => ("T11", "table3"),
                "T21" => {
                    let file = match name {
                        "wide" => "wide8",
                        "split" => "single2",
                        "splitmore" => "single3",
                        "opened" | "retype" => "rulers8",
                        "mixed" | "dragmixed" => "mixed4",
                        "nextfit" => "nexts4",
                        "hanging" => "hanging",
                        "hangrows" => "hangrow",
                        "body" => "body",
                        "edges" => "edges",
                        _ => "plain4",
                    };
                    ("T21", file)
                }
                "T22" if ["body4", "body5", "columns4"].contains(&name) => (experiment, name),
                _ => (experiment, "table3"),
            };
            let file = lab.join("sources").join(source).join(file);
            std::fs::read(file).ok().map(|d| crate::wn::read(&d).unwrap())
        };
        // The differing cells only.
        let differ = |ours: &[(String, Option<Cells>)], theirs: &[(String, Option<Cells>)]| {
            let mut out = String::new();
            let texts = |side: &[(String, Option<Cells>)]| {
                side.iter()
                    .map(|(t, c)| (t.clone(), c.as_ref().map(|(r, cells)| (*r, cells.len()))))
                    .collect::<Vec<_>>()
            };
            if texts(ours) != texts(theirs) {
                out += &format!("\n  WriteNow {:?}\n  ours     {:?}", texts(theirs), texts(ours));
            }
            let cells = |side: &[(String, Option<Cells>)]| {
                side.iter().filter_map(|(_, c)| c.clone()).flat_map(|(_, c)| c).collect::<Vec<_>>()
            };
            for (a, b) in cells(ours).iter().zip(cells(theirs)).filter(|(a, b)| **a != *b) {
                out += &format!("\n  WriteNow {b:?}\n  ours     {a:?}");
            }
            out
        };
        for experiment in [
            "T1", "T1c", "T2", "T3", "T3b", "T3c", "T3e", "T3f", "T4", "T4b", "T4c", "T4d", "T4e", "T4f",
            "T4g", "T4h", "T5", "T7", "T8", "T9", "T10", "T11", "T12", "T13", "T14", "T15", "T16", "T17",
            "T18", "T20", "T21", "T22", "T25", "ST9",
        ] {
            let Ok(dir) = std::fs::read_dir(lab.join("docs").join(experiment)) else { continue };
            let mut names: Vec<String> = dir
                .flatten()
                .filter_map(|e| e.file_name().to_str()?.strip_suffix(".log").map(str::to_owned))
                .collect();
            names.sort();
            for name in names {
                // T1 f5: the run in which the Mac began to fail; WriteNow saved no table. T18's
                // with a dialog are lab_tables_follow_styles_and_page's.
                if matches!(
                    (experiment, name.as_str()),
                    ("T1", "f5") | ("T18", "reduction" | "styleedit" | "cellsbody")
                ) {
                    continue;
                }
                let Ok(data) = std::fs::read(lab.join("docs").join(experiment).join(format!("{name}.wn")))
                else {
                    continue;
                };
                let mut theirs = crate::wn::read(&data).unwrap();
                // T21's own cells have margins of 0.
                if experiment != "T21" {
                    with_margins(&mut theirs);
                }
                let log =
                    std::fs::read_to_string(lab.join("docs").join(experiment).join(format!("{name}.log")))
                        .unwrap();
                let in_opened = [
                    "T3e", "T5", "T8", "T9", "T10", "T11", "T12", "T14", "T15", "T17", "T21", "T22", "T25",
                    "ST9",
                ]
                .contains(&experiment)
                    || experiment.starts_with("T4");
                let mut session = match opened(experiment, &name) {
                    Some(doc)
                        if in_opened
                            && !["fresh", "gonechar", "freshword", "freshline"].contains(&&*name) =>
                    {
                        Session::open(doc, &metrics)
                    }
                    None if in_opened => continue,
                    _ => Session::new(&metrics),
                };
                // A second document opened and closed again (T3f window) changes nothing here.
                // T20's go on in the second one, which is the one saved.
                let log = if experiment == "T20" {
                    log.rsplit("key\talt+n\n").next().unwrap().to_owned()
                } else {
                    log
                };
                let mut steps = log.lines().filter(|l| !matches!(*l, "key\talt+n" | "key\talt+w"));
                match steps.try_for_each(|line| session.apply(line)) {
                    Err(e) if e.contains("not modelled") => {
                        skipped.push(format!("{experiment} {name}"));
                        continue;
                    }
                    Err(e) => {
                        failures.push(format!("{experiment} {name}: {e}"));
                        continue;
                    }
                    Ok(()) => {}
                }
                {
                    let formats = |doc: &Document| -> Vec<String> {
                        let line = |p: &Paragraph| {
                            let mut runs = p.runs().to_vec();
                            if (experiment, name.as_str()) == ("T20", "line") {
                                runs.iter_mut().for_each(|r| r.graphic = None);
                            }
                            format!("{runs:?} {:?}", p.format)
                        };
                        let paragraphs = doc.body.paragraphs.iter();
                        paragraphs
                            .flat_map(|p| {
                                let cells = p.table_before.iter().flat_map(|t| &t.cells);
                                // The table's own ruler first (T7).
                                let own = p.table_before.iter().map(|t| format!("table {:?}", t.ruler));
                                let cells = cells.flat_map(|c| c.story.paragraphs.iter().map(line));
                                let mut all: Vec<_> = own.chain(cells).collect();
                                all.push(line(p));
                                all
                            })
                            .collect()
                    };
                    let (ours, theirs) = (formats(&session.document()), formats(&theirs));
                    for (a, b) in ours.iter().zip(&theirs).filter(|(a, b)| a != b) {
                        failures.push(format!("{experiment} {name}:\n  WriteNow {b}\n  ours     {a}"));
                    }
                }
                if experiment == "ST9" {
                    let paper = |doc: &Document| (doc.paper.header, doc.paper.footer);
                    let (a, b) = (paper(&session.document()), paper(&theirs));
                    if a != b {
                        failures.push(format!("{experiment} {name}: header, footer {b:?}, ours {a:?}"));
                    }
                }
                let (mut ours, theirs) = (shape(&session.document()), shape(&theirs));
                // With nothing edited, or that undone, WriteNow still saved the choice of cells
                // the opened file had; and copied cells that closed up with state 4 (T22).
                if matches!(
                    (experiment, name.as_str()),
                    ("T4", "cancel")
                        | ("T4c", "undo")
                        | ("T4d", "reach" | "reach2")
                        | ("T4f", "marks")
                        | ("T4h", "pairdel")
                        | ("T5", "sclick")
                        | ("T17", "cellmain" | "click" | "down" | "tab" | "type")
                        | ("T21", "edges" | "hanging")
                        | ("T22", "overwide" | "overtall")
                ) || ["T5", "T8", "T9", "T10", "T21"].contains(&experiment)
                    && name.starts_with("undo")
                    && name != "undoinsert"
                {
                    for ((_, a), (_, b)) in ours.iter_mut().zip(&theirs) {
                        let (Some((_, a)), Some((_, b))) = (a, b) else { continue };
                        a.iter_mut().zip(b).for_each(|(a, b)| a.2 = b.2);
                    }
                }
                if ours != theirs {
                    failures.push(format!("{experiment} {name}:{}", differ(&ours, &theirs)));
                }
                seen += 1;
            }
        }
        assert!(failures.is_empty(), "{} of {seen} differ:\n{}", failures.len(), failures.join("\n"));
        eprintln!("replayed {seen} table logs; tools not modelled in {}", skipped.join(", "));
    }

    /// T1c and T1: a table on the screen where WriteNow drew it, measured in the shots: its
    /// lines' columns and rows (g1: columns 73, 306, 539 and rows 80, 101, 122; g2 without
    /// the line between the columns), and the first letter of its cells' text (T1 cells: "A1"
    /// at 80 and "B1" at 313 on the baseline at 95; the "A" a pixel right of its origin).
    #[test]
    fn lab_table_on_screen() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        let cases: [(&str, &[f64], &[f64]); 3] = [
            ("T1c/g1", &[73.0, 306.0, 539.0], &[80.0, 101.0, 122.0]),
            ("T1c/g2", &[73.0, 539.0], &[80.0, 101.0, 122.0]),
            ("T1/cells", &[73.0, 306.0, 539.0], &[80.0, 101.0, 122.0]),
        ];
        let mut seen = 0;
        for (name, columns, rows) in cases {
            let Ok(data) = std::fs::read(lab.join("docs").join(format!("{name}.wn"))) else { continue };
            let session = Session::open(crate::wn::read(&data).unwrap(), &metrics);
            let view = session.view();
            let screen =
                |x: f64, y: f64| (x + f64::from(SCREEN_X), y - session.scroll + f64::from(CONTENT_TOP));
            let mut xs: Vec<f64> =
                view.rules.iter().filter(|r| r.width == 1.0).map(|r| screen(r.x, r.y).0).collect();
            let mut ys: Vec<f64> =
                view.rules.iter().filter(|r| r.height == 1.0).map(|r| screen(r.x, r.y).1).collect();
            for v in [&mut xs, &mut ys] {
                v.sort_by(f64::total_cmp);
                v.dedup();
            }
            assert_eq!((xs.as_slice(), ys.as_slice()), (columns, rows), "{name}");
            if name == "T1/cells" {
                let starts: Vec<(String, f64, f64)> = view
                    .lines
                    .iter()
                    .filter_map(|l| {
                        l.pieces.first().map(|p| (p.text.clone(), screen(p.x, l.top + l.baseline)))
                    })
                    .map(|(t, (x, y))| (t, x, y))
                    .collect();
                assert_eq!(&starts[..2], [("A1".to_owned(), 80.0, 95.0), ("B1".to_owned(), 313.0, 95.0)]);
            }
            seen += 1;
        }
        eprintln!("checked {seen} tables on the screen");
    }

    /// T18: a table's own ruler follows its style when that is edited, and Page Setup's Ruler Reduction;
    /// some of its cells pasted elsewhere have Body Style's.
    #[test]
    fn lab_tables_follow_styles_and_page() {
        use crate::ruler::{Change, DragKey, Marker};
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let Ok(metrics) = std::fs::read_to_string(format!("{lab}/metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        let read = |name: &str| std::fs::read(format!("{lab}/docs/T18/{name}")).ok();
        for name in ["reduction", "styleedit", "cellsbody"] {
            let (Some(log), Some(saved)) = (read(&format!("{name}.log")), read(&format!("{name}.wn"))) else {
                continue;
            };
            let log = String::from_utf8(log).unwrap();
            let mut s = Session::new(&metrics);
            let mut lines = log.lines();
            while let Some(line) = lines.next() {
                match line {
                    // The steps in the dialogs, as the shells take them.
                    "key\talt+shift+u" => {
                        let mut setup = s.page_setup();
                        setup.paper.ruler = 50;
                        assert!(s.set_page_setup(setup));
                        break;
                    }
                    "key\tshift+alt+e" => {
                        s.open_style(style::BODY);
                        s.change_ruler(Change::Margin(Marker::LeftMargin, Twips(2880)), DragKey::None);
                        s.make_style();
                        assert_eq!(lines.nth(3), Some("key\tReturn"));
                    }
                    _ => s.apply(line).unwrap(),
                }
            }
            let rulers = |mut doc: Document| -> Vec<ParaFormat> {
                doc.body.rulers_mut().map(std::mem::take).collect()
            };
            assert_eq!(rulers(s.document()), rulers(crate::wn::read(&saved).unwrap()), "{name}");
        }
    }

    /// Where a table stands, in points from the paper's edge: what T7 and T18 showed, without the lab.
    #[test]
    fn a_table_keeps_its_place() {
        use crate::ruler::{Change, DragKey, Marker};
        let place = |s: &Session<ScreenMetrics>| {
            let doc = s.document();
            let table = doc.body.paragraphs.iter().find_map(|p| p.table_before.as_deref()).unwrap();
            table.left(doc.paper.column_width().as_points())
        };
        let select = |s: &mut Session<ScreenMetrics>, from: (usize, usize), to: (usize, usize)| {
            s.retarget(Part::Body);
            let (anchor, active) = (Position::new(from.0, from.1), Position::new(to.0, to.1));
            s.selection = Selection { anchor, active, goal_x: None };
        };
        let margin = |s: &mut Session<ScreenMetrics>, points: i32| {
            s.change_ruler(Change::Margin(Marker::LeftMargin, Twips::points(points)), DragKey::None)
        };
        let made = || {
            let mut s = Session::new(ScreenMetrics::default());
            s.type_text("Alpha");
            s.insert_table_with(1, 3, 2);
            select(&mut s, (1, 0), (1, 0));
            s.type_text("Bravo");
            s
        };
        // Other margins above and below leave it; its own go with a selection round it, one that ends
        // right after it too, and with Undo.
        let mut s = made();
        for paragraph in [0, 1] {
            select(&mut s, (paragraph, 0), (paragraph, 5));
            margin(&mut s, 144);
            assert_eq!(place(&s), 72.0);
        }
        for to in [(1, 0), (1, 5)] {
            let mut s = made();
            select(&mut s, (0, 0), to);
            margin(&mut s, 108);
            assert_eq!(place(&s), 108.0);
            s.undo();
            assert_eq!(place(&s), 72.0);
        }
        // A new one, one from text and a pasted one stand like the paragraph they come in.
        let mut s = Session::new(ScreenMetrics::default());
        s.type_text("Alpha");
        margin(&mut s, 144);
        s.insert_table_with(1, 3, 2);
        assert_eq!(place(&s), 144.0);
        // It is saved, and opened, so.
        select(&mut s, (0, 0), (0, 5));
        margin(&mut s, 72);
        let doc = crate::wn::read(&crate::wn_write::write(&s.document(), &ScreenMetrics::default())).unwrap();
        let rtf = crate::rtf::to_rtf(&doc, &ScreenMetrics::default());
        let back = crate::rtf_read::read(rtf.as_bytes(), &[], &ScreenMetrics::default()).unwrap();
        for doc in [doc, back] {
            assert_eq!(doc.body.paragraphs[0].format.left_margin, Twips::points(72));
            assert_eq!(place(&Session::open(doc, ScreenMetrics::default())), 144.0);
        }
        // As a line of text as wide as it is: in the middle, at the right, and too wide for its room.
        let mut s = made();
        let wide = f64::from(s.story.paragraphs[1].table_before.as_ref().unwrap().rect.right);
        select(&mut s, (0, 0), (1, 5));
        margin(&mut s, 144);
        s.change_ruler(Change::Align(Alignment::Right), DragKey::None);
        assert_eq!(place(&s), 612.0 - 72.0 - wide);
        s.change_ruler(Change::Align(Alignment::Center), DragKey::None);
        assert_eq!(place(&s), 144.0 + ((612.0 - 144.0 - 72.0 - wide) / 2.0).floor());
    }

    /// T7 and T18: how far a table's lines reach from side to side on the screen, measured in the
    /// shots: with the paragraph above or below at other margins, a first line's indent, less room,
    /// centred, right-aligned and justified, and with everything selected and changed.
    #[test]
    fn lab_table_places() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        let mut seen = 0;
        for (name, want) in [
            ("T7/before", (73.0, 538.0)),
            ("T7/after", (73.0, 538.0)),
            ("T7/top", (73.0, 538.0)),
            ("T7/right", (73.0, 358.0)),
            ("T18/center", (151.0, 461.0)),
            ("T18/right", (230.0, 540.0)),
            ("T18/justify", (73.0, 383.0)),
            ("T18/allmargin", (145.0, 610.0)),
            ("T18/wideright", (75.0, 540.0)),
            ("T18/widecenter", (110.0, 575.0)),
            ("T18/allfirst", (145.0, 610.0)),
            ("T18/copyall", (145.0, 538.0)),
        ] {
            let Ok(data) = std::fs::read(lab.join("docs").join(format!("{name}.wn"))) else { continue };
            let session = Session::open(crate::wn::read(&data).unwrap(), &metrics);
            let view = session.view();
            let xs = view.rules.iter().filter(|r| r.width == 1.0).map(|r| r.x + f64::from(SCREEN_X));
            let ends = xs.fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(x), b.max(x)));
            assert_eq!(ends, want, "{name}");
            seen += 1;
        }
        eprintln!("checked the places of {seen} tables");
    }

    /// T3c: chosen cells show inverted 3 pixels inside their edges, measured in the shots
    /// (each box from its left column and top row to the first column and row past it): every
    /// cell right after Insert Table, the four a drag from A1 to B2 chose, the row a drag
    /// across A2 to C2 chose, and the three rows tool 2 added. The palette hides the third
    /// column from x 458; it is checked up to there.
    #[test]
    fn lab_chosen_cells_on_screen() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        let columns = [(76.0, 226.0), (231.0, 381.0), (386.0, 536.0)];
        type Boxes = Vec<(f64, f64, f64, f64)>;
        let rows = |tops: &[f64]| -> Boxes {
            tops.iter().flat_map(|&y| columns.iter().map(move |&(a, b)| (a, y, b, y + 16.0))).collect()
        };
        let cases: [(&str, usize, Boxes); 4] = [
            ("click", 6, rows(&[83.0, 104.0, 125.0])),
            ("drag", 7, rows(&[83.0, 104.0]).into_iter().filter(|r| r.0 < 386.0).collect()),
            ("dragrow", 7, rows(&[104.0])),
            ("addrow", 8, rows(&[125.0])),
        ];
        let mut seen = 0;
        for (name, lines, expected) in cases {
            let Ok(log) = std::fs::read_to_string(lab.join("docs/T3c").join(format!("{name}.log"))) else {
                continue;
            };
            let mut session = Session::new(&metrics);
            log.lines().take(lines).try_for_each(|line| session.apply(line)).unwrap();
            let view = session.view();
            let screen =
                |x: f64, y: f64| (x + f64::from(SCREEN_X), y - session.scroll + f64::from(CONTENT_TOP));
            let boxes: Vec<(f64, f64, f64, f64)> = view
                .highlight
                .iter()
                .map(|r| {
                    let (x, y) = screen(r.x, r.y);
                    (x, y, x + r.width, y + r.height)
                })
                .collect();
            assert_eq!(boxes, expected, "{name}");
            assert!(view.caret.is_none(), "{name}");
            seen += 1;
        }
        eprintln!("checked {seen} choices of cells on the screen");
    }

    /// The table lines the session draws in `size` by `size` pixels of the lab's screen, a
    /// row of `#` and `.` for each, parted by slashes.
    fn drawn_lines(session: &Session<&ScreenMetrics>, x: i32, y: i32, size: i32) -> String {
        let view = session.view();
        let on = |r: &crate::view::Rect, x: f64, y: f64| {
            let (left, top) = (r.x + f64::from(SCREEN_X), r.y - session.scroll + f64::from(CONTENT_TOP));
            let inside = (left..left + r.width).contains(&x) && (top..top + r.height).contains(&y);
            (inside, (x - left + y - top) % 2.0 == 0.0)
        };
        let black = |x: f64, y: f64| {
            view.rules.iter().any(|r| on(r, x, y).0)
                || view.dotted.iter().any(|r| on(r, x, y) == (true, true))
        };
        let row = |y: i32| -> String {
            (x..x + size).map(|x| if black(x.into(), y.into()) { '#' } else { '.' }).collect()
        };
        (y..y + size).map(row).collect::<Vec<_>>().join("/")
    }

    /// T4e: how each line style looks on the lines inside a table, measured in the shots: 5 by 5
    /// pixels where the lines of A1 to B2 meet, in a table whose top and left lines have the
    /// style too.
    #[test]
    fn lab_inner_line_styles_on_screen() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        let places = [(226, 78), (226, 99), (381, 99), (226, 120), (381, 120)];
        let cases = [
            (
                "in1",
                [
                    "...../...../...../...../.....",
                    "...../...../...../...../.....",
                    "...../...../..###/...../.....",
                    "...../...../..#../..#../..#..",
                    "...../...../..###/..#../..#..",
                ],
            ),
            (
                "in2",
                [
                    "...../...../#####/..#../..#..",
                    "..#../..#../#####/..#../..#..",
                    "..#../..#../#####/..#../..#..",
                    "..#../..#../#####/..#../..#..",
                    "..#../..#../#####/..#../..#..",
                ],
            ),
            (
                "in3",
                [
                    "...../...../#####/..#../..#..",
                    "..#../..#../#####/..#../..#..",
                    "..#../..#../#####/..#../..#..",
                    "..#../..#../#####/..#../..#..",
                    "..#../..#../#####/..#../..#..",
                ],
            ),
            (
                "in4",
                [
                    "...../...../#####/#####/.###.",
                    ".###./#####/#####/#####/.###.",
                    ".##../###../#####/###../.##..",
                    ".###./#####/#####/..#../..#..",
                    ".##../###../#####/..#../..#..",
                ],
            ),
            (
                "in5",
                [
                    "...../...../#####/...../##.##",
                    ".#.#./##.##/...../##.##/.#.#.",
                    "#.#../#.#../..###/#.#../#.#..",
                    "##.##/...../#####/..#../..#..",
                    "#.#../..#../#####/..#../..#..",
                ],
            ),
            (
                "in6",
                [
                    "...../...../.#.#./..#../.....",
                    "..#../...../.###./...../..#..",
                    "..#../...../#.###/...../..#..",
                    "...../..#../.###./..#../..#..",
                    "...../..#../#.###/..#../..#..",
                ],
            ),
        ];
        let (mut seen, mut failures) = (0, Vec::new());
        for (name, corners) in cases {
            let Ok(data) = std::fs::read(lab.join("docs/T4e").join(format!("{name}.wn"))) else { continue };
            let session = Session::open(crate::wn::read(&data).unwrap(), &metrics);
            for ((x, y), theirs) in places.into_iter().zip(corners) {
                let ours = drawn_lines(&session, x, y, 5);
                if ours != theirs {
                    failures.push(format!("{name} at {x},{y}: WriteNow {theirs} ours {ours}"));
                }
            }
            seen += 1;
        }
        assert!(failures.is_empty(), "{} of {seen}:\n{}", failures.len(), failures.join("\n"));
        eprintln!("checked {seen} inner line styles on the screen");
    }

    /// T4b: how each line style looks on the screen, measured in the shots: 7 by 7 pixels
    /// around each corner of B2, whose right, bottom and left lines have the style (with
    /// "nosel" the top one too), in a table of plain lines.
    #[test]
    fn lab_line_styles_on_screen() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        let plain = [
            "..#..../..#..../#######/..#..../..#..../..#..../..#....",
            "....#../....#../#######/....#../....#../....#../....#..",
            "..#..../..#..../..#..../..#..../#######/..#..../..#....",
            "....#../....#../....#../....#../#######/....#../....#..",
        ];
        let cases = [
            (
                "s1",
                [
                    "..#..../..#..../#######/......./......./......./.......",
                    "....#../....#../#######/......./......./......./.......",
                    "......./......./......./......./###..../..#..../..#....",
                    "......./......./......./......./....###/....#../....#..",
                ],
            ),
            ("s2", plain),
            ("s3", plain),
            (
                "s4",
                [
                    "..#..../..#..../#######/..##.../..##.../..##.../..##...",
                    "....#../....#../#######/...##../...##../...##../...##..",
                    "..##.../..##.../..##.../..#####/#######/..#..../..#....",
                    "...##../...##../...##../#####../#######/....#../....#..",
                ],
            ),
            (
                "s5",
                [
                    "..#..../..#..../###.###/..#.#../..#.#../..#.#../..#.#..",
                    "....#../....#../###.###/..#.#../..#.#../..#.#../..#.#..",
                    "..#.#../..#.#../..#.###/..#..../#######/..#..../..#....",
                    "..#.#../..#.#../###.#../....#../#######/....#../....#..",
                ],
            ),
            (
                "s6",
                [
                    "..#..../..#..../#######/......./..#..../......./..#....",
                    "....#../....#../#######/......./....#../......./....#..",
                    "......./..#..../......./..#..../####.#./..#..../..#....",
                    "......./....#../......./....#../#.#.###/....#../....#..",
                ],
            ),
            (
                "nosel",
                [
                    "..#..../..#..../#######/..#####/..##.../..##.../..##...",
                    "....#../....#../#######/#####../...##../...##../...##..",
                    "..##.../..##.../..##.../..#####/#######/..#..../..#....",
                    "...##../...##../...##../#####../#######/....#../....#..",
                ],
            ),
        ];
        let mut seen = 0;
        for (name, corners) in cases {
            let Ok(data) = std::fs::read(lab.join("docs/T4b").join(format!("{name}.wn"))) else { continue };
            let session = Session::open(crate::wn::read(&data).unwrap(), &metrics);
            let places = [(226, 99), (379, 99), (226, 118), (379, 118)];
            for ((x, y), theirs) in places.into_iter().zip(corners) {
                assert_eq!(drawn_lines(&session, x, y, 7), theirs, "{name} at {x},{y}");
            }
            seen += 1;
        }
        eprintln!("checked {seen} line styles on the screen");
    }

    /// MK1: where the markers' icons lie on the screen with Show Markers on, measured in the
    /// shots: the left column and top row of each 9-pixel box, and where the text after the
    /// last icon starts.
    #[test]
    fn lab_marker_icons() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        // The variant, its icons' left columns and top rows, and the first column of a piece.
        type Case<'a> = (&'a str, &'a [(f64, f64)], f64);
        let cases: [Case; 6] = [
            ("softhyphen", &[(133.0, 67.0)], 143.0),
            ("pagenum", &[(107.0, 67.0)], 117.0),
            ("datemarker", &[(93.0, 67.0)], 103.0),
            ("timemarker", &[(93.0, 67.0)], 103.0),
            ("headfoot", &[(109.0, 67.0), (158.0, 67.0)], 168.0),
            ("footnote", &[(109.0, 65.0)], 119.0),
        ];
        // MK3: the header on the page in Document View, with markers shown: its page number
        // an icon, the centred text a pixel further left; the header marker at the text's
        // start an icon too.
        if let Ok(log) = std::fs::read_to_string(lab.join("docs/MK3/headerdoc.log")) {
            let mut session = Session::new(&metrics);
            log.lines().try_for_each(|line| session.apply(line)).unwrap();
            assert!(session.show_markers);
            let view = session.view();
            let screen =
                |x: f64, y: f64| (x + f64::from(SCREEN_X), y - session.scroll + f64::from(CONTENT_TOP));
            let header = view.decorations.iter().find(|l| !l.icons.is_empty()).expect("a header icon");
            let icon = header.icons[0];
            assert_eq!(screen(icon.rect.x, header.top + icon.rect.y), (319.0, 111.0), "headerdoc");
            let body = &view.lines[0];
            let icon = body.icons[0];
            assert_eq!(screen(icon.rect.x, body.top + icon.rect.y), (74.0, 152.0), "headerdoc marker");
        }
        // MK2: a page number field in a header, in Header/Footer View with markers hidden.
        if let Ok(log) = std::fs::read_to_string(lab.join("docs/MK2/headerpage.log")) {
            let mut session = Session::new(&metrics);
            log.lines().take(4).try_for_each(|line| session.apply(line)).unwrap();
            assert!(!session.show_markers);
            let view = session.view();
            let line = view.lines.iter().find(|l| !l.icons.is_empty()).expect("an icon");
            let icon = line.icons[0];
            let at = (icon.rect.x + f64::from(SCREEN_X), line.top + icon.rect.y + f64::from(CONTENT_TOP));
            assert_eq!(at, (319.0, 111.0), "headerpage");
        }
        let mut seen = 0;
        for (name, icons, after) in cases {
            let Ok(log) = std::fs::read_to_string(lab.join("docs/MK1").join(format!("{name}.log"))) else {
                continue;
            };
            let mut session = Session::new(&metrics);
            log.lines().try_for_each(|line| session.apply(line)).unwrap();
            let view = session.view();
            let to_screen =
                |x: f64, y: f64| (x + f64::from(SCREEN_X), y - session.scroll + f64::from(CONTENT_TOP));
            let line = &view.lines[0];
            let got: Vec<(f64, f64)> =
                line.icons.iter().map(|i| to_screen(i.rect.x, line.top + i.rect.y)).collect();
            assert_eq!(got, icons, "{name}");
            let starts: Vec<f64> = line.pieces.iter().map(|p| to_screen(p.x, 0.0).0).collect();
            assert!(starts.contains(&after), "{name}: pieces start at {starts:?}");
            seen += 1;
        }
        eprintln!("checked the icons of {seen} MK1 documents");
    }

    /// Replays V4's logs (headers, footers and footnotes made and edited in their views) and
    /// compares every story's text, its runs' sizes and raising, and the header and footer
    /// heights with the documents WriteNow saved.
    #[test]
    fn lab_replay_views() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        let Ok(entries) = std::fs::read_dir(lab.join("docs/V4")) else { return };
        let mut paths: Vec<_> = entries.flatten().map(|e| e.path()).collect();
        paths.sort();
        let describe = |doc: &Document| -> Vec<String> {
            let story = |name: String, story: &Story| -> String {
                let paragraphs: Vec<String> = story
                    .paragraphs
                    .iter()
                    .map(|p| {
                        let mut at = 0;
                        let runs: Vec<String> = p
                            .runs()
                            .iter()
                            .map(|r| {
                                let text = &p.text()[at..at + r.len];
                                at += r.len;
                                format!("{text:?} {} {:?}", r.format.size, r.format.vertical)
                            })
                            .collect();
                        format!("{:?} [{}]", p.format.alignment, runs.join(", "))
                    })
                    .collect();
                format!("{name}: {}", paragraphs.join(" | "))
            };
            let mut out = vec![story("body".into(), &doc.body)];
            out.extend(doc.headers.iter().enumerate().map(|(i, s)| story(format!("header {i}"), s)));
            out.extend(doc.footers.iter().enumerate().map(|(i, s)| story(format!("footer {i}"), s)));
            out.extend(doc.footnotes.iter().enumerate().map(|(i, s)| story(format!("note {i}"), s)));
            out.push(format!(
                "header {} footer {}",
                doc.paper.header.as_points(),
                doc.paper.footer.as_points()
            ));
            out
        };
        let mut failures = Vec::new();
        let mut seen = 0;
        for path in paths.iter().filter(|p| p.extension().is_some_and(|e| e == "log")) {
            let name = path.file_stem().unwrap().to_string_lossy().into_owned();
            let Ok(data) = std::fs::read(path.with_extension("wn")) else { continue };
            let want = crate::wn::read(&data).unwrap();
            let mut session = Session::new(&metrics);
            let log = std::fs::read_to_string(path).unwrap();
            if let Err(e) = log.lines().try_for_each(|line| session.apply(line)) {
                failures.push(format!("V4 {name}: cannot replay {e}"));
                continue;
            }
            // A new session has no default header and footer yet; the writer adds them.
            let mut got = session.document();
            if got.headers.is_empty() {
                got.headers.push(Story::header_footer());
            }
            if got.footers.is_empty() {
                got.footers.push(Story::header_footer());
            }
            let (w, g) = (describe(&want), describe(&got));
            if w != g {
                let diff: Vec<String> = w
                    .iter()
                    .zip(g.iter().chain(std::iter::repeat(&String::new())))
                    .filter(|(a, b)| a != b)
                    .map(|(a, b)| format!("  WriteNow {a}\n  ours     {b}"))
                    .collect();
                failures.push(format!("V4 {name} ({} vs {} parts):\n{}", w.len(), g.len(), diff.join("\n")));
            }
            seen += 1;
        }
        eprintln!("replayed {seen} V4 logs");
        assert!(failures.is_empty(), "{} of {seen} differ:\n{}", failures.len(), failures.join("\n"));
    }

    /// R4: a spacing button held down stops at 1 and 127 points; for Undo it is one step.
    #[test]
    fn spacing_buttons() {
        use crate::ruler::DragKey;
        let mut s = Session::new(ScreenMetrics::default());
        let points = |s: &Session<ScreenMetrics>| match s.shown_ruler().line_spacing {
            LineSpacing::Flexible(value) | LineSpacing::Fixed(value) => value.as_points(),
        };
        s.type_text("Alpha");
        let press = |s: &mut Session<ScreenMetrics>, by: i32, times: usize| {
            (0..times).for_each(|n| s.space_by(Twips::points(by), DragKey::None, n > 0));
        };
        press(&mut s, 1, 1);
        assert_eq!(points(&s), 17.0);
        press(&mut s, -1, 30);
        assert_eq!(points(&s), 1.0);
        s.undo();
        assert_eq!(points(&s), 17.0);
        press(&mut s, 1, 200);
        assert_eq!(points(&s), 127.0);
    }

    /// D3: a new document is as WriteNow saved it after each OK with another Ruler Reduction.
    #[test]
    fn lab_ruler_reduction() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let mut s = Session::new(ScreenMetrics::default());
        for (name, percent) in [
            ("again", 80),
            ("", 100),
            ("clean99", 99),
            ("clean95", 95),
            ("clean81", 81),
            ("clean75", 75),
            ("clean49", 49),
            ("clean50", 50),
            ("", 100),
            ("clean255", 255),
            ("clean299", 299),
            ("clean301", 301),
            ("clean400", 400),
            ("", 100),
            ("clean40", 40),
            ("clean30", 30),
            ("clean25", 25),
        ] {
            if name.is_empty() {
                s = Session::new(ScreenMetrics::default());
                continue;
            }
            let Ok(data) = std::fs::read(format!("{lab}/docs/D3/{name}.wn")) else { return };
            let want = crate::wn::read(&data).unwrap();
            if s.document().body.text().is_empty() {
                s.type_text("Alpha");
            }
            let mut setup = s.page_setup();
            setup.paper.ruler = percent;
            assert!(s.set_page_setup(setup));
            let got = s.document();
            assert_eq!((got.paper.ruler, want.paper.ruler), (percent, percent), "{name}");
            assert_eq!(got.body.paragraphs[0].format, want.body.paragraphs[0].format, "{name}");
            for n in 1..=7 {
                let ruler = |d: &Document| d.styles.get(n).unwrap().para.clone();
                assert_eq!(ruler(&got), ruler(&want), "{name}, style {n}");
            }
            let again = crate::wn::read(&crate::wn_write::write(&got, &ScreenMetrics::default())).unwrap();
            assert_eq!(again.paper.ruler, percent);
        }
        let mut setup = s.page_setup();
        setup.paper.ruler = 24;
        assert!(!s.set_page_setup(setup));
    }

    /// PR1: with "Preserve … after Editing Custom Style" off, an edited style takes back what was changed
    /// by hand in its text and in that of the styles based on it, and nowhere else.
    #[test]
    fn an_edited_style_takes_its_text_back() {
        let bold = |f: &CharFormat| CharFormat { bold: true, ..f.clone() };
        for (drop, edited, want) in [
            (false, style::BODY, [true, true]),
            (true, style::BODY, [false, false]),
            (true, style::HEADER, [false, true]),
        ] {
            let mut s = Session::new(ScreenMetrics::default());
            s.drop_changes = drop;
            s.type_text("Alpha\rBravo");
            s.story.paragraphs[0].format.style = style::HEADER;
            for p in &mut s.story.paragraphs {
                p.change_format(1..3, bold);
                p.format.left_margin = Twips(2000);
            }
            s.open_style(edited);
            s.make_style();
            let paragraphs = s.document().body.paragraphs;
            let kept = [0, 1]
                .map(|i| (paragraphs[i].format_at(2).bold, paragraphs[i].format.left_margin == Twips(2000)));
            assert_eq!(kept, want.map(|k| (k, k)), "{drop} {edited}");
            assert_eq!(paragraphs[0].format.style, style::HEADER);
            s.undo();
            assert!(s.document().body.paragraphs.iter().all(|p| p.format_at(2).bold), "{drop} {edited}");
        }
    }

    /// PR1 undo: Undo of an edited style also puts back the height its text gave the header of a new
    /// document, which has none of its own.
    #[test]
    fn undo_of_a_style_puts_the_headers_height_back() {
        /// Letters as high as their size.
        struct Tall;
        impl Metrics for Tall {
            fn advance(&self, _: &CharFormat, _: char) -> f64 {
                6.0
            }
            fn vertical(&self, format: &CharFormat) -> (f64, f64) {
                (f64::from(format.size), 4.0)
            }
        }
        let mut s = Session::new(Tall);
        s.type_text("Alpha");
        let before = (s.paper.header, s.paper.footer);
        s.open_style(style::BODY);
        s.size(24);
        s.make_style();
        let after = (s.paper.header, s.paper.footer);
        assert!(after.0 > before.0 && after.1 > before.1);
        s.undo();
        assert_eq!((s.paper.header, s.paper.footer), before);
        s.undo();
        assert_eq!((s.paper.header, s.paper.footer), after);
    }

    /// D3 straight: straight quotation marks, once chosen, are typed as they are.
    #[test]
    fn straight_quotes() {
        let mut s = Session::new(ScreenMetrics::default());
        s.type_text("\"a\" ");
        s.straight_quotes = true;
        s.type_text("\"c\" 'd'");
        assert_eq!(s.document().body.text(), "“a” \"c\" 'd'");
    }

    /// V6: clicks on a header's Even and Odd check boxes in Header/Footer View.
    #[test]
    fn even_and_odd_boxes() {
        let mut s = Session::new(ScreenMetrics::default());
        s.type_text("Body");
        s.key("shift+alt+h").unwrap();
        let pages = |s: &Session<ScreenMetrics>| s.document().pages(false, 1);
        assert_eq!(pages(&s), Pages::Both);
        s.apply("click\t119 133").unwrap();
        assert_eq!(pages(&s), Pages::Odd);
        let bar = s.view().bars[0].clone();
        assert_eq!((bar.even, bar.odd), (false, true));
        // Unchecking the last box checks the other (V10 neither); checking one more gives both.
        s.apply("click\t177 133").unwrap();
        assert_eq!(pages(&s), Pages::Even);
        s.apply("click\t119 133").unwrap();
        assert_eq!(pages(&s), Pages::Odd);
        s.apply("click\t119 133").unwrap();
        s.apply("click\t177 133").unwrap();
        assert_eq!(pages(&s), Pages::Even);
        // The text is untouched by the clicks.
        assert_eq!(s.document().body.text(), "Body\u{e001}");
        // They are no step: ⌘Z for typing before one brings the box back with it (V10 boxundo), and once
        // more both are as they were.
        s.type_text("Head");
        assert!(s.document().headers[1].text().contains("Head"));
        s.apply("click\t177 133").unwrap();
        s.undo();
        assert!(!s.document().headers[1].text().contains("Head"));
        assert_eq!(pages(&s), Pages::Even);
        s.undo();
        assert_eq!(pages(&s), Pages::Both);
    }

    /// An image is all on the paper, also one of a telephone's screen, which is higher than a page once it is as wide
    /// as the text. In columns it stays in its own.
    #[test]
    fn an_image_that_a_page_has_room_for() {
        for (before, columns, size) in [
            ("", 1, (284, 615)),
            ("alpha", 1, (284, 615)),
            ("alpha\r", 1, (284, 615)),
            ("alpha\r", 2, (234, 507)),
        ] {
            let mut s = Session::new(ScreenMetrics::default());
            let mut setup = s.page_setup();
            setup.paper.columns = columns;
            assert!(s.set_page_setup(setup));
            s.type_text(before);
            assert!(s.insert_image(1, 2, &[0; 8], (468, 1014)));
            s.type_text("\rbravo");
            let doc = s.document();
            let picture =
                doc.body.paragraphs.iter().flat_map(|p| p.runs()).find_map(|r| r.graphic.clone()).unwrap();
            assert_eq!(
                (picture.width(), picture.ascent()),
                (f64::from(size.0), f64::from(size.1)),
                "{before:?}"
            );
            for line in crate::print::print(&doc, s.metrics()).iter().flat_map(|page| &page.lines) {
                assert!(
                    line.top >= 65.0 && line.top + line.height <= 727.0,
                    "{before:?}: {} {}",
                    line.top,
                    line.height
                );
            }
        }
        // One that fits is as large as it was asked for.
        let mut s = Session::new(ScreenMetrics::default());
        assert!(s.insert_image(1, 1, &[0; 4], (468, 350)) && !s.insert_image(1, 2, &[0; 4], (468, 350)));
        let doc = s.document();
        let picture = doc.body.paragraphs[0].runs()[0].graphic.as_ref().unwrap();
        assert_eq!((picture.width(), picture.ascent()), (468.0, 350.0));
    }
}
