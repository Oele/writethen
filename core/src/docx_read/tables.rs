//! Tables of a .docx (ECMA-376 part 1, 17.4): where their cells stand, and the lines, fills and looks that these
//! get from the table's style (17.7.6), from the table and from what they say themselves.
//!
//! Word keeps the lines and fills of a whole table, of its first row, of every second row and so on apart. Here
//! each cell gets its own, as RTF has it, whose tables these become.

use std::collections::HashMap;
use std::fmt::Write;
use std::rc::Rc;
use std::sync::Arc;

use super::{Names, Words, on, para_words, twips};
use crate::docx::xml::{Element, Event, Node, Ns, Xml, escape};
use crate::docx::{BESIDE_TEXT, OWN_ROOM};
use crate::format::{Alignment, Rgb};
use crate::of_word::table::{OfLine, OfRow, OfTable};
use crate::rtf_read::tables::{CellDef, MOST_COLUMNS, RowDef};
use crate::table::line;

/// How far a style that is based on others is followed.
const DEEPEST: usize = 12;
/// The room between a cell's side and its text without a word on it, in twips (17.4.42).
const MARGIN: i32 = 115;
/// The narrowest column that is made up for one that has no width.
const NARROWEST: i32 = 360;

/// The parts of a table that a style can have looks for. Of two that a cell is in, the later one counts.
const REGIONS: [&str; 13] = [
    "wholeTable",
    "band1Vert",
    "band2Vert",
    "band1Horz",
    "band2Horz",
    "firstCol",
    "lastCol",
    "firstRow",
    "lastRow",
    "neCell",
    "nwCell",
    "seCell",
    "swCell",
];

/// A fill: so many hundredths of a percent of one colour on another.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Fill {
    fore: Option<Rgb>,
    back: Option<Rgb>,
    shade: i32,
}

/// One of WriteNow's lines, and what it is in the file.
type Line = (u8, OfLine);

/// Lines at the top, right, bottom and left, and the level and upright ones between cells.
type Lines = [Option<Line>; 6];

/// What a style says of a part of a table.
#[derive(Clone, Debug, Default)]
struct Look {
    lines: Lines,
    fill: Option<Fill>,
    stands: Option<&'static str>,
    /// Of the text and its paragraphs.
    text: Words,
}

#[derive(Clone, Debug, Default)]
struct Style {
    looks: [Look; REGIONS.len()],
    /// How many rows and columns make a band.
    bands: [Option<usize>; 2],
    /// The room in the cells above, at the right of, below and at the left of the text.
    room: [Option<i32>; 4],
    indent: Option<i32>,
    is_fixed: Option<bool>,
    alignment: Option<Alignment>,
}

/// The styles of tables, each with the one that it is based on.
#[derive(Default)]
pub(super) struct TableStyles {
    known: HashMap<String, (Option<String>, Style)>,
    /// That of a table which names none.
    default: Option<String>,
}

impl TableStyles {
    /// Takes a `w:style` of a table.
    pub(super) fn add(&mut self, id: &str, node: &Node, names: &mut Names) {
        let mut style = Style::default();
        let props = |node: &Node, names: &mut Names| {
            let mut text = node.child("rPr").map(|n| names.run_words(n)).unwrap_or_default();
            text.extend(node.child("pPr").map(para_words).unwrap_or_default());
            text
        };
        if let Some(table) = node.child("tblPr") {
            style.looks[0].lines = lines(table.child("tblBorders"));
            style.looks[0].fill = table.child("shd").map(fill);
            style.room = room(table.child("tblCellMar"));
            style.is_fixed = is_fixed(table);
            style.indent = indent(table);
            style.alignment = alignment(table);
            let band = |name: &str| table.child(name)?.val()?.parse().ok().filter(|&n| n > 0);
            style.bands = [band("tblStyleRowBandSize"), band("tblStyleColBandSize")];
        }
        if let Some(cell) = node.child("tcPr") {
            style.looks[0].fill = cell.child("shd").map(fill).or(style.looks[0].fill);
            style.looks[0].stands = stands(cell);
        }
        style.looks[0].text = props(node, names);
        for part in node.children.iter().filter(|n| n.is(Ns::W, "tblStylePr")) {
            let Some(k) = part.get("type").and_then(|of| REGIONS.iter().position(|r| *r == of)) else {
                continue;
            };
            let look = &mut style.looks[k];
            for (of, borders) in [("tblPr", "tblBorders"), ("tcPr", "tcBorders")] {
                let Some(of) = part.child(of) else { continue };
                put_over(&mut look.lines, &lines(of.child(borders)));
                look.fill = of.child("shd").map(fill).or(look.fill);
                look.stands = stands(of).or(look.stands);
            }
            look.text.extend(props(part, names));
        }
        if node.get("default").is_some_and(|v| matches!(v, "1" | "true" | "on")) {
            self.default = Some(id.to_owned());
        }
        let based_on = node.child("basedOn").and_then(|n| n.val()).map(str::to_owned);
        self.known.insert(id.to_owned(), (based_on, style));
    }

    /// A style with all that it has from those it is based on.
    fn whole(&self, id: Option<&str>) -> Style {
        let mut chain = Vec::new();
        let mut next = id.or(self.default.as_deref());
        while let Some((based_on, style)) =
            next.and_then(|id| self.known.get(id)).filter(|_| chain.len() < DEEPEST)
        {
            chain.push(style);
            next = based_on.as_deref();
        }
        let mut whole = Style::default();
        for style in chain.into_iter().rev() {
            for (look, over) in whole.looks.iter_mut().zip(&style.looks) {
                put_over(&mut look.lines, &over.lines);
                look.fill = over.fill.or(look.fill);
                look.stands = over.stands.or(look.stands);
                look.text.extend(&over.text);
            }
            whole.bands = [0, 1].map(|k| style.bands[k].or(whole.bands[k]));
            whole.room = [0, 1, 2, 3].map(|side| style.room[side].or(whole.room[side]));
            whole.is_fixed = style.is_fixed.or(whole.is_fixed);
            whole.indent = style.indent.or(whole.indent);
            whole.alignment = style.alignment.or(whole.alignment);
        }
        whole
    }
}

fn put_over(lines: &mut Lines, over: &Lines) {
    lines.iter_mut().zip(over).for_each(|(line, over)| *line = over.or(*line));
}

/// The lines in a `w:tblBorders` or `w:tcBorders`.
fn lines(node: Option<&Node>) -> Lines {
    let Some(node) = node else { return Lines::default() };
    let line = |names: [&str; 2]| names.iter().find_map(|name| node.child(name)).and_then(|n| line_of(n));
    [["top"; 2], ["right", "end"], ["bottom"; 2], ["left", "start"], ["insideH"; 2], ["insideV"; 2]].map(line)
}

/// WriteNow's line that is nearest to one of Word's, whose width is in eighths of a point.
fn line_of(node: &Element) -> Option<Line> {
    let width = node.get("sz").and_then(|n| n.parse().ok()).unwrap_or(4);
    let kind = OfLine::kind(node.val()?);
    let color = node.get("color").filter(|c| c.len() == 6).and_then(|c| u32::from_str_radix(c, 16).ok());
    let color = color.map(|c| [c >> 16, c >> 8, c].map(|part| part as u8));
    let here = match kind {
        "nil" | "none" => line::NONE,
        "thick" => line::THICK,
        "single" => match width {
            1..=3 => line::HAIRLINE,
            12.. => line::THICK,
            _ => line::SINGLE,
        },
        "dotted" | "dashed" | "dotDash" | "dotDotDash" | "dashSmallGap" | "dashDotStroked" => line::DOTTED,
        "double" | "triple" | "doubleWave" => line::DOUBLE,
        thin if thin.starts_with("thin") || thin.starts_with("thick") => line::DOUBLE,
        _ => line::SINGLE,
    };
    Some((here, OfLine { kind, width, color }))
}

fn fill(node: &Node) -> Fill {
    let color = |name: &str| {
        let value = node.get(name)?;
        let part = |at: usize| u16::from_str_radix(value.get(at..at + 2)?, 16).ok().map(|n| n * 257);
        Some(Rgb { red: part(0)?, green: part(2)?, blue: part(4)? })
    };
    let shade = match node.val().unwrap_or("clear") {
        "clear" | "nil" => 0,
        "solid" => 10_000,
        "pct12" => 1250,
        "pct37" => 3750,
        "pct62" => 6250,
        "pct87" => 8750,
        // Stripes, of which WriteNow has none.
        thin if thin.starts_with("thin") => 2500,
        other => other.strip_prefix("pct").and_then(|n| n.parse::<i32>().ok()).map_or(5000, |n| n * 100),
    };
    let back = color("fill").or((shade == 0).then_some(Rgb::WHITE));
    Fill { fore: color("color"), back, shade: shade.clamp(0, 10_000) }
}

/// The room in cells between the lines and the text, of a `w:tblCellMar` or `w:tcMar`.
fn room(node: Option<&Node>) -> [Option<i32>; 4] {
    let side = |names: [&str; 2]| {
        let side = names.iter().find_map(|name| node?.child(name))?;
        width(side, 0).or(Some(0))
    };
    [["top"; 2], ["right", "end"], ["bottom"; 2], ["left", "start"]].map(side)
}

/// How far a table stands to the right. As a part of something else it does not count, but Google Docs writes it so.
fn indent(node: &Node) -> Option<i32> {
    let indent = node.child("tblInd").filter(|n| matches!(n.get("type"), None | Some("dxa")))?;
    twips(indent.get("w")?)
}

/// Whether the columns of a table stay as wide as they are.
fn is_fixed(node: &Node) -> Option<bool> {
    Some(node.child("tblLayout")?.get("type") == Some("fixed"))
}

/// Where the text stands in the height of a cell, by a `w:tcPr`.
fn stands(node: &Node) -> Option<&'static str> {
    let val = node.child("vAlign")?.val()?;
    ["top", "center", "bottom", "both"].into_iter().find(|word| *word == val)
}

/// What a `w:tcPr` ends with, which is not seen here: which way the text runs, and what is behind [`stands`].
fn end_of_cell(node: &Node) -> [String; 2] {
    let mut out = String::new();
    let is_on = |name: &str| node.child(name).is_some_and(|n| on(n));
    if is_on("noWrap") {
        out.push_str("<w:noWrap/>");
    }
    let room = room(node.child("tcMar"));
    if room != [None; 4] {
        out.push_str("<w:tcMar>");
        for (name, side) in [("top", 0), ("left", 3), ("bottom", 2), ("right", 1)] {
            if let Some(room) = room[side] {
                write!(out, "<w:{name} w:w=\"{room}\" w:type=\"dxa\"/>").unwrap();
            }
        }
        out.push_str("</w:tcMar>");
    }
    const WAYS: [&str; 10] = ["btLr", "tbRl", "lrTbV", "tbRlV", "tbLrV", "rl", "lr", "tbV", "rlV", "lrV"];
    if let Some(way) = node.child("textDirection").and_then(|n| n.val()).filter(|way| WAYS.contains(way)) {
        write!(out, "<w:textDirection w:val=\"{way}\"/>").unwrap();
    }
    if is_on("tcFitText") {
        out.push_str("<w:tcFitText/>");
    }
    [out, if is_on("hideMark") { "<w:hideMark/>".to_owned() } else { String::new() }]
}

fn alignment(node: &Node) -> Option<Alignment> {
    Some(match node.child("jc")?.val()? {
        "center" => Alignment::Center,
        "right" | "end" => Alignment::Right,
        _ => Alignment::Left,
    })
}

/// A width in twips; `whole` is what a percentage is one of. None if it is up to the program.
fn width(node: &Element, whole: i32) -> Option<i32> {
    let value = node.get("w")?.trim();
    let part = |n: f64, of: f64| (n / of * f64::from(whole)).clamp(0.0, 1e6) as i32;
    let width = match (node.get("type"), value.strip_suffix('%')) {
        (Some("auto" | "nil"), _) => return None,
        (_, Some(n)) => part(n.trim().parse().ok()?, 100.0),
        // Fiftieths of a percent.
        (Some("pct"), None) => part(value.parse().ok()?, 5000.0),
        _ => twips(value)?,
    };
    (width > 0).then_some(width)
}

/// What a cell says itself.
#[derive(Default)]
struct RawCell {
    span: usize,
    width: Option<i32>,
    goes_down: bool,
    /// The older way to join cells, each of which is still there: whether this is the first.
    across: Option<bool>,
    lines: Lines,
    fill: Option<Fill>,
    stands: Option<&'static str>,
    more: [String; 2],
}

#[derive(Default)]
struct RawRow {
    before: usize,
    height: i32,
    /// It is a height that the row has at least.
    at_least: bool,
    whole: bool,
    heads: bool,
    gone: bool,
    alignment: Option<Alignment>,
    lines: Lines,
    cells: Vec<RawCell>,
}

/// A row whose text is yet to come.
#[derive(Default)]
pub(super) struct Row {
    pub(super) def: RowDef,
    /// What the table says of the text in each cell.
    pub(super) looks: Vec<Rc<Words>>,
    /// A tracked change took it out.
    pub(super) gone: bool,
}

/// A table whose text is yet to come.
#[derive(Default)]
pub(super) struct Table {
    pub(super) rows: std::vec::IntoIter<Row>,
    /// The row that is being read, and how many of its cells have begun.
    pub(super) row: Row,
    pub(super) cells: usize,
    /// It starts a page, as its first paragraph says.
    pub(super) new_page: bool,
}

/// Looks through a table that has just started, up to its end. Its column is `column` twips wide; tables of `old`
/// documents, before Word 2013, stand out at the left by the room in their cells. `ours`: WriteThen wrote it.
/// `number` is which one of the file it is.
pub(super) fn plan(
    mut xml: Xml,
    styles: &TableStyles,
    column: i32,
    [old, ours]: [bool; 2],
    number: i32,
) -> Table {
    let mut grid: Vec<i32> = Vec::new();
    let mut rows: Vec<RawRow> = Vec::new();
    let mut new_page = false;
    let [mut about, mut floats] = [const { String::new() }; 2];
    let mut like_word = [None; 2];
    let mut style = styles.whole(None);
    let mut own = Style::default();
    let (mut wanted, mut look) = (None, [false, false, false, false, true, true]);
    each(&mut xml, |xml, e| match e.name {
        "tblPr" => {
            let node = xml.node(e);
            if let Some(id) = node.child("tblStyle").and_then(|n| n.val()) {
                style = styles.whole(Some(id));
            }
            own.looks[0].lines = lines(node.child("tblBorders"));
            own.looks[0].fill = node.child("shd").map(fill);
            own.room = room(node.child("tblCellMar"));
            own.is_fixed = is_fixed(&node);
            own.indent = indent(&node);
            own.alignment = alignment(&node);
            for name in ["tblCaption", "tblDescription"] {
                if let Some(text) = node.child(name).and_then(|n| n.val()).filter(|v| !v.trim().is_empty()) {
                    write!(about, "<w:{name} w:val=\"").unwrap();
                    escape(text, &mut about);
                    about.push_str("\"/>");
                }
            }
            for name in ["tblpPr", "tblOverlap"] {
                if let Some(node) = node.child(name) {
                    super::lists::element(node, &[], &mut floats);
                }
            }
            like_word = ["tblW", "tblInd"]
                .map(|name| node.child(name).and_then(|n| n.get_in(Ns::Own, "word")?.parse().ok()));
            wanted = node.child("tblW").and_then(|n| width(n, column));
            look = node.child("tblLook").map_or(look, |n| which(n));
        }
        "tblGrid" => {
            let node = xml.node(e);
            let columns = node.children.iter().filter(|n| n.is(Ns::W, "gridCol"));
            grid = columns.map(|n| n.get("w").and_then(twips).unwrap_or(0).max(0)).collect();
        }
        "tr" => {
            let first = rows.is_empty();
            rows.push(raw_row(xml, column, first.then_some(&mut new_page)));
        }
        // One that is in no cell is out of place.
        "tbl" => xml.skip(),
        _ => {}
    });

    let edges = edges(grid, &rows, wanted, column);
    let count = edges.len() - 1;
    let last = rows.len().saturating_sub(1);
    let room = [(0, 0), (1, MARGIN), (2, 0), (3, MARGIN)]
        .map(|(side, usual)| own.room[side].or(style.room[side]).unwrap_or(usual));
    let margin = room[3];
    // One that WriteThen made, with the room that all of its cells have, and rows that a page keeps whole.
    let are_own = rows.iter().all(|row| row.whole && !row.heads);
    let is_own = ours && room[1..] == OWN_ROOM && about.is_empty() && like_word == [None; 2] && are_own;
    let of_word = (!is_own).then(|| {
        let grows = !own.is_fixed.or(style.is_fixed).unwrap_or(false);
        Arc::new(OfTable { number, room, grows, about, floats })
    });
    // The least height of a row is that of the text in it.
    let more = if is_own { BESIDE_TEXT } else { room[0] + room[2] };
    let aligned = own.alignment.or(style.alignment);
    let left = own.indent.or(style.indent).unwrap_or(0) - if old { margin } else { 0 };
    let bands = style.bands.map(|n| n.unwrap_or(1));
    let mut texts: HashMap<u32, Rc<Words>> = HashMap::new();
    let mut out = Vec::with_capacity(rows.len());
    for (r, row) in rows.into_iter().enumerate() {
        let mut to = row.before.min(count);
        let row_alignment = row.alignment.or(aligned).filter(|a| *a != Alignment::Left);
        let mut def = RowDef {
            gap: Some(margin),
            left: left + edges[to],
            alignment: row_alignment,
            height: row.height + if row.at_least { more } else { 0 },
            of_word: of_word.clone().map(|table| {
                let height = (row.height > 0).then_some((row.height, !row.at_least));
                (table, OfRow { height, whole: row.whole, heads: row.heads })
            }),
            like_word,
            ..RowDef::default()
        };
        let mut looks = Vec::with_capacity(row.cells.len());
        let cells = row.cells.len();
        for (c, cell) in row.cells.into_iter().enumerate() {
            let from = to;
            to = (from + cell.span).min(count);
            // Which parts of the table it is in, and for each side of it whether it is one of that part.
            let place = Place {
                row: (r, last),
                column: (from, count),
                ends: (from == 0, c + 1 == cells),
                look,
                bands,
            };
            let mut own_lines = [None; 4];
            let mut own_fill = None;
            let mut stands = None;
            let mut mask = 0;
            for (k, of) in style.looks.iter().enumerate() {
                let Some(sides) = place.sides(k) else { continue };
                mask |= 1 << k;
                own_lines = pick(&of.lines, sides, own_lines);
                own_fill = of.fill.or(own_fill);
                stands = of.stands.or(stands);
            }
            let whole = place.sides(0).expect("every cell is in the table");
            own_lines = pick(&own.looks[0].lines, whole, own_lines);
            own_lines = pick(&row.lines, whole, own_lines);
            let own_lines = [0, 1, 2, 3].map(|side| cell.lines[side].or(own_lines[side]));
            let fill = cell.fill.or(own.looks[0].fill).or(own_fill).unwrap_or_default();
            let [mut more, end] = cell.more;
            if let Some(stands) = cell.stands.or(stands).filter(|stands| *stands != "top") {
                write!(more, "<w:vAlign w:val=\"{stands}\"/>").unwrap();
            }
            more.push_str(&end);
            def.cells.push(CellDef {
                right: left + edges[to],
                first_across: cell.across == Some(true),
                goes_across: cell.across == Some(false),
                goes_down: cell.goes_down,
                fore: fill.fore,
                back: fill.back,
                shade: fill.shade,
                borders: own_lines.map(|line| Some(line.map_or(line::NONE, |(here, _)| here))),
                of_word: Some((own_lines.map(|line| line.map(|(_, word)| word)), more)),
            });
            let text = texts.entry(mask).or_insert_with(|| {
                let of = style.looks.iter().enumerate().filter(|(k, _)| mask & 1 << k != 0);
                Rc::new(of.flat_map(|(_, look)| look.text.iter().copied()).collect())
            });
            looks.push(Rc::clone(text));
        }
        out.push(Row { def, looks, gone: row.gone });
    }
    Table { rows: out.into_iter(), new_page, ..Table::default() }
}

/// Reads until the element that the XML is in ends. What is in an element that `take` does not read to its end counts
/// as if it stood there itself.
fn each<'a>(xml: &mut Xml<'a>, mut take: impl FnMut(&mut Xml<'a>, Element<'a>)) {
    let depth = xml.depth();
    while xml.depth() >= depth
        && let Some(event) = xml.next()
    {
        if let Event::Start(e) = event
            && e.ns == Ns::W
        {
            take(xml, e);
        }
    }
}

fn raw_row(xml: &mut Xml, column: i32, mut new_page: Option<&mut bool>) -> RawRow {
    let mut row = RawRow::default();
    each(xml, |xml, e| match e.name {
        "trPr" => {
            let node = xml.node(e);
            let number = |name: &str| node.child(name)?.val()?.parse::<usize>().ok();
            row.before = number("gridBefore").unwrap_or(0).min(MOST_COLUMNS);
            row.gone = node.child("del").is_some();
            [row.whole, row.heads] =
                ["cantSplit", "tblHeader"].map(|name| node.child(name).is_some_and(|n| on(n)));
            row.alignment = alignment(&node);
            let height = node.child("trHeight").filter(|n| n.get("hRule") != Some("auto"));
            row.at_least = height.is_some_and(|n| n.get("hRule") != Some("exact"));
            row.height = height.and_then(|n| n.val()).and_then(twips).unwrap_or(0).clamp(0, 600_000);
        }
        "tblPrEx" => {
            let node = xml.node(e);
            row.lines = lines(node.child("tblBorders"));
        }
        "tc" => {
            let cell = raw_cell(xml, column, new_page.take());
            row.cells.push(cell);
        }
        "tbl" | "p" => xml.skip(),
        _ => {}
    });
    row
}

fn raw_cell(xml: &mut Xml, column: i32, mut new_page: Option<&mut bool>) -> RawCell {
    let mut cell = RawCell { span: 1, ..RawCell::default() };
    each(xml, |xml, e| match e.name {
        "tcPr" => {
            let node = xml.node(e);
            let span = node.child("gridSpan").and_then(|n| n.val()?.parse().ok());
            cell.span = span.unwrap_or(1).clamp(1, MOST_COLUMNS);
            cell.width = node.child("tcW").and_then(|n| width(n, column));
            cell.goes_down = node.child("vMerge").is_some_and(|n| n.val() != Some("restart"));
            cell.across = node.child("hMerge").map(|n| n.val() == Some("restart"));
            cell.lines = lines(node.child("tcBorders"));
            cell.fill = node.child("shd").map(fill);
            cell.stands = stands(&node);
            cell.more = end_of_cell(&node);
        }
        "p" => match new_page.take() {
            Some(new_page) => {
                each(xml, |xml, e| {
                    if e.name == "pPr" {
                        *new_page = xml.node(e).child("pageBreakBefore").is_some_and(|n| on(n));
                    } else {
                        xml.skip();
                    }
                });
            }
            None => xml.skip(),
        },
        _ => xml.skip(),
    });
    cell
}

/// Which parts of the style a table wants, by its `w:tblLook`: the first row, the last row, the first and the last
/// column, bands of rows and of columns.
fn which(node: &Element) -> [bool; 6] {
    let bits = node.val().and_then(|v| u32::from_str_radix(v, 16).ok()).unwrap_or(0);
    let said = |name: &str, bit: u32| match node.get(name) {
        Some(value) => matches!(value, "1" | "true" | "on"),
        None => bits & bit != 0,
    };
    [
        said("firstRow", 0x20),
        said("lastRow", 0x40),
        said("firstColumn", 0x80),
        said("lastColumn", 0x100),
        !said("noHBand", 0x200),
        !said("noVBand", 0x400),
    ]
}

/// Where a cell is in its table.
struct Place {
    /// Its row, and the last one.
    row: (usize, usize),
    /// Its first column, and how many there are.
    column: (usize, usize),
    /// Whether it is the first and the last of its row.
    ends: (bool, bool),
    look: [bool; 6],
    bands: [usize; 2],
}

impl Place {
    /// Whether the cell is in one of the [`REGIONS`], and then whether its top, right, bottom and left are sides of
    /// that.
    fn sides(&self, region: usize) -> Option<[bool; 4]> {
        let ((row, last), (first, end)) = (self.row, self.ends);
        let [first_row, last_row, first_column, last_column, rows, columns] = self.look;
        let in_first_row = first_row && row == 0;
        let in_last_row = last_row && row == last && row > 0;
        let (in_first, in_last) = (first_column && first, last_column && end && !first);
        // The bands begin after the first row and column where these have looks of their own.
        let band = |at: usize, after: bool, size: usize| {
            let at = at.checked_sub(usize::from(after))?;
            Some((at / size % 2, at % size == 0, (at + 1) % size == 0))
        };
        let of_row = band(row, first_row, self.bands[0]).filter(|_| rows && !in_last_row);
        let of_column = band(self.column.0, first_column, self.bands[1]).filter(|_| columns && !in_last);
        let all = [true; 4];
        match REGIONS[region] {
            "wholeTable" => Some([row == 0, end, row == last, first]),
            "band1Vert" | "band2Vert" => {
                let (which, left, right) = of_column?;
                (which == region - 1).then_some([row == 0, right || end, row == last, left])
            }
            "band1Horz" | "band2Horz" => {
                let (which, top, bottom) = of_row?;
                (which == region - 3).then_some([top, end, bottom || row == last, first])
            }
            "firstCol" => in_first.then_some([row == 0, true, row == last, true]),
            "lastCol" => in_last.then_some([row == 0, true, row == last, true]),
            "firstRow" => in_first_row.then_some([true, end, true, first]),
            "lastRow" => in_last_row.then_some([true, end, true, first]),
            "neCell" => (in_first_row && in_last).then_some(all),
            "nwCell" => (in_first_row && in_first).then_some(all),
            "seCell" => (in_last_row && in_last).then_some(all),
            _ => (in_last_row && in_first).then_some(all),
        }
    }
}

/// The lines of a cell by those of a part of the table it is in, over the ones it has.
fn pick(lines: &Lines, sides: [bool; 4], under: [Option<Line>; 4]) -> [Option<Line>; 4] {
    [0, 1, 2, 3].map(|side| lines[if sides[side] { side } else { 4 + side % 2 }].or(under[side]))
}

/// Where the table's columns begin and end, in twips from its left side.
fn edges(grid: Vec<i32>, rows: &[RawRow], wanted: Option<i32>, column: i32) -> Vec<i32> {
    let of_row = |row: &RawRow| row.before + row.cells.iter().map(|c| c.span).sum::<usize>();
    let count = rows.iter().map(of_row).max().unwrap_or(0).max(grid.len()).clamp(1, 40_000);
    let mut said = vec![0; count];
    for row in rows {
        let mut at = row.before;
        for cell in &row.cells {
            if let (1, Some(width), Some(of)) = (cell.span, cell.width, said.get_mut(at).filter(|w| **w == 0))
            {
                *of = width;
            }
            at += cell.span;
        }
    }
    let mut widths = grid;
    widths.resize(count, 0);
    let sum = |widths: &[i32]| widths.iter().map(|&w| i64::from(w)).sum::<i64>();
    // The grid is what the last program that laid the table out made of it. One that never did so may have put
    // any numbers there.
    if said.iter().all(|w| *w > 0) && 2 * sum(&widths) < sum(&said) {
        widths = said;
    } else {
        widths.iter_mut().zip(said).filter(|(w, _)| **w == 0).for_each(|(w, said)| *w = said);
    }
    let missing = widths.iter().filter(|w| **w == 0).count() as i64;
    let whole = i64::from(wanted.unwrap_or(column));
    if missing > 0 {
        let share = ((whole - sum(&widths)) / missing).max(i64::from(NARROWEST)) as i32;
        widths.iter_mut().filter(|w| **w == 0).for_each(|w| *w = share);
    }
    let have = sum(&widths);
    let grows = wanted.is_some() && 2 * have < whole;
    let mut edges = vec![0];
    let mut at = 0_i64;
    for width in widths {
        at += i64::from(width);
        let edge = if grows { at * whole / have.max(1) } else { at };
        edges.push(edge.min(1_000_000) as i32);
    }
    edges
}
