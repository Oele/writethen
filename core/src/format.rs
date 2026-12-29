//! Character and paragraph formatting.
//!
//! The defaults are those of a new WriteNow 4.0.2 document (spec/dialogs.md, Body Style).

use std::ops::Deref;
use std::sync::Arc;

use crate::units::Twips;

/// A colour as 16-bit red, green and blue, as the classic Mac OS stores it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Rgb {
    pub red: u16,
    pub green: u16,
    pub blue: u16,
}

impl Rgb {
    pub const BLACK: Rgb = Rgb { red: 0, green: 0, blue: 0 };
    pub const WHITE: Rgb = Rgb { red: 0xffff, green: 0xffff, blue: 0xffff };
}

/// The kinds of underline in the Style ▸ Underline submenu.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Underline {
    #[default]
    None,
    Single,
    Double,
    Thick,
    Gray,
    Charcoal,
    Dashed,
    Dotted,
}

/// Superscript, normal or subscript: one of the three is always chosen. Raised or lowered text
/// keeps how far, in points, from when it was made so (L8: 4 for Geneva 12, 8 for Geneva 24).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum VerticalPosition {
    Superscript(u8),
    #[default]
    Normal,
    Subscript(u8),
}

impl VerticalPosition {
    /// How far up the text is moved: negative for subscript.
    pub fn shift(self) -> i16 {
        match self {
            VerticalPosition::Superscript(n) => i16::from(n),
            VerticalPosition::Normal => 0,
            VerticalPosition::Subscript(n) => -i16::from(n),
        }
    }

    pub fn from_shift(shift: i16) -> VerticalPosition {
        let distance = shift.unsigned_abs().min(255) as u8;
        match shift {
            0 => VerticalPosition::Normal,
            1.. => VerticalPosition::Superscript(distance),
            _ => VerticalPosition::Subscript(distance),
        }
    }
}

/// A font's name. Copies share it: a book has as many as it has pieces of bold and plain text.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct FontName(Arc<str>);

impl Deref for FontName {
    type Target = str;

    fn deref(&self) -> &str {
        &self.0
    }
}

impl From<&str> for FontName {
    fn from(name: &str) -> FontName {
        FontName(name.into())
    }
}

impl From<String> for FontName {
    fn from(name: String) -> FontName {
        FontName(name.into())
    }
}

impl PartialEq<str> for FontName {
    fn eq(&self, name: &str) -> bool {
        *self.0 == *name
    }
}

impl PartialEq<&str> for FontName {
    fn eq(&self, name: &&str) -> bool {
        *self.0 == **name
    }
}

impl std::fmt::Debug for FontName {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl std::fmt::Display for FontName {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

/// How a run of characters looks.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CharFormat {
    /// The font's name. Documents name fonts; which font is installed under that name is the
    /// application's business.
    pub font: FontName,
    /// Size in whole points.
    pub size: u16,
    pub bold: bool,
    pub italic: bool,
    pub underline: Underline,
    pub outline: bool,
    pub shadow: bool,
    pub condense: bool,
    pub extend: bool,
    pub strike: bool,
    pub color: Rgb,
    pub vertical: VerticalPosition,
    /// The character style, by number in the document's style sheet; 0 for none (CS1).
    pub style: u8,
    pub exact: Exact,
}

/// What a Word document said of its text more finely than WriteNow's formats do. It goes along with the text and
/// back into such a file, and shows nowhere.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Exact {
    /// The size in half points. It counts as long as the size in points is this one's.
    pub half_points: u16,
    /// The space between letters in twips, as long as they are extended or condensed as this makes them.
    pub spacing: i16,
    /// The language, as "de-DE", if it is another than the document's.
    pub language: Option<FontName>,
    pub kerning: Kerning,
    /// Word's line below the text, by its place among [`LINES`] from 1 on, or 0. It counts as long as the text has the
    /// line that stands for it here.
    pub line: u8,
    /// The font of Chinese, Japanese and Korean letters, and whether signs that other writings have too, such as quotes,
    /// are of it.
    pub east_asian: Option<FontName>,
    pub east_asian_signs: bool,
}

/// The lines below text that Word has and a document has not, and what stands for each.
const LINES: [(&str, Underline); 12] = [
    ("words", Underline::Single),
    ("wave", Underline::Single),
    ("wavyDouble", Underline::Double),
    ("wavyHeavy", Underline::Thick),
    ("dottedHeavy", Underline::Dotted),
    ("dashedHeavy", Underline::Dashed),
    ("dashLong", Underline::Dashed),
    ("dashLongHeavy", Underline::Dashed),
    ("dotDash", Underline::Dashed),
    ("dashDotHeavy", Underline::Dashed),
    ("dotDotDash", Underline::Dashed),
    ("dashDotDotHeavy", Underline::Dashed),
];

/// How Word moves letters closer to each other that fit together.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Kerning {
    /// From this size on, in half points; not at all if 0.
    pub from: u16,
    /// Which of them are one sign: usual ones, those that the letters beside them ask for, old ones and rare ones,
    /// from the lowest bit on.
    pub ligatures: u8,
}

impl Exact {
    /// What is more exact of a size in half points and of the space between letters than a format is.
    pub(crate) fn of(half_points: u16, spacing: i16) -> Exact {
        let half_points = if half_points % 2 == 1 { half_points } else { 0 };
        let spacing = if matches!(spacing, -20 | 20) { 0 } else { spacing };
        Exact { half_points, spacing, ..Exact::default() }
    }
}

impl Underline {
    /// What stands for a line of Word that a document has not, and its number for [`Exact::line`].
    pub(crate) fn of_word(name: &str) -> Option<(Underline, u8)> {
        let at = LINES.iter().position(|(line, _)| *line == name)?;
        Some((LINES[at].1, at as u8 + 1))
    }

    /// Its name in Word if it stands for such a line.
    pub(crate) fn in_word(self, line: u8) -> Option<&'static str> {
        let (name, here) = LINES.get(usize::from(line).checked_sub(1)?)?;
        (*here == self).then_some(*name)
    }
}

impl CharFormat {
    pub fn half_points(&self) -> u16 {
        let exact = self.exact.half_points;
        if exact / 2 == self.size { exact } else { self.size.saturating_mul(2) }
    }

    /// Space between letters, in twips.
    pub fn spacing(&self) -> i16 {
        let exact = self.exact.spacing;
        match (self.condense, self.extend) {
            of if of == (exact <= -5, exact >= 5) => exact,
            (_, true) => 20,
            (true, false) => -20,
            _ => 0,
        }
    }
}

impl Default for CharFormat {
    fn default() -> Self {
        CharFormat {
            font: "Geneva".into(),
            size: 12,
            bold: false,
            italic: false,
            underline: Underline::None,
            outline: false,
            shadow: false,
            condense: false,
            extend: false,
            strike: false,
            color: Rgb::BLACK,
            vertical: VerticalPosition::Normal,
            style: 0,
            exact: Exact::default(),
        }
    }
}

impl CharFormat {
    /// Plain Text (⌘T) switches off the styles of the Style menu's first group (Bold to Strike Thru) and
    /// keeps font, size, colour and Superscript or Subscript (E3 plain, plainup).
    pub fn plain(&self) -> CharFormat {
        CharFormat {
            font: self.font.clone(),
            size: self.size,
            color: self.color,
            vertical: self.vertical,
            // The text stays in its character style (US3 plain).
            style: self.style,
            exact: Exact { spacing: 0, line: 0, ..self.exact.clone() },
            ..CharFormat::default()
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Alignment {
    #[default]
    Left,
    Center,
    Right,
    Justify,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TabKind {
    #[default]
    Left,
    Center,
    Right,
    Decimal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Tab {
    /// Distance from the left edge of the paper.
    pub position: Twips,
    pub kind: TabKind,
}

/// Fixed line spacing is exactly the given height; flexible spacing grows when a line holds
/// larger type.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LineSpacing {
    Fixed(Twips),
    Flexible(Twips),
}

/// What the ruler sets for a paragraph.
///
/// All horizontal positions are measured as WriteNow's ruler shows them: the left margin, the
/// first-line indent and the tabs from the left edge of the paper, the right margin from its
/// right edge.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ParaFormat {
    /// The paragraph style, by number in the document's style sheet; 0 for the style of the
    /// story the paragraph is in (Body Style in the main text, Header Style in a header, …).
    pub style: u8,
    pub left_margin: Twips,
    /// Where the first line starts. Equal to `left_margin` when the first line is not indented.
    pub first_line: Twips,
    pub right_margin: Twips,
    pub alignment: Alignment,
    pub line_spacing: LineSpacing,
    /// Sorted by position.
    pub tabs: Vec<Tab>,
    pub room: Room,
}

/// The room between a paragraph and those next to it. It is WriteThen's own: WriteNow has none, and shows its
/// documents without (spec/file-format.md, "The space between paragraphs").
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Room {
    pub above: Twips,
    pub below: Twips,
    /// There is none between it and a paragraph of the same style.
    pub none_between: bool,
}

impl ParaFormat {
    /// Whether both have the same ruler, whatever room there is around their paragraphs.
    pub(crate) fn same_ruler(&self, other: &ParaFormat) -> bool {
        let ParaFormat {
            style,
            left_margin,
            first_line,
            right_margin,
            alignment,
            line_spacing,
            tabs,
            room: _,
        } = self;
        let places = (left_margin, first_line, right_margin);
        *style == other.style
            && places == (&other.left_margin, &other.first_line, &other.right_margin)
            && (alignment, line_spacing, tabs) == (&other.alignment, &other.line_spacing, &other.tabs)
    }
}

/// Some of the room around paragraphs: what of it changes, or what several have in common.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SomeRoom {
    pub above: Option<Twips>,
    pub below: Option<Twips>,
    pub none_between: Option<bool>,
}

impl SomeRoom {
    /// What these rooms have in common.
    pub fn common(rooms: impl IntoIterator<Item = Room>) -> SomeRoom {
        let mut rooms = rooms.into_iter();
        let Some(first) = rooms.next() else { return SomeRoom::default() };
        let all = SomeRoom {
            above: Some(first.above),
            below: Some(first.below),
            none_between: Some(first.none_between),
        };
        rooms.fold(all, |now, room| SomeRoom {
            above: now.above.filter(|&t| t == room.above),
            below: now.below.filter(|&t| t == room.below),
            none_between: now.none_between.filter(|&none| none == room.none_between),
        })
    }
}

impl Room {
    /// It with those parts new; what is not given stays.
    pub fn with(self, new: SomeRoom) -> Room {
        let length = |new: Option<Twips>, old: Twips| new.map_or(old, |t| t.clamp(Twips(0), Room::MOST));
        Room {
            above: length(new.above, self.above),
            below: length(new.below, self.below),
            none_between: new.none_between.unwrap_or(self.none_between),
        }
    }

    /// The most there is above or below, 22 inches, as in Word.
    pub const MOST: Twips = Twips(31_680);

    /// What there is of it between two paragraphs, in whole points as all heights are: the larger one of what the
    /// upper one has below it and the lower one above.
    pub fn between(upper: &ParaFormat, lower: &ParaFormat) -> f64 {
        Room::points(Room::exactly_between(upper, lower))
    }

    /// The same before it is rounded.
    pub(crate) fn exactly_between(upper: &ParaFormat, lower: &ParaFormat) -> Twips {
        let own = |f: &ParaFormat, room: Twips| {
            if f.room.none_between && upper.style == lower.style { Twips(0) } else { room }
        };
        own(upper, upper.room.below).max(own(lower, lower.room.above))
    }

    /// It with each of its parts that is as it `was` become as it is `now`.
    pub(crate) fn follow(&self, was: &Room, now: &Room) -> Room {
        Room {
            above: if self.above == was.above { now.above } else { self.above },
            below: if self.below == was.below { now.below } else { self.below },
            none_between: if self.none_between == was.none_between {
                now.none_between
            } else {
                self.none_between
            },
        }
    }

    pub(crate) fn points(room: Twips) -> f64 {
        f64::from((room.clamp(Twips(0), Room::MOST).0 + Twips::PER_POINT / 2) / Twips::PER_POINT)
    }
}

impl Default for ParaFormat {
    fn default() -> Self {
        let left = |inches_x2: i32| Tab { position: Twips::inches(inches_x2) / 2, kind: TabKind::Left };
        ParaFormat {
            style: 0,
            left_margin: Twips::inches(1),
            first_line: Twips::inches(1),
            right_margin: Twips::inches(1),
            alignment: Alignment::Left,
            line_spacing: LineSpacing::Flexible(Twips::points(16)),
            tabs: vec![left(3), left(4), left(12)],
            room: Room::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn body_style_defaults() {
        let p = ParaFormat::default();
        let tabs: Vec<f64> = p.tabs.iter().map(|t| t.position.as_inches()).collect();
        assert_eq!(tabs, [1.5, 2.0, 6.0]);
        assert_eq!(p.line_spacing, LineSpacing::Flexible(Twips::points(16)));
        let c = CharFormat::default();
        assert_eq!((&*c.font, c.size), ("Geneva", 12));
    }

    #[test]
    fn plain_keeps_font_size_and_colour() {
        let mut c = CharFormat {
            font: "Times".into(),
            size: 24,
            bold: true,
            strike: true,
            underline: Underline::Dotted,
            color: Rgb { red: 0xffff, green: 0, blue: 0 },
            ..CharFormat::default()
        };
        c = c.plain();
        assert_eq!((&*c.font, c.size, c.bold, c.strike), ("Times", 24, false, false));
        assert_eq!(c.underline, Underline::None);
        assert_eq!(c.color.red, 0xffff);
    }
}
