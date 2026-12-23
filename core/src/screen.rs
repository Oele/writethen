//! The document window's page view: where the main text's lines and the pages lie in the
//! window's scrollable area (spec/screen.md, experiment V1).
//!
//! Each page is as tall as the paper, and a grey band of `BAND` pixels lies between one page
//! and the next. A page's window of the column (`paginate`) starts the header's height and
//! the Page Wrap Factor below the page's top edge, so a page's first line, which may start a
//! little above its grid line, lies that little higher. Footnotes take no room here (not yet
//! observed on screen).

use crate::document::{Break, Paper, Story};
use crate::navigate::Layout;
use crate::paginate::{ColumnLine, PageFrame, paginate};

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
}

/// Where one window of the column (a page's text, or one of its columns) is shown.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Window {
    page: usize,
    column: usize,
    /// Where the window starts in the column, and where that lies in the view.
    grid: f64,
    origin: f64,
}

impl PageView {
    /// The page view of lines laid out in one column.
    pub fn new(lines: &[ColumnLine], paper: &Paper) -> PageView {
        let frame = PageFrame::of(paper);
        let plain: Vec<ColumnLine> =
            lines.iter().map(|l| ColumnLine::plain(l.top, l.height, l.page_break)).collect();
        let pitch = frame.paper_height + BAND;
        let text = frame.header + frame.wrap;
        let placed = paginate(&plain, &[], &frame);
        let mut line_window = vec![0; lines.len()];
        let mut windows = Vec::new();
        for (w, window) in placed.iter().enumerate() {
            windows.push(Window {
                page: window.page,
                column: window.column,
                grid: window.grid,
                origin: window.page as f64 * pitch + text,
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
        }
    }

    /// The page view of a story's lines as the session lays them out.
    pub fn of_layout(story: &Story, layout: &Layout, paper: &Paper) -> PageView {
        let mut lines = Vec::new();
        for (p, paragraph) in story.paragraphs.iter().enumerate() {
            for (k, line) in layout.paragraphs[p].iter().enumerate() {
                let page_break = k == 0 && paragraph.break_before != Break::None;
                lines.push(ColumnLine::plain(layout.tops[p] + line.top, line.height, page_break));
            }
        }
        PageView::new(&lines, paper)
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
            let view = PageView::new(&column(100), &paper);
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
            let view = PageView::new(&column(100), &Paper { columns, ..Paper::LETTER });
            assert_eq!(view.pages.len(), if columns == 2 { 2 } else { 1 });
            let found: Vec<(f64, f64)> =
                [0, 39, 78].iter().take(columns as usize).map(|&i| view.place(view.column[i])).collect();
            assert_eq!(found, starts);
            assert_eq!(view.to_column(starts[1].0 + 80.0, starts[1].1 + 1.0), (80.0, view.column[39] + 1.0));
        }
    }
}
