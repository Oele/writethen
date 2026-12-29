//! Printed pages: the main text's pages (`paginate`) with each page's header, footer and
//! footnotes, as WriteNow prints them (spec/printing.md, P6, P7, P10).

use std::ops::Range;

use crate::document::{Break, Document, Paragraph, Story, Table, special};
use crate::format::Rgb;
use crate::layout::{
    Edges, Frame, Leader, Line, Metrics, Numbers, OnPaper, Widths, Word, lay_out_in, renumbered,
};
use crate::paginate::{ColumnLine, Page, PageFrame, RULE_ABOVE_NOTES, paginate};
use crate::units::Twips;
use crate::view::{self, Piece, Rect};

/// Which story a printed line belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Part {
    /// The header in force on the page: an index into the document's headers.
    Header(usize),
    Body,
    Footer(usize),
    /// A footnote: an index into the document's footnotes.
    Footnote(usize),
    /// A table's cell: the story its table stands in, the paragraph of it the table stands before, and
    /// the cell's index.
    Cell(Home, usize, usize),
}

/// A story of the document itself, in which tables stand.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Home {
    Header(usize),
    Body,
    Footer(usize),
    Footnote(usize),
}

impl Part {
    /// The story itself or, for a cell, the one its table stands in.
    pub fn home(self) -> Home {
        match self {
            Part::Header(i) => Home::Header(i),
            Part::Body => Home::Body,
            Part::Footer(i) => Home::Footer(i),
            Part::Footnote(i) => Home::Footnote(i),
            Part::Cell(home, ..) => home,
        }
    }

    /// Whether it is the main text or a cell in it, which may hold markers.
    pub fn in_main_text(self) -> bool {
        self.home() == Home::Body
    }
}

impl From<Home> for Part {
    fn from(home: Home) -> Part {
        match home {
            Home::Header(i) => Part::Header(i),
            Home::Body => Part::Body,
            Home::Footer(i) => Part::Footer(i),
            Home::Footnote(i) => Part::Footnote(i),
        }
    }
}

/// A table cell on paper (T1c): its rectangle, filled, and the lines along its edges drawn
/// a point wide inside it (top, right, bottom, left). Points from the paper's top left corner.
#[derive(Clone, Debug, PartialEq)]
pub struct CellBox {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub fill: Rgb,
    /// The style of the line along the top, right, bottom and left edge
    /// ([`crate::table::line`]).
    pub lines: [u8; 4],
}

/// A piece of a cell's line on paper, in points from the paper's top left corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stroke {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    /// Black for a point, white for a point and so on, from its start.
    pub dotted: bool,
}

impl Stroke {
    /// Cuts a dotted line's white point off its start, if it has one: black are the points
    /// whose place, from the corner of the area the printer reaches (30, 31), is even.
    fn start_black(&mut self) {
        if self.width > self.height {
            let skip = (self.x - 30.0).rem_euclid(2.0);
            (self.x, self.width) = (self.x + skip, self.width - skip);
        } else {
            let skip = (self.y - 31.0).rem_euclid(2.0);
            (self.y, self.height) = (self.y + skip, self.height - skip);
        }
    }
}

impl CellBox {
    /// The cell's lines as WriteNow draws them, after the cell's fill (T4d print-s2 to
    /// print-s6): a style's bits are lines a point wide, from the edge inward; a hairline is a
    /// quarter of a point wide and a dotted line half a point, at the top or left of where the
    /// line would be. Next to a double line a single one, and a double one's inner line, start
    /// two points in, so that the double line's white is not crossed. A dotted line starts a
    /// point in next to a line that is not dotted; its dots go by the place on the page.
    pub fn strokes(&self) -> Vec<Stroke> {
        use crate::table::line;
        let mut strokes = Vec::new();
        for (side, &style) in self.lines.iter().enumerate() {
            let dotted = line::is_dotted(style);
            let pen = match () {
                _ if line::is_hairline(style) => 0.25,
                _ if dotted => 0.5,
                _ => 1.0,
            };
            let (start, end) = if side % 2 == 0 { (3, 1) } else { (0, 2) };
            let double = |side: usize| self.lines[side] & 0x07 == line::DOUBLE;
            for k in (0..3u8).filter(|k| style & 1 << k != 0) {
                let short = |other: usize| match self.lines[other] {
                    _ if double(other) && (k > 0 || !double(side)) => 2.0,
                    next if dotted && next & 0x07 != 0 && !line::is_dotted(next) => 1.0,
                    _ => 0.0,
                };
                let (from, to, k) = (short(start), short(end), f64::from(k));
                // A line reaches from the first point's edge over the last one by the pen's width.
                let length = |whole: f64| whole - 1.0 - from - to + pen;
                let level =
                    |y: f64| Stroke { x: self.x + from, y, width: length(self.width), height: pen, dotted };
                let upright =
                    |x: f64| Stroke { x, y: self.y + from, width: pen, height: length(self.height), dotted };
                let mut stroke = match side {
                    0 => level(self.y + k),
                    1 => upright(self.x + self.width - 1.0 - k),
                    2 => level(self.y + self.height - 1.0 - k),
                    _ => upright(self.x + k),
                };
                if dotted {
                    stroke.start_black();
                }
                strokes.push(stroke);
            }
        }
        strokes
    }
}

/// One line on a printed page.
#[derive(Clone, Debug, PartialEq)]
pub struct PrintedLine {
    pub part: Part,
    pub paragraph: usize,
    /// The line's bytes in its paragraph's text.
    pub range: Range<usize>,
    pub edges: Edges,
    pub leaders: Vec<Leader>,
    pub words: Vec<Word>,
    /// The line is its paragraph's last.
    pub last: bool,
    /// Points from the paper's top edge.
    pub top: f64,
    pub height: f64,
    pub baseline: f64,
}

impl PrintedLine {
    /// A laid-out line at `top`, `shift` points to the right.
    pub(crate) fn new(
        part: Part,
        (paragraph, line, last): (usize, &Line, bool),
        top: f64,
        shift: f64,
    ) -> PrintedLine {
        let mut edges = line.edges.clone();
        edges.shift(shift);
        PrintedLine {
            part,
            paragraph,
            range: line.range.clone(),
            edges,
            leaders: line.leaders.clone(),
            words: line.words.clone(),
            last,
            top,
            height: line.height,
            baseline: line.baseline,
        }
    }

    /// The story of its paragraph.
    pub(crate) fn story<'a>(&self, doc: &'a Document) -> &'a Story {
        doc.story(self.part).expect("a line of the document")
    }

    /// The line as the layout gave it, but at the top of nothing and without its slants.
    pub(crate) fn laid(&self) -> Line {
        Line {
            range: self.range.clone(),
            edges: self.edges.clone(),
            leaders: self.leaders.clone(),
            top: 0.0,
            height: self.height,
            baseline: self.baseline,
            slants: Vec::new(),
            words: self.words.clone(),
        }
    }
}

/// One printed page: its number and its lines, header first, then the main text, then the
/// footer.
#[derive(Clone, Debug, PartialEq)]
pub struct PrintedPage {
    pub number: usize,
    /// How far right a binding margin moves the page's text; the places below have it in them.
    pub shift: f64,
    /// The rules above the footnotes, one in each column that has any (P18).
    pub rules: Vec<Rect>,
    pub lines: Vec<PrintedLine>,
    /// The cells of the tables on the page, in the order WriteNow draws them.
    pub boxes: Vec<CellBox>,
}

/// What a page shows: lines and the cells of tables.
#[derive(Default)]
pub(crate) struct Placed {
    pub lines: Vec<PrintedLine>,
    pub tables: Vec<PlacedTable>,
}

/// A table's cells on a page, and where its top left corner is.
pub(crate) struct PlacedTable {
    pub corner: (f64, f64),
    pub boxes: Vec<CellBox>,
}

/// What a line of the column holds: a paragraph's line, or a table, which goes on one page
/// whole (T2 long: WriteNow refuses a table taller than a page).
#[derive(Clone, Debug)]
pub enum Item {
    Line(usize, Line),
    /// The table before this paragraph.
    Table(usize),
}

impl Item {
    fn paragraph(&self) -> usize {
        match self {
            Item::Line(p, _) | Item::Table(p) => *p,
        }
    }
}

/// A table's cells and their text, placed with the table's top left corner at `(x, y)`. It stands
/// before `paragraph` of `home`; `numbers` are those its first cell shows.
pub(crate) fn table_cells(
    out: &mut Placed,
    (home, paragraph): (Home, usize),
    table: &Table,
    (x, y): (f64, f64),
    metrics: &dyn Metrics,
    mut numbers: Numbers,
) {
    let mut boxes = Vec::with_capacity(table.cells.len());
    for (c, cell) in table.cells.iter().enumerate() {
        let r = cell.rect;
        let (left, top) = (x + f64::from(r.left), y + f64::from(r.top));
        boxes.push(CellBox {
            x: left,
            y: top,
            width: f64::from(r.right - r.left),
            height: f64::from(r.bottom - r.top),
            fill: cell.format.fill,
            lines: cell.format.borders.map(|b| b[0]),
        });
        let layout = crate::table::cell_layout(cell, metrics, numbers);
        numbers = numbers.after(cell.story.notes());
        let (dx, dy) = (left + crate::table::INSET, top + crate::table::INSET);
        for (k, lines) in layout.paragraphs.iter().enumerate() {
            for (l, line) in lines.iter().enumerate() {
                let top = dy + layout.tops[k] + line.top;
                let line = (k, line, l + 1 == lines.len());
                out.lines.push(PrintedLine::new(Part::Cell(home, paragraph, c), line, top, dx));
            }
        }
    }
    out.tables.push(PlacedTable { corner: (x, y), boxes });
}

/// Where the left edge of the table before a paragraph lies.
pub fn table_left(doc: &Document, paragraph: usize) -> f64 {
    doc.body.paragraphs[paragraph]
        .table_before
        .as_deref()
        .map_or(0.0, |t| t.left(doc.paper.column_width().as_points()))
}

/// The main text as one column for [`paginate`]: its lines, each with its paragraph and
/// layout, and the footnotes' line heights. The n-th footnote reference belongs to the n-th
/// footnote.
pub struct Column {
    pub lines: Vec<ColumnLine>,
    pub body: Vec<Item>,
    pub notes: Vec<Vec<f64>>,
}

pub fn column(doc: &Document, metrics: &dyn Metrics) -> Column {
    let metrics = &Widths::new(metrics, doc.paper.fractional);
    let mut lines = Vec::new();
    let mut body = Vec::new();
    let mut y = 0.0;
    let mut note = 0;
    let numbers = Numbers::of(&doc.numbering);
    let kept = doc.body.kept_runs();
    for (i, p) in doc.body.paragraphs.iter().enumerate() {
        let gaps = doc.body.gaps(i);
        if let Some(t) = &p.table_before {
            let before = note;
            note += p.table_marks().notes;
            let notes = before.min(doc.footnotes.len())..note.min(doc.footnotes.len());
            y += gaps[0];
            lines.push(ColumnLine {
                top: y,
                height: t.height(),
                gap: gaps[0],
                break_before: p.break_before,
                kept: kept[i],
                table: true,
                picture: None,
                notes,
            });
            y += t.height();
            body.push(Item::Table(i));
        }
        let frame = Frame::new(&p.format, doc.paper.column_width());
        for (k, line) in lay_out_in(p, metrics, &frame, &numbers.after(note)).into_iter().enumerate() {
            let refs = p.text()[line.range.clone()].chars().filter(|&c| c == special::FOOTNOTE).count();
            let notes = note.min(doc.footnotes.len())..(note + refs).min(doc.footnotes.len());
            note += refs;
            let gap = if k == 0 { gaps[1] } else { 0.0 };
            y += gap;
            lines.push(ColumnLine {
                top: y,
                height: line.height,
                gap,
                break_before: if k == 0 && p.table_before.is_none() { p.break_before } else { Break::None },
                kept: kept[i],
                table: false,
                picture: p.has(special::GRAPHIC).then_some(i),
                notes,
            });
            y += line.height;
            body.push(Item::Line(i, line));
        }
    }
    Column { lines, body, notes: note_heights(doc, metrics) }
}

/// The footnotes' line heights, in order; a table is one line.
pub fn note_heights(doc: &Document, metrics: &dyn Metrics) -> Vec<Vec<f64>> {
    let metrics = &Widths::new(metrics, doc.paper.fractional);
    (0..doc.footnotes.len()).map(|i| StoryLines::note(i, doc, metrics).heights()).collect()
}

/// How high the text of a header or a footer is.
pub(crate) fn band_height(doc: &Document, story: &Story, metrics: &dyn Metrics) -> f64 {
    let metrics = &OnPaper(Widths::new(metrics, doc.paper.fractional));
    let first = usize::from(doc.numbering.first_page);
    StoryLines::band(story, first, doc, metrics).heights().iter().sum()
}

/// A header's, footer's or note's lines and tables (PA1 table-head, table-note), one below the other.
pub(crate) struct StoryLines<'a> {
    story: &'a Story,
    width: Twips,
    metrics: &'a dyn Metrics,
    numbers: Numbers,
    /// Each with whether it is its paragraph's last line.
    pub items: Vec<(Item, bool)>,
    /// The room above each of them, and that below the last one.
    gaps: Vec<f64>,
    below: f64,
}

impl<'a> StoryLines<'a> {
    /// A header or footer on the page with that number, laid out over the paper's width.
    pub fn band(story: &'a Story, page: usize, doc: &Document, metrics: &'a dyn Metrics) -> StoryLines<'a> {
        let numbers = Numbers { page, ..Numbers::of(&doc.numbering) };
        StoryLines::new(story, doc.paper.width, numbers, metrics)
    }

    /// The document's `i`-th note, from 0, laid out over a column's width (P18 notethree).
    pub fn note(i: usize, doc: &'a Document, metrics: &'a dyn Metrics) -> StoryLines<'a> {
        let numbers = Numbers::of(&doc.numbering);
        let numbers = Numbers { note: numbers.note + i, ..numbers };
        StoryLines::new(&doc.footnotes[i], doc.paper.column_width(), numbers, metrics)
    }

    fn new(story: &'a Story, width: Twips, numbers: Numbers, metrics: &'a dyn Metrics) -> StoryLines<'a> {
        let mut items = Vec::new();
        let mut gaps = Vec::new();
        for (i, p) in story.paragraphs.iter().enumerate() {
            let above = story.gaps(i);
            items.extend(p.table_before.iter().map(|_| (Item::Table(i), false)));
            gaps.extend(p.table_before.iter().map(|_| above[0]));
            let frame = Frame::new(&p.format, width);
            let laid = lay_out_in(p, metrics, &frame, &numbers);
            let count = laid.len();
            gaps.extend((0..count).map(|k| if k == 0 { above[1] } else { 0.0 }));
            items.extend(laid.into_iter().enumerate().map(|(k, line)| (Item::Line(i, line), k + 1 == count)));
        }
        StoryLines { story, width, metrics, numbers, items, gaps, below: story.gap_below() }
    }

    /// The rule above the notes, where they go on with this one's `n`-th line at `top`, `shift` points
    /// from the paper's left edge: half a point thick, from where that line starts for a quarter of the
    /// width its ruler gives it (P6, P7; P18 note, notethree, noteruled, notefirst).
    pub fn rule_above(&self, n: usize, top: f64, shift: f64) -> Rect {
        let item = &self.items[n].0;
        let ruler = &self.story.paragraphs[item.paragraph()].format;
        let left = match item {
            Item::Line(_, line) if line.range.start == 0 => ruler.first_line,
            _ => ruler.left_margin,
        };
        let (left, right) = (left.as_points(), (self.width - ruler.right_margin).as_points());
        let width = ((right - left) / 4.0).floor().max(0.0) + 0.5;
        Rect { x: left + shift, y: top - RULE_ABOVE_NOTES, width, height: 0.5 }
    }

    /// How high the `n`-th of them is with the room around it.
    pub fn height(&self, n: usize) -> f64 {
        let height = match &self.items[n].0 {
            Item::Line(_, line) => line.height,
            Item::Table(p) => self.story.paragraphs[*p].table_before.as_ref().map_or(0.0, |t| t.height()),
        };
        self.gaps[n] + height + if n + 1 == self.items.len() { self.below } else { 0.0 }
    }

    pub fn heights(&self) -> Vec<f64> {
        (0..self.items.len()).map(|n| self.height(n)).collect()
    }

    /// Puts one of them, with the room above it, at `top`, `shift` points to the right, on the page with that
    /// number: a note is laid out before its page is known.
    pub fn place(&self, out: &mut Placed, (part, page): (Part, usize), n: usize, top: f64, shift: f64) {
        let top = top + self.gaps[n];
        let numbers = Numbers { page, ..self.numbers };
        match &self.items[n] {
            (Item::Line(p, line), last) => {
                let on_page =
                    with_page(&self.story.paragraphs[*p], line, self.width, || numbers, self.metrics);
                let line = on_page.as_ref().unwrap_or(line);
                out.lines.push(PrintedLine::new(part, (*p, line, *last), top, shift));
            }
            (Item::Table(p), _) => {
                let Some(table) = self.story.paragraphs[*p].table_before.as_deref() else { return };
                table_cells(
                    out,
                    (part.home(), *p),
                    table,
                    (table.left(self.width.as_points()) + shift, top),
                    self.metrics,
                    numbers,
                );
            }
        }
    }
}

/// The pages of a document. Headers and footers apply from the first page; a header or footer
/// marker in the main text makes the next one apply from the page the marker is on.
pub fn print(doc: &Document, metrics: &dyn Metrics) -> Vec<PrintedPage> {
    let metrics = &OnPaper(Widths::new(metrics, doc.paper.fractional));
    let frame = PageFrame::of(&doc.paper);
    let Column { lines: column, body, notes } = column(doc, metrics);
    let windows = paginate(&column, &notes, &frame);
    let bands = bands_of(doc, &body, &windows);
    let height = doc.paper.height.as_points();
    let column_width = doc.paper.column_width().as_points();
    // A note that goes over many pages is laid out once.
    let mut latest: Option<(usize, StoryLines)> = None;
    (0..bands.len())
        .map(|k| {
            let mut placed = Placed::default();
            let [header, footer] = bands[k];
            let number = k + usize::from(doc.numbering.first_page);
            if let Some(story) = doc.headers.get(header) {
                band(
                    &mut placed,
                    (Part::Header(header), number),
                    story,
                    0.0,
                    doc.paper.header.as_points(),
                    doc,
                    metrics,
                );
            }
            let mut rules = Vec::new();
            for window in windows.iter().filter(|w| w.page == k) {
                // A column's lines lie its number of column widths to the right (P12).
                let shift = window.column as f64 * column_width;
                for n in window.lines.clone() {
                    let top = window.line_y(n, column[n].top);
                    let (paragraph, line) = match &body[n] {
                        Item::Line(p, line) => (*p, line),
                        Item::Table(p) => {
                            let table = doc.body.paragraphs[*p].table_before.as_deref().expect("a table");
                            let left = table_left(doc, *p) + shift;
                            let numbers = Numbers { page: number, ..Numbers::of(&doc.numbering) }
                                .after(doc.body.notes_before(*p, Some(0)));
                            table_cells(&mut placed, (Home::Body, *p), table, (left, top), metrics, numbers);
                            continue;
                        }
                    };
                    let last = body
                        .get(n + 1)
                        .is_none_or(|next| next.paragraph() != paragraph || matches!(next, Item::Table(_)));
                    let on_page = on_page(doc, paragraph, line, number, metrics);
                    let line = on_page.as_ref().unwrap_or(line);
                    placed.lines.push(PrintedLine::new(Part::Body, (paragraph, line, last), top, shift));
                }
                if let Some(mut y) = window.notes_top {
                    let mut line = window.lines.len();
                    for (k, part) in window.notes.iter().enumerate() {
                        let known = latest.take().filter(|(note, _)| *note == part.note);
                        let story = known
                            .map_or_else(|| StoryLines::note(part.note, doc, metrics), |(_, story)| story);
                        for n in part.lines.clone() {
                            let top = y + window.spread_before(line);
                            if k == 0 && n == part.lines.start {
                                rules.push(story.rule_above(n, top, shift));
                            }
                            story.place(&mut placed, (Part::Footnote(part.note), number), n, top, shift);
                            y += story.height(n);
                            line += 1;
                        }
                        latest = Some((part.note, story));
                    }
                }
            }
            if let Some(story) = doc.footers.get(footer) {
                let top = height - doc.paper.footer.as_points();
                band(
                    &mut placed,
                    (Part::Footer(footer), number),
                    story,
                    top,
                    doc.paper.footer.as_points(),
                    doc,
                    metrics,
                );
            }
            let shift = doc.paper.shift(number).as_points();
            let Placed { mut lines, tables } = placed;
            let mut boxes: Vec<CellBox> = tables.into_iter().flat_map(|t| t.boxes).collect();
            for line in &mut lines {
                line.edges.shift(shift);
            }
            boxes.iter_mut().for_each(|b| b.x += shift);
            rules.iter_mut().for_each(|r| r.x += shift);
            PrintedPage { number, shift, rules, lines, boxes }
        })
        .collect()
}

/// Which header and footer each page shows, as indices into the document's.
pub(crate) fn bands(doc: &Document, metrics: &dyn Metrics) -> Vec<[usize; 2]> {
    let metrics = &OnPaper(Widths::new(metrics, doc.paper.fractional));
    let Column { lines, body, notes } = column(doc, metrics);
    bands_of(doc, &body, &paginate(&lines, &notes, &PageFrame::of(&doc.paper)))
}

fn bands_of(doc: &Document, body: &[Item], windows: &[Page]) -> Vec<[usize; 2]> {
    let [header_from, footer_from] = markers_of(doc, body, windows);
    let count = windows.last().map_or(0, |w| w.page + 1);
    (0..count)
        .map(|k| [in_force(doc, &header_from, false, k), in_force(doc, &footer_from, true, k)])
        .collect()
}

/// The pages (from 0) that the markers of headers and of footers are on, each with the number of its story.
fn markers_of(doc: &Document, body: &[Item], windows: &[Page]) -> [Vec<(usize, usize)>; 2] {
    let page_of = |line: usize| windows.iter().find(|w| w.lines.contains(&line)).map_or(0, |w| w.page);
    let (mut header_from, mut footer_from) = (Vec::new(), Vec::new());
    for (n, item) in body.iter().enumerate() {
        // A marker in a table's cell counts too (T6 header).
        let marks = match item {
            Item::Line(i, line) => {
                let p = &doc.body.paragraphs[*i];
                let (before, to) = (p.marks_to(line.range.start), p.marks_to(line.range.end));
                (to.headers - before.headers, to.footers - before.footers)
            }
            Item::Table(p) => {
                let marks = doc.body.paragraphs[*p].table_before.as_ref().expect("a table").marks();
                (marks.headers, marks.footers)
            }
        };
        for (from, count) in [(&mut header_from, marks.0), (&mut footer_from, marks.1)] {
            for _ in 0..count {
                from.push((page_of(n), from.len() + 1));
            }
        }
    }
    [header_from, footer_from]
}

/// Where headers and footers begin, and what is at the top of each page.
pub(crate) struct Starts {
    /// The page (from 0) of each marker, whether it is a footer's, and the number of its story; in the order of the
    /// pages.
    pub bands: Vec<(usize, (bool, usize))>,
    /// What is at the top of each page, if it has any main text.
    pub tops: Vec<Option<Top>>,
}

/// The first line of a page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Top {
    pub paragraph: usize,
    /// Whether it is the paragraph's text and not the table before it.
    pub after_table: bool,
    /// Where in the text the line begins.
    pub offset: usize,
}

pub(crate) fn starts(doc: &Document, metrics: &dyn Metrics) -> Starts {
    let metrics = &OnPaper(Widths::new(metrics, doc.paper.fractional));
    let Column { lines, body, notes } = column(doc, metrics);
    let windows = paginate(&lines, &notes, &PageFrame::of(&doc.paper));
    let [headers, footers] = markers_of(doc, &body, &windows);
    let of =
        |footer: bool, from: Vec<(usize, usize)>| from.into_iter().map(move |(page, n)| (page, (footer, n)));
    let mut bands: Vec<_> = of(false, headers).chain(of(true, footers)).collect();
    bands.sort_by_key(|(page, _)| *page);
    let count = windows.last().map_or(0, |w| w.page + 1);
    let mut tops = vec![None; count];
    for window in &windows {
        let first = window.lines.clone().next().map(|n| match &body[n] {
            Item::Line(p, line) => Top { paragraph: *p, after_table: true, offset: line.range.start },
            Item::Table(p) => Top { paragraph: *p, after_table: false, offset: 0 },
        });
        tops[window.page] = tops[window.page].or(first);
    }
    Starts { bands, tops }
}

/// A line of the main text on the page with that number, if it shows it: the page is only known once the
/// lines are, and what stands behind the number moves with its digits.
pub fn on_page(
    doc: &Document,
    paragraph: usize,
    line: &Line,
    page: usize,
    metrics: &dyn Metrics,
) -> Option<Line> {
    let numbers = || {
        let numbers = Numbers::of(&doc.numbering).after(doc.body.notes_before(paragraph, None));
        Numbers { page, ..numbers }
    };
    with_page(&doc.body.paragraphs[paragraph], line, doc.paper.column_width(), numbers, metrics)
}

/// A line of a paragraph with its page's number among `numbers`, if it shows that.
fn with_page(
    p: &Paragraph,
    line: &Line,
    width: Twips,
    numbers: impl FnOnce() -> Numbers,
    metrics: &dyn Metrics,
) -> Option<Line> {
    if !p.text()[line.range.clone()].contains(special::PAGE_NUMBER) {
        return None;
    }
    let edges = renumbered(p, metrics, &Frame::new(&p.format, width), &line.range, &numbers());
    Some(Line { edges: edges.into(), ..line.clone() })
}

/// The header (`footer` false) or footer page `page` (from 0) shows, given the pages the
/// markers lie on and the stories they bring in: the last marker on or before the page whose
/// story is for pages with its number, odd or even (V6; the number, counted from the Starting
/// Page Number, not the place: P14), else the default one.
pub(crate) fn in_force(doc: &Document, from: &[(usize, usize)], footer: bool, page: usize) -> usize {
    from.iter()
        .filter(|&&(p, i)| {
            p <= page && doc.pages(footer, i).includes(page + usize::from(doc.numbering.first_page))
        })
        .map(|&(_, i)| i)
        .next_back()
        .unwrap_or(0)
}

/// A header or footer on the page with that number, laid out from `top`: the lines that start within its
/// height (P6: a sixth 16-point line in a 65-point header is left out, the fifth printed).
pub(crate) fn band(
    out: &mut Placed,
    (part, page): (Part, usize),
    story: &Story,
    top: f64,
    height: f64,
    doc: &Document,
    metrics: &dyn Metrics,
) {
    let mut y = 0.0;
    let story = StoryLines::band(story, page, doc, metrics);
    for n in 0..story.items.len() {
        if y + story.gaps[n] < height {
            story.place(out, (part, page), n, top + y, 0.0);
        }
        y += story.height(n);
    }
}

/// A printed line's pieces of text: the page number field shows the page's number, a
/// footnote reference and a footnote's number field the note's number, header and footer
/// markers nothing (P6, P7), and date and time fields what `metrics` gives them, on paper the
/// time of printing (P16). Pieces keep the positions the layout gave the field characters.
/// On a page in the window, with `metrics` showing markers (Show Markers), the markers show
/// nothing, as their icons stand in their place (MK3: a header's page number).
pub fn pieces(doc: &Document, page: &PrintedPage, line: &PrintedLine, metrics: &dyn Metrics) -> Vec<Piece> {
    let markers = metrics.shows_markers();
    let story = line.story(doc);
    let paragraph = &story.paragraphs[line.paragraph];
    let first_note = usize::from(doc.numbering.first_note.max(1));
    // For the few lines that have one: it goes through all of the text before them.
    let notes_before = || {
        let story = match line.part {
            Part::Body => doc.body.notes_before(line.paragraph, None),
            Part::Cell(Home::Body, p, c) => {
                doc.body.notes_before(p, Some(c)) + story.notes_before(line.paragraph, None)
            }
            _ => 0,
        };
        first_note - 1 + paragraph.notes_to(line.range.start) + story
    };
    let mut note = None;
    let laid = line.laid();
    let auto = doc.numbering.auto_notes;
    view::pieces(paragraph, &laid, line.last, |c| match c {
        c if markers && special::is_marker(c) => Some(String::new()),
        special::PAGE_NUMBER => Some(page.number.to_string()),
        // Without Auto-Number Footnotes, references and notes show no number (P14).
        special::FOOTNOTE | special::FOOTNOTE_NUMBER if !auto => Some(String::new()),
        special::FOOTNOTE => {
            let number = note.unwrap_or_else(notes_before) + 1;
            note = Some(number);
            Some(number.to_string())
        }
        special::FOOTNOTE_NUMBER => match line.part.home() {
            Home::Footnote(n) => Some((n + first_note).to_string()),
            _ => Some(String::new()),
        },
        special::HEADER | special::FOOTER => Some(String::new()),
        special::DATE | special::TIME => Some(metrics.field(c).unwrap_or_default()),
        _ => None,
    })
}

/// A printed line's text, as [`pieces`] shows it.
pub fn line_text(doc: &Document, page: &PrintedPage, line: &PrintedLine, metrics: &dyn Metrics) -> String {
    pieces(doc, page, line, metrics).into_iter().map(|p| p.text).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// T1c, T2, T4d and P20: the cells WriteNow printed, against ours: each filled rectangle and each
    /// line, in the order drawn.
    #[test]
    fn lab_table_boxes() {
        use crate::layout::ScreenMetrics;
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        let printouts = (1..=8)
            .map(|k| ("T1c", format!("g{k}")))
            .chain(["text", "heading", "tabend", "shifttab", "f7big", "f8big"].map(|n| ("T2", n.to_owned())))
            .chain(["print", "print-note"].map(|n| ("TH1", n.to_owned())))
            .chain(["s2", "s4", "s5", "s6"].map(|s| ("T4d", format!("print-{s}"))))
            .chain(P20.split_whitespace().map(|n| ("P20", n.to_owned())));
        let mut seen = 0;
        for (experiment, name) in printouts {
            let dir = lab.join("docs").join(experiment);
            // T4d printed what T4b had saved.
            let file = match name.strip_prefix("print-").filter(|_| experiment == "T4d") {
                Some(style) => lab.join("docs/T4b").join(format!("{style}.wn")),
                None => dir.join(format!("{name}.wn")),
            };
            let (Ok(ps), Ok(wn)) = (std::fs::read(dir.join(format!("{name}.ps"))), std::fs::read(file))
            else {
                continue;
            };
            let ps = crate::mac_roman::decode(&ps).replace('\r', "\n");
            let doc = crate::wn::read(&wn).unwrap();
            let pages = print(&doc, &metrics);
            for (number, page) in ps.split("%%Page: ").skip(1).enumerate() {
                // "42 65 94 22 rF" in the grey "1 G" (white) or "0 G" set, which gS saves and gR
                // restores; a page starts black.
                let mut theirs = Vec::new();
                let (mut white, mut saved) = (false, Vec::new());
                for line in page.lines() {
                    let words: Vec<&str> = line.split_whitespace().collect();
                    for (i, w) in words.iter().enumerate() {
                        match *w {
                            "gS" => saved.push(white),
                            "gR" => white = saved.pop().unwrap_or(false),
                            "G" if i > 0 => white = words[i - 1] == "1",
                            "rF" if i >= 4 => {
                                let n = |s: &str| s.parse::<f64>().unwrap();
                                let [x, y, w, h] = [0, 1, 2, 3].map(|k| n(words[i - 4 + k]));
                                theirs.push((x + 30.0, y + 31.0, w, h, white));
                            }
                            _ => {}
                        }
                    }
                }
                // "42 66 -1 1 198 65 1 42 65 @a": the level line from 42,65 to 198,66;
                // "-1 -1 198 87 1 1 197 65 @b": the upright one from 197,65 to 198,87.
                // Dotted ones have a pen of half a point, and a pattern of rows or columns.
                let lines: Vec<Stroke> = page
                    .lines()
                    .filter(|l| l.ends_with("@a") || l.ends_with("@b"))
                    .map(|l| {
                        let n: Vec<f64> = l.split(' ').filter_map(|w| w.parse().ok()).collect();
                        let [x0, y0, x1, y1] =
                            if n.len() == 9 { [n[7], n[8], n[4], n[1]] } else { [n[6], n[7], n[2], n[3]] };
                        let (width, height) = (x1 - x0, y1 - y0);
                        let dotted = width.min(height) == 0.5;
                        let mut line = Stroke { x: x0 + 30.0, y: y0 + 31.0, width, height, dotted };
                        if dotted {
                            line.start_black();
                        }
                        line
                    })
                    // The rule above a note.
                    .filter(|l| l.width != 117.5)
                    .collect();
                let ours: Vec<(f64, f64, f64, f64, bool)> = pages[number]
                    .boxes
                    .iter()
                    .map(|b| (b.x, b.y, b.width, b.height, b.fill == Rgb::WHITE))
                    .collect();
                assert_eq!(ours, theirs, "{experiment} {name}");
                let drawn: Vec<Stroke> = pages[number].boxes.iter().flat_map(CellBox::strokes).collect();
                for (k, (ours, theirs)) in drawn.iter().zip(&lines).enumerate() {
                    assert_eq!(ours, theirs, "{experiment} {name}: line {k}");
                }
                assert_eq!(drawn.len(), lines.len(), "{experiment} {name}");
            }
            seen += 1;
        }
        eprintln!("{seen} printed tables");
    }

    /// L17: signs at the margin, alignment, tab stops and mixed fonts, line by line: the text of
    /// each printed line, where its stretches of text start and how far it is below the line
    /// before it.
    #[test]
    fn lab_paper_lines_l17() {
        use crate::layout::{ScreenMetrics, tests::printed_lines};
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        // Blank stretches are dropped from theirs, from ours only where a whole line is blank.
        let blank = |text: &str| {
            text.trim_matches([' ', '\t', '\u{a0}']).is_empty() || text.ends_with("\u{2014}\u{2014}")
        };
        /// A line: its page, its baseline, its stretches of text with their left edges, and
        /// whether its height is one WriteNow is fickle about (spec/layout.md): it wraps at a
        /// space of another font and size than the word before it, or in the document's first
        /// line of another size.
        #[derive(Debug)]
        struct Row {
            page: usize,
            y: f64,
            parts: Vec<(f64, String)>,
            fickle: bool,
        }
        fn rows(page: usize, parts: impl Iterator<Item = (f64, f64, String, bool)>) -> Vec<Row> {
            let mut rows: Vec<Row> = Vec::new();
            for (x, y, text, fickle) in parts {
                match rows.last_mut() {
                    Some(row) if row.y == y => row.parts.push((x, text)),
                    _ => rows.push(Row { page, y, parts: vec![(x, text)], fickle }),
                }
            }
            rows
        }
        // Spaces at the end of a line or before a tab are not always printed.
        let solid = |s: &str| s.chars().filter(|c| !matches!(c, ' ' | '\t')).collect::<String>();
        let text = |row: &Row| row.parts.iter().map(|p| solid(&p.1)).collect::<String>();
        let starts = |row: &Row| {
            let mut at = 0;
            let mut starts = Vec::new();
            for (x, piece) in &row.parts {
                starts.push((at, *x));
                at += solid(piece).len();
            }
            starts
        };
        let mut failures = Vec::new();
        let mut seen = 0;
        let names = "signs align tabs fonts edges wide halves tabs2 align2 italics breaks justify tabs3 \
                     heights more spaces slants f-align f-tabs f-halves f-tabs2 f-italics";
        // The same texts with Fractional Widths off and on.
        let letters = "geneva newyork times helvetica courier monaco bars set table";
        let letters = letters.split(' ').flat_map(|name| [format!("FW1/{name}"), format!("FW1/f-{name}")]);
        for name in names.split_whitespace().map(|name| format!("L17/{name}")).chain(letters) {
            let dir = lab.join("docs");
            let (Ok(ps), Ok(doc)) = (
                std::fs::read(dir.join(format!("{name}.ps"))),
                std::fs::read(dir.join(format!("{name}.wn"))),
            ) else {
                continue;
            };
            let doc = crate::wn::read(&doc).unwrap();
            let theirs: Vec<Row> = printed_lines(&crate::mac_roman::decode(&ps))
                .into_iter()
                .enumerate()
                .flat_map(|(n, page)| {
                    let page = page.into_iter().filter(|(_, _, t)| !blank(t));
                    rows(n, page.map(|(x, y, t)| (x + 30.0, y + 31.0, t, false)))
                })
                .collect();
            // The driver prints these from the Symbol font, which holds them for every font, at codes
            // that are other characters in Mac Roman.
            let symbols = [('°', '∞'), ('≤', '£'), ('÷', '∏'), ('≠', 'π'), ('∞', '•'), ('µ', 'm')];
            let driven = |s: String| -> String {
                s.chars().map(|c| symbols.iter().find(|(a, _)| *a == c).map_or(c, |(_, b)| *b)).collect()
            };
            let fickle = |line: &PrintedLine| {
                let p = &line.story(&doc).paragraphs[line.paragraph];
                let shown = p.text()[line.range.clone()].trim_end_matches(' ').len();
                let space = line.range.start + shown;
                let (word, space) = (p.format_at(space), p.format_after(space));
                !line.last
                    && shown > 0
                    && word.size != space.size
                    && (word.font != space.font || line.paragraph == 0)
            };
            let ours: Vec<Row> = print(&doc, &metrics)
                .iter()
                .enumerate()
                .flat_map(|(n, page)| {
                    let parts = page.lines.iter().flat_map(|line| {
                        let pieces = pieces(&doc, page, line, &metrics);
                        // The driver gives a place for the first piece, raised if that is, and
                        // goes on from there.
                        let raised = pieces.first().map_or(0, |p| p.format.vertical.shift());
                        let y = line.top + line.baseline - f64::from(raised);
                        let fickle = fickle(line);
                        // With Fractional Widths the driver starts anew inside a justified line.
                        let fractional = doc.paper.fractional && name.starts_with("FW1");
                        let edges =
                            line.edges.iter().zip(line.edges.iter().skip(1)).filter(move |_| fractional);
                        let text = line.story(&doc).paragraphs[line.paragraph].text();
                        let single = edges.map(move |(a, b)| (a.1, y, text[a.0..b.0].to_owned(), fickle));
                        let pieces = pieces.into_iter().filter(move |_| !fractional);
                        single.chain(pieces.map(move |p| (p.x, y, driven(p.text), fickle)))
                    });
                    let mut rows = rows(n, parts);
                    // The driver prints a long row of em dashes some other way.
                    rows.retain(|row| !row.parts.iter().all(|(_, t)| blank(t)));
                    rows
                })
                .collect();
            seen += theirs.len();
            if std::env::var("L17_ALL").is_ok_and(|all| all == name) {
                let show = |rows: &[Row]| {
                    let row = |r: &Row| {
                        let parts: Vec<String> = r.parts.iter().map(|p| format!("{}:{}", p.0, p.1)).collect();
                        format!("{} {}", r.y, parts.join(" / "))
                    };
                    rows.iter().map(row).collect::<Vec<_>>().join("\n")
                };
                eprintln!("THEIRS\n{}\nOURS\n{}", show(&theirs), show(&ours));
            }
            if theirs.len() != ours.len() {
                failures.push(format!("{name}: {} lines, ours {}", theirs.len(), ours.len()));
            }
            let any_fickle = ours.iter().any(|r| r.fickle);
            for (i, (t, o)) in theirs.iter().zip(&ours).enumerate() {
                // How far below the line before it on the page.
                let step = |rows: &[Row]| match i.checked_sub(1) {
                    Some(k) if rows[k].page == rows[i].page => Some(rows[i].y - rows[k].y),
                    _ => None,
                };
                // Where a line's height is fickle, so is what fits on the page.
                let same_step = match (step(&theirs), step(&ours)) {
                    (Some(a), Some(b)) => a == b || o.fickle || ours[i - 1].fickle,
                    (None, None) => t.y == o.y || o.fickle,
                    _ => any_fickle,
                };
                // The driver goes on without a new place where only the font changes.
                let our_starts = starts(o);
                // It gives places in whole points, and to a stretch before the place a whole width.
                let near = if doc.paper.fractional { 0.75 } else { 0.0 };
                // A decimal comma is on the stop here, where WriteNow has the text's end (L18).
                let after = if text(t) == "1234,56" { ",56" } else { "" };
                let format = crate::format::CharFormat::default();
                let further: f64 = after.chars().map(|c| metrics.advance(&format, c)).sum();
                let ours = |s: &(usize, f64)| {
                    our_starts.iter().any(|o| o.0 == s.0 && (o.1 - further - s.1).abs() <= near)
                };
                if !same_step || text(t) != text(o) || !starts(t).iter().all(ours) {
                    failures.push(format!("{name}: {t:?}\n   ours {o:?}"));
                }
            }
        }
        eprintln!("compared {seen} printed lines");
        assert!(failures.is_empty(), "{} differ:\n{}", failures.len(), failures.join("\n"));
    }

    /// G1 to G3, H1, H2 and F7: where WriteNow lets each picture show on paper, page by page.
    #[test]
    fn lab_pictures_printed() {
        use crate::layout::ScreenMetrics;
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        let mut failures = Vec::new();
        let mut seen = 0;
        for experiment in ["G1", "G2", "G3", "H1", "H2", "F7"] {
            let Ok(dir) = std::fs::read_dir(lab.join("docs").join(experiment)) else { continue };
            for path in dir.map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "ps")) {
                let Ok(doc) = std::fs::read(path.with_extension("wn")) else { continue };
                let doc = crate::wn::read(&doc).unwrap();
                let ps = crate::mac_roman::decode(&std::fs::read(&path).unwrap());
                // "81 49 100 60 rC" clips to a picture, from (30, 31) on the paper, the first one
                // on a line without the "gS" before it; a page's and a line's clips start at 0.
                let cells: Vec<[f64; 4]> = print(&doc, &metrics)
                    .iter()
                    .flat_map(|page| &page.boxes)
                    .map(|b| [b.x - 30.0, b.y - 31.0, b.width, b.height])
                    .flat_map(|[x, y, w, h]| [[x, y, w, h], [x + 3.0, y + 3.0, w - 6.0, h - 6.0]])
                    .collect();
                let theirs: Vec<Vec<[f64; 4]>> = ps
                    .split("%%Page:")
                    .skip(1)
                    .map(|page| {
                        page.split(['\r', '\n'])
                            .filter_map(|l| {
                                let l = l.strip_suffix(" rC")?.trim_start_matches("gS ");
                                let numbers: Vec<f64> = l.split(' ').map_while(|n| n.parse().ok()).collect();
                                let clip: [f64; 4] = numbers.try_into().ok()?;
                                (clip[0] != 0.0 && !cells.contains(&clip)).then_some(clip)
                            })
                            .collect()
                    })
                    .collect();
                let ours: Vec<Vec<[f64; 4]>> = print(&doc, &metrics)
                    .iter()
                    .map(|page| {
                        let mut clips = Vec::new();
                        for l in &page.lines {
                            for p in pieces(&doc, page, l, &metrics) {
                                let Some(g) = &p.graphic else { continue };
                                let baseline = l.top + l.baseline - f64::from(p.format.vertical.shift());
                                let [top, left, bottom, right] = picture_shows(g);
                                let top = (baseline + top).max(l.top);
                                let bottom = (baseline + bottom).min(l.top + l.height);
                                // Nothing shows beyond the paper's printed part, 552 points
                                // wide, or within 3 points of a cell's edges.
                                let end = match l.part {
                                    Part::Cell(_, _, cell) => {
                                        page.boxes[cell].x + page.boxes[cell].width - 3.0
                                    }
                                    _ => 582.0,
                                };
                                let (left, right) = (p.x + left, (p.x + right).min(end));
                                clips.push([left - 30.0, top - 31.0, right - left, bottom - top]);
                            }
                        }
                        clips
                    })
                    .collect();
                if ours != theirs {
                    failures.push(format!("{}\n  WriteNow {theirs:?}\n  ours     {ours:?}", path.display()));
                }
                seen += 1;
            }
        }
        assert!(failures.is_empty(), "{} of {seen} differ:\n{}", failures.len(), failures.join("\n"));
        eprintln!("{seen} printouts");
    }

    /// The part of a picture's frame that the picture covers: top, left, bottom, right.
    fn picture_shows(g: &crate::graphic::Graphic) -> [f64; 4] {
        let (f, p) = (g.frame(), g.picture());
        [f[0].max(p[0]), f[1].max(p[1]), f[2].min(p[2]), f[3].min(p[3])]
    }

    /// Tables on pages (P20), but for those with lines that WriteNow prints on no page or off the paper.
    const P20: &str = "early low edge lowkept edgekept nearkept two two25 pair longlow new newlow newlong \
        newpair newedit tall colsleft colsright";

    /// Without mid, tall, taller, keepafter and keepfirst, with lines off the paper (`paginate::section`, `runs`).
    const P18: &str = "colone coltwo colthree collast pagetwo pagelast colpage note notelast notelong notes \
                       bands keep huge midlow keepexact keepforty \
                       notethree noteruled notefirst notewidths notenarrow hugelast hugebreak";

    const P21: &str =
        "high25 high35 high10 box37 two three twokept loose looserun keptloose loosebox loosethin";

    /// P6 and P7: every line WriteNow drew, page by page, against ours: the text and the
    /// baseline in the driver's coordinates (31 points below the paper's top).
    #[test]
    fn lab_bands_p6() {
        use crate::layout::{ScreenMetrics, tests::printed_lines};
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        let mut failures = Vec::new();
        let mut seen = 0;
        // Printout, the document it printed, and Number of Columns set in Page Setup.
        let printouts =
            ["hf", "hfpage", "hf6", "wnheader", "wnfooter", "wnpagenum", "wnfootnote", "wntwonotes"]
                .map(|n| ("P6", n, n, 1))
                .into_iter()
                .chain(
                    ["note10", "notes3", "notes2", "longnote", "note39", "note38", "wnsuper"]
                        .map(|n| ("P7", n, n, 1)),
                )
                .chain(["bignote", "latebig", "hugenote", "every", "twobig"].map(|n| ("P10", n, n, 1)))
                .chain([
                    ("P12", "lines2", "lines", 2),
                    ("P12", "lines3", "lines", 3),
                    ("P12", "text1", "text", 1),
                    ("P12", "text2", "text", 2),
                ])
                .chain(["c2n50", "c2n60", "c3n100", "c2w6n50", "c2s24", "c2n200"].map(|n| ("P13", n, n, 0)))
                // The documents WriteNow saved after printing them (no source).
                .chain(["both", "oddonly", "evenonly", "pair", "footodd"].map(|n| ("V6", n, "", 0)))
                .chain(["start5", "start2odd", "notes5", "noauto"].map(|n| ("P14", n, n, 0)))
                .chain(["body", "header", "shown"].map(|n| ("P16", n, "", 0)))
                .chain(["print", "print-note"].map(|n| ("TH1", n, "", 0)))
                .chain(P18.split_whitespace().map(|n| ("P18", n, n, 0)))
                .chain(P20.split_whitespace().map(|n| ("P20", n, "", 0)))
                .chain(P21.split_whitespace().map(|n| ("P21", n, "", 0)))
                .chain(
                    ["refbreaks", "refdown", "refplaces", "pages", "pagebreaks", "pagewide"]
                        .map(|n| ("P19", n, n, 0)),
                )
                .chain(
                    [
                        "frac",
                        "fractimes",
                        "bind",
                        "alternate",
                        "bindcols",
                        "landscape",
                        "a4",
                        "times",
                        "sethf",
                        "unsethf",
                        "fixgrow",
                    ]
                    .map(|n| ("P17", n, "", 0)),
                )
                .chain(
                    ["tallhead", "tallboth", "tallwide", "widetall", "a4tall", "thirteen"]
                        .map(|n| ("NS1", n, "", 0)),
                )
                .chain(["text", "heading", "tabend", "shifttab", "f7big", "f8big"].map(|n| ("T2", n, "", 0)));
        // Each page's lines by where they start, in the driver's coordinates (30 points left
        // of the paper's and 31 above it): x, the baseline's y, the text. The driver prints the
        // columns' lines in turn, row by row.
        type Lines = Vec<Vec<(f64, f64, String)>>;
        let sorted = |mut pages: Lines| -> Lines {
            for page in &mut pages {
                page.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
            }
            pages
        };
        for (experiment, name, source, columns) in printouts {
            let Ok(ps) = std::fs::read(lab.join("docs").join(experiment).join(format!("{name}.ps"))) else {
                continue;
            };
            let source = if source.is_empty() {
                lab.join("docs").join(experiment).join(format!("{name}.wn"))
            } else {
                lab.join("sources").join(experiment).join(source)
            };
            let mut doc = crate::wn::read(&std::fs::read(source).unwrap()).unwrap();
            // 0: as the file says (P13).
            if columns > 0 {
                doc.paper.columns = columns;
            }
            let ps = crate::mac_roman::decode(&ps);
            // Date and time fields print the time of printing, which the job's header gives
            // (P16): "/CreationDate(8:02 AM Wednesday, December 23, 2026)".
            let clock = creation_date(&ps).unwrap_or_default();
            let (date, time) = (
                clock.date_text(crate::words::Language::default()),
                clock.time_text(crate::words::Language::default()),
            );
            let printing = crate::layout::Shown {
                metrics: &metrics,
                markers: false,
                page_icons: false,
                date: &date,
                time: &time,
            };
            let metrics = &printing;
            let theirs = sorted(printed_lines(&ps));
            let mut ours = sorted(
                print(&doc, metrics)
                    .iter()
                    .map(|page| {
                        page.lines
                            .iter()
                            .filter_map(|l| {
                                let pieces = pieces(&doc, page, l, metrics);
                                let text = line_text(&doc, page, l, metrics).trim_end().to_owned();
                                if text.is_empty() {
                                    return None;
                                }
                                // The driver moves to a raised first piece's baseline.
                                let first = pieces.iter().find(|p| !p.text.is_empty())?;
                                let raised = first.format.vertical.shift() > 0;
                                let lift = if raised && matches!(l.part, Part::Footnote(_) | Part::Body) {
                                    4.0
                                } else {
                                    0.0
                                };
                                let [above, left, ..] = doc.paper.reach.map(f64::from);
                                Some((first.x - left, l.top + l.baseline - above - lift, text))
                            })
                            .collect()
                    })
                    .collect(),
            );
            // WriteNow prints an empty page for what stands behind the page break (docs/deviations.md).
            if name == "hugebreak" {
                ours.last_mut().unwrap().clear();
            }
            // Each page's columns: how many lines, the first and the last with their baselines.
            let brief = |pages: &Lines| -> String {
                let column = |c: &[(f64, f64, String)]| {
                    let (first, last) = (&c[0], &c[c.len() - 1]);
                    format!("{}: {} {:?} {} to {:?} {}", first.0, c.len(), first.2, first.1, last.2, last.1)
                };
                let page = |p: &Vec<(f64, f64, String)>| {
                    p.chunk_by(|a, b| a.0 == b.0).map(column).collect::<Vec<_>>().join("; ")
                };
                pages.iter().map(|p| format!("\n    {}", page(p))).collect()
            };
            if ours != theirs {
                let lines = |pages: &Lines| pages.iter().flatten().cloned().collect::<Vec<_>>();
                let (a, b) = (lines(&theirs), lines(&ours));
                let first = a.iter().zip(&b).find(|(a, b)| a != b);
                let (theirs, ours) = (brief(&theirs), brief(&ours));
                failures.push(format!("{name}: {first:?}\n  WriteNow {theirs}\n  ours {ours}"));
            }
            // The footnotes' rules: "42 y+.5 -.5 .5 159.5 y .5 42 y @a" draws one from 42,y to 159.5.
            let rule = |line: &str| -> Option<(f64, f64, f64)> {
                let n: Vec<f64> =
                    line.strip_suffix(" @a")?.split(' ').map_while(|w| w.parse().ok()).collect();
                Some((n[7], n[8], n[4] - n[7]))
            };
            let mut rules: Vec<Vec<(f64, f64, f64)>> = ps
                .split("%%Page:")
                .skip(1)
                .map(|page| {
                    // A table cell's lines are a point wide ("-1 1"); the rule half a point.
                    page.split(['\r', '\n']).filter(|l| l.contains(" -.5 .5 ")).filter_map(rule).collect()
                })
                .collect();
            rules.iter_mut().for_each(|page| page.sort_by(|a, b| a.0.total_cmp(&b.0)));
            let pages = print(&doc, metrics);
            let our_rules: Vec<Vec<(f64, f64, f64)>> = pages
                .iter()
                .map(|p| p.rules.iter().map(|r| (r.x - 30.0, r.y - 31.0, r.width)).collect())
                .collect();
            // On a page with nothing but notes it runs through their first line (P18 huge), ours above it.
            for (rules, page) in rules.iter_mut().zip(&pages) {
                if !page.lines.iter().any(|l| l.part == Part::Body) {
                    rules.iter_mut().for_each(|rule| rule.1 = page.rules[0].y - 31.0);
                }
            }
            if rules != our_rules {
                failures.push(format!("{name} rules:\n  WriteNow {rules:?}\n  ours     {our_rules:?}"));
            }
            seen += 1;
        }
        eprintln!("compared {seen} P6, P7, P10, P12, P13, P14, P16 and V6 printouts");
        assert!(failures.is_empty(), "{} differ:\n{}", failures.len(), failures.join("\n"));
    }

    /// The time a LaserWriter 8 job was made, from its header: "/CreationDate(8:02 AM
    /// Wednesday, December 23, 2026)".
    fn creation_date(ps: &str) -> Option<crate::clock::Clock> {
        let start = ps.find("/CreationDate(")? + "/CreationDate(".len();
        let text = &ps[start..start + ps[start..].find(')')?];
        let words: Vec<&str> = text.split([' ', ',', ':']).filter(|w| !w.is_empty()).collect();
        let [hour, minute, half, _, month, day, year] = words.as_slice() else { return None };
        let hour: u8 = hour.parse().ok()?;
        let month = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"]
            .iter()
            .position(|m| month.starts_with(m))?;
        Some(crate::clock::Clock {
            year: year.parse().ok()?,
            month: month as u8 + 1,
            day: day.parse().ok()?,
            hour: hour % 12 + if *half == "PM" { 12 } else { 0 },
            minute: minute.parse().ok()?,
        })
    }
}
