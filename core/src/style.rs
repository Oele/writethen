//! The document's style sheet: its paragraph and character styles (spec/file-format.md, "Style
//! sheet"; spec/editing.md, "Paragraph styles").

use crate::format::{Alignment, CharFormat, Exact, ParaFormat, Underline, VerticalPosition};
use crate::units::Twips;
use crate::words::Language;

/// The numbers of the styles every document has.
pub const BODY: u8 = 1;
pub const HEADER: u8 = 2;
pub const FOOTER: u8 = 3;
pub const FOOTNOTE: u8 = 4;
pub const FOOTNOTE_NUMBER: u8 = 5;
pub const FOOTNOTE_REFERENCE: u8 = 6;
pub const TABLE: u8 = 7;

/// Bit masks of the attributes a style sets or defines (spec/file-format.md).
pub const ALL_CHAR: u32 = 0xff80_7ef0;
pub const ALL_PARA: u16 = 0xf380;

/// The bit each Affects check box stands for in a style's masks (ES4).
pub mod affects {
    pub const FONT: u32 = 0x80;
    pub const SIZE: u32 = 0x40;
    pub const STYLE: u32 = 0xff80_7e00;
    pub const COLOR: u32 = 0x20;
    pub const SUPER_SUB: u32 = 0x10;
    pub const LEFT_MARGIN: u16 = 0x8000;
    pub const FIRST_LINE: u16 = 0x2000;
    pub const RIGHT_MARGIN: u16 = 0x4000;
    pub const ALIGNMENT: u16 = 0x0100;
    pub const LINE_SPACING: u16 = 0x1200;
    pub const TABS: u16 = 0x0080;
    /// The boxes as the dialog shows them: the character ones in the left column, from the
    /// top, then the paragraph ones in the right (ES3).
    pub const CHAR_BOXES: [u32; 5] = [FONT, SIZE, STYLE, COLOR, SUPER_SUB];
    pub const PARA_BOXES: [u16; 6] = [LEFT_MARGIN, FIRST_LINE, RIGHT_MARGIN, ALIGNMENT, LINE_SPACING, TABS];
}

/// `new` where `sets` covers an attribute, `old` elsewhere.
pub fn masked_chars(new: &CharFormat, old: &CharFormat, sets: u32) -> CharFormat {
    let on = |bit: u32| sets & bit == bit;
    let pick = |bit: u32| if on(bit) { new } else { old };
    let styled = pick(affects::STYLE);
    CharFormat {
        font: pick(affects::FONT).font.clone(),
        size: pick(affects::SIZE).size,
        bold: styled.bold,
        italic: styled.italic,
        underline: styled.underline,
        outline: styled.outline,
        shadow: styled.shadow,
        condense: styled.condense,
        extend: styled.extend,
        strike: styled.strike,
        color: pick(affects::COLOR).color,
        vertical: pick(affects::SUPER_SUB).vertical,
        style: new.style,
        exact: Exact {
            half_points: pick(affects::SIZE).exact.half_points,
            spacing: styled.exact.spacing,
            language: old.exact.language.clone(),
            kerning: styled.exact.kerning,
            line: styled.exact.line,
            east_asian: pick(affects::FONT).exact.east_asian.clone(),
            east_asian_signs: pick(affects::FONT).exact.east_asian_signs,
        },
    }
}

/// The same for a ruler.
pub fn masked_para(new: &ParaFormat, old: &ParaFormat, sets: u16) -> ParaFormat {
    let pick = |bit: u16| if sets & bit == bit { new } else { old };
    ParaFormat {
        style: new.style,
        left_margin: pick(affects::LEFT_MARGIN).left_margin,
        first_line: pick(affects::FIRST_LINE).first_line,
        right_margin: pick(affects::RIGHT_MARGIN).right_margin,
        alignment: pick(affects::ALIGNMENT).alignment,
        line_spacing: pick(affects::LINE_SPACING).line_spacing,
        room: pick(affects::LINE_SPACING).room,
        tabs: pick(affects::TABS).tabs.clone(),
    }
}

/// The ⌘ Key pop-up's items in order, as a style record holds each key (ST4a, ST4, ST4b):
/// None (0), a line (`None`), ⌘5 to ⌘9 and ⌘0 (their digits; ⌘5 seen), ⇧⌘M, ⇧⌘Q, ⇧⌘S and
/// ⇧⌘V (their capital letters; ⇧⌘M and ⇧⌘V seen), then F5 to F15 (0xe0 and the number: F5, F6 and F12
/// seen, ST12).
pub const KEYS: [Option<u8>; 23] = [
    Some(0),
    None,
    Some(b'5'),
    Some(b'6'),
    Some(b'7'),
    Some(b'8'),
    Some(b'9'),
    Some(b'0'),
    Some(b'M'),
    Some(b'Q'),
    Some(b'S'),
    Some(b'V'),
    Some(0xe5),
    Some(0xe6),
    Some(0xe7),
    Some(0xe8),
    Some(0xe9),
    Some(0xea),
    Some(0xeb),
    Some(0xec),
    Some(0xed),
    Some(0xee),
    Some(0xef),
];

/// How the ⌘ Key pop-up and the style submenus show a key: "⌘5", "⇧⌘M", "F5"; "None" for 0.
pub fn key_label(key: u8) -> String {
    match key {
        0 => "None".to_owned(),
        b'0'..=b'9' => format!("⌘{}", key as char),
        b'A'..=b'Z' => format!("⇧⌘{}", key as char),
        0xe1..=0xef => format!("F{}", key - 0xe0),
        _ => format!("key {key}"),
    }
}

/// What a key of a style's does in today's programs, and so in Modern: a style that has the key takes it from this.
pub fn key_of_today(key: u8) -> Option<&'static str> {
    match key {
        b'0' => Some("Zoom to 100%"),
        b'S' => Some("Save As"),
        0xe7 => Some("Check Spelling"),
        _ => None,
    }
}

/// The style bits of a character format as records hold them: bold 0x01, italic 0x02,
/// underline 0x04, outline 0x08, shadow 0x10, condense 0x20, extend 0x40.
pub fn style_bits(f: &CharFormat) -> u8 {
    [
        (f.bold, 0x01),
        (f.italic, 0x02),
        (f.underline == Underline::Single, 0x04),
        (f.outline, 0x08),
        (f.shadow, 0x10),
        (f.condense, 0x20),
        (f.extend, 0x40),
    ]
    .into_iter()
    .filter(|(on, _)| *on)
    .fold(0, |bits, (_, bit)| bits | bit)
}

/// The three bytes records hold the styles in: the style bits, Strike Thru, and the kinds of
/// underline other than Single.
pub fn style_bytes(f: &CharFormat) -> [u8; 3] {
    let underline = match f.underline {
        Underline::Double => 0x02,
        Underline::Thick => 0x04,
        Underline::Gray => 0x08,
        Underline::Charcoal => 0x10,
        Underline::Dashed => 0x20,
        Underline::Dotted => 0x40,
        Underline::None | Underline::Single => 0,
    };
    [style_bits(f), if f.strike { 0x80 } else { 0 }, underline]
}

/// `new` with the styles of `old` that are on as well: what a transparent character style does
/// (ST7 tbold: italic text in a transparent bold style became bold italic).
pub fn with_styles_of(new: &CharFormat, old: &CharFormat) -> CharFormat {
    CharFormat {
        bold: new.bold || old.bold,
        italic: new.italic || old.italic,
        underline: if new.underline == Underline::None { old.underline } else { new.underline },
        outline: new.outline || old.outline,
        shadow: new.shadow || old.shadow,
        condense: new.condense || old.condense,
        extend: new.extend || old.extend,
        strike: new.strike || old.strike,
        ..new.clone()
    }
}

/// `f` with only those of its styles that `own` has as well.
fn common_styles(own: &CharFormat, f: &CharFormat) -> CharFormat {
    CharFormat {
        bold: own.bold && f.bold,
        italic: own.italic && f.italic,
        underline: if own.underline == Underline::None { Underline::None } else { f.underline },
        outline: own.outline && f.outline,
        shadow: own.shadow && f.shadow,
        condense: own.condense && f.condense,
        extend: own.extend && f.extend,
        strike: own.strike && f.strike,
        ..f.clone()
    }
}

/// The Affects boxes whose attributes differ between two character formats.
pub fn differing_chars(a: &CharFormat, b: &CharFormat) -> u32 {
    let styled =
        |f: &CharFormat| (f.bold, f.italic, f.underline, f.outline, f.shadow, f.condense, f.extend, f.strike);
    [
        (a.font != b.font, affects::FONT),
        (a.size != b.size, affects::SIZE),
        (styled(a) != styled(b), affects::STYLE),
        (a.color != b.color, affects::COLOR),
        (a.vertical != b.vertical, affects::SUPER_SUB),
    ]
    .into_iter()
    .filter(|(differs, _)| *differs)
    .fold(0, |mask, (_, bit)| mask | bit)
}

/// The same for two rulers.
pub fn differing_para(a: &ParaFormat, b: &ParaFormat) -> u16 {
    [
        (a.left_margin != b.left_margin, affects::LEFT_MARGIN),
        (a.first_line != b.first_line, affects::FIRST_LINE),
        (a.right_margin != b.right_margin, affects::RIGHT_MARGIN),
        (a.alignment != b.alignment, affects::ALIGNMENT),
        ((a.line_spacing, a.room) != (b.line_spacing, b.room), affects::LINE_SPACING),
        (a.tabs != b.tabs, affects::TABS),
    ]
    .into_iter()
    .filter(|(differs, _)| *differs)
    .fold(0, |mask, (_, bit)| mask | bit)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StyleKind {
    Paragraph,
    Character,
}

/// One style. Its number is its place in the [`StyleSheet`], from 1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Style {
    pub kind: StyleKind,
    pub name: String,
    /// Whether the file holds the name: WriteNow's own styles go by fixed names, except Table
    /// Style.
    pub stored_name: bool,
    /// Whether a stored name comes after the record's other parts, as in a new document's
    /// Table Style, rather than first. A record WriteNow writes anew, for a new style or an
    /// edited one, has it first (ES1, ES3).
    pub name_last: bool,
    /// The style it is based on; 0 for none.
    pub based_on: u8,
    /// The style a new paragraph after one in this style gets ("Next paragraph use"); 0 for
    /// this style. The record holds the style's own number for that (ST4 nextuse).
    pub next: u8,
    /// The key that applies the style (the dialog's ⌘ Key), as the record's second byte holds
    /// it: the character, b'5' for ⌘5 (ST4 cmdkey); 0 for none.
    pub key: u8,
    /// The record's fifth byte: 7, its own number, in Table Style, 0 in the others. Meaning
    /// *unknown*.
    pub byte4: u8,
    /// The character format of a paragraph style, or what a character style changes.
    pub chars: CharFormat,
    /// A paragraph style's ruler; `style` is 0.
    pub para: Option<ParaFormat>,
    /// Which attributes the style sets itself (its Affects boxes, ES4, ST8) and which it
    /// defines, with those of the styles it is based on (ST8 based).
    pub char_sets: u32,
    pub char_defines: u32,
    pub para_sets: u16,
    pub para_defines: u16,
    /// The byte the paragraph part holds where a paragraph record holds the style number: 0 in
    /// WriteNow's own styles, the style of the paragraph it was made from in one made with New…
    /// (ST1, ST12), and its base's in one based on another (ST5, ST13).
    pub origin: u8,
    /// The flags of the style's entry in the file's table. Meaning *unknown*.
    pub flags: u32,
    /// The record's first byte: 0x30 for a paragraph style, 0x10 for the two footnote
    /// character styles, 0x20 for a character style made with New… (CS1).
    pub code: u8,
    /// The six bytes after the character part's fields. The first three are the styles it
    /// turns off, as [`style_bytes`] has them: ff 80 7e in a paragraph style, the complement
    /// of its own styles in a character style (fe 80 7e for bold, CS1), zeros in a transparent
    /// one (ST7) and in the footnote character styles. With a style chosen from the Style menu
    /// in the dialog of a style based on none the whole complement: fe ff ff for bold (ST7).
    /// The last three are zeros or left over from memory.
    pub tail: [u8; 6],
}

/// The six bytes after a paragraph style's character fields.
const PARA_TAIL: [u8; 6] = [0xff, 0x80, 0x7e, 0, 0, 0];

impl Style {
    /// A paragraph style made from a paragraph's ruler and characters, as Paragraph Styles ▸
    /// New… makes it (ST1): based on none, setting everything.
    pub fn paragraph(name: &str, chars: &CharFormat, para: &ParaFormat) -> Style {
        Style {
            kind: StyleKind::Paragraph,
            name: name.to_owned(),
            stored_name: true,
            name_last: false,
            based_on: 0,
            next: 0,
            key: 0,
            byte4: 0,
            chars: chars.clone(),
            para: Some(ParaFormat { style: 0, ..para.clone() }),
            char_sets: ALL_CHAR,
            char_defines: ALL_CHAR,
            para_sets: ALL_PARA,
            para_defines: ALL_PARA,
            origin: 1,
            flags: 0,
            code: 0x30,
            tail: PARA_TAIL,
        }
    }

    /// A character style made from a character's format, as Character Styles ▸ New… makes
    /// it (CS1): based on none, setting every character attribute.
    pub fn character(name: &str, chars: &CharFormat) -> Style {
        Style {
            kind: StyleKind::Character,
            name: name.to_owned(),
            stored_name: true,
            name_last: false,
            based_on: 0,
            next: 0,
            key: 0,
            byte4: 0,
            chars: CharFormat { style: 0, ..chars.clone() },
            para: None,
            char_sets: ALL_CHAR,
            char_defines: ALL_CHAR,
            para_sets: 0,
            para_defines: 0,
            origin: 0,
            flags: 0,
            code: 0x20,
            tail: [!style_bits(chars), 0x80, 0x7e, 0, 0, 0],
        }
    }

    /// The tail follows the styles, but in the footnote character styles and transparent ones,
    /// where it is zeros (ST4 addchar, ST5 pfollow: Body Style and the styles based on it made
    /// bold held fe; ST7 edit).
    pub fn refresh_tail(&mut self) {
        match self.tail[1..3] {
            [0, 0] => {}
            [0x80, 0x7e] => self.tail[0] = !style_bits(&self.chars),
            _ => self.make_opaque(),
        }
    }

    /// Whether the style leaves the text's other styles on: Transparent in the Character Style
    /// dialog's Style menu (ST7).
    pub fn transparent(&self) -> bool {
        self.kind == StyleKind::Character && self.tail[..3] == [0; 3]
    }

    /// Whether it is one of the two footnote styles, whose dialog has no more than a name and
    /// the Affects boxes (ST8).
    pub fn is_marker(&self) -> bool {
        self.kind == StyleKind::Character && self.code == 0x10
    }

    /// The format a character style gives text that is `under` without it, such as the
    /// characters of its paragraph's style: what its Affects boxes leave out stays (ST8), and
    /// with a transparent one the styles that are on (ST7 tbody, tpitalic).
    pub fn over(&self, under: &CharFormat) -> CharFormat {
        let own = masked_chars(&self.chars, under, self.char_defines);
        if self.transparent() { with_styles_of(&own, under) } else { own }
    }

    /// A character style's definition once it takes the format `f` of text in it: what it
    /// defines (ST8 addboth); a transparent one loses the styles taken off.
    pub fn taking(&self, f: &CharFormat) -> CharFormat {
        let new = masked_chars(f, &self.chars, self.char_defines);
        if self.transparent() { common_styles(&self.chars, &new) } else { new }
    }

    /// What text of the format `f` in this character style has beside the style, given the
    /// format `under` for what the style gives (ST8 addsize, addtrans).
    pub fn beside(&self, f: &CharFormat, under: &CharFormat) -> CharFormat {
        let own = masked_chars(under, f, self.char_defines);
        if !self.transparent() || self.char_defines & affects::STYLE == 0 {
            return own;
        }
        let c = &self.chars;
        CharFormat {
            bold: if c.bold { under.bold } else { f.bold },
            italic: if c.italic { under.italic } else { f.italic },
            underline: if c.underline == Underline::None { f.underline } else { under.underline },
            outline: if c.outline { under.outline } else { f.outline },
            shadow: if c.shadow { under.shadow } else { f.shadow },
            condense: if c.condense { under.condense } else { f.condense },
            extend: if c.extend { under.extend } else { f.extend },
            strike: if c.strike { under.strike } else { f.strike },
            ..own
        }
    }

    pub fn make_transparent(&mut self) {
        self.tail = [0; 6];
    }

    /// Opaque: every style the style does not have is turned off (ST7 opaque, editopaque).
    pub fn make_opaque(&mut self) {
        let [a, b, c] = style_bytes(&self.chars);
        self.tail = [!a, !b, !c, 0, 0, 0];
    }

    /// What the lists sort it by: its name whatever the case, and a name comes after those that begin
    /// with it (ST13 prefixes: Aaa, Aab, Aa and Zoom, Zoo, Zo).
    pub(crate) fn in_order(&self, language: Language) -> String {
        language.style_name(&self.name).to_lowercase() + "\u{10ffff}"
    }

    /// Whether the Character Styles submenu lists it: the footnote styles are not (CS1).
    pub fn listed_character(&self) -> bool {
        self.kind == StyleKind::Character && !self.is_marker()
    }
}

/// How many styles a document can have: a style's number is a byte.
pub const MOST_STYLES: usize = 255;

/// The styles of a document, numbered from 1. A deleted style leaves its number unused
/// (`None`), and editing a style left five unused numbers after the others (ES1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StyleSheet(pub Vec<Option<Style>>);

impl Default for StyleSheet {
    /// The style sheet of a new document (F1, F2: the same in all 41 documents).
    fn default() -> Self {
        let body = ParaFormat::default();
        let centred = ParaFormat { alignment: Alignment::Center, ..body.clone() };
        let four = Twips::points(4);
        let table = ParaFormat {
            left_margin: four,
            right_margin: four,
            first_line: four,
            tabs: vec![],
            ..body.clone()
        };
        let sized = |size| CharFormat { size, ..CharFormat::default() };
        let para = |name: &str, based_on, char_sets, para_sets, size, para: &ParaFormat| Style {
            kind: StyleKind::Paragraph,
            name: name.to_owned(),
            stored_name: false,
            name_last: false,
            based_on,
            next: 0,
            key: 0,
            byte4: 0,
            chars: sized(size),
            para: Some(para.clone()),
            char_sets,
            char_defines: ALL_CHAR,
            para_sets,
            para_defines: ALL_PARA,
            origin: 0,
            flags: 0x0200_0000,
            code: 0x30,
            tail: PARA_TAIL,
        };
        let character = |name: &str, size| Style {
            kind: StyleKind::Character,
            name: name.to_owned(),
            stored_name: false,
            name_last: false,
            based_on: 0,
            next: 0,
            key: 0,
            byte4: 0,
            chars: CharFormat { vertical: VerticalPosition::Superscript(4), ..sized(size) },
            para: None,
            char_sets: 0x50,
            char_defines: 0x50,
            para_sets: 0,
            para_defines: 0,
            origin: 0,
            flags: 0x0200_0000,
            code: 0x10,
            tail: [0; 6],
        };
        StyleSheet(
            [
                para("Body Style", 0, ALL_CHAR, ALL_PARA, 12, &body),
                para("Header Style", BODY, 0, 0x0100, 12, &centred),
                para("Footer Style", BODY, 0, 0x0100, 12, &centred),
                para("Footnote Style", BODY, 0x40, 0, 10, &body),
                character("Footnote Number Style", 9),
                character("Footnote Reference Style", 10),
                Style {
                    byte4: TABLE,
                    stored_name: true,
                    name_last: true,
                    flags: 0x0400_0000,
                    ..para("Table Style", BODY, 0, 0xe080, 12, &table)
                },
            ]
            .into_iter()
            .map(Some)
            .collect(),
        )
    }
}

impl StyleSheet {
    /// Style `number`, from 1.
    pub fn get(&self, number: u8) -> Option<&Style> {
        usize::from(number).checked_sub(1).and_then(|i| self.0.get(i)).and_then(Option::as_ref)
    }

    /// Style `number` to change.
    pub fn get_mut(&mut self, number: u8) -> Option<&mut Style> {
        usize::from(number).checked_sub(1).and_then(|i| self.0.get_mut(i)).and_then(Option::as_mut)
    }

    /// The numbers of the styles in use.
    pub fn numbers(&self) -> impl Iterator<Item = u8> + '_ {
        (1..=self.0.len().min(MOST_STYLES) as u8).filter(|&n| self.get(n).is_some())
    }

    /// The styles that `number` is based on, the nearest first. It ends whatever the sheet holds: at
    /// a style that is not there, and before one that came already, where styles are based on each
    /// other in a ring (`number` itself comes last then, if it is in the ring).
    pub fn bases(&self, number: u8) -> Vec<u8> {
        let mut bases = Vec::new();
        let mut at = number;
        while let Some(style) = self.get(at) {
            at = style.based_on;
            if self.get(at).is_none() || bases.contains(&at) {
                break;
            }
            bases.push(at);
        }
        bases
    }

    /// Whether style `number` can be based on `base`: on none (0), or on one of its kind that is not
    /// itself and not based on it.
    pub fn can_base(&self, number: u8, base: u8) -> bool {
        let alike = || self.get(base).zip(self.get(number)).is_some_and(|(b, s)| b.kind == s.kind);
        base == 0 || (alike() && base != number && !self.bases(base).contains(&number))
    }

    /// Bases a style on none where a damaged file has it on one that cannot be its base: one that is
    /// not there, one of the other kind, or one that is based on it in turn. Such styles would be in
    /// no menu.
    pub(crate) fn mend_bases(&mut self) {
        for n in self.numbers().collect::<Vec<_>>() {
            let base = self.get(n).map_or(0, |s| s.based_on);
            if !self.can_base(n, base) {
                self.get_mut(n).expect("a style in use").based_on = 0;
            }
        }
    }

    /// Whether the document has a style of its own, beyond those of a new document: its window
    /// then shows the style pop-ups (ST1, ST2; not after a style was edited, ES1).
    pub fn has_own(&self) -> bool {
        self.0.iter().skip(StyleSheet::default().0.len()).any(Option::is_some)
    }

    /// The paragraph styles as the Paragraph Styles submenu lists them (ST1b, ST2): those based
    /// on none in alphabetical order, each followed by the styles based on it, indented, in
    /// the same order. Gives each style's number and depth.
    pub fn paragraph_menu(&self) -> Vec<(u8, usize)> {
        self.paragraph_menu_in(Language::default())
    }

    /// The same with the names in a language, which gives them another order.
    pub fn paragraph_menu_in(&self, language: Language) -> Vec<(u8, usize)> {
        let mut styles: Vec<(u8, &Style)> = self
            .numbers()
            .filter_map(|n| self.get(n).map(|s| (n, s)))
            .filter(|(_, s)| s.kind == StyleKind::Paragraph)
            .collect();
        // Backwards, as they are taken from the end of `next`.
        styles.sort_by_key(|(n, s)| std::cmp::Reverse((s.in_order(language), *n)));
        let based_on = |base: u8, depth: usize| {
            styles.iter().filter(move |(_, s)| s.based_on == base).map(move |&(n, _)| (n, depth))
        };
        let mut out = Vec::new();
        let mut next: Vec<(u8, usize)> = based_on(0, 0).collect();
        while let Some((n, depth)) = next.pop() {
            out.push((n, depth));
            next.extend(based_on(n, depth + 1));
        }
        out
    }

    /// The name New… proposes for a paragraph style: Paragraph Style-1 in a new document (ST1);
    /// the first free number after that (assumed).
    pub fn new_paragraph_name(&self) -> String {
        self.free_name("Paragraph Style")
    }

    /// The same for a character style: Character Style-1 in a new document (CS1).
    pub fn new_character_name(&self) -> String {
        self.free_name("Character Style")
    }

    fn free_name(&self, stem: &str) -> String {
        (1..)
            .map(|k| format!("{stem}-{k}"))
            .find(|name| self.0.iter().flatten().all(|s| &s.name != name))
            .expect("a free name")
    }

    /// The Character Styles submenu's styles after No Character Style, in alphabetical order
    /// (CS1: the footnote styles are not listed).
    pub fn character_menu(&self, language: Language) -> Vec<u8> {
        let mut out: Vec<(u8, String)> = self
            .numbers()
            .filter_map(|n| self.get(n).filter(|s| s.listed_character()).map(|s| (n, s.in_order(language))))
            .collect();
        out.sort_by(|a, b| a.1.cmp(&b.1));
        out.into_iter().map(|(n, _)| n).collect()
    }

    /// Adds a style and gives its number: the first unused one (ST8 editnew, delnew), or the
    /// next after the last. None if all 255 are taken.
    pub fn add(&mut self, style: Style) -> Option<u8> {
        let at = self.0.iter().position(Option::is_none).unwrap_or(self.0.len());
        let number = u8::try_from(at + 1).ok()?;
        if at == self.0.len() {
            self.0.push(None);
        }
        self.0[at] = Some(style);
        Some(number)
    }

    /// Makes sure that `count` numbers are unused, with new ones after the last: editing a
    /// style needs them for the time it takes, and uses the same ones again the next time (ST8
    /// editmany).
    pub fn reserve(&mut self, count: usize) {
        let unused = self.0.iter().filter(|s| s.is_none()).count();
        let end = (self.0.len() + count.saturating_sub(unused)).min(MOST_STYLES);
        self.0.resize(end.max(self.0.len()), None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_order() {
        let mut sheet = StyleSheet::default();
        let names = |sheet: &StyleSheet| -> Vec<(String, usize)> {
            sheet.paragraph_menu().iter().map(|&(n, d)| (sheet.get(n).unwrap().name.clone(), d)).collect()
        };
        let row = |name: &str, depth| (name.to_owned(), depth);
        // A new document's (spec/menus.md).
        assert_eq!(
            names(&sheet),
            [
                row("Body Style", 0),
                row("Footer Style", 1),
                row("Footnote Style", 1),
                row("Header Style", 1),
                row("Table Style", 1)
            ]
        );
        // ST1b and ST2: a new style based on none sorts among the top level.
        let p = ParaFormat::default();
        sheet.add(Style::paragraph("Paragraph Style-1", &CharFormat::default(), &p));
        sheet.add(Style::paragraph("Aardvark", &CharFormat::default(), &p));
        let got = names(&sheet);
        assert_eq!(got[0], row("Aardvark", 0));
        assert_eq!(got[1], row("Body Style", 0));
        assert_eq!(got.last().unwrap(), &row("Paragraph Style-1", 0));
        assert_eq!(sheet.new_paragraph_name(), "Paragraph Style-2");
        assert!(sheet.has_own());
        assert!(!StyleSheet::default().has_own());
    }

    /// `made` paragraph styles after a new document's, from number 8, with the bases `based_on`.
    fn sheet_of(based_on: &[u8]) -> StyleSheet {
        let mut sheet = StyleSheet::default();
        for (i, &base) in based_on.iter().enumerate() {
            let style =
                Style::paragraph(&format!("Made {i:03}"), &CharFormat::default(), &ParaFormat::default());
            sheet.add(Style { based_on: base, ..style });
        }
        sheet
    }

    /// The menu lists each style once, also one that stands on more than eight others.
    #[test]
    fn menu_of_a_long_chain() {
        let mut bases: Vec<u8> = (7..MOST_STYLES as u8).collect();
        bases[0] = 0;
        let sheet = sheet_of(&bases);
        let menu = sheet.paragraph_menu();
        assert_eq!(menu.len(), 5 + bases.len());
        assert_eq!(menu.last(), Some(&(u8::MAX, bases.len() - 1)));
        assert_eq!(sheet.bases(u8::MAX).len(), bases.len() - 1);
        assert!(sheet.can_base(8, 0) && !sheet.can_base(8, 8) && !sheet.can_base(8, u8::MAX));
        assert!(sheet.can_base(u8::MAX, 8) && !sheet.can_base(u8::MAX, 5));
    }

    /// Styles based on each other in a ring, on themselves, on none that is there or on one of the
    /// other kind: every walk ends, and mended all are in the menu, those before the ring still
    /// based on it.
    #[test]
    fn rings_are_broken() {
        // 8 on 9, 9 on 10, 10 on 9, 11 on itself, 12 on a number without a style, 13 on a character
        // style, 14 on Body Style.
        let mut sheet = sheet_of(&[9, 10, 9, 11, 200, 5, 1]);
        assert_eq!((sheet.bases(8), sheet.bases(9)), (vec![9, 10], vec![10, 9]));
        assert_eq!((sheet.bases(11), sheet.bases(12)), (vec![11], vec![]));
        assert_eq!(sheet.paragraph_menu().len(), 6);
        sheet.mend_bases();
        let bases: Vec<u8> = (8..=14).map(|n| sheet.get(n).unwrap().based_on).collect();
        assert_eq!(bases, [9, 0, 9, 0, 0, 0, 1]);
        let menu = sheet.paragraph_menu();
        assert_eq!(menu.len(), 12);
        assert!(menu.contains(&(8, 1)) && menu.contains(&(9, 0)) && menu.contains(&(10, 1)));
    }
}
