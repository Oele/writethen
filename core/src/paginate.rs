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

use crate::document::Paper;

/// The window is this much shorter than the room between header and footer (P4: the same
/// with headers and footers of 30, 65 and 108 points).
pub const GAP: f64 = 31.0;

/// The page around the main text: the paper's height and the header's and footer's heights,
/// in points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PageFrame {
    pub paper_height: f64,
    pub header: f64,
    pub footer: f64,
}

impl PageFrame {
    pub fn of(paper: &Paper) -> PageFrame {
        PageFrame {
            paper_height: paper.height.as_points(),
            header: paper.header.as_points(),
            footer: paper.footer.as_points(),
        }
    }

    /// How far apart the page breaks lie: 631 points on US Letter with 65-point header and
    /// footer.
    pub fn window(&self) -> f64 {
        self.paper_height - self.header - self.footer - GAP
    }

    /// The middle of the room between header and footer, from the paper's top: where each
    /// page's stretch of the column is centred.
    pub fn middle(&self) -> f64 {
        (self.paper_height + self.header - self.footer) / 2.0
    }
}

/// One printed page.
#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    /// The lines on the page, as indices into the lines given to [`paginate`].
    pub lines: Range<usize>,
    /// Where the page's stretch of the column starts in the column's own coordinates.
    pub start: f64,
    /// The paper's top edge to the top of the stretch, in points.
    pub top: f64,
}

impl Page {
    /// Where a line whose top lies at `y` in the column is printed, in points from the paper's
    /// top edge.
    pub fn paper_y(&self, y: f64) -> f64 {
        self.top + (y - self.start)
    }
}

/// Splits a column of lines, each a (top, height) in points with the first at 0, into pages. A line taller than the window
/// starts a page, whose window then reaches to the next break of the grid below its bottom
/// (untested in WriteNow). An empty column gives one empty page.
pub fn paginate(lines: &[(f64, f64)], frame: &PageFrame) -> Vec<Page> {
    let window = frame.window();
    let mut starts: Vec<(usize, f64)> = vec![(0, lines.first().map_or(0.0, |l| l.0))];
    let mut boundary = window;
    for (i, &(top, height)) in lines.iter().enumerate() {
        if top + height <= boundary {
            continue;
        }
        if starts.last().is_some_and(|s| s.0 < i) {
            starts.push((i, top));
        }
        while top + height > boundary {
            boundary += window;
        }
    }
    let count = starts.len();
    (0..count)
        .map(|k| {
            let (first, start) = starts[k];
            let (end_line, end) = match starts.get(k + 1) {
                Some(&(next, next_top)) => (next, next_top),
                None => (lines.len(), window * count as f64),
            };
            Page { lines: first..end_line, start, top: (frame.middle() - (end - start) / 2.0).floor() }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const LETTER: PageFrame = PageFrame { paper_height: 792.0, header: 65.0, footer: 65.0 };

    fn column(n: usize, h: f64) -> Vec<(f64, f64)> {
        (0..n).map(|i| (i as f64 * h, h)).collect()
    }

    fn summary(pages: &[Page]) -> Vec<(usize, f64)> {
        pages.iter().map(|p| (p.lines.len(), p.top)).collect()
    }

    #[test]
    fn lines_on_pages() {
        // P3: one page of any length up to 39 lines; its text 80 points down.
        assert_eq!(summary(&paginate(&column(1, 16.0), &LETTER)), [(1, 80.0)]);
        assert_eq!(summary(&paginate(&column(39, 16.0), &LETTER)), [(39, 80.0)]);
        // 40 lines: the 40th line's bottom (640) lies below 631.
        assert_eq!(summary(&paginate(&column(40, 16.0), &LETTER)), [(39, 84.0), (1, 77.0)]);
        assert_eq!(summary(&paginate(&column(100, 16.0), &LETTER)), [(39, 84.0), (39, 84.0), (22, 73.0)]);
        // P1 lines1000: the third page holds 40 lines.
        let pages = paginate(&column(1000, 16.0), &LETTER);
        assert_eq!(pages.len(), 26);
        assert_eq!(summary(&pages[..4]), [(39, 84.0), (39, 84.0), (40, 76.0), (39, 84.0)]);
        assert_eq!(summary(&pages[25..]), [(15, 73.0)]);
        assert_eq!(pages[2].paper_y(pages[2].start + 16.0), 92.0);
        assert_eq!(summary(&paginate(&[], &LETTER)), [(0, 80.0)]);
    }

    #[test]
    fn a_line_taller_than_the_window() {
        let lines = [(0.0, 16.0), (16.0, 700.0), (716.0, 16.0), (732.0, 600.0)];
        let pages = paginate(&lines, &LETTER);
        assert_eq!(pages.iter().map(|p| p.lines.clone()).collect::<Vec<_>>(), [0..1, 1..3, 3..4]);
    }

    /// Lays out the main text of every document printed in P1 to P4 and compares each page's
    /// lines and its top with WriteNow's PostScript: the clip rectangle each page draws in
    /// starts at the top of its first line, in the driver's coordinates (31 points below the
    /// paper's top on the LaserWriter).
    #[test]
    fn lab_pages() {
        use crate::layout::{Frame, ScreenMetrics, lay_out, tests::printed_lines};
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        let mut failures = Vec::new();
        let mut seen = 0;
        for experiment in ["P1", "P2", "P3", "P4"] {
            let Ok(entries) = std::fs::read_dir(lab.join("docs").join(experiment)) else { continue };
            let mut paths: Vec<_> = entries.flatten().map(|e| e.path()).collect();
            paths.sort();
            for path in paths.iter().filter(|p| p.extension().is_some_and(|e| e == "ps")) {
                let stem = path.file_stem().unwrap().to_string_lossy().into_owned();
                let source = lab.join("sources").join(experiment).join(&stem);
                let Ok(data) = std::fs::read(path.with_extension("wn")).or_else(|_| std::fs::read(&source))
                else {
                    continue;
                };
                let doc = crate::wn::read(&data).unwrap();
                let mut lines = Vec::new();
                let mut y = 0.0;
                for p in &doc.body.paragraphs {
                    for l in lay_out(p, &metrics, &Frame::new(&p.format, doc.paper.width)) {
                        lines.push((y, l.height));
                        y += l.height;
                    }
                }
                let ps = crate::mac_roman::decode(&std::fs::read(path).unwrap());
                let printed: Vec<usize> = printed_lines(&ps).iter().map(Vec::len).collect();
                // Each page clips to its printable area ("gS 0 0 552 730 rC") and then to its
                // text: "0 top width height rC".
                let clips: Vec<f64> = ps
                    .split("%%Page:")
                    .skip(1)
                    .filter_map(|page| {
                        let clip = page
                            .split(['\r', '\n'])
                            .filter_map(|l| l.strip_suffix(" rC"))
                            .find(|l| !l.starts_with("gS"))?;
                        clip.split(' ').nth(1)?.parse().ok()
                    })
                    .collect();
                let pages = paginate(&lines, &PageFrame::of(&doc.paper));
                let ours: Vec<(usize, f64)> = pages.iter().map(|p| (p.lines.len(), p.top - 31.0)).collect();
                let theirs: Vec<(usize, f64)> = printed.into_iter().zip(clips).collect();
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
