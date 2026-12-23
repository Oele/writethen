//! Tables (Format ▸ Insert Table; spec/file-format.md, experiments T1 and T1c): new tables in
//! the dialog's eight formats, where each cell's text goes, and how high the rows are.

use crate::document::{Cell, CellFormat, CellRect, Paragraph, Story, Table};
use crate::format::Rgb;
use crate::layout::Metrics;
use crate::navigate::Layout;
use crate::units::Twips;

/// From a cell's edge to the box its text is laid out in: the cell's line and two points. In
/// a 2 by 2 table on screen the first cell's text starts 7 pixels right of the cell's left
/// edge, Table Style's 4-point margin included, and its line 3 pixels below the top; a row is
/// 6 points higher than its text (T1).
pub const INSET: f64 = 3.0;

/// The columns of a new table: each ⌈width/n⌉ points, so that the n columns, sharing their
/// lines, take n·⌈width/n⌉ − (n − 1) points at most `width` (T1c: 2 to 8 columns in a
/// 468-point column).
pub fn column_width(width: i32, columns: usize) -> i32 {
    let n = columns.max(1) as i32;
    (width + n - 1) / n
}

/// The dialog's formats, 1 to 8 (T1, T1c): which lines a cell has and whether it is black.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Format(pub u8);

impl Format {
    /// Formats 5 to 8 make the first row one cell as wide as the table.
    fn merged_heading(self) -> bool {
        self.0 >= 5
    }
}

/// A new table, as Insert Table makes one: `columns` by `rows` cells in a column `width`
/// points wide, each holding one empty paragraph like `empty`, every row as high as that
/// paragraph's line and 2·[`INSET`]. The cells are left as WriteNow saves them once a click
/// elsewhere took the selection away (state 1, T1c).
pub fn new_table(
    columns: usize,
    rows: usize,
    format: Format,
    width: i32,
    empty: &Paragraph,
    metrics: &dyn Metrics,
) -> Table {
    let (columns, rows) = (columns.max(1), rows.max(1));
    let w = column_width(width, columns);
    let story = Story { paragraphs: vec![empty.clone()] };
    let line = Layout::new(&story, metrics, Twips::points(w) - Twips::points(2 * INSET as i32)).height();
    let h = (line + 2.0 * INSET).round() as i32;
    let mut cells = Vec::new();
    for r in 0..rows {
        let top = r as i32 * (h - 1);
        let rect = |c0: usize, c1: usize| CellRect {
            top: top as i16,
            left: (c0 as i32 * (w - 1)) as i16,
            bottom: (top + h) as i16,
            right: (c1 as i32 * (w - 1) + 1) as i16,
        };
        if r == 0 && format.merged_heading() {
            let fill = if matches!(format.0, 6 | 8) { Rgb::BLACK } else { Rgb::WHITE };
            let format = CellFormat { state: 1, fill, ..CellFormat::default() };
            cells.push(Cell { kind: 2, format, rect: rect(0, columns), story: story.clone() });
            continue;
        }
        for c in 0..columns {
            let mut f = CellFormat { state: 1, ..CellFormat::default() };
            let line = |on: bool| if on { [1, 0] } else { [0, 0] };
            // Top, right, bottom, left.
            match format.0 {
                2 => (f.borders[1], f.borders[3]) = (line(c + 1 == columns), line(c == 0)),
                3 => (f.borders[0], f.borders[2]) = (line(r == 0), line(r + 1 == rows)),
                4 => f.borders = [[0, 0]; 4],
                _ => {}
            }
            // Formats 7 and 8 leave the first column empty below the heading, but in a table
            // of two columns, where 7 keeps it white and 8 makes it black (T1c g7, g8; T2
            // f7big, f8big: 3 by 3).
            if matches!(format.0, 7 | 8) && c == 0 {
                if columns > 2 {
                    continue;
                }
                if format.0 == 8 {
                    f.fill = Rgb::BLACK;
                }
            }
            cells.push(Cell { kind: 2, format: f, rect: rect(c, c + 1), story: story.clone() });
        }
    }
    let right = cells.iter().map(|c| c.rect.right).max().unwrap_or(0);
    let bottom = cells.iter().map(|c| c.rect.bottom).max().unwrap_or(0);
    Table {
        format: CellFormat { state: 0, borders: [[0, 0]; 4], ..CellFormat::default() },
        rect: CellRect { top: 0, left: 0, bottom, right },
        cells,
    }
}

/// A cell's text laid out in its box: positions from the box's top left corner, which lies
/// [`INSET`] inside the cell.
pub fn cell_layout(cell: &Cell, metrics: &dyn Metrics) -> Layout {
    let width = f64::from(cell.rect.right - cell.rect.left) - 2.0 * INSET;
    Layout::new(&cell.story, metrics, Twips((width * f64::from(Twips::PER_POINT)) as i32))
}

/// Sets the rows' heights from the cells' text: a row is as high as its tallest cell's text
/// and 2·[`INSET`] (T1 cellret: 38 points for two 16-point lines), and the rows below move
/// with it, each sharing its top line with the bottom line of the row above. A cell over
/// several rows grows the last of them if its text needs more.
pub fn refit(table: &mut Table, metrics: &dyn Metrics) {
    // What the table record's rectangle has beyond the cells (after rows were added, T3c)
    // stays. Records of the table's kind inside the table are left as they are.
    let extra = (table.rect.bottom - cells_bottom(table)).max(0);
    let rows: Vec<usize> = (0..table.cells.len()).filter(|&i| table.cells[i].kind == 2).collect();
    let mut tops: Vec<i16> = rows.iter().map(|&i| table.cells[i].rect.top).collect();
    tops.sort_unstable();
    tops.dedup();
    let row_of = |y: i16| tops.iter().position(|&t| t >= y).unwrap_or(tops.len());
    // Each cell's first row and the row after its last.
    let spans: Vec<(usize, usize)> = rows
        .iter()
        .map(|&i| table.cells[i].rect)
        .map(|r| (row_of(r.top), row_of(r.bottom - 1).max(row_of(r.top) + 1)))
        .collect();
    let needs: Vec<i32> = rows
        .iter()
        .map(|&i| (cell_layout(&table.cells[i], metrics).height() + 2.0 * INSET).round() as i32)
        .collect();
    // Room between a row's cells and the next row stays (T3f twice: rows added a second time
    // to a whole table went below its record's rectangle, past white space).
    let mut gaps = vec![0; tops.len()];
    for k in 0..tops.len().saturating_sub(1) {
        let ending = rows.iter().zip(&spans).filter(|&(_, &(_, b))| b == k + 1);
        if let Some(bottom) = ending.map(|(&i, _)| table.cells[i].rect.bottom).max() {
            gaps[k] = i32::from(tops[k + 1] - (bottom - 1)).max(0);
        }
    }
    let mut heights = vec![0; tops.len()];
    for (&(a, b), &need) in spans.iter().zip(&needs) {
        if b == a + 1 {
            heights[a] = heights[a].max(need);
        }
    }
    for (&(a, b), &need) in spans.iter().zip(&needs) {
        if b > a + 1 {
            let have: i32 =
                heights[a..b].iter().sum::<i32>() - (b - a - 1) as i32 + gaps[a..b - 1].iter().sum::<i32>();
            if have < need {
                heights[b - 1] += need - have;
            }
        }
    }
    let mut new_tops = Vec::with_capacity(tops.len() + 1);
    let mut y = 0;
    for (h, gap) in heights.iter().zip(&gaps) {
        new_tops.push(y);
        y += h - 1 + gap;
    }
    new_tops.push(y);
    for (&i, &(a, b)) in rows.iter().zip(&spans) {
        let cell = &mut table.cells[i];
        cell.rect.top = new_tops[a] as i16;
        cell.rect.bottom = (new_tops[b] + 1 - gaps[b - 1]) as i16;
    }
    table.rect.bottom = cells_bottom(table) + extra;
}

/// The cells' state bytes as WriteNow saves them (T1 to T3c): 5 for every cell right after
/// Insert Table, all chosen; 1 for each of them once a click outside the table ends that; 1
/// for the cell the insertion point went to by typing, Tab or a click, 0 for the others.
pub mod state {
    pub const INSERTED: u8 = 5;
    pub const CHOSEN: u8 = 1;
}

/// Makes the cells in `chosen` the chosen ones (state 1), the others not (0).
pub fn choose(table: &mut Table, chosen: std::ops::Range<usize>) {
    for (i, cell) in table.cells.iter_mut().enumerate() {
        if cell.kind == 2 {
            cell.format.state = if chosen.contains(&i) { state::CHOSEN } else { 0 };
        }
    }
}

/// The Borders dialog's line styles, as a cell's record keeps them in the first of an edge's
/// two bytes (T4b). The low bits are the lines drawn, from the cell's edge inward: 1 on the
/// edge, 2 a pixel further in, 4 two pixels in.
pub mod line {
    pub const NONE: u8 = 0;
    pub const HAIRLINE: u8 = 0xe1;
    pub const SINGLE: u8 = 0x01;
    pub const THICK: u8 = 0x03;
    pub const DOUBLE: u8 = 0x05;
    pub const DOTTED: u8 = 0x11;

    /// The dialog's pop-up, from the top.
    pub const STYLES: [u8; 6] = [NONE, HAIRLINE, SINGLE, THICK, DOUBLE, DOTTED];

    /// What the cell on the other side of the edge keeps of a style: the line on the edge
    /// itself (T4b: thick and double left the neighbours a plain line, a hairline 0x21, None
    /// and dotted the same as the cell).
    pub fn shared(style: u8) -> u8 {
        style & 0x31
    }

    /// What a cell keeps of a style for a line inside the table, set with several cells
    /// chosen (T4c middle, T4e): None 0x80, a hairline 0xa1, thick 0x83; of a double line the
    /// pixel next to the edge, 0x82, so that with the cell on the other side it shows two lines
    /// and white on the edge between them.
    pub fn inside(style: u8) -> u8 {
        if style == DOUBLE { 0x82 } else { style & !0x40 | 0x80 }
    }

    /// Whether a style is a hairline, a quarter of a point on paper; also what a neighbour keeps
    /// of one.
    pub fn is_hairline(style: u8) -> bool {
        style & 0x20 != 0
    }

    /// Whether a style is drawn dotted.
    pub fn is_dotted(style: u8) -> bool {
        style & 0x30 == 0x10
    }

    /// How many pixels deep a style is.
    pub fn depth(style: u8) -> u8 {
        8 - (style & 0x07).leading_zeros() as u8
    }
}

/// How many cells are chosen.
pub fn chosen(table: &Table) -> usize {
    table.cells.iter().filter(|c| c.kind == 2 && c.format.state != 0).count()
}

/// The Borders dialog's OK (T4b to T4g): gives the chosen cells' lines the styles picked for
/// them: those of the top, right, bottom and left edges, and of the level and the upright
/// lines inside; None leaves a line as it is. The edges are those round the chosen cells, and
/// the cells next to them change along ([`line::shared`]); with several cells the table record
/// keeps the lines inside (T4g upright). When the palette acts on the `whole` table (T4c
/// fresh, neighbour), the edges are the table's own, which the table record keeps, and every
/// other line of the chosen cells is one inside, also towards cells that are not chosen, which
/// do not change (T4b fournone, T4c row, middle, T4d corner, T4g three, down, six).
pub fn set_borders(table: &mut Table, styles: [Option<u8>; 6], whole: bool) {
    let is_chosen = |c: &Cell| c.kind == 2 && c.format.state != 0;
    if let Some(r) = chosen_span(table).filter(|_| !whole) {
        let several = chosen(table) > 1;
        for cell in table.cells.iter_mut().filter(|c| c.kind == 2) {
            let n = cell.rect;
            if is_chosen(cell) {
                let edge = [n.top == r.top, n.right == r.right, n.bottom == r.bottom, n.left == r.left];
                for (side, edge) in edge.into_iter().enumerate() {
                    let style = if edge { styles[side] } else { styles[4 + side % 2].map(line::inside) };
                    if let Some(style) = style {
                        cell.format.borders[side] = [style, 0];
                    }
                }
                continue;
            }
            let beside = n.top < r.bottom - 1 && n.bottom - 1 > r.top;
            let over = n.left < r.right - 1 && n.right - 1 > r.left;
            let touches = [
                over && n.bottom - 1 == r.top,
                beside && n.left == r.right - 1,
                over && n.top == r.bottom - 1,
                beside && n.right - 1 == r.left,
            ];
            for (side, touches) in touches.into_iter().enumerate() {
                if let (true, Some(style)) = (touches, styles[side]) {
                    cell.format.borders[(side + 2) % 4] = [line::shared(style), 0];
                }
            }
        }
        if several {
            let [_, _, _, _, level, upright] = styles.map(|s| s.map(line::inside));
            keep_borders(table, [level, upright, level, upright]);
        }
        return;
    }
    let [top, right, bottom, left, ..] = styles;
    keep_borders(table, [top, right, bottom, left]);
    let all = cells_span(table);
    for cell in table.cells.iter_mut().filter(|c| is_chosen(c)) {
        let r = cell.rect;
        let outer = [r.top == all.top, r.right == all.right, r.bottom == all.bottom, r.left == all.left];
        for (side, outer) in outer.into_iter().enumerate() {
            let style = if outer { styles[side] } else { styles[4 + side % 2].map(line::inside) };
            if let Some(style) = style {
                cell.format.borders[side] = [style, 0];
            }
        }
    }
}

/// Gives the table record's own lines these styles.
fn keep_borders(table: &mut Table, styles: [Option<u8>; 4]) {
    for (line, style) in table.format.borders.iter_mut().zip(styles) {
        if let Some(style) = style {
            *line = [style, 0];
        }
    }
}

/// The rectangle the chosen cells span, if any are chosen.
pub fn chosen_span(table: &Table) -> Option<CellRect> {
    table.cells.iter().filter(|c| c.kind == 2 && c.format.state != 0).map(|c| c.rect).reduce(|a, b| {
        CellRect {
            top: a.top.min(b.top),
            left: a.left.min(b.left),
            bottom: a.bottom.max(b.bottom),
            right: a.right.max(b.right),
        }
    })
}

/// The chosen cells as a table of their own, as Copy puts them on the clipboard and Paste
/// brings them back: all chosen, as in a new table (T5 cellcut).
pub fn chosen_cells(table: &Table) -> Option<Table> {
    let span = chosen_span(table)?;
    let mut cells: Vec<Cell> =
        table.cells.iter().filter(|c| c.kind == 2 && c.format.state != 0).cloned().collect();
    for cell in &mut cells {
        let r = &mut cell.rect;
        (r.top, r.bottom) = (r.top - span.top, r.bottom - span.top);
        (r.left, r.right) = (r.left - span.left, r.right - span.left);
        cell.format.state = state::INSERTED;
    }
    Some(Table {
        format: CellFormat { borders: [[0, 0]; 4], ..CellFormat::default() },
        rect: CellRect { top: 0, left: 0, bottom: span.bottom - span.top, right: span.right - span.left },
        cells,
    })
}

/// The rectangle all the cells span.
fn cells_span(table: &Table) -> CellRect {
    let cells = table.cells.iter().filter(|c| c.kind == 2).map(|c| c.rect);
    cells
        .reduce(|a, b| CellRect {
            top: a.top.min(b.top),
            left: a.left.min(b.left),
            bottom: a.bottom.max(b.bottom),
            right: a.right.max(b.right),
        })
        .unwrap_or_default()
}

/// Whether removing the chosen cells' rows or columns would remove the whole table: the
/// chosen cells span a whole row or a whole column (T3e selrow: the second row chosen, tool 4
/// brought the alert; one cell did not).
pub fn removal_takes_all(table: &Table) -> bool {
    let (all, Some(span)) = (cells_span(table), chosen_span(table)) else { return false };
    (span.left, span.right) == (all.left, all.right) || (span.top, span.bottom) == (all.top, all.bottom)
}

/// An empty cell like `c`, for a cell a tool adds: its first paragraph's formats, no text.
fn emptied(c: &Cell) -> Cell {
    let first = &c.story.paragraphs[0];
    let empty = Paragraph::new("", first.runs()[0].format.clone(), first.format.clone());
    Cell { kind: 2, format: c.format.clone(), rect: c.rect, story: Story { paragraphs: vec![empty] } }
}

/// Orders the cells row by row, left to right, as WriteNow saves them; tables holding records
/// of the table's kind are left as they are.
fn sort_cells(table: &mut Table) {
    if table.cells.iter().all(|c| c.kind == 2) {
        table.cells.sort_by_key(|c| (c.rect.top, c.rect.left));
    }
}

/// The table palette's tool 4 (T3e delrow): the rows the chosen cells span go, the cells
/// below move up, and every cell is chosen afterwards. Cells reaching into those rows from
/// outside them shrink (untested).
pub fn remove_rows(table: &mut Table) {
    let Some(span) = chosen_span(table) else { return };
    let gone = span.bottom - 1 - span.top;
    table.cells.retain(|c| c.kind != 2 || c.rect.top < span.top || c.rect.bottom > span.bottom);
    for c in table.cells.iter_mut().filter(|c| c.kind == 2) {
        if c.rect.top >= span.bottom - 1 {
            c.rect.top -= gone;
            c.rect.bottom -= gone;
        } else if c.rect.bottom > span.top + 1 {
            c.rect.bottom -= gone.min(c.rect.bottom - span.top - 1);
        }
        c.format.state = state::CHOSEN;
    }
    table.rect.bottom -= gone;
}

/// The table palette's tool 3 (T3e delcol): the columns the chosen cells span go, the cells
/// right of them move left, the table narrows, and every cell is chosen afterwards.
pub fn remove_columns(table: &mut Table) {
    let Some(span) = chosen_span(table) else { return };
    let gone = span.right - 1 - span.left;
    table.cells.retain(|c| c.kind != 2 || c.rect.left < span.left || c.rect.right > span.right);
    for c in table.cells.iter_mut().filter(|c| c.kind == 2) {
        if c.rect.left >= span.right - 1 {
            c.rect.left -= gone;
            c.rect.right -= gone;
        } else if c.rect.right > span.left + 1 {
            c.rect.right -= gone.min(c.rect.right - span.left - 1);
        }
        c.format.state = state::CHOSEN;
    }
    table.rect.right -= gone;
}

/// The table palette's tool 2 with chosen cells (T3e addrow: B2 chosen, one empty row below
/// the second, chosen; T3c with the whole table: as many rows as it has, below it): as many
/// rows as the chosen cells span go below them, copies of those rows emptied (T4f fill2: B2
/// filled, the middle one of three new rows has its colour), and the cells below move down. The table record's rectangle grows by twice their height. The
/// new cells are the chosen ones.
pub fn add_rows_below(table: &mut Table, span: CellRect, metrics: &dyn Metrics) {
    let mut tops: Vec<i16> = table
        .cells
        .iter()
        .filter(|c| c.kind == 2 && c.rect.top >= span.top && c.rect.bottom <= span.bottom)
        .map(|c| c.rect.top)
        .collect();
    tops.sort_unstable();
    tops.dedup();
    if tops.is_empty() {
        return;
    }
    let row =
        |&top: &i16| table.cells.iter().filter(|c| c.kind == 2 && c.rect.top == top).map(emptied).collect();
    let rows: Vec<Vec<Cell>> = tops.iter().map(row).collect();
    let (before, record) = (cells_bottom(table), table.rect.bottom);
    let at = span.bottom - 1;
    // Rows of one point first, at the place; the cells below move past them; refit gives every
    // row its height.
    let n = tops.len() as i16;
    for c in table.cells.iter_mut().filter(|c| c.kind == 2) {
        c.format.state = 0;
        if c.rect.top >= at {
            c.rect.top += n;
            c.rect.bottom += n;
        }
    }
    for (top, row) in (at..).zip(rows) {
        for mut cell in row {
            cell.rect.top = top;
            cell.rect.bottom = top + 2;
            cell.format.state = state::CHOSEN;
            table.cells.push(cell);
        }
    }
    sort_cells(table);
    refit(table, metrics);
    table.rect.bottom = record + 2 * (cells_bottom(table) - before);
}

/// The table palette's tool 5 (T3e cuth: B2 chosen): each chosen cell gets an empty cell
/// below it, in a new row; the other cells of its row reach down over the new row, and the
/// rows below move down. The cut cell and the new one are chosen.
pub fn split_rows(table: &mut Table, metrics: &dyn Metrics) {
    let mut bottoms: Vec<i16> =
        table.cells.iter().filter(|c| c.kind == 2 && c.format.state != 0).map(|c| c.rect.bottom).collect();
    bottoms.sort_unstable();
    bottoms.dedup();
    let extra = table.rect.bottom - cells_bottom(table);
    // From the lowest, so that the places above stay put.
    for &bottom in bottoms.iter().rev() {
        let at = bottom - 1;
        let mut new = Vec::new();
        for c in table.cells.iter_mut().filter(|c| c.kind == 2) {
            if c.rect.top >= at {
                c.rect.top += 1;
                c.rect.bottom += 1;
            } else if c.rect.bottom == bottom {
                if c.format.state != 0 {
                    let mut cell = emptied(c);
                    cell.rect.top = at;
                    cell.rect.bottom = at + 2;
                    new.push(cell);
                }
                c.rect.bottom += 1;
                if c.format.state != 0 {
                    c.rect.bottom = bottom;
                }
            }
        }
        table.cells.extend(new);
    }
    sort_cells(table);
    refit(table, metrics);
    table.rect.bottom = cells_bottom(table) + extra.max(0);
}

/// The table palette's tool 6 (T3e cutv: B2 chosen): each chosen cell is cut into two halves
/// side by side, sharing the line between them, the second empty; both are chosen.
pub fn split_columns(table: &mut Table) {
    let mut new = Vec::new();
    for c in table.cells.iter_mut().filter(|c| c.kind == 2 && c.format.state != 0) {
        let middle = c.rect.left + (c.rect.right - c.rect.left) / 2;
        let mut cell = emptied(c);
        cell.rect.left = middle;
        c.rect.right = middle + 1;
        new.push(cell);
    }
    table.cells.extend(new);
    sort_cells(table);
}

/// The bottom of the table's lowest cell.
fn cells_bottom(table: &Table) -> i16 {
    table.cells.iter().filter(|c| c.kind == 2).map(|c| c.rect.bottom).max().unwrap_or(0)
}

/// The table palette's tool 2 while the whole table is chosen for the tools, and Tab in the
/// last cell (T3, T3b, T3c): as many rows as the table has go below it (see
/// [`add_rows_below`]).
pub fn add_rows(table: &mut Table, metrics: &dyn Metrics) {
    let span = cells_span(table);
    add_rows_below(table, span, metrics);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::{CharFormat, ParaFormat};

    /// Every character 7 pixels wide; lines 16 high for 12 points.
    struct Fixed;

    impl Metrics for Fixed {
        fn advance(&self, _: &CharFormat, _: char) -> f64 {
            7.0
        }
    }

    fn empty() -> Paragraph {
        let ruler =
            crate::style::StyleSheet::default().get(crate::style::TABLE).unwrap().para.clone().unwrap();
        Paragraph::new("", CharFormat::default(), ParaFormat { style: crate::style::TABLE, ..ruler })
    }

    #[test]
    fn columns_share_their_lines() {
        let widths: Vec<i32> = (2..=8).map(|n| column_width(468, n)).collect();
        assert_eq!(widths, [234, 156, 117, 94, 78, 67, 59]);
    }

    #[test]
    fn a_new_table_is_as_t1_saved_it() {
        let t = new_table(2, 2, Format(1), 468, &empty(), &Fixed);
        let rects: Vec<(i16, i16, i16, i16)> =
            t.cells.iter().map(|c| (c.rect.top, c.rect.left, c.rect.bottom, c.rect.right)).collect();
        assert_eq!(rects, [(0, 0, 22, 234), (0, 233, 22, 467), (21, 0, 43, 234), (21, 233, 43, 467)]);
        assert_eq!((t.rect.bottom, t.rect.right), (43, 467));
        let t = new_table(5, 3, Format(1), 468, &empty(), &Fixed);
        assert_eq!((t.rect.bottom, t.rect.right), (64, 466));
        let t = new_table(2, 2, Format(8), 468, &empty(), &Fixed);
        let fills: Vec<bool> = t.cells.iter().map(|c| c.format.fill == Rgb::BLACK).collect();
        assert_eq!(fills, [true, true, false]);
        assert_eq!(t.cells[0].rect.right, 467);
        let t = new_table(2, 2, Format(2), 468, &empty(), &Fixed);
        assert_eq!(t.cells[0].format.borders, [[1, 0], [0, 0], [1, 0], [1, 0]]);
        assert_eq!(t.cells[1].format.borders, [[1, 0], [1, 0], [1, 0], [0, 0]]);
    }

    /// The tables T1c and T2 inserted, made anew: the same cells, lines and fills.
    #[test]
    fn lab_new_tables() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = crate::layout::ScreenMetrics::parse(&metrics);
        let cases = (1..=8)
            .map(|k| (format!("T1c/g{k}"), 2, 2, k))
            .chain([3, 4, 6, 7, 8].map(|n| (format!("T1c/cols{n}"), n, 1, 1)))
            .chain([("T2/f7big".to_owned(), 3, 3, 7), ("T2/f8big".to_owned(), 3, 3, 8)]);
        let mut seen = 0;
        for (name, columns, rows, format) in cases {
            let Ok(data) = std::fs::read(lab.join("docs").join(format!("{name}.wn"))) else { continue };
            let doc = crate::wn::read(&data).unwrap();
            let theirs = doc.body.paragraphs.iter().find_map(|p| p.table_before.as_deref()).unwrap();
            let empty = &theirs.cells[0].story.paragraphs[0];
            let ours = new_table(columns, rows, Format(format), 468, empty, &metrics);
            let cells = |t: &Table| -> Vec<(CellRect, Rgb, [[u8; 2]; 4])> {
                t.cells.iter().map(|c| (c.rect, c.format.fill, c.format.borders)).collect()
            };
            assert_eq!(cells(&ours), cells(theirs), "{name}");
            assert_eq!(ours.rect, theirs.rect, "{name}");
            seen += 1;
        }
        eprintln!("{seen} new tables");
    }

    /// T2 text: a cell's text wraps in its box as WriteNow printed it, and the rows take the
    /// heights WriteNow gave them.
    #[test]
    fn lab_cell_text() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = crate::layout::ScreenMetrics::parse(&metrics);
        let Ok(data) = std::fs::read(lab.join("docs/T2/text.wn")) else { return };
        let doc = crate::wn::read(&data).unwrap();
        let theirs = doc.body.paragraphs.iter().find_map(|p| p.table_before.as_deref()).unwrap();
        let cell = &theirs.cells[1];
        let layout = cell_layout(cell, &metrics);
        let text = cell.story.paragraphs[0].text();
        let lines: Vec<&str> =
            layout.paragraphs[0].iter().map(|l| text[l.range.clone()].trim_end()).collect();
        assert_eq!(lines, ["B1 holds a longer text that has to", "wrap in its cell, on and on and on"]);
        // The text starts 4 points into the box (Table Style's margin), the box 3 into the cell.
        assert_eq!(layout.paragraphs[0][0].edges[0].1, 4.0);
        // Every row 22 points high, as before the text was typed, then fitted again.
        let mut ours = theirs.clone();
        let mut tops: Vec<i16> = ours.cells.iter().map(|c| c.rect.top).collect();
        tops.sort_unstable();
        tops.dedup();
        for c in &mut ours.cells {
            c.rect.top = 21 * tops.iter().position(|&t| t == c.rect.top).unwrap() as i16;
            c.rect.bottom = c.rect.top + 22;
        }
        ours.rect.bottom = ours.cells.iter().map(|c| c.rect.bottom).max().unwrap();
        refit(&mut ours, &metrics);
        assert_eq!(
            ours.cells.iter().map(|c| c.rect).collect::<Vec<_>>(),
            theirs.cells.iter().map(|c| c.rect).collect::<Vec<_>>()
        );
        assert_eq!(ours.rect, theirs.rect);
    }

    #[test]
    fn rows_grow_with_their_text() {
        let mut t = new_table(2, 2, Format(1), 468, &empty(), &Fixed);
        let format = CharFormat::default();
        t.cells[0].story.insert(crate::document::Position::new(0, 0), "A1\rmore", &format);
        refit(&mut t, &Fixed);
        let rects: Vec<(i16, i16)> = t.cells.iter().map(|c| (c.rect.top, c.rect.bottom)).collect();
        assert_eq!(rects, [(0, 38), (0, 38), (37, 59), (37, 59)]);
        assert_eq!(t.rect.bottom, 59);
    }
}
