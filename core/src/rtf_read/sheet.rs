//! The style sheet of an RTF file.

use super::{Chars, Ends, Para, Reader, apply, plain};
use crate::document::Story;
use crate::format::{CharFormat, Kerning, ParaFormat};
use crate::of_word::Lines;
use crate::style::{self, Style, StyleKind, StyleSheet, affects};

/// The words kept of one style, and how far what it is based on is followed.
const MOST_WORDS: usize = 300;
const DEEPEST: usize = 12;

/// A style as the file has it.
#[derive(Clone, Debug, Default)]
pub(crate) struct Entry<'a> {
    pub(super) name: String,
    /// The name has ended.
    pub(super) ended: bool,
    words: Vec<(&'a str, Option<i32>)>,
    /// Its number in the document: 0 for one that the document has not got.
    number: Option<u8>,
}

impl<'a> Entry<'a> {
    pub(crate) fn new(name: String) -> Entry<'a> {
        Entry { name, ended: true, ..Entry::default() }
    }

    pub(crate) fn word(&mut self, word: &'a str, n: Option<i32>) {
        if self.words.len() < MOST_WORDS {
            self.words.push((word, n));
        }
    }

    fn value(&self, word: &str) -> Option<i32> {
        self.words.iter().find(|(w, _)| *w == word).and_then(|(_, n)| *n)
    }

    fn has(&self, word: &str) -> bool {
        self.words.iter().any(|(w, _)| *w == word)
    }

    /// Its number in the file, and whether it is a character style; None for a table's.
    fn key(&self) -> Option<(bool, i32)> {
        if self.has("ts") || self.has("tsrowd") || self.has("ds") {
            return None;
        }
        match self.value("cs") {
            Some(n) => Some((true, n)),
            None => Some((false, self.value("s").unwrap_or(0))),
        }
    }

    /// The Affects boxes of what a character style sets.
    fn sets(&self) -> u32 {
        let box_of = |word: &str| match word {
            "f" => affects::FONT,
            "fs" => affects::SIZE,
            "cf" => affects::COLOR,
            "up" | "dn" | "super" | "sub" | "nosupersub" => affects::SUPER_SUB,
            "b" | "i" | "outl" | "shad" | "strike" | "striked" | "v" | "expnd" | "expndtw" => affects::STYLE,
            word if word.starts_with("ul") => affects::STYLE,
            _ => 0,
        };
        self.words.iter().fold(0, |sets, (word, _)| sets | box_of(word))
    }

    /// The style every document has that this one takes the place of: those with WriteNow's names, and
    /// the ones other programs have for the same.
    fn built_in(&self, character: bool, n: i32) -> Option<u8> {
        let name = self.name.trim().to_lowercase();
        let found = match (character, name.as_str()) {
            (true, "footnote number style") => style::FOOTNOTE_NUMBER,
            (true, "footnote reference style" | "footnote reference" | "footnote characters") => {
                style::FOOTNOTE_REFERENCE
            }
            (true, _) => return None,
            (false, "body style") => style::BODY,
            (false, "header style" | "header") => style::HEADER,
            (false, "footer style" | "footer") => style::FOOTER,
            (false, "footnote style" | "footnote text" | "footnote") => style::FOOTNOTE,
            (false, "table style") => style::TABLE,
            // RT2 styles: "Normal" becomes Body Style.
            (false, "normal") => style::BODY,
            (false, _) if n == 0 => style::BODY,
            _ => return None,
        };
        Some(found)
    }
}

impl<'a> Reader<'a> {
    /// Gives the styles read so far their numbers: WriteNow's own keep theirs, the others come after
    /// them in the file's order (RT2 styles).
    pub(crate) fn number_styles(&mut self) {
        for i in 0..self.entries.len() {
            if self.entries[i].number.is_some() {
                continue;
            }
            let number = match self.entries[i].key() {
                Some(key) if !self.numbers.contains_key(&key) => {
                    let entry = &self.entries[i];
                    let built_in = match u8::try_from(key.1) {
                        // Whatever a user called them.
                        Ok(n) if self.ours => (1..=style::TABLE).contains(&n).then_some(n),
                        _ => entry.built_in(key.0, key.1),
                    };
                    let own = !key.0 || self.ours || entry.sets() != 0;
                    let next = self.next_number;
                    let number = built_in.or_else(|| (own && next < u8::MAX).then_some(next)).unwrap_or(0);
                    self.next_number += u8::from(number == next && built_in.is_none());
                    self.numbers.insert(key, (number, i));
                    number
                }
                _ => 0,
            };
            self.entries[i].number = Some(number);
        }
    }

    /// The document's number of a style, 0 for none.
    pub(crate) fn number_of(&self, n: Option<i32>, character: bool) -> u8 {
        n.and_then(|n| self.numbers.get(&(character, n))).map_or(0, |(number, _)| *number)
    }

    /// The style a paragraph has: 0 for the one its text has anyway.
    pub(super) fn paragraph_style(&self, n: Option<i32>, in_cell: bool) -> u8 {
        let number = self.number_of(n, false);
        if in_cell {
            // Word has no style of its own for tables.
            if self.row.of_word.is_some() {
                return if number == 0 { style::BODY } else { number };
            }
            let none = number == 0 || number == style::BODY && !self.ours;
            return if none { style::TABLE } else { number };
        }
        let own = match self.innermost() {
            Ends::Band { footer: false, .. } => style::HEADER,
            Ends::Band { footer: true, .. } => style::FOOTER,
            Ends::Note => style::FOOTNOTE,
            _ => style::BODY,
        };
        if number == own { 0 } else { number }
    }

    /// What a style looks like on text that is `under` without it, by its own words after those of the
    /// styles it is based on.
    pub(crate) fn styled(&self, n: Option<i32>, character: bool, under: (Chars, Para)) -> (Chars, Para) {
        self.replay(&self.chain(n, character), under)
    }

    /// A paragraph style of the file and those it is based on, the nearest first.
    pub(crate) fn bases_of(&self, n: i32) -> Vec<i32> {
        self.chain(Some(n), false).into_iter().filter_map(|i| self.entries[i].value("s")).collect()
    }

    /// The places in `entries` of a style and of those it is based on.
    fn chain(&self, n: Option<i32>, character: bool) -> Vec<usize> {
        let mut chain = Vec::new();
        let mut next = n;
        while let Some(&(_, i)) = next.and_then(|n| self.numbers.get(&(character, n))) {
            if chain.contains(&i) || chain.len() == DEEPEST {
                break;
            }
            chain.push(i);
            next = self.entries[i].value("sbasedon");
        }
        chain
    }

    fn replay(&self, chain: &[usize], (mut chars, mut para): (Chars, Para)) -> (Chars, Para) {
        for &i in chain.iter().rev() {
            for &(word, n) in &self.entries[i].words {
                apply(word, n, &mut chars, &mut para);
            }
        }
        (chars, para)
    }

    /// What a style of the file is by itself.
    fn definition(&mut self, i: usize) -> (CharFormat, ParaFormat) {
        let under = (plain(self.default_font), Para::default());
        let (character, n) = self.entries[i].key().unwrap_or((false, 0));
        let (chars, para) = match self.inherits || character {
            true => self.styled(Some(n), character, under),
            false => self.replay(&[i], under),
        };
        let chars = Chars { style: None, capitals: false, small_capitals: false, language: 0, ..chars };
        let in_cell = self.ours && self.entries[i].number == Some(style::TABLE);
        // The room in the cells of the row that came last is not that of the style.
        let row = std::mem::take(&mut self.row);
        let mut ruler = self.ruler(&para, in_cell);
        self.row = row;
        self.count_places(&para);
        let number = self.entries[i].number.filter(|_| !character);
        self.keeps_of_styles.extend(number.map(|n| (n, [para.keep_next, para.keep, para.new_page])));
        if let Some(lines) = para.lines() {
            self.lines_of_styles.extend(number.map(|n| (n, lines)));
            if let Lines::Times(_) = lines {
                ruler.line_spacing = super::spaced(lines, &self.format(chars), self.metrics);
            }
        }
        (self.format(chars), ruler)
    }

    /// The document's style sheet: a new document's, with the file's styles.
    pub(super) fn sheet(&mut self) -> StyleSheet {
        let mut sheet = StyleSheet::default();
        let mut of_file: Vec<Option<usize>> = vec![None; usize::from(u8::MAX) + 1];
        for (i, entry) in self.entries.iter().enumerate() {
            if let Some(n) = entry.number.filter(|&n| n > 0) {
                of_file[usize::from(n)].get_or_insert(i);
            }
        }
        // Body Style is what text without a style looks like.
        let body = match of_file[usize::from(style::BODY)] {
            Some(i) => self.definition(i),
            None => (self.format(plain(self.default_font)), self.ruler(&Para::default(), false)),
        };
        for n in 1..self.next_number {
            let of_file = of_file[usize::from(n)];
            let entry = of_file.map(|i| self.entries[i].clone());
            let made = of_file.map(|i| self.definition(i));
            if n > style::TABLE {
                let (Some(entry), Some((chars, para))) = (entry, made) else { continue };
                sheet.add(self.style(&entry, n, chars, para));
                continue;
            }
            if let (true, Some(entry), Some((chars, para))) = (self.ours, &entry, &made) {
                // Older documents of WriteNow have styles of their own under some of these numbers.
                let theirs = self.style(entry, n, chars.clone(), para.clone());
                let own = sheet.get_mut(n).expect("a style every document has");
                if (&own.name, own.kind) != (&theirs.name, theirs.kind) {
                    *own = theirs;
                    continue;
                }
            }
            let own = sheet.get_mut(n).expect("a style every document has");
            let (chars, para) = match made {
                _ if n == style::BODY => body.clone(),
                // Table Style's margins are from the edges of a cell, which are not in the file.
                Some((chars, _)) if n == style::TABLE && !self.ours => {
                    let para = own.para.clone().unwrap_or_default();
                    (chars, ParaFormat { line_spacing: body.1.line_spacing, ..para })
                }
                Some((chars, para)) => (chars, para),
                None => {
                    // What they do not set themselves is Body Style's.
                    let mut chars = style::masked_chars(&own.chars, &body.0, own.char_sets);
                    if own.kind == StyleKind::Character {
                        // It says nothing of what a document of Word has besides.
                        chars.exact.kerning = Kerning::default();
                    }
                    let para = own.para.as_ref().map(|p| style::masked_para(p, &body.1, own.para_sets));
                    (chars, para.unwrap_or_default())
                }
            };
            own.chars = CharFormat { style: 0, ..chars };
            own.para = own.para.is_some().then_some(ParaFormat { style: 0, ..para });
            if let (Some(entry), true) = (entry, own.kind == StyleKind::Character) {
                own.char_sets = entry.sets();
                // As below it is based on nothing in another program's file.
                own.char_defines = if self.ours { self.defines(&entry) } else { own.char_sets };
            }
        }
        self.relate(&mut sheet);
        sheet
    }

    /// What a character style says of its text with those that it is based on.
    fn defines(&self, entry: &Entry) -> u32 {
        self.chain(entry.value("cs"), true).iter().fold(0, |sets, &i| sets | self.entries[i].sets())
    }

    fn style(&self, entry: &Entry, number: u8, chars: CharFormat, para: ParaFormat) -> Style {
        // Word puts other names of the style after a comma.
        let name = if self.ours { Some(&*entry.name) } else { entry.name.split(',').next() };
        let name = name.unwrap_or(&entry.name).trim();
        // What WriteThen wrote as RTF has the names as they were.
        let name = match self.ours && !self.literal {
            true => entry.name.clone(),
            false => name.chars().take(31).collect::<String>().trim_end().to_owned(),
        };
        let name = if name.is_empty() { format!("Style {number}") } else { name };
        let mut made = if entry.has("cs") {
            Style::character(&name, &chars)
        } else {
            Style::paragraph(&name, &chars, &para)
        };
        if entry.has("cs") {
            made.char_sets = entry.sets();
            made.char_defines = self.defines(entry);
            if entry.has("additive") {
                made.make_transparent();
            }
        }
        made
    }

    /// What the styles are based on and what follows them, and with that what each sets itself.
    fn relate(&self, sheet: &mut StyleSheet) {
        for entry in &self.entries {
            let Some(n) = entry.number.filter(|&n| n >= style::BODY) else { continue };
            if entry.has("cs") {
                let base = self.number_of(entry.value("sbasedon"), true);
                let Some(under) = sheet.get(base).filter(|_| sheet.can_base(n, base)).cloned() else {
                    continue;
                };
                // Those of a note's numbers say nothing of what they are based on in another program's file.
                let Some(own) = sheet.get_mut(n).filter(|s| self.ours || !s.is_marker()) else { continue };
                own.based_on = base;
                own.char_sets &= style::differing_chars(&own.chars, &under.chars) | !under.char_defines;
                continue;
            }
            if !sheet.get(n).is_some_and(|s| s.kind == StyleKind::Paragraph) {
                continue;
            }
            // RT2 styles: one that names none is based on Body Style too, which is based on none itself.
            let none = if self.ours || n == style::BODY { 0 } else { style::BODY };
            let base = self.number_of(entry.value("sbasedon"), false);
            let has_none = n == style::BODY || base == 0 || !sheet.can_base(n, base);
            let base = if has_none { none } else { base };
            let next = self.number_of(entry.value("snext"), false);
            if let Some(own) = sheet.get_mut(n) {
                own.based_on = base;
                own.next = if next == n { 0 } else { next };
            }
        }
        for n in style::BODY + 1..=u8::MAX {
            let Some(own) = sheet.get(n).filter(|s| s.kind == StyleKind::Paragraph) else { continue };
            let Some(base) = sheet.get(own.based_on) else { continue };
            let chars = style::differing_chars(&own.chars, &base.chars);
            let para = own.para.as_ref().zip(base.para.as_ref());
            let para = para.map_or(0, |(a, b)| style::differing_para(a, b));
            let own = sheet.get_mut(n).expect("just seen");
            (own.char_sets, own.para_sets) = (chars, para);
        }
    }

    /// The four empty lines a header or a footer has in a new document, in its style.
    pub(super) fn empty_band(&self, sheet: &StyleSheet, number: u8) -> Story {
        let mut story = Story::header_footer();
        let own = sheet.get(number);
        if let Some((chars, para)) = own.and_then(|s| Some((&s.chars, s.para.as_ref()?))) {
            for p in &mut story.paragraphs {
                p.format = para.clone();
                p.set_empty_format(chars);
                p.mark = p.mark.is_some().then(|| chars.clone());
            }
        }
        story
    }
}
