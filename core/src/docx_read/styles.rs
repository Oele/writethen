//! The style sheet of a .docx (ECMA-376 part 1, 17.7).

use std::collections::{HashMap, HashSet};
use std::fmt::Write;
use std::sync::Arc;

use super::tables::TableStyles;
use super::{Names, Words, lists::Lists, on, para_words};
use crate::docx::xml::{Event, Node, Ns, Xml};
use crate::docx::{OWN_STYLES, number};
use crate::format::CharFormat;
use crate::of_word::{InFile, Unseen};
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
    pub(super) paragraph: HashMap<String, i32>,
    character: HashMap<String, i32>,
    /// The style of a paragraph that names none.
    pub(super) normal: i32,
    /// The lists that paragraph styles are items of.
    pub(super) items: HashMap<i32, Item>,
    /// What the file says of all text.
    defaults: Words,
    pub(super) tables: TableStyles,
    /// Whether no line of a paragraph stands alone on a page, as Word does it unless it is told not to.
    pub(super) widow_control: bool,
    /// What each says that shows nowhere here.
    pub(super) unseen: HashMap<i32, Arc<Unseen>>,
    /// What the file calls each.
    pub(super) names: HashMap<(bool, i32), Arc<InFile>>,
    /// WriteThen wrote it, though Word may have saved it since: the numbers of its notes are as WriteNow has them.
    pub(super) once_ours: bool,
    /// What the file shows other programs of the tab stops of a style, where WriteThen's own file has them in words of
    /// its own too: paragraphs are written beside those.
    shown_tabs: Option<HashMap<i32, Words>>,
    known: HashMap<i32, (Chars, Para)>,
}

/// The style that only a file of WriteThen has.
const OF_NUMBERS: &str = "Footnote Number Style";

/// The number of a note as WriteNow has it, by the number of its style.
pub(super) fn number_words(style: u8) -> Words {
    let CharFormat { size, vertical, .. } = number(style);
    vec![("fs", Some(2 * i32::from(size))), ("up", Some(2 * i32::from(vertical.shift())))]
}

/// Whether what has a `w:pPr` says that no line of a paragraph stands alone on a page.
fn keeps_lines(node: &Node) -> Option<bool> {
    Some(on(node.child("pPr")?.child("widowControl")?))
}

fn is_tab((word, _): &(&str, Option<i32>)) -> bool {
    word.starts_with("tx") || word.starts_with("tq")
}

/// The tab stops of a style, and those that WriteThen showed other programs, where these are not the same.
fn own_tabs_of(style: &Node) -> Option<[Words; 2]> {
    let (own, shown) = style.get_in(Ns::Own, "tabs")?.split_once('|').unwrap_or_default();
    Some([own, shown].map(own_tabs))
}

/// Tab stops in the words of `docx/styles.rs`: "clear 720 right 5000".
fn own_tabs(says: &str) -> Words {
    let mut words = Words::new();
    let mut says = says.split(' ');
    while let (Some(kind), Some(at)) = (says.next(), says.next().and_then(|at| at.parse().ok())) {
        words.push(("txclear", Some(at)));
        let kind = match kind {
            "clear" => continue,
            "center" => Some("tqc"),
            "right" => Some("tqr"),
            "decimal" => Some("tqdec"),
            _ => None,
        };
        words.extend(kind.map(|kind| (kind, None)));
        words.push(("tx", Some(at)));
    }
    words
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

/// The list of a style that says only on which level of it it is: that of the style it is based on.
fn list_under(raw: &[Raw], style: &Raw) -> Option<String> {
    let base = |s: &Raw| raw.iter().find(|b| !b.character && Some(&b.id) == s.based_on.as_ref());
    // Styles that go round in a circle have none.
    let under = std::iter::successors(base(style), |s| base(s)).take(raw.len());
    let mut items = under.filter_map(|s| Some(Item::read(s.node.child("pPr")?.child("numPr")?)));
    items.find_map(|item| item.list)
}

impl Styles {
    /// Whether text that says this and no more is the number of a note as WriteNow has it. Word leaves out that it
    /// stands on the line beside.
    pub(super) fn is_number(&self, says: &[(&str, Option<i32>)], ours: bool) -> bool {
        match says {
            [("up", Some(0)), ("super", None)] => self.once_ours,
            [("super", None)] => self.once_ours && !ours,
            _ => false,
        }
    }

    pub(super) fn read(text: &str, used: &HashSet<String>, lists: &Lists, names: &mut Names) -> Styles {
        let mut styles = Styles::default();
        let mut raw: Vec<Raw> = Vec::new();
        let mut normal = None;
        let mut xml = Xml::new(text);
        let mut para_defaults = Words::new();
        let mut widow_control = None;
        while let Some(event) = xml.next() {
            let Event::Start(e) = event else { continue };
            if e.is(Ns::W, "rPrDefault") {
                let node = xml.node(e);
                styles.defaults = node.child("rPr").map(|n| names.run_words(n)).unwrap_or_default();
            } else if e.is(Ns::W, "pPrDefault") {
                let node = xml.node(e);
                para_defaults = node.child("pPr").map(para_words).unwrap_or_default();
                widow_control = keeps_lines(&node);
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
        let wanted = wanted(&raw, used, normal.as_deref(), names.r.ours);
        // Those that every document has go by their numbers, and the others come after them. Older documents
        // have styles of their own under some of these.
        let mut next = i32::from(style::TABLE) + 1;
        let is_wanted = |s: &Raw| wanted.contains(&(s.character, s.id.as_str()));
        for (s, at) in raw.iter().zip(1..).filter(|(s, _)| is_wanted(s)) {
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
        styles.widow_control = widow_control.unwrap_or(true);
        // Word keeps WriteThen's own words. If somebody has changed the tab stops of a style there, Word's count.
        let mut own =
            raw.iter().filter_map(|s| Some((s.node.child("pPr"), own_tabs_of(&s.node)?))).peekable();
        let has_own = own.peek().is_some();
        let as_written = own.all(|(para, [_, shown])| {
            let mut now = para.map(para_words).unwrap_or_default();
            now.retain(is_tab);
            now == shown
        });
        styles.shown_tabs = (has_own && as_written).then(HashMap::new);
        styles.once_ours = names.r.ours || raw.iter().any(|s| s.character && s.name == OF_NUMBERS);
        for s in raw.iter().filter(|s| is_wanted(s)) {
            let n = styles.number(&s.id, s.character).expect("just numbered");
            let own = OWN_STYLES.iter().find(|own| names.r.ours && own.id == s.id);
            let name = own.map_or_else(
                || shown_name(s, normal.as_deref(), styles.once_ours),
                |own| own.name.to_owned(),
            );
            let in_file = InFile {
                id: s.id.clone(),
                name: s.name.clone(),
                alias: alias(s, styles.once_ours) == Some(&name),
                custom: is_custom(s),
                listed: listed(s),
            };
            styles.names.insert((s.character, n), Arc::new(in_file));
            let mut entry = Entry::new(name);
            entry.word(if s.character { "cs" } else { "s" }, Some(n));
            let base = s.based_on.as_ref().and_then(|id| styles.number(id, s.character)).filter(|&b| b != n);
            if let Some(base) = base {
                entry.word("sbasedon", Some(base));
            }
            if let Some(next) = s.next.as_ref().and_then(|id| styles.number(id, false)) {
                entry.word("snext", Some(next));
            }
            let mut looks = s.node.child("rPr").map(|n| names.run_words(n)).unwrap_or_default();
            let number = OWN_STYLES.iter().find(|own| own.word_name == s.name).filter(|_| s.character);
            if let Some(number) = number.filter(|_| styles.is_number(&looks, names.r.ours)) {
                looks = number_words(number.number);
            }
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
                let list = item.list.or_else(|| list_under(&raw, s));
                let of = list.as_deref().unwrap_or_default();
                let level = lists.level_of_style(of, &s.id).or(item.level);
                let words = lists.level(of, level.unwrap_or(0)).map(|l| l.para.clone()).unwrap_or_default();
                words.iter().for_each(|&(word, n)| entry.word(word, n));
                styles.items.insert(n, Item { list, level });
            }
            styles.unseen.extend(para.and_then(super::unseen).map(|unseen| (n, Arc::new(unseen))));
            let mut words = para.map(para_words).unwrap_or_default();
            if let Some(shown) = &mut styles.shown_tabs {
                shown.insert(n, words.iter().copied().filter(is_tab).collect());
                if let Some([own, _]) = own_tabs_of(&s.node) {
                    words.retain(|word| !is_tab(word));
                    words.extend(own);
                }
            }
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
            let (chars, mut para) = names.r.styled(Some(n), false, under);
            if let Some(shown) = &self.shown_tabs {
                let mut seen = Para::default();
                for words in names.r.bases_of(n).iter().rev().filter_map(|n| shown.get(n)) {
                    words.iter().for_each(|&(word, n)| _ = apply(word, n, &mut plain(0), &mut seen));
                }
                para.tabs = seen.tabs;
            }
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
        take(&mut chars.kerning.from, all.kerning.from, own.kerning.from);
        take(&mut chars.kerning.ligatures, all.kerning.ligatures, own.kerning.ligatures);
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
/// are based on. Where these are more than a document can have, it has none that only stands in the list.
/// A file of WriteThen's own has those that every document has, also where Word does not list them.
fn wanted<'a>(
    raw: &'a [Raw],
    used: &HashSet<String>,
    normal: Option<&str>,
    ours: bool,
) -> HashSet<(bool, &'a str)> {
    let has = |s: &Raw, name: &str| s.node.child(name).is_some_and(|n| on(n));
    let is_shown = |s: &Raw| {
        // Half of a style for both paragraphs and characters.
        let half = s.character && s.node.child("link").is_some();
        (has(s, "qFormat") || is_custom(s)) && !has(s, "semiHidden") && !half
    };
    let is_own = |s: &Raw| ours && OWN_STYLES.iter().any(|own| own.id == s.id);
    let is_used = |s: &Raw| used.contains(&s.id) || normal == Some(s.id.as_str()) || is_own(s);
    let all = with_bases(raw, |s| is_shown(s) || is_used(s));
    // They are numbered in a byte, and each document has some of its own.
    if all.len() + OWN_STYLES.len() < usize::from(u8::MAX) { all } else { with_bases(raw, is_used) }
}

/// The styles that `are_wanted`, with those that these are based on or are followed by.
fn with_bases<'a>(raw: &'a [Raw], are_wanted: impl Fn(&Raw) -> bool) -> HashSet<(bool, &'a str)> {
    let mut wanted: HashSet<(bool, &str)> = HashSet::new();
    let mut more: Vec<&Raw> = raw.iter().filter(|s| are_wanted(s)).collect();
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

/// Whether somebody made it, and it is none of Word's own.
fn is_custom(s: &Raw) -> bool {
    s.node.get("customStyle").is_some_and(|v| matches!(v, "1" | "true" | "on"))
}

/// The name that WriteThen had for one of Word's own.
fn alias<'a>(s: &'a Raw, once_ours: bool) -> Option<&'a str> {
    s.node.child("aliases").and_then(|n| n.val()).filter(|a| once_ours && !a.contains(','))
}

/// What says whether and where Word shows a style in its lists, in the order of the standard.
fn listed(s: &Raw) -> String {
    let mut out = String::new();
    for name in ["autoRedefine", "hidden", "uiPriority", "semiHidden", "unhideWhenUsed", "qFormat", "locked"]
    {
        let Some(n) = s.node.child(name).filter(|n| n.ns == Ns::W) else { continue };
        match n.val() {
            None => write!(out, "<w:{name}/>").unwrap(),
            Some(val) if val.len() < 10 && val.bytes().all(|b| b.is_ascii_alphanumeric()) => {
                write!(out, "<w:{name} w:val=\"{val}\"/>").unwrap();
            }
            Some(_) => {}
        }
    }
    out
}

/// The name as Word shows it: its own styles have small letters in the file, "heading 1".
fn shown_name(s: &Raw, normal: Option<&str>, once_ours: bool) -> String {
    if !s.character && normal == Some(s.id.as_str()) {
        return "Normal".to_owned();
    }
    if let Some(alias) = alias(s, once_ours) {
        return alias.to_owned();
    }
    let mut letters = s.name.chars();
    match letters.next() {
        Some(first) if !is_custom(s) => first.to_uppercase().chain(letters).collect(),
        _ => s.name.clone(),
    }
}
