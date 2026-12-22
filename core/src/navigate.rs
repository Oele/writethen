//! Moving the insertion point and extending the selection with the keyboard
//! (spec/keyboard.md, experiments K1 and K2).

use std::ops::Range;

use crate::document::{Position, Story};
use crate::layout::{Metrics, break_lines, line_widths};
use crate::units::Twips;

/// One laid-out line: its byte range in the paragraph and the horizontal position, in pixels
/// from the paper's left edge, of every character edge in it.
#[derive(Clone, Debug)]
pub struct Line {
    pub range: Range<usize>,
    /// (byte offset in the paragraph, x) for each edge from `range.start` to `range.end`.
    pub edges: Vec<(usize, f64)>,
}

/// Where every line and character edge of a story is.
#[derive(Clone, Debug)]
pub struct Layout {
    pub paragraphs: Vec<Vec<Line>>,
}

impl Layout {
    /// Left-aligned layout; other alignments are not yet placed.
    pub fn new(story: &Story, metrics: &dyn Metrics, paper_width: Twips) -> Layout {
        let paragraphs = story
            .paragraphs
            .iter()
            .map(|p| {
                let (first, rest) = line_widths(&p.format, paper_width);
                let ranges = break_lines(p, metrics, first, rest);
                ranges
                    .into_iter()
                    .enumerate()
                    .map(|(i, range)| {
                        let indent = if i == 0 { p.format.first_line } else { p.format.left_margin };
                        let mut x = f64::from(indent.0) / 20.0;
                        let mut edges = vec![(range.start, x)];
                        for (at, c) in p.text()[range.clone()].char_indices() {
                            let at = range.start + at;
                            x += if c == '\u{ad}' { 0.0 } else { metrics.advance(p.format_at(at), c) };
                            edges.push((at + c.len_utf8(), x));
                        }
                        Line { range, edges }
                    })
                    .collect()
            })
            .collect();
        Layout { paragraphs }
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
        line.edges.iter().find(|(at, _)| *at == pos.offset).map_or(0.0, |(_, x)| *x)
    }

    /// The edge on a line nearest to `x`; a tie goes to the left. On every line but a
    /// paragraph's last, the edge at the very end (the start of the next line) is left out.
    fn nearest(&self, paragraph: usize, line: usize, x: f64) -> Position {
        let lines = &self.paragraphs[paragraph];
        let edges = &lines[line].edges;
        let usable = if line + 1 < lines.len() { &edges[..edges.len() - 1] } else { &edges[..] };
        let mut best = usable[0];
        for &e in usable {
            if (e.1 - x).abs() < (best.1 - x).abs() {
                best = e;
            }
        }
        Position::new(paragraph, best.0)
    }

    /// The line before (`-1`) or after (`1`) a line, across paragraphs.
    fn step(&self, paragraph: usize, line: usize, dir: i32) -> Option<(usize, usize)> {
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
}

/// Letters and digits make words; everything else separates them. (Apostrophes, hyphens and
/// other punctuation inside words are untested.)
fn is_word_char(c: char) -> bool {
    c.is_alphanumeric()
}

fn char_before(story: &Story, pos: Position) -> Option<char> {
    story.paragraphs[pos.paragraph].text()[..pos.offset].chars().next_back()
}

fn char_after(story: &Story, pos: Position) -> Option<char> {
    story.paragraphs[pos.paragraph].text()[pos.offset..].chars().next()
}

/// One character back, across a paragraph mark; None at the start.
fn back(story: &Story, pos: Position) -> Option<Position> {
    match char_before(story, pos) {
        Some(c) => Some(Position::new(pos.paragraph, pos.offset - c.len_utf8())),
        None if pos.paragraph > 0 => {
            Some(Position::new(pos.paragraph - 1, story.paragraphs[pos.paragraph - 1].text().len()))
        }
        None => None,
    }
}

/// One character on; None at the end.
fn forward(story: &Story, pos: Position) -> Option<Position> {
    match char_after(story, pos) {
        Some(c) => Some(Position::new(pos.paragraph, pos.offset + c.len_utf8())),
        None if pos.paragraph + 1 < story.paragraphs.len() => Some(Position::new(pos.paragraph + 1, 0)),
        None => None,
    }
}

/// The character after `pos` as a word character, treating a paragraph mark as a separator.
fn word_after(story: &Story, pos: Position) -> bool {
    char_after(story, pos).is_some_and(is_word_char)
}

fn word_before(story: &Story, pos: Position) -> bool {
    char_before(story, pos).is_some_and(is_word_char)
}

fn word_left(story: &Story, mut pos: Position) -> Position {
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

fn word_right(story: &Story, mut pos: Position) -> Position {
    while !word_after(story, pos) {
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

/// After ⌥↑ or ⌥↓: inside a word, on to its end; between words, on to the start of the next;
/// at the start of a word, stay.
fn snap_to_word(story: &Story, pos: Position) -> Position {
    if word_after(story, pos) && !word_before(story, pos) {
        return pos;
    }
    if word_after(story, pos) {
        return word_right(story, pos);
    }
    let mut p = pos;
    while !word_after(story, p) {
        match forward(story, p) {
            Some(q) => p = q,
            None => return p,
        }
    }
    p
}

/// Applies a movement key; with `extend` (Shift) the anchor stays and the selection grows or
/// shrinks.
pub fn move_selection(story: &Story, layout: &Layout, sel: Selection, mv: Move, extend: bool) -> Selection {
    // Without Shift, ← and → on a selection go to its start or end.
    if !extend && !sel.is_empty() {
        match mv {
            Move::Left => return Selection::caret(sel.start()),
            Move::Right => return Selection::caret(sel.end()),
            _ => {}
        }
    }
    let from = sel.active;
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
                // different place. (The exact end on a wrapped line is untested.)
                line.edges[line.edges.len() - 2].0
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
                // Up on the first line goes to the start of the text; Down on the last line to
                // its end (the latter untested).
                None if dir < 0 => Position::new(0, 0),
                None => {
                    let last = story.paragraphs.len() - 1;
                    Position::new(last, story.paragraphs[last].text().len())
                }
            };
            if matches!(mv, Move::WordUp | Move::WordDown) { snap_to_word(story, target) } else { target }
        }
    };
    if extend {
        Selection { anchor: sel.anchor, active: to, goal_x }
    } else {
        Selection { anchor: to, active: to, goal_x }
    }
}

/// Delete (backspace) and forward delete (also ⌥Delete): removes the selection, or the
/// character before or after the insertion point. Returns the new insertion point.
pub fn delete(story: &mut Story, sel: Selection, forward_delete: bool) -> Position {
    let (from, to) = if !sel.is_empty() {
        (sel.start(), sel.end())
    } else if forward_delete {
        (sel.active, forward(story, sel.active).unwrap_or(sel.active))
    } else {
        (back(story, sel.active).unwrap_or(sel.active), sel.active)
    };
    story.delete(from, to);
    from
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::CharFormat;
    use crate::layout::BitmapMetrics;

    /// Replays the K1 and K2 variants on the lab's Geneva 12 metrics: the keys, then "#", and
    /// compares the text with WriteNow's (line breaks removed).
    #[test]
    fn lab_keyboard_k1_k2() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = BitmapMetrics::parse(&metrics);
        let k2_text = "The quick brown fox jumps over the lazy dog, while seven well-known wizards quietly hex the jovial boxer; meanwhile a sphinx of black quartz judges my vow (and five boxing wizards jump quickly over 12,345 hazy mountains). Pack my box with five dozen liquor jugs, then grab every last waltzing nymph for quick jigs and vex the bad fjord: \u{201c}How razorback-jumping frogs can level six piqued gymnasts!\u{201d} Amazingly few discotheques provide jukeboxes.";
        use Move::*;
        // (experiment, variant, keys as (move, shift) or delete markers)
        #[derive(Clone, Copy)]
        enum K {
            M(Move, bool),
            Back,
            Fwd,
            /// ⌘↑ in a document shorter than the window: the first line.
            Top,
            /// ⇧⌘↑.
            TopExtend,
            /// ⌘↓ likewise: the last line.
            Bottom,
            Skip,
        }
        use K::*;
        let variants: Vec<(&str, &str, Vec<K>)> = vec![
            ("K1", "none", vec![]),
            ("K1", "left3", vec![M(Left, false); 3]),
            ("K1", "up", vec![M(Up, false)]),
            ("K1", "up2", vec![M(Up, false); 2]),
            ("K1", "up3", vec![M(Up, false); 3]),
            ("K1", "upright", vec![M(Up, false), M(Right, false)]),
            ("K1", "updown", vec![M(Up, false), M(Up, false), M(Down, false)]),
            ("K1", "optleft", vec![M(WordLeft, false)]),
            ("K1", "optleft2", vec![M(WordLeft, false); 2]),
            ("K1", "optleft4", vec![M(WordLeft, false); 4]),
            ("K1", "optright", vec![M(WordLeft, false), M(WordLeft, false), M(WordRight, false)]),
            ("K1", "cmdleft", vec![M(LineStart, false)]),
            ("K1", "cmdright", vec![M(LineStart, false), M(LineEnd, false)]),
            ("K1", "cmdup", vec![Top]),
            ("K1", "cmddown", vec![Top, Bottom]),
            ("K1", "optup", vec![M(WordUp, false)]),
            ("K1", "optdown", vec![Top, M(WordDown, false)]),
            ("K1", "home", vec![Skip]),
            ("K1", "end", vec![Top, Skip]),
            ("K1", "shleft3", vec![M(Left, true); 3]),
            ("K1", "shup", vec![M(Up, true)]),
            ("K1", "shoptleft", vec![M(WordLeft, true)]),
            ("K1", "shoptleft2", vec![M(WordLeft, true); 2]),
            ("K1", "shcmdleft", vec![M(LineStart, true)]),
            ("K1", "shcmdup", vec![TopExtend]),
            ("K1", "shleftright", vec![M(Left, true), M(Left, true), M(Right, true)]),
            ("K1", "leftaftersel", vec![M(WordLeft, true), M(Left, false)]),
            ("K1", "rightaftersel", vec![M(WordLeft, true), M(Right, false)]),
            ("K1", "backspace", vec![Back, Back]),
            ("K1", "optbackspace", vec![Fwd]),
            ("K1", "fwddelete", vec![Top, Fwd, Fwd]),
            ("K2", "up", vec![M(Up, false)]),
            ("K2", "up2", vec![M(Up, false); 2]),
            ("K2", "up4", vec![M(Up, false); 4]),
            ("K2", "optup", vec![M(WordUp, false)]),
            ("K2", "optup2", vec![M(WordUp, false); 2]),
            ("K2", "optup3", vec![M(WordUp, false); 3]),
            ("K2", "optdown", vec![M(WordUp, false), M(WordUp, false), M(WordDown, false)]),
            ("K2", "top", vec![Top]),
            ("K2", "topoptdown", vec![Top, M(WordDown, false)]),
            ("K2", "topoptdown2", vec![Top, M(WordDown, false), M(WordDown, false)]),
            ("K2", "topleftoptdown", vec![Top, M(LineStart, false), M(WordDown, false)]),
            ("K2", "optdel", vec![Top, M(LineStart, false), M(WordRight, false), Fwd]),
            (
                "K2",
                "optdelmid",
                vec![
                    Top,
                    M(LineStart, false),
                    M(WordRight, false),
                    M(WordRight, false),
                    M(Left, false),
                    M(Left, false),
                    Fwd,
                ],
            ),
            ("K2", "ctrlup", vec![M(Up, false)]),
            ("K2", "pageup", vec![Skip]),
        ];
        let mut failures = Vec::new();
        let mut seen = 0;
        for (exp, name, keys) in variants {
            let Ok(want) = std::fs::read(lab.join(format!("docs/{exp}/{name}.txt"))) else { continue };
            let want: String = crate::mac_roman::decode(&want).chars().filter(|&c| c != '\r').collect();
            let mut story = Story::default();
            let text = if exp == "K1" {
                "Alpha bravo charlie.\rDelta echo foxtrot.\rGolf hotel india.".to_owned()
            } else {
                format!("{k2_text}\rGolf hotel india.")
            };
            let plain = CharFormat::default();
            let end = story.insert(Position::new(0, 0), &text, &plain);
            let mut sel = Selection::caret(end);
            for k in keys {
                let layout = Layout::new(&story, &metrics, crate::document::Paper::LETTER.width);
                match k {
                    M(mv, extend) => sel = move_selection(&story, &layout, sel, mv, extend),
                    Back | Fwd => sel = Selection::caret(delete(&mut story, sel, matches!(k, Fwd))),
                    Top | TopExtend | Bottom => {
                        // The top or bottom line in the window, keeping the horizontal position.
                        let x = sel.goal_x.unwrap_or_else(|| layout.x_of(sel.active));
                        let (p, l) = if matches!(k, Top | TopExtend) {
                            (0, 0)
                        } else {
                            let p = layout.paragraphs.len() - 1;
                            (p, layout.paragraphs[p].len() - 1)
                        };
                        let to = layout.nearest(p, l, x);
                        let anchor = if matches!(k, TopExtend) { sel.anchor } else { to };
                        sel = Selection { anchor, active: to, goal_x: Some(x) };
                    }
                    Skip => {}
                }
            }
            if !sel.is_empty() {
                story.delete(sel.start(), sel.end());
            }
            story.insert(sel.start(), "#", &plain);
            let got: String = story.text().chars().filter(|&c| c != '\r').collect();
            if got != want {
                failures.push(format!("{exp} {name}:\n  WriteNow: {want}\n  ours:     {got}"));
            }
            seen += 1;
        }
        assert_eq!(seen, 46, "K1 and K2 documents found");
        assert!(failures.is_empty(), "{} of {seen} differ:\n{}", failures.len(), failures.join("\n"));
    }
}
