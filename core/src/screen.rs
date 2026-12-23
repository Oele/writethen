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
    /// Each line's top in the column and in the view, in the column's order.
    column: Vec<f64>,
    view: Vec<f64>,
    /// Where each page's window starts in the column, and in the view.
    grids: Vec<(f64, f64)>,
}

impl PageView {
    /// The page view of lines laid out in one column.
    pub fn new(lines: &[ColumnLine], paper: &Paper) -> PageView {
        let frame = PageFrame::of(paper);
        let plain: Vec<ColumnLine> =
            lines.iter().map(|l| ColumnLine::plain(l.top, l.height, l.page_break)).collect();
        let pitch = frame.paper_height + BAND;
        let text = frame.header + frame.wrap;
        let pages = paginate(&plain, &[], &frame);
        let mut view = vec![0.0; lines.len()];
        let mut grids = Vec::new();
        for (k, page) in pages.iter().enumerate() {
            let origin = k as f64 * pitch + text;
            grids.push((page.grid, origin));
            for i in page.lines.clone() {
                view[i] = origin + (lines[i].top - page.grid);
            }
        }
        PageView {
            pages: (0..pages.len()).map(|k| k as f64 * pitch).collect(),
            page_height: frame.paper_height,
            column: lines.iter().map(|l| l.top).collect(),
            view,
            grids,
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

    /// Where a point `y` of the column lies in the view: on the line that holds it.
    pub fn to_view(&self, y: f64) -> f64 {
        let i = self.column.partition_point(|&top| top <= y);
        if i == 0 {
            return self.grids.first().map_or(y, |&(grid, origin)| origin + (y - grid));
        }
        self.view[i - 1] + (y - self.column[i - 1])
    }

    /// Where a point `y` of the view lies in the column: on the page whose area holds it.
    pub fn to_column(&self, y: f64) -> f64 {
        let k = self.pages.partition_point(|&top| top <= y).saturating_sub(1);
        self.grids.get(k).map_or(y, |&(grid, origin)| grid + (y - origin))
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
            assert_eq!(view.view[0], first, "{header} {footer} {wrap}");
            let page_two = view.pages[1];
            assert_eq!(page_two, 802.0);
            let line = view.view.iter().position(|&y| y > page_two).unwrap();
            assert_eq!(view.view[line] - page_two, second, "{header} {footer} {wrap}");
            // From the view back to the column, on both pages.
            assert_eq!(view.to_column(view.view[line]), view.column[line]);
            assert_eq!(view.to_view(view.column[line] + 3.0), view.view[line] + 3.0);
        }
    }
}
