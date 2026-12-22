//! Changing paragraphs with the ruler (spec/ruler.md).
//!
//! With several paragraphs selected the ruler shows the settings of the first one; a marker
//! dragged on it changes the selected paragraphs in one of three ways, chosen by the key held
//! during the drag (experiment R1).

use std::ops::Range;

use crate::document::Document;
use crate::format::ParaFormat;
use crate::units::Twips;

/// The markers on the ruler that set a paragraph's margins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Marker {
    /// The triangle. Moves the first-line indent along with it.
    LeftMargin,
    /// The small mark below the triangle. Moves alone.
    FirstLine,
    RightMargin,
}

/// The key held while dragging a marker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DragKey {
    /// Every selected paragraph gets the new position.
    None,
    /// Only the selected paragraphs whose ruler is identical to the first one's change.
    Shift,
    /// Every selected paragraph moves by the same distance, keeping their relative positions.
    Command,
}

fn position(format: &ParaFormat, marker: Marker) -> Twips {
    match marker {
        Marker::LeftMargin => format.left_margin,
        Marker::FirstLine => format.first_line,
        Marker::RightMargin => format.right_margin,
    }
}

fn move_marker(format: &mut ParaFormat, marker: Marker, by: Twips) {
    match marker {
        Marker::LeftMargin => {
            format.left_margin += by;
            format.first_line += by;
        }
        Marker::FirstLine => format.first_line += by,
        Marker::RightMargin => format.right_margin += by,
    }
}

/// Drops `marker` at `to` for the paragraphs in `selected`.
///
/// Not yet observed, and so not yet handled: what happens when a move would push a margin past
/// the other margin or off the page; what "identical" compares for Shift (here: the whole ruler);
/// and whether, without a key, a paragraph keeps its own first-line indent when the left margin
/// moves (here it does: its first line moves by the same distance as its left margin).
pub fn drag_marker(doc: &mut Document, selected: Range<usize>, marker: Marker, to: Twips, key: DragKey) {
    let Some(first) = doc.paragraphs.get(selected.start) else {
        return;
    };
    let shown = first.format.clone();
    let delta = to - position(&shown, marker);
    for paragraph in &mut doc.paragraphs[selected] {
        let format = &mut paragraph.format;
        match key {
            DragKey::None => {
                let by = to - position(format, marker);
                move_marker(format, marker, by);
            }
            DragKey::Shift => {
                if *format == shown {
                    move_marker(format, marker, delta);
                }
            }
            DragKey::Command => move_marker(format, marker, delta),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::Position;
    use crate::format::CharFormat;

    /// The document of experiment R1: three paragraphs, B indented 1" more than A and C.
    fn r1() -> Document {
        let mut d = Document::default();
        d.insert(
            Position::new(0, 0),
            "Alpha paragraph\rBravo paragraph\rCharlie paragraph",
            &CharFormat::default(),
        );
        drag_marker(&mut d, 1..2, Marker::LeftMargin, Twips::inches(2), DragKey::None);
        d
    }

    /// Left margins relative to the default page margin of 1", in inches.
    fn indents(d: &Document) -> Vec<f64> {
        d.paragraphs.iter().map(|p| (p.format.left_margin - Twips::inches(1)).as_inches()).collect()
    }

    fn r1_drag(key: DragKey) -> Vec<f64> {
        let mut d = r1();
        assert_eq!(indents(&d), [0.0, 1.0, 0.0]);
        drag_marker(&mut d, 0..3, Marker::LeftMargin, Twips::inches(3) / 2, key);
        for p in &d.paragraphs {
            assert_eq!(p.format.first_line, p.format.left_margin, "the first line moves along");
        }
        indents(&d)
    }

    #[test]
    fn r1_without_a_key_sets_every_paragraph() {
        assert_eq!(r1_drag(DragKey::None), [0.5, 0.5, 0.5]);
    }

    #[test]
    fn r1_with_shift_changes_only_identical_paragraphs() {
        assert_eq!(r1_drag(DragKey::Shift), [0.5, 1.0, 0.5]);
    }

    #[test]
    fn r1_with_command_keeps_relative_indents() {
        assert_eq!(r1_drag(DragKey::Command), [0.5, 1.5, 0.5]);
    }

    #[test]
    fn first_line_marker_moves_alone() {
        let mut d = r1();
        drag_marker(&mut d, 0..1, Marker::FirstLine, Twips::inches(3) / 2, DragKey::None);
        let p = &d.paragraphs[0].format;
        assert_eq!((p.left_margin, p.first_line), (Twips::inches(1), Twips::inches(3) / 2));
    }
}
