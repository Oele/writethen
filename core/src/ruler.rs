//! Changing paragraphs with the ruler (spec/ruler.md).
//!
//! With several paragraphs selected the ruler shows the settings of the first one; a marker
//! dragged on it changes the selected paragraphs in one of three ways, chosen by the key held
//! during the drag (experiment R1).

use std::ops::Range;

use crate::document::Story;
use crate::format::{ParaFormat, Tab, TabKind};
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

/// Where a marker or tab dropped at `points` from the ruler's 0 lands: at the nearest sixteenth of
/// an inch, in whole points (R2 snap: 111 to 112, 182 to 180, 39 to 40). With Option held it
/// stays where it is (R2 snapoption, tabmoveoption).
pub fn snap(points: f64) -> f64 {
    ((points / 4.5).round() * 4.5).floor()
}

/// Drops `marker` at `to` for the paragraphs in `selected`, on a page or in a cell `width` wide.
/// `shown` is the ruler shown, the first selected paragraph's; `to` for the right margin is
/// measured from the right edge, as the margin is.
///
/// A margin dragged past the other one changes places with it; the first line stays where the
/// marker took it (R2 leftpast, rightpast). Not yet observed: what "identical" compares for Shift
/// (here: the whole ruler), and whether, without a key, a paragraph keeps its own first-line
/// indent when the left margin moves (here it does: its first line moves by the same distance as
/// its left margin).
pub fn drag_marker(
    doc: &mut Story,
    selected: Range<usize>,
    shown: &ParaFormat,
    marker: Marker,
    to: Twips,
    key: DragKey,
    width: Twips,
) {
    let delta = to - position(shown, marker);
    for paragraph in &mut doc.paragraphs[selected] {
        let format = &mut paragraph.format;
        let by = match key {
            DragKey::None => to - position(format, marker),
            DragKey::Shift if *format != *shown => continue,
            DragKey::Shift | DragKey::Command => delta,
        };
        move_marker(format, marker, by);
        if format.left_margin + format.right_margin > width {
            (format.left_margin, format.right_margin) =
                (width - format.right_margin, width - format.left_margin);
        }
    }
}

/// Drags a tab from `from` (none: a new one of `kind` out of its well) to `to` (none: off the
/// ruler, which removes it). Tabs stay in the order of their places; one dropped on another does
/// not replace it (R2 tabonto, tabnewonto).
pub fn drag_tab(format: &mut ParaFormat, from: Option<Twips>, to: Option<Twips>, kind: TabKind) {
    let old = from.and_then(|from| format.tabs.iter().position(|t| t.position == from));
    if from.is_some() && old.is_none() {
        return;
    }
    let kind = old.map_or(kind, |i| format.tabs.remove(i).kind);
    if let Some(position) = to {
        let at = format.tabs.partition_point(|t| t.position <= position);
        format.tabs.insert(at, Tab { position, kind });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::Position;
    use crate::format::CharFormat;

    /// On US Letter paper.
    fn drop(d: &mut Story, selected: Range<usize>, marker: Marker, to: Twips, key: DragKey) {
        let shown = d.paragraphs[selected.start].format.clone();
        drag_marker(d, selected, &shown, marker, to, key, Twips::points(612));
    }

    /// The document of experiment R1: three paragraphs, B indented 1" more than A and C.
    fn r1() -> Story {
        let mut d = Story::default();
        d.insert(
            Position::new(0, 0),
            "Alpha paragraph\rBravo paragraph\rCharlie paragraph",
            &CharFormat::default(),
        );
        drop(&mut d, 1..2, Marker::LeftMargin, Twips::inches(2), DragKey::None);
        d
    }

    /// Left margins relative to the default page margin of 1", in inches.
    fn indents(d: &Story) -> Vec<f64> {
        d.paragraphs.iter().map(|p| (p.format.left_margin - Twips::inches(1)).as_inches()).collect()
    }

    fn r1_drag(key: DragKey) -> Vec<f64> {
        let mut d = r1();
        assert_eq!(indents(&d), [0.0, 1.0, 0.0]);
        drop(&mut d, 0..3, Marker::LeftMargin, Twips::inches(3) / 2, key);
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
        drop(&mut d, 0..1, Marker::FirstLine, Twips::inches(3) / 2, DragKey::None);
        let p = &d.paragraphs[0].format;
        assert_eq!((p.left_margin, p.first_line), (Twips::inches(1), Twips::inches(3) / 2));
    }

    /// R2 leftpast, rightpast: the margins change places, the first line goes with the marker.
    #[test]
    fn a_margin_dragged_past_the_other_changes_places() {
        let margins = |marker, to| {
            let mut d = Story::default();
            drop(&mut d, 0..1, marker, to, DragKey::None);
            let f = &d.paragraphs[0].format;
            (f.left_margin.0, f.first_line.0, f.right_margin.0)
        };
        assert_eq!(margins(Marker::LeftMargin, Twips::points(558)), (10800, 11160, 1080));
        assert_eq!(margins(Marker::RightMargin, Twips::points(612 - 40)), (800, 1440, 10800));
    }

    #[test]
    fn r2_snaps_to_sixteenths_of_an_inch() {
        for (dropped, landed) in
            [(111.0, 112.0), (499.0, 499.0), (182.0, 180.0), (39.0, 40.0), (559.0, 558.0)]
        {
            assert_eq!(snap(dropped), landed, "{dropped}");
        }
    }
}
