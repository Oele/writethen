//! What the cells of a table have of their Word file, and what goes back for as long as nobody has changed it here.
//!
//! WriteNow's tables have lines in a few widths, all in black, the same room round the text in every cell and no page
//! end within them. So the file's own words for that are kept with each cell, beside what they have become.

use std::fmt::Write;
use std::sync::Arc;

use crate::format::ParaFormat;
use crate::units::Twips;

/// What is the same in all of a table's cells.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub(crate) struct OfTable {
    /// Which one of the file it is.
    pub(crate) number: i32,
    /// The room between a cell's lines and its text: at the top, the right, the bottom and the left.
    pub(crate) room: [i32; 4],
    /// Its columns become wider with what is typed in them.
    pub(crate) grows: bool,
    /// What is told of it to those who cannot see it, as a `w:tblPr` ends with.
    pub(crate) about: String,
    /// Where it stands beside the text, as a `w:tblPr` begins with. Here it is between two paragraphs.
    pub(crate) floats: String,
}

/// A margin that no ruler has.
const NOWHERE: i32 = 1_000_000;

/// Where a cell and its table are in the file, in twips, and what that has become here: nothing by default.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct OfPlace {
    /// Its left and right side, from the left one of the table.
    pub(crate) sides: [i32; 2],
    pub(crate) sides_here: [i16; 2],
    /// How far the table is from the margin of the text.
    pub(crate) indent: i32,
    pub(crate) ruler_here: [i32; 4],
}

impl Default for OfPlace {
    fn default() -> OfPlace {
        OfPlace { sides: [0; 2], sides_here: [0; 2], indent: 0, ruler_here: [NOWHERE; 4] }
    }
}

impl OfPlace {
    /// What decides where a table with this ruler stands.
    pub(crate) fn of(ruler: &ParaFormat) -> [i32; 4] {
        [ruler.alignment as i32, ruler.left_margin.0, ruler.first_line.0, ruler.right_margin.0]
    }

    /// In the copy for after a crash a ruler has whole points: this makes it what it was.
    pub(super) fn right(&self, ruler: &mut ParaFormat) {
        let is_near = |(a, b): (i32, i32)| (a - b).abs() < Twips::points(1).0;
        if OfPlace::of(ruler).into_iter().zip(self.ruler_here).all(is_near) {
            let [_, left, first, right] = self.ruler_here.map(Twips);
            (ruler.left_margin, ruler.first_line, ruler.right_margin) = (left, first, right);
        }
    }
}

/// What the file says of a row.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(crate) struct OfRow {
    /// Its height, and whether that is so exactly or at least.
    pub(crate) height: Option<(i32, bool)>,
    /// No page ends within it.
    pub(crate) whole: bool,
    /// It stands on each page that the table is on.
    pub(crate) heads: bool,
}

/// One of the lines round a cell: its kind, its width in eighths of a point, and its colour if it has one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct OfLine {
    pub(crate) kind: &'static str,
    pub(crate) width: u16,
    pub(crate) color: Option<[u8; 3]>,
}

impl OfLine {
    /// The kinds that a line in text can have; the others are pictures, for round a page.
    const KINDS: [&str; 27] = [
        "nil",
        "none",
        "single",
        "thick",
        "double",
        "dotted",
        "dashed",
        "dotDash",
        "dotDotDash",
        "triple",
        "thinThickSmallGap",
        "thickThinSmallGap",
        "thinThickThinSmallGap",
        "thinThickMediumGap",
        "thickThinMediumGap",
        "thinThickThinMediumGap",
        "thinThickLargeGap",
        "thickThinLargeGap",
        "thinThickThinLargeGap",
        "wave",
        "doubleWave",
        "dashSmallGap",
        "dashDotStroked",
        "threeDEmboss",
        "threeDEngrave",
        "outset",
        "inset",
    ];

    pub(crate) fn kind(name: &str) -> &'static str {
        OfLine::KINDS.into_iter().find(|kind| *kind == name).unwrap_or("single")
    }
}

/// What a cell has of its file.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct OfCell {
    pub(crate) table: Arc<OfTable>,
    /// A table that is longer than a page is several here: which one of them this is in.
    pub(crate) part: i32,
    /// It goes on from the one before, whose last cell it is a part of.
    pub(crate) goes_on: bool,
    pub(crate) row: OfRow,
    pub(crate) place: OfPlace,
    /// At the top, the right, the bottom and the left.
    pub(crate) lines: [Option<OfLine>; 4],
    /// What these have become here, and how high the row was then.
    pub(crate) lines_here: [[u8; 2]; 4],
    pub(crate) height_here: i32,
    /// Where its text stands, and what else belongs to the end of a `w:tcPr`.
    pub(crate) more: String,
}

/// Between two things that are said of a cell.
const NEXT: char = '\t';

impl OfCell {
    /// As the copy for after a crash has it, in a line of text.
    pub(crate) fn write(&self, out: &mut String) {
        let OfTable { number, room, grows, about, floats } = &*self.table;
        let OfPlace { sides, sides_here, indent, ruler_here } = self.place;
        let (height, exact) = self.row.height.unwrap_or((-1, false));
        let flags = [*grows, self.goes_on, exact, self.row.whole, self.row.heads].map(i32::from);
        let numbers = [*number, self.part, height, self.height_here];
        let here = self.lines_here.iter().flatten().map(|n| i32::from(*n));
        let place = sides.into_iter().chain(sides_here.map(i32::from)).chain([indent]).chain(ruler_here);
        for n in numbers.into_iter().chain(*room).chain(flags).chain(place).chain(here) {
            write!(out, "{n}{NEXT}").unwrap();
        }
        for line in &self.lines {
            if let Some(OfLine { kind, width, color }) = line {
                write!(out, "{kind} {width}").unwrap();
                color.iter().flatten().for_each(|part| write!(out, " {part}").unwrap());
            }
            out.push(NEXT);
        }
        write!(out, "{about}{NEXT}{floats}{NEXT}{}", self.more).unwrap();
    }

    pub(crate) fn read(line: &str) -> Option<OfCell> {
        let mut parts = line.splitn(37, NEXT);
        let mut numbers = [0; 30];
        for n in &mut numbers {
            *n = parts.next()?.parse().ok()?;
        }
        let [number, part, height, height_here, r0, r1, r2, r3, rest @ ..] = numbers;
        let [grows, goes_on, exact, whole, heads, rest @ ..] = rest;
        let [left, right, left_here, right_here, indent, a, b, c, d, here @ ..] = rest;
        let mut lines = [None; 4];
        for line in &mut lines {
            let mut words = parts.next()?.split(' ');
            let kind = words.next().filter(|kind| !kind.is_empty()).map(OfLine::kind);
            let width = words.next().and_then(|n| n.parse().ok()).unwrap_or(0);
            let color: Vec<u8> = words.filter_map(|n| n.parse().ok()).collect();
            *line = kind.map(|kind| OfLine { kind, width, color: color.try_into().ok() });
        }
        let [about, floats] = [parts.next()?, parts.next()?].map(str::to_owned);
        Some(OfCell {
            table: Arc::new(OfTable { number, room: [r0, r1, r2, r3], grows: grows != 0, about, floats }),
            part,
            goes_on: goes_on != 0,
            row: OfRow {
                height: (height >= 0).then_some((height, exact != 0)),
                whole: whole != 0,
                heads: heads != 0,
            },
            place: OfPlace {
                sides: [left, right],
                sides_here: [left_here, right_here].map(|n| n as i16),
                indent,
                ruler_here: [a, b, c, d],
            },
            lines,
            lines_here: std::array::from_fn(|side| [2 * side, 2 * side + 1].map(|at| here[at] as u8)),
            height_here,
            more: parts.next()?.to_owned(),
        })
    }
}
