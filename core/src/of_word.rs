//! What a document of Word has that WriteThen does not show, and that goes back into the file when the document is
//! saved in its place (docs/docx.md): that a number is one of a list, where a link goes, what a field counts.
//!
//! It must never say more than what is seen. So each thing knows the text that it stood for, and [`crate::docx`]
//! writes it only where that text is still there; else the text goes out as it is.

pub mod copy;
pub(crate) mod table;

use std::sync::Arc;

use crate::docx_read::lists::Lists;
use crate::format::{CharFormat, Tab};
use crate::units::Twips;

pub use table::OfCell;

/// What there is at a stretch of text.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct OfWord {
    pub(crate) link: Option<Link>,
    pub(crate) field: Option<Field>,
    pub(crate) label: Option<Label>,
    /// What a picture shows, for those who cannot see it.
    pub(crate) description: Option<String>,
    pub(crate) tab: Option<OfTab>,
}

/// What the file says of a paragraph or a style that shows nowhere here: how it stands in the outline, whether its words
/// are hyphenated, and the like. The words are in the order in which they stand there, by their place among others.
/// And a tab stop beyond the end of the lines: where it is here, which is at their end, and how far from the paper's
/// left edge it is in the file.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Unseen([String; 5], pub(crate) Option<(Twips, i32)>);

impl Unseen {
    /// Behind how the paragraph is kept with others.
    pub(crate) const KEEPS: usize = 0;
    /// Behind its number.
    pub(crate) const NUMBER: usize = 1;
    pub(crate) const TABS: usize = 2;
    pub(crate) const INDENTS: usize = 3;
    pub(crate) const ALIGNMENT: usize = 4;

    /// What stands at one of these places.
    pub(crate) fn at(&self, place: usize) -> &str {
        &self.0[place]
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.0.iter().all(String::is_empty) && self.1.is_none()
    }

    /// Takes a word, with what it says, if it is one of these.
    pub(crate) fn take(&mut self, name: &str, says: Option<&str>) {
        const PLACES: [&[&str]; 5] = [
            &["widowControl"],
            &["suppressLineNumbers"],
            &[
                "suppressAutoHyphens",
                "kinsoku",
                "wordWrap",
                "overflowPunct",
                "topLinePunct",
                "autoSpaceDE",
                "autoSpaceDN",
                "adjustRightInd",
                "snapToGrid",
            ],
            &["mirrorIndents"],
            &["textAlignment", "outlineLvl"],
        ];
        let Some(place) = PLACES.iter().position(|names| names.contains(&name)) else { return };
        let says = match (name, says) {
            ("textAlignment", Some(at @ ("top" | "center" | "baseline" | "bottom" | "auto"))) => at,
            ("outlineLvl", Some(level)) if matches!(level.as_bytes(), [b'0'..=b'9']) => level,
            ("textAlignment" | "outlineLvl", _) => return,
            (_, Some("0" | "false" | "off")) => "0",
            _ => "1",
        };
        let word = match says {
            "1" if name != "outlineLvl" => format!("<w:{name}/>"),
            _ => format!("<w:{name} w:val=\"{says}\"/>"),
        };
        let out = &mut self.0[place];
        // Each is there once.
        if !out.contains(&format!("<w:{name}")) {
            out.push_str(&word);
        }
    }
}

/// A tab that goes to the middle or the end of the line, wherever the tab stops are.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct OfTab {
    /// The attributes of its `w:ptab`.
    pub(crate) says: String,
    /// The tab stops here, of which it goes to one: with others it is a tab like any.
    pub(crate) stops: Vec<Tab>,
}

/// Where a link goes.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Link {
    pub(crate) to: String,
    /// The place in it.
    pub(crate) place: Option<String>,
    pub(crate) tip: Option<String>,
    /// It is a field with this instruction, of which this is all that is known for sure.
    pub(crate) instruction: Option<String>,
    /// Its text shows the address: with another text it goes nowhere.
    pub(crate) shows_address: bool,
}

/// A text that Word finds by itself.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Field {
    pub(crate) instruction: String,
    pub(crate) shown: String,
    /// Two of them side by side are two.
    pub(crate) number: usize,
}

/// The number or the sign before an item of a list, which is text here.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Label {
    /// Which file's lists: [`Lists::id`].
    pub(crate) file: u64,
    pub(crate) list: String,
    pub(crate) level: usize,
    /// How far the list had come.
    pub(crate) count: i32,
    /// What Word shows, and the same as it is in the text, where a sign of a font may be another.
    pub(crate) said: String,
    pub(crate) text: String,
    pub(crate) look: CharFormat,
}

/// Whether a field goes back into a file with its text: one that Word fills in from the document or from what the
/// file says of it. One that looks for another place in the document does not find it any more, and one that is put
/// together of others is only what it shows.
pub(crate) fn is_kept(instruction: &str) -> bool {
    const KEPT: [&str; 27] = [
        "AUTHOR",
        "COMMENTS",
        "CREATEDATE",
        "DOCPROPERTY",
        "EDITTIME",
        "FILENAME",
        "FILESIZE",
        "INFO",
        "KEYWORDS",
        "LASTSAVEDBY",
        "MERGEFIELD",
        "NUMCHARS",
        "NUMPAGES",
        "NUMWORDS",
        "PRINTDATE",
        "REVNUM",
        "SAVEDATE",
        "SECTION",
        "SECTIONPAGES",
        "SEQ",
        "STYLEREF",
        "SUBJECT",
        "TEMPLATE",
        "TITLE",
        "USERADDRESS",
        "USERINITIALS",
        "USERNAME",
    ];
    let instruction = instruction.trim().to_ascii_uppercase();
    let (word, rest) = instruction.split_once(char::is_whitespace).unwrap_or((&instruction, ""));
    // A page number, a date or a time is one here too, and only how it is to look is Word's.
    let is_own = matches!(word, "PAGE" | "DATE" | "TIME") && !rest.trim().is_empty();
    is_own || KEPT.contains(&word) || word.starts_with('=')
}

impl Label {
    /// Whether this is another piece of the same.
    pub(crate) fn is_with(&self, other: &Label) -> bool {
        let of = |l: &Label| (l.file, l.level, l.count);
        of(self) == of(other) && self.list == other.list && self.text == other.text
    }
}

impl Link {
    /// Whether a text shows the address, with or without how one gets there.
    pub(crate) fn is_shown_in(to: &str, text: &str) -> bool {
        let bare = |s: &str| {
            let s = s.trim().to_lowercase();
            let begins = ["mailto:", "https://", "http://"];
            let s = begins.iter().fold(s.as_str(), |s, begin| s.trim_start_matches(begin));
            s.trim_end_matches('/').to_owned()
        };
        bare(text).contains(&bare(to))
    }
}

impl OfWord {
    /// Only its link, if it has one.
    pub(crate) fn link_only(of: Option<&Arc<OfWord>>) -> Option<Arc<OfWord>> {
        let of = of?;
        let link = of.link.clone()?;
        let only = OfWord { link: Some(link), ..OfWord::default() };
        Some(if **of == only { Arc::clone(of) } else { Arc::new(only) })
    }

    pub(crate) fn is_same_link(one: Option<&Arc<OfWord>>, other: Option<&Arc<OfWord>>) -> bool {
        one.zip(other).is_some_and(|(one, other)| one.link.is_some() && one.link == other.link)
    }
}

/// What the file has beside its text.
#[derive(Clone, Debug, Default)]
pub struct WordFile {
    pub(crate) lists: Lists,
    /// The items of lists that the paragraph styles are, each by the style's number and name here, with its list
    /// and level.
    pub(crate) items: Vec<(u8, String, (String, usize))>,
    /// The style's names in the file, for the levels of lists that belong to one.
    pub(crate) style_ids: Vec<(u8, String)>,
    /// What each style is called in the file, by its number and name here.
    pub(crate) names: Vec<(u8, String, Arc<InFile>)>,
    /// The language that all text has which says nothing else.
    pub(crate) language: Option<String>,
    /// The margins of the page, those between columns being half of what is between two, and those that most of the
    /// text had when the file was read.
    pub(crate) margins: Option<([i32; 2], [Twips; 2])>,
    pub(crate) page: Page,
    /// How far tab stops are apart where a paragraph has none of its own, if there are any.
    pub(crate) default_tab: Option<i32>,
    /// Whether no first or last line of a paragraph stands alone on a page.
    pub(crate) widow_control: bool,
    /// Where tab stops are and how wide indents are, in twips, where a document has quarters of a point. The most
    /// frequent are first.
    pub(crate) places: Vec<i32>,
    /// The line spacing that the file has, where a document has points and quarters of them: by the numbers of the styles
    /// that have it, and that of text, which is the most often used first, by 0.
    pub(crate) lines: Vec<(u8, Lines)>,
    /// The styles, by number and name, that keep a paragraph with the next one, keep all of it on one page or begin a
    /// page, which WriteNow's styles cannot.
    pub(crate) keeps: Vec<(u8, String, [bool; 3])>,
    /// What the styles say besides that shows nowhere, by number and name.
    pub(crate) unseen: Vec<(u8, String, Arc<Unseen>)>,
    /// What the file says of a font that helps a program to find another one where it is missing.
    pub(crate) fonts: Vec<(String, String)>,
    /// The files that pictures were made of, by what QuickDraw picture each became: of a PNG file that has fewer
    /// colours, more pixels or lets through what is behind it.
    pub(crate) pictures: Vec<MadeOf>,
    pub(crate) settings: Settings,
    pub(crate) properties: Properties,
}

/// A QuickDraw picture, and the file that it was made of.
pub(crate) type MadeOf = (Arc<[u8]>, Arc<[u8]>);

/// Line spacing in a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Lines {
    /// As many times what a line needs, 240 to one.
    Times(i32),
    /// In twips, at least, or exactly if it is less than 0.
    Twips(i32),
}

/// How a file of Word names a style. Names here have 31 characters, and no two of them are the same but for their
/// capitals.
#[derive(Clone, Debug)]
pub(crate) struct InFile {
    pub(crate) id: String,
    pub(crate) name: String,
    /// Its name here, where WriteThen once gave it another one of Word's.
    pub(crate) alias: bool,
    /// Somebody made it, and it is none of Word's own.
    pub(crate) custom: bool,
    /// Whether and where Word shows it in its lists of styles, in the words of the file.
    pub(crate) listed: String,
}

/// The page as the file has it, in twips, where a document has points and lines.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Page {
    pub(crate) size: [i32; 2],
    /// The margins at the top and at the bottom, and how far the header and the footer are from the paper's edge, which
    /// empty lines keep them from here.
    pub(crate) margins: Option<[[i32; 2]; 2]>,
    /// Which tray of the printer the paper of the first page comes from, and that of the others.
    pub(crate) trays: [Option<u16>; 2],
    pub(crate) grid: Option<Grid>,
}

/// The grid that the lines of Chinese, Japanese and Korean pages stand on, and their letters too: its kind, how far its
/// lines are apart in twips, and what is added to the width of letters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Grid {
    pub(crate) kind: &'static str,
    pub(crate) says: [Option<i32>; 2],
}

impl Grid {
    /// None for the one without a kind, which every new document has and which does nothing.
    pub(crate) fn of(kind: Option<&str>, says: [Option<&str>; 2]) -> Option<Grid> {
        let kind = ["lines", "linesAndChars", "snapToChars"].into_iter().find(|known| kind == Some(known))?;
        Some(Grid { kind, says: says.map(|n| n?.parse().ok()) })
    }
}

/// What of the settings goes back as it is, by its place among the others: at their start, and before and behind the
/// room between tab stops.
#[derive(Clone, Debug, Default)]
pub(crate) struct Settings {
    pub(crate) first: String,
    pub(crate) before: String,
    pub(crate) behind: String,
    /// How an older Word set lines, and what newer ones do.
    pub(crate) compat: String,
    pub(crate) newer: String,
    /// The Word that the document is laid out for, as the file says it: 15 is 2013 and all after it, and 0 stands for a
    /// file without a word on it, which is one for 2007.
    pub(crate) mode: Option<u8>,
}

impl Settings {
    /// The sides of tables stand out by the room in their cells, as before Word 2013.
    pub(crate) fn has_old_tables(&self) -> bool {
        self.mode.is_some_and(|mode| mode < 15)
    }
}

/// What File ▸ Properties shows in Word.
#[derive(Clone, Debug, Default)]
pub(crate) struct Properties {
    /// The names as in the file, "dc:title", and what they say.
    pub(crate) core: Vec<(&'static str, String)>,
    pub(crate) company: Vec<(&'static str, String)>,
    /// Those that somebody gave names: name, kind and what they say.
    pub(crate) own: Vec<(String, String, String)>,
    /// How confidential it is, in the words of the office it comes from: what each of its labels says.
    pub(crate) labels: Vec<Vec<(&'static str, String)>>,
}
