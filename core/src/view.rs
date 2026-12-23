//! What a shell draws for a story: its lines with their pieces of text at their positions, the
//! selection's highlight and the insertion point. Positions are in pixels (points) from the
//! paper's left edge and from the top of the story's first line, as the layout gives them.

use crate::document::{Paragraph, Position, Story};
use crate::format::CharFormat;
use crate::layout::Line;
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
    /// The markers' icons while Show Markers is on.
    pub icons: Vec<Icon>,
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

/// The view of a laid-out story with a selection. How WriteNow highlights a selection that
/// goes past the end of a line (to the line's end or to the margin) is not yet observed; this
/// highlights to the end of the line's text.
pub fn view(story: &Story, layout: &Layout, selection: &Selection) -> View {
    view_with(story, layout, selection, |_| false, |_, _| None)
}

/// The view, with `special` giving what a character on the n-th line shows instead of itself
/// (a page number, a footnote reference's number), and the markers for which `iconic` holds
/// as icons.
pub fn view_with(
    story: &Story,
    layout: &Layout,
    selection: &Selection,
    iconic: impl Fn(char) -> bool,
    mut special: impl FnMut(usize, char) -> Option<String>,
) -> View {
    let mut lines = Vec::new();
    let (start, end) = (selection.start(), selection.end());
    let mut highlight = Vec::new();
    for (p, paragraph) in story.paragraphs.iter().enumerate() {
        let count = layout.paragraphs[p].len();
        for (l, line) in layout.paragraphs[p].iter().enumerate() {
            let top = layout.tops[p] + line.top;
            let x_at = |i: usize| line.edges.iter().find(|(at, _)| *at == i).map(|(_, x)| *x);
            let n = lines.len();
            let pieces = pieces(paragraph, line, l + 1 == count, |c| {
                if Marker::of(c).is_some() && iconic(c) { Some(String::new()) } else { special(n, c) }
            });
            let mut icons = Vec::new();
            for (i, c) in paragraph.text()[line.range.clone()].char_indices() {
                let (Some(marker), Some(x)) = (Marker::of(c), x_at(line.range.start + i)) else {
                    continue;
                };
                if iconic(c) {
                    let rise = match paragraph.format_at(line.range.start + i + c.len_utf8()).vertical {
                        crate::format::VerticalPosition::Superscript => 4.0,
                        crate::format::VerticalPosition::Normal => 0.0,
                        crate::format::VerticalPosition::Subscript => -4.0,
                    };
                    let rect = Rect { x: x + 1.0, y: line.baseline - rise - 9.0, width: 9.0, height: 9.0 };
                    icons.push(Icon { marker, rect });
                }
            }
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
            lines.push(ViewLine { top, height: line.height, baseline: line.baseline, pieces, icons });
        }
    }
    let caret = selection.is_empty().then(|| {
        let at = selection.active;
        let l = layout.line_of(at);
        let line = &layout.paragraphs[at.paragraph][l];
        Rect { x: layout.x_of(at), y: layout.tops[at.paragraph] + line.top, width: 1.0, height: line.height }
    });
    View {
        lines,
        highlight,
        caret,
        pages: Vec::new(),
        decorations: Vec::new(),
        rules: Vec::new(),
        bars: Vec::new(),
    }
}

/// A line's pieces of text. `special` may give what a character shows instead of itself
/// (a field's value when printing); otherwise a tab shows nothing, and a soft hyphen a hyphen
/// where it ends a line that is not its paragraph's last (spec/layout.md).
pub fn pieces(
    paragraph: &Paragraph,
    line: &Line,
    last_line: bool,
    mut special: impl FnMut(char) -> Option<String>,
) -> Vec<Piece> {
    let text = paragraph.text();
    let x_at = |i: usize| line.edges.iter().find(|(at, _)| *at == i).map(|(_, x)| *x);
    let mut pieces: Vec<Piece> = Vec::new();
    let mut open: Option<Piece> = None;
    for (i, c) in text[line.range.clone()].char_indices() {
        let i = i + line.range.start;
        // `format_at` gives the format before an offset: this character's is the one after it.
        let format = paragraph.format_at(i + c.len_utf8());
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
            continue;
        }
        match open.as_mut() {
            Some(o) if &o.format == format => o.text.push_str(&shown),
            _ => {
                pieces.extend(open.take());
                open = Some(Piece { x: x_at(i).unwrap_or(0.0), text: shown, format: format.clone() });
            }
        }
    }
    pieces.extend(open.take());
    pieces
}

#[cfg(test)]
mod tests {
    use super::*;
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
