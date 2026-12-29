//! Moving the insertion point and selecting, with the keyboard (spec/keyboard.md, experiments
//! K1 and K2) and the mouse (spec/mouse.md, experiment M1).

use std::ops::{Range, RangeInclusive};
use std::sync::Arc;

use crate::cluster;
use crate::document::{Paragraph, Position, Story, Table, special};
use crate::layout::{Frame, Line, Metrics, Numbers, lay_out_in};
use crate::units::Twips;

/// Where every line and character edge of a story is.
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    pub paragraphs: Vec<Arc<Vec<Line>>>,
    /// The top of each paragraph's first line, from the top of the story; a table before a
    /// paragraph lies between it and the paragraph before (T1).
    pub tops: Vec<f64>,
    /// The room there is above each paragraph's table and above its first line.
    pub gaps: Vec<[f64; 2]>,
    /// The height of the table before each paragraph, and of its lines.
    heights: Vec<[f64; 2]>,
    /// What there is before each paragraph and the table before it, and in all of the story.
    before: Vec<Before>,
    /// The room below the last paragraph.
    pub below: f64,
    /// How wide the page, column or cell is that the story stands in, its margins included.
    pub width: f64,
}

/// What a story has before some place in it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Before {
    /// Lines, tables not counted.
    pub lines: usize,
    /// Footnote references, those in tables too.
    pub notes: usize,
    /// Paragraphs that show a page number, but for those in tables.
    pub page_numbers: usize,
}

impl Before {
    /// What a paragraph with these lines and the table before it have.
    fn of(p: &Paragraph, lines: &[Line]) -> Before {
        Before {
            lines: lines.len(),
            notes: p.table_marks().notes + p.marks().notes,
            page_numbers: usize::from(p.has(special::PAGE_NUMBER)),
        }
    }
}

impl std::ops::Add for Before {
    type Output = Before;

    fn add(self, more: Before) -> Before {
        Before {
            lines: self.lines + more.lines,
            notes: self.notes + more.notes,
            page_numbers: self.page_numbers + more.page_numbers,
        }
    }
}

impl std::ops::Sub for Before {
    type Output = Before;

    fn sub(self, less: Before) -> Before {
        Before {
            lines: self.lines - less.lines,
            notes: self.notes - less.notes,
            page_numbers: self.page_numbers - less.page_numbers,
        }
    }
}

/// A layout made before, of what story, and with what numbers its first paragraph shows.
pub(crate) type Made<'a> = (&'a Layout, &'a Story, Numbers);

impl Layout {
    /// Left-aligned layout; other alignments are not yet placed.
    pub fn new(story: &Story, metrics: &dyn Metrics, paper_width: Twips) -> Layout {
        Layout::numbered(story, metrics, paper_width, Numbers::default())
    }

    /// With the numbers its first paragraph shows.
    pub fn numbered(story: &Story, metrics: &dyn Metrics, paper_width: Twips, numbers: Numbers) -> Layout {
        Layout::of(story, paper_width, numbers, None, |p, numbers| {
            Arc::new(lay_out_in(p, metrics, &Frame::new(&p.format, paper_width), numbers))
        })
    }

    /// The same with the lines `lines` has for each paragraph and the numbers it shows. The paragraphs that
    /// `made`, a layout of the same width, has too are not worked out anew, nor even looked at.
    pub(crate) fn of(
        story: &Story,
        paper_width: Twips,
        numbers: Numbers,
        made: Option<Made>,
        mut lines: impl FnMut(&Paragraph, &Numbers) -> Arc<Vec<Line>>,
    ) -> Layout {
        let count = story.paragraphs.len();
        let mut new = Layout {
            paragraphs: Vec::with_capacity(count),
            tops: Vec::with_capacity(count),
            gaps: Vec::with_capacity(count),
            heights: Vec::with_capacity(count),
            before: Vec::with_capacity(count + 1),
            below: story.gap_below(),
            width: paper_width.as_points(),
        };
        let (start, end) = made.map_or((0, 0), |(_, of, _)| story.shared_with(of));
        let (mut y, mut before) = (0.0, Before::default());
        for (i, p) in story.paragraphs.iter().enumerate() {
            let there = made.filter(|_| i < start || i + end >= count).map(|(made, _, first)| {
                (made, if i < start { i } else { i + made.tops.len() - count }, first)
            });
            let laid = match there {
                Some((made, k, first))
                    if numbers.after(before.notes) == first.after(made.before[k].notes)
                        || !Numbers::shown_by(p) =>
                {
                    made.paragraphs[k].clone()
                }
                _ => lines(p, &numbers.after(before.notes + p.table_marks().notes)),
            };
            let (heights, own) = match there {
                Some((made, k, _)) if Arc::ptr_eq(&laid, &made.paragraphs[k]) => {
                    (made.heights[k], made.before[k + 1] - made.before[k])
                }
                _ => {
                    let table = p.table_before.as_ref().map_or(0.0, |t| f64::from(t.rect.bottom));
                    ([table, laid.iter().map(|l| l.height).sum()], Before::of(p, &laid))
                }
            };
            let gaps = match there {
                // The room above a paragraph is also that below the one before it.
                Some((made, k, _)) if i < start || i + end > count => made.gaps[k],
                _ => story.gaps(i),
            };
            y += gaps[0];
            y += heights[0];
            y += gaps[1];
            new.tops.push(y);
            y += heights[1];
            new.paragraphs.push(laid);
            new.gaps.push(gaps);
            new.heights.push(heights);
            new.before.push(before);
            before = before + own;
        }
        new.before.push(before);
        new
    }

    /// What there is before a paragraph and the table before it; behind the last, in all of the story.
    pub fn before(&self, paragraph: usize) -> Before {
        self.before[paragraph]
    }

    /// The paragraphs of which a line, or the table before it, may have its top `within` a stretch of the story.
    pub(crate) fn paragraphs_in(&self, within: &Range<f64>) -> Range<usize> {
        let first = self.tops.partition_point(|&top| top < within.start).saturating_sub(1);
        // The table before the first one below it may start in it.
        let end = self.tops.partition_point(|&top| top < within.end) + 1;
        first..end.min(self.tops.len()).max(first)
    }

    /// Whether each paragraph has its place, and as many lines, as in another layout.
    pub(crate) fn places_as(&self, other: &Layout) -> bool {
        (&self.tops, &self.gaps, &self.before) == (&other.tops, &other.gaps, &other.before)
    }

    /// How high a paragraph's lines are together.
    pub(crate) fn height_of(&self, paragraph: usize) -> f64 {
        self.heights[paragraph][1]
    }

    /// The paragraph with the story's `n`-th line, or the last one.
    pub(crate) fn paragraph_of(&self, n: usize) -> usize {
        self.before[1..].partition_point(|end| end.lines <= n).min(self.paragraphs.len() - 1)
    }

    /// The top of the table before a paragraph.
    pub fn table_top(&self, paragraph: usize, table: &Table) -> f64 {
        self.tops[paragraph] - self.gaps[paragraph][1] - table.height()
    }

    /// The height of all the story's lines.
    pub fn height(&self) -> f64 {
        match (self.tops.last(), self.paragraphs.last()) {
            (Some(top), Some(lines)) => top + lines.iter().map(|l| l.height).sum::<f64>() + self.below,
            _ => 0.0,
        }
    }

    /// The line at height `y` from the top of the story: above the first line counts as the
    /// first, below the last as the last.
    pub fn line_at(&self, y: f64) -> (usize, usize) {
        // The one before may reach a rounding off below the top of its neighbour.
        let first = self.tops.partition_point(|&top| top <= y).saturating_sub(2);
        for (p, lines) in self.paragraphs.iter().enumerate().skip(first) {
            for (l, line) in lines.iter().enumerate() {
                if y < self.tops[p] + line.top + line.height {
                    return (p, l);
                }
            }
        }
        let p = self.paragraphs.len() - 1;
        (p, self.paragraphs[p].len() - 1)
    }

    /// Where a click puts the insertion point: the character edge nearest to `x` on the line
    /// at `y`. Left of a line that is its start; right of it its end, before the spaces a
    /// wrapped line ends with.
    pub fn hit(&self, x: f64, y: f64) -> Position {
        let (p, l) = self.line_at(y);
        self.nearest(p, l, x)
    }

    /// The character under a point, as the position before it: the one whose span holds `x`,
    /// the first left of the line, the last right of it (its last space for a wrapped line).
    pub fn char_at(&self, x: f64, y: f64) -> Position {
        let (p, l) = self.line_at(y);
        let line = &self.paragraphs[p][l];
        let edges = &line.edges;
        let at = (1..edges.len())
            .find(|&i| x < line.click_edge(i).1 + 1.0)
            .map_or_else(|| edges.get(edges.len().saturating_sub(2)).0, |i| edges.get(i - 1).0);
        Position::new(p, at)
    }

    /// The line a position is on: a position where one line ends and the next starts belongs
    /// to the next, except at the end of the paragraph.
    pub fn line_of(&self, pos: Position) -> usize {
        let lines = &self.paragraphs[pos.paragraph];
        lines.iter().rposition(|l| l.range.start <= pos.offset).unwrap_or(0)
    }

    /// The horizontal position of the insertion point at `pos`.
    pub fn x_of(&self, pos: Position) -> f64 {
        let line = &self.paragraphs[pos.paragraph][self.line_of(pos)];
        line.caret(pos.offset).unwrap_or(0.0)
    }

    /// The edge on a line nearest to `x`; a tie goes to the right (M2: a click exactly halfway
    /// across a character goes after it). On every line but a paragraph's last, the edge at the
    /// very end (the start of the next line) is left out.
    pub(crate) fn nearest(&self, paragraph: usize, line: usize, x: f64) -> Position {
        let lines = &self.paragraphs[paragraph];
        let edges = lines[line].edges.len();
        let usable = if line + 1 < lines.len() { edges - 1 } else { edges };
        let mut best = lines[line].click_edge(0);
        for e in (0..usable).map(|i| lines[line].click_edge(i)) {
            if (e.1 - x).abs() <= (best.1 - x).abs() {
                best = e;
            }
        }
        Position::new(paragraph, best.0)
    }

    /// The end of a line without a space there, as after a hyphen, in a word longer than a line or in Chinese: the
    /// next line's start is the same place.
    pub(crate) fn unspaced_end(&self, story: &Story, paragraph: usize, line: usize) -> Option<Position> {
        let end = self.paragraphs[paragraph].get(line + 1)?.range.start;
        let last = story.paragraphs[paragraph].text()[..end].chars().next_back()?;
        (!last.is_whitespace()).then(|| Position::new(paragraph, end))
    }

    /// The line before (`-1`) or after (`1`) a line, across paragraphs.
    pub(crate) fn step(&self, paragraph: usize, line: usize, dir: i32) -> Option<(usize, usize)> {
        if dir < 0 {
            if line > 0 {
                Some((paragraph, line - 1))
            } else if paragraph > 0 {
                Some((paragraph - 1, self.paragraphs[paragraph - 1].len() - 1))
            } else {
                None
            }
        } else if line + 1 < self.paragraphs[paragraph].len() {
            Some((paragraph, line + 1))
        } else if paragraph + 1 < self.paragraphs.len() {
            Some((paragraph + 1, 0))
        } else {
            None
        }
    }
}

/// The selection: from `anchor` to `active`, the end that moves; empty when they are equal.
/// `goal_x` is the horizontal position kept over vertical moves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Selection {
    pub anchor: Position,
    pub active: Position,
    pub goal_x: Option<f64>,
}

impl Selection {
    pub fn caret(at: Position) -> Selection {
        Selection { anchor: at, active: at, goal_x: None }
    }

    pub fn is_empty(&self) -> bool {
        self.anchor == self.active
    }

    pub fn start(&self) -> Position {
        self.anchor.min(self.active)
    }

    pub fn end(&self) -> Position {
        self.anchor.max(self.active)
    }

    /// Whether it ends at the start of a paragraph after the one it starts in. A table right before that
    /// paragraph is selected (T18 tobravo).
    pub fn stops_short(&self) -> bool {
        let (start, end) = (self.start(), self.end());
        end.offset == 0 && end.paragraph > start.paragraph
    }

    /// The paragraphs it touches, that one left out.
    pub fn paragraphs(&self) -> RangeInclusive<usize> {
        self.start().paragraph..=self.end().paragraph - usize::from(self.stops_short())
    }

    /// Where a movement key without Shift goes from: the keys that go back from the start, the others
    /// from the end, whichever way it was made with the mouse (K7).
    pub fn leave(&self, mv: Move) -> Position {
        if mv.back() { self.start() } else { self.end() }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    /// ← and →.
    Left,
    Right,
    /// ⌥← and ⌥→.
    WordLeft,
    WordRight,
    /// ⌘← and ⌘→.
    LineStart,
    LineEnd,
    /// ↑ and ↓ (and Control with them).
    Up,
    Down,
    /// ⌥↑ and ⌥↓.
    WordUp,
    WordDown,
    /// ⌘↑ and ⌘↓ in a table's cell: its first or last line, keeping the horizontal position.
    Top,
    Bottom,
    /// What other programs have today and WriteNow has not, or not so (docs/deviations.md). They go on from
    /// a selection's start or end: to the start of the word before, to the end of the next word,
    PreviousWord,
    WordEnd,
    /// or to its start, but no further than the paragraph's end;
    NextWord,
    /// to the start or the end of the paragraph, or of the one before or after it, or to the next one's start;
    ParagraphStart,
    ParagraphEnd,
    NextParagraph,
    /// to those of the paragraph, and no further;
    ThisParagraphStart,
    ThisParagraphEnd,
    /// a window's height up or down, with the window;
    PageUp,
    PageDown,
    /// and to the start and the end of the main text, or of all headers, footers or notes.
    DocumentStart,
    DocumentEnd,
}

impl Move {
    /// Whether it goes towards the start of the text.
    pub fn back(self) -> bool {
        use Move::*;
        matches!(self, Left | WordLeft | LineStart | Up | WordUp | Top)
            || matches!(self, PreviousWord | ParagraphStart | ThisParagraphStart | PageUp | DocumentStart)
    }

    /// One of those that WriteNow has not, by the name its key has here (`Session::key`).
    pub fn named(name: &str) -> Option<Move> {
        Some(match name {
            "word-left" => Move::PreviousWord,
            "word-right" => Move::WordEnd,
            "word-next" => Move::NextWord,
            "paragraph-start" => Move::ParagraphStart,
            "paragraph-end" => Move::ParagraphEnd,
            "paragraph-next" => Move::NextParagraph,
            "this-paragraph-start" => Move::ThisParagraphStart,
            "this-paragraph-end" => Move::ThisParagraphEnd,
            "page-up" => Move::PageUp,
            "page-down" => Move::PageDown,
            "document-start" => Move::DocumentStart,
            "document-end" => Move::DocumentEnd,
            _ => return None,
        })
    }

    /// Whether it is one of those.
    pub fn of_today(self) -> bool {
        use Move::*;
        let stays = matches!(self, ThisParagraphStart | ThisParagraphEnd);
        stays || self.goes_on() || self.leaves()
    }

    /// Whether it is one of those that go along the text from one paragraph to the next.
    fn goes_on(self) -> bool {
        use Move::*;
        matches!(self, PreviousWord | WordEnd | NextWord | ParagraphStart | ParagraphEnd | NextParagraph)
    }

    /// Whether it goes by the window or to the text's ends, and so out of a cell or a note at once.
    pub fn leaves(self) -> bool {
        self.pages() || matches!(self, Move::DocumentStart | Move::DocumentEnd)
    }

    pub fn pages(self) -> bool {
        matches!(self, Move::PageUp | Move::PageDown)
    }

    /// Whether it goes along the text, and so from the end of a cell or a note to the start of the next.
    pub fn along(self) -> bool {
        self.level() || self.goes_on()
    }

    /// ← and →, also with ⌥: without Shift they only end a selection (K7).
    pub fn level(self) -> bool {
        matches!(self, Move::Left | Move::Right | Move::WordLeft | Move::WordRight)
    }
}

/// What makes a word by itself, for the keyboard as for a double click: letters and digits, the
/// signs of money and %, a hyphen, a space that does not break and what stands for a page number, a
/// footnote's reference or a header's marker (M4). (WriteNow took thirty letters of Mac OS Roman, Ê, Ÿ and ƒ among
/// them, for signs: docs/deviations.md.)
fn is_word_char(c: char) -> bool {
    match c {
        // Accents on their own.
        '\u{2b0}'..='\u{2ff}' => false,
        '$' | '%' | '-' | '¢' | '£' | '¥' | '€' | '\u{a0}' | '\u{ad}' => true,
        special::PAGE_NUMBER | special::FOOTNOTE | special::HEADER | special::FOOTER => true,
        c => c.is_alphanumeric(),
    }
}

/// Whether `c` belongs to a word between the characters before and after it: an apostrophe between
/// two letters or digits, a full stop before a digit and a comma between two digits ("Don't", "3.14",
/// ".5", "12,345"; not "e.g", M4).
fn in_word(before: Option<char>, c: char, after: Option<char>) -> bool {
    let digit = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit());
    let letter = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() && is_word_char(c));
    match c {
        '\'' | '\u{2019}' => letter(before) && letter(after),
        '.' => digit(after),
        ',' => digit(before) && digit(after),
        c => is_word_char(c),
    }
}

fn char_before(story: &Story, pos: Position) -> Option<char> {
    let text = story.paragraphs[pos.paragraph].text();
    text[cluster::start(text, pos.offset)..pos.offset].chars().next()
}

fn char_after(story: &Story, pos: Position) -> Option<char> {
    story.paragraphs[pos.paragraph].text()[pos.offset..].chars().next()
}

/// One character back, across a paragraph mark; None at the start.
fn back(story: &Story, pos: Position) -> Option<Position> {
    match cluster::start(story.paragraphs[pos.paragraph].text(), pos.offset) {
        to if to < pos.offset => Some(Position::new(pos.paragraph, to)),
        _ if pos.paragraph > 0 => {
            Some(Position::new(pos.paragraph - 1, story.paragraphs[pos.paragraph - 1].text().len()))
        }
        _ => None,
    }
}

/// One character on; None at the end.
fn forward(story: &Story, pos: Position) -> Option<Position> {
    match cluster::end(story.paragraphs[pos.paragraph].text(), pos.offset) {
        to if to > pos.offset => Some(Position::new(pos.paragraph, to)),
        _ if pos.paragraph + 1 < story.paragraphs.len() => Some(Position::new(pos.paragraph + 1, 0)),
        _ => None,
    }
}

/// Whether the character after `pos` belongs to a word. A paragraph mark separates words.
fn word_after(story: &Story, pos: Position) -> bool {
    let text = story.paragraphs[pos.paragraph].text();
    let next = text[cluster::end(text, pos.offset)..].chars().next();
    char_after(story, pos).is_some_and(|c| in_word(char_before(story, pos), c, next))
}

/// Whether the character before `pos` belongs to a word.
fn word_before(story: &Story, pos: Position) -> bool {
    let before =
        Position::new(pos.paragraph, cluster::start(story.paragraphs[pos.paragraph].text(), pos.offset));
    char_before(story, pos).is_some_and(|c| in_word(char_before(story, before), c, char_after(story, pos)))
}

pub(crate) fn word_left(story: &Story, mut pos: Position) -> Position {
    while !word_before(story, pos) {
        match back(story, pos) {
            Some(p) => pos = p,
            None => return pos,
        }
    }
    while word_before(story, pos) {
        pos = back(story, pos).expect("a character before");
    }
    pos
}

/// On to the end of the next word. A full stop that is no part of a word takes the character after it
/// along, so that a word of one letter there is passed over: from "U" in "U.S.A. five" to the end of
/// "five", and in "e.g. this" to that of "this" (M4 arrows, arrows2). ⌥← has nothing like it.
fn word_right(story: &Story, mut pos: Position) -> Position {
    while !word_after(story, pos) {
        let text = story.paragraphs[pos.paragraph].text();
        if text[pos.offset..].starts_with('.') && pos.offset + 1 < text.len() {
            pos.offset += 1;
        }
        match forward(story, pos) {
            Some(p) => pos = p,
            None => return pos,
        }
    }
    while word_after(story, pos) {
        pos = forward(story, pos).expect("a character after");
    }
    pos
}

/// Whether a table stands where one paragraph ends and the next one starts.
fn table_between(story: &Story, from: Position, to: Position) -> bool {
    from.paragraph != to.paragraph
        && story.paragraphs[from.paragraph.max(to.paragraph)].table_before.is_some()
}

/// Where one of today's movements goes from a place in a story. By words it stops at a table, from where the
/// next one goes into it, but not with a selection to be made longer (`over`), which takes the table along.
fn move_today(story: &Story, mut pos: Position, mv: Move, over: bool) -> Position {
    let end = |p: usize| Position::new(p, story.paragraphs[p].text().len());
    let step = |pos: Position| {
        let to = if mv.back() { back(story, pos) } else { forward(story, pos) };
        to.filter(|&to| over || !table_between(story, pos, to))
    };
    match mv {
        Move::PreviousWord | Move::WordEnd => {
            let word = |pos| if mv.back() { word_before(story, pos) } else { word_after(story, pos) };
            while !word(pos) {
                match step(pos) {
                    Some(to) => pos = to,
                    None => return pos,
                }
            }
            while word(pos) {
                pos = step(pos).expect("a character of the word");
            }
            pos
        }
        Move::NextWord if pos == end(pos.paragraph) => step(pos).unwrap_or(pos),
        Move::NextWord => {
            let last = end(pos.paragraph);
            for word in [true, false] {
                while pos != last && word_after(story, pos) == word {
                    pos = step(pos).expect("a character before the end");
                }
            }
            pos
        }
        Move::ParagraphStart => match pos.offset {
            0 => Position::new(pos.paragraph.saturating_sub(1), 0),
            _ => Position::new(pos.paragraph, 0),
        },
        Move::ParagraphEnd | Move::NextParagraph => {
            let last = pos.paragraph + 1 == story.paragraphs.len();
            match mv {
                _ if last => end(pos.paragraph),
                Move::NextParagraph => Position::new(pos.paragraph + 1, 0),
                _ if pos == end(pos.paragraph) => end(pos.paragraph + 1),
                _ => end(pos.paragraph),
            }
        }
        Move::ThisParagraphStart => Position::new(pos.paragraph, 0),
        Move::ThisParagraphEnd => end(pos.paragraph),
        mv if mv.back() => Position::new(0, 0),
        _ => story.end(),
    }
}

/// Where a movement along the text ends that comes from outside to the start of a paragraph, or, going back,
/// to its end.
pub(crate) fn enter(story: &Story, paragraph: usize, mv: Move) -> Position {
    let (start, end) =
        (Position::new(paragraph, 0), Position::new(paragraph, story.paragraphs[paragraph].text().len()));
    match mv {
        Move::WordLeft => word_left(story, end),
        Move::WordRight => word_right(story, start),
        Move::PreviousWord => move_today(story, end, mv, false),
        Move::WordEnd => move_today(story, start, mv, false),
        Move::ParagraphEnd => end,
        Move::ParagraphStart => start,
        mv if mv.back() => end,
        _ => start,
    }
}

/// After ⌥↑ or ⌥↓: inside a word, on to its end; at its start or end or the paragraph's (K7 align-oup),
/// stay; elsewhere on to the start of the next word (K4 words1 to words8; K2 has the horizontal position halfway across
/// the space after a word twice, which the ends in those are not).
pub(crate) fn snap_to_word(story: &Story, pos: Position) -> Position {
    match (word_before(story, pos), word_after(story, pos)) {
        (true, true) => return word_right(story, pos),
        (false, false) => {}
        _ => return pos,
    }
    let mut p = pos;
    while !word_after(story, p) && p.offset < story.paragraphs[p.paragraph].text().len() {
        p = forward(story, p).expect("a character after");
    }
    p
}

/// Applies a movement key; with `extend` (Shift) the anchor stays and the selection grows or
/// shrinks.
pub fn move_selection(story: &Story, layout: &Layout, sel: Selection, mv: Move, extend: bool) -> Selection {
    // Without Shift, ← and → on a selection, also with ⌥, go to its start or end; the other keys go on
    // from there (K7).
    let from = if extend { sel.active } else { sel.leave(mv) };
    if !extend && !sel.is_empty() && mv.level() {
        return Selection::caret(from);
    }
    let mut goal_x = None;
    let to = match mv {
        Move::Left => back(story, from).unwrap_or(from),
        Move::Right => forward(story, from).unwrap_or(from),
        Move::WordLeft => word_left(story, from),
        Move::WordRight => word_right(story, from),
        Move::LineStart | Move::LineEnd => {
            let lines = &layout.paragraphs[from.paragraph];
            let i = layout.line_of(from);
            let line = &lines[i];
            let end = if i + 1 < lines.len() {
                // Before the trailing spaces' last character: the next line's start is a
                // different place (K9 end).
                line.edges.get(line.edges.len() - 2).0
            } else {
                line.range.end
            };
            Position::new(from.paragraph, if mv == Move::LineStart { line.range.start } else { end })
        }
        Move::Up | Move::Down | Move::WordUp | Move::WordDown => {
            let x = sel.goal_x.unwrap_or_else(|| layout.x_of(from));
            goal_x = Some(x);
            let dir = if matches!(mv, Move::Up | Move::WordUp) { -1 } else { 1 };
            let target = match layout.step(from.paragraph, layout.line_of(from), dir) {
                Some((p, l)) => layout.nearest(p, l, x),
                // Up on the first line goes to the start of the text; Down on the last line to its
                // end (K9 first, last).
                None if dir < 0 => Position::new(0, 0),
                None => {
                    let last = story.paragraphs.len() - 1;
                    Position::new(last, story.paragraphs[last].text().len())
                }
            };
            if matches!(mv, Move::WordUp | Move::WordDown) { snap_to_word(story, target) } else { target }
        }
        Move::Top | Move::Bottom => {
            let x = sel.goal_x.unwrap_or_else(|| layout.x_of(from));
            goal_x = Some(x);
            let p = if mv == Move::Top { 0 } else { layout.paragraphs.len() - 1 };
            let l = if mv == Move::Top { 0 } else { layout.paragraphs[p].len() - 1 };
            // On that line already the insertion point stays (T20 cellcmdup, cellcmddown): in a cell, as
            // elsewhere the session looks for the window's lines.
            if (from.paragraph, layout.line_of(from)) == (p, l) { from } else { layout.nearest(p, l, x) }
        }
        _ => move_today(story, from, mv, extend),
    };
    if extend {
        Selection { anchor: sel.anchor, active: to, goal_x }
    } else {
        Selection { anchor: to, active: to, goal_x }
    }
}

/// What a click selects by: characters (one click), words (two) or paragraphs (three).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Char,
    Word,
    Paragraph,
}

/// The start of a mouse selection: what the first click selected, by which unit. A drag with
/// the button held, or a later Shift-click, extends from it by the same unit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Click {
    pub unit: Unit,
    pub from: Position,
    pub to: Position,
}

impl Click {
    /// Whether it was a double click, which selects words.
    pub fn by_words(&self) -> bool {
        self.unit == Unit::Word
    }
}

/// The word of a double click on the character at byte `at` of `text`, as a byte range.
fn click_word(text: &str, at: usize) -> Option<std::ops::Range<usize>> {
    let chars: Vec<(usize, char)> = cluster::clusters(text).map(|c| (c.at, c.head)).collect();
    let i = chars.iter().position(|&(o, _)| o == at)?;
    let char_at = |k: usize| chars.get(k).map(|&(_, c)| c);
    let part = |k: usize| in_word(k.checked_sub(1).and_then(char_at), chars[k].1, char_at(k + 1));
    let end_of = |k: usize| chars.get(k).map_or(text.len(), |&(o, _)| o);
    if !part(i) {
        return Some(at..end_of(i + 1));
    }
    let mut first = i;
    while first > 0 && part(first - 1) {
        first -= 1;
    }
    let mut last = i;
    while last + 1 < chars.len() && part(last + 1) {
        last += 1;
    }
    Some(chars[first].0..end_of(last + 1))
}

/// The end of a paragraph with its mark: the next one's start. The mark of the last one, and of
/// one before a table, has no position of its own: then it is the text's end and `true`.
fn paragraph_end(story: &Story, p: usize) -> (Position, bool) {
    match story.paragraphs.get(p + 1) {
        Some(next) if next.table_before.is_none() => (Position::new(p + 1, 0), false),
        _ => (Position::new(p, story.paragraphs[p].text().len()), true),
    }
}

/// The range a click of `unit` at the character or edge `pos` selects, and whether its end
/// takes a paragraph's mark along (see [`paragraph_end`]).
fn unit_range(story: &Story, unit: Unit, pos: Position) -> (Position, Position, bool) {
    match unit {
        Unit::Char => (pos, pos, false),
        Unit::Word => match click_word(story.paragraphs[pos.paragraph].text(), pos.offset) {
            Some(r) => (Position::new(pos.paragraph, r.start), Position::new(pos.paragraph, r.end), false),
            None => (pos, pos, false),
        },
        Unit::Paragraph => {
            let (end, mark) = paragraph_end(story, pos.paragraph);
            (Position::new(pos.paragraph, 0), end, mark)
        }
    }
}

/// The position a click of `unit` uses: the nearest edge for one click, the character under
/// the pointer for more.
fn click_pos(layout: &Layout, unit: Unit, x: f64, y: f64) -> Position {
    if unit == Unit::Char { layout.hit(x, y) } else { layout.char_at(x, y) }
}

/// A click (`count` 1, 2 or 3 in a row) at `x`, `y`: the selection it makes, whether its end
/// takes a paragraph's mark along that has no position (see [`paragraph_end`]), and what a drag
/// or a later Shift-click extends from.
pub fn click(story: &Story, layout: &Layout, x: f64, y: f64, count: u8) -> (Selection, bool, Click) {
    let unit = match count {
        0 | 1 => Unit::Char,
        2 => Unit::Word,
        _ => Unit::Paragraph,
    };
    let (from, to, mark) = if unit != Unit::Paragraph && y >= layout.height() {
        // One click or two anywhere below the text go to its end (M1 below; M3 below, belowone).
        let last = story.paragraphs.len() - 1;
        let end = Position::new(last, story.paragraphs[last].text().len());
        (end, end, false)
    } else if unit == Unit::Word && right_of_line(layout, x, y) {
        // So does a double click right of a line, to the line's end (M3).
        let at = layout.hit(x, y);
        (at, at, false)
    } else {
        unit_range(story, unit, click_pos(layout, unit, x, y))
    };
    (Selection { anchor: from, active: to, goal_x: None }, mark, Click { unit, from, to })
}

/// Whether a point is right of its line's text (M3 past7: one pixel is enough).
fn right_of_line(layout: &Layout, x: f64, y: f64) -> bool {
    let (p, l) = layout.line_at(y);
    layout.paragraphs[p][l].edges.last().is_none_or(|e| x > e.1)
}

/// Dragging to, or Shift-clicking at, `x`, `y`: the selection runs from the far end of what the
/// first click selected to the far end of the same unit at the pointer. Past a line's end it
/// takes the line's last space or the paragraph's mark along (V7 scan, scanline), but only in a `drag`:
/// a Shift-click ends where a click goes (PA1 over-end, over-enddrag, over-endleft). Above the text it
/// runs to its start and below it to its end, wherever `x` is (M4 dragabove to shiftbelow). In a table a
/// Shift-click counts as the end of the line above it, and so does a drag that comes from above, which takes
/// that paragraph's mark along; one from below takes the table (T20 dragin to bigup).
pub fn extend(
    story: &Story,
    layout: &Layout,
    start: &Click,
    x: f64,
    y: f64,
    drag: bool,
) -> (Selection, Past) {
    if let Some(p) = table_at(story, layout, y) {
        let end = Position::new(p - 1, story.paragraphs[p - 1].text().len());
        let select = |anchor, active| Selection { anchor, active, goal_x: None };
        return if start.from > end {
            (select(start.to, end), if drag { Past::Table } else { Past::Nothing })
        } else {
            (select(start.from, end.max(start.to)), if drag { Past::Mark } else { Past::Nothing })
        };
    }
    let (from, to, mark) = if start.unit == Unit::Char && y < 0.0 {
        (Position::new(0, 0), Position::new(0, 0), false)
    } else if start.unit == Unit::Char && y >= layout.height() {
        let (at, mark) = paragraph_end(story, story.paragraphs.len() - 1);
        (at, at, mark && drag)
    } else if start.unit == Unit::Char && !drag {
        let at = layout.hit(x, y);
        (at, at, false)
    } else if start.unit == Unit::Char {
        let (p, l) = layout.line_at(y);
        let lines = &layout.paragraphs[p];
        let end = lines[l].edges.last().map_or(0.0, |e| e.1);
        if l + 1 < lines.len() {
            let last = lines[l].edges.len() - 1;
            let before = lines[l].edges.get(last.saturating_sub(1)).1;
            let past = x - before >= end - x;
            let at = if past { Position::new(p, lines[l].range.end) } else { layout.hit(x, y) };
            (at, at, false)
        } else if x - end >= lines[l].height / 3.0 {
            // The mark counts from 6 pixels past the text in Geneva 12, 10 or 11 in Geneva 24 (V7
            // scan, scanend, scanbig); what WriteNow measures there is unknown, a third of the
            // line's height fits both.
            let (at, mark) = paragraph_end(story, p);
            (at, at, mark)
        } else {
            let at = layout.hit(x, y);
            (at, at, false)
        }
    } else {
        unit_range(story, start.unit, click_pos(layout, start.unit, x, y))
    };
    if from < start.from {
        (Selection { anchor: start.to, active: from, goal_x: None }, Past::Nothing)
    } else {
        let past = if mark { Past::Mark } else { Past::Nothing };
        (Selection { anchor: start.from, active: to.max(start.to), goal_x: None }, past)
    }
}

/// What a drag takes along that the selection's places do not tell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Past {
    Nothing,
    /// The mark of the paragraph it ends in (see [`paragraph_end`]).
    Mark,
    /// It starts with the table after the paragraph it starts at the end of, not with that one's mark.
    Table,
}

/// The paragraph after the table at a height in the text, unless the story starts with it.
fn table_at(story: &Story, layout: &Layout, y: f64) -> Option<usize> {
    (1..story.paragraphs.len()).find(|&p| {
        let table = story.paragraphs[p].table_before.as_deref();
        table.is_some_and(|t| {
            let top = layout.table_top(p, t);
            (top..top + t.height()).contains(&y)
        })
    })
}

/// Delete (backspace) and forward delete (also ⌥Delete): removes the selection, or the
/// character before or after the insertion point. Returns the new insertion point.
pub fn delete(story: &mut Story, sel: Selection, forward_delete: bool) -> Position {
    let (from, to) = if !sel.is_empty() {
        story.take_out(sel.start(), sel.end());
        return sel.start();
    } else if forward_delete {
        (sel.active, forward(story, sel.active).unwrap_or(sel.active))
    } else {
        (back(story, sel.active).unwrap_or(sel.active), sel.active)
    };
    story.delete(from, to);
    from
}
