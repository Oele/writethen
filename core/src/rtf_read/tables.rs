//! Tables from the rows of an RTF file.

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use crate::document::{Cell, CellFormat, CellRect, Paragraph, Run, Story, Table};
use crate::format::{Alignment, CharFormat, ParaFormat, Rgb};
use crate::layout::Metrics;
use crate::of_word::OfCell;
use crate::of_word::table::{OfLine, OfPlace, OfRow, OfTable};
use crate::paginate::NOTES_GAP;
use crate::table::{INSET, line, needs, refit};

pub(crate) const MOST_COLUMNS: usize = 200;
/// The highest that a table is, in points: a WriteNow document has 16 bits for it.
pub(super) const LONGEST: i32 = i16::MAX as i32;
/// The widest, which is more than any that WriteThen has.
pub(super) const WIDEST: i32 = 30_000;

/// The narrowest a cell gets, in points: some letters of its text.
const NARROWEST: i32 = 12;
/// How far a table may reach beyond its column, in points: Word's stand out by as much as their cells
/// have room at the sides of the text.
pub(super) const BEYOND: i32 = 18;

/// What is said of a cell before its `\cellx`.
#[derive(Clone, Debug, Default)]
pub(crate) struct CellDef {
    /// Its right edge, in twips.
    pub(crate) right: i32,
    pub(crate) first_across: bool,
    pub(crate) goes_across: bool,
    pub(crate) goes_down: bool,
    pub(crate) fore: Option<Rgb>,
    pub(crate) back: Option<Rgb>,
    /// How much of the fill is `fore`, in hundredths of a percent.
    pub(crate) shade: i32,
    /// The lines at the top, right, bottom and left.
    pub(crate) borders: [Option<u8>; 4],
    /// The same lines and what else a document of Word says of it.
    pub(crate) of_word: Option<([Option<OfLine>; 4], String)>,
}

/// What is said of a row after `\trowd`.
#[derive(Clone, Debug, Default)]
pub(crate) struct RowDef {
    /// Half the space between the texts of two cells.
    pub(crate) gap: Option<i32>,
    pub(crate) left: i32,
    /// Whether the row stands in the middle of the text or at its right.
    pub(crate) alignment: Option<Alignment>,
    pub(crate) height: i32,
    /// The lines round the table and the level and upright ones between its cells.
    pub(crate) borders: [Option<u8>; 6],
    pub(crate) cells: Vec<CellDef>,
    /// What a document of Word says of the table and of the row.
    pub(crate) of_word: Option<(Arc<OfTable>, OfRow)>,
    /// How wide the table is, and where it stands, are as Word has them, though WriteThen wrote the file. It says what
    /// they are here, in points and in twips; files of before the first version say 1.
    pub(crate) like_word: [Option<i32>; 2],
}

pub(super) struct Row {
    pub(super) def: RowDef,
    pub(super) cells: Vec<Story>,
}

pub(super) enum Part {
    Table(Table),
    /// A row that fits on no page, as text.
    Text(Vec<Paragraph>),
}

/// A cell of a row, in points from the table's left edge.
#[derive(Clone)]
struct Piece {
    left: i32,
    right: i32,
    goes_down: bool,
    /// The cell below goes on with this one.
    spans: bool,
    format: CellFormat,
    paragraphs: Vec<Paragraph>,
    of_word: Option<OfCell>,
}

struct Line {
    height: i32,
    pieces: Vec<Piece>,
}

/// Makes tables of rows, in a column `width` points wide on pages that hold `window` points. They may reach `beyond`
/// that. A table stands on one page whole (T2 long), so a longer one is cut into several. `lighten` makes black text
/// white on dark cells, as other programs show it. A row that is longer than a page is one in WriteThen's own files
/// (`ours`), where somebody has made it so, and text in others. The notes to what is in it, which are so high, stand
/// on the page too.
pub(super) fn build(
    rows: Vec<Row>,
    [width, beyond, window]: [i32; 3],
    notes: &[f64],
    ours: bool,
    metrics: &dyn Metrics,
) -> Vec<Part> {
    let origin = rows.iter().map(|r| r.def.left).min().unwrap_or(0);
    let last = rows.len().saturating_sub(1);
    let mut lines: Vec<Line> =
        rows.into_iter().enumerate().map(|(i, row)| line_of(row, origin, width, i == 0, i == last)).collect();
    if !ours {
        lines.iter_mut().flat_map(|l| &mut l.pieces).for_each(Piece::lighten);
    }
    narrow(&mut lines, width, beyond);

    // What a cell over several rows needs is shared among them later.
    for i in 1..lines.len() {
        let (before, after) = lines.split_at_mut(i);
        for piece in after[0].pieces.iter().filter(|p| p.goes_down) {
            let over = before[i - 1].pieces.iter_mut().find(|p| same_place(p, piece));
            over.into_iter().for_each(|p| p.spans = true);
        }
    }

    let longest = if ours { LONGEST } else { window };
    let mut parts = Vec::new();
    let mut page: Vec<Line> = Vec::new();
    let mut used = 0;
    let (mut notes, mut notes_there) = (notes.iter(), 0.0);
    for mut line in lines {
        let need = line.pieces.iter().map(|p| need(p, metrics)).max().unwrap_or(1);
        line.height = line.height.clamp(1, (window - 1).max(1)).max(need);
        let count = line.pieces.iter().flat_map(|p| &p.paragraphs).map(|p| p.marks().notes).sum();
        let its_notes: f64 = notes.by_ref().take(count).sum();
        let gap = if count > 0 || notes_there > 0.0 { NOTES_GAP } else { 0.0 };
        let room = window - (notes_there + its_notes + gap).ceil() as i32;
        if used + line.height >= room && !page.is_empty() {
            finish(std::mem::take(&mut page), [window, longest], metrics, &mut parts);
            (used, notes_there) = (0, 0.0);
        }
        notes_there += its_notes;
        used += line.height;
        page.push(line);
    }
    finish(page, [window, longest], metrics, &mut parts);
    for (part, table) in (0..).zip(&mut parts) {
        let Part::Table(table) = table else { continue };
        for of_word in table.cells.iter_mut().filter_map(|cell| cell.of_word.as_mut()) {
            Arc::make_mut(of_word).part = part;
        }
    }
    parts
}

fn line_of(row: Row, origin: i32, width: i32, first: bool, last: bool) -> Line {
    let Row { mut def, cells } = row;
    let points = |twips: i32| (f64::from(twips) / 20.0).round() as i32;
    let count = cells.len().max(def.cells.len()).clamp(1, MOST_COLUMNS);
    // Cells without a place: next to the others, or the column shared among them.
    let (mut edge, step) = match def.cells.last() {
        Some(last) => (last.right, 1440),
        None => (def.left, width * 20 / count as i32),
    };
    while def.cells.len() < count {
        edge += step;
        def.cells.push(CellDef { right: edge, ..CellDef::default() });
    }
    // A cell without lines takes the lines of the row.
    for (i, cell) in def.cells.iter_mut().enumerate() {
        let edges = [first, i + 1 == count, last, i == 0];
        for (side, own) in cell.borders.iter_mut().enumerate() {
            *own = own.or(def.borders[if edges[side] { side } else { 4 + side % 2 }]);
        }
    }
    let height = points(def.height);
    let mut pieces: Vec<Piece> = Vec::with_capacity(count);
    let mut left = points(def.left - origin);
    let mut start = def.left - origin;
    let mut stories = cells.into_iter();
    for cell in def.cells {
        let story = stories.next();
        let right = points(cell.right - origin);
        let sides = [std::mem::replace(&mut start, cell.right - origin), cell.right - origin];
        let borders = cell.borders.map(|b| [b.unwrap_or(line::NONE), 0]);
        if let Some(before) = pieces.last_mut().filter(|_| cell.goes_across && !cell.first_across) {
            before.right = before.right.max(right);
            before.format.borders[1] = borders[1];
            before.paragraphs.extend(story.into_iter().flat_map(worthy));
            before.of_word.iter_mut().for_each(|of_word| of_word.place.sides[1] = sides[1]);
            left = before.right;
            continue;
        }
        // In WriteThen's own files a cell is as narrow as somebody has made it.
        let narrowest = if width < WIDEST { NARROWEST } else { 1 };
        let right = right.max(left + narrowest);
        let mut paragraphs = story.map(|s| s.paragraphs).unwrap_or_default();
        if paragraphs.is_empty() {
            paragraphs.push(empty(pieces.last()));
        }
        let format = CellFormat { fill: fill(&cell), borders, ..CellFormat::default() };
        let of_word = def.of_word.clone().zip(cell.of_word).map(|((table, row), (lines, more))| OfCell {
            table,
            part: 0,
            goes_on: false,
            row,
            place: OfPlace { sides, ..OfPlace::default() },
            lines,
            lines_here: [[0; 2]; 4],
            height_here: 0,
            more,
        });
        pieces.push(Piece {
            left,
            right,
            goes_down: cell.goes_down,
            spans: false,
            format,
            paragraphs: paragraphs.into_vec(),
            of_word,
        });
        left = right;
    }
    Line { height, pieces }
}

/// The paragraphs of a cell that is joined to another, unless it is empty or has only the numbers and bullets of a list.
fn worthy(story: Story) -> Vec<Paragraph> {
    let is_label = |run: &Run| run.of_word.as_ref().is_some_and(|of| of.label.is_some());
    if story.paragraphs.iter().all(|p| p.runs().iter().all(|run| run.len == 0 || is_label(run))) {
        Vec::new()
    } else {
        story.paragraphs.into_vec()
    }
}

/// An empty paragraph for a cell that has none.
fn empty(beside: Option<&Piece>) -> Paragraph {
    let like = beside.and_then(|p| p.paragraphs.first());
    let (chars, format) = like.map(|p| (p.format_at(0).clone(), p.format.clone())).unwrap_or_default();
    Paragraph::new("", chars, format)
}

/// The colour of a cell.
pub(crate) fn fill(cell: &CellDef) -> Rgb {
    if (cell.fore, cell.back) == (None, None) {
        // WriteNow has fifteen greys: a quarter is 0xbbbb, a half 0x8888 (RT2 borders).
        let grey = ((15 * (10_000 - cell.shade) + 5000) / 10_000) as u16 * 0x1111;
        return Rgb { red: grey, green: grey, blue: grey };
    }
    let (fore, back) = (cell.fore.unwrap_or(Rgb::BLACK), cell.back.unwrap_or(Rgb::WHITE));
    let mix = |fore: u16, back: u16| {
        let part = f64::from(cell.shade) / 10_000.0;
        (f64::from(fore) * part + f64::from(back) * (1.0 - part)).round() as u16
    };
    Rgb { red: mix(fore.red, back.red), green: mix(fore.green, back.green), blue: mix(fore.blue, back.blue) }
}

impl Piece {
    fn lighten(&mut self) {
        if !dark(self.format.fill) {
            return;
        }
        for p in &mut self.paragraphs {
            p.change_format_on(0, |f| match f.color {
                Rgb::BLACK => CharFormat { color: Rgb::WHITE, ..f.clone() },
                _ => f.clone(),
            });
        }
    }
}

/// Whether black text cannot be read on it.
fn dark(fill: Rgb) -> bool {
    let [red, green, blue] = [fill.red, fill.green, fill.blue].map(f64::from);
    0.3 * red + 0.6 * green + 0.1 * blue < f64::from(u16::MAX) * 0.2
}

/// Makes a table that reaches as far beyond its column as wide as that.
fn narrow(lines: &mut [Line], width: i32, beyond: i32) {
    let right = lines.iter().flat_map(|l| &l.pieces).map(|p| p.right).max().unwrap_or(0);
    if right < width + beyond {
        return;
    }
    let most = (width - 1).max(1);
    for line in lines {
        let mut left = i32::MIN;
        for p in &mut line.pieces {
            let to = |x: i32| (f64::from(x) * f64::from(most) / f64::from(right)).round() as i32;
            p.left = to(p.left).max(left);
            p.right = to(p.right).max(p.left + 2 * INSET as i32 + 1);
            left = p.right;
        }
    }
}

fn same_place(a: &Piece, b: &Piece) -> bool {
    (a.left - b.left).abs() <= 2 && (a.right - b.right).abs() <= 2
}

/// The height a cell that is no part of one above needs, from line to line.
fn need(piece: &Piece, metrics: &dyn Metrics) -> i32 {
    if piece.goes_down || piece.spans {
        return 1;
    }
    let cell = cell(piece.clone(), 0, 1);
    let (ruler, format, rect) = (ParaFormat::default(), cell.format.clone(), cell.rect);
    needs(&Table { ruler, format, rect, cells: vec![cell] }, metrics)[0]
}

fn cell(piece: Piece, top: i32, height: i32) -> Cell {
    let Piece { left, right, format, mut paragraphs, of_word, .. } = piece;
    end_story(&mut paragraphs);
    let rect = CellRect {
        top: top as i16,
        left: left as i16,
        bottom: (top + height + 1) as i16,
        right: (right + 1) as i16,
    };
    Cell { format, rect, story: Story::new(paragraphs), of_word: of_word.map(Arc::new) }
}

/// All paragraphs of a story but the last have a mark.
fn end_story(paragraphs: &mut [Paragraph]) {
    if let Some((last, others)) = paragraphs.split_last_mut() {
        others.iter_mut().for_each(Paragraph::end_with_mark);
        last.mark = None;
    }
}

/// Makes one table of the rows, or more if they take more than a page. One row can be as high as `longest`.
fn finish(mut lines: Vec<Line>, [window, longest]: [i32; 2], metrics: &dyn Metrics, parts: &mut Vec<Part>) {
    if lines.is_empty() {
        return;
    }
    let most = if lines.len() > 1 { window } else { longest };
    if let Some(table) = table(&lines, most, metrics) {
        return parts.push(Part::Table(table));
    }
    if lines.len() > 1 {
        let rest = lines.split_off(lines.len() / 2);
        finish(lines, [window, longest], metrics, parts);
        return finish(rest, [window, longest], metrics, parts);
    }
    let pieces = lines.into_iter().flat_map(|l| l.pieces);
    let mut text: Vec<Paragraph> = pieces.flat_map(|p| p.paragraphs).collect();
    text.iter_mut().for_each(Paragraph::end_with_mark);
    parts.push(Part::Text(text));
}

/// One table; None if it is higher than a page.
fn table(lines: &[Line], window: i32, metrics: &dyn Metrics) -> Option<Table> {
    let mut cells: Vec<Cell> = Vec::new();
    // The cells of the row above, which may go on: their places in `cells`.
    let mut above: Vec<usize> = Vec::new();
    let mut top = 0;
    for line in lines {
        let mut here = Vec::with_capacity(line.pieces.len());
        for piece in &line.pieces {
            let near = |a: i16, b: i32| (i32::from(a) - b).abs() <= 2;
            let same = |r: &CellRect| near(r.left, piece.left) && near(r.right, piece.right + 1);
            let over = above.iter().copied().find(|&i| piece.goes_down && same(&cells[i].rect));
            let Some(i) = over else {
                here.push(cells.len());
                let mut new = cell(piece.clone(), top, line.height);
                if let Some(of_word) = &mut new.of_word {
                    Arc::make_mut(of_word).goes_on = piece.goes_down;
                }
                cells.push(new);
                continue;
            };
            here.push(i);
            cells[i].rect.bottom = (top + line.height + 1) as i16;
            cells[i].format.borders[2] = piece.format.borders[2];
            if let (Some(all), Some(last)) = (&mut cells[i].of_word, &piece.of_word) {
                Arc::make_mut(all).lines[2] = last.lines[2];
            }
            let all = &mut cells[i].story.paragraphs;
            all.extend(worthy(Story::new(piece.paragraphs.clone())));
            end_story(all);
        }
        above = here;
        top += line.height;
    }
    let format = CellFormat { borders: [[0, 0]; 4], ..CellFormat::default() };
    let mut table = Table { ruler: ParaFormat::default(), format, rect: CellRect::default(), cells };
    if top >= window || needs(&table, metrics).into_iter().any(|n| n >= window) {
        return None;
    }
    refit(&mut table, metrics, &[]);
    table.cells.sort_by_key(|c| (c.rect.top, c.rect.left));
    table.rect.right = table.cells.iter().map(|c| c.rect.right).max().unwrap_or(0);
    table.rect.bottom = table.cells.iter().map(|c| c.rect.bottom).max().unwrap_or(0);
    share_lines(&mut table);
    let ends: BTreeSet<i16> = table.cells.iter().flat_map(|c| [c.rect.top, c.rect.bottom - 1]).collect();
    for cell in &mut table.cells {
        let Some(of_word) = cell.of_word.as_mut().map(Arc::make_mut) else { continue };
        of_word.lines_here = cell.format.borders;
        of_word.place.sides_here = [cell.rect.left, cell.rect.right];
        let next = ends.range(cell.rect.top + 1..).next();
        of_word.height_here = next.map_or(0, |next| i32::from(next - cell.rect.top));
    }
    (i32::from(table.rect.bottom) <= window).then_some(table)
}

/// Two cells that both have a thick, double or hairline between them have half of it each (T4c).
fn share_lines(table: &mut Table) {
    let mut starting: HashMap<(bool, i16), Vec<usize>> = HashMap::new();
    for (i, c) in table.cells.iter().enumerate() {
        starting.entry((true, c.rect.top)).or_default().push(i);
        starting.entry((false, c.rect.left)).or_default().push(i);
    }
    for i in 0..table.cells.len() {
        let own = table.cells[i].rect;
        for (level, side, at) in [(true, 2, own.bottom - 1), (false, 1, own.right - 1)] {
            let style = table.cells[i].format.borders[side][0];
            if !matches!(style, line::HAIRLINE | line::THICK | line::DOUBLE) {
                continue;
            }
            let mut shared = false;
            for &k in starting.get(&(level, at)).into_iter().flatten() {
                let other = table.cells[k].rect;
                let meets = if level {
                    other.left < own.right - 1 && own.left < other.right - 1
                } else {
                    other.top < own.bottom - 1 && own.top < other.bottom - 1
                };
                let theirs = &mut table.cells[k].format.borders[(side + 2) % 4][0];
                if meets && *theirs == style {
                    *theirs = line::inside(style);
                    shared = true;
                }
            }
            if shared {
                table.cells[i].format.borders[side][0] = line::inside(style);
            }
        }
    }
}
