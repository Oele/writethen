//! Tables as Word has them: rows of cells on a grid of columns.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::sync::Arc;

use super::Writer;
use crate::document::{Cell, Paragraph, Table};
use crate::format::{Alignment, Rgb, Room};
use crate::of_word::table::{OfCell, OfLine, OfPlace};
use crate::style;
use crate::table::{INSET, line};

/// From the line that a cell shares with the next one to its text: at the top and the left the line belongs to the
/// cell, at the bottom and the right it does not.
const NEAR: i32 = INSET as i32 * 20;
const FAR: i32 = NEAR - 20;
/// How much higher a row is than the text in it, with the line above it.
pub(crate) const BESIDE_TEXT: i32 = NEAR + FAR;
/// The room at the right, the bottom and the left of the text in the cells of a table of WriteThen's own.
pub(crate) const OWN_ROOM: [i32; 3] = [FAR, FAR, NEAR];

/// How far a side of a cell is moved, in twips, so that all others can be where the file had them.
const NEARLY: i32 = 40;

/// A row as Word has it: where it is, and all cells that are in it.
struct Row<'a> {
    /// Which part of the table it is in.
    part: usize,
    top: i16,
    /// Where the next one of its part starts, if there is one, and where it ends.
    below: Option<i16>,
    end: i16,
    cells: Vec<&'a Cell>,
}

fn rows(part: usize, table: &Table) -> Vec<Row<'_>> {
    let tops: Vec<i16> =
        table.cells.iter().map(|c| c.rect.top).collect::<BTreeSet<i16>>().into_iter().collect();
    // Next cells share the line between them, so a cell ends where the next one starts.
    let row = |(r, &top): (usize, &i16)| {
        let crosses = |c: &&Cell| c.rect.top == top || c.rect.top < top && c.rect.bottom - 1 > top;
        let mut cells: Vec<&Cell> = table.cells.iter().filter(crosses).collect();
        cells.sort_by_key(|c| c.rect.left);
        let below = tops.get(r + 1).copied();
        Row { part, top, below, end: below.unwrap_or(table.rect.bottom - 1), cells }
    };
    tops.iter().enumerate().map(row).collect()
}

/// Whether a cell at the end of one part of a table goes on in one at the start of the next, with nothing in it there.
fn goes_on((cell, part): (&Cell, &Table), rest: &Cell) -> bool {
    let is_rest = rest.rect.top == 0 && rest.of_word.as_ref().is_some_and(|of| of.goes_on);
    let sides = |c: &Cell| (c.rect.left, c.rect.right);
    is_rest
        && cell.rect.bottom == part.rect.bottom
        && sides(cell) == sides(rest)
        && rest.story.paragraphs.iter().all(|p| p.text().is_empty() && p.table_before.is_none())
}

impl Writer<'_> {
    /// Writes a table, a row for each height at which a cell starts. A cell that is higher than its row goes on in
    /// the next one. `parts` are more than one if the table is longer than a page and came from Word. `new_page`: it
    /// starts a page, as its first paragraph has to say.
    pub(super) fn table(&mut self, parts: &[&Table], mut new_page: bool) {
        let Some(&table) = parts.first() else { return };
        let of_word = table.cells.iter().find_map(|c| Some(Arc::clone(&c.of_word.as_ref()?.table)));
        let rows: Vec<Row> = parts.iter().enumerate().flat_map(|(k, table)| rows(k, table)).collect();
        let start = |row: &Row| row.cells.first().map_or(0, |c| c.rect.left);
        let edges: BTreeSet<i16> = rows
            .iter()
            .flat_map(|row| row.cells.iter().map(|c| c.rect.right - 1).chain([start(row)]))
            .collect();
        let edges: Vec<i16> = edges.into_iter().collect();
        let [Some(&first), Some(&last)] = [edges.first(), edges.last()] else { return };
        let place = |at: i16| edges.binary_search(&at).unwrap_or(0);
        // As wide as the file had it, if nobody has moved a side of a cell.
        let mut of_file: BTreeMap<i16, i32> = BTreeMap::new();
        for cell in rows.iter().flat_map(|row| &row.cells) {
            let here = [cell.rect.left, cell.rect.right];
            if let Some(OfCell { place, .. }) =
                cell.of_word.as_deref().filter(|of| of.place.sides_here == here)
            {
                of_file.insert(here[0], place.sides[0]);
                of_file.insert(here[1] - 1, place.sides[1]);
            }
        }
        // Sides of two rows that are nearly at one place in the file can stand here the other way round, as the cells of
        // one of them were too narrow. Such a one goes just past the other.
        let mut rises = true;
        let mut least = i32::MIN;
        for side in of_file.values_mut() {
            rises &= least <= *side + NEARLY;
            *side = (*side).max(least);
            least = *side + 1;
        }
        let is_as_wide = rises && edges.iter().all(|at| of_file.contains_key(at));
        let twips = |at: i16| if is_as_wide { of_file[&at] } else { i32::from(at) * 20 };
        let stands = table.cells.iter().find_map(|cell| cell.of_word.as_deref());
        let stands = stands.filter(|of| of.place.ruler_here == OfPlace::of(&table.ruler));

        // In Word a line above a cell has room of its own.
        let above = table.cells.iter().map(|c| border(c.format.borders[0][0]));
        let above =
            above.flatten().map(|(kind, width)| i32::from(width / 8) * if kind == "double" { 3 } else { 1 });
        let near = NEAR - 20 * above.max().unwrap_or(0);
        let beside_text = of_word.as_ref().map_or([near, FAR, FAR, NEAR], |of| of.room);

        // The page can have other margins in the file by now, if most of the text has.
        let margins = self.doc.word.as_ref().and_then(|word| word.margins).map(|(of_page, _)| of_page);
        let margins = margins.unwrap_or(self.of_page);
        let at = |of: &OfCell| margins[0] + of.place.indent;
        let is_aligned = matches!(table.ruler.alignment, Alignment::Center | Alignment::Right);
        let here = table.ruler.left_margin.0;
        let column = self.doc.paper.column_width();
        let placed = stands.filter(|_| margins == self.of_page || !is_aligned);

        let by_ruler = (table.left(column.as_points()) * 20.0).round() as i32;
        let [by_ruler, left] =
            [by_ruler, placed.map_or(by_ruler, at)].map(|at| at - self.of_page[0] + twips(first));
        let wide = twips(last) - twips(first);
        let out = &mut self.part.text;
        // Only where Word's own table is another one here: how wide that is, and where. One that somebody has put
        // there is to be read as it is.
        let as_in_file = |is: bool, here: i32| if is { format!(" o:word=\"{here}\"") } else { String::new() };
        let floats = stands.map_or("", |of| &of.table.floats);
        let is_other = |at: &i16| (twips(*at) + 10).div_euclid(20) != i32::from(*at);
        let is_like_own = of_word.as_ref().is_some_and(|of| of.room[1..] == OWN_ROOM);
        let mark = as_in_file(is_as_wide && (is_like_own || edges.iter().any(is_other)), i32::from(last) + 1);
        write!(out, "<w:tbl><w:tblPr>{floats}<w:tblW w:w=\"{wide}\" w:type=\"dxa\"{mark}/>").unwrap();
        // Word puts one between the margins of the page. A ruler can have others, as that of a table that stands out from
        // its column at the left. It is as wide as it is here for that: one that is too wide in Word may not be.
        let between = self.doc.paper.column_width().0 - self.origin.left.0 - self.origin.right.0;
        let room = between - (i32::from(last - first) + 1) * 20;
        let aligned = match table.ruler.alignment {
            Alignment::Center => Some(("center", room / 2)),
            Alignment::Right => Some(("right", room)),
            _ => None,
        };
        let by_word = aligned.filter(|(_, at)| (at - by_ruler).abs() <= 20);
        if let Some((word, _)) = by_word {
            write!(out, "<w:jc w:val=\"{word}\"/>").unwrap();
        }
        // Where it stands says all of one that Word does not align and the ruler does.
        let is_other = |of: &OfCell| by_word.is_some() || !is_aligned && at(of) != here;
        let mark = as_in_file(placed.is_some_and(is_other), here);
        let is_old = self.doc.word.as_ref().is_some_and(|word| word.settings.has_old_tables());
        let of_text = left + if is_old { beside_text[3] } else { 0 };
        write!(out, "<w:tblInd w:w=\"{of_text}\" w:type=\"dxa\"{mark}/>").unwrap();
        if !of_word.as_ref().is_some_and(|of| of.grows) {
            out.push_str("<w:tblLayout w:type=\"fixed\"/>");
        }
        let [top, right, bottom, left] = beside_text;
        write!(
            out,
            "<w:tblCellMar><w:top w:w=\"{top}\" w:type=\"dxa\"/><w:left w:w=\"{left}\" w:type=\"dxa\"/>\
             <w:bottom w:w=\"{bottom}\" w:type=\"dxa\"/><w:right w:w=\"{right}\" w:type=\"dxa\"/></w:tblCellMar>\
             {}</w:tblPr><w:tblGrid>",
            of_word.as_ref().map_or("", |of| &of.about)
        )
        .unwrap();
        for pair in edges.windows(2) {
            write!(out, "<w:gridCol w:w=\"{}\"/>", twips(pair[1]) - twips(pair[0])).unwrap();
        }
        out.push_str("</w:tblGrid>");

        // What the cells of each part need, once that is asked.
        let mut needs: Vec<Option<Vec<i32>>> = vec![None; parts.len()];
        for row in &rows {
            let Row { part, top, below, end, ref cells } = *row;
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
            let of_row = cells.iter().filter(|c| c.rect.top == top).find_map(|c| c.of_word.as_deref());
            let height = i32::from(end) - i32::from(top);
            // Word's least height of a row is that of the text in it. A row that is lower than any text has a part of
            // joined cells only.
            let height = match (&of_word, of_row) {
                (None, _) => Some(match height * 20 - BESIDE_TEXT {
                    ..0 => (height.max(0) * 20, "exact"),
                    height => (height.min(super::FARTHEST), "atLeast"),
                }),
                (Some(_), Some(of)) if of.height_here == height => {
                    of.row.height.map(|(height, exact)| (height, if exact { "exact" } else { "atLeast" }))
                }
                // It is only as high as its text, or somebody wanted it so.
                (Some(of), _) => {
                    let table = parts[part];
                    let needs = needs[part].get_or_insert_with(|| crate::table::needs(table, self.metrics));
                    // A cell that goes on in the next row needs nothing in this one.
                    let is_in_it =
                        |c: &Cell| c.rect.top == top && below.is_none_or(|below| c.rect.bottom - 1 <= below);
                    let of_text = table.cells.iter().zip(needs).filter(|(c, _)| is_in_it(c));
                    let need = of_text.map(|(_, need)| *need).max().unwrap_or(0);
                    let beside = of.room[0] + of.room[2];
                    (height > need).then(|| ((height * 20 - beside).clamp(0, super::FARTHEST), "atLeast"))
                }
            };
            let out = &mut self.part.text;
            if of_row.is_none_or(|of| of.row.whole) {
                out.push_str("<w:cantSplit/>");
            }
            if let Some((height, rule)) = height {
                write!(out, "<w:trHeight w:val=\"{height}\" w:hRule=\"{rule}\"/>").unwrap();
            }
            if of_row.is_some_and(|of| of.row.heads) {
                out.push_str("<w:tblHeader/>");
            }
            out.push_str("</w:trPr>");
            for &cell in cells {
                let end = place(cell.rect.right - 1).max(at + 1).min(edges.len().max(at + 2) - 1);
                let edge = |k: usize| twips(edges[k.min(edges.len() - 1)]);
                let out = &mut self.part.text;
                write!(out, "<w:tc><w:tcPr><w:tcW w:w=\"{}\" w:type=\"dxa\"/>", edge(end) - edge(at))
                    .unwrap();
                if end - at > 1 {
                    write!(out, "<w:gridSpan w:val=\"{}\"/>", end - at).unwrap();
                }
                at = end;
                let before = part.checked_sub(1).map(|before| parts[before]);
                let is_rest =
                    before.is_some_and(|before| before.cells.iter().any(|c| goes_on((c, before), cell)));
                let is_within = cell.rect.top < top || is_rest;
                let next = parts.get(part + 1).filter(|_| below.is_none());
                if is_within {
                    out.push_str("<w:vMerge/>");
                } else if below.is_some_and(|below| cell.rect.bottom - 1 > below)
                    || next.is_some_and(|next| next.cells.iter().any(|c| goes_on((cell, parts[part]), c)))
                {
                    out.push_str("<w:vMerge w:val=\"restart\"/>");
                }
                let of_cell = cell.of_word.as_deref();
                let mut lines = String::new();
                for (name, side) in [("top", 0), ("left", 3), ("bottom", 2), ("right", 1)] {
                    let here = cell.format.borders[side];
                    let of_word = of_cell.filter(|of| of.lines_here[side] == here).map(|of| of.lines[side]);
                    let line = match of_word {
                        Some(line) => line.filter(|line| !matches!(line.kind, "nil" | "none")),
                        None => border(here[0]).map(|(kind, width)| OfLine {
                            kind,
                            width: width.into(),
                            color: None,
                        }),
                    };
                    let Some(OfLine { kind, width, color }) = line else { continue };
                    write!(lines, "<w:{name} w:val=\"{kind}\" w:sz=\"{width}\" w:space=\"0\" w:color=\"")
                        .unwrap();
                    match color {
                        Some([red, green, blue]) => {
                            write!(lines, "{red:02X}{green:02X}{blue:02X}\"/>").unwrap()
                        }
                        None => lines.push_str("auto\"/>"),
                    }
                }
                if !lines.is_empty() {
                    write!(out, "<w:tcBorders>{lines}</w:tcBorders>").unwrap();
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
                out.extend(of_cell.map(|of| of.more.as_str()));
                out.push_str("</w:tcPr>");
                let place = (crate::table::text_width(cell), self.origin.in_cell(self.doc, cell));
                let last = cell.story.paragraphs.last().filter(|_| of_cell.is_some());
                if let Some(last) = last.filter(|_| is_within) {
                    // What goes on from the row above shows nothing, and needs no more room than the cell's text.
                    let mut line =
                        Paragraph::new("", last.format_at(last.text().len()).clone(), last.format.clone());
                    line.format.tabs = Vec::new();
                    let (keeps, room) = (super::keeps(&line, false, false, false), line.format.room);
                    self.paragraph(&[line], room, style::TABLE, Some(place), keeps, "");
                } else if is_within {
                    out.push_str("<w:p/>");
                } else {
                    let mut left = &cell.story.paragraphs[..];
                    while let Some(p) = left.first() {
                        let lines = self.lines(left, style::TABLE, Some(place), |_| false);
                        left = &left[lines.len()..];
                        let keeps = super::keeps(p, false, std::mem::take(&mut new_page), false);
                        let room = Room { below: lines[lines.len() - 1].format.room.below, ..p.format.room };
                        self.paragraph(lines, room, style::TABLE, Some(place), keeps, "");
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
