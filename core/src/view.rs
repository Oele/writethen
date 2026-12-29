//! What a shell draws for a story: its lines with their pieces of text at their positions, the
//! selection's highlight and the insertion point. Positions are in pixels (points) from the
//! paper's left edge and from the top of the story's first line, as the layout gives them.

use std::ops::Range;
use std::sync::Arc;

use crate::document::{Paragraph, Position, Story};
use crate::format::{Alignment, CharFormat, Rgb};
use crate::graphic::Graphic;
use crate::graphic::Handle;
use crate::layout::{Leader, Line};
use crate::navigate::{Layout, Selection};

/// A piece of a line in one format, drawn from `x` on the line's baseline. A tab is in it only with a
/// leader: the piece after a tab starts where the tab ends.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    pub x: f64,
    pub text: String,
    /// How wide it is, underline and all, if that is not just its characters' own widths: a word of
    /// a justified line, whose last character is a space that was made wider.
    pub width: Option<f64>,
    /// Where its words stand, if that is not where their characters' own widths put them.
    pub words: Vec<Spread>,
    pub format: CharFormat,
    /// A picture instead of text, its lower left corner at `x` on the baseline.
    pub graphic: Option<Arc<Graphic>>,
    /// The piece is a tab that `text` fills: see [`Piece::drawn`].
    pub leader: Option<Leader>,
}

impl Piece {
    /// What to draw, once the piece has its place on the paper: itself, or a tab's leader as often as
    /// it stands in its room, each with the step to the next as its width.
    pub fn drawn(&self) -> Vec<Piece> {
        let Some(leader) = self.leader else { return vec![self.clone()] };
        let one = |x| Piece { x, width: Some(leader.step), leader: None, ..self.clone() };
        leader.places(self.x, 0.0).into_iter().map(one).collect()
    }
}

/// A word of a piece, from byte `from` of its text: drawn `x` pixels right of the piece's start, its
/// characters `spread` pixels further apart than they are wide and `wide` times as wide as the font has them
/// ([`crate::layout::Word`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spread {
    pub from: usize,
    pub x: f64,
    pub spread: f64,
    pub wide: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ViewLine {
    pub top: f64,
    pub height: f64,
    /// From the line's top.
    pub baseline: f64,
    pub pieces: Vec<Piece>,
    /// The markers' icons while Show Markers is on.
    pub icons: Vec<Icon>,
    /// Spaces, tabs and paragraph ends while Show Invisibles is on.
    pub invisibles: Vec<Invisible>,
}

/// What a marker stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Marker {
    Header,
    Footer,
    Footnote,
    PageNumber,
    Date,
    Time,
    SoftHyphen,
}

impl Marker {
    pub fn of(c: char) -> Option<Marker> {
        use crate::document::special;
        Some(match c {
            special::HEADER => Marker::Header,
            special::FOOTER => Marker::Footer,
            special::FOOTNOTE => Marker::Footnote,
            special::PAGE_NUMBER => Marker::PageNumber,
            special::DATE => Marker::Date,
            special::TIME => Marker::Time,
            special::SOFT_HYPHEN => Marker::SoftHyphen,
            _ => return None,
        })
    }
}

/// What View ▸ Show Invisibles shows, in pixels from the line's left edge of the view and,
/// for `y`, from the line's top (MK2, MK3: Geneva 12 and 36). None takes room.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Invisible {
    /// A dot, one pixel, in the middle of a space and 3 pixels above the baseline.
    Space { x: f64, y: f64 },
    /// A bracket open at the top along the tab's space, from 2 pixels after its start to 2
    /// before its end, its bottom on the row above the baseline and 3 rows tall, drawn in a 50 %
    /// grey (every other pixel).
    Tab { rect: Rect },
    /// A bent arrow pointing left, 9 by 8 pixels, its tip a pixel after the paragraph's text
    /// and its bottom row above the baseline: at every paragraph's end, the last one's too,
    /// whatever the text's size.
    Paragraph { rect: Rect },
}

impl Invisible {
    /// Where it ends.
    fn right(&self) -> f64 {
        match self {
            Invisible::Space { x, .. } => x + 1.0,
            Invisible::Tab { rect } | Invisible::Paragraph { rect } => rect.x + rect.width,
        }
    }

    /// Moves it to the right.
    pub fn shift(&mut self, by: f64) {
        match self {
            Invisible::Space { x, .. } => *x += by,
            Invisible::Tab { rect } | Invisible::Paragraph { rect } => rect.x += by,
        }
    }
}

/// The invisibles of one laid-out line (`last` if it ends its paragraph).
pub fn invisibles(paragraph: &Paragraph, line: &Line, last: bool) -> Vec<Invisible> {
    let edge = |i: usize| line.edges.x_at(i);
    let mut out = Vec::new();
    let text = paragraph.text();
    for (i, c) in text[line.range.clone()].char_indices() {
        let at = line.range.start + i;
        let (Some(a), Some(b)) = (edge(at), edge(at + c.len_utf8())) else { continue };
        // One that takes the rest of its line has no edge there (MK8 tabbed).
        let leader = line.leaders.iter().find(|leader| c == '\t' && leader.at == at);
        let b = leader.map_or(b, |leader| a + leader.room);
        match c {
            ' ' => out.push(Invisible::Space { x: a + ((b - a) / 2.0).floor(), y: line.baseline - 3.0 }),
            '\t' if b - a >= 5.0 => out.push(Invisible::Tab {
                rect: Rect { x: a + 2.0, y: line.baseline - 3.0, width: b - a - 3.0, height: 3.0 },
            }),
            _ => {}
        }
    }
    if last && let Some(end) = edge(line.range.end) {
        out.push(Invisible::Paragraph {
            rect: Rect { x: end + 1.0, y: line.baseline - 8.0, width: 9.0, height: 8.0 },
        });
    }
    out
}

/// What Show Invisibles shows of the pages, and round what is kept on one (MK8).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Guide {
    pub kind: GuideKind,
    pub rect: Rect,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuideKind {
    /// A side of the area that the printer reaches: a line of a pixel, every other one black.
    Edge,
    /// Where the header ends or the footer begins: a line of a pixel, every fourth one black.
    Band,
    /// Along the first two rows of what is kept on one page: points down, 8 pixels apart.
    KeptFrom,
    /// Along its last two rows: points up.
    KeptTo,
}

/// A marker shown as an icon (MK1): 9 pixels square, from a pixel right of where the marker
/// starts; its bottom row is the letters' bottom row, raised with the marker's character (4
/// pixels for a footnote reference). `rect.y` counts from the line's top, as `baseline` does.
/// The icons' pictures are the shell's own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Icon {
    pub marker: Marker,
    pub rect: Rect,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct View {
    pub lines: Vec<ViewLine>,
    /// The selection's highlight, one rectangle per line it touches; empty for an insertion
    /// point.
    pub highlight: Vec<Rect>,
    /// The insertion point, one pixel wide and as high as its line; None for a selection.
    pub caret: Option<Rect>,
    /// The pages, each as large as the paper, with a grey band between them (`screen.rs`);
    /// empty in a view of the column alone.
    pub pages: Vec<Rect>,
    /// What the pages show besides the main text: headers, footers and footnotes, with page
    /// and note numbers filled in.
    pub decorations: Vec<ViewLine>,
    /// Black rectangles: the footnote rules, one pixel tall, and the lines around the stories
    /// of the Header/Footer and Footnote views.
    pub rules: Vec<Rect>,
    /// The bars below a header and above a footer in Header/Footer View.
    pub bars: Vec<Bar>,
    /// Table cells' fills, drawn before the rest; their lines are among `rules` (T1c) and
    /// `dotted`.
    pub fills: Vec<(Rect, Rgb)>,
    /// Table cells' dotted lines, a pixel wide, every other pixel black, from the first (T4b).
    pub dotted: Vec<Rect>,
    /// What Show Invisibles shows besides the signs in the lines.
    pub guides: Vec<Guide>,
    /// Where a line between two columns of a table can be taken and dragged, in today's habits.
    pub columns: Vec<Rect>,
    /// A picture chosen with a double click, shown with a dotted frame and handles instead of
    /// a highlight.
    pub chosen: Option<Chosen>,
    /// Whether anything is selected, though it may not be among what is shown.
    pub selected: bool,
}

/// All of a story's lines, for [`view_with`].
pub const EVERYWHERE: Range<f64> = f64::NEG_INFINITY..f64::INFINITY;

/// A chosen picture's frame, a line of dotted pixels just inside this rectangle, and its handles;
/// during a drag the frame it will get, without handles.
#[derive(Clone, Debug, PartialEq)]
pub struct Chosen {
    pub frame: Rect,
    pub handles: Vec<(Handle, Rect)>,
}

impl Chosen {
    /// The handles lie inside the frame: a black square of 8 pixels in its lower right corner,
    /// and boxes of 8 by 9 with an arrow in the middle of its right side and of its bottom (G3).
    /// A horizontal line, 9 pixels high, has none at its right side; that this goes for every
    /// picture too small to have it beside the corner's is assumed.
    pub fn new(frame: Rect) -> Chosen {
        let (right, bottom) = (frame.x + frame.width, frame.y + frame.height);
        let (across, down) = ((frame.width / 2.0).floor(), (frame.height / 2.0).floor());
        let corner = Rect { x: right - 8.0, y: bottom - 8.0, width: 8.0, height: 8.0 };
        let side = Rect { x: right - 8.0, y: frame.y + down - 4.0, width: 8.0, height: 9.0 };
        let below = Rect { x: frame.x + across - 4.0, y: bottom - 8.0, width: 9.0, height: 8.0 };
        let mut handles = vec![(Handle::Corner, corner)];
        if side.y + side.height <= corner.y {
            handles.push((Handle::Right, side));
        }
        if below.x + below.width <= corner.x {
            handles.push((Handle::Bottom, below));
        }
        Chosen { frame, handles }
    }

    /// What a press at `x`, `y` takes hold of: a handle, or inside the frame the picture itself.
    pub fn handle_at(&self, x: f64, y: f64) -> Option<Handle> {
        let within = |r: &Rect| x >= r.x && x < r.x + r.width && y >= r.y && y < r.y + r.height;
        let handle = self.handles.iter().find(|(_, r)| within(r)).map(|(h, _)| *h);
        handle.or(within(&self.frame).then_some(Handle::Inside))
    }
}

/// A header's or footer's bar in Header/Footer View: an icon of a page with its header (or
/// footer) marked, and the check boxes Even and Odd (V2c).
#[derive(Clone, Debug, PartialEq)]
pub struct Bar {
    pub rect: Rect,
    pub footer: bool,
    /// Whether Even and Odd are checked.
    pub even: bool,
    pub odd: bool,
}

/// The selection's highlight, a rectangle for each line it touches (V7): from its start to the
/// page's right edge, whole lines from edge to edge, and from the left edge to its end, also
/// where that is a line's start (then only the margin). In a cell the edges are its box's (T11
/// triple). A table in it shows as chosen cells do, highlighted beside it too (T11 all).
fn highlight(story: &Story, layout: &Layout, selection: &Selection) -> Vec<Rect> {
    let (start, end) = (selection.start(), selection.end());
    let mut out = Vec::new();
    if start == end {
        return out;
    }
    let (first, last) = ((start.paragraph, layout.line_of(start)), (end.paragraph, layout.line_of(end)));
    for p in start.paragraph..=end.paragraph {
        if let Some(table) = story.paragraphs[p].table_before.as_deref().filter(|_| p > start.paragraph) {
            let left = table.left(layout.width);
            let (y, height) = (layout.table_top(p, table), table.height());
            let right = left + f64::from(table.rect.right);
            out.push(Rect { x: 0.0, y, width: left, height });
            out.push(Rect { x: right, y, width: layout.width - right, height });
            out.extend(table.cells.iter().map(|c| cell_box(c, left, y)));
        }
        for (l, line) in layout.paragraphs[p].iter().enumerate() {
            if (p, l) < first || (p, l) > last {
                continue;
            }
            let from = if (p, l) == first { layout.x_of(start) } else { 0.0 };
            let to = if (p, l) == last { layout.x_of(end) } else { layout.width };
            if to > from {
                out.push(Rect {
                    x: from,
                    y: layout.tops[p] + line.top,
                    width: to - from,
                    height: line.height,
                });
            }
        }
    }
    out
}

impl View {
    /// Highlights the room between the paragraphs that the selection goes over too, and that between them and
    /// the tables among them, from edge to edge; `shown` says of which there is any on the page. The first
    /// rectangle and the last stay those where the selection starts and ends, for the shells.
    pub(crate) fn highlight_rooms(
        &mut self,
        (story, layout): (&Story, &Layout),
        selection: &Selection,
        shown: impl Fn(&Rect) -> bool,
    ) {
        for p in selection.start().paragraph + 1..=selection.end().paragraph {
            let table = story.paragraphs[p].table_before.as_deref();
            let bottoms = [table.map_or(0.0, |t| layout.table_top(p, t)), layout.tops[p]];
            let rooms = bottoms.into_iter().zip(layout.gaps[p]).filter(|&(_, height)| height > 0.0);
            let rooms = rooms.map(|(bottom, height)| Rect {
                x: 0.0,
                y: bottom - height,
                width: layout.width,
                height,
            });
            self.highlight.extend(rooms.filter(&shown));
        }
        self.highlight.sort_by(|a, b| a.y.total_cmp(&b.y));
    }

    /// The highlight without the mark of the paragraph the selection starts at the end of, and the room below
    /// it: it starts with the table after that (T20 dragup).
    pub fn leave_mark(&mut self, layout: &Layout, selection: &Selection) {
        let start = selection.start();
        let line = &layout.paragraphs[start.paragraph][layout.line_of(start)];
        let bottom = layout.tops[start.paragraph] + line.top + line.height;
        let after = bottom + layout.gaps.get(start.paragraph + 1).map_or(0.0, |gaps| gaps[0]);
        self.highlight.retain(|r| r.y >= after);
    }

    /// Where the selection ends at a line's start, the highlight without that line's margin, of which nothing is
    /// selected, and without the room above it: today's habits.
    pub fn leave_margin(&mut self, layout: &Layout, selection: &Selection) {
        let (start, end) = (selection.start(), selection.end());
        let line = |at: Position| (at.paragraph, layout.line_of(at));
        let (p, l) = line(end);
        if line(start) < (p, l) && layout.paragraphs[p][l].range.start == end.offset {
            let room = if l == 0 { layout.gaps[p][1] } else { 0.0 };
            let top = layout.tops[p] + layout.paragraphs[p][l].top - room;
            self.highlight.retain(|r| r.y < top);
        }
    }

    /// Leaves out the highlight of what is not `within` the stretch of the story that is shown.
    pub(crate) fn highlight_within(&mut self, within: &Range<f64>) {
        self.selected |= !self.highlight.is_empty();
        self.highlight.retain(|rect| within.contains(&rect.y));
    }

    /// Highlights the mark of the paragraph the selection ends in too: up to the right edge,
    /// also in an empty cell, where no insertion point shows then (T3 tabend, T11 triple).
    pub fn take_mark(&mut self, layout: &Layout, selection: &Selection) {
        let end = selection.end();
        let line = &layout.paragraphs[end.paragraph][layout.line_of(end)];
        let (x, y) = (layout.x_of(end), layout.tops[end.paragraph] + line.top);
        self.highlight.push(Rect { x, y, width: layout.width - x, height: line.height });
        self.caret = None;
    }
}

/// The part of a cell that is highlighted when it is chosen: 3 pixels in from its edges (T3c),
/// in a table whose top left corner is at `left`, `top`.
pub fn cell_box(cell: &crate::document::Cell, left: f64, top: f64) -> Rect {
    let (r, inset) = (cell.rect, crate::table::INSET);
    Rect {
        x: left + f64::from(r.left) + inset,
        y: top + f64::from(r.top) + inset,
        width: f64::from(r.right - r.left) - 2.0 * inset,
        height: f64::from(r.bottom - r.top) - 2.0 * inset,
    }
}

/// The insertion point at a place of a laid-out story.
pub fn caret(layout: &Layout, at: Position) -> Rect {
    caret_on(layout, at, layout.line_of(at))
}

/// The same on a line that ends where the next one begins.
pub(crate) fn caret_on(layout: &Layout, at: Position, line: usize) -> Rect {
    let line = &layout.paragraphs[at.paragraph][line];
    let x = line.caret(at.offset).unwrap_or(0.0);
    Rect { x, y: layout.tops[at.paragraph] + line.top, width: 1.0, height: line.height }
}

/// The view of a laid-out story with a selection.
pub fn view(story: &Story, layout: &Layout, selection: &Selection) -> View {
    view_with((story, layout), selection, &EVERYWHERE, |_| false, false, |_, _, _| None, None)
}

/// Where a character of the main text is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// On the n-th line, from 0, tables not counted.
    Line(usize),
    /// In the table before that line.
    TableBefore(usize),
}

/// The view of the lines and tables whose tops are `within` a stretch of the story, with `special`
/// giving what a character shows instead of itself (a page number, a footnote reference's number),
/// and the markers for which `iconic` holds as icons. `special` gets where the character is and how
/// many footnote references come before it.
pub fn view_with(
    (story, layout): (&Story, &Layout),
    selection: &Selection,
    within: &Range<f64>,
    iconic: impl Fn(char) -> bool,
    show_invisibles: bool,
    mut special: impl FnMut(Place, usize, char) -> Option<String>,
    metrics: Option<(&dyn crate::layout::Metrics, crate::layout::Numbers)>,
) -> View {
    let mut lines = Vec::new();
    for p in layout.paragraphs_in(within) {
        let paragraph = &story.paragraphs[p];
        let before = layout.before(p);
        let mut note = before.notes + paragraph.table_marks().notes;
        let count = layout.paragraphs[p].len();
        for (l, line) in layout.paragraphs[p].iter().enumerate() {
            let top = layout.tops[p] + line.top;
            let n = before.lines + l;
            if !within.contains(&top) {
                if paragraph.has(crate::document::special::FOOTNOTE) {
                    let text = &paragraph.text()[line.range.clone()];
                    note += text.matches(crate::document::special::FOOTNOTE).count();
                }
                continue;
            }
            let pieces = pieces(paragraph, line, l + 1 == count, |c| {
                let before = note;
                note += usize::from(c == crate::document::special::FOOTNOTE);
                if Marker::of(c).is_some() && iconic(c) {
                    Some(String::new())
                } else {
                    special(Place::Line(n), before, c)
                }
            });
            let icons = icons(paragraph, line, &iconic);
            let invisibles =
                if show_invisibles { invisibles(paragraph, line, l + 1 == count) } else { Vec::new() };
            lines.push(ViewLine {
                top,
                height: line.height,
                baseline: line.baseline,
                pieces,
                icons,
                invisibles,
            });
        }
    }
    let caret = selection.is_empty().then(|| caret(layout, selection.active));
    let mut view = View {
        lines,
        highlight: highlight(story, layout, selection),
        caret,
        selected: false,
        pages: Vec::new(),
        decorations: Vec::new(),
        rules: Vec::new(),
        bars: Vec::new(),
        fills: Vec::new(),
        dotted: Vec::new(),
        guides: Vec::new(),
        columns: Vec::new(),
        chosen: None,
    };
    tables(&mut view, (story, layout), within, metrics, (&iconic, show_invisibles), |p, note, c| {
        if Marker::of(c).is_some() && iconic(c) {
            Some(String::new())
        } else {
            special(Place::TableBefore(layout.before(p).lines), note, c)
        }
    });
    view
}

/// What a cell's line is drawn with: black, every other pixel black, or the white between
/// the two lines of a double one, which also cuts a line it crosses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ink {
    Black,
    Dotted,
    White,
}

/// A cell's lines on the screen, in the order drawn, from the first bytes of its borders
/// (top, right, bottom, left). A style's bits are lines a pixel wide, from the cell's edge
/// inward; at a corner each stops short of the lines the other edge has further out, so that
/// two double lines meet like frames (T4b: B2's thick, double and dotted lines next to a
/// plain one, and thick lines all round).
fn cell_lines(cell: Rect, styles: [u8; 4]) -> Vec<(Rect, Ink)> {
    use crate::table::line;
    let mut lines = Vec::new();
    for (side, &style) in styles.iter().enumerate() {
        // The edges at this one's start and end: the left and right ones for the top and
        // bottom, the top and bottom ones for the sides.
        let (start, end) = if side % 2 == 0 { (styles[3], styles[1]) } else { (styles[0], styles[2]) };
        for k in 0..line::depth(style) {
            let ink = match style & 1 << k {
                0 => Ink::White,
                _ if style & 0x10 != 0 => Ink::Dotted,
                _ => Ink::Black,
            };
            let double = |style: u8| style & 0x07 == line::DOUBLE;
            let short = |other: u8| match k.min(line::depth(other).saturating_sub(1)) {
                // As on paper: the white of a double line is not crossed (T4b s5, T4e in5).
                _ if double(other) && (k > 0 || !double(style)) => 2.0,
                k => f64::from(k),
            };
            let (from, to, k) = (short(start), short(end), f64::from(k));
            let along = Rect { x: cell.x + from, width: cell.width - from - to, height: 1.0, ..cell };
            let down = Rect { y: cell.y + from, height: cell.height - from - to, width: 1.0, ..cell };
            let rect = match side {
                0 => Rect { y: cell.y + k, ..along },
                1 => Rect { x: cell.x + cell.width - 1.0 - k, ..down },
                2 => Rect { y: cell.y + cell.height - 1.0 - k, ..along },
                _ => Rect { x: cell.x + k, ..down },
            };
            lines.push((rect, ink));
        }
    }
    lines
}

/// What is left of a rectangle with another cut out of it.
fn without(r: Rect, hole: Rect) -> Vec<Rect> {
    let (right, bottom) = (r.x + r.width, r.y + r.height);
    let (x0, x1) = (hole.x.max(r.x), (hole.x + hole.width).min(right));
    let (y0, y1) = (hole.y.max(r.y), (hole.y + hole.height).min(bottom));
    if x0 >= x1 || y0 >= y1 {
        return vec![r];
    }
    [
        Rect { height: y0 - r.y, ..r },
        Rect { y: y0, height: y1 - y0, width: x0 - r.x, ..r },
        Rect { x: x1, y: y0, width: right - x1, height: y1 - y0 },
        Rect { y: y1, height: bottom - y1, ..r },
    ]
    .into_iter()
    .filter(|p| p.width > 0.0 && p.height > 0.0)
    .collect()
}

impl View {
    /// Draws a table's cells: their fills, and their lines a pixel wide inside their edges.
    pub(crate) fn draw_cells(&mut self, table: &crate::print::PlacedTable) {
        let (x, y) = table.corner;
        let first = self.rules.len();
        for b in &table.boxes {
            let rect = Rect { x: b.x, y: b.y, width: b.width, height: b.height };
            self.fills.push((rect, b.fill));
            for (line, ink) in cell_lines(rect, b.lines) {
                match ink {
                    Ink::Black => self.rules.push(line),
                    // Which pixels are black goes by the place in the table, not in the cell:
                    // every other column from the table's left edge, and every other row from
                    // the second (T4b s6, B2's lines; one table, so perhaps by the window).
                    Ink::Dotted if line.height == 1.0 => {
                        let skip = (line.x - x).rem_euclid(2.0);
                        self.dotted.push(Rect { x: line.x + skip, width: line.width - skip, ..line });
                    }
                    Ink::Dotted => {
                        let skip = (line.y - y + 1.0).rem_euclid(2.0);
                        self.dotted.push(Rect { y: line.y + skip, height: line.height - skip, ..line });
                    }
                    Ink::White => {
                        let drawn = self.rules.split_off(first);
                        self.rules.extend(drawn.into_iter().flat_map(|r| without(r, line)));
                    }
                }
            }
        }
    }
}

/// The story's tables: each cell's fill, its lines a pixel wide inside its edges, and its
/// text, as lines after the story's own (T1c: in a 2 by 2 table the lines lie on the cells'
/// first and last rows and columns, which the next cells share).
/// `special` is `view_with`'s, with the paragraph after the table instead of a line.
fn tables(
    view: &mut View,
    (story, layout): (&Story, &Layout),
    within: &Range<f64>,
    metrics: Option<(&dyn crate::layout::Metrics, crate::layout::Numbers)>,
    (iconic, show_invisibles): (impl Fn(char) -> bool, bool),
    mut special: impl FnMut(usize, usize, char) -> Option<String>,
) {
    let Some((metrics, numbers)) = metrics else { return };
    for p in layout.paragraphs_in(within) {
        let Some(table) = &story.paragraphs[p].table_before else { continue };
        let (x, y) = (table.left(layout.width), layout.table_top(p, table));
        if !within.contains(&y) {
            continue;
        }
        let mut placed = crate::print::Placed::default();
        let mut note = layout.before(p).notes;
        let mut numbers = numbers.after(note);
        let page = special(p, 0, crate::document::special::PAGE_NUMBER);
        numbers.page = page.and_then(|page| page.parse().ok()).unwrap_or(numbers.page);
        crate::print::table_cells(
            &mut placed,
            (crate::print::Home::Body, p),
            table,
            (x, y),
            metrics,
            numbers,
        );
        placed.tables.iter().for_each(|t| view.draw_cells(t));
        for l in placed.lines {
            let crate::print::Part::Cell(_, _, c) = l.part else { continue };
            // What is taller than any table can be ends with the table.
            if l.top >= y + table.height() {
                continue;
            }
            let cell = &table.cells[c];
            let paragraph = &cell.story.paragraphs[l.paragraph];
            let mut pieces = pieces(paragraph, &l.laid(), l.last, |c| {
                let before = note;
                note += usize::from(c == crate::document::special::FOOTNOTE);
                special(p, before, c)
            });
            let mut icons = icons(paragraph, &l.laid(), &iconic);
            let mut invisibles =
                if show_invisibles { invisibles(paragraph, &l.laid(), l.last) } else { Vec::new() };
            if !icons.is_empty() {
                let inner = cell_box(cell, x, y);
                let right = inner.x + inner.width;
                cut_off(&mut pieces, &mut icons, right, metrics);
                invisibles.retain(|sign| sign.right() <= right);
            }
            view.lines.push(ViewLine {
                top: l.top,
                height: l.height,
                baseline: l.baseline,
                pieces,
                icons,
                invisibles,
            });
        }
    }
}

/// Leaves out what icons push over the inner edge of a cell at `right`. WriteNow cuts through the letter there (T23 shown);
/// here it goes as a whole.
fn cut_off(pieces: &mut Vec<Piece>, icons: &mut Vec<Icon>, right: f64, metrics: &dyn crate::layout::Metrics) {
    icons.retain(|icon| icon.rect.x + icon.rect.width <= right);
    for piece in pieces.iter_mut().filter(|piece| piece.graphic.is_none()) {
        let mut x = piece.x;
        let over = piece.text.char_indices().find(|&(_, c)| {
            x += metrics.advance(&piece.format, c);
            x > right
        });
        if let Some((at, _)) = over {
            piece.text.truncate(at);
            piece.words.retain(|word| word.from < at);
        }
    }
    pieces.retain(|piece| piece.graphic.is_some() || !piece.text.is_empty());
}

/// The icons of a line's markers for which `iconic` holds (MK1).
pub fn icons(paragraph: &Paragraph, line: &Line, iconic: impl Fn(char) -> bool) -> Vec<Icon> {
    let x_at = |i: usize| line.edges.x_at(i);
    let mut icons = Vec::new();
    for (i, c) in paragraph.text()[line.range.clone()].char_indices() {
        let (Some(marker), Some(x)) = (Marker::of(c), x_at(line.range.start + i)) else { continue };
        if !iconic(c) {
            continue;
        }
        let rise = f64::from(paragraph.format_at(line.range.start + i + c.len_utf8()).vertical.shift());
        let rect = Rect { x: x + 1.0, y: line.baseline - rise - 9.0, width: 9.0, height: 9.0 };
        icons.push(Icon { marker, rect });
    }
    icons
}

/// A line's pieces of text. `special` may give what a character shows instead of itself
/// (a field's value when printing); otherwise a tab shows nothing, and a soft hyphen a hyphen
/// where it ends a line that is not its paragraph's last (spec/layout.md). In a justified line a
/// piece ends after each space, so that the next word stands where the spare room puts it.
pub fn pieces(
    paragraph: &Paragraph,
    line: &Line,
    last_line: bool,
    mut special: impl FnMut(char) -> Option<String>,
) -> Vec<Piece> {
    let text = paragraph.text();
    let x_at = |i: usize| line.edges.x_at(i);
    let mut pieces: Vec<Piece> = Vec::new();
    let mut open: Option<Piece> = None;
    let justified = paragraph.format.alignment == Alignment::Justify && !last_line;
    let mut words = line.words.iter().peekable();
    let mut word = None;
    for (i, c) in text[line.range.clone()].char_indices() {
        let i = i + line.range.start;
        // `format_at` gives the format before an offset: this character's is the one after it.
        let format = paragraph.format_at(i + c.len_utf8());
        let mut starts = false;
        while let Some(next) = words.next_if(|w| w.at <= i) {
            (word, starts) = (Some(next), true);
        }
        let spread = |from, i, start| {
            let x = x_at(i).unwrap_or(start) - start;
            let (spread, wide) = word.map_or((0.0, 1.0), |w| (w.spread, w.wide));
            Spread { from, x, spread, wide }
        };
        if let Some(graphic) = paragraph.graphic_at(i) {
            pieces.extend(open.take());
            let x = x_at(i).unwrap_or(0.0);
            let (format, graphic, words) = (format.clone(), Some(graphic.clone()), Vec::new());
            pieces.push(Piece { x, text: String::new(), width: None, words, format, graphic, leader: None });
            continue;
        }
        let shown = match special(c) {
            Some(s) => s,
            None => match c {
                '\t' => String::new(),
                '\u{ad}' if i + c.len_utf8() == line.range.end && !last_line => "-".to_owned(),
                '\u{ad}' => String::new(),
                c => c.to_string(),
            },
        };
        if shown.is_empty() || c == '\t' {
            pieces.extend(open.take());
            // A leader that is a space or a Return shows nothing (LD1).
            if let Some(leader) = paragraph.leader_at(i).filter(|l| !l.is_control() && !l.is_whitespace()) {
                pieces.extend(line.leaders.iter().find(|l| l.at == i).map(|l| Piece {
                    x: x_at(i).unwrap_or(0.0),
                    text: leader.to_string(),
                    width: Some(l.room),
                    words: Vec::new(),
                    format: format.clone(),
                    graphic: None,
                    leader: Some(*l),
                }));
            }
            continue;
        }
        match open.as_mut() {
            Some(o) if &o.format == format => {
                o.words.extend(starts.then(|| spread(o.text.len(), i, o.x)));
                o.text.push_str(&shown);
            }
            _ => {
                pieces.extend(open.take());
                let x = x_at(i).unwrap_or(0.0);
                let (format, words) = (format.clone(), word.map(|_| spread(0, i, x)).into_iter().collect());
                open =
                    Some(Piece { x, text: shown, width: None, words, format, graphic: None, leader: None });
            }
        }
        if justified && c == ' ' {
            let end = x_at(i + 1);
            pieces.extend(open.take().map(|o| Piece { width: end.map(|end| end - o.x), ..o }));
        }
    }
    pieces.extend(open.take());
    pieces
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::Position;
    use crate::layout::Metrics;
    use crate::units::Twips;

    /// Every character 7 pixels wide.
    struct Rough;
    impl Metrics for Rough {
        fn advance(&self, _: &CharFormat, _: char) -> f64 {
            7.0
        }
    }

    fn laid_out(text: &str) -> (Story, Layout) {
        let mut story = Story::default();
        story.insert(Position::new(0, 0), text, &CharFormat::default());
        let layout = Layout::new(&story, &Rough, Twips::inches(17) / 2);
        (story, layout)
    }

    /// Each piece has its own characters' format, also the first one after a change.
    #[test]
    fn pieces_take_their_characters_format() {
        let mut story = Story::default();
        let bold = CharFormat { bold: true, ..CharFormat::default() };
        let at = story.insert(Position::new(0, 0), "Alpha ", &CharFormat::default());
        let at = story.insert(at, "bravo", &bold);
        story.insert(at, " c", &CharFormat::default());
        let layout = Layout::new(&story, &Rough, Twips::inches(17) / 2);
        let v = view(&story, &layout, &Selection::caret(Position::new(0, 0)));
        let pieces: Vec<(&str, bool)> =
            v.lines[0].pieces.iter().map(|p| (p.text.as_str(), p.format.bold)).collect();
        assert_eq!(pieces, [("Alpha ", false), ("bravo", true), (" c", false)]);
    }

    /// A justified line reaches the right margin, each word where the wider spaces put it; the
    /// paragraph's last line is one piece.
    #[test]
    fn justified_words_stand_apart() {
        let mut story = Story::default();
        story.insert(Position::new(0, 0), "\tone two three four five", &CharFormat::default());
        story.paragraphs[0].format.alignment = Alignment::Justify;
        let ruler = &story.paragraphs[0].format;
        let paper = ruler.left_margin.as_points() + ruler.right_margin.as_points() + 150.0;
        let layout = Layout::new(&story, &Rough, Twips((paper * 20.0) as i32));
        let v = view(&story, &layout, &Selection::caret(Position::new(0, 0)));
        let pieces: Vec<(f64, &str, Option<f64>)> =
            v.lines[0].pieces.iter().map(|p| (p.x, p.text.as_str(), p.width)).collect();
        let texts: Vec<&str> = pieces.iter().map(|p| p.1).collect();
        assert_eq!(texts, ["one ", "two ", "three "], "{pieces:?}");
        let gaps: Vec<f64> = pieces.windows(2).map(|w| w[1].0 - w[0].0 - 4.0 * 7.0).collect();
        assert!(gaps.iter().all(|&g| g > 0.0), "wider spaces: {gaps:?}");
        for w in pieces.windows(2) {
            assert_eq!(w[0].2, Some(w[1].0 - w[0].0));
        }
        let end = pieces[2].0 + 5.0 * 7.0;
        assert_eq!(end, ruler.left_margin.as_points() + 150.0, "the last word ends at the margin");
        let last = v.lines.last().unwrap();
        assert_eq!(last.pieces.len(), 1);
        assert_eq!(last.pieces[0].width, None);
    }

    /// Every character 7 pixels wide, and drawn 5 pixels wide if it is an i, 7.5 if it is another letter; bold
    /// ones a quarter wider than their font has them.
    struct Drawn;
    impl Metrics for Drawn {
        fn advance(&self, _: &CharFormat, _: char) -> f64 {
            7.0
        }
        fn drawn(&self, format: &CharFormat, c: char) -> Option<(f64, f64)> {
            let width = match c {
                ' ' => 7.0,
                'i' => 5.0,
                _ => 7.5,
            };
            Some((width, if format.bold { 1.25 } else { 1.0 }))
        }
        fn cluster_advance(&self, _: &CharFormat, _: &str) -> f64 {
            6.0
        }
    }

    /// Characters that are not drawn as wide as they are laid out: each word has its own place and fills
    /// its room, a stretch in another format and one after a tab too, and what is in one piece stays there.
    #[test]
    fn words_fill_their_room() {
        let mut story = Story::default();
        let bold = CharFormat { bold: true, ..CharFormat::default() };
        let at = story.insert(Position::new(0, 0), "of ini  i\tlo", &CharFormat::default());
        story.insert(at, "ng", &bold);
        let shown = |story: &Story, metrics: &dyn Metrics| {
            let layout = Layout::new(story, metrics, Twips::inches(17) / 2);
            let v = view(story, &layout, &Selection::caret(Position::new(0, 0)));
            v.lines.into_iter().flat_map(|l| l.pieces).collect::<Vec<Piece>>()
        };
        let pieces = shown(&story, &Drawn);
        let words = |p: &Piece| p.words.iter().map(|w| (w.from, w.x, w.spread)).collect::<Vec<_>>();
        assert_eq!(pieces.iter().map(|p| p.text.as_str()).collect::<Vec<_>>(), ["of ini  i", "lo", "ng"]);
        assert_eq!(words(&pieces[0]), [(0, 0.0, -0.5), (3, 21.0, (2.0 - 0.5 + 2.0) / 3.0), (8, 56.0, 2.0)]);
        assert_eq!([words(&pieces[1]), words(&pieces[2])], [[(0, 0.0, -0.5)]; 2]);
        assert!(
            pieces.iter().all(|p| p.words.iter().all(|w| w.wide == if p.format.bold { 1.25 } else { 1.0 }))
        );
        // A letter with an accent of its own is laid out as wide as the font has it, and drawn a quarter wider
        // than that among bold ones: the others make up for it.
        let mut accent = Story::default();
        accent.insert(Position::new(0, 0), "ne\u{301}", &bold);
        assert_eq!(words(&shown(&accent, &Drawn)[0]), [(0, 0.0, (-0.5 - 6.0 * 0.25) / 2.0)]);
        // Where all characters are as much narrower than they are drawn, one word is enough.
        struct Closer;
        impl Metrics for Closer {
            fn advance(&self, _: &CharFormat, _: char) -> f64 {
                6.75
            }
            fn drawn(&self, _: &CharFormat, _: char) -> Option<(f64, f64)> {
                Some((7.0, 1.0))
            }
        }
        assert!(shown(&story, &Closer).iter().all(|p| words(p) == [(0, 0.0, -0.25)]));
        // With Fractional Widths on they are drawn as they are laid out.
        let fractional = crate::layout::Widths::new(&Drawn, true);
        assert!(shown(&story, &fractional).iter().all(|p| p.words.is_empty()));
        // On paper the same.
        let mut doc = crate::document::Document { body: story, ..Default::default() };
        for on in [false, true] {
            doc.paper.fractional = on;
            let page = &crate::print::print(&doc, &Drawn)[0];
            let line = page.lines.iter().find(|l| l.part == crate::print::Part::Body).unwrap();
            let printed = crate::print::pieces(&doc, page, line, &Drawn);
            assert_eq!(
                printed.iter().map(words).collect::<Vec<_>>(),
                match on {
                    false => pieces.iter().map(words).collect::<Vec<_>>(),
                    true => vec![Vec::new(); 3],
                }
            );
        }
    }

    #[test]
    fn pieces_tabs_and_caret() {
        let (story, layout) = laid_out("ab\tc\rd");
        let v = view(&story, &layout, &Selection::caret(Position::new(1, 1)));
        assert_eq!(v.lines.len(), 2);
        let texts: Vec<&str> = v.lines[0].pieces.iter().map(|p| p.text.as_str()).collect();
        assert_eq!(texts, ["ab", "c"]);
        assert!(v.lines[0].pieces[1].x > v.lines[0].pieces[0].x + 14.0);
        assert_eq!(v.lines[1].pieces[0].text, "d");
        let caret = v.caret.unwrap();
        assert_eq!((caret.x, caret.y), (v.lines[1].pieces[0].x + 7.0, v.lines[1].top));
        assert!(v.highlight.is_empty());
    }

    #[test]
    fn highlight_per_line() {
        let (story, layout) = laid_out("abc\rdef");
        let sel = Selection { anchor: Position::new(0, 1), active: Position::new(1, 2), goal_x: None };
        let v = view(&story, &layout, &sel);
        assert_eq!(v.caret, None);
        assert_eq!(v.highlight.len(), 2);
        let (left, right) = (v.lines[0].pieces[0].x, layout.width);
        assert_eq!((v.highlight[0].x, v.highlight[0].x + v.highlight[0].width), (left + 7.0, right));
        assert_eq!((v.highlight[1].x, v.highlight[1].width), (0.0, left + 14.0));
        assert_eq!(v.highlight[1].y, v.lines[1].top);
    }
}
