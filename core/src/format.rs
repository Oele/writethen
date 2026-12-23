//! Character and paragraph formatting.
//!
//! The defaults are those of a new WriteNow 4.0.2 document (spec/dialogs.md, Body Style).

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

/// How a run of characters looks.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CharFormat {
    /// The font's name. Documents name fonts; which font is installed under that name is the
    /// application's business.
    pub font: String,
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
}

impl Default for CharFormat {
    fn default() -> Self {
        CharFormat {
            font: "Geneva".to_owned(),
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
        }
    }
}

impl CharFormat {
    /// Plain Text (⌘T). Not yet observed in detail; assumed to switch off the styles of the
    /// Style menu's first group (Bold to Strike Thru) and to keep font, size, colour and the
    /// super/subscript choice, which have menus of their own.
    pub fn plain(&self) -> CharFormat {
        CharFormat {
            font: self.font.clone(),
            size: self.size,
            color: self.color,
            vertical: self.vertical,
            // Whether Plain Text also takes the character style away is not yet tested.
            style: self.style,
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
        assert_eq!((c.font.as_str(), c.size), ("Geneva", 12));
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
        assert_eq!((c.font.as_str(), c.size, c.bold, c.strike), ("Times", 24, false, false));
        assert_eq!(c.underline, Underline::None);
        assert_eq!(c.color.red, 0xffff);
    }
}
