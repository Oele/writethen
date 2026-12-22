//! Moving the insertion point and selecting, with the keyboard (spec/keyboard.md, experiments
//! K1 and K2) and the mouse (spec/mouse.md, experiment M1).

use crate::document::{Position, Story};
use crate::layout::{Frame, Line, Metrics, lay_out};
use crate::units::Twips;

/// Where every line and character edge of a story is.
#[derive(Clone, Debug)]
pub struct Layout {
    pub paragraphs: Vec<Vec<Line>>,
    /// The top of each paragraph, from the top of the story's first line.
    pub tops: Vec<f64>,
}

impl Layout {
    /// Left-aligned layout; other alignments are not yet placed.
    pub fn new(story: &Story, metrics: &dyn Metrics, paper_width: Twips) -> Layout {
        let paragraphs: Vec<Vec<Line>> = story
            .paragraphs
            .iter()
            .map(|p| lay_out(p, metrics, &Frame::new(&p.format, paper_width)))
            .collect();
        let mut tops = Vec::with_capacity(paragraphs.len());
        let mut y = 0.0;
        for lines in &paragraphs {
            tops.push(y);
            y += lines.iter().map(|l| l.height).sum::<f64>();
        }
        Layout { paragraphs, tops }
    }

    /// The line at height `y` from the top of the story: above the first line counts as the
    /// first, below the last as the last.
    pub fn line_at(&self, y: f64) -> (usize, usize) {
        for (p, lines) in self.paragraphs.iter().enumerate() {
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
        let edges = &self.paragraphs[p][l].edges;
        let at = edges
            .windows(2)
            .find(|w| x < w[1].1)
            .map_or_else(|| edges[edges.len().saturating_sub(2)].0, |w| w[0].0);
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
        line.edges.iter().find(|(at, _)| *at == pos.offset).map_or(0.0, |(_, x)| *x)
    }

    /// The edge on a line nearest to `x`; a tie goes to the right (M2: a click exactly halfway
    /// across a character goes after it). On every line but a paragraph's last, the edge at the
    /// very end (the start of the next line) is left out.
    fn nearest(&self, paragraph: usize, line: usize, x: f64) -> Position {
        let lines = &self.paragraphs[paragraph];
        let edges = &lines[line].edges;
        let usable = if line + 1 < lines.len() { &edges[..edges.len() - 1] } else { &edges[..] };
        let mut best = usable[0];
        for &e in usable {
            if (e.1 - x).abs() <= (best.1 - x).abs() {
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

/// Letters and digits make the words of a double click; a hyphen, an apostrophe, a full stop
/// or a comma between two of them joins them into one word ("well-known", "Don't", "3.14",
/// "12,345", "e-mail's"). Every other character is a word of its own, spaces one by one.
fn is_click_word_char(c: char) -> bool {
    c.is_alphanumeric()
}

fn is_click_joiner(c: char) -> bool {
    matches!(c, '-' | '\'' | '\u{2019}' | '.' | ',')
}

/// The word of a double click on the character at byte `at` of `text`, as a byte range.
fn click_word(text: &str, at: usize) -> Option<std::ops::Range<usize>> {
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let i = chars.iter().position(|&(o, _)| o == at)?;
    let word = |k: usize| chars.get(k).is_some_and(|&(_, c)| is_click_word_char(c));
    // Whether the character at k belongs to a word: a word character, or a joiner between two.
    let part = |k: usize| word(k) || (k > 0 && is_click_joiner(chars[k].1) && word(k - 1) && word(k + 1));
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

/// The range a click of `unit` at the character or edge `pos` selects.
fn unit_range(story: &Story, unit: Unit, pos: Position) -> (Position, Position) {
    match unit {
        Unit::Char => (pos, pos),
        Unit::Word => match click_word(story.paragraphs[pos.paragraph].text(), pos.offset) {
            Some(r) => (Position::new(pos.paragraph, r.start), Position::new(pos.paragraph, r.end)),
            None => (pos, pos),
        },
        Unit::Paragraph => {
            let start = Position::new(pos.paragraph, 0);
            let end = if pos.paragraph + 1 < story.paragraphs.len() {
                Position::new(pos.paragraph + 1, 0) // with its paragraph mark
            } else {
                Position::new(pos.paragraph, story.paragraphs[pos.paragraph].text().len())
            };
            (start, end)
        }
    }
}

/// The position a click of `unit` uses: the nearest edge for one click, the character under
/// the pointer for more.
fn click_pos(layout: &Layout, unit: Unit, x: f64, y: f64) -> Position {
    if unit == Unit::Char { layout.hit(x, y) } else { layout.char_at(x, y) }
}

/// A click (`count` 1, 2 or 3 in a row) at `x`, `y`: the selection it makes, and what a drag
/// or a later Shift-click extends from.
pub fn click(story: &Story, layout: &Layout, x: f64, y: f64, count: u8) -> (Selection, Click) {
    let unit = match count {
        0 | 1 => Unit::Char,
        2 => Unit::Word,
        _ => Unit::Paragraph,
    };
    let (from, to) = unit_range(story, unit, click_pos(layout, unit, x, y));
    (Selection { anchor: from, active: to, goal_x: None }, Click { unit, from, to })
}

/// Dragging to, or Shift-clicking at, `x`, `y`: the selection runs from the far end of what the
/// first click selected to the far end of the same unit at the pointer.
pub fn extend(story: &Story, layout: &Layout, start: &Click, x: f64, y: f64) -> Selection {
    let (from, to) = unit_range(story, start.unit, click_pos(layout, start.unit, x, y));
    if from < start.from {
        Selection { anchor: start.to, active: from, goal_x: None }
    } else {
        Selection { anchor: start.from, active: to.max(start.to), goal_x: None }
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
    use crate::layout::ScreenMetrics;

    /// Replays the K1 and K2 variants on the lab's Geneva 12 metrics: the keys, then "#", and
    /// compares the text with WriteNow's (line breaks removed).
    #[test]
    fn lab_keyboard_k1_k2() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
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

    #[derive(Clone, Copy)]
    enum A {
        C(i32, i32),
        D(i32, i32),
        T(i32, i32),
        S(i32, i32),
        Drag(i32, i32, i32, i32),
        DDrag(i32, i32, i32, i32),
    }

    const K2_TEXT: &str = "The quick brown fox jumps over the lazy dog, while seven well-known wizards quietly hex the jovial boxer; meanwhile a sphinx of black quartz judges my vow (and five boxing wizards jump quickly over 12,345 hazy mountains). Pack my box with five dozen liquor jugs, then grab every last waltzing nymph for quick jigs and vex the bad fjord: \u{201c}How razorback-jumping frogs can level six piqued gymnasts!\u{201d} Amazingly few discotheques provide jukeboxes.\rGolf hotel india.";

    /// Replays mouse variants of an experiment: the text, the mouse actions, then "#" typed
    /// over the selection, compared with WriteNow's text. Screen x is paper x + 1; the first
    /// line's top is at screen y 64. Returns how many documents were compared.
    fn replay_mouse(experiment: &str, text: &str, variants: &[(&str, Vec<A>)]) -> usize {
        use A::*;
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return 0 };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return 0 };
        let metrics = ScreenMetrics::parse(&metrics);
        let at = |x: i32, y: i32| (f64::from(x - 1), f64::from(y - 64));
        let mut failures = Vec::new();
        let mut seen = 0;
        for (name, actions) in variants {
            let Ok(want) = std::fs::read(lab.join(format!("docs/{experiment}/{name}.txt"))) else { continue };
            let want: String = crate::mac_roman::decode(&want).chars().filter(|&c| c != '\r').collect();
            let mut story = Story::default();
            let plain = CharFormat::default();
            story.insert(Position::new(0, 0), text, &plain);
            let layout = Layout::new(&story, &metrics, crate::document::Paper::LETTER.width);
            let mut sel = Selection::caret(Position::new(0, 0));
            let mut start = Click { unit: Unit::Char, from: sel.anchor, to: sel.anchor };
            for &a in actions {
                let (s, c) = match a {
                    C(x, y) | Drag(x, y, ..) => {
                        let (x, y) = at(x, y);
                        click(&story, &layout, x, y, 1)
                    }
                    D(x, y) | DDrag(x, y, ..) => {
                        let (x, y) = at(x, y);
                        click(&story, &layout, x, y, 2)
                    }
                    T(x, y) => {
                        let (x, y) = at(x, y);
                        click(&story, &layout, x, y, 3)
                    }
                    S(x, y) => {
                        let (x, y) = at(x, y);
                        (extend(&story, &layout, &start, x, y), start)
                    }
                };
                sel = s;
                start = c;
                if let Drag(_, _, x, y) | DDrag(_, _, x, y) = a {
                    let (x, y) = at(x, y);
                    sel = extend(&story, &layout, &start, x, y);
                }
            }
            if !sel.is_empty() {
                story.delete(sel.start(), sel.end());
            }
            story.insert(sel.start(), "#", &plain);
            let got: String = story.text().chars().filter(|&c| c != '\r').collect();
            if got != want {
                failures.push(format!("{experiment} {name}:\n  WriteNow: {want}\n  ours:     {got}"));
            }
            seen += 1;
        }
        assert!(failures.is_empty(), "{} of {seen} differ:\n{}", failures.len(), failures.join("\n"));
        seen
    }

    #[test]
    fn lab_mouse_m1() {
        use A::*;
        let variants: Vec<(&str, Vec<A>)> = vec![
            ("w156", vec![C(156, 72)]),
            ("w157", vec![C(157, 72)]),
            ("w161", vec![C(161, 72)]),
            ("w162", vec![C(162, 72)]),
            ("w163", vec![C(163, 72)]),
            ("w166", vec![C(166, 72)]),
            ("m220", vec![C(220, 72)]),
            ("m221", vec![C(221, 72)]),
            ("end530", vec![C(530, 72)]),
            ("end600", vec![C(600, 72)]),
            ("left30", vec![C(30, 88)]),
            ("lastend", vec![C(400, 184)]),
            ("below", vec![C(300, 300)]),
            ("gap80", vec![C(161, 80)]),
            ("gap81", vec![C(161, 81)]),
            ("gap82", vec![C(161, 82)]),
            ("dbrown", vec![D(150, 72)]),
            ("dknown", vec![D(490, 72)]),
            ("dwell", vec![D(450, 72)]),
            ("dhyphen", vec![D(467, 72)]),
            ("dspace", vec![D(134, 72)]),
            ("dcomma", vec![D(352, 72)]),
            ("ddigits", vec![D(445, 120)]),
            ("dcomma2", vec![D(459, 120)]),
            ("tline2", vec![T(200, 88)]),
            ("shift", vec![C(161, 72), S(200, 104)]),
            ("shiftback", vec![C(200, 104), S(161, 72)]),
            ("drag", vec![Drag(161, 72, 200, 104)]),
            ("ddrag", vec![DDrag(150, 72, 320, 72)]),
            ("dshift", vec![D(150, 72), S(320, 72)]),
            ("shiftshrink", vec![C(161, 72), S(200, 104), S(300, 72)]),
        ];
        let seen = replay_mouse("M1", K2_TEXT, &variants);
        if std::env::var_os("WRITETHEN_LAB").is_some() {
            assert_eq!(seen, 31, "M1 documents");
        }
    }

    #[test]
    fn lab_mouse_m2() {
        use A::*;
        let variants: Vec<(&str, Vec<A>)> = vec![
            ("d12", vec![D(445, 104)]),
            ("dcomma", vec![D(459, 104)]),
            ("d4", vec![D(473, 104)]),
            ("dparen", vec![D(171, 104)]),
            ("dDon", vec![D(77, 200)]),
            ("dapos", vec![D(97, 200)]),
            ("dt", vec![D(102, 200)]),
            ("dpoint", vec![D(178, 200)]),
            ("d314", vec![D(192, 200)]),
            ("d25", vec![D(227, 200)]),
            ("demail", vec![D(300, 200)]),
            ("dspace1", vec![D(354, 200)]),
            ("dspace2", vec![D(358, 200)]),
            ("r146", vec![C(146, 72)]),
            ("gap78", vec![C(161, 78)]),
            ("gap79", vec![C(161, 79)]),
            // A click with Command held does what a click does.
            ("cmdclick", vec![C(161, 72)]),
        ];
        let text = format!(
            "{K2_TEXT}\rDon\u{2019}t stop: it\u{2019}s 3.14 or 2,5 and e-mail\u{2019}s fine;  two  spaces."
        );
        let seen = replay_mouse("M2", &text, &variants);
        if std::env::var_os("WRITETHEN_LAB").is_some() {
            assert_eq!(seen, 17, "M2 documents");
        }
    }
}
