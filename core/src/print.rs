//! Printed pages: the main text's pages (`paginate`) with each page's header and footer, as
//! WriteNow prints them (spec/printing.md, P6). Footnotes are not placed yet.

use std::ops::Range;

use crate::document::{Break, Document, Story, special};
use crate::layout::{Frame, Metrics, lay_out};
use crate::paginate::{ColumnLine, PageFrame, paginate};

/// Which story a printed line belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// The header in force on the page: an index into the document's headers.
    Header(usize),
    Body,
    Footer(usize),
}

/// One line on a printed page.
#[derive(Clone, Debug, PartialEq)]
pub struct PrintedLine {
    pub part: Part,
    pub paragraph: usize,
    /// The line's bytes in its paragraph's text.
    pub range: Range<usize>,
    /// Points from the paper's top edge.
    pub top: f64,
    pub height: f64,
    pub baseline: f64,
}

/// One printed page: its number and its lines, header first, then the main text, then the
/// footer.
#[derive(Clone, Debug, PartialEq)]
pub struct PrintedPage {
    pub number: usize,
    pub lines: Vec<PrintedLine>,
}

/// The pages of a document. Headers and footers apply from the first page; a header or footer
/// marker in the main text makes the next one apply from the page the marker is on.
pub fn print(doc: &Document, metrics: &dyn Metrics) -> Vec<PrintedPage> {
    let frame = PageFrame::of(&doc.paper);
    let mut column = Vec::new();
    let mut body = Vec::new();
    let mut y = 0.0;
    for (i, p) in doc.body.paragraphs.iter().enumerate() {
        for (k, line) in lay_out(p, metrics, &Frame::new(&p.format, doc.paper.width)).into_iter().enumerate()
        {
            column.push(ColumnLine {
                top: y,
                height: line.height,
                page_break: k == 0 && p.break_before != Break::None,
            });
            y += line.height;
            body.push((i, line));
        }
    }
    let pages = paginate(&column, &frame);
    // Which header and footer each page shows.
    let page_of = |line: usize| pages.iter().position(|p| p.lines.contains(&line)).unwrap_or(0);
    let (mut header_from, mut footer_from) = (vec![0], vec![0]);
    for (n, (i, line)) in body.iter().enumerate() {
        for c in doc.body.paragraphs[*i].text()[line.range.clone()].chars() {
            if c == special::HEADER {
                header_from.push(page_of(n));
            } else if c == special::FOOTER {
                footer_from.push(page_of(n));
            }
        }
    }
    let in_force = |from: &[usize], page: usize| from.iter().rposition(|&p| p <= page).unwrap_or(0);
    let height = doc.paper.height.as_points();
    pages
        .iter()
        .enumerate()
        .map(|(k, page)| {
            let mut lines = Vec::new();
            let header = in_force(&header_from, k);
            if let Some(story) = doc.headers.get(header) {
                band(
                    &mut lines,
                    Part::Header(header),
                    story,
                    0.0,
                    doc.paper.header.as_points(),
                    doc,
                    metrics,
                );
            }
            for n in page.lines.clone() {
                let (paragraph, line) = &body[n];
                lines.push(PrintedLine {
                    part: Part::Body,
                    paragraph: *paragraph,
                    range: line.range.clone(),
                    top: page.paper_y(column[n].top),
                    height: line.height,
                    baseline: line.baseline,
                });
            }
            let footer = in_force(&footer_from, k);
            if let Some(story) = doc.footers.get(footer) {
                let top = height - doc.paper.footer.as_points();
                band(
                    &mut lines,
                    Part::Footer(footer),
                    story,
                    top,
                    doc.paper.footer.as_points(),
                    doc,
                    metrics,
                );
            }
            PrintedPage { number: k + 1, lines }
        })
        .collect()
}

/// A header or footer laid out from `top`: the lines that start within its height (P6: a
/// sixth 16-point line in a 65-point header is left out, the fifth printed).
fn band(
    out: &mut Vec<PrintedLine>,
    part: Part,
    story: &Story,
    top: f64,
    height: f64,
    doc: &Document,
    metrics: &dyn Metrics,
) {
    let mut y = 0.0;
    for (i, p) in story.paragraphs.iter().enumerate() {
        for line in lay_out(p, metrics, &Frame::new(&p.format, doc.paper.width)) {
            if y < height {
                out.push(PrintedLine {
                    part,
                    paragraph: i,
                    range: line.range.clone(),
                    top: top + y,
                    height: line.height,
                    baseline: line.baseline,
                });
            }
            y += line.height;
        }
    }
}

/// A printed line's text: the page number field shows the page's number, and header and
/// footer markers show nothing (P6).
pub fn line_text(doc: &Document, page: &PrintedPage, line: &PrintedLine) -> String {
    let story = match line.part {
        Part::Header(i) => &doc.headers[i],
        Part::Body => &doc.body,
        Part::Footer(i) => &doc.footers[i],
    };
    story.paragraphs[line.paragraph].text()[line.range.clone()]
        .replace(special::PAGE_NUMBER, &page.number.to_string())
        .replace([special::HEADER, special::FOOTER], "")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// P6: every line WriteNow drew, page by page, against ours: the text and the baseline in
    /// the driver's coordinates (31 points below the paper's top).
    #[test]
    fn lab_bands_p6() {
        use crate::layout::{ScreenMetrics, tests::printed_lines};
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        let mut failures = Vec::new();
        let mut seen = 0;
        for name in ["hf", "hfpage", "hf6", "wnheader", "wnfooter", "wnpagenum"] {
            let Ok(ps) = std::fs::read(lab.join("docs/P6").join(format!("{name}.ps"))) else { continue };
            let doc = crate::wn::read(&std::fs::read(lab.join("sources/P6").join(name)).unwrap()).unwrap();
            let ps = crate::mac_roman::decode(&ps);
            let theirs: Vec<Vec<(f64, String)>> =
                printed_lines(&ps).into_iter().map(|p| p.into_iter().map(|l| (l.1, l.2)).collect()).collect();
            let ours: Vec<Vec<(f64, String)>> = print(&doc, &metrics)
                .iter()
                .map(|page| {
                    page.lines
                        .iter()
                        .map(|l| (l.top + l.baseline - 31.0, line_text(&doc, page, l).trim_end().to_owned()))
                        .filter(|l| !l.1.is_empty())
                        .collect()
                })
                .collect();
            if ours != theirs {
                failures.push(format!("{name}:\n  WriteNow {theirs:?}\n  ours     {ours:?}"));
            }
            seen += 1;
        }
        eprintln!("compared {seen} P6 printouts");
        assert!(failures.is_empty(), "{} differ:\n{}", failures.len(), failures.join("\n"));
    }
}
