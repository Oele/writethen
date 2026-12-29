//! Pages: which lines of the main text go on which page, and where on the paper they are
//! printed. Measured in experiments P1 to P3 (spec/printing.md, "Pages").
//!
//! The main text is laid out as one long column. Page breaks fall on a fixed grid in it: the
//! `k`th break lies `k` windows below the text's top, and a line belongs to the page whose
//! window holds its bottom. So pages of equal lines hold 39 and 40 lines in turn (16-point
//! lines, 631-point windows). Each page covers the column from the top of its first line to
//! the top of the next page's first line, or, on the last page, to the end of its window; the
//! page is printed with that stretch centred between header and footer (P4), which with
//! headers and footers of equal height is the middle of the paper.

use std::ops::Range;

use crate::document::{Break, Paper};

/// The window is the Page Wrap Factor and this much shorter than the room between header and
/// footer (P4: the same with headers and footers of 30, 65 and 108 points; P8: on other paper,
/// reduced and in landscape; P9: with factors from 6 to 64).
pub const BEYOND_WRAP: f64 = 7.0;
/// What a page has for the text at least (see [`PageFrame::window`]).
const LEAST_WINDOW: f64 = 36.0;

/// The page around the main text: the paper's height, the header's and footer's heights and
/// the Page Wrap Factor, in points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PageFrame {
    pub paper_height: f64,
    pub header: f64,
    pub footer: f64,
    pub wrap: f64,
    /// Columns on a page, each holding one window (P12).
    pub columns: usize,
}

impl PageFrame {
    pub fn of(paper: &Paper) -> PageFrame {
        PageFrame {
            paper_height: paper.height.as_points(),
            header: paper.header.as_points(),
            footer: paper.footer.as_points(),
            wrap: paper.wrap.as_points(),
            columns: usize::from(paper.columns.max(1)),
        }
    }

    /// How far apart the page breaks lie: 631 points on US Letter with 65-point header and
    /// footer and the factor 24. Where header and footer leave no room (a header of many
    /// lines, a damaged file) half an inch, so that every page takes at least a line; what
    /// WriteNow does then is unknown.
    pub fn window(&self) -> f64 {
        (self.paper_height - self.header - self.footer - self.wrap - BEYOND_WRAP).max(LEAST_WINDOW)
    }

    /// Whether header and footer leave room for the text (see `window`).
    pub fn has_room(&self) -> bool {
        self.header + self.footer <= self.for_bands()
    }

    /// How high header and footer may be together to leave room for the text.
    pub fn for_bands(&self) -> f64 {
        self.paper_height - self.wrap - BEYOND_WRAP - LEAST_WINDOW
    }

    /// How high a page's stretch may be, in the middle of the room between header and footer, to stay as far
    /// from the paper's edges as printers of WriteNow's time could print.
    pub fn printable(&self) -> f64 {
        2.0 * (self.middle().min(self.paper_height - self.middle()) - UNPRINTED)
    }

    /// How high a page's stretch may be: that, or its window.
    fn room(&self) -> f64 {
        self.printable().max(self.window())
    }

    /// The room between header and footer: a table may be as high (T20: 652 points did fit, 673 did not).
    pub fn between(&self) -> f64 {
        (self.paper_height - self.header - self.footer).max(36.0)
    }

    /// The middle of the room between header and footer, from the paper's top: where each
    /// page's stretch of the column is centred.
    pub fn middle(&self) -> f64 {
        (self.paper_height + self.header - self.footer) / 2.0
    }
}

/// The LaserWriter's edge on US Letter, above and below (P1).
const UNPRINTED: f64 = 31.0;
/// The room between the end of a page's text window and its footnotes (P6, P7).
pub const NOTES_GAP: f64 = 6.0;
/// The footnote rule lies this far above the notes' top, half a point thick (P6, P7).
pub const RULE_ABOVE_NOTES: f64 = 4.0;

/// The lines of one footnote printed on a page.
#[derive(Clone, Debug, PartialEq)]
pub struct NotePart {
    /// The footnote, as an index into the notes given to [`paginate`].
    pub note: usize,
    /// Its lines on this page, as indices into its line heights.
    pub lines: Range<usize>,
}

/// One window of the column on a printed page: the whole page's text, or one of its columns.
#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    /// Which page the window is on, counted from 0, and which column of it.
    pub page: usize,
    pub column: usize,
    /// The lines in the window, as indices into the lines given to [`paginate`].
    pub lines: Range<usize>,
    /// The footnotes, or the parts of them, printed at the page's foot, in order.
    pub notes: Vec<NotePart>,
    /// Where the page's stretch of the column starts in the column's own coordinates.
    pub start: f64,
    /// Where the page's window starts in the column: the grid line above its first line, which
    /// may start a little above it; on a section's first page, its first line's top.
    pub grid: f64,
    /// The paper's top edge to the top of the stretch, in points; the same for all the
    /// columns of a page.
    pub top: f64,
    /// The paper's top edge to the top of the first footnote, when the page has notes, without the spread.
    pub notes_top: Option<f64>,
    /// The window's stretch: its text from its first line's top to the next window's (or to
    /// its grid line), and its notes.
    pub stretch: f64,
    /// Points added between the window's lines so that it is as tall as the page's tallest
    /// column (P13).
    pub spread: f64,
}

impl Page {
    /// Where a point `y` of the column is printed, in points from the paper's top edge,
    /// without the spread.
    pub fn paper_y(&self, y: f64) -> f64 {
        self.top + (y - self.start)
    }

    /// Where the window's line `i` (an index into the lines given to [`paginate`]), whose top
    /// lies at `y` in the column, is printed, the spread included.
    pub fn line_y(&self, i: usize, y: f64) -> f64 {
        self.paper_y(y) + self.spread_before(i.saturating_sub(self.lines.start))
    }

    /// How far the spread moves the window's `n`th line down, its notes' lines counted on after its
    /// text's. It goes into the gaps between the lines, evenly, the last gaps one point more where it does
    /// not divide (P13: 30 points over 21 gaps gave 12 gaps of one point and the last 9 of two; P18
    /// notelong: the gap above the notes is one of them).
    pub fn spread_before(&self, n: usize) -> f64 {
        let notes: usize = self.notes.iter().map(|part| part.lines.len()).sum();
        let gaps = (self.lines.len() + notes).saturating_sub(1);
        if gaps == 0 || self.spread <= 0.0 {
            return 0.0;
        }
        let spread = self.spread.round() as usize;
        let (each, more) = (spread / gaps, spread % gaps);
        let n = n.min(gaps);
        (each * n + n.saturating_sub(gaps - more)) as f64
    }
}

/// A line of the main text's column, for [`paginate`].
#[derive(Clone, Debug, PartialEq)]
pub struct ColumnLine {
    pub top: f64,
    pub height: f64,
    /// The room above it: between paragraphs, and above the text's first one.
    pub gap: f64,
    /// The break before the line's paragraph, if the line starts it.
    pub break_before: Break,
    /// The run the line belongs to of those that are kept on one page.
    pub kept: Option<crate::document::Kept>,
    /// Whether it is a table.
    pub table: bool,
    /// The paragraph it belongs to, if that has a picture.
    pub picture: Option<usize>,
    /// The footnotes whose references are on the line, as indices into the note heights.
    pub notes: Range<usize>,
}

impl ColumnLine {
    /// A line without footnote references.
    pub fn plain(top: f64, height: f64, break_before: Break) -> ColumnLine {
        ColumnLine {
            top,
            height,
            gap: 0.0,
            break_before,
            kept: None,
            table: false,
            picture: None,
            notes: 0..0,
        }
    }
}

/// Splits a column of lines, with the first at 0, into pages' windows; `notes` are the
/// footnotes' line heights, in order.
///
/// With several columns (P12, P13), each column of a page is a window: the text runs from one
/// column to the next and then to the next page. The page's stretch is its tallest column's,
/// all its columns start at its top, and each shorter column is spread to its height. A column
/// break goes on in the next column, a page break on the next page (P18).
///
/// A page break starts the grid afresh at the line after it, and the page before it ends as a
/// document's last page does (P5). Footnotes go at the foot of the page that has their
/// reference, and take their height from its window and from every later window of the grid
/// (P7, P10). A line goes on a page when its bottom fits the window less the notes already
/// there. Its notes follow it line by line as far as they fit below it; the rest of a note,
/// and every note after it, continues at the top of the next page's notes (P10: a note of 30
/// lines printed 29 of them on its line's page and the last on the next). A page that has
/// notes or references prints `NOTES_GAP` and its notes below its text, as part of its
/// stretch. A line taller than the window starts a page, and mostly has it alone (`section`). An
/// empty column gives one empty page.
///
/// The room between two paragraphs is not there where a page or a column starts between them, as Word has it
/// since 2013; only the text's first page has the room above its first paragraph, if that fits with it.
pub fn paginate(lines: &[ColumnLine], notes: &[Vec<f64>], frame: &PageFrame) -> Vec<Page> {
    let mut pages: Vec<Page> = Vec::new();
    let runs = runs(lines, frame);
    let mut from = 0;
    loop {
        let breaks = |i: usize| lines[i].break_before != Break::None;
        let next = (from + 1..lines.len()).find(|&i| breaks(i)).unwrap_or(lines.len());
        // The section starts a page, or a column of the one before; its windows fill the columns in turn.
        let on_new_page = lines.get(from).is_none_or(|l| l.break_before == Break::Page);
        let (mut page, mut column) = match pages.last() {
            None => (0, 0),
            Some(last) if on_new_page => (last.page + 1, 0),
            Some(last) => (last.page, last.column + 1),
        };
        let mut windows = Vec::new();
        // A kept run that does not fit ends the section early, as a break before it would.
        let to = section(lines, &runs, from..next, notes, frame, &mut windows).unwrap_or(next);
        for window in &mut windows {
            if column == frame.columns {
                (page, column) = (page + 1, 0);
            }
            (window.page, window.column) = (page, column);
            column += 1;
        }
        pages.append(&mut windows);
        if to >= lines.len() {
            break;
        }
        from = to;
    }
    for columns in pages.chunk_by_mut(|a, b| a.page == b.page) {
        let top = columns.iter().map(|w| w.top).fold(f64::INFINITY, f64::min);
        let stretch = columns.iter().map(|w| w.stretch).fold(0.0, f64::max);
        for window in columns {
            window.spread = stretch - window.stretch;
            window.notes_top = window.notes_top.map(|y| y - window.top + top);
            window.top = top;
        }
    }
    pages
}

/// A page being filled.
struct Open {
    first: usize,
    start: f64,
    grid: f64,
    notes: Vec<NotePart>,
    /// The height of the notes on the page.
    used: f64,
    references: bool,
}

impl Open {
    fn new(first: usize, start: f64, grid: f64) -> Open {
        Open { first, start, grid, notes: Vec::new(), used: 0.0, references: false }
    }

    /// Puts the lines of `note` from `from` on the page as long as they fit above `limit`,
    /// the room the page's text leaves; returns the first line left over.
    fn place(&mut self, note: usize, from: usize, heights: &[f64], limit: f64) -> usize {
        let mut to = from;
        while to < heights.len() && self.used + heights[to] <= limit {
            self.used += heights[to];
            to += 1;
        }
        self.add(note, from..to);
        to
    }

    /// Puts what waits from the pages before on this one first, as long as it fits above `limit`; the rest
    /// waits on.
    fn place_waiting(&mut self, pending: &mut Vec<(usize, usize)>, heights: &[Vec<f64>], limit: f64) {
        while let Some(&(n, from)) = pending.first() {
            let to = self.place(n, from, &heights[n], limit);
            if to < heights[n].len() {
                pending[0].1 = to;
                break;
            }
            pending.remove(0);
        }
    }

    /// Lists the lines `lines` of `note` among the page's notes; their height is the caller's.
    fn add(&mut self, note: usize, lines: Range<usize>) {
        if lines.is_empty() {
            return;
        }
        if let Some(last) = self.notes.last_mut().filter(|p| p.note == note && p.lines.end == lines.start) {
            last.lines.end = lines.end;
        } else {
            self.notes.push(NotePart { note, lines });
        }
    }
}

/// The runs of lines that are kept on one page, each line with its run's number: those of the document, but
/// for one that is too tall for a page. Its tables and its paragraphs with a picture are runs of their own,
/// and the other lines go on the pages as they come: WriteNow prints lines of such a run beyond the paper
/// (P15 keeplong) or on no page, or ends in a system error (P20 many, full, long, P21 threekept). A table that
/// is itself taller than a page keeps the paragraph after it where the paper has room for both (P20 tall).
fn runs(lines: &[ColumnLine], frame: &PageFrame) -> Vec<Option<usize>> {
    let mut out = Vec::with_capacity(lines.len());
    for run in lines.chunk_by(|a, b| a.kept.is_some() && a.kept == b.kept) {
        let from = out.len();
        let height = |lines: &[ColumnLine]| {
            let gaps = lines.iter().skip(1).map(|l| l.gap).sum::<f64>();
            lines.iter().map(|l| l.height).sum::<f64>() + gaps
        };
        let tables = run.iter().filter(|l| l.table).map(|l| l.height).fold(0.0, f64::max);
        let room = if tables > 0.0 && tables <= frame.window() { frame.window() } else { frame.room() };
        let solid = |l: &ColumnLine| l.table || l.picture.is_some();
        if run[0].kept.is_none() || height(run) <= room {
            out.extend(run.iter().map(|l| l.kept.map(|_| from)));
            continue;
        }
        for piece in
            run.chunk_by(|a, b| !a.table && !b.table && a.picture.is_some() && a.picture == b.picture)
        {
            let whole = solid(&piece[0]) && height(piece) <= frame.room();
            let id = whole.then_some(out.len());
            out.extend(piece.iter().map(|_| id));
        }
    }
    out
}

/// The windows of the lines from one break to the next. A run of kept lines that does not
/// fit below the page's lines starts a new page as a page break before it would, the grid
/// starting afresh (P15: lines 37 to 42 of 100 kept, and a kept paragraph of ten lines from
/// line 36); the section then ends before it, and the run's first line is returned. After a run higher
/// than the window, but not than the paper has room for, the grid starts afresh (P18 keepforty); the section
/// ends there too.
///
/// A line that does not fit goes to the next page, which reaches to the next line of the grid: the
/// room that was left above it comes on top of the window. After a line of a third of a page
/// WriteNow puts lines beyond the paper so (P18 mid, tall); here the grid starts afresh when the page
/// would be higher than the paper has room for.
fn section(
    lines: &[ColumnLine],
    runs: &[Option<usize>],
    range: Range<usize>,
    heights: &[Vec<f64>],
    frame: &PageFrame,
    out: &mut Vec<Page>,
) -> Option<usize> {
    let window = frame.window();
    let origin = lines.get(range.start).map_or(0.0, |l| {
        // The first line, with those that are kept with it.
        let run = runs[range.start].map_or(1, |_| runs.iter().take_while(|&&run| run == runs[0]).count());
        let last = &lines[(range.start + run - 1).min(range.end - 1)];
        let first = range.start == 0 && l.gap + last.top + last.height - l.top <= window;
        if first { l.top - l.gap } else { l.top }
    });
    let mut boundary = origin + window;
    let mut page = Open::new(range.start, origin, origin);
    // Notes, or their ends, waiting for the next page: the note and its first line left.
    let mut pending: Vec<(usize, usize)> = Vec::new();
    let finish = |page: &Open, last: usize, end: f64, out: &mut Vec<Page>| {
        let gap = if page.references || !page.notes.is_empty() { NOTES_GAP } else { 0.0 };
        let foot = if page.first == last { page.used } else { gap + page.used };
        // On a last page of its own what is left of a note is all there is (P18 hugelast).
        let alone = page.first == last && !page.notes.is_empty();
        let end = if alone { page.start } else { end };
        let stretch = end - page.start + foot;
        let top = (frame.middle() - stretch / 2.0).floor();
        let notes_top = (!page.notes.is_empty()).then_some(top + stretch - page.used);
        out.push(Page {
            page: 0,
            column: 0,
            lines: page.first..last,
            notes: page.notes.clone(),
            start: page.start,
            grid: page.grid,
            top,
            notes_top,
            stretch,
            spread: 0.0,
        });
    };
    // The page after one that ends at `grid`, from line `first` at `start` on, and where it ends.
    let next = |first: usize, start: f64, grid: f64| {
        // The room above it may have reached over the end of the page before.
        let gap = lines.get(first).map_or(0.0, |l| l.gap);
        let grid = if gap > 0.0 { grid.max(start) } else { grid };
        let grid = if grid + window - start > frame.room() { start } else { grid };
        (Open::new(first, start, grid), grid + window)
    };
    let mut stop = None;
    // Where the run ends that the line is in.
    let mut run_bottom = origin;
    for i in range.clone() {
        if stop == Some(i) {
            break;
        }
        let line = &lines[i];
        let bottom = line.top + line.height;
        let in_run = runs[i].is_some() && i > range.start && runs[i - 1] == runs[i];
        // The end of a run that starts here.
        let run = (runs[i].is_some() && !in_run)
            .then(|| (i..range.end).find(|&j| runs[j] != runs[i]).unwrap_or(range.end));
        if !in_run {
            run_bottom = run.map_or(bottom, |end| lines[end - 1].top + lines[end - 1].height);
        }
        while !in_run && run_bottom > boundary - page.used {
            if run.is_some() && i > page.first {
                stop = Some(i);
                break;
            }
            // A page whose notes leave no room for the line has them alone (P18 huge).
            if i > page.first || !page.notes.is_empty() {
                finish(&page, i, line.top - line.gap, out);
                (page, boundary) = next(i, line.top, boundary - page.used);
                page.place_waiting(&mut pending, heights, boundary - line.top);
                continue;
            }
            // More than a page.
            while run.is_none() && bottom > boundary {
                boundary += window;
            }
            if run.is_some() || boundary - page.start > frame.room() {
                boundary = run_bottom;
            }
            stop = run.filter(|&end| end < range.end);
            break;
        }
        if stop == Some(i) {
            break;
        }
        for n in line.notes.clone() {
            page.references = true;
            let room = boundary - run_bottom;
            let from = if pending.is_empty() { page.place(n, 0, &heights[n], room) } else { 0 };
            if from < heights[n].len() {
                pending.push((n, from));
            }
        }
    }
    // What is left of the notes goes on on pages of its own.
    let last = stop.unwrap_or(range.end);
    while !pending.is_empty() {
        let below = lines[last - 1].top + lines[last - 1].height;
        finish(&page, last, below, out);
        (page, boundary) = next(last, below, boundary - page.used);
        page.place_waiting(&mut pending, heights, boundary - below);
        if page.notes.is_empty() {
            // A note's line taller than a page.
            let (n, from) = pending[0];
            page.add(n, from..from + 1);
            page.used = heights[n][from];
            boundary = below + page.used.max(window);
            pending[0].1 += 1;
            if from + 1 == heights[n].len() {
                pending.remove(0);
            }
        }
    }
    finish(&page, last, boundary - page.used, out);
    stop
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::Kept;

    const LETTER: PageFrame =
        PageFrame { paper_height: 792.0, header: 65.0, footer: 65.0, wrap: 24.0, columns: 1 };

    fn column(n: usize, h: f64) -> Vec<ColumnLine> {
        (0..n).map(|i| ColumnLine::plain(i as f64 * h, h, Break::None)).collect()
    }

    fn paginate_plain(lines: &[ColumnLine], frame: &PageFrame) -> Vec<Page> {
        paginate(lines, &[], frame)
    }

    fn summary(pages: &[Page]) -> Vec<(usize, f64)> {
        pages.iter().map(|p| (p.lines.len(), p.top)).collect()
    }

    #[test]
    fn lines_on_pages() {
        // P3: one page of any length up to 39 lines; its text 80 points down.
        assert_eq!(summary(&paginate_plain(&column(1, 16.0), &LETTER)), [(1, 80.0)]);
        assert_eq!(summary(&paginate_plain(&column(39, 16.0), &LETTER)), [(39, 80.0)]);
        // 40 lines: the 40th line's bottom (640) lies below 631.
        assert_eq!(summary(&paginate_plain(&column(40, 16.0), &LETTER)), [(39, 84.0), (1, 77.0)]);
        assert_eq!(
            summary(&paginate_plain(&column(100, 16.0), &LETTER)),
            [(39, 84.0), (39, 84.0), (22, 73.0)]
        );
        // P1 lines1000: the third page holds 40 lines.
        let pages = paginate_plain(&column(1000, 16.0), &LETTER);
        assert_eq!(pages.len(), 26);
        assert_eq!(summary(&pages[..4]), [(39, 84.0), (39, 84.0), (40, 76.0), (39, 84.0)]);
        assert_eq!(summary(&pages[25..]), [(15, 73.0)]);
        assert_eq!(pages[2].paper_y(pages[2].start + 16.0), 92.0);
        assert_eq!(summary(&paginate(&[], &[], &LETTER)), [(0, 80.0)]);
    }

    /// A header taller than the paper: a page for every two lines, and an end to it.
    #[test]
    fn no_room() {
        let frame = PageFrame { header: 900.0, ..LETTER };
        assert_eq!(paginate_plain(&column(10, 16.0), &frame).len(), 5);
        assert_eq!(paginate_plain(&column(3, 100.0), &frame).len(), 3);
    }

    #[test]
    fn page_breaks() {
        // P5 "breaks": page breaks before Line 011 and Line 051 of 100.
        let mut lines = column(100, 16.0);
        lines[10].break_before = Break::Page;
        lines[50].break_before = Break::Page;
        let pages = paginate(&lines, &[], &LETTER);
        assert_eq!(summary(&pages), [(10, 80.0), (39, 84.0), (1, 77.0), (39, 84.0), (11, 77.0)]);
        assert_eq!(pages[1].paper_y(160.0), 84.0);
        // A break before the first line changes nothing.
        let mut lines = column(3, 16.0);
        lines[0].break_before = Break::Page;
        assert_eq!(summary(&paginate(&lines, &[], &LETTER)), [(3, 80.0)]);
    }

    /// P18: where a break sends the text with two or three columns, and in one.
    #[test]
    fn column_breaks() {
        let pages =
            |count: usize, columns: usize, breaks: &[(usize, Break)]| -> Vec<(usize, usize, usize, f64)> {
                let mut lines = column(count, 16.0);
                breaks.iter().for_each(|&(n, kind)| lines[n - 1].break_before = kind);
                let pages = paginate(&lines, &[], &PageFrame { columns, ..LETTER });
                pages.iter().map(|p| (p.page, p.column, p.lines.len(), p.top)).collect()
            };
        let (c, p) = (Break::Column, Break::Page);
        // colone, coltwo, collast, pagelast and colpage.
        assert_eq!(pages(40, 1, &[(11, c)]), [(0, 0, 10, 80.0), (1, 0, 30, 80.0)]);
        assert_eq!(
            pages(100, 2, &[(11, c)]),
            [(0, 0, 10, 80.0), (0, 1, 39, 80.0), (1, 0, 39, 73.0), (1, 1, 12, 73.0)]
        );
        assert_eq!(pages(60, 2, &[(50, c)]), [(0, 0, 39, 77.0), (0, 1, 10, 77.0), (1, 0, 11, 80.0)]);
        assert_eq!(
            pages(100, 2, &[(50, p)]),
            [(0, 0, 39, 77.0), (0, 1, 10, 77.0), (1, 0, 39, 77.0), (1, 1, 12, 77.0)]
        );
        assert_eq!(
            pages(100, 3, &[(11, c), (21, p)]),
            [(0, 0, 10, 80.0), (0, 1, 10, 80.0), (1, 0, 39, 73.0), (1, 1, 39, 73.0), (1, 2, 2, 73.0)]
        );
    }

    /// P18 keepexact, keepforty: after a kept run higher than the window the grid starts afresh. One that is
    /// higher than the paper has room for, which WriteNow prints beyond it (keepafter), is not kept.
    #[test]
    fn kept_runs() {
        let pages = |kept: Range<usize>| {
            let mut lines = column(200, 16.0);
            lines[kept.start - 1..kept.end - 1].iter_mut().for_each(|l| l.kept = Some(Kept { run: 0 }));
            summary(&paginate(&lines, &[], &LETTER))
        };
        assert_eq!(pages(20..71), pages(200..200));
        assert_eq!(pages(20..65), [(19, 80.0), (45, 36.0), (39, 84.0), (39, 84.0), (40, 76.0), (18, 78.0)]);
        assert_eq!(pages(20..66), pages(200..200));
        assert_eq!(pages(20..59), [(19, 80.0), (39, 84.0), (39, 84.0), (40, 76.0), (39, 84.0), (24, 74.0)]);
        assert_eq!(pages(20..60), [(19, 80.0), (40, 76.0), (39, 84.0), (39, 84.0), (40, 76.0), (23, 78.0)]);
    }

    /// P20 early, low, edge, longlow, newpair, newlong: a table and the paragraph after it, which has `below`
    /// lines, are on one page, unless they are too tall for one. The counts are of lines, a table being one.
    #[test]
    fn tables_with_the_paragraph_after_them() {
        let counts = |behind: usize, tables: usize, below: usize, after: usize| {
            let mut lines = Vec::new();
            let mut y = 0.0;
            let mut add = |height: f64, run: Option<usize>| {
                let (kept, table) = (run.map(|run| Kept { run }), height == 64.0);
                lines.push(ColumnLine { kept, table, ..ColumnLine::plain(y, height, Break::None) });
                y += height;
            };
            (0..behind).for_each(|_| add(16.0, None));
            for run in 0..tables {
                add(64.0, Some(run));
                (0..below).for_each(|_| add(16.0, Some(run)));
            }
            (0..after).for_each(|_| add(16.0, None));
            summary(&paginate(&lines, &[], &LETTER)).iter().map(|page| page.0).collect::<Vec<_>>()
        };
        assert_eq!(counts(10, 1, 1, 90), [36, 39, 27]);
        assert_eq!(counts(37, 1, 1, 63), [37, 36, 29]);
        assert_eq!(counts(35, 1, 1, 65), [35, 36, 31]);
        assert_eq!(counts(30, 1, 21, 29), [30, 36, 15]);
        assert_eq!(counts(33, 2, 1, 67), [35, 36, 33]);
        assert_eq!(counts(10, 1, 60, 30), [36, 39, 26]);
    }

    /// P20 tall: a table of 652 points and the line after it are on one page in the middle of the paper. With
    /// more after it than the paper has room for the table is alone, and so is one of 631 points (full), whose
    /// next line WriteNow keeps with it and then prints a line further on nowhere.
    #[test]
    fn table_taller_than_a_page() {
        let pages = |table: f64, below: usize| {
            let mut lines = column(3 + below, 16.0);
            (lines[1].height, lines[1].table) = (table, true);
            lines[2..].iter_mut().for_each(|l| l.top += table - 16.0);
            lines[1..2 + below].iter_mut().for_each(|l| l.kept = Some(Kept { run: 1 }));
            summary(&paginate(&lines, &[], &LETTER))
        };
        assert_eq!(pages(652.0, 1), [(1, 80.0), (2, 62.0), (1, 80.0)]);
        assert_eq!(pages(652.0, 20), [(1, 80.0), (1, 70.0), (21, 80.0)]);
        assert_eq!(pages(631.0, 1), [(1, 80.0), (1, 80.0), (2, 80.0)]);
    }

    /// P7, P10: 100 lines of 16 points; a line with a footnote reference is 18 points tall; a
    /// note's first line is 18 and its others 16.
    fn with_notes(at: &[(usize, usize)]) -> (Vec<ColumnLine>, Vec<Vec<f64>>) {
        let mut lines = Vec::new();
        let mut notes = Vec::new();
        let mut y = 0.0;
        for i in 1..=100 {
            let note = at.iter().find(|n| n.0 == i);
            let height = if note.is_some() { 18.0 } else { 16.0 };
            let first = notes.len();
            if let Some(&(_, count)) = note {
                notes.push((0..count).map(|k| if k == 0 { 18.0 } else { 16.0 }).collect());
            }
            lines.push(ColumnLine {
                top: y,
                height,
                gap: 0.0,
                break_before: Break::None,
                kept: None,
                table: false,
                picture: None,
                notes: first..notes.len(),
            });
            y += height;
        }
        (lines, notes)
    }

    #[test]
    fn footnotes() {
        let summary = |pages: &[Page]| -> Vec<(usize, f64, Vec<usize>, Option<f64>)> {
            pages
                .iter()
                .map(|p| (p.lines.len(), p.top, p.notes.iter().map(|n| n.note).collect(), p.notes_top))
                .collect()
        };
        // note10: the note takes 18 points from the first page and from the grid after it.
        let (lines, notes) = with_notes(&[(10, 1)]);
        assert_eq!(
            summary(&paginate(&lines, &notes, &LETTER)),
            [(38, 79.0, vec![0], Some(695.0)), (39, 84.0, vec![], None), (23, 75.0, vec![], None)]
        );
        // notes2: two notes on the first page.
        let (lines, notes) = with_notes(&[(5, 1), (6, 1)]);
        assert_eq!(
            summary(&paginate(&lines, &notes, &LETTER)),
            [(36, 85.0, vec![0, 1], Some(671.0)), (40, 76.0, vec![], None), (24, 77.0, vec![], None)]
        );
        // note39: the line stays, its note goes to the next page.
        let (lines, notes) = with_notes(&[(39, 1)]);
        assert_eq!(
            summary(&paginate(&lines, &notes, &LETTER)),
            [(39, 80.0, vec![], None), (38, 80.0, vec![0], Some(694.0)), (23, 75.0, vec![], None)]
        );
    }

    #[test]
    fn long_footnotes() {
        type Summary = Vec<(usize, Vec<(usize, Range<usize>)>)>;
        let summary = |pages: &[Page]| -> Summary {
            pages
                .iter()
                .map(|p| (p.lines.len(), p.notes.iter().map(|n| (n.note, n.lines.clone())).collect()))
                .collect()
        };
        // P10 bignote: a note of 30 lines on Line 010 prints 29 of them below it, and its last
        // at the next page's foot; the third page holds 40 lines.
        let (lines, notes) = with_notes(&[(10, 30)]);
        assert_eq!(
            summary(&paginate(&lines, &notes, &LETTER)),
            [(10, vec![(0, 0..29)]), (38, vec![(0, 29..30)]), (40, vec![]), (12, vec![])]
        );
        // latebig: the same note on Line 030.
        let (lines, notes) = with_notes(&[(30, 30)]);
        assert_eq!(
            summary(&paginate(&lines, &notes, &LETTER)),
            [(30, vec![(0, 0..9)]), (18, vec![(0, 9..30)]), (40, vec![]), (12, vec![])]
        );
        // hugenote: 60 lines on Line 010.
        let (lines, notes) = with_notes(&[(10, 60)]);
        assert_eq!(
            summary(&paginate(&lines, &notes, &LETTER)),
            [(10, vec![(0, 0..29)]), (8, vec![(0, 29..60)]), (40, vec![]), (39, vec![]), (3, vec![])]
        );
        // P18 huge: 120 lines on Line 010 have the second and third page alone.
        let (lines, notes) = with_notes(&[(10, 120)]);
        let pages = summary(&paginate(&lines, &notes, &LETTER));
        let alone = [(10, 0..29), (0, 29..68), (0, 68..108), (27, 108..120)];
        assert_eq!(pages[..4], alone.map(|(lines, note)| (lines, vec![(0, note)])));
        // On the last line, or before a page break, the text ends before the note does (assumed).
        let notes_of =
            |pages: &[Page]| pages.iter().flat_map(|p| p.notes.clone()).map(|n| n.lines.len()).sum::<usize>();
        let (mut lines, notes) = with_notes(&[(10, 80)]);
        let ends = paginate(&lines[..10], &notes, &LETTER);
        assert_eq!((ends.len(), ends[0].lines.len(), notes_of(&ends)), (3, 10, 80));
        lines[10].break_before = Break::Page;
        let ends = paginate(&lines[..20], &notes, &LETTER);
        assert_eq!((ends.len(), ends[3].lines.clone(), notes_of(&ends)), (4, 10..20, 80));
    }

    /// The page after one with a tall line would reach beyond the paper (P18 mid, tall): the grid starts
    /// afresh at the line then.
    #[test]
    fn a_line_taller_than_the_window() {
        let lines: Vec<ColumnLine> = [(0.0, 16.0), (16.0, 700.0), (716.0, 16.0), (732.0, 600.0)]
            .iter()
            .map(|&(top, height)| ColumnLine::plain(top, height, Break::None))
            .collect();
        let pages = paginate(&lines, &[], &LETTER);
        assert_eq!(pages.iter().map(|p| p.lines.clone()).collect::<Vec<_>>(), [0..1, 1..2, 2..4]);
    }

    /// The page's height in WriteNow's points and where the driver's origin lies below the
    /// page's top, from LaserWriter 8's PostScript: the paper's size (%%DocumentMedia) and the
    /// driver's matrix ("/mT[1 0 0 -1 30 761]def", scaled by Reduce or Enlarge, rotated for
    /// landscape).
    fn driver_frame(ps: &str) -> (f64, f64) {
        let lines = || ps.split(['\r', '\n']);
        let media: f64 = lines()
            .find_map(|l| l.strip_prefix("%%DocumentMedia:"))
            .and_then(|l| l.split_whitespace().nth(2)?.parse().ok())
            .unwrap_or(792.0);
        let mt =
            lines().find(|l| l.starts_with("/mT") && l.contains('[')).unwrap_or("/mT[1 0 0 -1 30 761]def");
        let inside = &mt[mt.find('[').unwrap() + 1..mt.find(']').unwrap()];
        let m: Vec<f64> = inside.split(' ').filter_map(|v| v.parse().ok()).collect();
        let edge = if mt.contains("rotate") { m[4] } else { m[5] };
        (media / m[0], (media - edge) / m[0])
    }

    /// Lays out the main text of every document printed in P1 to P5, P8, P9, P11 and P15 and
    /// compares each page's lines and its top with WriteNow's PostScript: the clip rectangle
    /// each page draws in starts at the top of its first line, in the driver's coordinates (31
    /// points below the paper's top on the LaserWriter).
    #[test]
    fn lab_pages() {
        use crate::layout::{ScreenMetrics, tests::printed_lines};
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        let mut failures = Vec::new();
        let mut seen = 0;
        for experiment in ["P1", "P2", "P3", "P4", "P5", "P8", "P9", "P11", "P15"] {
            let Ok(entries) = std::fs::read_dir(lab.join("docs").join(experiment)) else { continue };
            let mut paths: Vec<_> = entries.flatten().map(|e| e.path()).collect();
            paths.sort();
            for path in paths.iter().filter(|p| p.extension().is_some_and(|e| e == "ps")) {
                let stem = path.file_stem().unwrap().to_string_lossy().into_owned();
                // P8 and P9 printed one document with other Page Setup settings.
                let one = ["P8", "P9"].contains(&experiment);
                let source = lab.join("sources").join(experiment).join(if one { "lines100" } else { &stem });
                let Ok(data) = std::fs::read(path.with_extension("wn")).or_else(|_| std::fs::read(&source))
                else {
                    continue;
                };
                let mut doc = crate::wn::read(&data).unwrap();
                let ps = crate::mac_roman::decode(&std::fs::read(path).unwrap());
                let (page_height, offset) = driver_frame(&ps);
                doc.paper.height = crate::units::Twips((page_height * 20.0).round() as i32);
                if let Some(wrap) = stem.strip_prefix("wrap").filter(|_| experiment == "P9") {
                    doc.paper.wrap = crate::units::Twips::points(wrap.parse().unwrap());
                }
                let column = crate::print::column(&doc, &metrics);
                let printed: Vec<usize> = printed_lines(&ps).iter().map(Vec::len).collect();
                // Each page clips to its printable area ("gS 0 0 552 730 rC"), to its header and
                // footer, and to its text: "0 top width height rC".
                let clips: Vec<f64> = ps
                    .split("%%Page:")
                    .skip(1)
                    .filter_map(|page| {
                        let clip = page
                            .split(['\r', '\n'])
                            .filter_map(|l| l.strip_suffix(" rC"))
                            .map(|l| l.trim_start_matches("gS "))
                            .find(|l| !l.starts_with("0 0 "))?;
                        clip.split(' ').nth(1)?.parse().ok()
                    })
                    .collect();
                let pages = paginate(&column.lines, &column.notes, &PageFrame::of(&doc.paper));
                let ours: Vec<(usize, f64)> = pages.iter().map(|p| (p.lines.len(), p.top - offset)).collect();
                let mut theirs: Vec<(usize, f64)> = printed.into_iter().zip(clips).collect();
                if experiment == "P15" && stem == "keeplong" {
                    // WriteNow has the 51 kept lines on one page, beyond the paper; here all are on it.
                    theirs = ours.clone();
                    assert_eq!(ours.iter().map(|page| page.0).collect::<Vec<_>>(), [39, 39, 22]);
                }
                if ours != theirs {
                    failures
                        .push(format!("{experiment} {stem}:\n  WriteNow {theirs:?}\n  ours     {ours:?}"));
                }
                seen += 1;
            }
        }
        eprintln!("compared {seen} printouts");
        assert!(failures.is_empty(), "{} differ:\n{}", failures.len(), failures.join("\n"));
    }
}
