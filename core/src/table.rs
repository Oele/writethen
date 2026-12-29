//! Tables (Format ▸ Insert Table; spec/file-format.md, experiments T1 and T1c): new tables in
//! the dialog's eight formats, where each cell's text goes, and how high the rows are.

use crate::document::{Break, Cell, CellFormat, CellRect, Paragraph, Story, Table};
use crate::format::{CharFormat, ParaFormat, Rgb};
use crate::layout::{Metrics, Numbers};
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
    // Margins that leave the text no room (narrow columns): a cell still holds a point between its
    // insets. What WriteNow does then is unknown.
    ((width + n - 1) / n).max(2 * INSET as i32 + 1)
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
    let story = Story::new(vec![empty.clone()]);
    // Text in a black cell is white (T1 f6, f8, T2 heading).
    let white = {
        let mut paragraph = empty.clone();
        let format = CharFormat { color: Rgb::WHITE, ..empty.format_at(0).clone() };
        paragraph.set_empty_format(&format);
        Story::new(vec![paragraph])
    };
    let story_on = |fill: Rgb| if fill == Rgb::BLACK { white.clone() } else { story.clone() };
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
            cells.push(Cell { format, rect: rect(0, columns), story: story_on(fill), of_word: None });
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
            let mut rect = rect(c, c + 1);
            // In formats 7 and 8 the first column is one cell below the heading, black in 8 (T1c
            // g7, g8; T2 f7big: 3 by 3).
            if matches!(format.0, 7 | 8) && c == 0 {
                if r > 1 {
                    continue;
                }
                rect.bottom = ((rows as i32 - 1) * (h - 1) + h) as i16;
                if format.0 == 8 {
                    f.fill = Rgb::BLACK;
                }
            }
            let story = story_on(f.fill);
            cells.push(Cell { format: f, rect, story, of_word: None });
        }
    }
    let right = cells.iter().map(|c| c.rect.right).max().unwrap_or(0);
    let bottom = cells.iter().map(|c| c.rect.bottom).max().unwrap_or(0);
    Table {
        ruler: ParaFormat::default(),
        format: CellFormat { state: 0, borders: [[0, 0]; 4], ..CellFormat::default() },
        rect: CellRect { top: 0, left: 0, bottom, right },
        cells,
    }
}

/// The cells of each row, from left to right, by their places in the table: a cell over several rows is
/// in the first of them.
pub fn rows(table: &Table) -> Vec<Vec<usize>> {
    let mut rows: std::collections::BTreeMap<i16, Vec<usize>> = Default::default();
    for (i, cell) in table.cells.iter().enumerate() {
        rows.entry(cell.rect.top).or_default().push(i);
    }
    let mut rows: Vec<_> = rows.into_values().collect();
    rows.iter_mut().for_each(|row| row.sort_by_key(|&i| table.cells[i].rect.left));
    rows
}

/// Puts the pieces of `rows` in the cells of a new table of `columns` columns (Text to Table): a
/// cell over the places of several gets them as paragraphs, row by row; in a black cell they turn
/// white (T16 format). The pieces get the ruler of `empty`. Returns which piece is where in the cells' text.
pub fn fill(table: &mut Table, columns: usize, rows: Vec<Vec<Paragraph>>, empty: &Paragraph) -> Vec<usize> {
    let step = |size: i16, n: usize| (i32::from(size) - 1) / n.max(1) as i32;
    let (across, down) = (step(table.rect.right, columns), step(table.rect.bottom, rows.len()));
    let mut stories: Vec<Vec<Paragraph>> = vec![Vec::new(); table.cells.len()];
    let (mut order, mut count) = (vec![Vec::new(); table.cells.len()], 0);
    for (r, row) in rows.into_iter().enumerate() {
        for (c, mut piece) in row.into_iter().enumerate() {
            count += 1;
            let (x, y) = (c as i32 * across + 1, r as i32 * down + 1);
            let holds = |at: i32, from: i16, to: i16| (i32::from(from)..i32::from(to)).contains(&at);
            let inside = |k: &CellRect| holds(x, k.left, k.right) && holds(y, k.top, k.bottom);
            let Some(at) = table.cells.iter().rposition(|k| inside(&k.rect)) else { continue };
            piece.format = empty.format.clone();
            (piece.keep, piece.keep_anew) = (false, false);
            (piece.break_before, piece.table_before) = (Break::None, None);
            if table.cells[at].format.fill == Rgb::BLACK {
                let end = piece.text().len();
                piece.change_format(0..end, |f| CharFormat { color: Rgb::WHITE, ..f.clone() });
            }
            stories[at].push(piece);
            order[at].push(count - 1);
        }
    }
    for (cell, mut paragraphs) in table.cells.iter_mut().zip(stories) {
        let last = paragraphs.len().saturating_sub(1);
        paragraphs[..last].iter_mut().for_each(Paragraph::end_with_mark);
        if !paragraphs.is_empty() {
            cell.story = Story::new(paragraphs);
        }
    }
    order.concat()
}

/// A cell's text laid out in its box: positions from the box's top left corner, which lies
/// [`INSET`] inside the cell; with the numbers its first paragraph shows.
pub fn cell_layout(cell: &Cell, metrics: &dyn Metrics, numbers: Numbers) -> Layout {
    Layout::numbered(&cell.story, metrics, text_width(cell), numbers)
}

/// The width a cell's text is laid out in.
pub fn text_width(cell: &Cell) -> Twips {
    Twips::points(i32::from(cell.rect.right - cell.rect.left) - 2 * INSET as i32)
}

/// The width a cell's rulers count in, from its left line to its right one: a right margin of 12 points in a cell
/// of 94 has its marker at 81 (T21 drag). The text itself ends 5 points further left.
pub fn ruler_width(cell: &Cell) -> Twips {
    Twips::points((i32::from(cell.rect.right) - i32::from(cell.rect.left) - 1).max(0))
}

/// What each cell's text needs from the cell's top line to its bottom line: its own height and
/// 2·[`INSET`], less the shared line (T1 cellret: a cell of two 16-point lines is 38 points high).
pub fn needs(table: &Table, metrics: &dyn Metrics) -> Vec<i32> {
    let need =
        |c: &Cell| (cell_layout(c, metrics, Numbers::default()).height() + 2.0 * INSET).round() as i32 - 1;
    table.cells.iter().map(need).collect()
}

/// Makes the rows as high as the cells' text needs. `before` is what the cells needed before an
/// edit: the rows of those that need less now shrink too, as far as the other cells let them (T15
/// fourback). Otherwise a row that is higher stays so (T10 add; T15 copied: an empty copy of a
/// row of two lines kept its height, also when a letter was typed in it).
///
/// The table is cut into bands at every cell's top and bottom line; a cell over several bands
/// that needs more or less height than they have shares the difference among them by their
/// heights, from the top, the last taking what is left (T10 four, T14 tall, tall3cut, tallercut,
/// T15 fourback). The cells have their turn in the table's order (T22 grownlower: the bands shared before
/// a lower cell needed more of one). The cells below move along.
pub fn refit(table: &mut Table, metrics: &dyn Metrics, before: &[i32]) {
    let cells: Vec<usize> = (0..table.cells.len()).collect();
    let lines_of = |i: usize| [table.cells[i].rect.top, table.cells[i].rect.bottom - 1];
    let mut lines: Vec<i16> = cells.iter().flat_map(|&i| lines_of(i)).collect();
    lines.sort_unstable();
    lines.dedup();
    let mut heights: Vec<i32> = lines.windows(2).map(|w| i32::from(w[1]) - i32::from(w[0])).collect();
    if heights.is_empty() {
        return;
    }
    // Each cell's bands, and what its text needs.
    let needs = needs(table, metrics);
    let shrinks = |i: usize| before.len() == needs.len() && needs[i] < before[i];
    let mut spans: Vec<(usize, std::ops::Range<usize>, i32)> = Vec::with_capacity(cells.len());
    for &i in &cells {
        let [a, b] = lines_of(i).map(|y| lines.partition_point(|&l| l < y));
        // A cell without a height, as in a table too tall for a file, gets the last band.
        let a = a.min(heights.len() - 1);
        spans.push((i, a..b.max(a + 1).min(heights.len()), needs[i]));
    }
    let mut least = vec![1; heights.len()];
    for (_, bands, need) in spans.iter().filter(|(_, bands, _)| bands.len() == 1) {
        least[bands.start] = least[bands.start].max(*need);
    }
    for (i, bands, need) in &spans {
        let have: i32 = heights[bands.clone()].iter().sum();
        if *need < have && !shrinks(*i) || *need == have {
            continue;
        }
        share(&mut heights[bands.clone()], &least[bands.clone()], *need);
        // A cell over several rows keeps the height it needs (T15 besidefull).
        for (_, others, need) in spans.iter().filter(|_| *need < have) {
            let missing = need - heights[others.clone()].iter().sum::<i32>();
            if let Some(band) = bands.clone().rev().find(|b| others.contains(b)).filter(|_| missing > 0) {
                heights[band] += missing;
            }
        }
    }
    let mut tops = vec![i32::from(lines[0])];
    // The file has 16 bits for a line's place: a table is no taller, whatever is in a cell, and leaves each
    // row below a point.
    for (k, h) in heights.iter().enumerate() {
        let most = i32::from(i16::MAX) - (heights.len() - k) as i32;
        tops.push((tops[k] + h).min(most));
    }
    for (i, bands, _) in spans {
        let rect = &mut table.cells[i].rect;
        (rect.top, rect.bottom) = (tops[bands.start] as i16, (tops[bands.end] + 1) as i16);
    }
    table.rect.bottom = cells_bottom(table);
}

/// Shares `total`, or what the bands need `least` when that is more, among bands of these
/// heights by them, the last taking what is left; then each gets at least its `least` (T15 four:
/// 34 and 35 points became 21 and 22; shrinkpast: 54 and 31 became 37 and 22).
fn share(heights: &mut [i32], least: &[i32], total: i32) {
    let (mut total, mut have) = (total.max(least.iter().sum()), heights.iter().sum::<i32>());
    let last = heights.len() - 1;
    for (k, (h, least)) in heights.iter_mut().zip(least).enumerate() {
        // Lines of a damaged file can be so high that this takes more than 32 bits.
        let part = i64::from(total) * i64::from(*h) / i64::from(have.max(1));
        let part = if k == last { total } else { part as i32 };
        have -= *h;
        total -= part;
        *h = part.max(*least);
    }
}

/// The cells' state bytes as WriteNow saves them: 5 for each of several chosen cells while the
/// insertion point is in the table, which shows them highlighted (T1: all of them after Insert
/// Table; T8 bold: two that a drag chose), 1 once it has left the table (T1c); 1 for the cell
/// the insertion point went to by typing, Tab or a click, 0 for the others.
pub mod state {
    pub const SHOWN: u8 = 5;
    pub const CHOSEN: u8 = 1;
}

/// Makes the cells in `chosen` the chosen ones (state 1), the others not (0).
pub fn choose(table: &mut Table, chosen: std::ops::Range<usize>) {
    for (i, cell) in table.cells.iter_mut().enumerate() {
        cell.format.state = if chosen.contains(&i) { state::CHOSEN } else { 0 };
    }
}

/// Sets the chosen cells' states for a table that has the insertion point: several are shown.
pub fn show_chosen(table: &mut Table) {
    let state = if chosen(table) > 1 { state::SHOWN } else { state::CHOSEN };
    for cell in table.cells.iter_mut().filter(|c| c.is_chosen()) {
        cell.format.state = state;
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

    /// Whether a saved line is of a style of [`STYLES`], as it is on the cell's own edge, beside it or inside.
    pub fn is_like(saved: u8, style: u8) -> bool {
        match style {
            HAIRLINE => is_hairline(saved),
            DOTTED => is_dotted(saved),
            _ if is_hairline(saved) || is_dotted(saved) => false,
            // A line beside another's double one keeps the pixel on the edge, and one inside the other.
            DOUBLE => matches!(saved & 7, 2 | 5),
            _ => saved & 7 == style,
        }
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
    table.cells.iter().filter(|c| c.is_chosen()).count()
}

/// The Borders dialog's OK (T4b to T4g): gives the chosen cells' lines the styles picked for
/// them: those of the top, right, bottom and left edges, and of the level and the upright
/// lines inside; None leaves a line as it is. The edges are those round the chosen cells, and
/// the cells next to them change along ([`line::shared`]).
pub fn set_borders(table: &mut Table, styles: [Option<u8>; 6]) {
    let Some(r) = chosen_span(table) else { return };
    for cell in &mut table.cells {
        let n = cell.rect;
        if cell.format.state != 0 {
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
                // What the cell draws further in stays (T4c neighbour: a thick line lost the
                // pixel on the edge).
                let own = &mut cell.format.borders[(side + 2) % 4];
                *own = [line::shared(style) | own[0] & 6, 0];
            }
        }
    }
}

/// The lines that the chosen cells have now, as [`set_borders`] takes them: one of [`line::STYLES`], or None where they
/// differ, or where there is none inside one cell.
pub fn borders(table: &Table) -> [Option<u8>; 6] {
    let Some(r) = chosen_span(table) else { return [None; 6] };
    let mut found: [Vec<u8>; 6] = Default::default();
    for cell in table.cells.iter().filter(|c| c.is_chosen()) {
        let n = cell.rect;
        let edge = [n.top == r.top, n.right == r.right, n.bottom == r.bottom, n.left == r.left];
        for (side, edge) in edge.into_iter().enumerate() {
            let style = line::STYLES.into_iter().find(|s| line::is_like(cell.format.borders[side][0], *s));
            found[if edge { side } else { 4 + side % 2 }].extend(style);
        }
    }
    found.map(|styles| {
        let first = styles.first().copied();
        first.filter(|first| styles.iter().all(|style| style == first))
    })
}

/// Puts the edges of a table and its cells in order, none left of the table or above it and each with a
/// point between it and the one across, where a damaged file has them otherwise: a cell has a width and a
/// height everywhere else. What WriteNow does with such a file is unknown.
pub(crate) fn mend(table: &mut Table) {
    let mend = |a: &mut i16, b: &mut i16| {
        let (from, to) = ((*a).min(*b).clamp(0, i16::MAX - 2), (*a).max(*b));
        (*a, *b) = (from, to.max(from + 2));
    };
    for r in table.cells.iter_mut().map(|c| &mut c.rect).chain([&mut table.rect]) {
        mend(&mut r.top, &mut r.bottom);
        mend(&mut r.left, &mut r.right);
    }
}

/// The rectangle that two cells span.
pub fn span(a: CellRect, b: CellRect) -> CellRect {
    CellRect {
        top: a.top.min(b.top),
        left: a.left.min(b.left),
        bottom: a.bottom.max(b.bottom),
        right: a.right.max(b.right),
    }
}

/// The rectangle the chosen cells span, if any are chosen.
pub fn chosen_span(table: &Table) -> Option<CellRect> {
    table.cells.iter().filter(|c| c.is_chosen()).map(|c| c.rect).reduce(span)
}

/// The chosen cells as a table of their own, as Copy puts them on the clipboard and Paste
/// brings them back: all chosen, as in a new table (T5 cellcut), and with this ruler. Where a joined cell that was not
/// chosen lay between them they close up (T22 overwide, overtall).
pub fn chosen_cells(table: &Table, ruler: ParaFormat) -> Option<Table> {
    let mut cells: Vec<Cell> = table.cells.iter().filter(|c| c.is_chosen()).cloned().collect();
    close_up(cells.iter_mut().map(|c| (&mut c.rect.top, &mut c.rect.bottom)).collect());
    close_up(cells.iter_mut().map(|c| (&mut c.rect.left, &mut c.rect.right)).collect());
    for cell in &mut cells {
        cell.format.state = state::SHOWN;
    }
    Some(Table {
        ruler,
        format: CellFormat { borders: [[0, 0]; 4], ..CellFormat::default() },
        rect: cells.iter().map(|c| c.rect).reduce(span)?,
        cells,
    })
}

/// Moves cells, of which these are the first and the last lines in one direction, to 0 and to each other, so that no
/// room is left that none of them has. Two that meet have a line in common.
fn close_up(mut cells: Vec<(&mut i16, &mut i16)>) {
    cells.sort_by_key(|(from, _)| **from);
    let (mut end, mut gone) = (0, cells.first().map_or(0, |(from, _)| **from));
    for (from, to) in cells {
        gone += (*from - gone - end).max(0);
        (*from, *to) = (*from - gone, *to - gone);
        end = end.max(*to - 1);
    }
}

/// The rectangle all the cells span.
fn cells_span(table: &Table) -> CellRect {
    let cells = table.cells.iter().map(|c| c.rect);
    cells
        .reduce(|a, b| CellRect {
            top: a.top.min(b.top),
            left: a.left.min(b.left),
            bottom: a.bottom.max(b.bottom),
            right: a.right.max(b.right),
        })
        .unwrap_or_default()
}

/// Whether removing the columns, or the rows, that the chosen cells span would leave nothing.
/// (One whole row of three went without an alert: T14 rowcancel.)
pub fn removal_takes_all(table: &Table, columns: bool) -> bool {
    let (all, Some(span)) = (cells_span(table), chosen_span(table)) else { return false };
    if columns {
        (span.left, span.right) == (all.left, all.right)
    } else {
        (span.top, span.bottom) == (all.top, all.bottom)
    }
}

/// Chooses every cell in the columns the chosen cells span.
pub fn choose_columns(table: &mut Table) {
    let Some(span) = chosen_span(table) else { return };
    for c in &mut table.cells {
        if c.rect.left >= span.left && c.rect.right <= span.right {
            c.format.state = state::CHOSEN;
        }
    }
    show_chosen(table);
}

/// An empty cell like `c`, for a cell a tool adds: its first paragraph's formats, no text.
fn emptied(c: &Cell) -> Cell {
    let first = &c.story.paragraphs[0];
    let empty = Paragraph::new("", first.runs()[0].format.clone(), first.format.clone());
    Cell { story: Story::new(vec![empty]), ..c.clone() }
}

/// Orders the cells row by row, left to right, as WriteNow saves them.
fn sort_cells(table: &mut Table) {
    table.cells.sort_by_key(|c| (c.rect.top, c.rect.left));
}

/// A stretch down or across a table, from one line to the point past another: a cell's height or width.
type Stretch = (i16, i16);

/// What is left of a cell's stretch when `gone` goes, and what is below or right of that moves up: a cell that
/// reaches into it from either side keeps what is outside (T22).
fn without((from, to): Stretch, gone: Stretch) -> Stretch {
    let (start, end) = (gone.0, gone.1 - 1);
    let less = end - start;
    if from >= end {
        (from - less, to - less)
    } else if to > start + 1 {
        (from.min(start), to - less.min(to - start - 1))
    } else {
        (from, to)
    }
}

/// The table palette's tool 4 (T3 tool4): the rows the chosen cells span go and the cells below move up. Cells
/// that reach into those rows from outside them shrink (T15 delbeside, T22).
pub fn remove_rows(table: &mut Table) {
    let Some(span) = chosen_span(table) else { return };
    table.cells.retain(|c| c.rect.top < span.top || c.rect.bottom > span.bottom);
    for r in table.cells.iter_mut().map(|c| &mut c.rect) {
        (r.top, r.bottom) = without((r.top, r.bottom), (span.top, span.bottom));
    }
    sort_cells(table);
    table.rect.bottom -= span.bottom - 1 - span.top;
}

/// The table palette's tool 3 (T3 tool3): the columns the chosen cells span go, the cells right of them move
/// left, and the table narrows. Cells that reach into those columns shrink (T22).
pub fn remove_columns(table: &mut Table) {
    let Some(span) = chosen_span(table) else { return };
    table.cells.retain(|c| c.rect.left < span.left || c.rect.right > span.right);
    for r in table.cells.iter_mut().map(|c| &mut c.rect) {
        (r.left, r.right) = without((r.left, r.right), (span.left, span.right));
    }
    sort_cells(table);
    table.rect.right -= span.right - 1 - span.left;
}

/// What the cells need that stay when tool 3 removes the chosen ones' columns, each as much as the
/// highest in its row that goes: a row that was as high as that shrinks after it (US2 col).
pub fn needs_beside(table: &Table, metrics: &dyn Metrics) -> Vec<i32> {
    let Some(span) = chosen_span(table) else { return Vec::new() };
    let goes = |c: &Cell| c.rect.left >= span.left && c.rect.right <= span.right;
    let all: Vec<(&Cell, i32)> = table.cells.iter().zip(needs(table, metrics)).collect();
    let stays = all.iter().filter(|(c, _)| !goes(c));
    stays
        .map(|(c, need)| {
            let beside = all
                .iter()
                .filter(|(g, _)| goes(g) && (g.rect.top, g.rect.bottom) == (c.rect.top, c.rect.bottom));
            beside.map(|(_, n)| *n).fold(*need, i32::max)
        })
        .collect()
}

/// A cell's stretch when a copy of `span` is put behind it, and that of the cell's own copy, if it has one. A
/// cell over all of the span and more reaches over the copy too (T15 addbeside, addbesidelow). One that ends in
/// the span gives a copy of its part there; one that begins in it ends with it, and its copy has all of its
/// length (T22 midadd, pairadd, wideadd).
fn doubled((from, to): Stretch, span: Stretch) -> (Stretch, Option<Stretch>) {
    let end = span.1 - 1;
    // A table can already be as tall as a file can say.
    let on = |from: i16, to: i16| (from.saturating_add(end - span.0), to.saturating_add(end - span.0));
    if from >= end {
        (on(from, to), None)
    } else if to <= span.0 + 1 {
        ((from, to), None)
    } else if from <= span.0 && to >= span.1 && (from, to) != span {
        ((from, on(from, to).1), None)
    } else {
        ((from, to.min(span.1)), Some(on(from.max(span.0), to)))
    }
}

/// The table palette's tool 1 where the table leaves room (T8 first, second): emptied copies of the cells
/// `span` holds go right of it, chosen, and what stood there moves right.
pub fn add_columns_right(table: &mut Table, span: CellRect) {
    let mut new = Vec::new();
    for c in &mut table.cells {
        c.format.state = 0;
        let (own, copy) = doubled((c.rect.left, c.rect.right), (span.left, span.right));
        (c.rect.left, c.rect.right) = own;
        if let Some((left, right)) = copy {
            let mut cell = emptied(c);
            (cell.rect.left, cell.rect.right) = (left, right);
            cell.format.state = state::SHOWN;
            new.push(cell);
        }
    }
    table.cells.extend(new);
    sort_cells(table);
    table.rect.right += span.right - 1 - span.left;
}

/// The least that a column is made narrower to by hand, or to make room for others: a letter fits in it. One that
/// is narrower already stays so.
const LEAST: i16 = 24;

/// The upright lines right of the cells, by how far they are from the table's left edge, each with where it starts
/// and ends: one that a joined cell covers is there twice.
pub fn column_lines(table: &Table) -> Vec<(i16, i16, i16)> {
    let mut lines: Vec<_> =
        table.cells.iter().map(|c| (c.rect.right - 1, c.rect.top, c.rect.bottom)).collect();
    lines.sort_unstable();
    lines.dedup_by(|below, above| {
        let on = below.0 == above.0 && below.1 < above.2;
        if on {
            above.2 = above.2.max(below.2);
        }
        on
    });
    lines
}

/// How far to the left and to the right such a line can go: the cells beside it keep their other sides.
pub fn line_reach(table: &Table, line: i16) -> [i16; 2] {
    let left = table.cells.iter().map(|c| c.rect).filter(|r| r.right - 1 == line);
    let right = table.cells.iter().map(|c| c.rect).filter(|r| r.left == line);
    let least = left.map(|r| line.min(r.left + LEAST)).max().unwrap_or(line);
    [least, right.map(|r| line.max(r.right - 1 - LEAST)).min().unwrap_or(i16::MAX)]
}

/// Moves such a line, with the edges of all cells on it.
pub fn move_line(table: &mut Table, line: i16, to: i16) {
    if table.rect.right - 1 == line {
        table.rect.right = to + 1;
    }
    for r in table.cells.iter_mut().map(|c| &mut c.rect) {
        if r.right - 1 == line {
            r.right = to + 1;
        }
        if r.left == line {
            r.left = to;
        }
    }
}

/// Where a line of a table goes when that becomes this wide, each column by as much for its width.
fn squeezed(table: &Table, width: i16) -> impl Fn(i16) -> i16 + use<> {
    let (now, new) = (i32::from(table.rect.right - 1).max(1), i32::from(width.min(table.rect.right) - 1));
    move |line| ((i32::from(line) * new + now / 2) / now) as i16
}

/// Whether [`squeeze`] leaves each cell room for its text.
pub fn fits(table: &Table, width: i16) -> bool {
    let to = squeezed(table, width);
    let mut cells = table.cells.iter().map(|c| c.rect);
    cells.all(|r| to(r.right - 1) - to(r.left) >= LEAST.min(r.right - 1 - r.left))
}

/// Makes a table that is wider than this as wide, and its rows as high as the cells' text then needs.
pub fn squeeze(table: &mut Table, width: i16, metrics: &dyn Metrics) {
    let to = squeezed(table, width);
    for r in table.cells.iter_mut().map(|c| &mut c.rect).chain([&mut table.rect]) {
        (r.left, r.right) = (to(r.left), to(r.right - 1) + 1);
    }
    refit(table, metrics, &[]);
}

/// The table palette's tool 2 (T3c addrow, T4h pairadd): empty copies of the rows the chosen cells span go
/// below them, as high as those (T10 add), and the cells below move down. The new cells are the chosen ones.
pub fn add_rows_below(table: &mut Table, span: CellRect, metrics: &dyn Metrics) {
    let mut new = Vec::new();
    for c in &mut table.cells {
        c.format.state = 0;
        let (own, copy) = doubled((c.rect.top, c.rect.bottom), (span.top, span.bottom));
        (c.rect.top, c.rect.bottom) = own;
        if let Some((top, bottom)) = copy {
            let mut cell = emptied(c);
            (cell.rect.top, cell.rect.bottom) = (top, bottom);
            cell.format.state = state::CHOSEN;
            new.push(cell);
        }
    }
    if new.is_empty() {
        return;
    }
    table.cells.extend(new);
    sort_cells(table);
    refit(table, metrics, &[]);
}

/// The table palette's tool 5 (T3e cuth): each chosen cell is cut into two halves one above the
/// other, sharing the line between them, the lower one empty; both are chosen. The rows then grow
/// as the halves need (T14 tallcut, tall3cut, T15 cutshort).
pub fn split_rows(table: &mut Table, metrics: &dyn Metrics) {
    let mut new = Vec::new();
    for c in table.cells.iter_mut().filter(|c| c.is_chosen()) {
        let middle = c.rect.top + (c.rect.bottom - c.rect.top) / 2;
        let mut cell = emptied(c);
        cell.rect.top = middle;
        c.rect.bottom = middle + 1;
        new.push(cell);
    }
    table.cells.extend(new);
    sort_cells(table);
    refit(table, metrics, &[]);
}

/// The table palette's tool 6 (T3e cutv: B2 chosen): each chosen cell is cut into two halves
/// side by side, sharing the line between them, the second empty; both are chosen. One of two points has
/// nothing between its lines to cut.
pub fn split_columns(table: &mut Table) {
    let mut new = Vec::new();
    for c in table.cells.iter_mut().filter(|c| c.is_chosen() && c.rect.right - c.rect.left > 2) {
        let middle = c.rect.left + (c.rect.right - c.rect.left) / 2;
        let mut cell = emptied(c);
        cell.rect.left = middle;
        c.rect.right = middle + 1;
        new.push(cell);
    }
    table.cells.extend(new);
    sort_cells(table);
}

/// Whether the chosen cells can become one: several that no other cell lies between. With a joined one between them that
/// was not chosen, as it reaches further, WriteNow's tape is grey (T22 overjoin).
pub fn can_join(table: &Table) -> bool {
    let Some(span) = chosen_span(table) else { return false };
    let is_in = |r: CellRect| {
        let across = r.left < span.right - 1 && r.right - 1 > span.left;
        across && r.top < span.bottom - 1 && r.bottom - 1 > span.top
    };
    chosen(table) > 1 && !table.cells.iter().any(|c| !c.is_chosen() && is_in(c.rect))
}

/// The table palette's tool 7, the tape (T10, T13): the chosen cells become one, with the first
/// one's formats and all their paragraphs, from left to right and row by row.
pub fn join(table: &mut Table, metrics: &dyn Metrics) {
    let Some(span) = chosen_span(table) else { return };
    let (chosen, mut cells): (Vec<Cell>, Vec<Cell>) =
        std::mem::take(&mut table.cells).into_iter().partition(|c| c.is_chosen());
    // The right and the bottom line are the last one's (T10 filled).
    let joined = chosen.into_iter().reduce(|mut first, next| {
        let [_, right, bottom, _] = next.format.borders;
        (first.format.borders[1], first.format.borders[2]) = (right, bottom);
        first.story.append(next.story);
        first
    });
    cells.extend(joined.map(|mut c| {
        c.rect = span;
        c.format.state = state::CHOSEN;
        c
    }));
    table.cells = cells;
    sort_cells(table);
    refit(table, metrics, &[]);
}

/// The bottom of the table's lowest cell.
fn cells_bottom(table: &Table) -> i16 {
    table.cells.iter().map(|c| c.rect.bottom).max().unwrap_or(0)
}

/// Tab in the last cell (T3 tabend): an empty row like the last one goes below it; the number of
/// its first cell.
pub fn add_last_row(table: &mut Table, metrics: &dyn Metrics) -> usize {
    let count = table.cells.len();
    choose(table, count - 1..count);
    let Some(span) = chosen_span(table) else { return 0 };
    add_rows_below(table, span, metrics);
    table.cells.iter().position(Cell::is_chosen).unwrap_or(0)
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

    /// A damaged file's edges come in order, and every cell has a width and a height; others stay.
    #[test]
    fn a_damaged_tables_edges() {
        let whole = new_table(2, 2, Format(1), 468, &empty(), &Fixed);
        let mut t = whole.clone();
        mend(&mut t);
        assert_eq!(t, whole);
        t.cells[0].rect = CellRect { top: 22, left: 234, bottom: 0, right: 0 };
        t.cells[1].rect = CellRect { top: 5, left: -40, bottom: 5, right: -30 };
        t.cells[2].rect = CellRect { top: i16::MAX, left: i16::MIN, bottom: i16::MAX, right: i16::MAX };
        mend(&mut t);
        let rects: Vec<(i16, i16, i16, i16)> =
            t.cells.iter().map(|c| (c.rect.top, c.rect.left, c.rect.bottom, c.rect.right)).collect();
        let most = i16::MAX;
        assert_eq!(rects[..3], [(0, 0, 22, 234), (5, 0, 7, 2), (most - 2, 0, most, most)]);
    }

    /// T22: rows and columns that go or are copied where the cells' lines do not meet, as WriteNow left them.
    #[test]
    fn cells_that_reach_into_what_goes() {
        // A line half way down the third column: the row it is in, what is above it, and what is below.
        assert_eq!([(0, 33), (32, 64)].map(|c| without(c, (21, 43))), [(0, 22), (21, 43)]);
        assert_eq!([(21, 43), (42, 64), (32, 64)].map(|c| without(c, (0, 33))), [(0, 11), (10, 32), (0, 32)]);
        assert_eq!([(0, 22), (21, 43), (0, 33)].map(|c| without(c, (32, 64))), [(0, 22), (21, 33), (0, 33)]);
        // A cell over all of it and more, on one side or both.
        assert_eq!([(0, 43), (21, 64), (0, 64)].map(|c| without(c, (21, 43))), [(0, 22), (21, 43), (0, 43)]);
        // Copied, both are; a cell over all of it reaches further.
        let rows = [(0, 22), (0, 33), (32, 64), (21, 43), (42, 64), (0, 64)].map(|c| doubled(c, (21, 43)));
        assert_eq!(rows[..3], [((0, 22), None), ((0, 33), Some((42, 54))), ((32, 43), Some((53, 85)))]);
        assert_eq!(rows[3..], [((21, 43), Some((42, 64))), ((63, 85), None), ((0, 85), None)]);
    }

    /// Whatever is done to a table, every cell has a width and a height, lies in the table and lies over no
    /// other.
    #[test]
    fn cells_stay_whole() {
        let mut seed = 22u32;
        let mut next = |n: usize| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 16) as usize % n
        };
        for table in 0..200 {
            let mut t = new_table(3, 3, Format(1), 468, &empty(), &Fixed);
            let mut done = Vec::new();
            for _ in 0..25 {
                // A drag from one cell to another.
                let count = t.cells.len();
                let over = span(t.cells[next(count)].rect, t.cells[next(count)].rect);
                let meets = |a: &CellRect, b: &CellRect| {
                    a.top < b.bottom - 1
                        && b.top < a.bottom - 1
                        && a.left < b.right - 1
                        && b.left < a.right - 1
                };
                for c in &mut t.cells {
                    c.format.state = if meets(&c.rect, &over) { state::CHOSEN } else { 0 };
                }
                let chosen = chosen_span(&t).expect("a chosen cell");
                let whole = t.cells.iter().all(|c| c.is_chosen() || !meets(&c.rect, &chosen));
                let narrow = t.cells.iter().any(|c| c.is_chosen() && c.rect.right - c.rect.left < 10);
                let tool = next(7) + 1;
                match tool {
                    1 if t.rect.right < 1000 => add_columns_right(&mut t, chosen),
                    2 if t.cells.len() < 100 => add_rows_below(&mut t, chosen, &Fixed),
                    3 if !removal_takes_all(&t, true) => remove_columns(&mut t),
                    4 if !removal_takes_all(&t, false) => remove_rows(&mut t),
                    5 if t.cells.len() < 100 => split_rows(&mut t, &Fixed),
                    6 if !narrow => split_columns(&mut t),
                    7 if whole => join(&mut t, &Fixed),
                    _ => continue,
                }
                refit(&mut t, &Fixed, &[]);
                done.push((tool, chosen));
                for (i, a) in t.cells.iter().enumerate() {
                    let r = a.rect;
                    assert!(r.top + 1 < r.bottom && r.left + 1 < r.right, "{table}: {r:?} after {done:?}");
                    assert_eq!(span(r, t.rect), t.rect, "{table}: {r:?} after {done:?}");
                    let other = t.cells[..i].iter().find(|b| meets(&b.rect, &r));
                    assert!(other.is_none(), "{table}: {r:?} over {other:?} after {done:?}");
                }
            }
        }
    }

    /// Until its cells are two points wide; then there is nothing left to cut.
    #[test]
    fn cut_as_narrow_as_it_goes() {
        let mut t = new_table(1, 1, Format(1), 10, &empty(), &Fixed);
        for _ in 0..6 {
            t.cells.iter_mut().for_each(|c| c.format.state = state::CHOSEN);
            split_columns(&mut t);
        }
        let edges: Vec<(i16, i16)> = t.cells.iter().map(|c| (c.rect.left, c.rect.right)).collect();
        assert_eq!(edges, (0..9).map(|n| (n, n + 2)).collect::<Vec<_>>());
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
        let layout = cell_layout(cell, &metrics, Numbers::default());
        let text = cell.story.paragraphs[0].text();
        let lines: Vec<&str> =
            layout.paragraphs[0].iter().map(|l| text[l.range.clone()].trim_end()).collect();
        assert_eq!(lines, ["B1 holds a longer text that has to", "wrap in its cell, on and on and on"]);
        // The text starts 4 points into the box (Table Style's margin), the box 3 into the cell.
        assert_eq!(layout.paragraphs[0][0].edges.get(0).1, 4.0);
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
        refit(&mut ours, &metrics, &[]);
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
        refit(&mut t, &Fixed, &[]);
        let rects: Vec<(i16, i16)> = t.cells.iter().map(|c| (c.rect.top, c.rect.bottom)).collect();
        assert_eq!(rects, [(0, 38), (0, 38), (37, 59), (37, 59)]);
        assert_eq!(t.rect.bottom, 59);
    }

    /// Amounts at a decimal stop of a cell stand below each other, with a comma or a full stop.
    #[test]
    fn amounts_in_a_cell() {
        let mut t = new_table(2, 2, Format(1), 468, &empty(), &Fixed);
        let format = CharFormat::default();
        t.cells[1].story.insert(crate::document::Position::new(0, 0), "\t1.234,50\r\t4,50\r\t4.50", &format);
        let at = crate::units::Twips::points(100);
        for p in &mut t.cells[1].story.paragraphs {
            p.format.tabs = vec![crate::format::Tab { position: at, kind: crate::format::TabKind::Decimal }];
        }
        let layout = cell_layout(&t.cells[1], &Fixed, Numbers::default());
        let on_the_stop: Vec<&str> = std::iter::zip(&t.cells[1].story.paragraphs, &layout.paragraphs)
            .map(|(p, lines)| {
                let (i, _) = lines[0].edges.iter().find(|e| e.1 == 100.0).expect("a character on the stop");
                &p.text()[i..]
            })
            .collect();
        assert_eq!(on_the_stop, [",50", ",50", ".50"]);
    }

    /// 45 pages in one cell are more than the file has numbers for: no line goes round to above the table.
    #[test]
    fn a_table_ends_where_its_numbers_do() {
        let mut t = new_table(2, 2, Format(1), 468, &empty(), &Fixed);
        t.cells[0].story.paragraphs = vec![empty(); 3000].into();
        refit(&mut t, &Fixed, &[]);
        assert_eq!(t.height(), f64::from(i16::MAX));
        assert!(t.cells.iter().all(|c| 0 <= c.rect.top && c.rect.top < c.rect.bottom), "{:?}", t.rect);
        // And back, once it has less again.
        t.cells[0].story.paragraphs.truncate(1);
        let before = [3000 * 16 + 5, 21, 21, 21];
        refit(&mut t, &Fixed, &before);
        assert!(t.cells.iter().all(|c| c.rect.top < c.rect.bottom), "{:?}", t.rect);
    }

    /// T15 fourback, copied: a cell over two rows of 34 and 35 points grows by a line and
    /// shrinks again; a row that is higher than its text keeps that height.
    #[test]
    fn rows_share_what_a_cell_over_them_needs() {
        let mut t = new_table(2, 3, Format(1), 468, &empty(), &Fixed);
        t.cells.remove(2);
        t.cells[0].rect.bottom = 43;
        let format = CharFormat::default();
        let blank = t.cells[0].story.clone();
        let bottoms = |t: &Table| [t.cells[1].rect.bottom, t.cells[2].rect.bottom, t.rect.bottom];
        let type_in = |t: &mut Table, text: &str| {
            let before = needs(t, &Fixed);
            t.cells[0].story = blank.clone();
            t.cells[0].story.insert(crate::document::Position::new(0, 0), text, &format);
            refit(t, &Fixed, &before);
        };
        type_in(&mut t, "1\r2\r3\r4");
        assert_eq!(bottoms(&t), [35, 70, 91]);
        type_in(&mut t, "1\r2\r3\r4\r5");
        assert_eq!(bottoms(&t), [42, 86, 107]);
        type_in(&mut t, "1\r2\r3\r4");
        assert_eq!(bottoms(&t), [34, 70, 91]);
        type_in(&mut t, "");
        assert_eq!(bottoms(&t), [22, 44, 65]); // T15 four
        t.cells[3].rect.bottom += 16;
        t.cells[4].rect.bottom += 16;
        refit(&mut t, &Fixed, &[]);
        assert_eq!(bottoms(&t), [22, 44, 81]);
    }

    /// Every table of the lab's documents keeps its own ruler (T7): the paragraph format record that
    /// holds at the table's record in the file is the same after WriteThen has read and written it.
    #[test]
    fn lab_table_rulers() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        fn files(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
                match entry.file_type() {
                    Ok(kind) if kind.is_dir() => files(&entry.path(), out),
                    Ok(kind) if kind.is_file() => out.push(entry.path()),
                    _ => {}
                }
            }
        }
        // The fields of the paragraph format record in force at each table's record, taken from the
        // file's bytes; the text's blocks follow each other. Before any record it is Body Style's.
        let rulers = |data: &[u8], doc: &crate::document::Document| -> Vec<Vec<u8>> {
            let body = doc.styles.get(crate::style::BODY).and_then(|s| s.para.clone()).unwrap_or_default();
            let mut now = [vec![crate::style::BODY], crate::wn_write::para_fields(&body)].concat();
            let mut out = Vec::new();
            for (_, _, text) in crate::wn::main_text_blocks(data).unwrap_or_default() {
                let mut at = 0;
                while at < text.len() {
                    let kind = text[at];
                    at += 1;
                    if !(0xfa..=0xff).contains(&kind) {
                        at += usize::from(kind == 0xf0);
                        continue;
                    }
                    let mut fields = Vec::new();
                    while at < text.len() && text[at] != 0xf7 {
                        let escaped = text[at] == 0xf0 && at + 1 < text.len();
                        fields.push(if escaped { 0xf0 | text[at + 1] & 15 } else { text[at] });
                        at += 1 + usize::from(escaped);
                    }
                    at += 1;
                    match (kind, fields.first()) {
                        (0xfc, _) => now = fields,
                        (0xfa, Some(1)) => out.push(now.clone()),
                        _ => {}
                    }
                }
            }
            out
        };
        let mut paths = Vec::new();
        ["docs", "samples", "sources"]
            .iter()
            .for_each(|d| files(&std::path::Path::new(&lab).join(d), &mut paths));
        let (mut tables, mut documents, mut own, mut failures) = (0, 0, 0, Vec::new());
        for path in paths {
            let Ok(data) = std::fs::read(&path) else { continue };
            let Ok(doc) = crate::wn2::read_any(&data) else { continue };
            let count = doc.body.paragraphs.iter().filter(|p| p.table_before.is_some()).count();
            if count == 0 {
                continue;
            }
            let (before, after) = (rulers(&data, &doc), rulers(&crate::wn_write::write(&doc, &Fixed), &doc));
            if before != after || before.len() != count {
                failures.push(format!("{}: {before:?} {after:?}", path.display()));
            }
            let differs = |p: &Paragraph| p.table_before.as_ref().is_some_and(|t| t.ruler != p.format);
            own += doc.body.paragraphs.iter().filter(|p| differs(p)).count();
            (documents, tables) = (documents + 1, tables + count);
        }
        eprintln!(
            "compared the rulers of {tables} tables in {documents} documents, {own} not like the paragraph below"
        );
        assert!(failures.is_empty(), "{} differ:\n{}", failures.len(), failures.join("\n"));
    }
}
