//! A style's definition in words, as the style dialogs and Edit/Delete Style show it
//! (spec/dialogs.md, "The definition in words"; experiments ST6, ST7 and ST14).

use crate::format::{Alignment, CharFormat, LineSpacing, ParaFormat, Rgb, Room, TabKind, Underline};
use crate::ruler::Scale;
use crate::session::palette;
use crate::style::affects;
use crate::units::Twips;
use crate::words::Language;

/// What a definition is written from.
#[derive(Clone, Copy, Debug)]
pub struct Definition<'a> {
    pub chars: &'a CharFormat,
    /// A paragraph style's ruler.
    pub para: Option<&'a ParaFormat>,
    /// The attributes the style sets itself: only these are written.
    pub sets: (u32, u16),
    /// The name of the style it is based on.
    pub base: Option<&'a str>,
    /// Whether a character style leaves the text's other styles as they are.
    pub transparent: bool,
    /// The ruler that the margins and tabs are measured with.
    pub scale: Scale,
    /// The language to write it in.
    pub language: Language,
}

impl Definition<'_> {
    /// The lines from the top; `None` is a dotted line. Lines that go on from the one above
    /// start with spaces.
    pub fn lines(&self) -> Vec<Option<String>> {
        let (chars, para) = (self.char_lines(), self.para_lines());
        let mut lines = Vec::new();
        if let Some(base) = self.base {
            lines.push(Some(self.say(&format!("Based on: {}", self.language.style_name(base)))));
            if chars.is_empty() && para.is_empty() {
                return lines;
            }
            lines.extend([Some(self.say("  with the following changes:")), None]);
        }
        let both = !chars.is_empty() && !para.is_empty();
        lines.extend(chars.into_iter().map(Some));
        if both {
            lines.push(None);
        }
        lines.extend(para.into_iter().map(Some));
        lines
    }

    fn say(&self, text: &str) -> String {
        self.language.say(text, "definition")
    }

    fn char_lines(&self) -> Vec<String> {
        let f = self.chars;
        let sets = |bit: u32| self.sets.0 & bit == bit;
        let mut lines = Vec::new();
        if sets(affects::FONT) {
            lines.push(self.say(&format!("Font = {}", f.font)));
        }
        if sets(affects::SIZE) {
            lines.push(self.say(&format!("Size = {} pt.", f.size)));
        }
        if sets(affects::STYLE) {
            let styles: Vec<String> = style_names(f).iter().map(|name| self.say(name)).collect();
            if styles.is_empty() {
                lines.push(self.say(if self.transparent {
                    "Style = Plain (transparent)"
                } else {
                    "Style = Plain"
                }));
            } else {
                push_list(&mut lines, &self.say("Style = "), styles);
                if self.transparent {
                    lines.push(self.say("  (other styles transparent)"));
                }
            }
        }
        if sets(affects::COLOR) {
            lines.push(self.say(&format!("Color = {}", color_name(f.color))));
        }
        if sets(affects::SUPER_SUB) {
            lines.push(match f.vertical.shift() {
                0 => self.say("Super/Subscript = None"),
                n => self.say(&format!("Super/Subscript = {n} pt.")),
            });
        }
        lines
    }

    fn para_lines(&self) -> Vec<String> {
        let Some(p) = self.para else { return Vec::new() };
        let sets = |bit: u16| self.sets.1 & bit == bit;
        let mut lines = Vec::new();
        let measure = |length: Twips| {
            let (n, unit) = self.scale.measure(length);
            (rounded(n), unit)
        };
        if sets(affects::LEFT_MARGIN) {
            let (n, unit) = measure(p.left_margin);
            lines.push(self.say(&format!("Left margin = {n} {unit}")));
        }
        if sets(affects::FIRST_LINE) {
            let (n, unit) = measure(p.first_line);
            lines.push(self.say(&format!("First line indent = {n} {unit}")));
        }
        if sets(affects::RIGHT_MARGIN) {
            let (n, unit) = measure(p.right_margin);
            lines.push(self.say(&format!("Right margin = {n} {unit}")));
        }
        if sets(affects::ALIGNMENT) {
            let kind = match p.alignment {
                Alignment::Left => "Left",
                Alignment::Center => "Center",
                Alignment::Right => "Right",
                Alignment::Justify => "Justified",
            };
            lines.push(self.say(&format!("Alignment = {kind}")));
        }
        if sets(affects::LINE_SPACING) {
            let (height, kind) = match p.line_spacing {
                LineSpacing::Fixed(h) => (h, "Fixed"),
                LineSpacing::Flexible(h) => (h, "Flexible"),
            };
            lines.push(self.say(&format!("Line spacing = {} pt. {kind}", rounded(height.as_points()))));
            // WriteThen's own, so only where there is any.
            if p.room != Room::default() {
                let [above, below] = [p.room.above, p.room.below].map(|room| rounded(room.as_points()));
                lines.push(self.say(&format!("Space above = {above} pt.")));
                lines.push(self.say(&format!("Space below = {below} pt.")));
                if p.room.none_between {
                    lines.push(format!("  {}", self.say("(none in the same style)")));
                }
            }
        }
        if sets(affects::TABS) {
            let tabs: Vec<String> = p
                .tabs
                .iter()
                .map(|t| {
                    let kind = match t.kind {
                        TabKind::Left => "Left",
                        TabKind::Center => "Center",
                        TabKind::Right => "Right",
                        TabKind::Decimal => "Decimal",
                    };
                    let (n, unit) = measure(t.position);
                    self.say(&format!("{n} {unit} {kind}"))
                })
                .collect();
            if tabs.is_empty() {
                lines.push(self.say("Tabs = None"));
            } else {
                push_list(&mut lines, &self.say("Tabs = "), tabs);
            }
        }
        lines
    }
}

/// `label` with the first item after it, the others below it.
fn push_list(lines: &mut Vec<String>, label: &str, items: Vec<String>) {
    for (i, item) in items.into_iter().enumerate() {
        lines.push(if i == 0 { format!("{label}{item}") } else { format!("          {item}") });
    }
}

/// The styles that are on, in the Style menu's order.
fn style_names(f: &CharFormat) -> Vec<String> {
    let underline = match f.underline {
        Underline::None => None,
        Underline::Single => Some("Single"),
        Underline::Double => Some("Double"),
        Underline::Thick => Some("Thick"),
        Underline::Gray => Some("Gray"),
        Underline::Charcoal => Some("Charcoal"),
        Underline::Dashed => Some("Dashed"),
        Underline::Dotted => Some("Dotted"),
    };
    let on = |on: bool, name: &str| on.then(|| name.to_owned());
    [
        on(f.bold, "Bold"),
        on(f.italic, "Italic"),
        underline.map(|kind| format!("Underline ({kind})")),
        on(f.outline, "Outline"),
        on(f.shadow, "Shadow"),
        on(f.condense, "Condense"),
        on(f.extend, "Extend"),
        on(f.strike, "Strike Thru"),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// Two decimals at most, half a hundredth up (1.125 is written 1.13), without zeros at the end.
fn rounded(n: f64) -> String {
    let hundredths = (n * 100.0 + 1e-6).round() / 100.0;
    format!("{hundredths}")
}

/// WriteThen's name for a colour: WriteNow has a name of its own for each of its palette's
/// colours, WriteThen says which hue it is and how dark, by its place in the palette.
pub fn color_name(color: Rgb) -> String {
    const HUES: [&str; 9] = ["Red", "Orange", "Yellow", "Green", "Teal", "Cyan", "Blue", "Violet", "Magenta"];
    const SHADES: [&str; 8] =
        ["Darkest ", "Darker ", "Dark ", "", "Bright ", "Light ", "Lighter ", "Lightest "];
    for row in 0..11 {
        for column in 0..8 {
            if palette(row, column) != Some(color) {
                continue;
            }
            return match (row, column) {
                (0, 0) => "Black".to_owned(),
                (0, 1) => "White".to_owned(),
                (0, _) => format!("{}% Gray", [85, 65, 45, 25, 15, 5][column as usize - 2]),
                (10, _) => format!("Earth {}", column + 1),
                _ => format!("{}{}", SHADES[column as usize], HUES[row as usize - 1]),
            };
        }
    }
    let byte = |v: u16| v >> 8;
    format!("#{:02x}{:02x}{:02x}", byte(color.red), byte(color.green), byte(color.blue))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::{Tab, VerticalPosition};
    use crate::style::{ALL_CHAR, ALL_PARA};

    const INCHES: Scale = Scale { reduction: 100, centimetres: false };

    fn text(d: Definition) -> Vec<String> {
        d.lines().into_iter().map(|l| l.unwrap_or_else(|| "...".to_owned())).collect()
    }

    /// ST6 paras: the wording of a paragraph style's definition.
    #[test]
    fn paragraph_style() {
        let (chars, para) = (CharFormat::default(), ParaFormat::default());
        let d = Definition {
            chars: &chars,
            para: Some(&para),
            sets: (ALL_CHAR, ALL_PARA),
            base: None,
            transparent: false,
            scale: INCHES,
            language: Language::default(),
        };
        assert_eq!(
            text(d),
            [
                "Font = Geneva",
                "Size = 12 pt.",
                "Style = Plain",
                "Color = Black",
                "Super/Subscript = None",
                "...",
                "Left margin = 1 in.",
                "First line indent = 1 in.",
                "Right margin = 1 in.",
                "Alignment = Left",
                "Line spacing = 16 pt. Flexible",
                "Tabs = 1.5 in. Left",
                "          2 in. Left",
                "          6 in. Left",
            ]
        );
        let para = ParaFormat {
            left_margin: Twips::sixteenths(20),
            first_line: Twips::sixteenths(18),
            alignment: Alignment::Justify,
            line_spacing: LineSpacing::Fixed(Twips::points(17)),
            tabs: vec![Tab { position: Twips::inches(5), kind: TabKind::Decimal }],
            ..para
        };
        let lines = text(Definition { para: Some(&para), ..d });
        assert_eq!(
            lines[6..],
            [
                "Left margin = 1.25 in.",
                "First line indent = 1.13 in.",
                "Right margin = 1 in.",
                "Alignment = Justified",
                "Line spacing = 17 pt. Fixed",
                "Tabs = 5 in. Decimal",
            ]
        );
    }

    /// ST14: the margins and tabs as the ruler has them. The left margin was dragged to 113 points at 100 %; Ruler
    /// Reduction takes all to 90 points for an inch at 80 % and to 102 at 70 %.
    #[test]
    fn by_the_ruler() {
        let chars = CharFormat::default();
        let measured = |para: &ParaFormat, reduction: u16, centimetres: bool| {
            let mut para = para.clone();
            crate::ruler::reduce(&mut para, 100, reduction);
            text(Definition {
                chars: &chars,
                para: Some(&para),
                sets: (0, affects::LEFT_MARGIN | affects::FIRST_LINE | affects::RIGHT_MARGIN | affects::TABS),
                base: None,
                transparent: false,
                scale: Scale { reduction, centimetres },
                language: Language::default(),
            })
        };
        let new = ParaFormat::default();
        let left =
            ParaFormat { left_margin: Twips::points(113), first_line: Twips::points(113), ..new.clone() };
        let tabs = ["Tabs = 3.81 cm Left", "          5.08 cm Left", "          15.24 cm Left"];
        let margins = ["Left margin = 2.54 cm", "First line indent = 2.54 cm", "Right margin = 2.54 cm"];
        for reduction in [100, 80, 70] {
            assert_eq!(measured(&new, reduction, true), [&margins[..], &tabs].concat(), "{reduction}");
        }
        let dragged = ["Left margin = 3.99 cm", "First line indent = 3.99 cm", "Right margin = 2.54 cm"];
        assert_eq!(measured(&left, 100, true), [&dragged[..], &tabs].concat());
        let inches = [
            "Left margin = 1 in.",
            "First line indent = 1 in.",
            "Right margin = 1 in.",
            "Tabs = 1.5 in. Left",
            "          2 in. Left",
            "          6 in. Left",
        ];
        assert_eq!(measured(&new, 70, false), inches);
    }

    /// ST6 based: only the checked attributes, the two kinds apart; ES3 tsize: Table Style.
    #[test]
    fn based_style() {
        let chars = CharFormat::default();
        let four = Twips::points(4);
        let para = ParaFormat { left_margin: four, tabs: vec![], ..ParaFormat::default() };
        let d = Definition {
            chars: &chars,
            para: Some(&para),
            sets: (0, 0),
            base: Some("Body Style"),
            transparent: false,
            scale: INCHES,
            language: Language::default(),
        };
        assert_eq!(text(d), ["Based on: Body Style"]);
        let head = ["Based on: Body Style", "  with the following changes:", "..."];
        let sets = (affects::SIZE, affects::LEFT_MARGIN | affects::TABS);
        assert_eq!(
            text(Definition { sets, ..d }),
            [&head[..], &["Size = 12 pt.", "...", "Left margin = 0.06 in.", "Tabs = None"]].concat()
        );
        let sets = (0, affects::ALIGNMENT);
        assert_eq!(text(Definition { sets, ..d }), [&head[..], &["Alignment = Left"]].concat());
    }

    /// ST6 chars, transparent: the styles each on a line of its own.
    #[test]
    fn character_style() {
        let chars = CharFormat {
            bold: true,
            underline: Underline::Dotted,
            strike: true,
            vertical: VerticalPosition::Subscript(3),
            ..CharFormat::default()
        };
        let language = Language::default();
        let d = Definition {
            chars: &chars,
            para: None,
            sets: (ALL_CHAR, 0),
            base: None,
            transparent: true,
            scale: INCHES,
            language,
        };
        assert_eq!(
            text(d)[2..],
            [
                "Style = Bold",
                "          Underline (Dotted)",
                "          Strike Thru",
                "  (other styles transparent)",
                "Color = Black",
                "Super/Subscript = -3 pt.",
            ]
        );
        let plain = CharFormat::default();
        assert_eq!(text(Definition { chars: &plain, ..d })[2], "Style = Plain (transparent)");
    }

    #[test]
    fn color_names() {
        assert_eq!(color_name(palette(0, 2).unwrap()), "85% Gray");
        assert_eq!(color_name(palette(1, 3).unwrap()), "Red");
        assert_eq!(color_name(palette(7, 0).unwrap()), "Darkest Blue");
        assert_eq!(color_name(palette(10, 7).unwrap()), "Earth 8");
        assert_eq!(color_name(Rgb { red: 0x1212, green: 0, blue: 0xffff }), "#1200ff");
    }
}
