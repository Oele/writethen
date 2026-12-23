//! The document's style sheet: its paragraph and character styles (spec/file-format.md, "Style
//! sheet"; spec/editing.md, "Paragraph styles").

use crate::format::{Alignment, CharFormat, ParaFormat, VerticalPosition};
use crate::units::Twips;

/// The numbers of the styles every document has.
pub const BODY: u8 = 1;
pub const HEADER: u8 = 2;
pub const FOOTER: u8 = 3;
pub const FOOTNOTE: u8 = 4;
pub const FOOTNOTE_NUMBER: u8 = 5;
pub const FOOTNOTE_REFERENCE: u8 = 6;
pub const TABLE: u8 = 7;

/// Bit masks of the attributes a style sets or defines (*likely*; spec/file-format.md).
pub const ALL_CHAR: u32 = 0xff80_7ef0;
pub const ALL_PARA: u16 = 0xf380;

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
    /// The style it is based on; 0 for none.
    pub based_on: u8,
    /// The style a new paragraph after one in this style gets; 0 for this style.
    pub next: u8,
    /// The character format of a paragraph style, or what a character style changes.
    pub chars: CharFormat,
    /// A paragraph style's ruler; `style` is 0.
    pub para: Option<ParaFormat>,
    /// Which attributes the style sets itself and which it defines (bit masks, *likely*).
    pub char_sets: u32,
    pub char_defines: u32,
    pub para_sets: u16,
    pub para_defines: u16,
    /// The byte the paragraph part holds where a paragraph record holds the style number: 0 in
    /// WriteNow's own styles, 1 in a style made with New… (ST1). Meaning *unknown*.
    pub origin: u8,
    /// The flags of the style's entry in the file's table. Meaning *unknown*.
    pub flags: u32,
    /// The record's first byte: 0x30 for a paragraph style, 0x10 for the two footnote
    /// character styles, 0x20 for a character style made with New… (CS1).
    pub code: u8,
    /// The six bytes after the character part's fields: ff 80 7e 00 00 00 in a paragraph
    /// style, fe 80 7e 00 00 00 in one character style made with New…, zeros in the footnote
    /// character styles. Meaning *unknown*.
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
            based_on: 0,
            next: 0,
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
            based_on: 0,
            next: 0,
            chars: CharFormat { style: 0, ..chars.clone() },
            para: None,
            char_sets: ALL_CHAR,
            char_defines: ALL_CHAR,
            para_sets: 0,
            para_defines: 0,
            origin: 0,
            flags: 0,
            code: 0x20,
            tail: [0xfe, 0x80, 0x7e, 0, 0, 0],
        }
    }

    /// Whether the Character Styles submenu lists it: the footnote styles are not (CS1).
    pub fn listed_character(&self) -> bool {
        self.kind == StyleKind::Character && self.code != 0x10
    }
}

/// The styles of a document, numbered from 1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StyleSheet(pub Vec<Style>);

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
            based_on,
            next: 0,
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
            based_on: 0,
            next: 0,
            chars: CharFormat { vertical: VerticalPosition::Superscript, ..sized(size) },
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
        StyleSheet(vec![
            para("Body Style", 0, ALL_CHAR, ALL_PARA, 12, &body),
            para("Header Style", BODY, 0, 0x0100, 12, &centred),
            para("Footer Style", BODY, 0, 0x0100, 12, &centred),
            para("Footnote Style", BODY, 0x40, 0, 10, &body),
            character("Footnote Number Style", 9),
            character("Footnote Reference Style", 10),
            Style {
                next: TABLE,
                stored_name: true,
                flags: 0x0400_0000,
                ..para("Table Style", BODY, 0, 0xe080, 12, &table)
            },
        ])
    }
}

impl StyleSheet {
    /// Style `number`, from 1.
    pub fn get(&self, number: u8) -> Option<&Style> {
        usize::from(number).checked_sub(1).and_then(|i| self.0.get(i))
    }

    /// Whether the document has a style of its own, beyond those of a new document: its window
    /// then shows the style pop-ups (ST1, ST2).
    pub fn has_own(&self) -> bool {
        self.0.len() > StyleSheet::default().0.len()
    }

    /// The paragraph styles as the Paragraph Styles submenu lists them (ST1b, ST2): those based
    /// on none in alphabetical order, each followed by the styles based on it, indented, in
    /// the same order. Gives each style's number and depth.
    pub fn paragraph_menu(&self) -> Vec<(u8, usize)> {
        let mut out = Vec::new();
        self.add_children(0, 0, &mut out);
        out
    }

    fn add_children(&self, base: u8, depth: usize, out: &mut Vec<(u8, usize)>) {
        let mut children: Vec<(u8, &Style)> = (1..=self.0.len() as u8)
            .filter_map(|n| self.get(n).map(|s| (n, s)))
            .filter(|(_, s)| s.kind == StyleKind::Paragraph && s.based_on == base)
            .collect();
        children.sort_by_key(|(_, s)| s.name.to_lowercase());
        for (n, _) in children {
            out.push((n, depth));
            if depth < 8 {
                self.add_children(n, depth + 1, out);
            }
        }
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
            .find(|name| self.0.iter().all(|s| &s.name != name))
            .expect("a free name")
    }

    /// The Character Styles submenu's styles after No Character Style, in alphabetical order
    /// (CS1: the footnote styles are not listed).
    pub fn character_menu(&self) -> Vec<u8> {
        let mut out: Vec<(u8, String)> = (1..=self.0.len() as u8)
            .filter_map(|n| self.get(n).filter(|s| s.listed_character()).map(|s| (n, s.name.to_lowercase())))
            .collect();
        out.sort_by(|a, b| a.1.cmp(&b.1));
        out.into_iter().map(|(n, _)| n).collect()
    }

    /// Adds a style at the end and gives its number.
    pub fn add(&mut self, style: Style) -> u8 {
        self.0.push(style);
        self.0.len() as u8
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
}
