//! The numbers and bullets of a document that came from Word (`of_word.rs`). In the text each is typed. In the file it
//! is an item of its list again, but only where Word shows then what stands here; else it goes out as the text it is.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write;
use std::sync::Arc;

use super::styles::Styles;
use super::{HEAD, SPACES};
use crate::document::{Document, Paragraph, special};
use crate::docx_read::lists::{Level, Lists, Words};
use crate::format::{CharFormat, Exact, Underline, VerticalPosition};
use crate::of_word::Label;

/// A paragraph that is an item of a list.
pub(super) struct Item {
    /// Where its number ends in the text.
    pub(super) end: usize,
    /// The format of its mark, which the number has too as far as its list says nothing of it.
    pub(super) mark: Option<CharFormat>,
    list: String,
    level: usize,
}

#[derive(Default)]
pub(super) struct Numbers {
    /// None if the document has none.
    lists: Option<Lists>,
    /// The styles that are items of a list, by their numbers, with their names in the file that was read.
    styles: HashMap<u8, (String, usize)>,
    ids: HashMap<String, u8>,
    /// The lists that are in the file, each by its place, counted from 1.
    used: Vec<String>,
}

impl Numbers {
    pub(super) fn new(doc: &Document) -> Numbers {
        let Some(word) = &doc.word else { return Numbers::default() };
        let is_there = |n: u8, name: &str| doc.styles.get(n).is_some_and(|style| style.name == name);
        let items = word.items.iter().filter(|(n, name, item)| is_there(*n, name) && word.lists.has(&item.0));
        let styles: HashMap<_, _> = items.map(|(n, _, item)| (*n, item.clone())).collect();
        let ids = word.style_ids.iter().filter(|(n, _)| styles.contains_key(n));
        let ids = ids.map(|(n, id)| (id.clone(), *n)).collect();
        let mut used: Vec<String> = styles.values().map(|(list, _)| list.clone()).collect();
        used.sort_unstable();
        used.dedup();
        Numbers { lists: Some(word.lists.clone()), styles, ids, used }
    }

    /// The item that a paragraph is, if Word can be told so.
    pub(super) fn item(&mut self, p: &Paragraph) -> Option<Item> {
        let lists = self.lists.as_mut()?;
        // What brings in a header stands before all else and is no text.
        let only_marks = |text: &str| text.chars().all(|c| matches!(c, special::HEADER | special::FOOTER));
        let (mut offset, mut from) = (0, 0);
        let mut found: Option<&Label> = None;
        let mut mark = None;
        for run in p.runs() {
            let text = &p.text()[offset..offset + run.len];
            let label = run.of_word.as_ref().and_then(|of| of.label.as_ref());
            match (label, found) {
                (None, None) if only_marks(text) => from = offset + run.len,
                (Some(label), None) if label.file == lists.id => found = Some(label),
                (Some(label), Some(first)) if label.is_with(first) => {}
                _ => break,
            }
            if let Some(label) = label {
                let words = &lists.level(&label.list, label.level)?.chars;
                let looks = fit(p.mark.as_ref(), &run.format, &label.look, words)?;
                // It has one look in Word.
                if mark.as_ref().is_some_and(|mark| *mark != looks) {
                    return None;
                }
                mark = Some(looks);
            }
            offset += run.len;
        }
        let label = found.filter(|label| p.text()[from..offset] == label.text)?;
        let is_shown = |lists: &mut Lists, list: &str| lists.shows(list, label.level, &label.said);
        let mut list = label.list.clone();
        if !is_shown(lists, &list) {
            // The one before it is gone, or it was put elsewhere: the list goes on from here with its number.
            list = lists.restart(&list, label.level, label.count)?;
            if !is_shown(lists, &list) {
                lists.forget(&list);
                return None;
            }
        }
        if !self.used.contains(&list) {
            self.used.push(list.clone());
        }
        Some(Item { end: offset, mark, list, level: label.level })
    }

    fn id(&self, list: &str) -> usize {
        self.used.iter().position(|used| used == list).map_or(0, |at| at + 1)
    }

    /// The list that paragraphs of a style are items of by themselves.
    fn of_style(&self, n: u8, styles: &Styles) -> Option<&(String, usize)> {
        styles.chain(n).iter().find_map(|n| self.styles.get(n))
    }

    /// Whether the level of a list belongs to the style by which a paragraph of this one is an item. If not, programs
    /// do not agree on which level it is on, unless the paragraph says so.
    fn is_linked(&self, item: &Item, n: u8, styles: &Styles) -> bool {
        let level = self.lists.as_ref().and_then(|lists| lists.level(&item.list, item.level));
        let of = level.and_then(|level| self.ids.get(level.style.as_ref()?));
        of.is_some() && of == styles.chain(n).iter().find(|n| self.styles.contains_key(n))
    }

    /// What a paragraph of a style says of the list that it is in, or not.
    pub(super) fn words(&self, item: Option<&Item>, n: u8, styles: &Styles) -> String {
        let of_style = self.of_style(n, styles);
        match item {
            Some(item)
                if of_style.is_some_and(|of| (&of.0, of.1) == (&item.list, item.level))
                    && self.is_linked(item, n, styles) =>
            {
                String::new()
            }
            Some(item) => words(item.level, self.id(&item.list)),
            None if of_style.is_some() => words(0, 0),
            None => String::new(),
        }
    }

    /// The same of a style itself.
    pub(super) fn words_of_style(&self, n: u8) -> String {
        self.styles.get(&n).map(|(list, level)| words(*level, self.id(list))).unwrap_or_default()
    }

    /// Whether the indents of a paragraph have to be said in full, because the list has some of its own.
    pub(super) fn has_indents(&self, item: Option<&Item>, n: u8, styles: &Styles) -> bool {
        item.is_some() || self.of_style(n, styles).is_some()
    }

    /// The part with the lists, if there are any.
    pub(super) fn part(&self, styles: &Styles) -> Option<String> {
        let lists = self.lists.as_ref().filter(|_| !self.used.is_empty())?;
        let used: Vec<_> = self.used.iter().filter_map(|list| lists.list(list)).collect();
        let mut looks: BTreeMap<&str, usize> = BTreeMap::new();
        for (name, ..) in &used {
            let next = looks.len();
            looks.entry(name).or_insert(next);
        }
        let mut in_order: Vec<_> = looks.iter().collect();
        in_order.sort_unstable_by_key(|(_, id)| **id);
        let mut out = format!(
            "{HEAD}<w:numbering {SPACES} xmlns:mc=\"http://schemas.openxmlformats.org/markup-compatibility/2006\" \
             xmlns:w14=\"http://schemas.microsoft.com/office/word/2010/wordml\" mc:Ignorable=\"w14\">"
        );
        for (name, id) in in_order {
            let (kind, levels) = lists.looks(name);
            write!(out, "<w:abstractNum w:abstractNumId=\"{id}\"><w:multiLevelType w:val=\"").unwrap();
            super::escape(kind, &mut out);
            out.push_str("\"/>");
            for (at, level) in levels.into_iter().enumerate() {
                self.level(level, at, styles, &mut out);
            }
            out.push_str("</w:abstractNum>");
        }
        for (i, (name, starts, levels)) in used.iter().enumerate() {
            write!(out, "<w:num w:numId=\"{}\"><w:abstractNumId w:val=\"{}\"/>", i + 1, looks[name]).unwrap();
            for (at, (start, level)) in starts.iter().zip(levels).enumerate() {
                if start.is_none() && level.is_none() {
                    continue;
                }
                write!(out, "<w:lvlOverride w:ilvl=\"{at}\">").unwrap();
                if let Some(start) = start {
                    write!(out, "<w:startOverride w:val=\"{start}\"/>").unwrap();
                }
                self.level(*level, at, styles, &mut out);
                out.push_str("</w:lvlOverride>");
            }
            out.push_str("</w:num>");
        }
        out.push_str("</w:numbering>");
        Some(out)
    }

    fn level(&self, level: Option<&Arc<Level>>, at: usize, styles: &Styles, out: &mut String) {
        let Some(level) = level else { return };
        write!(out, "<w:lvl w:ilvl=\"{at}\">{}", level.xml[0]).unwrap();
        if let Some(n) = level.style.as_ref().and_then(|id| self.ids.get(id)) {
            write!(out, "<w:pStyle w:val=\"{}\"/>", styles.id(*n)).unwrap();
        }
        write!(out, "{}</w:lvl>", level.xml[1]).unwrap();
    }
}

fn words(level: usize, id: usize) -> String {
    format!("<w:numPr><w:ilvl w:val=\"{level}\"/><w:numId w:val=\"{id}\"/></w:numPr>")
}

/// The format of a paragraph's mark with which the number before it looks as it does here: `now`, where it had this
/// `look`, and its list says `words` of it. None if there is no such format.
fn fit(mark: Option<&CharFormat>, now: &CharFormat, look: &CharFormat, words: &Words) -> Option<CharFormat> {
    let says = |of: &[&str]| words.iter().any(|(word, _)| of.contains(word));
    let mark = mark.unwrap_or(now);
    macro_rules! of {
        ($words:expr, $($field:ident).+) => {
            if says($words) {
                if now.$($field).+ != look.$($field).+ {
                    return None;
                }
                mark.$($field).+.clone()
            } else {
                now.$($field).+.clone()
            }
        };
    }
    let raised = &["up", "super", "sub", "nosupersub"];
    // A mark is only raised in the file if the text before it is.
    if now.vertical != look.vertical && now.vertical != VerticalPosition::Normal {
        return None;
    }
    // Word's number is not underlined here, whatever its paragraph's mark is, nor has it a style.
    let underline = if now.underline == look.underline { mark.underline } else { now.underline };
    let is_underlined = words.iter().any(|(word, _)| word.starts_with("ul"));
    if is_underlined && now.underline != look.underline && now.underline != Underline::None {
        return None;
    }
    Some(CharFormat {
        font: of!(&["f"], font),
        size: of!(&["fs"], size),
        bold: of!(&["b"], bold),
        italic: of!(&["i"], italic),
        underline,
        outline: of!(&["outl"], outline),
        shadow: of!(&["shad"], shadow),
        condense: of!(&["expndtw"], condense),
        extend: of!(&["expndtw"], extend),
        strike: of!(&["strike"], strike),
        color: of!(&["cf"], color),
        vertical: of!(raised, vertical),
        style: if now.style == look.style { mark.style } else { now.style },
        exact: Exact {
            half_points: of!(&["fs"], exact.half_points),
            spacing: of!(&["expndtw"], exact.spacing),
            language: None,
            kerning: of!(&["kerning", "ligatures"], exact.kerning),
            line: if now.underline == look.underline { mark.exact.line } else { now.exact.line },
            east_asian: of!(&["eastasian"], exact.east_asian),
            east_asian_signs: of!(&["eastasiansigns"], exact.east_asian_signs),
        },
    })
}
