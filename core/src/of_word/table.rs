//! What the cells of a table have of their Word file, and what goes back for as long as nobody has changed it here.
//!
//! WriteNow's tables have lines in a few widths, all in black, the same room round the text in every cell and no page
//! end within them. So the file's own words for that are kept with each cell, beside what they have become.

use std::fmt::Write;
use std::sync::Arc;

/// What is the same in all of a table's cells.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub(crate) struct OfTable {
    /// Which one of the file it is.
    pub(crate) number: i32,
    /// The room between a cell's lines and its text: at the top, the right, the bottom and the left.
    pub(crate) room: [i32; 4],
    /// Its columns become wider with what is typed in them.
    pub(crate) grows: bool,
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
        let OfTable { number, room, grows } = &*self.table;
        let (height, exact) = self.row.height.unwrap_or((-1, false));
        let flags = [*grows, self.goes_on, exact, self.row.whole, self.row.heads].map(i32::from);
        let numbers = [*number, self.part, height, self.height_here];
        let here = self.lines_here.iter().flatten().map(|n| i32::from(*n));
        for n in numbers.into_iter().chain(*room).chain(flags).chain(here) {
            write!(out, "{n}{NEXT}").unwrap();
        }
        for line in &self.lines {
            if let Some(OfLine { kind, width, color }) = line {
                write!(out, "{kind} {width}").unwrap();
                color.iter().flatten().for_each(|part| write!(out, " {part}").unwrap());
            }
            out.push(NEXT);
        }
        out.push_str(&self.more);
    }

    pub(crate) fn read(line: &str) -> Option<OfCell> {
        let mut parts = line.splitn(26, NEXT);
        let mut numbers = [0; 21];
        for n in &mut numbers {
            *n = parts.next()?.parse().ok()?;
        }
        let [number, part, height, height_here, r0, r1, r2, r3, rest @ ..] = numbers;
        let [grows, goes_on, exact, whole, heads, here @ ..] = rest;
        let mut lines = [None; 4];
        for line in &mut lines {
            let mut words = parts.next()?.split(' ');
            let kind = words.next().filter(|kind| !kind.is_empty()).map(OfLine::kind);
            let width = words.next().and_then(|n| n.parse().ok()).unwrap_or(0);
            let color: Vec<u8> = words.filter_map(|n| n.parse().ok()).collect();
            *line = kind.map(|kind| OfLine { kind, width, color: color.try_into().ok() });
        }
        Some(OfCell {
            table: Arc::new(OfTable { number, room: [r0, r1, r2, r3], grows: grows != 0 }),
            part,
            goes_on: goes_on != 0,
            row: OfRow {
                height: (height >= 0).then_some((height, exact != 0)),
                whole: whole != 0,
                heads: heads != 0,
            },
            lines,
            lines_here: std::array::from_fn(|side| [2 * side, 2 * side + 1].map(|at| here[at] as u8)),
            height_here,
            more: parts.next()?.to_owned(),
        })
    }
}
