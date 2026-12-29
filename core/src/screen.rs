//! The document window's page view: where the main text's lines, the pages and what they
//! show besides the text lie in the window's scrollable area (spec/screen.md, V1, V2, P12).
//!
//! Each page is as tall as the paper, and a grey band of `BAND` pixels lies between one page
//! and the next. A page's window of the column (`paginate`) starts the header's height and
//! the Page Wrap Factor below the page's top edge, so a page's first line, which may start a
//! little above its grid line, lies that little higher. Columns stand side by side. A page
//! shows its header from its top and its footer one pixel lower than on paper, and its
//! footnotes, with their rule, 6 points below its text's stretch, as on paper but not
//! centred.

use crate::document::{Break, Document, Kept, Marks, Paper, Paragraph, Story, special};
use crate::layout::Metrics;
use crate::navigate::Layout;
use crate::paginate::{ColumnLine, NotePart, PageFrame, RULE_ABOVE_NOTES, paginate};
use crate::print::{self, Part, Placed, PlacedTable, PrintedPage, StoryLines};
use crate::view::{Bar, Guide, GuideKind, Place, Rect, ViewLine};
use std::ops::Range;
use std::sync::Arc;

/// The grey band between pages: a black line, eight rows of pattern, a black line (V1).
pub const BAND: f64 = 10.0;

/// The page view of a main text.
#[derive(Clone, Debug, PartialEq)]
pub struct PageView {
    /// Each page's top edge in the view.
    pub pages: Vec<f64>,
    /// The paper's height: each page's height in the view.
    pub page_height: f64,
    /// Each line's top in the column, and the window it is shown in, in the column's order.
    column: Vec<f64>,
    line_window: Vec<usize>,
    /// How far lines reach out of their pages, above the first line and below the last: what is too tall
    /// for a page.
    beyond: (f64, f64),
    windows: Vec<Window>,
    /// How far apart the columns of a page lie on screen: a column's width (P12).
    column_pitch: f64,
    /// The page each header and footer marker lies on, and the story it brings in.
    header_from: Vec<(usize, usize)>,
    footer_from: Vec<(usize, usize)>,
    /// Where the n-th line of text is among the column's lines, which hold the tables too;
    /// empty when they are the same.
    text_lines: Vec<usize>,
}

/// What a point of the pages beside their text lies on (see [`PageView::beside_text`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Beside {
    /// The header or footer band of the n-th page.
    Header(usize),
    Footer(usize),
    /// The n-th footnote.
    Note(usize),
}

/// Where one window of the column (a page's text, or one of its columns) is shown.
#[derive(Clone, Debug, PartialEq)]
struct Window {
    page: usize,
    column: usize,
    /// Where the window starts in the column, and where that lies in the view.
    grid: f64,
    origin: f64,
    /// The window's footnotes, where each starts in the view, and where the first does.
    notes: Vec<NotePart>,
    note_tops: Vec<f64>,
    notes_top: Option<f64>,
}

impl PageView {
    /// The page view of lines laid out in one column, with the footnotes' line heights.
    pub fn new(lines: &[ColumnLine], notes: &[Vec<f64>], paper: &Paper) -> PageView {
        let frame = PageFrame::of(paper);
        let pitch = frame.paper_height + BAND;
        let text = frame.header + frame.wrap;
        let placed = paginate(lines, notes, &frame);
        let mut line_window = vec![0; lines.len()];
        let mut windows = Vec::new();
        for (w, window) in placed.iter().enumerate() {
            let origin = window.page as f64 * pitch + text;
            // On paper the notes follow the text's stretch and 6 points (`paginate`).
            let notes_top =
                window.notes_top.map(|y| origin + (window.start - window.grid) + (y - window.top));
            let mut y = notes_top.unwrap_or_default();
            let note_tops = window.notes.iter().map(|part| {
                let top = y;
                y += notes[part.note][part.lines.clone()].iter().sum::<f64>();
                top
            });
            windows.push(Window {
                page: window.page,
                column: window.column,
                grid: window.grid,
                origin,
                note_tops: note_tops.collect(),
                notes: window.notes.clone(),
                notes_top,
            });
            for i in window.lines.clone() {
                line_window[i] = w;
            }
        }
        let count = placed.last().map_or(1, |w| w.page + 1);
        let mut beyond = (0.0_f64, 0.0_f64);
        for (line, &w) in lines.iter().zip(&line_window) {
            let Some(window) = windows.get(w) else { continue };
            let top = window.origin + (line.top - window.grid) - window.page as f64 * pitch;
            beyond = (beyond.0.max(-top), beyond.1.max(top + line.height - frame.paper_height));
        }
        PageView {
            pages: (0..count).map(|k| k as f64 * pitch).collect(),
            page_height: frame.paper_height,
            column: lines.iter().map(|l| l.top).collect(),
            line_window,
            beyond,
            windows,
            column_pitch: paper.column_width().as_points(),
            header_from: Vec::new(),
            footer_from: Vec::new(),
            text_lines: Vec::new(),
        }
    }

    /// The page view of a story's lines as the session lays them out, with the footnotes'
    /// line heights.
    pub fn of_layout(story: &Story, layout: &Layout, paper: &Paper, notes: &[Vec<f64>]) -> PageView {
        let mut lines = Vec::with_capacity(layout.before(story.paragraphs.len()).lines);
        let mut markers = Vec::new();
        let mut text_lines = Vec::new();
        for (p, kept) in story.kept_runs().into_iter().enumerate() {
            column_of((story, layout), p, kept, notes.len(), |line, marks| {
                markers.extend(std::iter::repeat_n((lines.len(), special::HEADER), marks.headers));
                markers.extend(std::iter::repeat_n((lines.len(), special::FOOTER), marks.footers));
                if !line.table {
                    text_lines.push(lines.len());
                }
                lines.push(line);
            });
        }
        let mut view = PageView::new(&lines, notes, paper);
        for (line, c) in markers {
            let page = view.page_of_column_line(line);
            let list = if c == special::HEADER { &mut view.header_from } else { &mut view.footer_from };
            list.push((page, list.len() + 1));
        }
        if text_lines.len() != lines.len() {
            view.text_lines = text_lines;
        }
        view
    }

    /// The lines on a page, of `count` that there are.
    pub(crate) fn lines_of(&self, page: usize, count: usize) -> Range<usize> {
        let before = |page: usize| {
            let (mut from, mut to) = (0, count);
            while from < to {
                let half = from.midpoint(to);
                (from, to) = if self.page_of_line(half) < page { (half + 1, to) } else { (from, half) };
            }
            from
        };
        before(page)..before(page + 1)
    }

    /// The page the n-th line is on, counted from 0.
    pub fn page_of_line(&self, n: usize) -> usize {
        self.page_of_column_line(self.text_lines.get(n).copied().unwrap_or(n))
    }

    /// The page a line or a table is on, counted from 0.
    pub fn page_of(&self, place: Place) -> usize {
        match place {
            Place::Line(n) => self.page_of_line(n),
            Place::TableBefore(n) => {
                self.page_of_column_line(self.text_lines.get(n).map_or(n, |&line| line.saturating_sub(1)))
            }
        }
    }

    fn page_of_column_line(&self, i: usize) -> usize {
        self.line_window.get(i).and_then(|&w| self.windows.get(w)).map_or(0, |w| w.page)
    }

    /// Where a point `y` of the column lies in the view, on the line that holds it: how far
    /// right its column is moved, and its y.
    pub fn place(&self, y: f64) -> (f64, f64) {
        self.windows
            .get(self.window_of(y))
            .map_or((0.0, y), |w| (w.column as f64 * self.column_pitch, w.origin + (y - w.grid)))
    }

    /// The part of the column that is on one page, or in one column of it, with the line that holds `y`.
    fn window_of(&self, y: f64) -> usize {
        let line = self.column.partition_point(|&top| top <= y).saturating_sub(1);
        self.line_window.get(line).copied().unwrap_or_default()
    }

    /// Whether the room between two lines, from `top` to `bottom` in the column, shows: a page and a column
    /// begin without.
    pub fn is_whole(&self, top: f64, bottom: f64) -> bool {
        // A table's top may be a rounding off (`column_in`).
        self.window_of(top) == self.window_of(bottom + 0.01)
    }

    /// The pages that reach into a stretch of the view.
    fn pages_in(&self, visible: &Range<f64>) -> Range<usize> {
        let first = self.pages.partition_point(|&top| top + self.page_height <= visible.start);
        first..self.pages.partition_point(|&top| top < visible.end).max(first)
    }

    /// The stretch of the column whose lines are on the pages that reach into `visible`, a stretch of the
    /// view, or show there from another page.
    pub fn column_in(&self, visible: &Range<f64>) -> Range<f64> {
        let pages = self.pages_in(visible);
        // The same as long as the pages in the window are, wherever on them it is, and on the grey round them.
        let (start, end) = match &self.pages[pages] {
            [] => (visible.start, visible.end),
            [first, .., last] => (first - BAND, last + self.page_height + BAND),
            [page] => (page - BAND, page + self.page_height + BAND),
        };
        let pages = self.pages_in(&(start - self.beyond.1..end + self.beyond.0));
        // The column goes on from page to page. A table's top is reckoned back from the paragraph under it,
        // and may be a rounding off.
        let from = |page: usize| {
            let line = self.line_window.partition_point(|&w| self.windows[w].page < page);
            self.column.get(line).map_or(f64::INFINITY, |top| top - 0.01)
        };
        let start = if pages.start == 0 { f64::NEG_INFINITY } else { from(pages.start) };
        start..from(pages.end)
    }

    /// What a point of the view beside the text lies on: the header band at a page's top or the footer
    /// band at its bottom (C1, C1b), or a footnote, from the rule above the first on (V10).
    pub fn beside_text(&self, x: f64, y: f64, paper: &Paper) -> Option<Beside> {
        let page = self.pages.partition_point(|&top| top <= y).checked_sub(1)?;
        let down = y - self.pages[page];
        if down < paper.header.as_points() {
            return Some(Beside::Header(page));
        }
        if (self.page_height - paper.footer.as_points()..self.page_height).contains(&down) {
            return Some(Beside::Footer(page));
        }
        let column = (x / self.column_pitch).floor().max(0.0) as usize;
        let window = self.windows.iter().find(|w| (w.page, w.column) == (page, column))?;
        if y < window.notes_top? - RULE_ABOVE_NOTES {
            return None;
        }
        let n = window.note_tops.partition_point(|&top| top <= y).saturating_sub(1);
        Some(Beside::Note(window.notes[n].note))
    }

    /// Between a page's header band and its text, the y in the column where that text starts.
    pub fn above_text(&self, y: f64) -> Option<f64> {
        let page = self.pages.partition_point(|&top| top <= y).checked_sub(1)?;
        let first =
            self.windows.iter().filter(|w| w.page == page).min_by(|a, b| a.origin.total_cmp(&b.origin))?;
        (y < first.origin).then_some(first.grid)
    }

    /// The header or footer that prints on the n-th page, from 1: of all the document's (0 for none).
    pub fn band_on(&self, doc: &Document, footer: bool, page: usize) -> usize {
        print::in_force(doc, if footer { &self.footer_from } else { &self.header_from }, footer, page)
    }

    /// Where a point of the view lies in the column: its x within its column and its y, on
    /// the page and in the column whose area holds it. Below a page's text it lies at its last line's end, not
    /// on the next page (PA1 break-where, break-left).
    pub fn to_column(&self, x: f64, y: f64) -> (f64, f64) {
        let Some((w, next)) = self.window_at(x, y) else { return (x, y) };
        let x = x - w.column as f64 * self.column_pitch;
        let y = w.grid + (y - w.origin);
        if y < next { (x, y) } else { (f64::from(i16::MAX), next - 0.5) }
    }

    /// The y in the column of the line at a point of the view, or of the nearest one in the page's column; None
    /// on a page without text.
    pub fn line_near(&self, x: f64, y: f64) -> Option<f64> {
        let (w, next) = self.window_at(x, y)?;
        Some((w.grid + (y - w.origin).max(0.0)).min(next - 0.5))
    }

    /// The part of the column that is on the page at `y`, in the page's column at `x` or its last one, and
    /// where the next part starts.
    fn window_at(&self, x: f64, y: f64) -> Option<(&Window, f64)> {
        let page = self.pages.partition_point(|&top| top <= y).saturating_sub(1);
        let column = (x / self.column_pitch).floor().max(0.0) as usize;
        let mut on_page = self.windows.iter().filter(|w| w.page == page);
        let w = on_page.clone().find(|w| w.column == column).or(on_page.next_back())?;
        let later = self.windows.iter().map(|n| n.grid).filter(|&grid| grid > w.grid);
        Some((w, later.fold(f64::INFINITY, f64::min)))
    }

    /// What Show Invisibles shows on the pages that reach into `visible`, a stretch of the view, besides the signs
    /// in the lines: the lines of [`guides_of`], and those above and below what is kept on one page, of the paragraphs
    /// that are `within` a stretch of the column.
    pub fn guides(
        &self,
        (story, layout): (&Story, &Layout),
        (paper, first_page): (&Paper, u16),
        visible: &Range<f64>,
        within: &Range<f64>,
    ) -> Vec<Guide> {
        let mut out = Vec::new();
        for k in self.pages_in(visible) {
            let aside = paper.shift(k + usize::from(first_page)).as_points();
            guides_of(paper, aside, self.page_height, self.pages[k], &mut out);
        }
        // Over the column's width; at a table along the first cell, as wide as that is inside (MK8 cells, columns).
        let mut along = |kind: GuideKind, line: f64, rect: Rect| {
            if within.contains(&line) {
                let (dx, y) = self.place(line);
                out.push(Guide { kind, rect: Rect { x: rect.x + dx, y: y + rect.y - line, ..rect } });
            }
        };
        let whole = |y: f64| Rect { x: 0.0, y, width: self.column_pitch, height: 2.0 };
        for i in layout.paragraphs_in(within) {
            let p = &story.paragraphs[i];
            let table = p.table_before.as_deref();
            if !p.keep && table.is_none() {
                continue;
            }
            if i == 0 || p.starts_block(&story.paragraphs[i - 1]) {
                let (line, rect) = match table {
                    Some(table) => {
                        let top = layout.table_top(i, table);
                        let cell = crate::view::cell_box(&table.cells[0], table.left(layout.width), top);
                        (top, Rect { height: 2.0, ..cell })
                    }
                    None => (layout.tops[i], whole(layout.tops[i])),
                };
                along(GuideKind::KeptFrom, line, rect);
            }
            if story.paragraphs.get(i + 1).is_none_or(|next| next.starts_block(p)) {
                let line = layout.paragraphs[i].last().expect("a paragraph has a line");
                let top = layout.tops[i] + line.top;
                along(GuideKind::KeptTo, top, whole(top + line.height - 2.0));
            }
        }
        out
    }

    /// What the pages show besides the main text: each page's header and footer, and its
    /// footnotes with their rules, with page and note numbers filled in (V2).
    /// With `metrics` showing markers (Show Markers), the markers in headers, footers and notes
    /// are icons (MK3). Only the pages that reach into `visible`, a stretch of the page view,
    /// are given theirs, with the signs of Show Invisibles if they are to be shown (MK8 pages).
    pub fn decorations(
        &self,
        doc: &Document,
        metrics: &dyn Metrics,
        show_invisibles: bool,
        visible: Range<f64>,
    ) -> Decorations {
        let markers = metrics.shows_markers();
        let (header, footer) = (doc.paper.header.as_points(), doc.paper.footer.as_points());
        let mut all = Decorations { lines: Vec::new(), rules: Vec::new(), tables: Vec::new() };
        for k in self.pages_in(&visible) {
            let top = self.pages[k];
            // Everything as on paper, and how far each column's notes move to the right.
            let mut shifts = Vec::new();
            let mut printed = Placed::default();
            let number = k + usize::from(doc.numbering.first_page);
            let h = self.band_on(doc, false, k);
            if let Some(story) = doc.headers.get(h) {
                print::band(&mut printed, (Part::Header(h), number), story, 0.0, header, doc, metrics);
            }
            let f = self.band_on(doc, true, k);
            if let Some(story) = doc.footers.get(f) {
                // V2: the footer's lines lie one pixel lower than on paper.
                let from = self.page_height - footer + 1.0;
                print::band(&mut printed, (Part::Footer(f), number), story, from, footer, doc, metrics);
            }
            shifts.resize(printed.lines.len(), 0.0);
            for w in self.windows.iter().filter(|w| w.page == k) {
                let Some(notes_top) = w.notes_top else { continue };
                let shift = w.column as f64 * self.column_pitch;
                let mut y = notes_top - top;
                for (k, part) in w.notes.iter().enumerate() {
                    let story = StoryLines::note(part.note, doc, metrics);
                    if k == 0 {
                        // V2b: a whole pixel thick, from 72 to 190.
                        let rule = story.rule_above(part.lines.start, notes_top, shift);
                        all.rules.push(Rect { width: rule.width + 0.5, height: 1.0, ..rule });
                    }
                    let tables = printed.tables.len();
                    for n in part.lines.clone() {
                        story.place(&mut printed, (Part::Footnote(part.note), number), n, y, 0.0);
                        y += story.height(n);
                    }
                    shifts.resize(printed.lines.len(), shift);
                    for table in &mut printed.tables[tables..] {
                        table.corner.0 += shift;
                        table.boxes.iter_mut().for_each(|b| b.x += shift);
                    }
                }
            }
            for mut table in printed.tables {
                table.corner.1 += top;
                table.boxes.iter_mut().for_each(|b| b.y += top);
                all.tables.push(table);
            }
            let page = PrintedPage {
                shift: 0.0,
                number,
                rules: Vec::new(),
                lines: printed.lines,
                boxes: Vec::new(),
            };
            for (shift, line) in shifts.iter().zip(&page.lines) {
                let mut pieces = print::pieces(doc, &page, line, metrics);
                for piece in &mut pieces {
                    piece.x += shift;
                }
                let mut icons = Vec::new();
                if markers {
                    icons =
                        crate::view::icons(&line.story(doc).paragraphs[line.paragraph], &line.laid(), |_| {
                            true
                        });
                    for icon in &mut icons {
                        icon.rect.x += shift;
                    }
                }
                let mut invisibles = Vec::new();
                if show_invisibles {
                    let paragraph = &line.story(doc).paragraphs[line.paragraph];
                    invisibles = crate::view::invisibles(paragraph, &line.laid(), line.last);
                    invisibles.iter_mut().for_each(|sign| sign.shift(*shift));
                }
                all.lines.push(ViewLine {
                    top: top + line.top,
                    height: line.height,
                    baseline: line.baseline,
                    pieces,
                    icons,
                    invisibles,
                });
            }
        }
        all
    }
}

/// The lines that Show Invisibles shows on a page whose top is at `top`: how far the printer reaches, and across the
/// paper where the header ends and the footer begins (MK8 first, pages). A page is as wide as the paper without its
/// binding margins, the left one of which is `aside`: what the printer reaches beside that is not seen (bind,
/// alternate). Which of their dots are black goes by how far they are from the page's left edge and from the end of the
/// first page's header, or from the first page's top if Page Setup sets the header's height (headopen, landpages,
/// hfheight); each line begins with one.
fn guides_of(paper: &Paper, aside: f64, height: f64, top: f64, out: &mut Vec<Guide>) {
    let [from, left, to, right] = paper.reach.map(f64::from);
    let (left, right, width) = (left - aside, right - aside, paper.width.as_points());
    let header = paper.header.as_points().floor();
    let first = top - if paper.fixed_bands { 0.0 } else { header - 1.0 };
    let odd = |n: f64| (first + n).rem_euclid(2.0).floor();
    let mut line = |kind: GuideKind, x: f64, y: f64, right: f64, bottom: f64| {
        let rect = Rect { x, y: top + y, width: right - x, height: bottom - y };
        if rect.width > 0.0 && rect.height > 0.0 {
            out.push(Guide { kind, rect });
        }
    };
    for y in [from, to - 1.0] {
        let left = left.max(0.0);
        line(GuideKind::Edge, left + odd(left + y), y, right.min(width), y + 1.0);
    }
    for x in [left, right - 1.0].into_iter().filter(|&x| x >= 0.0 && x < width) {
        line(GuideKind::Edge, x, from + odd(x + from), x + 1.0, to);
    }
    for y in [header - 1.0, height - paper.footer.as_points().floor()] {
        line(GuideKind::Band, 2.0 * odd(y), y, width, y + 1.0);
    }
}

/// Gives what a paragraph has in the column, the table before it and its lines, with the markers in each, to
/// `add`. `notes` is how many notes there are.
fn column_of(
    (story, layout): (&Story, &Layout),
    p: usize,
    kept: Option<Kept>,
    notes: usize,
    mut add: impl FnMut(ColumnLine, Marks),
) {
    let paragraph = &story.paragraphs[p];
    let mut note = layout.before(p).notes;
    let mut refer = |marks: Marks| {
        let first = note;
        note += marks.notes;
        first.min(notes)..note.min(notes)
    };
    // A table is one line of the column: it goes on a page whole (T2 long).
    if let Some(t) = &paragraph.table_before {
        let marks = paragraph.table_marks();
        let line = ColumnLine {
            top: layout.table_top(p, t),
            height: t.height(),
            gap: layout.gaps[p][0],
            break_before: paragraph.break_before,
            kept,
            table: true,
            picture: None,
            notes: refer(marks),
        };
        add(line, marks);
    }
    // Most have none of these characters, and need not be read.
    let marked = paragraph.marks() != Marks::default();
    let picture = paragraph.has(special::GRAPHIC).then_some(p);
    for (k, line) in layout.paragraphs[p].iter().enumerate() {
        let starts = k == 0 && paragraph.table_before.is_none();
        let marks = if marked { Marks::of(&paragraph.text()[line.range.clone()]) } else { Marks::default() };
        let line = ColumnLine {
            top: layout.tops[p] + line.top,
            height: line.height,
            gap: if k == 0 { layout.gaps[p][1] } else { 0.0 },
            break_before: if starts { paragraph.break_before } else { Break::None },
            kept,
            table: false,
            picture,
            notes: refer(marks),
        };
        add(line, marks);
    }
}

/// Whether a story goes on the pages line by line as another does: what is written on the lines is no matter.
/// `notes` is how many notes there are; `looked` gets one more for each paragraph that had to be looked at.
pub(crate) fn on_same_pages(
    now: (&Story, &Layout),
    then: (&Story, &Layout),
    notes: usize,
    looked: &mut usize,
) -> bool {
    let lines = |(story, layout): (&Story, &Layout), p: usize| {
        let mut all = Vec::new();
        column_of((story, layout), p, None, notes, |line, marks| all.push((line, marks)));
        all
    };
    // What the runs that are kept on a page go by.
    let kept = |p: &Paragraph| (p.keep, p.keep_anew, p.break_before);
    let count = now.0.paragraphs.len();
    count == then.0.paragraphs.len()
        && now.1.places_as(then.1)
        && (0..count).all(|p| {
            let (one, other) = (&now.0.paragraphs[p], &then.0.paragraphs[p]);
            let same = one.is_copy_of(other) && Arc::ptr_eq(&now.1.paragraphs[p], &then.1.paragraphs[p]);
            *looked += usize::from(!same);
            same || kept(one) == kept(other) && lines(now, p) == lines(then, p)
        })
}

/// What the pages show besides the main text.
pub struct Decorations {
    pub lines: Vec<ViewLine>,
    pub rules: Vec<Rect>,
    pub(crate) tables: Vec<PlacedTable>,
}

/// How a story shows in the Header/Footer or Footnote view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockKind {
    Header,
    Footer,
    Note,
}

/// The bar of a header or footer in Header/Footer View, in pixels (V2c).
pub const BAR: f64 = 19.0;
/// Grey between one story and the next in those views (V2c, V3).
pub const BLOCK_GAP: f64 = 6.0;

/// The Header/Footer or Footnote view: its stories one below the other.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stack {
    /// Each story's text's top, from the top of the window's text area.
    pub tops: Vec<f64>,
    /// Each story's area, from its black line above it to the three black rows below it.
    pub spans: Vec<(f64, f64)>,
    pub white: Vec<Rect>,
    pub black: Vec<Rect>,
    pub bars: Vec<Bar>,
    /// How far down the window can be scrolled to show: to where the text of one more story would start
    /// (TH2 many-new).
    pub end: f64,
}

/// Stacks the stories of a Header/Footer or Footnote view, given each one's kind and the
/// height of its lines (V2c, V3): a black line above each; a header's text, a black line and
/// its bar; a footer's bar, a black line and its text; a note's text; three black rows below
/// each, and six rows of grey before the next. The first black line lies just above the text
/// area.
pub fn stack(stories: &[(BlockKind, f64)], width: f64) -> Stack {
    let mut out = Stack::default();
    let rect = |y: f64, height: f64| Rect { x: 0.0, y, width, height };
    let mut y = -1.0;
    for &(kind, height) in stories {
        let start = y;
        out.black.push(rect(y, 1.0));
        y += 1.0;
        if kind == BlockKind::Footer {
            out.bars.push(Bar { rect: rect(y, BAR), footer: true, even: true, odd: true });
            out.black.push(rect(y + BAR, 1.0));
            y += BAR + 1.0;
        }
        out.tops.push(y);
        out.white.push(rect(y, height));
        y += height;
        if kind == BlockKind::Header {
            out.black.push(rect(y, 1.0));
            out.bars.push(Bar { rect: rect(y + 1.0, BAR), footer: false, even: true, odd: true });
            y += 1.0 + BAR;
        }
        out.black.push(rect(y, 3.0));
        y += 3.0;
        out.spans.push((start, y));
        y += BLOCK_GAP;
    }
    out.end = y + 1.0;
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::units::Twips;

    fn column(n: usize) -> Vec<ColumnLine> {
        (0..n).map(|i| ColumnLine::plain(i as f64 * 16.0, 16.0, Break::None)).collect()
    }

    /// V1: 100 lines of 16 points. The first page's first line lies the header and the factor
    /// below the page's top; the second page's first line, measured from that page's top, as
    /// V1's screenshots show it after Go to Page… 2.
    #[test]
    fn pages_on_screen() {
        let cases = [
            // header, footer, wrap, first page's text, second page's text
            (65, 65, 24, 89.0, 82.0),
            (65, 65, 6, 71.0, 62.0),
            (65, 65, 64, 129.0, 114.0),
            (30, 30, 24, 54.0, 41.0),
            (108, 65, 24, 132.0, 120.0),
            (65, 108, 24, 89.0, 77.0),
        ];
        for (header, footer, wrap, first, second) in cases {
            let paper = Paper {
                header: Twips::points(header),
                footer: Twips::points(footer),
                wrap: Twips::points(wrap),
                ..Paper::LETTER
            };
            let view = PageView::new(&column(100), &[], &paper);
            let tops: Vec<f64> = view.column.iter().map(|&y| view.place(y).1).collect();
            assert_eq!(tops[0], first, "{header} {footer} {wrap}");
            let page_two = view.pages[1];
            assert_eq!(page_two, 802.0);
            let line = tops.iter().position(|&y| y > page_two).unwrap();
            assert_eq!(tops[line] - page_two, second, "{header} {footer} {wrap}");
            // From the view back to the column, on both pages.
            assert_eq!(view.to_column(100.0, tops[line]), (100.0, view.column[line]));
            assert_eq!(view.place(view.column[line] + 3.0), (0.0, tops[line] + 3.0));
        }
    }

    /// What shows in a window is among the lines given for it, wherever the window ends: a tall line that did
    /// not fit on the page before starts in the grey above its own.
    #[test]
    fn the_lines_of_a_window() {
        let mut lines = column(37);
        for k in 0..20 {
            lines.push(ColumnLine::plain(37.0 * 16.0 + f64::from(k) * 90.0, 90.0, Break::None));
        }
        let view = PageView::new(&lines, &[], &Paper { wrap: Twips::points(6), ..Paper::LETTER });
        let tops: Vec<f64> = view.column.iter().map(|&y| view.place(y).1).collect();
        assert!(tops.iter().any(|y| view.pages[1..].iter().any(|page| (page - 10.0..*page).contains(y))));
        for start in 0..1700 {
            let window = f64::from(start)..f64::from(start) + 300.0;
            let within = view.column_in(&window);
            for (line, &top) in lines.iter().zip(&tops) {
                let shows = top < window.end && top + line.height > window.start;
                assert!(!shows || within.contains(&line.top), "the line at {top} in {window:?}");
            }
        }
    }

    /// P12: two and three columns of 100 lines side by side, each column's window shown as a
    /// page's; the second column starts 7 points above its grid line, the third 14.
    #[test]
    fn columns_on_screen() {
        for (columns, starts) in
            [(2, vec![(0.0, 89.0), (306.0, 82.0)]), (3, vec![(0.0, 89.0), (204.0, 82.0), (408.0, 75.0)])]
        {
            let view = PageView::new(&column(100), &[], &Paper { columns, ..Paper::LETTER });
            assert_eq!(view.pages.len(), if columns == 2 { 2 } else { 1 });
            let found: Vec<(f64, f64)> =
                [0, 39, 78].iter().take(columns as usize).map(|&i| view.place(view.column[i])).collect();
            assert_eq!(found, starts);
            assert_eq!(view.to_column(starts[1].0 + 80.0, starts[1].1 + 1.0), (80.0, view.column[39] + 1.0));
        }
    }

    /// V2 and V2b, measured on screen: the header "Page #" shows "Page 2" with its baseline 60
    /// below the second page's top; the footer "- 1 -" has its baseline at 740 on the first
    /// page; a note on Line 010 shows below Line 038 with its rule at 701 and its baseline at
    /// 719; the reference shows "1".
    #[test]
    fn lab_decorations_v2() {
        use crate::layout::ScreenMetrics;
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let open = |name: &str| {
            let data = std::fs::read(lab.join("sources/V2b").join(name)).ok()?;
            Some(crate::session::Session::open(crate::wn::read(&data).ok()?, ScreenMetrics::parse(&metrics)))
        };
        let text = |l: &ViewLine| l.pieces.iter().map(|p| p.text.as_str()).collect::<String>();
        if let Some(mut session) = open("hfpage") {
            session.window_height = 1000.0;
            let view = session.view();
            let page_two = view.pages[1].y;
            let found: Vec<(String, f64)> = view
                .decorations
                .iter()
                .filter(|l| !text(l).is_empty())
                .map(|l| (text(l), l.top + l.baseline))
                .collect();
            assert!(found.contains(&("Page 2".to_owned(), page_two + 60.0)), "{found:?}");
            assert!(found.contains(&("- 1 -".to_owned(), 740.0)), "{found:?}");
        }
        if let Some(session) = open("note10") {
            let view = session.view();
            // From 73 to 190 on screen, the view's 72 to 190.
            assert_eq!(view.rules.first(), Some(&Rect { x: 72.0, y: 701.0, width: 118.0, height: 1.0 }));
            let note = view.decorations.iter().find(|l| text(l).contains("Note one.")).unwrap();
            assert_eq!(note.top + note.baseline, 719.0);
            let reference = view.lines.iter().find(|l| text(l).starts_with("Line 010")).unwrap();
            assert_eq!(text(reference), "Line 0101");
        }
    }

    /// V2c and V3, measured from the top of the text area (screen y 60): a header of four
    /// lines and a footer; two notes of one line each.
    #[test]
    fn stacked_views() {
        let hf = stack(&[(BlockKind::Header, 64.0), (BlockKind::Footer, 64.0)], 612.0);
        assert_eq!(hf.tops, [0.0, 114.0]);
        let black: Vec<(f64, f64)> = hf.black.iter().map(|r| (r.y, r.height)).collect();
        assert_eq!(black, [(-1.0, 1.0), (64.0, 1.0), (84.0, 3.0), (93.0, 1.0), (113.0, 1.0), (178.0, 3.0)]);
        let bars: Vec<f64> = hf.bars.iter().map(|b| b.rect.y).collect();
        assert_eq!(bars, [65.0, 94.0]);
        let notes = stack(&[(BlockKind::Note, 18.0), (BlockKind::Note, 18.0)], 612.0);
        assert_eq!(notes.tops, [0.0, 28.0]);
        let black: Vec<(f64, f64)> = notes.black.iter().map(|r| (r.y, r.height)).collect();
        assert_eq!(black, [(-1.0, 1.0), (18.0, 3.0), (27.0, 1.0), (46.0, 3.0)]);
    }
}
