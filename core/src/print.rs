//! Printed pages: the main text's pages (`paginate`) with each page's header, footer and
//! footnotes, as WriteNow prints them (spec/printing.md, P6, P7, P10).

use std::ops::Range;

use crate::document::{Break, Document, Story, special};
use crate::layout::{Frame, Line, Metrics, lay_out};
use crate::paginate::{ColumnLine, PageFrame, RULE_ABOVE_NOTES, paginate};
use crate::view::{self, Piece};

/// Which story a printed line belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// The header in force on the page: an index into the document's headers.
    Header(usize),
    Body,
    Footer(usize),
    /// A footnote: an index into the document's footnotes.
    Footnote(usize),
}

/// One line on a printed page.
#[derive(Clone, Debug, PartialEq)]
pub struct PrintedLine {
    pub part: Part,
    pub paragraph: usize,
    /// The line's bytes in its paragraph's text.
    pub range: Range<usize>,
    /// Each character edge's byte offset and its position from the paper's left edge.
    pub edges: Vec<(usize, f64)>,
    /// The line is its paragraph's last.
    pub last: bool,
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
    /// The footnote rule's top, in points from the paper's top: half a point thick, from the
    /// left margin for 117.5 points (P6, P7).
    pub rule: Option<f64>,
    pub lines: Vec<PrintedLine>,
}

/// The main text as one column for [`paginate`]: its lines, each with its paragraph and
/// layout, and the footnotes' line heights. The n-th footnote reference belongs to the n-th
/// footnote.
pub struct Column {
    pub lines: Vec<ColumnLine>,
    pub body: Vec<(usize, Line)>,
    pub notes: Vec<Vec<f64>>,
}

pub fn column(doc: &Document, metrics: &dyn Metrics) -> Column {
    let mut lines = Vec::new();
    let mut body = Vec::new();
    let mut y = 0.0;
    let mut note = 0;
    for (i, p) in doc.body.paragraphs.iter().enumerate() {
        for (k, line) in lay_out(p, metrics, &Frame::new(&p.format, doc.paper.width)).into_iter().enumerate()
        {
            let refs = p.text()[line.range.clone()].chars().filter(|&c| c == special::FOOTNOTE).count();
            let notes = note.min(doc.footnotes.len())..(note + refs).min(doc.footnotes.len());
            note += refs;
            lines.push(ColumnLine {
                top: y,
                height: line.height,
                page_break: k == 0 && p.break_before != Break::None,
                notes,
            });
            y += line.height;
            body.push((i, line));
        }
    }
    let notes = doc
        .footnotes
        .iter()
        .map(|story| story_lines(story, doc, metrics).map(|l| l.2.height).collect())
        .collect();
    Column { lines, body, notes }
}

/// A story's lines: each with its paragraph and whether it is the paragraph's last.
fn story_lines<'a>(
    story: &'a Story,
    doc: &'a Document,
    metrics: &'a dyn Metrics,
) -> impl Iterator<Item = (usize, bool, Line)> + 'a {
    story.paragraphs.iter().enumerate().flat_map(move |(i, p)| {
        let laid = lay_out(p, metrics, &Frame::new(&p.format, doc.paper.width));
        let count = laid.len();
        laid.into_iter().enumerate().map(move |(k, line)| (i, k + 1 == count, line))
    })
}

/// The pages of a document. Headers and footers apply from the first page; a header or footer
/// marker in the main text makes the next one apply from the page the marker is on.
pub fn print(doc: &Document, metrics: &dyn Metrics) -> Vec<PrintedPage> {
    let frame = PageFrame::of(&doc.paper);
    let Column { lines: column, body, notes } = column(doc, metrics);
    let pages = paginate(&column, &notes, &frame);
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
                    edges: line.edges.clone(),
                    last: body.get(n + 1).is_none_or(|next| next.0 != *paragraph),
                    top: page.paper_y(column[n].top),
                    height: line.height,
                    baseline: line.baseline,
                });
            }
            if let Some(mut y) = page.notes_top {
                for part in &page.notes {
                    let story = story_lines(&doc.footnotes[part.note], doc, metrics);
                    for (paragraph, last, line) in story.skip(part.lines.start).take(part.lines.len()) {
                        lines.push(PrintedLine {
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
                }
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
            PrintedPage { number: k + 1, rule: page.notes_top.map(|y| y - RULE_ABOVE_NOTES), lines }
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
    for (paragraph, last, line) in story_lines(story, doc, metrics) {
        if y < height {
            out.push(PrintedLine {
                part,
                paragraph,
                range: line.range.clone(),
                edges: line.edges.clone(),
                last,
                top: top + y,
                height: line.height,
                baseline: line.baseline,
            });
        }
        y += line.height;
    }
}

/// A printed line's pieces of text: the page number field shows the page's number, a
/// footnote reference and a footnote's number field the note's number, and header and footer
/// markers nothing (P6, P7). Pieces keep the positions the layout gave the field characters.
pub fn pieces(doc: &Document, page: &PrintedPage, line: &PrintedLine) -> Vec<Piece> {
    let story = match line.part {
        Part::Header(i) => &doc.headers[i],
        Part::Body => &doc.body,
        Part::Footer(i) => &doc.footers[i],
        Part::Footnote(i) => &doc.footnotes[i],
    };
    let paragraph = &story.paragraphs[line.paragraph];
    let mut note = match line.part {
        Part::Body => {
            let before = doc.body.paragraphs[..line.paragraph]
                .iter()
                .map(|p| p.text())
                .chain([&paragraph.text()[..line.range.start]]);
            before.map(|t| t.chars().filter(|&c| c == special::FOOTNOTE).count()).sum::<usize>()
        }
        _ => 0,
    };
    let laid = Line {
        range: line.range.clone(),
        edges: line.edges.clone(),
        top: 0.0,
        height: line.height,
        baseline: line.baseline,
    };
    view::pieces(paragraph, &laid, line.last, |c| match c {
        special::PAGE_NUMBER => Some(page.number.to_string()),
        special::FOOTNOTE => {
            note += 1;
            Some(note.to_string())
        }
        special::FOOTNOTE_NUMBER => match line.part {
            Part::Footnote(n) => Some((n + 1).to_string()),
            _ => Some(String::new()),
        },
        special::HEADER | special::FOOTER => Some(String::new()),
        _ => None,
    })
}

/// A printed line's text, as [`pieces`] shows it.
pub fn line_text(doc: &Document, page: &PrintedPage, line: &PrintedLine) -> String {
    pieces(doc, page, line).into_iter().map(|p| p.text).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let printouts =
            ["hf", "hfpage", "hf6", "wnheader", "wnfooter", "wnpagenum", "wnfootnote", "wntwonotes"]
                .map(|n| ("P6", n))
                .into_iter()
                .chain(
                    ["note10", "notes3", "notes2", "longnote", "note39", "note38", "wnsuper"]
                        .map(|n| ("P7", n)),
                )
                .chain(["bignote", "latebig", "hugenote", "every", "twobig"].map(|n| ("P10", n)));
        for (experiment, name) in printouts {
            let Ok(ps) = std::fs::read(lab.join("docs").join(experiment).join(format!("{name}.ps"))) else {
                continue;
            };
            let source = lab.join("sources").join(experiment).join(name);
            let doc = crate::wn::read(&std::fs::read(source).unwrap()).unwrap();
            let ps = crate::mac_roman::decode(&ps);
            let printed = printed_lines(&ps);
            let theirs: Vec<Vec<(f64, String)>> =
                printed.iter().map(|p| p.iter().map(|l| (l.1, l.2.clone())).collect()).collect();
            // Where each line starts, in the driver's coordinates (30 points left of the paper's).
            let their_x: Vec<Vec<f64>> = printed.iter().map(|p| p.iter().map(|l| l.0).collect()).collect();
            let our_x: Vec<Vec<f64>> = print(&doc, &metrics)
                .iter()
                .map(|page| {
                    page.lines
                        .iter()
                        .filter_map(|l| {
                            let pieces = pieces(&doc, page, l);
                            if pieces
                                .iter()
                                .map(|p| p.text.as_str())
                                .collect::<String>()
                                .trim_end()
                                .is_empty()
                            {
                                return None;
                            }
                            Some(pieces.iter().find(|p| !p.text.is_empty())?.x - 30.0)
                        })
                        .collect()
                })
                .collect();
            if our_x != their_x {
                failures.push(format!("{name} x:\n  WriteNow {their_x:?}\n  ours     {our_x:?}"));
            }
            let ours: Vec<Vec<(f64, String)>> = print(&doc, &metrics)
                .iter()
                .map(|page| {
                    page.lines
                        .iter()
                        .map(|l| {
                            // The driver moves to a raised first character's baseline.
                            let raised = |story: &Story| {
                                let f = story.paragraphs[l.paragraph].format_at(l.range.start);
                                if f.vertical == crate::format::VerticalPosition::Superscript {
                                    4.0
                                } else {
                                    0.0
                                }
                            };
                            let lift = match l.part {
                                Part::Footnote(n) => raised(&doc.footnotes[n]),
                                Part::Body => raised(&doc.body),
                                _ => 0.0,
                            };
                            (l.top + l.baseline - 31.0 - lift, line_text(&doc, page, l).trim_end().to_owned())
                        })
                        .filter(|l| !l.1.is_empty())
                        .collect()
                })
                .collect();
            if ours != theirs {
                failures.push(format!("{name}:\n  WriteNow {theirs:?}\n  ours     {ours:?}"));
            }
            // The footnote rule: "42 y+.5 -.5 .5 159.5 y .5 42 y @a" draws it from y.
            let rules: Vec<Option<f64>> = ps
                .split("%%Page:")
                .skip(1)
                .map(|page| {
                    let line = page.split(['\r', '\n']).find(|l| l.ends_with(" @a"))?;
                    line.split(' ').nth(5)?.parse().ok()
                })
                .collect();
            let our_rules: Vec<Option<f64>> =
                print(&doc, &metrics).iter().map(|p| p.rule.map(|y| y - 31.0)).collect();
            if rules != our_rules {
                failures.push(format!("{name} rules:\n  WriteNow {rules:?}\n  ours     {our_rules:?}"));
            }
            seen += 1;
        }
        eprintln!("compared {seen} P6, P7 and P10 printouts");
        assert!(failures.is_empty(), "{} differ:\n{}", failures.len(), failures.join("\n"));
    }
}
