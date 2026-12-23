//! Changing paragraphs with the ruler (spec/ruler.md).
//!
//! With several paragraphs selected the ruler shows the settings of the first one; a marker
//! dragged on it, or a button clicked, changes the selected paragraphs in one of three ways, chosen
//! by the key held meanwhile (experiments R1 and R3).

use crate::document::Paragraph;
use crate::format::{Alignment, LineSpacing, ParaFormat, Tab, TabKind};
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

/// The key held while something is dragged or clicked on the ruler.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DragKey {
    /// Every selected paragraph gets the new position.
    None,
    /// Only the selected paragraphs whose ruler is identical to the first one's change.
    Shift,
    /// Every selected paragraph moves by the same distance, keeping their relative positions.
    Command,
}

/// What is done on the ruler.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    /// A marker dropped at a place; the right margin's is measured from the right edge, as the
    /// margin is.
    Margin(Marker, Twips),
    /// A tab dragged from a place (none: a new one of `kind` out of its well) to another (none:
    /// off the ruler).
    Tab {
        from: Option<Twips>,
        to: Option<Twips>,
        kind: TabKind,
    },
    Align(Alignment),
    /// The line spacing made larger by this, or smaller.
    SpaceBy(Twips),
    Space(Twips),
    /// Fixed line spacing, or Flexible.
    Fixed(bool),
}

/// Where a marker or tab dropped at `points` from the ruler's 0 lands: at the nearest sixteenth of
/// an inch, in whole points (R2 snap: 111 to 112, 182 to 180, 39 to 40). With Option held it
/// stays where it is (R2 snapoption, tabmoveoption).
pub fn snap(points: f64) -> f64 {
    ((points / 4.5).round() * 4.5).floor()
}

/// `shown` with the change made, on a page or in a cell `width` wide.
///
/// The left margin takes the first line along. A margin dragged past the other one changes places
/// with it; the first line stays where the marker took it (R2 leftpast, rightpast).
fn changed(shown: &ParaFormat, change: Change, width: Twips) -> ParaFormat {
    let mut new = shown.clone();
    match change {
        Change::Margin(marker, to) => {
            let to = to.clamp(Twips(0), width);
            match marker {
                Marker::LeftMargin => {
                    new.first_line = (new.first_line + to - new.left_margin).clamp(Twips(0), width);
                    new.left_margin = to;
                }
                Marker::FirstLine => new.first_line = to,
                Marker::RightMargin => new.right_margin = to,
            }
            if new.left_margin + new.right_margin > width {
                (new.left_margin, new.right_margin) = (width - new.right_margin, width - new.left_margin);
            }
        }
        Change::Tab { from, to, kind } => drag_tab(&mut new, from, to, kind),
        Change::Align(alignment) => new.alignment = alignment,
        Change::SpaceBy(by) => new.line_spacing = with_value(new.line_spacing, spacing(shown) + by),
        Change::Space(value) => new.line_spacing = with_value(new.line_spacing, value),
        Change::Fixed(fixed) => new.line_spacing = with_kind(new.line_spacing, fixed),
    }
    new
}

fn spacing(format: &ParaFormat) -> Twips {
    let (LineSpacing::Fixed(value) | LineSpacing::Flexible(value)) = format.line_spacing;
    value
}

/// The value stays between 1 and 127 points (R4 limits).
fn with_value(old: LineSpacing, value: Twips) -> LineSpacing {
    let value = value.clamp(Twips::points(1), Twips::points(127));
    match old {
        LineSpacing::Fixed(_) => LineSpacing::Fixed(value),
        LineSpacing::Flexible(_) => LineSpacing::Flexible(value),
    }
}

fn with_kind(old: LineSpacing, fixed: bool) -> LineSpacing {
    let (LineSpacing::Fixed(value) | LineSpacing::Flexible(value)) = old;
    if fixed { LineSpacing::Fixed(value) } else { LineSpacing::Flexible(value) }
}

/// Makes a change on the ruler for the selected `paragraphs`, on a page or in a cell `width` wide.
/// `shown` is the ruler shown, the first selected paragraph's.
///
/// The change is made to the ruler shown; the others follow it (R3). Without a key each gets the
/// first one's new value of what was changed, also where that is the value it had: the margin,
/// with the first line for the left one; all the tabs; the alignment; the spacing's value or its
/// kind, each without the other. With Shift those whose whole ruler was as the first one's become
/// as it is now, and the others stay. With Command the margins and the spacing change by as much
/// as the first one's did, stopping at the paper's edges but not at each other; the rest goes as
/// without a key.
pub fn change(paragraphs: &mut [Paragraph], shown: &ParaFormat, change: Change, key: DragKey, width: Twips) {
    let new = changed(shown, change, width);
    let follow = |old: Twips, from: Twips, to: Twips| match key {
        DragKey::Command => (old + to - from).clamp(Twips(0), width),
        _ => to,
    };
    for paragraph in paragraphs {
        let format = &mut paragraph.format;
        if key == DragKey::Shift {
            if *format == *shown {
                *format = new.clone();
            }
            continue;
        }
        match change {
            Change::Margin(marker, _) => {
                if marker == Marker::LeftMargin || new.left_margin != shown.left_margin {
                    format.left_margin = follow(format.left_margin, shown.left_margin, new.left_margin);
                }
                if marker != Marker::RightMargin {
                    format.first_line = follow(format.first_line, shown.first_line, new.first_line);
                }
                if marker == Marker::RightMargin || new.right_margin != shown.right_margin {
                    format.right_margin = follow(format.right_margin, shown.right_margin, new.right_margin);
                }
            }
            Change::Tab { .. } => format.tabs.clone_from(&new.tabs),
            Change::Align(_) => format.alignment = new.alignment,
            Change::SpaceBy(by) if key == DragKey::Command => {
                format.line_spacing = with_value(format.line_spacing, spacing(format) + by);
            }
            Change::SpaceBy(_) | Change::Space(_) => {
                format.line_spacing = with_value(format.line_spacing, spacing(&new));
            }
            Change::Fixed(fixed) => format.line_spacing = with_kind(format.line_spacing, fixed),
        }
    }
}

/// Drags a tab from `from` (none: a new one of `kind` out of its well) to `to` (none: off the
/// ruler, which removes it). Tabs stay in the order of their places; one dropped on another does
/// not replace it (R2 tabonto, tabnewonto).
fn drag_tab(format: &mut ParaFormat, from: Option<Twips>, to: Option<Twips>, kind: TabKind) {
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
    use std::ops::Range;

    use super::*;
    use crate::document::{Position, Story};
    use crate::format::CharFormat;

    /// On US Letter paper.
    fn drop(d: &mut Story, selected: Range<usize>, marker: Marker, to: Twips, key: DragKey) {
        let shown = d.paragraphs[selected.start].format.clone();
        change(&mut d.paragraphs[selected], &shown, Change::Margin(marker, to), key, Twips::points(612));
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
