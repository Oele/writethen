//! Reading Word's documents of today, .docx (docs/docx.md says what comes in and what does not).
//!
//! Word's XML says of a text what RTF says of it, in the same measures and nearly the same words. So this
//! walks through the XML and tells the [`Reader`] of RTF what stands there; that makes the document. What
//! differs is here: the package of files (docx/zip.rs, docx/xml.rs), styles that say only what differs from the
//! ones they are based on, numbered lists, tracked changes, text boxes and formulas.
//!
//! Whatever has no place in a document comes as text where that makes sense; [`LeftOut`] counts the rest.
//! Damaged files are read as far as they go. A part of the file is no larger than it can be by its size in the
//! file, and paragraphs, elements within elements and stories within stories have limits.

mod kept;
mod left_out;
pub(crate) mod lists;
mod losses;
mod package;
mod pictures;
mod styles;
mod tables;

use std::collections::{HashMap, HashSet};
use std::fmt::Write;
use std::rc::Rc;
use std::sync::Arc;

use crate::document::{Break, Document, Pages, Paragraph, special};
use crate::docx::xml::{Element, Event, Node, Ns, Xml};
use crate::format::{Rgb, Underline};
use crate::formula;
use crate::graphic::Graphic;
use crate::layout::Metrics;
use crate::rtf_read::{
    Chars, Dest, Ends, Font, MOST_PARAGRAPHS, NoMetrics, Para, Piece, Reader, Reads, Section, apply,
    field_kind, plain,
    tables::{MOST_COLUMNS, fill},
};
use crate::style::{FOOTNOTE_NUMBER, FOOTNOTE_REFERENCE};
use crate::units::Twips;
pub use left_out::LeftOut;
use lists::{Label, Lists};
pub use losses::{Loss, Losses};
use package::Package;
use package::{Kind, kind};
pub use pictures::Wanted;
use pictures::{Drawing, Pictures, Place};
use styles::Styles;
use tables::Table;

use crate::of_word::{self as field, Grid, Label as OfLabel, Link, OfTab, OfWord, Unseen, WordFile};

/// A text box in a table in a text box…: beyond this many, what is in them goes on with the last.
const DEEPEST: usize = 24;
/// Characters in a file; what comes after them is left out. The Bible has four million.
const MOST_CHARACTERS: usize = 20_000_000;
/// Characters of a formula or a field's instruction.
const LONGEST: usize = 10_000;

/// RTF's words, and one or two of our own, for what an element says.
pub(crate) type Words = Vec<(&'static str, Option<i32>)>;

/// Why a file is not opened.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// It needs a password.
    Locked,
    /// It is a document of Word 97 to 2003, or of an older one.
    OldWord,
    /// It is a file of today's Office, but no text: a sheet or a presentation.
    NoText,
    /// Nothing in it can be read.
    Damaged,
}

/// A document that was read, and what it does not have of the file.
pub struct Opened {
    pub document: Document,
    pub left_out: LeftOut,
    /// What would be gone from the file if the document were saved in its place.
    pub lost: Losses,
}

/// The images in a .docx that a shell is to decode, in the order in which [`read`] takes the pictures of them.
pub fn images(data: &[u8]) -> Result<Vec<Wanted>, Refusal> {
    let package = open(data)?;
    let mut walker = Walker::new(&package, &[], &NoMetrics);
    walker.names.r.reads = Reads::Images;
    walker.pictures.wanted = Some(Vec::new());
    walker.document();
    Ok(walker.pictures.wanted.unwrap_or_default())
}

/// Reads a .docx. `pictures` are those of [`images`], each by its [`Wanted::graphic`]; words stand for those that are
/// missing.
pub fn read(data: &[u8], pictures: &[Option<Graphic>], metrics: &dyn Metrics) -> Result<Opened, Refusal> {
    let package = open(data)?;
    let mut walker = Walker::new(&package, pictures, metrics);
    // As they are before any item.
    let lists = walker.lists.clone();
    walker.document();
    let mut left_out = walker.left_out;
    left_out.damaged |= package.damaged.get();
    let mut document = walker.names.r.document();
    left_out.too_large = walker.names.r.too_large;
    left_out.bands += walker.names.r.lost_bands;
    left_out.tall_rows = walker.names.r.tall_rows;
    document.word = Some(Arc::new(WordFile::of(&walker, lists, &document)));
    let lost = if package.ours { Losses::default() } else { Losses::of(&package, &walker.used, &left_out) };
    Ok(Opened { document, left_out, lost })
}

/// Why a file that has to do with Word is not opened; None for one that is, and for any other file.
pub fn refusal(data: &[u8]) -> Option<Refusal> {
    kind(data)?;
    open(data).err()
}

fn open(data: &[u8]) -> Result<Package<'_>, Refusal> {
    match kind(data) {
        Some(Kind::Docx) => Package::open(data),
        Some(Kind::Locked) => Err(Refusal::Locked),
        Some(Kind::OldWord) => Err(Refusal::OldWord),
        None => Err(Refusal::Damaged),
    }
}

/// Whether this form of what a file has for programs that know more, and for those that know less, is one that this
/// can read.
fn is_known(e: &Element) -> bool {
    let known = |of: &str| matches!(of, "wps" | "wpg" | "wpc" | "wp14" | "a14") || of.starts_with("w1");
    let needs = e.get_in(Ns::None, "Requires").unwrap_or_default();
    e.name != "Choice" || needs.split_whitespace().all(known)
}

/// Whether an element that is on or off is on.
/// What a `w:pPr` says that shows nowhere here.
fn unseen(node: &Node) -> Option<Unseen> {
    let mut unseen = Unseen::default();
    node.children.iter().filter(|n| n.ns == Ns::W).for_each(|n| unseen.take(n.name, n.val()));
    Some(unseen).filter(|unseen| !unseen.is_empty())
}

fn on(node: &Element) -> bool {
    !matches!(node.val(), Some("0" | "false" | "off"))
}

/// A measure in twentieths of a point, or with its unit as the Strict form may have it.
fn twips(text: &str) -> Option<i32> {
    let text = text.trim();
    let end = text.find(|c: char| c.is_ascii_alphabetic() || c == '%').unwrap_or(text.len());
    let (n, unit) = text.split_at(end);
    let n: f64 = n.trim().parse().ok()?;
    let of = match unit {
        "" => 1.0,
        "pt" => 20.0,
        "in" => 1440.0,
        "cm" => 1440.0 / 2.54,
        "mm" => 144.0 / 2.54,
        "pc" | "pi" => 240.0,
        _ => return None,
    };
    n.is_finite().then(|| (n * of).round().clamp(-1e6, 1e6) as i32)
}

/// The same of sizes, which are in half points.
fn half_points(text: &str) -> Option<i32> {
    let unit = text.trim().ends_with(|c: char| c.is_ascii_alphabetic());
    twips(text).map(|n| if unit { n / 10 } else { n })
}

/// Whether a font has signs in the place of letters.
fn has_signs(font: &str) -> bool {
    matches!(font, "Symbol" | "Webdings" | "MT Extra") || font.starts_with("Wingdings")
}

/// What a `w:pPr` says, but for its style, its list and its section.
fn para_words(node: &Node) -> Words {
    let mut words = Words::new();
    let mut to_right = false;
    for n in node.children.iter().filter(|n| n.ns == Ns::W) {
        let switch = |word| Some((word, Some(i32::from(on(n)))));
        let said = match n.name {
            "keepNext" => switch("keepn"),
            "keepLines" => switch("keep"),
            "pageBreakBefore" => switch("pagebb"),
            "contextualSpacing" => switch("contextualspace"),
            "bidi" => {
                to_right = on(n);
                None
            }
            _ => None,
        };
        words.extend(said);
        let measure = |name: &str| n.get(name).and_then(twips);
        match n.name {
            "ind" => {
                words.extend(measure("left").or_else(|| measure("start")).map(|v| ("li", Some(v))));
                words.extend(measure("right").or_else(|| measure("end")).map(|v| ("ri", Some(v))));
                let first = measure("hanging").map(|v| -v).or_else(|| measure("firstLine"));
                words.extend(first.map(|v| ("fi", Some(v))));
            }
            "spacing" => {
                if let Some(line) = measure("line") {
                    let (line, times) = match n.get("lineRule") {
                        Some("exact") => (-line.abs(), 0),
                        Some("atLeast") => (line, 0),
                        _ => (line, 1),
                    };
                    words.extend([("sl", Some(line)), ("slmult", Some(times))]);
                }
                // In hundredths of a line, or as a browser would have it, or in twips.
                for (word, as_in_web, by_itself, lines, twips) in [
                    ("sb", "sbauto", "beforeAutospacing", "beforeLines", "before"),
                    ("sa", "saauto", "afterAutospacing", "afterLines", "after"),
                ] {
                    let auto = n.get(by_itself).map(|v| i32::from(matches!(v, "1" | "true" | "on")));
                    words.extend(auto.map(|auto| (as_in_web, Some(auto))));
                    let lines = || {
                        n.get(lines)?.parse().ok().filter(|&v: &i32| v != 0).map(|v| v.saturating_mul(12) / 5)
                    };
                    let room = lines().or_else(|| measure(twips));
                    words.extend(room.map(|v| (word, Some(v))));
                }
            }
            "tabs" => {
                for tab in n.children.iter().filter(|t| t.is(Ns::W, "tab")) {
                    let Some(at) = tab.get("pos").and_then(twips) else { continue };
                    let kind = match tab.val() {
                        Some("clear") => {
                            words.push(("txclear", Some(at)));
                            continue;
                        }
                        Some("center") => Some("tqc"),
                        Some("right" | "end") => Some("tqr"),
                        Some("decimal") => Some("tqdec"),
                        // An upright line, which is no stop.
                        Some("bar") => continue,
                        _ => None,
                    };
                    let leader = match tab.get("leader") {
                        Some("dot") => Some("tldot"),
                        Some("hyphen") => Some("tlhyph"),
                        Some("underscore" | "heavy") => Some("tlul"),
                        Some("middleDot") => Some("tlmdot"),
                        _ => None,
                    };
                    // It takes the place of the style's.
                    words.push(("txclear", Some(at)));
                    words.extend(kind.into_iter().chain(leader).map(|word| (word, None)));
                    words.push(("tx", Some(at)));
                }
            }
            _ => {}
        }
    }
    let aligned = node.child("jc").and_then(|n| n.val());
    let word = match (aligned, to_right) {
        (Some("center"), _) => Some("qc"),
        (
            Some("both" | "distribute" | "lowKashida" | "mediumKashida" | "highKashida" | "thaiDistribute"),
            _,
        ) => Some("qj"),
        // What is left in a text from right to left is where its lines start.
        (Some("right" | "end"), false) | (Some("left" | "start") | None, true) => Some("qr"),
        (Some(_), _) => Some("ql"),
        (None, false) => None,
    };
    words.extend(word.map(|word| (word, None)));
    words
}

/// The names in a file, for which RTF has numbers, and the reader that knows them by those.
struct Names<'r> {
    r: Reader<'r>,
    fonts: HashMap<String, i32>,
    /// The fonts of headings and of text in the file's theme.
    theme: [Option<String>; 2],
    /// Those of Chinese, Japanese and Korean letters. None of these say anything if the file has no such letters.
    east_asian_theme: Option<[Option<String>; 2]>,
    /// Those that the file says to have signs.
    signs: HashSet<String>,
    /// The text's language, two letters or three; none if the file does not say.
    language: String,
    /// The same as the file has it, "en-GB".
    full_language: String,
}

/// The language that a name of one is about: "en" of "en-GB".
pub(crate) fn primary(language: &str) -> String {
    language.split(['-', '_']).next().unwrap_or_default().to_lowercase()
}

impl Names<'_> {
    /// The number of a language that text says it has; 0 for that of all of it.
    fn language(&mut self, name: &str) -> i32 {
        let name = name.trim();
        // Word itself puts this one at text of which a file says nothing, whatever it is in.
        let by_itself = self.full_language.is_empty() && name == "en-US";
        if name.is_empty() || name.eq_ignore_ascii_case(&self.full_language) || by_itself {
            return 0;
        }
        let known = &mut self.r.languages;
        let at = known.iter().position(|known| *known == name);
        let at = at.or_else(|| {
            known.push(name.into());
            (known.len() <= 1000).then(|| known.len() - 1)
        });
        at.map_or(0, |at| at as i32 + 1)
    }

    fn font(&mut self, name: &str) -> i32 {
        if let Some(&n) = self.fonts.get(name) {
            return n;
        }
        // Only a damaged file has so many.
        if self.fonts.len() > 10_000 {
            return 0;
        }
        let n = self.fonts.len() as i32;
        self.fonts.insert(name.to_owned(), n);
        let signs = has_signs(name) || self.signs.contains(name);
        self.r.fonts.insert(n, Font { name: name.to_owned(), signs, ..Font::default() });
        n
    }

    /// The number of a colour; 0 for the text's own.
    fn color(&mut self, value: &str) -> i32 {
        let part = |at: usize| u16::from_str_radix(value.get(at..at + 2)?, 16).ok().map(|n| n * 257);
        let (Some(red), Some(green), Some(blue)) = (part(0), part(2), part(4)) else { return 0 };
        let color = Some(Rgb { red, green, blue });
        let at = self.r.colors.iter().skip(1).position(|c| *c == color).map(|at| at + 1);
        at.unwrap_or_else(|| {
            if self.r.colors.len() < 10_000 {
                self.r.colors.push(color);
            }
            self.r.colors.len() - 1
        }) as i32
    }

    /// The font that a `w:rFonts` names for letters.
    fn font_of(&mut self, node: &Node, script: bool) -> Option<i32> {
        let themed = |names: [&str; 2]| {
            let name = names.into_iter().find_map(|name| node.get(name))?;
            self.theme[usize::from(!name.starts_with("major"))].clone()
        };
        let named = |names: [&str; 2]| names.into_iter().find_map(|n| node.get(n)).map(str::to_owned);
        let name = if script {
            themed(["cstheme", "csTheme"]).or_else(|| named(["cs", "cs"]))
        } else {
            themed(["asciiTheme", "hAnsiTheme"]).or_else(|| named(["ascii", "hAnsi"]))
        };
        let name = name.filter(|name| !name.trim().is_empty())?;
        Some(self.font(name.trim()))
    }

    /// The one that it names for Chinese, Japanese and Korean letters, and whether it says that signs are of it.
    fn east_asian_of(&mut self, node: &Node) -> Words {
        let Some(theme) = &self.east_asian_theme else { return Words::new() };
        let themed =
            node.get("eastAsiaTheme").and_then(|name| theme[usize::from(!name.starts_with("major"))].clone());
        let name = themed.or_else(|| node.get("eastAsia").map(str::to_owned));
        let name = name.filter(|name| !name.trim().is_empty());
        let font = name.map(|name| ("eastasian", Some(self.font(name.trim()) + 1)));
        let signs = node.get("hint").map(|hint| ("eastasiansigns", Some(i32::from(hint == "eastAsia"))));
        font.into_iter().chain(signs).collect()
    }

    /// What a `w:rPr` says, but for its style.
    fn run_words(&mut self, node: &Node) -> Words {
        let mut words = Words::new();
        let has = |name: &str| node.child(name).is_some_and(|n| on(n));
        // Arabic and Hebrew have sizes and looks of their own.
        let script = has("rtl") || has("cs");
        for n in node.children.iter().filter(|n| n.ns == Ns::W) {
            let is = Some(i32::from(on(n)));
            let value = |of: fn(&str) -> Option<i32>| n.val().and_then(of);
            if n.name == "rFonts" {
                words.extend(self.east_asian_of(n));
            }
            let said = match n.name {
                "rFonts" => self.font_of(n, script).map(|f| ("f", Some(f))),
                "b" if !script => Some(("b", is)),
                "i" if !script => Some(("i", is)),
                "sz" if !script => value(half_points).map(|v| ("fs", Some(v))),
                "bCs" if script => Some(("b", is)),
                "iCs" if script => Some(("i", is)),
                "szCs" if script => value(half_points).map(|v| ("fs", Some(v))),
                "outline" => Some(("outl", is)),
                "shadow" => Some(("shad", is)),
                "vanish" => Some(("v", is)),
                "color" => {
                    let n = n.val().map_or(0, |v| self.color(v));
                    Some(("cf", Some(n)))
                }
                "spacing" => value(twips).map(|v| ("expndtw", Some(v))),
                "kern" => value(half_points).map(|v| ("kerning", Some(v))),
                "position" => value(half_points).map(|v| ("up", Some(v))),
                "u" => n.val().map(|kind| {
                    let other = Underline::of_word(kind);
                    words.push(("ulkind", Some(other.map_or(0, |(_, line)| i32::from(line)))));
                    (other.map_or_else(|| underline(kind, n.get("color")), |(here, _)| word_of(here)), None)
                }),
                "vertAlign" => match n.val() {
                    Some("superscript") => Some(("super", None)),
                    Some("subscript") => Some(("sub", None)),
                    _ => Some(("super", Some(0))),
                },
                "lang" => n.val().map(|name| ("langname", Some(self.language(name)))),
                _ => None,
            };
            words.extend(said);
        }
        let ligatures = node.child_in(Ns::W14, "ligatures").and_then(|n| n.get_in(Ns::W14, "val"));
        words.extend(ligatures.map(|says| ("ligatures", Some(ligature_bits(says)))));
        let struck = ["strike", "dstrike"].map(|name| node.child(name).map(|n| on(n)));
        if struck != [None, None] {
            words.push(("strike", Some(i32::from(struck.contains(&Some(true))))));
        }
        words
    }
}

/// The kinds of ligatures that a name of several has in it, "standardContextual".
const LIGATURES: [&str; 4] = ["standard", "contextual", "historical", "discretional"];

fn ligature_bits(says: &str) -> i32 {
    let says = if says == "all" { LIGATURES.concat() } else { says.to_ascii_lowercase() };
    (0..).zip(LIGATURES).filter(|(_, kind)| says.contains(kind)).map(|(bit, _)| 1 << bit).sum()
}

/// The name of these kinds together.
pub(crate) fn ligatures(bits: u8) -> String {
    let mut out = String::new();
    for (_, kind) in LIGATURES.iter().enumerate().filter(|(bit, _)| bits >> bit & 1 == 1) {
        let (first, rest) = kind.split_at(1);
        let first = if out.is_empty() { first.to_owned() } else { first.to_ascii_uppercase() };
        out.push_str(&(first + rest));
    }
    match bits {
        0 => "none".to_owned(),
        15 => "all".to_owned(),
        _ => out,
    }
}

fn underline(kind: &str, color: Option<&str>) -> &'static str {
    // As WriteThen writes the two that Word has not got.
    let gray = color.is_some_and(|c| c.eq_ignore_ascii_case(crate::docx::GRAY));
    match kind {
        "none" => "ulnone",
        "single" if gray => "ulgray",
        "thick" if gray => "ulcharcoal",
        "double" => word_of(Underline::Double),
        "thick" => word_of(Underline::Thick),
        "dotted" => word_of(Underline::Dotted),
        "dash" => word_of(Underline::Dashed),
        _ => word_of(Underline::Single),
    }
}

/// The word of RTF for a line that Word has too.
fn word_of(line: Underline) -> &'static str {
    match line {
        Underline::Double => "uldb",
        Underline::Thick => "ulth",
        Underline::Dotted => "uld",
        Underline::Dashed => "uldash",
        _ => "ul",
    }
}

/// What an element's end means.
enum End {
    Nothing,
    Paragraph,
    Table,
    /// A table in a table's cell, whose text is that cell's.
    Nested,
    Row,
    Cell,
    Run,
    /// A field in one element.
    Field,
    Link,
    /// Whether one of the forms of the same thing, which need different programs, has been read.
    Alternate(bool),
    /// What Japanese has above a word stands behind it.
    Ruby,
    /// A drawing, how much was found in drawings before it, and the drawing around it.
    Drawing(usize, Box<Drawing>),
    /// Things that are drawn together, and the scale of what is around them.
    Group([f64; 2]),
}

/// A paragraph while it is walked through, and what holds beyond it in the same story.
struct Flow {
    open: bool,
    /// The characters of its style, and of its mark.
    base: Chars,
    mark: Chars,
    /// What a list puts before it, until something is there to stand before.
    label: Option<Label>,
    /// A letter that is higher than its line, a paragraph of its own in Word, for the text that follows.
    initial: Option<String>,
    is_initial: bool,
    /// Its mark was taken out, and the text goes on in the next one.
    joined: bool,
    /// A section ends with it.
    ends_section: bool,
    /// A page or column break that nothing has come after yet.
    breaks: Option<Break>,
    /// The next text is a note's mark of the writer's own, in the place of its number.
    own_mark: bool,
    /// The run says no more than that it is a number of a note as WriteNow has it.
    is_number: bool,
    /// The text boxes that hang on it, as text.
    boxes: Vec<Paragraph>,
    fields: Vec<Field>,
    /// The link that the text is in, and its text so far.
    link: Option<(Link, String)>,
    /// The field that goes back into a file, the paragraph that it began in, and how many fields it is in.
    kept: Option<(field::Field, usize, usize)>,
    /// The table that the text is in, and how many tables within it.
    table: Option<Table>,
    nested: usize,
    /// What the table says of the text in the cell that is being read.
    cell: Option<Rc<Words>>,
    /// The colour behind the text.
    paper: Rgb,
}

impl Flow {
    fn new() -> Flow {
        Flow {
            open: false,
            base: plain(0),
            mark: plain(0),
            label: None,
            initial: None,
            is_initial: false,
            joined: false,
            ends_section: false,
            breaks: None,
            own_mark: false,
            is_number: false,
            boxes: Vec::new(),
            fields: Vec::new(),
            link: None,
            kept: None,
            table: None,
            nested: 0,
            cell: None,
            paper: Rgb::WHITE,
        }
    }
}

/// A field whose end has not come.
struct Field {
    instruction: String,
    /// Text among the instruction, which is another field's result.
    among: String,
    has_field: bool,
    /// What follows is its result.
    shows: bool,
    /// Where text went before it.
    dest: Dest,
    /// Whether the box of a form is checked.
    checked: Option<bool>,
    /// Where its result begins, to tell whether there is any.
    from: [usize; 3],
}

/// A section: its page, the first note's number, and the headers and footers it names, each with its kind.
struct Sect {
    page: Section,
    first_note: Option<i32>,
    bands: Vec<(bool, String, String)>,
}

impl Sect {
    /// The page of a file that says nothing of it.
    fn new() -> Sect {
        let page =
            Section { left: 1440, right: 1440, top: Some(1440), bottom: Some(1440), ..Section::default() };
        Sect { page, first_note: None, bands: Vec::new() }
    }
}

struct Walker<'p> {
    names: Names<'p>,
    package: &'p Package<'p>,
    /// The part that is being read.
    part: &'p package::Text,
    styles: Styles,
    lists: Lists,
    /// The styles that the text has, by their names in the file.
    used: HashSet<String>,
    /// What its paragraphs say that shows nowhere, each once.
    unseen: HashMap<Unseen, Arc<Unseen>>,
    sections: Vec<Sect>,
    /// How many sections have begun.
    section: usize,
    flow: Flow,
    /// Those of the stories around this one.
    outer: Vec<Flow>,
    ruby: Option<String>,
    /// The notes, endnotes or not, each at its start.
    notes: HashMap<(bool, String), Xml<'p>>,
    /// The sides of tables stand out by the room in their cells, as before Word 2013.
    old_tables: bool,
    /// The end of a paragraph after a page break stands on the new page even if nothing else of it does, as before
    /// Word 2007.
    mark_after_break: bool,
    pictures: Pictures<'p>,
    drawing: Drawing,
    /// How many tables have begun.
    tables: i32,
    /// How many text boxes, pictures and the like have been found in drawings.
    drawn: usize,
    /// How many fields that go back into a file.
    kept: usize,
    depth: usize,
    characters: usize,
    left_out: LeftOut,
}

impl<'p> Walker<'p> {
    fn new(
        package: &'p Package<'p>,
        pictures: &'p [Option<Graphic>],
        metrics: &'p dyn Metrics,
    ) -> Walker<'p> {
        let mut r = Reader::new(&[], &[], metrics);
        (r.inherits, r.literal, r.ours) = (true, true, package.ours);
        // The text's own colour.
        r.colors.push(None);
        let mut names = Names {
            r,
            fonts: HashMap::new(),
            theme: package.theme(),
            east_asian_theme: package.has_east_asian().then(|| package.east_asian_theme()),
            signs: package.sign_fonts(),
            language: primary(&package.language()),
            full_language: package.language(),
        };
        let lists = Lists::read(&package.numbering, &mut names);
        let mut used = HashSet::new();
        let mut sections = Vec::new();
        let others = package.bands.values().chain([&package.footnotes, &package.endnotes]);
        others.for_each(|part| survey(&part.text, &mut used, &mut Vec::new()));
        survey(&package.document.text, &mut used, &mut sections);
        let styles = Styles::read(&package.styles, &used, &lists, &mut names);
        let mut walker = Walker {
            tables: 0,
            names,
            package,
            part: &package.document,
            styles,
            lists,
            used,
            unseen: HashMap::new(),
            sections,
            section: 0,
            flow: Flow::new(),
            outer: Vec::new(),
            ruby: None,
            notes: HashMap::new(),
            old_tables: kept::settings(&package.settings).has_old_tables(),
            mark_after_break: false,
            pictures: Pictures::new(pictures),
            drawing: Drawing::default(),
            drawn: 0,
            kept: 0,
            depth: 0,
            characters: 0,
            left_out: LeftOut::default(),
        };
        if walker.sections.is_empty() {
            walker.sections.push(Sect::new());
        }
        walker.settings();
        walker.find_notes();
        walker
    }

    fn settings(&mut self) {
        let r = &mut self.names.r;
        r.default_tab = 720;
        r.first_note = 1;
        let mut xml = Xml::new(&self.package.settings);
        while let Some(event) = xml.next() {
            let Event::Start(e) = event else { continue };
            if e.ns != Ns::W || e.name == "settings" {
                continue;
            }
            let node = xml.node(e);
            match node.name {
                "evenAndOddHeaders" => r.facing = on(&node),
                "mirrorMargins" => r.mirrored = on(&node),
                "printFractionalCharacterWidth" => r.fractional = on(&node),
                "defaultTabStop" => r.default_tab = node.val().and_then(twips).unwrap_or(720),
                "footnotePr" => r.first_note = start_of_notes(&node).unwrap_or(1),
                "compat" => {
                    let has = |name| node.child(name).is_some_and(|n| on(n));
                    self.mark_after_break = has("splitPgBreakAndParaMark");
                    if has("doNotUseHTMLParagraphAutoSpacing") {
                        r.in_web = Twips(100);
                    }
                }
                _ => {}
            }
        }
        if let Some(n) = self.sections.first().and_then(|s| s.first_note) {
            r.first_note = n;
        }
    }

    fn find_notes(&mut self) {
        for (end, part) in [(false, &self.package.footnotes), (true, &self.package.endnotes)] {
            let mut xml = Xml::new(&part.text);
            while let Some(event) = xml.next() {
                let Event::Start(e) = event else { continue };
                if e.is(Ns::W, "footnote") || e.is(Ns::W, "endnote") {
                    // The line between the text and the notes is one too.
                    if e.get("type").is_none_or(|t| t == "normal")
                        && let Some(id) = e.get("id")
                    {
                        self.notes.insert((end, id.to_owned()), xml.clone());
                    }
                    xml.skip();
                }
            }
            self.left_out.damaged |= xml.broken;
        }
    }

    fn document(&mut self) {
        self.begin_section();
        let mut xml = Xml::new(&self.package.document.text);
        self.walk(&mut xml);
        self.left_out.damaged |= xml.broken;
        self.names.r.forget_last_break();
    }

    fn begin_section(&mut self) {
        let at = self.section;
        self.section += 1;
        let Some(sect) = self.sections.get(at) else { return };
        let mut page = sect.page;
        // A sheet of another size is another page, whatever the section says.
        if page.starts == Break::None && at > 0 && self.sections[at - 1].page.size != page.size {
            page.starts = Break::Page;
        }
        self.names.r.section = page;
        let (titled, facing) = (sect.page.title_page, self.names.r.facing);
        let bands = sect.bands.clone();
        let before = at.checked_sub(1).map_or(&[][..], |i| &self.sections[i].bands);
        // Those of the section before go on.
        let new: Vec<_> = sect.bands.iter().filter(|band| !before.contains(band)).cloned().collect();
        if titled && at > 0 {
            // One with nothing in it, or none, keeps that of the other pages away.
            let shows = |footer: bool| {
                let mut parts = sect.bands.iter().filter(|band| band.0 == footer);
                parts.any(|(_, _, part)| {
                    self.package.bands.get(part).is_some_and(|part| shows_something(&part.text))
                })
            };
            self.left_out.bands += [false, true].into_iter().filter(|&footer| shows(footer)).count();
        }
        let is_new = |footer: bool, kind: &str, part: &str| {
            new.iter().any(|(f, k, p)| (*f, k.as_str(), p.as_str()) == (footer, kind, part))
        };
        // The first page's comes first: after it one without text counts too, as it ends that one.
        let (firsts, others): (Vec<_>, Vec<_>) = new.iter().partition(|(_, kind, _)| kind == "first");
        for (footer, kind, part) in firsts.into_iter().chain(others) {
            let footer = *footer;
            let pages = match kind.as_str() {
                // One that the first page has too is there from the start.
                "even" | "default" if titled && at == 0 && is_new(footer, "first", part) => continue,
                // One for both is one.
                "even" if facing && is_new(footer, "default", part) => continue,
                "even" if facing => Pages::Even,
                "default" if facing && !is_new(footer, "even", part) => Pages::Odd,
                "default" => Pages::Both,
                "first" if titled => Pages::Both,
                _ => continue,
            };
            let Some(part) = self.package.bands.get(part) else { continue };
            let first = kind == "first";
            if first && at > 0 {
                continue;
            }
            self.begin_story(Ends::Band { footer, pages, first });
            let around = std::mem::replace(&mut self.part, part);
            let mut xml = Xml::new(&part.text);
            self.walk(&mut xml);
            self.left_out.damaged |= xml.broken;
            self.part = around;
            self.names.r.end_band(footer, pages, first);
            self.end_story();
        }
        if titled && at == 0 {
            self.only_first(&bands);
        }
    }

    /// Where only the first page has a header or a footer, the pages after it have an empty one.
    fn only_first(&mut self, bands: &[(bool, String, String)]) {
        for footer in [false, true] {
            let has = |kind: &str| bands.iter().any(|(f, k, _)| (*f, k.as_str()) == (footer, kind));
            let without = match (has("default"), has("even") || !self.names.r.facing) {
                _ if !has("first") => continue,
                (true, true) => continue,
                (true, false) => Pages::Even,
                (false, _) if !self.names.r.facing || !has("even") => Pages::Both,
                (false, _) => Pages::Odd,
            };
            self.begin_story(Ends::Band { footer, pages: without, first: false });
            self.names.r.end_band(footer, without, false);
            self.end_story();
        }
    }

    // Stories.

    /// Begins a story of its own: what is being read goes on after [`Self::end_story`].
    fn begin_story(&mut self, ends: Ends) {
        let r = &mut self.names.r;
        r.stack.push(r.state.clone());
        r.begin_story(ends);
        r.of_word = None;
        self.outer.push(std::mem::replace(&mut self.flow, Flow::new()));
    }

    fn end_story(&mut self) {
        let r = &mut self.names.r;
        r.state = r.stack.pop().expect("a story began");
        self.flow = self.outer.pop().expect("a story began");
        self.mark_text();
    }

    fn note(&mut self, end: bool, e: &Element) {
        let r = &self.names.r;
        if !r.in_body() || r.state.dest != Dest::Text {
            return;
        }
        let Some(mut xml) = e.get("id").and_then(|id| self.notes.remove(&(end, id.to_owned()))) else {
            return;
        };
        self.put_number(special::FOOTNOTE);
        self.flow.own_mark = e.get("customMarkFollows").is_some_and(|v| !matches!(v, "0" | "false" | "off"));
        self.begin_story(Ends::Note);
        let part = if end { &self.package.endnotes } else { &self.package.footnotes };
        let around = std::mem::replace(&mut self.part, part);
        self.walk(&mut xml);
        self.part = around;
        let story = self.names.r.end_story();
        self.names.r.notes.push(story);
        self.end_story();
    }

    /// The text of a box stands behind the paragraph that it hangs on.
    fn text_box(&mut self, xml: &mut Xml<'p>) {
        let ends = self.names.r.innermost();
        self.begin_story(ends);
        let around = std::mem::replace(&mut self.names.r.in_box, true);
        self.walk(xml);
        self.names.r.in_box = around;
        let story = self.names.r.end_story();
        self.end_story();
        if story.shows() {
            self.drawn += 1;
            self.flow.boxes.extend(story.paragraphs);
        }
    }

    // The walk.

    /// Reads until the element that the XML is in ends, or all of it.
    fn walk(&mut self, xml: &mut Xml<'p>) {
        self.depth += 1;
        let mut ends: Vec<End> = Vec::new();
        while let Some(event) = xml.next() {
            match event {
                Event::Text(_) => {}
                Event::End => match ends.pop() {
                    Some(end) => self.end(end),
                    None => break,
                },
                Event::Start(e) => {
                    let end = self.start(xml, e, ends.last_mut());
                    ends.extend(end);
                }
            }
            if self.names.r.paragraphs > MOST_PARAGRAPHS || self.characters > MOST_CHARACTERS {
                self.left_out.damaged = true;
                break;
            }
        }
        self.end_text();
        self.depth -= 1;
    }

    /// Ends the text of a story, of a cell or before a table: what waited for a paragraph that never came is one.
    fn end_text(&mut self) {
        self.end_paragraph();
        if std::mem::take(&mut self.flow.joined) {
            self.flow.open = true;
        } else if self.flow.initial.is_some() {
            self.begin_paragraph();
        }
        self.end_paragraph();
    }

    /// Reads the start of an element and gives what its end means; None if it has been read to its end.
    fn start(&mut self, xml: &mut Xml<'p>, e: Element<'p>, around: Option<&mut End>) -> Option<End> {
        match e.ns {
            Ns::W => self.word(xml, e),
            Ns::M if matches!(e.name, "oMath" | "oMathPara") => {
                let formula = formula(xml, e.name, 0);
                self.left_out.formulas += 1;
                self.names.r.state.chars = self.flow.base;
                self.text(&formula);
                None
            }
            Ns::Mc if e.name == "AlternateContent" => Some(End::Alternate(false)),
            Ns::Mc => {
                if let Some(End::Alternate(read)) = around {
                    if *read || !is_known(&e) {
                        xml.skip();
                        return None;
                    }
                    *read = true;
                }
                Some(End::Nothing)
            }
            // A sign by its number, as Word makes one of what somebody types.
            Ns::Other if e.name == "symEx" => {
                let number = e.attributes.iter().find(|a| a.name == "char");
                let number = number.and_then(|a| u32::from_str_radix(&a.value, 16).ok());
                number.and_then(char::from_u32).into_iter().for_each(|c| self.put(c));
                Some(End::Nothing)
            }
            _ => self.drawing(xml, e),
        }
    }

    fn word(&mut self, xml: &mut Xml<'p>, e: Element<'p>) -> Option<End> {
        match e.name {
            "p" => {
                self.begin_paragraph();
                return Some(End::Paragraph);
            }
            "tbl" => return Some(self.begin_table(xml)),
            "tr" if self.flow.nested == 0 => {
                let Some(table) = &mut self.flow.table else { return Some(End::Nothing) };
                (table.row, table.cells) = (table.rows.next().unwrap_or_default(), 0);
                if table.row.gone {
                    self.left_out.deletions += 1;
                    xml.skip();
                    return None;
                }
                self.names.r.row = std::mem::take(&mut table.row.def);
                return Some(End::Row);
            }
            "tc" if self.flow.nested == 0 => {
                let Some(table) = &mut self.flow.table else { return Some(End::Nothing) };
                self.flow.cell = Some(table.row.looks.get(table.cells).cloned().unwrap_or_default());
                let def = self.names.r.row.cells.get(table.cells);
                self.flow.paper = def.map_or(Rgb::WHITE, fill);
                table.cells += 1;
                // What is more has no place in a row.
                self.left_out.damaged |= table.cells > MOST_COLUMNS;
                return Some(End::Cell);
            }
            "r" => {
                self.names.r.state.chars = self.flow.base;
                return Some(End::Run);
            }
            "pPr" => {
                let node = xml.node(e);
                self.paragraph_format(&node);
                return None;
            }
            "rPr" => {
                let node = xml.node(e);
                self.names.r.state.chars = self.run_chars(self.flow.base, &node);
                let mut says = self.names.run_words(&node);
                let sized = says.iter().any(|(word, _)| *word == "fs");
                says.retain(|(word, _)| matches!(*word, "up" | "super" | "sub" | "nosupersub"));
                self.flow.is_number = !sized && self.styles.is_number(&says, self.names.r.ours);
                return None;
            }
            "t" => {
                let text = text_of(xml);
                // Without the word, spaces at the ends are only the file's looks.
                let kept = e.get_in(Ns::Xml, "space") == Some("preserve");
                let text = if kept { &text } else { text.trim_matches([' ', '\t', '\r', '\n']) };
                if !self.flow.own_mark {
                    self.text(text);
                }
                return None;
            }
            "instrText" => {
                let text = text_of(xml);
                if let Some(field) = self.flow.fields.last_mut().filter(|f| f.instruction.len() < LONGEST) {
                    field.instruction.push_str(&text);
                }
                return None;
            }
            "fldChar" => {
                let node = xml.node(e);
                match node.get("fldCharType") {
                    Some("begin") => self.begin_field(String::new(), checked(&node)),
                    Some("separate") => self.show_field(),
                    Some("end") => self.end_field(),
                    _ => {}
                }
                return None;
            }
            "fldSimple" => {
                self.begin_field(e.get("instr").unwrap_or_default().to_owned(), None);
                self.show_field();
                return Some(End::Field);
            }
            "hyperlink" => {
                let to = e.get_in(Ns::R, "id").and_then(|id| self.part.outside(id));
                let says = |name: &str| e.get(name).filter(|s| !s.trim().is_empty()).map(str::to_owned);
                self.begin_link(to, [says("anchor"), says("tooltip"), None]);
                return Some(End::Link);
            }
            // Text that a tracked change took out.
            "del" => {
                self.left_out.deletions += 1;
                xml.skip();
                return None;
            }
            // Text that one took elsewhere, where it stands too, and what is no text.
            "moveFrom" | "sdtPr" | "sdtEndPr" | "sectPr" | "background" | "rubyPr" | "tblPr" | "tblGrid"
            | "trPr" | "tcPr" | "tblPrEx" | "smartTagPr" | "customXmlPr" | "delText" => {
                xml.skip();
                return None;
            }
            "ruby" => return Some(End::Ruby),
            "rt" => {
                let ruby = shown_text(xml);
                self.ruby = Some(ruby).filter(|r| !r.trim().is_empty());
                return None;
            }
            "txbxContent" if self.depth < DEEPEST => {
                self.text_box(xml);
                return None;
            }
            "drawing" | "pict" | "object" => {
                let around = Box::new(std::mem::take(&mut self.drawing));
                return Some(End::Drawing(self.drawn, around));
            }
            "tab" => self.put('\t'),
            "ptab" => self.put_tab(&e),
            "noBreakHyphen" => self.put('\u{2011}'),
            "softHyphen" => self.put(special::SOFT_HYPHEN),
            "cr" => self.line(),
            "br" => match e.get("type") {
                Some("page") => self.page_break(Break::Page),
                Some("column") => self.page_break(Break::Column),
                _ => self.line(),
            },
            "sym" => self.sign(&e),
            "pgNum" => self.put(special::PAGE_NUMBER),
            "footnoteReference" => self.note(false, &e),
            "endnoteReference" => self.note(true, &e),
            "footnoteRef" | "endnoteRef" => self.put_number(special::FOOTNOTE_NUMBER),
            "commentReference" => self.left_out.comments += 1,
            "altChunk" | "subDoc" => self.left_out.documents += 1,
            _ => {}
        }
        Some(End::Nothing)
    }

    /// What is not Word's own vocabulary: mostly drawings, in the forms of today and of before 2010.
    fn drawing(&mut self, xml: &mut Xml<'p>, e: Element<'p>) -> Option<End> {
        let scale = self.drawing.scale();
        self.drawing.takes(&e);
        let part = self.part;
        match (e.ns, e.name) {
            (Ns::Pic, "pic") => {
                let node = xml.node(e);
                self.picture(self.drawing.picture(&node, |id| part.inside(id)));
            }
            // What a shape is filled with.
            (Ns::A, "blip") => {
                let node = xml.node(e);
                self.picture(self.drawing.blip(&node, |id| part.inside(id)));
            }
            (Ns::V, "imagedata") => {
                self.picture(Some(self.drawing.old(&e, |id| part.inside(id))));
                return Some(End::Nothing);
            }
            (Ns::Wpg, "wgp" | "grpSp") | (Ns::V, "group") => return Some(End::Group(scale)),
            (Ns::Wpg, "grpSpPr") => {
                let node = xml.node(e);
                self.drawing.group(&node);
            }
            (Ns::Chart, "chart") => {
                let chart = e.get_in(Ns::R, "id").and_then(|id| self.package.text(&part.inside(id)?));
                self.drawing.is_chart(title_of(&chart.unwrap_or_default()));
                return Some(End::Nothing);
            }
            (Ns::Diagram, "relIds") => {
                let data = e.get_in(Ns::R, "dm").and_then(|id| self.package.text(&part.inside(id)?));
                self.diagram(drawn_text(&mut Xml::new(&data.unwrap_or_default())));
                return Some(End::Nothing);
            }
            // Of a drawing that came from another program and is locked here.
            (Ns::A, "txBody") => {
                self.diagram(drawn_text(xml));
            }
            // Settings of objects, some of which are texts.
            (Ns::O, _) => xml.skip(),
            _ => return Some(End::Nothing),
        }
        None
    }

    fn picture(&mut self, place: Option<Place>) {
        self.drawn += 1;
        let Some(graphic) = place.and_then(|place| self.pictures.placed(self.package, &place)) else {
            self.left_out.pictures += 1;
            self.drawing.missing += 1;
            return;
        };
        let r = &self.names.r;
        // A sheet of paper with a picture on all of it has that in its header, whose text is none the higher for it.
        let in_band = matches!(r.innermost(), Ends::Band { .. });
        let is_paper =
            self.drawing.floats && in_band && graphic.ascent() > f64::from(r.section.size[1]) / 80.0;
        if is_paper || r.state.dest != Dest::Text {
            self.left_out.pictures += 1;
            return;
        }
        self.characters += 1;
        self.before();
        let chars = self.names.r.state.chars;
        let around = self.names.r.of_word.clone();
        if let Some(description) = self.drawing.about.clone() {
            let around = around.as_deref().cloned().unwrap_or_default();
            self.names.r.of_word = Some(Arc::new(OfWord { description: Some(description), ..around }));
        }
        self.names.r.put_graphic(graphic, chars);
        self.names.r.of_word = around;
    }

    /// The text of a list that Word draws stands behind the paragraph that the drawing hangs on.
    fn diagram(&mut self, paragraphs: Vec<String>) {
        if paragraphs.is_empty() || self.names.r.state.dest != Dest::Text {
            return;
        }
        self.drawn += 1;
        self.left_out.diagrams += 1;
        let ends = self.names.r.innermost();
        self.begin_story(ends);
        for text in paragraphs {
            self.begin_paragraph();
            self.text(&text);
            self.end_paragraph();
        }
        let story = self.names.r.end_story();
        self.end_story();
        self.flow.boxes.extend(story.paragraphs);
    }

    fn end(&mut self, end: End) {
        match end {
            End::Nothing | End::Alternate(_) => {}
            End::Paragraph => self.end_paragraph(),
            End::Table => self.flow.table = None,
            End::Nested => self.flow.nested -= 1,
            End::Row => self.names.r.end_row(),
            End::Cell => self.end_cell(),
            End::Run => {
                self.names.r.state.chars = self.flow.base;
                (self.flow.own_mark, self.flow.is_number) = (false, false);
            }
            End::Field => self.end_field(),
            End::Link => self.end_link(),
            End::Ruby => {
                if let Some(ruby) = self.ruby.take() {
                    self.text(&format!("({})", ruby.trim()));
                }
            }
            End::Group(scale) => self.drawing.end_group(scale),
            End::Drawing(before, around) => {
                self.left_out.drawings += usize::from(self.drawn == before);
                let drawing = std::mem::replace(&mut self.drawing, *around);
                if drawing.missing > 0 {
                    self.text(&drawing.words());
                }
            }
        }
    }

    // Tables.

    fn begin_table(&mut self, xml: &Xml<'p>) -> End {
        if self.flow.table.is_some() {
            self.flow.nested += 1;
            return End::Nested;
        }
        self.end_text();
        let r = &mut self.names.r;
        // Nothing need be between two tables.
        r.end_rows();
        let of = [self.old_tables, r.ours];
        self.tables += 1;
        let table = tables::plan(xml.clone(), &self.styles.tables, r.text_width(), of, self.tables);
        if table.new_page {
            r.table_on_new_page();
        }
        self.flow.table = Some(table);
        End::Table
    }

    fn end_cell(&mut self) {
        self.end_text();
        if !self.names.r.has_cell() {
            self.begin_paragraph();
            self.end_paragraph();
        }
        self.names.r.close_cell();
        self.flow.cell = None;
        self.flow.paper = Rgb::WHITE;
    }

    /// A paragraph's looks and ruler in the cell that it stands in.
    fn placed(&self, chars: Chars, para: Para) -> (Chars, Para) {
        let Some(words) = &self.flow.cell else { return (chars, para) };
        let (chars, para) = self.styles.in_table((chars, para), words, &self.names);
        (chars, Para { in_table: true, ..para })
    }

    // Paragraphs.

    fn begin_paragraph(&mut self) {
        // One within another is a damaged file's.
        self.end_paragraph();
        let (_, chars, para) = self.styles.paragraph(None, &self.names);
        let (chars, para) = self.placed(chars, para);
        self.flow.open = true;
        self.flow.joined = false;
        (self.flow.base, self.flow.mark) = (chars, chars);
        (self.names.r.state.chars, self.names.r.state.para) = (chars, para);
    }

    fn paragraph_format(&mut self, node: &Node) {
        if !self.flow.open {
            return;
        }
        let id = node.child("pStyle").and_then(|n| n.val());
        let (n, base, para) = self.styles.paragraph(id, &self.names);
        let (base, mut para) = self.placed(base, para);
        let is = |name: &str| node.child(name).is_some_and(|n| on(n));
        let marks = node.child("rPr");
        self.flow.joined = marks.is_some_and(|m| m.child("del").is_some() || m.child("moveFrom").is_some());
        self.flow.is_initial = node
            .child("framePr")
            .and_then(|f| f.get("dropCap"))
            .is_some_and(|kind| matches!(kind, "drop" | "margin"));
        self.flow.ends_section = node.child("sectPr").is_some();

        let of_style = self.styles.item(n, &self.names).cloned().unwrap_or_default();
        let own = node.child("numPr").map(styles::Item::read).unwrap_or_default();
        let level = own.level.or(of_style.level).unwrap_or(0);
        let list = own.list.as_ref().or(of_style.list.as_ref());
        let mut chars = Chars { hidden: false, ..base };
        if let Some(list) = list {
            if own != styles::Item::default()
                && let Some(level) = self.lists.level(list, level)
            {
                level.para.iter().for_each(|&(word, n)| _ = apply(word, n, &mut chars, &mut para));
            }
            para.list = list.parse().unwrap_or(0);
            if !self.flow.joined || is("numPr") {
                self.flow.label = self.lists.next(list, level);
            }
        }
        para_words(node).into_iter().for_each(|(word, n)| _ = apply(word, n, &mut chars, &mut para));
        self.flow.base = base;
        self.flow.mark = marks.map_or(base, |m| self.run_chars(base, m));
        para.unseen = unseen(node).map(|unseen| {
            Arc::clone(self.unseen.entry(unseen).or_insert_with_key(|unseen| Arc::new(unseen.clone())))
        });
        (self.names.r.state.chars, self.names.r.state.para) = (base, para);
    }

    /// Characters of a paragraph that look like `base` by themselves, with what a `w:rPr` says.
    fn run_chars(&mut self, base: Chars, node: &Node) -> Chars {
        let style = node.child("rStyle").and_then(|n| n.val());
        let mut chars = style.map_or(base, |id| self.styles.character(id, base, &self.names));
        let words = self.names.run_words(node);
        words.into_iter().for_each(|(word, n)| _ = apply(word, n, &mut chars, &mut Para::default()));
        chars
    }

    fn end_paragraph(&mut self) {
        if !self.flow.open {
            return;
        }
        // A field whose end is missing would take the rest of the text with it.
        while self.flow.fields.last().is_some_and(|f| f.shows) && self.names.r.state.dest == Dest::Result {
            self.end_field();
        }
        while let Some(field) = self.flow.fields.last_mut().filter(|f| !f.shows && !f.among.is_empty()) {
            let among = std::mem::take(&mut field.among);
            self.end_field();
            self.text(&among);
        }
        self.flow.open = false;
        let ends_section = std::mem::take(&mut self.flow.ends_section);
        if self.flow.joined && !ends_section {
            return;
        }
        if std::mem::take(&mut self.flow.is_initial) {
            let pieces = std::mem::take(&mut self.names.r.builder().pieces);
            let text: String = pieces.into_iter().map(|p| p.text).collect();
            self.flow.initial = Some(text).filter(|t| !t.is_empty());
            return;
        }
        let breaks = self.flow.breaks.take();
        self.before();
        self.make_readable();
        let is_filler = ends_section && self.flow.mark.size == i32::from(crate::rtf::FILLER);
        let r = &mut self.names.r;
        // The user's own can be of such small letters too.
        let is_filler = is_filler && r.state.para.spacing == -20;
        r.state.chars = self.flow.mark;
        if r.ours
            && r.state.chars.script != 0
            && let Some(last) = r.builder().pieces.last().map(|p| p.chars)
        {
            // It is raised as the text before it, which says by how much.
            let up = 2 * i32::from(r.format(last).vertical.shift());
            (r.state.chars.up, r.state.chars.script) = (up, 0);
        }
        match breaks {
            // In WriteThen's own files it only has the section that ends.
            _ if r.ours && is_filler && r.builder().pieces.is_empty() => {}
            Some(Break::Page) if self.mark_after_break => {
                r.page_break(Break::Page);
                r.end_paragraph();
            }
            // The end of a paragraph after a break stands before it, and is nothing if nothing else does.
            Some(kind) => {
                if !r.builder().pieces.is_empty() {
                    r.end_paragraph();
                }
                r.page_break(kind);
            }
            None => r.end_paragraph(),
        }
        let boxes = std::mem::take(&mut self.flow.boxes);
        boxes.into_iter().for_each(|p| self.names.r.put_paragraph(p));
        if ends_section {
            if self.flow.cell.is_none() {
                self.names.r.end_section();
            }
            self.begin_section();
        }
    }

    /// Text that is as light as what is behind it: it stood on a colour that there is no place for here.
    fn make_readable(&mut self) {
        let paper = self.flow.paper;
        let r = &mut self.names.r;
        self.flow.mark = r.readable(self.flow.mark, paper);
        for i in 0..r.builder().pieces.len() {
            let chars = r.builder().pieces[i].chars;
            r.builder().pieces[i].chars = r.readable(chars, paper);
        }
    }

    /// Before anything stands in the paragraph: what was waiting for it.
    fn before(&mut self) {
        if let Some(kind) = self.flow.breaks.take() {
            self.names.r.page_break(kind);
        }
        // None of it belongs to a page number or a date that comes now.
        let dest = std::mem::replace(&mut self.names.r.state.dest, Dest::Text);
        if let Some(label) = self.flow.label.take()
            && self.names.r.builder().pieces.is_empty()
        {
            let (mut chars, own) = (self.flow.mark, self.names.r.state.chars);
            label.chars.iter().for_each(|&(word, n)| _ = apply(word, n, &mut chars, &mut Para::default()));
            let r = &mut self.names.r;
            // Not in the style of the first letters after it.
            r.state.chars =
                Chars { hidden: false, underline: Underline::None, style: None, language: 0, ..chars };
            // Text of its own, also behind what brings in a header, which gets the same looks.
            let of_word = r.of_word.replace(Arc::default());
            label.text.chars().chain(label.after.chars()).for_each(|c| r.put_text(c));
            // What shows of it, which its signs decide too.
            let is_own = |p: &&mut Piece| p.of_word.is_some();
            let mut pieces = std::mem::take(&mut r.builder().pieces);
            let text: String = pieces.iter_mut().filter(is_own).map(|p| p.text.as_str()).collect();
            for piece in pieces.iter_mut().filter(is_own) {
                let (file, look) = (self.lists.id, r.format(piece.chars));
                let Label { list, level, count, .. } = &label;
                let (list, text) = (list.clone(), text.clone());
                let said = format!("{}{}", label.text, label.after);
                let label = OfLabel { file, list, level: *level, count: *count, said, text, look };
                piece.of_word = Some(Arc::new(OfWord { label: Some(label), ..OfWord::default() }));
            }
            r.builder().pieces = pieces;
            (r.state.chars, r.of_word) = (own, of_word);
        }
        if let Some(initial) = self.flow.initial.take() {
            initial.chars().for_each(|c| self.names.r.put_text(c));
        }
        self.names.r.state.dest = dest;
    }

    // Text.

    fn put(&mut self, c: char) {
        self.characters += 1;
        let r = &mut self.names.r;
        if r.state.dest == Dest::Instruction {
            if let Some(field) = self.flow.fields.last_mut().filter(|f| f.among.len() < LONGEST) {
                field.among.push(c);
            }
            return;
        }
        self.before();
        let r = &mut self.names.r;
        match r.state.dest {
            Dest::Text => r.put_text(c),
            // The field stands where its last result did, and looks the same.
            _ => r.put(c),
        }
    }

    /// A tab that says itself where it goes to. Here it goes to the next stop, as any.
    fn put_tab(&mut self, e: &Element) {
        let mut says = String::new();
        for (name, known) in [
            ("relativeTo", &["margin", "indent"][..]),
            ("alignment", &["left", "center", "right"]),
            ("leader", &["none", "dot", "hyphen", "underscore", "middleDot"]),
        ] {
            let word = e.get(name).and_then(|word| known.iter().find(|known| **known == word));
            write!(says, " w:{name}=\"{}\"", word.unwrap_or(&known[0])).unwrap();
        }
        let around = self.names.r.of_word.clone();
        let tab = Some(OfTab { says, stops: Vec::new() });
        self.names.r.of_word =
            Some(Arc::new(OfWord { tab, ..around.as_deref().cloned().unwrap_or_default() }));
        self.put('\t');
        self.names.r.of_word = around;
    }

    /// The sign of a note.
    fn put_number(&mut self, c: char) {
        let around = self.names.r.state.chars;
        if self.flow.is_number {
            let own = if c == special::FOOTNOTE { FOOTNOTE_REFERENCE } else { FOOTNOTE_NUMBER };
            let chars = &mut self.names.r.state.chars;
            chars.script = 0;
            let words = styles::number_words(own);
            words.into_iter().for_each(|(word, n)| _ = apply(word, n, chars, &mut Para::default()));
        }
        self.put(c);
        self.names.r.state.chars = around;
    }

    fn text(&mut self, text: &str) {
        if let Some((_, shown)) = self.flow.link.as_mut().filter(|(_, shown)| shown.len() < LONGEST) {
            shown.push_str(text);
        }
        for c in text.chars() {
            match c {
                '\n' | '\r' => self.put(' '),
                // The document has its own use for these, which only the file's own font could show.
                c if special::is_private(c) => self.put(char::REPLACEMENT_CHARACTER),
                c => self.put(c),
            }
        }
    }

    /// A line that ends within the paragraph.
    fn line(&mut self) {
        if self.names.r.state.dest == Dest::Text {
            self.before();
            self.names.r.word("line", None, false);
        }
    }

    fn page_break(&mut self, kind: Break) {
        let r = &self.names.r;
        if r.in_body() && !r.in_cell() && r.state.dest == Dest::Text {
            // Two of them have an empty page between them.
            self.before();
            self.flow.breaks = Some(kind);
        }
    }

    /// A sign by the code that it has in its font.
    fn sign(&mut self, e: &Element) {
        let code = e.get("char").and_then(|c| u32::from_str_radix(c, 16).ok());
        let Some(c) = code.and_then(char::from_u32).filter(|&c| !special::is_private(c)) else { return };
        let of_font = matches!(c, '\u{f020}'..='\u{f0ff}');
        let around = self.names.r.state.chars;
        if let Some(font) = e.get("font") {
            let n = self.names.font(font);
            if of_font && let Some(font) = self.names.r.fonts.get_mut(&n) {
                font.signs = true;
            }
            self.names.r.state.chars.font = n;
        }
        self.put(c);
        self.names.r.state.chars = around;
    }

    // Fields and links.

    fn begin_field(&mut self, instruction: String, checked: Option<bool>) {
        let r = &mut self.names.r;
        let dest = std::mem::replace(&mut r.state.dest, Dest::Instruction);
        r.fields.push(None);
        if let Some(around) = self.flow.fields.last_mut().filter(|f| !f.shows) {
            around.has_field = true;
        }
        let among = String::new();
        self.flow.fields.push(Field {
            instruction,
            among,
            has_field: false,
            shows: false,
            dest,
            checked,
            from: [0; 3],
        });
    }

    /// What follows is the field's result.
    fn show_field(&mut self) {
        let Some(field) = self.flow.fields.last_mut().filter(|f| !f.shows) else { return };
        field.shows = true;
        self.names.r.state.dest = field.dest;
        field.from = place(&mut self.names.r);
        let (instruction, dest) = (field.instruction.trim().to_owned(), field.dest);
        let whole = !field.has_field;
        if let Some(to) = address(&instruction) {
            self.begin_link(Some(to), [None, None, Some(instruction.clone())]);
        } else if whole && dest == Dest::Text && field::is_kept(&instruction) && self.flow.kept.is_none() {
            self.kept += 1;
            let kept = field::Field { instruction, shown: String::new(), number: self.kept };
            self.flow.kept = Some((kept, self.names.r.paragraphs, self.flow.fields.len() - 1));
            self.mark_text();
        }
        let Some(field) = self.flow.fields.last() else { return };
        let r = &mut self.names.r;
        if let (Dest::Text, Some(c)) = (field.dest, field_kind(&field.instruction)) {
            r.state.dest = Dest::Result;
            if let Some(field) = r.fields.last_mut() {
                *field = Some(c);
            }
        }
    }

    fn end_field(&mut self) {
        let Some(field) = self.flow.fields.pop() else { return };
        let r = &mut self.names.r;
        let waiting = r.fields.pop().flatten();
        r.state.dest = field.dest;
        if address(&field.instruction).is_some() {
            self.end_link();
        }
        // There was no result to take its place.
        let kind = waiting.or_else(|| field_kind(&field.instruction).filter(|_| !field.shows));
        if let Some(c) = kind {
            self.put(c);
        }
        self.end_kept();
        if field.shows && field.from != place(&mut self.names.r) || kind.is_some() {
            return;
        }
        let instruction = field.instruction.trim();
        let (word, rest) = instruction.split_once(char::is_whitespace).unwrap_or((instruction, ""));
        match word.to_ascii_uppercase().as_str() {
            "FORMCHECKBOX" => self.put(if field.checked == Some(true) { '☒' } else { '☐' }),
            // A formula of before 2007.
            "EQ" => {
                self.left_out.formulas += 1;
                self.text(rest.trim());
            }
            // Its text stands behind the name of what it does.
            "MACROBUTTON" => {
                let text = rest.trim_start().split_once(char::is_whitespace).map_or("", |(_, text)| text);
                self.text(text.trim());
            }
            "SYMBOL" => {
                let mut words = rest.split_whitespace();
                let code = words.next().and_then(|n| n.parse::<u32>().ok());
                let font = rest.split_once("\\f").and_then(|(_, f)| f.split('"').nth(1));
                if let Some(code) = code {
                    let around = self.names.r.state.chars;
                    // A larger one is that of a letter in any font.
                    if let Some(font) = font.or((code < 256).then_some("Symbol")) {
                        self.names.r.state.chars.font = self.names.font(font);
                    }
                    let code = if code < 256 { 0xf000 + code } else { code };
                    self.put(char::from_u32(code).unwrap_or(' '));
                    self.names.r.state.chars = around;
                }
            }
            _ => {}
        }
    }

    /// The end of a field that goes back into a file as long as its text is what it is now.
    fn end_kept(&mut self) {
        // One in its result comes to its end before it.
        let around = self.flow.fields.len();
        let Some((kept, paragraph, _)) = self.flow.kept.take_if(|(.., of)| *of == around) else { return };
        let is_of = |of: &OfWord| of.field.as_ref().is_some_and(|f| f.number == kept.number);
        if self.names.r.paragraphs == paragraph {
            let pieces = &self.names.r.builder().pieces;
            let other = pieces.iter().rposition(|p| p.of_word.as_deref().is_some_and(|of| !is_of(of)));
            let pieces = &pieces[other.map_or(0, |i| i + 1)..];
            let of_it = pieces.iter().filter(|p| p.of_word.as_deref().is_some_and(is_of));
            let shown: String = of_it.map(|p| p.text.as_str()).collect();
            self.mark_again(|of| match &mut of.field {
                Some(field) if field.number == kept.number => {
                    field.shown.clone_from(&shown);
                    true
                }
                _ => false,
            });
        }
        self.mark_text();
    }

    /// Begins a link to an address, if that is one, with the place there, what is told of it and its instruction.
    fn begin_link(&mut self, to: Option<&str>, [place, tip, instruction]: [Option<String>; 3]) {
        let to = to.filter(|to| !to.trim().is_empty()).map(str::to_owned);
        let link = to.map(|to| Link { to, place, tip, instruction, shows_address: false });
        self.flow.link = link.map(|link| (link, String::new()));
        self.mark_text();
    }

    /// The address of a link shows only if its text is that.
    fn end_link(&mut self) {
        if let Some((link, shown)) = self.flow.link.take() {
            let is_shown = Link::is_shown_in(&link.to, &shown);
            self.left_out.links += usize::from(!is_shown && !shown.trim().is_empty());
            self.mark_again(|of| match &mut of.link {
                Some(of) if *of == link => {
                    of.shows_address = is_shown;
                    true
                }
                _ => false,
            });
        }
        self.mark_text();
    }

    /// Tells the reader what there is at the text that comes now.
    fn mark_text(&mut self) {
        let link = self.flow.link.as_ref().map(|(link, _)| link.clone());
        let field = self.flow.kept.as_ref().map(|(field, ..)| field.clone());
        let is_some = link.is_some() || field.is_some();
        self.names.r.of_word = is_some.then(|| Arc::new(OfWord { link, field, ..OfWord::default() }));
    }

    /// Changes what there is at the text of this paragraph, where `change` says so.
    fn mark_again(&mut self, change: impl Fn(&mut OfWord) -> bool) {
        for piece in self.names.r.builder().pieces.iter_mut().rev() {
            let Some(of_word) = &piece.of_word else { continue };
            let mut new = (**of_word).clone();
            if !change(&mut new) {
                break;
            }
            piece.of_word = Some(Arc::new(new));
        }
    }
}

/// How far the text has come.
fn place(r: &mut Reader) -> [usize; 3] {
    let paragraphs = r.paragraphs;
    let pieces = &r.builder().pieces;
    [paragraphs, pieces.len(), pieces.last().map_or(0, |piece| piece.text.len())]
}

/// Looks through a part for the styles that its text has and for its sections, whose settings stand at their
/// ends and are needed from their starts on.
fn survey(text: &str, used: &mut HashSet<String>, sections: &mut Vec<Sect>) {
    let mut xml = Xml::new(text);
    while let Some(event) = xml.next() {
        let Event::Start(e) = event else { continue };
        match (e.ns, e.name) {
            (Ns::W, "pStyle" | "rStyle" | "tblStyle") => {
                if let Some(id) = e.val().filter(|id| !used.contains(*id)) {
                    used.insert(id.to_owned());
                }
            }
            // What a tracked change made of another one.
            (Ns::W, "sectPrChange") => xml.skip(),
            (Ns::W, "sectPr") => {
                let node = xml.node(e);
                sections.push(sect(&node, sections.last()));
            }
            _ => {}
        }
    }
}

fn sect(node: &Node, before: Option<&Sect>) -> Sect {
    let Sect { mut page, mut first_note, mut bands } = Sect::new();
    for n in node.children.iter().filter(|n| n.ns == Ns::W) {
        let measure = |name: &str| n.get(name).and_then(twips);
        let side = |name: &str| measure(name).map(|v| v.clamp(-31_680, 31_680));
        match n.name {
            "headerReference" | "footerReference" => {
                if let Some(id) = n.get_in(Ns::R, "id") {
                    let known = |kind: &&str| matches!(*kind, "even" | "first");
                    let kind = n.get("type").filter(known).unwrap_or("default").to_owned();
                    bands.push((n.name == "footerReference", kind, id.to_owned()));
                }
            }
            "pgSz" => {
                page.size = [measure("w").unwrap_or(page.size[0]), measure("h").unwrap_or(page.size[1])];
            }
            "pgMar" => {
                page.left = side("left").unwrap_or(1440).max(0);
                page.right = side("right").unwrap_or(1440).max(0);
                page.top = side("top").or(page.top);
                page.bottom = side("bottom").or(page.bottom);
                page.header = side("header").unwrap_or(720).max(0);
                page.footer = side("footer").unwrap_or(720).max(0);
                page.gutter = side("gutter").unwrap_or(0).max(0);
                page.outer = Some(n.get_in(Ns::Own, "outer").and_then(twips).unwrap_or(0).max(0));
                page.like_word = n.get_in(Ns::Own, "word").is_some();
                page.tabs_of_word = page.like_word || n.get_in(Ns::Own, "tabs").is_some();
            }
            "paperSrc" => page.trays = ["first", "other"].map(|pages| n.get(pages)?.parse().ok()),
            "docGrid" => page.grid = Grid::of(n.get("type"), ["linePitch", "charSpace"].map(|of| n.get(of))),
            "cols" => {
                let each = n.children.iter().filter(|c| c.is(Ns::W, "col")).count() as i32;
                let count = n.get("num").and_then(|n| n.parse().ok()).unwrap_or(1);
                page.columns = if each > 1 { each } else { count }.max(1);
                page.gap = measure("space").unwrap_or(720).max(0);
            }
            "titlePg" => page.title_page = on(n),
            "type" => {
                page.starts = match n.val() {
                    Some("continuous") => Break::None,
                    Some("nextColumn") => Break::Column,
                    _ => Break::Page,
                }
            }
            "pgNumType" => {
                page.first_page = n.get("start").and_then(|n| n.parse().ok()).unwrap_or(page.first_page);
            }
            "footnotePr" => first_note = start_of_notes(n),
            _ => {}
        }
    }
    // A header that a section does not name is that of the one before.
    for band in before.iter().flat_map(|s| &s.bands) {
        if !bands.iter().any(|b| (b.0, &b.1) == (band.0, &band.1)) {
            bands.push(band.clone());
        }
    }
    Sect { page, first_note, bands }
}

/// The number that notes begin with, in a `w:footnotePr`.
fn start_of_notes(node: &Node) -> Option<i32> {
    node.child("numStart")?.val()?.parse().ok()
}

/// Whether the box of a form's field is checked.
fn checked(node: &Node) -> Option<bool> {
    let check = node.child("ffData")?.child("checkBox")?;
    check.child("checked").or_else(|| check.child("default")).map(|n| on(n))
}

/// The address in the instruction of a link that goes outside the document.
fn address(instruction: &str) -> Option<&str> {
    let rest = instruction.trim_start().strip_prefix("HYPERLINK")?.trim_start();
    let address = match rest.strip_prefix('"') {
        Some(quoted) => quoted.split('"').next()?,
        None => rest.split_whitespace().next()?,
    };
    (!address.is_empty() && !address.starts_with('\\')).then_some(address)
}

/// The text of the element that has just started, up to its end.
fn text_of(xml: &mut Xml) -> String {
    let mut out = String::new();
    let depth = xml.depth();
    while xml.depth() >= depth
        && let Some(event) = xml.next()
    {
        if let Event::Text(text) = event {
            out.push_str(&text);
        }
    }
    out
}

/// Whether a part has text or a picture in it.
fn shows_something(text: &str) -> bool {
    let mut xml = Xml::new(text);
    while let Some(event) = xml.next() {
        let Event::Start(e) = event else { continue };
        match (e.ns, e.name) {
            (Ns::W, "t") if !text_of(&mut xml).trim().is_empty() => return true,
            (Ns::W, "fldSimple" | "instrText" | "pgNum") | (Ns::A, "blip") | (Ns::V, "imagedata") => {
                return true;
            }
            _ => {}
        }
    }
    false
}

/// The paragraphs of text in a drawing's own vocabulary, but for the empty ones.
fn drawn_text(xml: &mut Xml) -> Vec<String> {
    let depth = xml.depth();
    let mut paragraphs: Vec<String> = Vec::new();
    while xml.depth() >= depth
        && let Some(event) = xml.next()
    {
        match event {
            Event::Start(e) if e.is(Ns::A, "p") => paragraphs.push(String::new()),
            Event::Start(e) if e.is(Ns::A, "t") => {
                let text = text_of(xml);
                paragraphs.last_mut().into_iter().for_each(|p| p.push_str(&text));
            }
            Event::Start(e) if e.is(Ns::A, "br") => {
                paragraphs.last_mut().into_iter().for_each(|p| p.push(' '))
            }
            _ => {}
        }
    }
    paragraphs.retain(|p| !p.trim().is_empty());
    paragraphs
}

/// The title of a chart.
fn title_of(text: &str) -> String {
    let mut xml = Xml::new(text);
    while let Some(event) = xml.next() {
        match event {
            Event::Start(e) if e.is(Ns::Chart, "title") => {
                let mut title = Vec::new();
                let depth = xml.depth();
                while xml.depth() >= depth
                    && let Some(event) = xml.next()
                {
                    if matches!(&event, Event::Start(e) if e.is(Ns::A, "t") || e.is(Ns::Chart, "v")) {
                        title.push(text_of(&mut xml));
                    }
                }
                return title.concat();
            }
            // Those of its axes come later.
            Event::Start(e) if e.is(Ns::Chart, "plotArea") => return String::new(),
            _ => {}
        }
    }
    String::new()
}

/// The text of the `w:t` in the element that has just started.
fn shown_text(xml: &mut Xml) -> String {
    let mut out = String::new();
    let depth = xml.depth();
    while xml.depth() >= depth
        && let Some(event) = xml.next()
    {
        if matches!(&event, Event::Start(e) if e.is(Ns::W, "t")) {
            out.push_str(&text_of(xml));
        }
    }
    out
}

/// A formula in a line, up to the end of the element that has just started.
fn formula(xml: &mut Xml, name: &str, depth: usize) -> String {
    if depth > 40 {
        return text_of(xml);
    }
    if name == "t" {
        return text_of(xml);
    }
    let mut parts: Vec<(&str, String)> = Vec::new();
    // The signs that its settings name.
    let mut signs: Vec<(&str, String)> = Vec::new();
    while let Some(event) = xml.next() {
        match event {
            Event::Text(_) => {}
            Event::End => break,
            Event::Start(e) if e.ns == Ns::M && e.name.ends_with("Pr") => {
                let node = xml.node(e);
                signs.extend(node.children.iter().map(|n| (n.name, n.val().unwrap_or_default().to_owned())));
            }
            Event::Start(e) if e.is(Ns::W, "rPr") || e.is(Ns::W, "del") => xml.skip(),
            Event::Start(e) => {
                let part = formula(xml, e.name, depth + 1);
                parts.push((e.name, part));
            }
        }
    }
    formula::in_a_line(name, parts, &signs)
}

#[cfg(test)]
mod tests;
