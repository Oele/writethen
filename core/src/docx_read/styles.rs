//! The style sheet of a .docx (ECMA-376 part 1, 17.7).

use std::collections::{HashMap, HashSet};

use super::tables::TableStyles;
use super::{Names, Words, lists::Lists, on, para_words};
use crate::docx::OWN_STYLES;
use crate::docx::xml::{Event, Node, Ns, Xml};
use crate::rtf_read::sheet::Entry;
use crate::rtf_read::{Chars, Para, apply, plain};
use crate::style;

/// Styles in a file.
const MOST: usize = 5000;

/// A list that a paragraph is an item of: its name, and the level.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Item {
    pub(super) list: Option<String>,
    pub(super) level: Option<usize>,
}

impl Item {
    pub(super) fn read(node: &Node) -> Item {
        let val = |name: &str| node.child(name).and_then(|n| n.val());
        Item { list: val("numId").map(str::to_owned), level: val("ilvl").and_then(|n| n.parse().ok()) }
    }
}

/// The styles by the names that the text has for them, each with the number the reader knows it by.
#[derive(Default)]
pub(super) struct Styles {
    paragraph: HashMap<String, i32>,
    character: HashMap<String, i32>,
    /// The style of a paragraph that names none.
    normal: i32,
    /// The lists that paragraph styles are items of.
    items: HashMap<i32, Item>,
    /// What the file says of all text.
    defaults: Words,
    pub(super) tables: TableStyles,
    known: HashMap<i32, (Chars, Para)>,
}

/// A style as the file has it.
struct Raw<'a> {
    id: String,
    character: bool,
    name: String,
    based_on: Option<String>,
    next: Option<String>,
    node: Node<'a>,
}

impl Styles {
    pub(super) fn read(text: &str, used: &HashSet<String>, lists: &Lists, names: &mut Names) -> Styles {
        let mut styles = Styles::default();
        let mut raw: Vec<Raw> = Vec::new();
        let mut normal = None;
        let mut xml = Xml::new(text);
        let mut para_defaults = Words::new();
        while let Some(event) = xml.next() {
            let Event::Start(e) = event else { continue };
            if e.is(Ns::W, "rPrDefault") {
                let node = xml.node(e);
                styles.defaults = node.child("rPr").map(|n| names.run_words(n)).unwrap_or_default();
            } else if e.is(Ns::W, "pPrDefault") {
                let node = xml.node(e);
                para_defaults = node.child("pPr").map(para_words).unwrap_or_default();
            } else if e.is(Ns::W, "style") {
                let node = xml.node(e);
                let character = match node.get("type") {
                    Some("character") => true,
                    None | Some("paragraph") => false,
                    Some("table") => {
                        if let Some(id) = node.get("styleId") {
                            styles.tables.add(id, &node, names);
                        }
                        continue;
                    }
                    // Those of lists.
                    _ => continue,
                };
                let Some(id) = node.get("styleId").map(str::to_owned).filter(|_| raw.len() < MOST) else {
                    continue;
                };
                let val = |name: &str| node.child(name).and_then(|n| n.val()).map(str::to_owned);
                if !character && node.get("default").is_some_and(|v| matches!(v, "1" | "true" | "on")) {
                    normal = Some(id.clone());
                }
                let name = val("name").unwrap_or_else(|| id.clone());
                let (based_on, next) = (val("basedOn"), val("next"));
                raw.push(Raw { id, character, name, based_on, next, node });
            }
        }
        // Without a word on it, text is in Times New Roman of 10 points.
        if !styles.defaults.iter().any(|(word, _)| *word == "f") {
            let font = names.font("Times New Roman");
            styles.defaults.insert(0, ("f", Some(font)));
        }
        styles.defaults.insert(0, ("fs", Some(20)));
        let font = styles.defaults.iter().rev().find(|(word, _)| *word == "f").and_then(|(_, n)| *n);
        names.r.default_font = font.unwrap_or(0);
        styles.defaults.extend(para_defaults);

        let normal =
            normal.or_else(|| raw.iter().find(|s| !s.character && s.name == "Normal").map(|s| s.id.clone()));
        let wanted = wanted(&raw, used, normal.as_deref());
        // Those that every document has go by their numbers, and the others come after them. Older documents
        // have styles of their own under some of these.
        let mut next = i32::from(style::TABLE) + 1;
        let in_order = raw.iter().filter(|s| wanted.contains(&(s.character, s.id.as_str())));
        for (s, at) in in_order.zip(1..) {
            let own = OWN_STYLES.iter().find(|own| own.id == s.id).map(|own| i32::from(own.number));
            let own = own.or((at <= i32::from(style::TABLE)).then_some(at)).filter(|_| names.r.ours);
            let n = own.unwrap_or(next);
            next += i32::from(own.is_none());
            let numbers = if s.character { &mut styles.character } else { &mut styles.paragraph };
            numbers.entry(s.id.clone()).or_insert(n);
        }
        if let Some(id) = &normal {
            styles.normal = styles.paragraph.get(id).copied().unwrap_or(0);
        }
        for s in raw.iter().filter(|s| wanted.contains(&(s.character, s.id.as_str()))) {
            let n = styles.number(&s.id, s.character).expect("just numbered");
            let own =
                OWN_STYLES.iter().find(|own| names.r.ours && own.id == s.id).map(|own| own.name.to_owned());
            let name = own.unwrap_or_else(|| shown_name(s, normal.as_deref()));
            let mut entry = Entry::new(name);
            entry.word(if s.character { "cs" } else { "s" }, Some(n));
            let base = s.based_on.as_ref().and_then(|id| styles.number(id, s.character)).filter(|&b| b != n);
            if let Some(base) = base {
                entry.word("sbasedon", Some(base));
            }
            if let Some(next) = s.next.as_ref().and_then(|id| styles.number(id, false)) {
                entry.word("snext", Some(next));
            }
            let looks = s.node.child("rPr").map(|n| names.run_words(n)).unwrap_or_default();
            if s.character {
                // Word leaves the paragraph's looks on beside its own. One that says of each whether it is on
                // is what WriteThen makes of an opaque one.
                let says =
                    |word: &str| looks.iter().any(|(w, _)| *w == word || word == "ul" && w.starts_with(word));
                let opaque =
                    ["b", "i", "strike", "outl", "shad", "expndtw", "ul"].iter().all(|word| says(word));
                if !opaque {
                    entry.word("additive", None);
                }
            } else if base.is_none() {
                styles.defaults.iter().for_each(|&(word, n)| entry.word(word, n));
            }
            let para = s.node.child("pPr").filter(|_| !s.character);
            if let Some(item) = para.and_then(|p| p.child("numPr")).map(Item::read) {
                // What the level of the list says of the paragraph comes before what the style does.
                let list = item.list.as_deref().unwrap_or_default();
                let level = lists.level_of_style(list, &s.id).or(item.level);
                let words = lists.level(list, level.unwrap_or(0)).map(|l| l.para.clone()).unwrap_or_default();
                words.iter().for_each(|&(word, n)| entry.word(word, n));
                styles.items.insert(n, Item { list: item.list, level });
            }
            let words = para.map(para_words).unwrap_or_default();
            words.iter().for_each(|&(word, n)| entry.word(word, n));
            looks.iter().for_each(|&(word, n)| entry.word(word, n));
            names.r.entries.push(entry);
        }
        if styles.normal == 0 {
            // A file without styles.
            let mut entry = Entry::new("Normal".to_owned());
            entry.word("s", Some(0));
            styles.defaults.iter().for_each(|&(word, n)| entry.word(word, n));
            names.r.entries.push(entry);
        }
        names.r.number_styles();
        styles
    }

    pub(super) fn number(&self, id: &str, character: bool) -> Option<i32> {
        if character { &self.character } else { &self.paragraph }.get(id).copied()
    }

    /// The number of a paragraph's style, and what text and ruler look like in it.
    pub(super) fn paragraph(&mut self, id: Option<&str>, names: &Names) -> (i32, Chars, Para) {
        let n = id.and_then(|id| self.number(id, false)).unwrap_or(self.normal);
        let (chars, para) = self.known.entry(n).or_insert_with(|| {
            let under = (plain(names.r.default_font), Para::default());
            let (chars, para) = names.r.styled(Some(n), false, under);
            (chars, Para { style: Some(n), ..para })
        });
        (n, *chars, para.clone())
    }

    /// Text and ruler in a table, whose style says `words` of them: that counts where the paragraph's style leaves
    /// them as the file has them everywhere (17.7.2).
    pub(super) fn in_table(
        &self,
        (mut chars, mut para): (Chars, Para),
        words: &Words,
        names: &Names,
    ) -> (Chars, Para) {
        fn take<T: PartialEq>(own: &mut T, all: T, table: T) {
            if *own == all {
                *own = table;
            }
        }
        if words.is_empty() {
            return (chars, para);
        }
        let (mut all, mut all_para) = (plain(names.r.default_font), Para::default());
        self.defaults.iter().for_each(|&(word, n)| _ = apply(word, n, &mut all, &mut all_para));
        let (mut own, mut own_para) = (all, all_para.clone());
        words.iter().for_each(|&(word, n)| _ = apply(word, n, &mut own, &mut own_para));
        take(&mut chars.font, all.font, own.font);
        take(&mut chars.size, all.size, own.size);
        take(&mut chars.bold, all.bold, own.bold);
        take(&mut chars.italic, all.italic, own.italic);
        take(&mut chars.outline, all.outline, own.outline);
        take(&mut chars.shadow, all.shadow, own.shadow);
        take(&mut chars.strike, all.strike, own.strike);
        take(&mut chars.underline, all.underline, own.underline);
        take(&mut chars.expand, all.expand, own.expand);
        take(&mut chars.color, all.color, own.color);
        take(&mut para.left, all_para.left, own_para.left);
        take(&mut para.first, all_para.first, own_para.first);
        take(&mut para.right, all_para.right, own_para.right);
        take(&mut para.alignment, all_para.alignment, own_para.alignment);
        if (para.spacing, para.multiple) == (all_para.spacing, all_para.multiple) {
            (para.spacing, para.multiple) = (own_para.spacing, own_para.multiple);
        }
        take(&mut para.room, all_para.room, own_para.room);
        (chars, para)
    }

    /// The list that a paragraph style, or one that it is based on, is an item of.
    pub(super) fn item(&self, n: i32, names: &Names) -> Option<&Item> {
        names.r.bases_of(n).into_iter().find_map(|n| self.items.get(&n))
    }

    /// Characters in a character style, on text that looks like `under` without it: bold in bold is not bold
    /// (17.7.3).
    pub(super) fn character(&self, id: &str, under: Chars, names: &Names) -> Chars {
        let Some(n) = self.number(id, true) else { return under };
        let of = |chars: Chars| names.r.styled(Some(n), true, (chars, Para::default())).0;
        let (own, over) = (of(plain(0)), of(under));
        // What all text is stays on.
        let all = {
            let mut chars = plain(0);
            self.defaults.iter().for_each(|(word, n)| _ = apply(word, *n, &mut chars, &mut Para::default()));
            chars
        };
        let one = |of: fn(&Chars) -> bool| of(&all) || of(&under) != of(&own);
        Chars {
            bold: one(|c| c.bold),
            italic: one(|c| c.italic),
            outline: one(|c| c.outline),
            shadow: one(|c| c.shadow),
            strike: one(|c| c.strike),
            hidden: one(|c| c.hidden),
            style: Some(n),
            ..over
        }
    }
}

/// The styles that a document gets: those its text has, those the user of Word sees in the list, and what they
/// are based on.
fn wanted<'a>(raw: &'a [Raw], used: &HashSet<String>, normal: Option<&str>) -> HashSet<(bool, &'a str)> {
    let has = |s: &Raw, name: &str| s.node.child(name).is_some_and(|n| on(n));
    let mut wanted: HashSet<(bool, &str)> = HashSet::new();
    let mut more: Vec<&Raw> = raw
        .iter()
        .filter(|s| {
            let own = s.node.get("customStyle").is_some_and(|v| matches!(v, "1" | "true" | "on"));
            // Half of a style for both paragraphs and characters.
            let half = s.character && s.node.child("link").is_some();
            let shown = (has(s, "qFormat") || own) && !has(s, "semiHidden") && !half;
            shown || used.contains(&s.id) || normal == Some(s.id.as_str())
        })
        .collect();
    let by_id: HashMap<(bool, &str), &Raw> = raw.iter().map(|s| ((s.character, s.id.as_str()), s)).collect();
    while let Some(s) = more.pop() {
        if !wanted.insert((s.character, s.id.as_str())) {
            continue;
        }
        let base = s.based_on.as_deref().map(|id| (s.character, id));
        let next = s.next.as_deref().map(|id| (false, id));
        more.extend(base.into_iter().chain(next).filter_map(|key| by_id.get(&key)));
    }
    wanted
}

/// The name as Word shows it: its own styles have small letters in the file, "heading 1".
fn shown_name(s: &Raw, normal: Option<&str>) -> String {
    let own = s.node.get("customStyle").is_some_and(|v| matches!(v, "1" | "true" | "on"));
    if !s.character && normal == Some(s.id.as_str()) {
        return "Normal".to_owned();
    }
    // A name that WriteThen had for one of them.
    let alias = s.node.child("aliases").and_then(|n| n.val()).filter(|a| !a.contains(','));
    if let Some(alias) = alias {
        return alias.to_owned();
    }
    let mut letters = s.name.chars();
    match letters.next() {
        Some(first) if !own => first.to_uppercase().chain(letters).collect(),
        _ => s.name.clone(),
    }
}
