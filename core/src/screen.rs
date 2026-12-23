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

use crate::document::{Break, Document, Paper, Story, special};
use crate::layout::Metrics;
use crate::navigate::Layout;
use crate::paginate::{ColumnLine, NotePart, PageFrame, RULE_ABOVE_NOTES, paginate};
use crate::print::{self, Part, PrintedLine, PrintedPage};
use crate::view::{Bar, Rect, ViewLine};
use std::ops::Range;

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

/// What lies above a page's text (see [`PageView::above_text`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Above {
    /// The header band.
    Band,
    /// Between the header band and the text, which starts at this y in the column.
    Gap(f64),
}

/// Where one window of the column (a page's text, or one of its columns) is shown.
#[derive(Clone, Debug, PartialEq)]
struct Window {
    page: usize,
    column: usize,
    /// Where the window starts in the column, and where that lies in the view.
    grid: f64,
    origin: f64,
    /// The window's footnotes and where they start in the view.
    notes: Vec<NotePart>,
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
            windows.push(Window {
                page: window.page,
                column: window.column,
                grid: window.grid,
                origin,
                notes: window.notes.clone(),
                notes_top,
            });
            for i in window.lines.clone() {
                line_window[i] = w;
            }
        }
        let count = placed.last().map_or(1, |w| w.page + 1);
        PageView {
            pages: (0..count).map(|k| k as f64 * pitch).collect(),
            page_height: frame.paper_height,
            column: lines.iter().map(|l| l.top).collect(),
            line_window,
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
        let mut lines = Vec::new();
        let mut markers = Vec::new();
        let mut note = 0;
        let mut text_lines = Vec::new();
        for (p, paragraph) in story.paragraphs.iter().enumerate() {
            // A table is one line of the column: it goes on a page whole (T2 long).
            if let Some(t) = &paragraph.table_before {
                let range = note.min(notes.len())..(note + t.notes()).min(notes.len());
                note += t.notes();
                let marks = t.marks();
                markers.extend(std::iter::repeat_n((lines.len(), special::HEADER), marks.headers));
                markers.extend(std::iter::repeat_n((lines.len(), special::FOOTER), marks.footers));
                lines.push(ColumnLine {
                    top: layout.tops[p] - t.height(),
                    height: t.height(),
                    page_break: paragraph.break_before != Break::None,
                    kept: false,
                    notes: range,
                });
            }
            for (k, line) in layout.paragraphs[p].iter().enumerate() {
                let page_break =
                    k == 0 && paragraph.break_before != Break::None && paragraph.table_before.is_none();
                text_lines.push(lines.len());
                let mut refs = 0;
                for c in paragraph.text()[line.range.clone()].chars() {
                    match c {
                        special::FOOTNOTE => refs += 1,
                        special::HEADER | special::FOOTER => markers.push((lines.len(), c)),
                        _ => {}
                    }
                }
                let range = note.min(notes.len())..(note + refs).min(notes.len());
                note += refs;
                lines.push(ColumnLine {
                    top: layout.tops[p] + line.top,
                    height: line.height,
                    page_break,
                    kept: paragraph.keep,
                    notes: range,
                });
            }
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

    /// The page the n-th line is on, counted from 0.
    pub fn page_of_line(&self, n: usize) -> usize {
        self.page_of_column_line(self.text_lines.get(n).copied().unwrap_or(n))
    }

    fn page_of_column_line(&self, i: usize) -> usize {
        self.line_window.get(i).and_then(|&w| self.windows.get(w)).map_or(0, |w| w.page)
    }

    /// Where a point `y` of the column lies in the view, on the line that holds it: how far
    /// right its column is moved, and its y.
    pub fn place(&self, y: f64) -> (f64, f64) {
        let i = self.column.partition_point(|&top| top <= y);
        let window = match i {
            0 => self.windows.first(),
            _ => self.windows.get(self.line_window[i - 1]),
        };
        window.map_or((0.0, y), |w| (w.column as f64 * self.column_pitch, w.origin + (y - w.grid)))
    }

    /// Where a point of the view lies above a page's text (C1, C1b): in the header band at the
    /// page's top (`header` high), or between it and the page's text, which then gives the y
    /// in the column where the page's text starts.
    pub fn above_text(&self, y: f64, header: f64) -> Option<Above> {
        let page = self.pages.partition_point(|&top| top <= y).checked_sub(1)?;
        if y - self.pages[page] < header {
            return Some(Above::Band);
        }
        let first =
            self.windows.iter().filter(|w| w.page == page).min_by(|a, b| a.origin.total_cmp(&b.origin))?;
        (y < first.origin).then_some(Above::Gap(first.grid))
    }

    /// Where a point of the view lies in the column: its x within its column and its y, on
    /// the page and in the column whose area holds it.
    pub fn to_column(&self, x: f64, y: f64) -> (f64, f64) {
        let page = self.pages.partition_point(|&top| top <= y).saturating_sub(1);
        let column = (x / self.column_pitch).floor().max(0.0) as usize;
        let on_page: Vec<&Window> = self.windows.iter().filter(|w| w.page == page).collect();
        let Some(w) = on_page.iter().find(|w| w.column == column).or(on_page.last()) else {
            return (x, y);
        };
        (x - w.column as f64 * self.column_pitch, w.grid + (y - w.origin))
    }

    /// What the pages show besides the main text: each page's header and footer, and its
    /// footnotes with their rules, with page and note numbers filled in (V2).
    /// With `metrics` showing markers (Show Markers), the markers in headers, footers and notes
    /// are icons (MK3). Only the pages that reach into `visible`, a stretch of the page view,
    /// are given theirs.
    pub fn decorations(
        &self,
        doc: &Document,
        metrics: &dyn Metrics,
        visible: Range<f64>,
    ) -> (Vec<ViewLine>, Vec<Rect>) {
        let markers = metrics.shows_markers();
        let (header, footer) = (doc.paper.header.as_points(), doc.paper.footer.as_points());
        let mut lines = Vec::new();
        let mut rules = Vec::new();
        for (k, &top) in self.pages.iter().enumerate() {
            if top + self.page_height <= visible.start || top >= visible.end {
                continue;
            }
            let mut printed: Vec<(f64, PrintedLine)> = Vec::new();
            let mut add =
                |shift: f64, out: Vec<PrintedLine>| printed.extend(out.into_iter().map(|l| (shift, l)));
            let h = print::in_force(doc, &self.header_from, false, k);
            if let Some(story) = doc.headers.get(h) {
                let mut out = Vec::new();
                print::band(&mut out, Part::Header(h), story, 0.0, header, doc, metrics);
                add(0.0, out);
            }
            let f = print::in_force(doc, &self.footer_from, true, k);
            if let Some(story) = doc.footers.get(f) {
                // V2: the footer's lines lie one pixel lower than on paper.
                let mut out = Vec::new();
                print::band(
                    &mut out,
                    Part::Footer(f),
                    story,
                    self.page_height - footer + 1.0,
                    footer,
                    doc,
                    metrics,
                );
                add(0.0, out);
            }
            for w in self.windows.iter().filter(|w| w.page == k) {
                let Some(notes_top) = w.notes_top else { continue };
                let shift = w.column as f64 * self.column_pitch;
                rules.push(Rect {
                    x: 72.0 + shift,
                    y: notes_top - RULE_ABOVE_NOTES,
                    width: 118.0,
                    height: 1.0,
                });
                let mut y = notes_top - top;
                for part in &w.notes {
                    let story = print::story_lines(&doc.footnotes[part.note], doc, metrics);
                    let mut out = Vec::new();
                    for (paragraph, last, line) in story.skip(part.lines.start).take(part.lines.len()) {
                        out.push(PrintedLine {
                            part: Part::Footnote(part.note),
                            paragraph,
                            range: line.range.clone(),
                            edges: line.edges.clone(),
                            last,
                            top: y,
                            height: line.height,
                            baseline: line.baseline,
                        });
                        y += line.height;
                    }
                    add(shift, out);
                }
            }
            let page = PrintedPage {
                shift: 0.0,
                number: k + usize::from(doc.numbering.first_page),
                rule: None,
                lines: printed.iter().map(|(_, l)| l.clone()).collect(),
                boxes: Vec::new(),
            };
            for ((shift, _), line) in printed.iter().zip(&page.lines) {
                let mut pieces = print::pieces(doc, &page, line, metrics);
                for piece in &mut pieces {
                    piece.x += shift;
                }
                let mut icons = Vec::new();
                if markers {
                    let story = match line.part {
                        Part::Header(i) => &doc.headers[i],
                        Part::Footer(i) => &doc.footers[i],
                        Part::Footnote(i) => &doc.footnotes[i],
                        Part::Body => &doc.body,
                        Part::Cell(p, c) => {
                            &doc.body.paragraphs[p].table_before.as_ref().expect("a table").cells[c].story
                        }
                    };
                    let laid = crate::layout::Line {
                        range: line.range.clone(),
                        edges: line.edges.clone(),
                        top: 0.0,
                        height: line.height,
                        baseline: line.baseline,
                        slants: Vec::new(),
                    };
                    icons = crate::view::icons(&story.paragraphs[line.paragraph], &laid, |_| true);
                    for icon in &mut icons {
                        icon.rect.x += shift;
                    }
                }
                lines.push(ViewLine {
                    top: top + line.top,
                    height: line.height,
                    baseline: line.baseline,
                    pieces,
                    icons,
                    invisibles: Vec::new(),
                });
            }
        }
        (lines, rules)
    }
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
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::units::Twips;

    fn column(n: usize) -> Vec<ColumnLine> {
        (0..n).map(|i| ColumnLine::plain(i as f64 * 16.0, 16.0, false)).collect()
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
