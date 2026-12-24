//! Changing paragraphs with the ruler (spec/ruler.md).
//!
//! With several paragraphs selected the ruler shows the settings of the first one; a marker
//! dragged on it, or a button clicked, changes the selected paragraphs in one of three ways, chosen
//! by the key held meanwhile (experiments R1 and R3).

use crate::format::{Alignment, LineSpacing, ParaFormat, Room, Tab, TabKind};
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
    /// The room above and below, and whether there is none between paragraphs of the same style; what is not
    /// given stays.
    Room {
        above: Option<Twips>,
        below: Option<Twips>,
        none_between: Option<bool>,
    },
}

/// The marks on the ruler, in inches or, as WriteNow Preferences… has it, in centimetres (D3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scale {
    /// Page Setup's Ruler Reduction in percent.
    pub reduction: u16,
    pub centimetres: bool,
}

impl Scale {
    /// From one number to the next, in 65536ths of a point, rounded down as WriteNow's: at 70 %
    /// the fourteenth eighth of an inch is at 179, not 180 (D3 ruler70). A centimetre is a hair more
    /// than it should be (28.346 points): what D3's ticks and tabs allow is 28.3663 to 28.3673.
    /// Ruler Reduction makes centimetres longer too (D3 cm70).
    fn unit(self) -> i64 {
        let whole = if self.centimetres { 1_859_050 } else { 72 << 16 };
        whole * 100 / i64::from(self.reduction.max(1))
    }

    /// From one number to the next, in points.
    pub fn number(self) -> f64 {
        self.unit() as f64 / 65536.0
    }

    /// How many ticks go in that: eighths of an inch, or fifths of a centimetre. A tick stands at the
    /// whole point below its place.
    pub fn ticks(self) -> u32 {
        if self.centimetres { 5 } else { 8 }
    }

    /// What is dragged goes to the nearest half of a tick, in points.
    pub fn step(self) -> f64 {
        (self.unit() / i64::from(2 * self.ticks())) as f64 / 65536.0
    }

    /// Where a marker or tab dropped at `points` from the ruler's 0 lands: at the nearest sixteenth
    /// of an inch, or millimetre, in whole points (R2 snap: 111 to 112, 182 to 180, 39 to 40; D3
    /// cm, cmgrid, cmgrid2, ruler80, ruler70, cm70). With Option held it stays where it is (R2 snapoption,
    /// tabmoveoption).
    pub fn snap(self, points: f64) -> f64 {
        ((points / self.step()).round() * self.step()).floor()
    }
}

/// A ruler after another Ruler Reduction, in percent: what stood at an inch stands at an inch, so
/// each place grows or shrinks with the inch in whole points, to the nearest point (D3 mixed: at 70 %
/// the inch is 102 points long, and 189 becomes 268, 234 becomes 332).
pub fn reduce(format: &mut ParaFormat, from: u16, to: u16) {
    let inch = |percent: u16| 7200 / i32::from(percent.max(1));
    let (old, new) = (inch(from), inch(to));
    let follow = |t: &mut Twips| *t = Twips::points((2 * t.0 * new + 20 * old).div_euclid(40 * old));
    [&mut format.left_margin, &mut format.first_line, &mut format.right_margin].into_iter().for_each(follow);
    format.tabs.iter_mut().for_each(|t| follow(&mut t.position));
}

/// A ruler that is chosen or pasted, as it comes to a paragraph whose margins have `width` between them (T21): a
/// margin and a first line stand no further than the other side, and margins that have passed each other change
/// places, as when they are dragged. A margin of an inch on both sides of 93 points leaves 21 on each.
pub fn fitted(format: &ParaFormat, width: Twips) -> ParaFormat {
    let place = |t: Twips| t.clamp(Twips(0), width.max(Twips(0)));
    let (left, right) = (place(format.left_margin), place(width - format.right_margin));
    ParaFormat {
        left_margin: left.min(right),
        first_line: place(format.first_line),
        right_margin: width - left.max(right),
        ..format.clone()
    }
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
        Change::Room { above, below, none_between } => {
            new.room = with_room(new.room, above, below, none_between);
        }
    }
    new
}

fn with_room(old: Room, above: Option<Twips>, below: Option<Twips>, none_between: Option<bool>) -> Room {
    let some = |new: Option<Twips>, old: Twips| new.map_or(old, |t| t.clamp(Twips(0), Room::MOST));
    Room {
        above: some(above, old.above),
        below: some(below, old.below),
        none_between: none_between.unwrap_or(old.none_between),
    }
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

/// Makes a change on the ruler for the `rulers` of the selected paragraphs, and of the tables between
/// them (T18), on a page or in a cell `width` wide. `shown` is the ruler shown, the first selected
/// paragraph's.
///
/// The change is made to the ruler shown; the others follow it (R3). Without a key each gets the
/// first one's new value of what was changed, also where that is the value it had: the margin,
/// with the first line for the left one; all the tabs; the alignment; the spacing's value or its
/// kind, each without the other. With Shift those whose whole ruler was as the first one's become
/// as it is now, and the others stay. With Command the margins and the spacing change by as much
/// as the first one's did, stopping at the paper's edges but not at each other; the rest goes as
/// without a key.
pub fn change<'a>(
    rulers: impl Iterator<Item = &'a mut ParaFormat>,
    shown: &ParaFormat,
    change: Change,
    key: DragKey,
    width: Twips,
) {
    let new = changed(shown, change, width);
    let follow = |old: Twips, from: Twips, to: Twips| match key {
        DragKey::Command => (old + to - from).clamp(Twips(0), width),
        _ => to,
    };
    for format in rulers {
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
            Change::Room { above, below, none_between } => {
                format.room = with_room(format.room, above, below, none_between);
            }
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
        change(
            d.rulers_of(selected.start..=selected.end - 1, false),
            &shown,
            Change::Margin(marker, to),
            key,
            Twips::points(612),
        );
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

    /// T22 body4, body5: a column is a whole number of points wide, and so are the margins that come into it.
    #[test]
    fn a_ruler_in_narrow_columns() {
        for (paper, columns, wide, margin, there) in [(595, 4, 148, 144, 4), (612, 5, 122, 72, 50)] {
            let points = Twips::points;
            let paper =
                crate::document::Paper { width: points(paper), columns, ..crate::document::Paper::LETTER };
            assert_eq!(paper.column_width(), points(wide));
            let [left_margin, first_line, right_margin] = [points(margin); 3];
            let format = ParaFormat { left_margin, first_line, right_margin, ..ParaFormat::default() };
            let f = fitted(&format, paper.column_width());
            assert_eq!(
                (f.left_margin, f.first_line, f.right_margin),
                (points(there), first_line, points(there))
            );
        }
    }

    /// T21 four, five and wide: a style's left margin, first line and right margin as they came to cells of
    /// several widths, whose rulers are a point narrower.
    #[test]
    fn a_ruler_in_a_narrow_cell() {
        for (style, cell, there) in [
            ((36, 36, 36), 60, (23, 36, 23)),
            ((36, 36, 36), 94, (36, 36, 36)),
            ((72, 72, 72), 60, (0, 59, 0)),
            ((72, 72, 72), 94, (21, 72, 21)),
            ((72, 72, 72), 150, (72, 72, 72)),
            ((144, 144, 144), 250, (105, 144, 105)),
        ] {
            let points = Twips::points;
            let (left_margin, first_line, right_margin) = (points(style.0), points(style.1), points(style.2));
            let format = ParaFormat { left_margin, first_line, right_margin, ..ParaFormat::default() };
            let f = fitted(&format, points(cell - 1));
            assert_eq!((f.left_margin, f.first_line, f.right_margin), {
                (points(there.0), points(there.1), points(there.2))
            });
            // It fits then: once more changes nothing. No width at all is no harm either.
            assert_eq!(fitted(&f, points(cell - 1)), f);
            assert_eq!(fitted(&format, Twips(0)).left_margin, Twips(0));
        }
    }

    #[test]
    fn r2_snaps_to_sixteenths_of_an_inch() {
        let inches = Scale { reduction: 100, centimetres: false };
        for (dropped, landed) in
            [(111.0, 112.0), (499.0, 499.0), (182.0, 180.0), (39.0, 40.0), (559.0, 558.0)]
        {
            assert_eq!(inches.snap(dropped), landed, "{dropped}");
        }
    }

    /// D3 cmgrid, cmgrid2, ruler80, ruler70, cm70: tabs dropped 11 (or 13) points apart.
    #[test]
    fn d3_snaps_to_the_scale() {
        let check = |centimetres, reduction, start: i32, apart: i32, landed: [i32; 11]| {
            let scale = Scale { reduction, centimetres };
            let got: Vec<i32> =
                (0..11).map(|k| scale.snap(f64::from(start - 1 + k * apart)) as i32).collect();
            assert_eq!(got, landed, "{scale:?}");
        };
        check(true, 100, 170, 11, [170, 178, 190, 201, 212, 224, 235, 246, 258, 266, 277]);
        check(true, 100, 300, 13, [297, 312, 326, 337, 351, 363, 377, 388, 402, 416, 428]);
        check(false, 80, 170, 11, [168, 180, 191, 202, 213, 225, 236, 247, 258, 270, 281]);
        check(false, 70, 170, 11, [167, 179, 192, 199, 212, 224, 237, 244, 257, 269, 276]);
        check(true, 70, 170, 11, [170, 178, 190, 202, 214, 222, 235, 247, 255, 267, 279]);
    }

    /// D3 mixed: tabs at 100 %, then at 70, 100 again and 110.
    #[test]
    fn d3_places_follow_ruler_reduction() {
        let mut f = ParaFormat::default();
        let tabs = |f: &ParaFormat| f.tabs.iter().map(|t| t.position.0 / 20).collect::<Vec<_>>();
        let at = [108, 144, 171, 180, 189, 202, 211, 225, 234, 247, 256, 270, 279, 432];
        f.tabs = at.map(|p| crate::format::Tab { position: Twips::points(p), kind: TabKind::Left }).to_vec();
        reduce(&mut f, 100, 70);
        assert_eq!(tabs(&f), [153, 204, 242, 255, 268, 286, 299, 319, 332, 350, 363, 383, 395, 612]);
        assert_eq!((f.left_margin, f.first_line, f.right_margin), ([102; 3].map(Twips::points)).into());
        reduce(&mut f, 70, 100);
        assert_eq!(tabs(&f), at);
        reduce(&mut f, 100, 110);
        assert_eq!(tabs(&f), [98, 130, 154, 163, 171, 182, 190, 203, 211, 223, 231, 244, 252, 390]);
    }
}
