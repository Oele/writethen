//! Numbered lists and bullets. A document of WriteNow has none, so what Word shows before the items comes as
//! text (ECMA-376 part 1, 17.9).

use std::collections::{HashMap, HashSet};
use std::fmt::Write;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

use super::Names;
pub(crate) use super::Words;
use crate::docx::xml::{Element, Event, Node, Ns, Xml, escape};
use crate::{code_page, mac_roman};

/// Lists have nine levels.
const LEVELS: usize = 9;
/// What is kept of what a level puts round its number, in characters.
const LONGEST: usize = 200;
/// Letters go on with two and more of the same: aa, bb, …
const MOST_LETTERS: u32 = 40;
/// How many lists a file can have.
const MOST: usize = 20_000;

/// One level of a list.
#[derive(Clone, Debug, Default)]
pub(crate) struct Level {
    start: i32,
    format: String,
    text: String,
    /// What stands between the number and the text: a tab if nothing is said.
    after: &'static str,
    /// Below which level, counted from 1, its numbers begin again; 0 for none, and each if nothing is said.
    restart: Option<usize>,
    /// All numbers are Arabic ones.
    legal: bool,
    /// The level belongs to the paragraph style with this name.
    pub(crate) style: Option<String>,
    /// What goes back into a file: what is before the name of that style and what is behind it.
    pub(crate) xml: [String; 2],
    /// What it says of its paragraphs and of the number.
    pub(super) para: Words,
    pub(crate) chars: Words,
}

#[derive(Clone, Debug, Default)]
struct Abstract {
    /// What Word calls it by its levels: one, nine that go together, or nine.
    kind: Option<String>,
    levels: [Option<Arc<Level>>; LEVELS],
    /// It is what a style of lists looks like, or it looks like that style.
    is_style: Option<String>,
    as_style: Option<String>,
}

#[derive(Clone, Debug, Default)]
struct List {
    looks: String,
    starts: [Option<i32>; LEVELS],
    levels: [Option<Arc<Level>>; LEVELS],
}

/// The lists of a file and how far each has come.
#[derive(Clone, Debug, Default)]
pub(crate) struct Lists {
    /// Which file's they are, by what that says of them.
    pub(crate) id: u64,
    looks: HashMap<String, Abstract>,
    lists: HashMap<String, List>,
    counts: HashMap<String, [Option<i32>; LEVELS]>,
    begun: HashSet<(String, usize)>,
}

/// What stands before an item.
#[derive(Debug, PartialEq)]
pub(crate) struct Label {
    pub(crate) text: String,
    pub(crate) after: &'static str,
    pub(super) chars: Words,
    pub(crate) list: String,
    pub(crate) level: usize,
    /// How far the list has come.
    pub(crate) count: i32,
}

impl Lists {
    pub(super) fn read(text: &str, names: &mut Names) -> Lists {
        let mut hasher = DefaultHasher::new();
        text.hash(&mut hasher);
        let mut lists = Lists { id: hasher.finish(), ..Lists::default() };
        let mut xml = Xml::new(text);
        while let Some(event) = xml.next() {
            let Event::Start(e) = event else { continue };
            if e.is(Ns::W, "abstractNum") {
                let node = xml.node(e);
                if let Some(id) = node.get("abstractNumId").filter(|_| lists.looks.len() < MOST) {
                    let looks = Abstract {
                        kind: node.child("multiLevelType").and_then(|n| n.val()).map(str::to_owned),
                        levels: levels(&node, names),
                        is_style: node.child("styleLink").and_then(|n| n.val()).map(str::to_owned),
                        as_style: node.child("numStyleLink").and_then(|n| n.val()).map(str::to_owned),
                    };
                    lists.looks.insert(id.to_owned(), looks);
                }
            } else if e.is(Ns::W, "num") {
                let node = xml.node(e);
                if let Some(id) = node.get("numId").filter(|_| lists.lists.len() < MOST) {
                    let looks = node.child("abstractNumId").and_then(|n| n.val()).unwrap_or("0").to_owned();
                    let mut list = List { looks, ..List::default() };
                    for over in node.children.iter().filter(|n| n.is(Ns::W, "lvlOverride")) {
                        let Some(at) = level_of(over) else { continue };
                        list.starts[at] = over.child("startOverride").and_then(|n| n.val()?.parse().ok());
                        list.levels[at] = over.child("lvl").map(|n| Arc::new(level(n, names)));
                    }
                    lists.lists.insert(id.to_owned(), list);
                }
            }
        }
        lists.follow_styles();
        lists
    }

    /// Gives the lists that look like a style of lists what that says.
    fn follow_styles(&mut self) {
        let of_style: HashMap<String, String> =
            self.looks.iter().filter_map(|(id, l)| Some((l.is_style.clone()?, id.clone()))).collect();
        for list in self.lists.values_mut() {
            let style = self.looks.get(&list.looks).and_then(|l| l.as_style.as_ref());
            if let Some(id) = style.and_then(|s| of_style.get(s)) {
                list.looks.clone_from(id);
            }
        }
    }

    /// A level of a list as the file has it.
    pub(crate) fn level(&self, list: &str, at: usize) -> Option<&Arc<Level>> {
        let list = self.lists.get(list)?;
        let own = list.levels.get(at)?.as_ref();
        own.or_else(|| self.looks.get(&list.looks)?.levels.get(at)?.as_ref())
    }

    /// The level of a list that belongs to a paragraph style.
    pub(super) fn level_of_style(&self, list: &str, style: &str) -> Option<usize> {
        (0..LEVELS).find(|&at| self.level(list, at).is_some_and(|l| l.style.as_deref() == Some(style)))
    }

    pub(crate) fn has(&self, list: &str) -> bool {
        self.lists.contains_key(list)
    }

    /// Counts an item if `said` is what stands before it then.
    pub(crate) fn shows(&mut self, list: &str, at: usize, said: &str) -> bool {
        let Some(of) = self.lists.get(list) else { return false };
        let looks = of.looks.clone();
        let counts = self.counts.get(&looks).copied();
        let is_first = !self.begun.contains(&(list.to_owned(), at));
        let Some(label) = self.next(list, at) else { return false };
        let is_it = said.strip_suffix(label.after) == Some(&label.text);
        if !is_it {
            match counts {
                Some(counts) => self.counts.insert(looks, counts),
                None => self.counts.remove(&looks),
            };
            if is_first {
                self.begun.remove(&(list.to_owned(), at));
            }
        }
        is_it
    }

    pub(crate) fn forget(&mut self, list: &str) {
        self.lists.remove(list);
    }

    /// The one that a list has its looks from, and what it has of its own: the levels that start at another number,
    /// and those that look otherwise.
    pub(crate) fn list(&self, list: &str) -> Option<(&str, [Option<i32>; LEVELS], LevelsOf<'_>)> {
        let list = self.lists.get(list)?;
        Some((&list.looks, list.starts, list.levels.each_ref().map(Option::as_ref)))
    }

    /// What Word calls lists with these looks, and their levels.
    pub(crate) fn looks(&self, looks: &str) -> (&str, LevelsOf<'_>) {
        let Some(looks) = self.looks.get(looks) else { return ("hybridMultilevel", [None; LEVELS]) };
        let kind = looks.kind.as_deref().unwrap_or("hybridMultilevel");
        (kind, looks.levels.each_ref().map(Option::as_ref))
    }

    /// A list that goes on as another one does, but from `count` on this level: its name.
    pub(crate) fn restart(&mut self, list: &str, at: usize, count: i32) -> Option<String> {
        let mut new = self.lists.get(list)?.clone();
        new.starts = [None; LEVELS];
        new.starts[at] = Some(count);
        let name = (1..).map(|n| format!("{list}+{n}")).find(|name| !self.lists.contains_key(name))?;
        self.lists.insert(name.clone(), new);
        Some(name)
    }

    /// Counts an item and gives what stands before it.
    pub(crate) fn next(&mut self, id: &str, at: usize) -> Option<Label> {
        let level = self.level(id, at)?.clone();
        let list = &self.lists[id];
        let started = list.starts[at].filter(|_| !self.begun.contains(&(id.to_owned(), at)));
        let looks = list.looks.clone();
        let restarts: Vec<bool> = (0..LEVELS)
            .map(|k| k > at && self.level(id, k).is_none_or(|l| l.restart.is_none_or(|r| at < r)))
            .collect();
        self.begun.insert((id.to_owned(), at));
        let counts = self.counts.entry(looks).or_default();
        counts[at] = Some(match (started, counts[at]) {
            (Some(start), _) => start,
            (None, None) => level.start,
            (None, Some(n)) => n.saturating_add(1),
        });
        for (count, _) in counts.iter_mut().zip(restarts).filter(|(_, restarts)| *restarts) {
            *count = None;
        }
        let counts = *counts;
        let mut text = String::new();
        let mut rest = level.text.as_str();
        while let Some((before, after)) = rest.split_once('%') {
            text.push_str(before);
            let k = after.chars().next().and_then(|c| c.to_digit(10)).map(|n| n as usize);
            let Some(k) = k.filter(|k| (1..=LEVELS).contains(k)) else {
                text.push('%');
                rest = after;
                continue;
            };
            rest = &after[1..];
            if k > at + 1 {
                continue;
            }
            let of = self.level(id, k - 1);
            let count = counts[k - 1].or(of.map(|l| l.start)).unwrap_or(1);
            let format = of.map_or("decimal", |l| if level.legal { "decimal" } else { &l.format });
            text.push_str(&number(count, format));
        }
        text.push_str(rest);
        let count = counts[at].unwrap_or(level.start);
        let chars = level.chars.clone();
        Some(Label { text, after: level.after, chars, list: id.to_owned(), level: at, count })
    }
}

/// The levels of a list that say something, each at its place.
type LevelsOf<'a> = [Option<&'a Arc<Level>>; LEVELS];

fn level_of(node: &Node) -> Option<usize> {
    node.get("ilvl")?.parse().ok().filter(|&at| at < LEVELS)
}

fn levels(node: &Node, names: &mut Names) -> [Option<Arc<Level>>; LEVELS] {
    let mut levels = [const { None }; LEVELS];
    for node in node.children.iter().filter(|n| n.is(Ns::W, "lvl")) {
        if let Some(at) = level_of(node) {
            levels[at] = Some(Arc::new(level(node, names)));
        }
    }
    levels
}

/// The numbers of a level in a form that Word 2010 brought, "001, 002, 003, ...": it stands beside one for older
/// programs.
fn format_of_2010<'a>(level: &'a Node) -> Option<&'a str> {
    let both = level.child_in(Ns::Mc, "AlternateContent")?;
    both.child("Choice")?.child_in(Ns::W, "numFmt")?.get("format")
}

fn level(node: &Node, names: &mut Names) -> Level {
    let val = |name: &str| node.child(name).and_then(|n| n.val());
    let zeros = format_of_2010(node).map(|f| f.bytes().take_while(|b| *b == b'0').count());
    let format = match (val("numFmt"), zeros) {
        (None, Some(zeros @ 1..=9)) => format!("zeros{zeros}"),
        (Some("ordinal"), _) => format!("ordinal {}", names.language),
        // Words are those of the text's language, of which this has one.
        (Some("cardinalText" | "ordinalText"), _) if !matches!(names.language.as_str(), "en" | "") => {
            "decimal".to_owned()
        }
        (format, _) => format.unwrap_or("decimal").to_owned(),
    };
    let font = node.child("rPr").and_then(|n| n.child("rFonts"));
    let font = font.and_then(|n| n.get("ascii").or_else(|| n.get("hAnsi"))).unwrap_or_default();
    let mut text: String = val("lvlText").unwrap_or_default().chars().take(LONGEST).collect();
    if format == "bullet" {
        // A bullet that is a picture has a sign beside it, for programs without pictures.
        text = text.chars().map(|c| bullet(c, font)).collect();
    }
    Level {
        xml: xml(node, names),
        start: val("start").and_then(|n| n.parse().ok()).unwrap_or(0),
        text: if format == "none" { String::new() } else { text },
        after: match val("suff") {
            Some("space") => " ",
            Some("nothing") => "",
            _ => "\t",
        },
        restart: val("lvlRestart").and_then(|n| n.parse().ok()),
        legal: node.child("isLgl").is_some_and(|n| super::on(n)),
        style: val("pStyle").map(str::to_owned),
        para: node.child("pPr").map(|n| super::para_words(n)).unwrap_or_default(),
        // The number is in the font of its text: a sign is what it shows, whatever the font.
        chars: node
            .child("rPr")
            .map(|n| names.run_words(n))
            .unwrap_or_default()
            .into_iter()
            .filter(|(word, _)| format != "bullet" || *word != "f")
            .collect(),
        format,
    }
}

/// A level as it goes back into a file, up to the name of its style and from there on: what shows of it, and
/// nothing that points at another part. Its paragraphs have their tab stops themselves.
fn xml(node: &Node, names: &mut Names) -> [String; 2] {
    let mut out = [String::new(), String::new()];
    let mut one = |at: usize, name: &str| {
        if let Some(node) = node.child(name) {
            element(node, &[], &mut out[at]);
        }
    };
    one(0, "start");
    match format_of_2010(node) {
        // Older programs have the first of the two.
        Some(format) if node.child("numFmt").is_none() => {
            out[0].push_str(
                "<mc:AlternateContent><mc:Choice Requires=\"w14\"><w:numFmt w:val=\"custom\" w:format=\"",
            );
            escape(format, &mut out[0]);
            out[0].push_str("\"/></mc:Choice><mc:Fallback><w:numFmt w:val=\"decimal\"/></mc:Fallback></mc:AlternateContent>");
        }
        _ => one(0, "numFmt"),
    }
    let mut one = |at: usize, name: &str| {
        if let Some(node) = node.child(name) {
            element(node, &[], &mut out[at]);
        }
    };
    one(0, "lvlRestart");
    ["isLgl", "suff", "lvlText", "lvlJc"].into_iter().for_each(|name| one(1, name));
    if let Some(indent) = node.child("pPr").and_then(|n| n.child("ind")) {
        out[1].push_str("<w:pPr>");
        element(indent, &[], &mut out[1]);
        out[1].push_str("</w:pPr>");
    }
    if let Some(looks) = node.child("rPr") {
        out[1].push_str("<w:rPr>");
        for node in looks.children.iter().filter(|n| n.ns == Ns::W && LOOKS.contains(&n.name)) {
            // The fonts of a theme by their names, as there is no theme in the file.
            let themed = node.name == "rFonts" && node.get("asciiTheme").or(node.get("hAnsiTheme")).is_some();
            let font = names.font_of(node, false).filter(|_| themed).and_then(|n| names.r.fonts.get(&n));
            let font = font.map(|f| f.name.clone());
            let fonts: Vec<_> =
                font.iter().flat_map(|f| [("ascii", f.as_str()), ("hAnsi", f.as_str())]).collect();
            element(node, &fonts, &mut out[1]);
        }
        out[1].push_str("</w:rPr>");
    }
    out
}

/// What a number can look like, in the words for text.
const LOOKS: [&str; 19] = [
    "rFonts",
    "b",
    "bCs",
    "i",
    "iCs",
    "caps",
    "smallCaps",
    "strike",
    "dstrike",
    "outline",
    "shadow",
    "vanish",
    "color",
    "spacing",
    "position",
    "sz",
    "szCs",
    "u",
    "vertAlign",
];

/// Writes an element without what is in it, with `more` among its attributes. Those that name a theme's
/// fonts or colours stay out.
pub(super) fn element(node: &Element, more: &[(&str, &str)], out: &mut String) {
    write!(out, "<w:{}", node.name).unwrap();
    let own = node.attributes.iter().filter(|a| a.ns == Ns::W && !a.name.to_lowercase().contains("theme"));
    let own = own.map(|a| (a.name, &*a.value)).filter(|(name, _)| !more.iter().any(|(n, _)| n == name));
    for (name, value) in own.chain(more.iter().copied()) {
        write!(out, " w:{name}=\"").unwrap();
        escape(value, out);
        out.push('"');
    }
    out.push_str("/>");
}

/// The sign that a bullet shows. Word has them as codes in fonts of signs.
fn bullet(c: char, font: &str) -> char {
    let code = match c {
        '\u{f020}'..='\u{f0ff}' => c as u8,
        // An empty circle, as Word makes one.
        'o' if font.starts_with("Courier") => return '◦',
        '!'..='\u{7e}' if super::has_signs(font) => c as u8,
        c => return c,
    };
    match font {
        "Symbol" => mac_roman::shown_in("Symbol", mac_roman::decode_byte(code)),
        _ => code_page::sign_in(font, code).unwrap_or('•'),
    }
}

/// A number as Word writes it.
fn number(n: i32, format: &str) -> String {
    let from_none = n.checked_sub(1).and_then(|n| u32::try_from(n).ok());
    let letters = |first: u8| {
        let of = |n: u32| {
            char::from(first + (n % 26) as u8).to_string().repeat((n / 26 + 1).min(MOST_LETTERS) as usize)
        };
        from_none.map(of).unwrap_or_default()
    };
    match format {
        "none" => String::new(),
        "lowerLetter" => letters(b'a'),
        "upperLetter" => letters(b'A'),
        "lowerRoman" => roman(n).to_lowercase(),
        "upperRoman" => roman(n),
        "decimalZero" => format!("{n:02}"),
        zeros if zeros.starts_with("zeros") => {
            let width = zeros[5..].parse::<usize>().unwrap_or(0) + 1;
            format!("{n:0width$}")
        }
        "cardinalText" if (1..1_000_000).contains(&n) => capital(&in_words(n)),
        "ordinalText" if (1..1_000_000).contains(&n) => capital(&nth_in_words(n)),
        "decimalEnclosedCircle" => match n {
            1..=20 => char::from_u32(0x245f + n as u32).unwrap_or(' ').to_string(),
            _ => n.to_string(),
        },
        ordinal if ordinal.starts_with("ordinal ") => {
            let end = match (&ordinal[8..], n % 10, n % 100) {
                ("en" | "", _, 11..=13) => "th",
                ("en" | "", 1, _) => "st",
                ("en" | "", 2, _) => "nd",
                ("en" | "", 3, _) => "rd",
                ("en" | "", ..) => "th",
                ("fr", ..) if n == 1 => "er",
                ("fr" | "nl", ..) => "e",
                ("es" | "it" | "pt", ..) => "º",
                _ => ".",
            };
            format!("{n}{end}")
        }
        "numberInDash" => format!("- {n} -"),
        "chicago" => {
            let of =
                |n: u32| ["*", "†", "‡", "§"][n as usize % 4].repeat((n / 4 + 1).min(MOST_LETTERS) as usize);
            from_none.map(of).unwrap_or_default()
        }
        _ => n.to_string(),
    }
}

/// A number below a million in words. English is all that this knows; "Chapter One" is in many a novel.
fn in_words(n: i32) -> String {
    const ONES: [&str; 20] = [
        "",
        "one",
        "two",
        "three",
        "four",
        "five",
        "six",
        "seven",
        "eight",
        "nine",
        "ten",
        "eleven",
        "twelve",
        "thirteen",
        "fourteen",
        "fifteen",
        "sixteen",
        "seventeen",
        "eighteen",
        "nineteen",
    ];
    const TENS: [&str; 10] =
        ["", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"];
    let and_rest = |start: String, between: &str, rest: i32| match rest {
        0 => start,
        rest => start + between + &in_words(rest),
    };
    match n {
        ..20 => ONES[n.max(0) as usize].to_owned(),
        20..100 => and_rest(TENS[n as usize / 10].to_owned(), "-", n % 10),
        100..1000 => and_rest(in_words(n / 100) + " hundred", " ", n % 100),
        _ => and_rest(in_words(n / 1000) + " thousand", " ", n % 1000),
    }
}

fn nth_in_words(n: i32) -> String {
    let words = in_words(n);
    let at = words.rfind([' ', '-']).map_or(0, |at| at + 1);
    let (before, last) = words.split_at(at);
    let last = match last {
        "one" => "first".to_owned(),
        "two" => "second".to_owned(),
        "three" => "third".to_owned(),
        "five" => "fifth".to_owned(),
        "eight" => "eighth".to_owned(),
        "nine" => "ninth".to_owned(),
        "twelve" => "twelfth".to_owned(),
        tens if tens.ends_with('y') => format!("{}ieth", &tens[..tens.len() - 1]),
        other => format!("{other}th"),
    };
    before.to_owned() + &last
}

fn capital(words: &str) -> String {
    let mut letters = words.chars();
    letters.next().into_iter().flat_map(char::to_uppercase).chain(letters).collect()
}

fn roman(mut n: i32) -> String {
    const PARTS: [(i32, &str); 13] = [
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ];
    if !(1..=30_000).contains(&n) {
        return n.to_string();
    }
    let mut out = String::new();
    for (value, letters) in PARTS {
        while n >= value {
            n -= value;
            out.push_str(letters);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers() {
        let said = |format| [1, 4, 27, 12].map(|n| number(n, format)).join(" ");
        assert_eq!(said("decimal"), "1 4 27 12");
        assert_eq!(said("lowerLetter"), "a d aa l");
        assert_eq!(said("upperRoman"), "I IV XXVII XII");
        assert_eq!(said("lowerRoman"), "i iv xxvii xii");
        assert_eq!(said("ordinal en"), "1st 4th 27th 12th");
        assert_eq!(
            (said("ordinal nl").as_str(), said("ordinal de").as_str()),
            ("1e 4e 27e 12e", "1. 4. 27. 12.")
        );
        assert_eq!(said("decimalZero"), "01 04 27 12");
        assert_eq!(said("chicago"), "* § ‡‡‡‡‡‡‡ §§§");
        assert_eq!(said("japaneseCounting"), "1 4 27 12");
        assert_eq!(said("zeros2"), "001 004 027 012");
        assert_eq!(said("decimalEnclosedCircle"), "① ④ 27 ⑫");
        assert_eq!(said("cardinalText"), "One Four Twenty-seven Twelve");
        assert_eq!(said("ordinalText"), "First Fourth Twenty-seventh Twelfth");
        assert_eq!(number(312_040, "ordinalText"), "Three hundred twelve thousand fortieth");
        for n in [i32::MIN, -1, 0, i32::MAX] {
            for format in ["lowerLetter", "upperRoman", "ordinalText", "chicago", "decimalZero", "zeros9"] {
                assert!(number(n, format).chars().count() < 100, "{n} {format}");
            }
        }
    }
}
