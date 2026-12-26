//! Tables as Word has them: rows of cells on a grid of columns.

use std::collections::BTreeSet;
use std::fmt::Write;

use super::Writer;
use crate::document::{Cell, Table};
use crate::format::{Alignment, Rgb};
use crate::style;
use crate::table::{INSET, line};
use crate::units::Twips;

/// From the line that a cell shares with the next one to its text: at the top and the left the line belongs to the
/// cell, at the bottom and the right it does not.
const NEAR: i32 = INSET as i32 * 20;
const FAR: i32 = NEAR - 20;
/// How much higher a row is than the text in it, with the line above it.
pub(crate) const BESIDE_TEXT: i32 = NEAR + FAR;

impl Writer<'_> {
    /// Writes a table, a row for each height at which a cell starts. A cell that is higher than its row goes on in
    /// the next one. `new_page`: it starts a page, as its first paragraph has to say.
    pub(super) fn table(&mut self, table: &Table, mut new_page: bool) {
        let twips = |points: i16| i32::from(points) * 20;
        let tops: Vec<i16> =
            table.cells.iter().map(|c| c.rect.top).collect::<BTreeSet<i16>>().into_iter().collect();
        // Next cells share the line between them, so a cell ends where the next one starts.
        let rows: Vec<Vec<&Cell>> = tops
            .iter()
            .map(|&top| {
                let crosses = |c: &&Cell| c.rect.top == top || c.rect.top < top && c.rect.bottom - 1 > top;
                let mut row: Vec<&Cell> = table.cells.iter().filter(crosses).collect();
                row.sort_by_key(|c| c.rect.left);
                row
            })
            .collect();
        let start = |row: &[&Cell]| row.first().map_or(0, |c| c.rect.left);
        let edges: BTreeSet<i16> =
            rows.iter().flat_map(|row| row.iter().map(|c| c.rect.right - 1).chain([start(row)])).collect();
        let edges: Vec<i16> = edges.into_iter().collect();
        let [Some(&first), Some(&last)] = [edges.first(), edges.last()] else { return };
        let place = |at: i16| edges.binary_search(&at).unwrap_or(0);

        // In Word a line above a cell has room of its own.
        let above = table.cells.iter().map(|c| border(c.format.borders[0][0]));
        let above =
            above.flatten().map(|(kind, width)| i32::from(width / 8) * if kind == "double" { 3 } else { 1 });
        let near = NEAR - 20 * above.max().unwrap_or(0);

        let left = table.left(self.doc.paper.column_width().as_points());
        let left = Twips((left * 20.0).round() as i32) - self.origin.left + Twips(twips(first));
        let wide = twips(last) - twips(first);
        let out = &mut self.part.text;
        write!(out, "<w:tbl><w:tblPr><w:tblW w:w=\"{wide}\" w:type=\"dxa\"/>").unwrap();
        // Word puts one between the margins of the page. A ruler can have others.
        let room = self.doc.paper.column_width().0 - self.origin.left.0 - self.origin.right.0 - wide;
        let aligned = match table.ruler.alignment {
            Alignment::Center => Some(("center", room / 2)),
            Alignment::Right => Some(("right", room)),
            _ => None,
        };
        if let Some((word, _)) = aligned.filter(|(_, at)| (at - left.0).abs() <= 20) {
            write!(out, "<w:jc w:val=\"{word}\"/>").unwrap();
        }
        write!(
            out,
            "<w:tblInd w:w=\"{}\" w:type=\"dxa\"/><w:tblLayout w:type=\"fixed\"/><w:tblCellMar>\
             <w:top w:w=\"{near}\" w:type=\"dxa\"/><w:left w:w=\"{NEAR}\" w:type=\"dxa\"/>\
             <w:bottom w:w=\"{FAR}\" w:type=\"dxa\"/><w:right w:w=\"{FAR}\" w:type=\"dxa\"/></w:tblCellMar>\
             </w:tblPr><w:tblGrid>",
            left.0
        )
        .unwrap();
        for pair in edges.windows(2) {
            write!(out, "<w:gridCol w:w=\"{}\"/>", twips(pair[1]) - twips(pair[0])).unwrap();
        }
        out.push_str("</w:tblGrid>");

        for (r, row) in rows.iter().enumerate() {
            let (top, below) = (tops[r], tops.get(r + 1).copied());
            let height = twips(below.unwrap_or(table.rect.bottom - 1)) - twips(top);
            let mut at = place(start(row));
            self.part.text.push_str("<w:tr><w:trPr>");
            if at > 0 {
                let before = twips(edges[at]) - twips(first);
                write!(
                    self.part.text,
                    "<w:gridBefore w:val=\"{at}\"/><w:wBefore w:w=\"{before}\" w:type=\"dxa\"/>"
                )
                .unwrap();
            }
            // Word's least height of a row is that of the text in it. A row that is lower than any text has a part of
            // joined cells only.
            let (height, rule) = match height - BESIDE_TEXT {
                ..0 => (height.max(0), "exact"),
                height => (height.min(super::FARTHEST), "atLeast"),
            };
            write!(
                self.part.text,
                "<w:cantSplit/><w:trHeight w:val=\"{height}\" w:hRule=\"{rule}\"/></w:trPr>"
            )
            .unwrap();
            for cell in row {
                let end = place(cell.rect.right - 1).max(at + 1).min(edges.len().max(at + 2) - 1);
                let edge = |k: usize| twips(edges[k.min(edges.len() - 1)]);
                let out = &mut self.part.text;
                write!(out, "<w:tc><w:tcPr><w:tcW w:w=\"{}\" w:type=\"dxa\"/>", edge(end) - edge(at))
                    .unwrap();
                if end - at > 1 {
                    write!(out, "<w:gridSpan w:val=\"{}\"/>", end - at).unwrap();
                }
                at = end;
                let goes_on = cell.rect.top < top;
                if goes_on {
                    out.push_str("<w:vMerge/>");
                } else if below.is_some_and(|below| cell.rect.bottom - 1 > below) {
                    out.push_str("<w:vMerge w:val=\"restart\"/>");
                }
                let [top, right, bottom, left] = cell.format.borders.map(|b| border(b[0]));
                if [top, right, bottom, left] != [None; 4] {
                    out.push_str("<w:tcBorders>");
                    for (side, line) in [("top", top), ("left", left), ("bottom", bottom), ("right", right)] {
                        if let Some((kind, width)) = line {
                            write!(
                                out,
                                "<w:{side} w:val=\"{kind}\" w:sz=\"{width}\" w:space=\"0\" w:color=\"auto\"/>"
                            )
                            .unwrap();
                        }
                    }
                    out.push_str("</w:tcBorders>");
                }
                let fill = cell.format.fill;
                if fill != Rgb::WHITE {
                    let [red, green, blue] = [fill.red, fill.green, fill.blue].map(|c| c >> 8);
                    write!(
                        out,
                        "<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"{red:02X}{green:02X}{blue:02X}\"/>"
                    )
                    .unwrap();
                }
                out.push_str("</w:tcPr>");
                if goes_on {
                    out.push_str("<w:p/>");
                } else {
                    let width = crate::table::text_width(cell);
                    for p in &cell.story.paragraphs {
                        let keeps = [false, false, std::mem::take(&mut new_page)];
                        self.paragraph(p, p.format.room, style::TABLE, Some(width), keeps, "");
                    }
                }
                self.part.text.push_str("</w:tc>");
            }
            self.part.text.push_str("</w:tr>");
        }
        self.part.text.push_str("</w:tbl>");
    }
}

/// A cell's line of the Borders dialog's styles, also as a line inside the table keeps them, and how wide it is in
/// eighths of a point.
fn border(style: u8) -> Option<(&'static str, u8)> {
    Some(match style & 0x7f {
        line::NONE => return None,
        _ if line::is_hairline(style) => ("single", 2),
        line::THICK => ("single", 16),
        // Half of one is what each cell has of a double line between them.
        line::DOUBLE | 0x02 => ("double", 8),
        _ if line::is_dotted(style) => ("dotted", 8),
        _ => ("single", 8),
    })
}
