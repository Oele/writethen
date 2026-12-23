//! What a shell draws for a story: its lines with their pieces of text at their positions, the
//! selection's highlight and the insertion point. Positions are in pixels (points) from the
//! paper's left edge and from the top of the story's first line, as the layout gives them.

use crate::document::{Position, Story};
use crate::format::CharFormat;
use crate::navigate::{Layout, Selection};

/// A piece of a line in one format, drawn from `x` on the line's baseline. Tabs are not in
/// it: the piece after a tab starts where the tab ends.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    pub x: f64,
    pub text: String,
    pub format: CharFormat,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ViewLine {
    pub top: f64,
    pub height: f64,
    /// From the line's top.
    pub baseline: f64,
    pub pieces: Vec<Piece>,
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
}

/// The view of a laid-out story with a selection. How WriteNow highlights a selection that
/// goes past the end of a line (to the line's end or to the margin) is not yet observed; this
/// highlights to the end of the line's text.
pub fn view(story: &Story, layout: &Layout, selection: &Selection) -> View {
    let mut lines = Vec::new();
    let (start, end) = (selection.start(), selection.end());
    let mut highlight = Vec::new();
    for (p, paragraph) in story.paragraphs.iter().enumerate() {
        let text = paragraph.text();
        // The format of each byte's character, from the paragraph's runs.
        let mut formats: Vec<(usize, &CharFormat)> = Vec::new();
        let mut at = 0;
        for run in paragraph.runs() {
            formats.push((at, &run.format));
            at += run.len;
        }
        let format_at = |i: usize| formats.iter().rev().find(|(s, _)| *s <= i).map(|(_, f)| *f);
        let count = layout.paragraphs[p].len();
        for (l, line) in layout.paragraphs[p].iter().enumerate() {
            let top = layout.tops[p] + line.top;
            let x_at = |i: usize| line.edges.iter().find(|(at, _)| *at == i).map(|(_, x)| *x);
            let mut pieces: Vec<Piece> = Vec::new();
            let mut open: Option<Piece> = None;
            for (i, c) in text[line.range.clone()].char_indices() {
                let i = i + line.range.start;
                let format = format_at(i);
                let last_of_line = i + c.len_utf8() == line.range.end && l + 1 < count;
                let shown = match c {
                    '\t' => None,
                    // A soft hyphen shows only where it ends a line (spec/layout.md).
                    '\u{ad}' if last_of_line => Some('-'),
                    '\u{ad}' => None,
                    c => Some(c),
                };
                let same = open.as_ref().is_some_and(|o| Some(&o.format) == format);
                match (shown, format) {
                    (Some(c), Some(_)) if same => open.as_mut().unwrap().text.push(c),
                    (Some(c), Some(format)) => {
                        pieces.extend(open.take());
                        let x = x_at(i).unwrap_or(0.0);
                        open = Some(Piece { x, text: c.to_string(), format: format.clone() });
                    }
                    _ => pieces.extend(open.take()),
                }
            }
            pieces.extend(open.take());
            pieces.retain(|p| !p.text.is_empty());
            // The highlight on this line: from the selection's start or the line's, to its end
            // or the line's.
            let line_start = Position::new(p, line.range.start);
            let line_end = Position::new(p, line.range.end);
            if start < end
                && start <= line_end
                && end >= line_start
                && !(end == line_start && line.range.start > 0)
            {
                let from = if start > line_start { start.offset } else { line.range.start };
                let to = if end < line_end { end.offset } else { line.range.end };
                if let (Some(a), Some(b)) = (x_at(from), x_at(to))
                    && b > a
                {
                    highlight.push(Rect { x: a, y: top, width: b - a, height: line.height });
                }
                }
            }
            lines.push(ViewLine { top, height: line.height, baseline: line.baseline, pieces });
        }
    }
    let caret = selection.is_empty().then(|| {
        let at = selection.active;
        let l = layout.line_of(at);
        let line = &layout.paragraphs[at.paragraph][l];
        Rect { x: layout.x_of(at), y: layout.tops[at.paragraph] + line.top, width: 1.0, height: line.height }
    });
    View { lines, highlight, caret }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::units::Twips;
    use crate::layout::Metrics;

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
        assert_eq!(v.highlight[0].width, 14.0);
        assert_eq!(v.highlight[1].width, 14.0);
        assert_eq!(v.highlight[1].y, v.lines[1].top);
    }
}
