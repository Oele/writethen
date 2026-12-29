//! The files a .docx consists of, and what belongs to what (ECMA-376 part 2, and part 1, 11).

use std::cell::Cell;
use std::collections::{HashMap, HashSet};

use super::{Refusal, lists};
use crate::docx::xml::{Event, Ns, Xml, decode};
use crate::docx::zip::{Zip, is_zip, plain_name};

/// The headers and footers that are read.
const MOST_BANDS: usize = 2000;
/// The fonts whose looks are kept.
const MOST_FONTS: usize = 1000;

/// A file that has to do with Word, by what is in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Docx,
    /// A document of today's Office that needs a password.
    Locked,
    /// .doc, of Word 97 to 2003 or older.
    OldWord,
}

/// What kind of Word's documents a file is; None if none.
pub fn kind(data: &[u8]) -> Option<Kind> {
    if is_zip(data) {
        let zip = Zip::open(data)?;
        // Its parts have these names in the files of every program, though they need not.
        let types = || Some(decode(&zip.part("[content_types].xml")?.bytes).contains("wordprocessingml"));
        let word = zip.names().any(|n| n == "word/document.xml") || types() == Some(true);
        return word.then_some(Kind::Docx);
    }
    // A file with files in it, each with an entry of 128 bytes that begins with its name.
    if data.starts_with(b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1") {
        let has = |name: &str| {
            let name: Vec<u8> = name.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect();
            data.as_chunks::<128>().0.iter().any(|entry| entry.starts_with(&name))
        };
        return match (has("EncryptedPackage"), has("WordDocument")) {
            (true, _) => Some(Kind::Locked),
            (_, true) => Some(Kind::OldWord),
            _ => None,
        };
    }
    // Word for Windows 1 and 2, for DOS, and for the Macintosh 3 to 5.
    let old: [&[u8]; 5] = [b"\x9b\xa5", b"\xdb\xa5", b"\x31\xbe\x00\x00", b"\xfe\x34\x00", b"\xfe\x37\x00"];
    old.iter().any(|begins| data.starts_with(begins)).then_some(Kind::OldWord)
}

/// What a part says of another: `id` stands for it.
#[derive(Debug)]
struct Relation {
    id: String,
    /// The last word of its type: `styles`, `header`, `image`.
    kind: String,
    /// The name of a part, or an address outside the file.
    target: String,
    outside: bool,
}

/// A part and what it names.
#[derive(Debug, Default)]
pub(super) struct Text {
    pub(super) text: String,
    relations: Vec<Relation>,
}

impl Text {
    /// The name of the part that a name stands for.
    pub(super) fn inside(&self, id: &str) -> Option<String> {
        self.relations.iter().find(|r| r.id == id && !r.outside).map(|r| r.target.clone())
    }

    /// The address outside the file that a name stands for.
    pub(super) fn outside(&self, id: &str) -> Option<&str> {
        self.relations.iter().find(|r| r.id == id && r.outside).map(|r| r.target.as_str())
    }
}

pub(super) struct Package<'d> {
    zip: Zip<'d>,
    pub(super) document: Text,
    pub(super) styles: String,
    pub(super) numbering: String,
    pub(super) settings: String,
    pub(super) footnotes: Text,
    pub(super) endnotes: Text,
    /// Headers and footers by the names that the sections have for them.
    pub(super) bands: HashMap<String, Text>,
    theme: String,
    fonts: String,
    /// What is said of the document as a whole: by all programs alike, by Word, by names that somebody chose, and by the
    /// office that says how confidential it is.
    pub(super) properties: [String; 4],
    /// WriteThen wrote it, and nothing else since.
    pub(super) ours: bool,
    /// Something was not there, or not whole.
    pub(super) damaged: Cell<bool>,
}

impl<'d> Package<'d> {
    /// What is in a part, as far as it can be read.
    pub(super) fn part(&self, name: &str) -> Option<Vec<u8>> {
        self.zip.part(name).map(|part| part.bytes)
    }

    /// Whether there is a part whose name begins so, and that is not kept (`kept.rs`) or only a mark that Word's
    /// newest versions put into a file, with nothing in it.
    pub(super) fn has_part_in(&self, folder: &str) -> bool {
        const KNOWN: [&str; 2] = ["docmetadata/labelinfo.xml", "docmetadata/docmark.xml"];
        self.zip
            .names()
            .any(|name| name.starts_with(folder) && !name.ends_with('/') && !KNOWN.contains(&name))
    }

    pub(super) fn text(&self, name: &str) -> Option<String> {
        self.part(name).map(|bytes| decode(&bytes).into_owned())
    }

    pub(super) fn open(data: &'d [u8]) -> Result<Package<'d>, Refusal> {
        let zip = Zip::open(data).ok_or(Refusal::Damaged)?;
        if zip.is_locked() {
            return Err(Refusal::Locked);
        }
        let damaged = Cell::new(zip.mended);
        let read = |name: &str| -> Option<String> {
            let part = zip.part(name)?;
            if !part.whole {
                damaged.set(true);
            }
            Some(decode(&part.bytes).into_owned())
        };
        let relations = |name: &str| -> Vec<Relation> {
            let (folder, file) = name.rsplit_once('/').unwrap_or(("", name));
            let text = read(&format!("{folder}/_rels/{file}.rels")).unwrap_or_default();
            relations(&text, folder)
        };
        let of_all = relations("");
        let find = |kind: &str| of_all.iter().find(|r| r.kind == kind).map(|r| r.target.clone());
        let main = find("officeDocument").filter(|name| zip.has(name));
        let main = main.unwrap_or_else(|| "word/document.xml".to_owned());
        let document = Text { text: read(&main).ok_or(Refusal::Damaged)?, relations: relations(&main) };
        if !is_text(&document.text) {
            return Err(if damaged.get() { Refusal::Damaged } else { Refusal::NoText });
        }
        let named = |kind: &str| document.relations.iter().find(|r| r.kind == kind && !r.outside);
        // Without the list of what belongs to what, Word's own names for them.
        let folder = main.rsplit_once('/').map_or("", |(folder, _)| folder);
        let part =
            |kind: &str| named(kind).map_or_else(|| format!("{folder}/{kind}.xml"), |r| r.target.clone());
        let whole = |kind: &str| read(&part(kind)).unwrap_or_default();
        let with_names =
            |name: &str| Text { text: read(name).unwrap_or_default(), relations: relations(name) };
        let bands = document.relations.iter().filter(|r| matches!(r.kind.as_str(), "header" | "footer"));
        damaged.set(damaged.get() || bands.clone().count() > MOST_BANDS);
        let bands = bands.take(MOST_BANDS).map(|r| (r.id.clone(), with_names(&r.target))).collect();
        let properties =
            ["core-properties", "extended-properties", "custom-properties", "classificationlabels"]
                .map(|kind| find(kind).and_then(|name| read(&name)).unwrap_or_default());
        Ok(Package {
            styles: whole("styles"),
            numbering: whole("numbering"),
            settings: whole("settings"),
            theme: whole("theme"),
            fonts: whole("fontTable"),
            footnotes: with_names(&part("footnotes")),
            endnotes: with_names(&part("endnotes")),
            bands,
            ours: properties[1].contains(&format!("<Application>{}</Application>", crate::docx::PROGRAM)),
            properties,
            document,
            damaged,
            zip,
        })
    }

    /// The fonts for headings and for text in the file's theme.
    pub(super) fn theme(&self) -> [Option<String>; 2] {
        let mut fonts = [None, None];
        let mut xml = Xml::new(&self.theme);
        let mut which = None;
        while let Some(event) = xml.next() {
            let Event::Start(e) = event else { continue };
            match e.name {
                "majorFont" => which = Some(0),
                "minorFont" => which = Some(1),
                "latin" => {
                    if let (Some(at), Some(name)) =
                        (which.take(), e.get("typeface").or(e.get_in(Ns::None, "typeface")))
                    {
                        fonts[at] = Some(name.to_owned()).filter(|n| !n.is_empty());
                    }
                }
                _ => {}
            }
        }
        fonts
    }

    /// The same for Chinese, Japanese and Korean letters: one for all of them, or the one for the writing that the
    /// settings name.
    pub(super) fn east_asian_theme(&self) -> [Option<String>; 2] {
        let mut writing = None;
        let mut xml = Xml::new(&self.settings);
        while let Some(event) = xml.next() {
            let Event::Start(e) = event else { continue };
            if e.is(Ns::W, "themeFontLang") {
                writing = match e.get("eastAsia").unwrap_or_default().to_ascii_lowercase().as_str() {
                    "zh-tw" | "zh-hk" | "zh-mo" => Some("Hant"),
                    of if of.starts_with("zh") => Some("Hans"),
                    of if of.starts_with("ja") => Some("Jpan"),
                    of if of.starts_with("ko") => Some("Hang"),
                    _ => None,
                };
                break;
            }
        }
        let mut fonts = [None, None];
        let mut xml = Xml::new(&self.theme);
        let mut which = None;
        while let Some(event) = xml.next() {
            let Event::Start(e) = event else { continue };
            let of = |name: &'static str| e.get(name).or(e.get_in(Ns::None, name));
            match e.name {
                "majorFont" => which = Some(0),
                "minorFont" => which = Some(1),
                "ea" | "font" => {
                    let is_it = e.name == "ea" || writing.is_some() && of("script") == writing;
                    if let (Some(at), Some(name), true) =
                        (which, of("typeface").filter(|n| !n.is_empty()), is_it)
                    {
                        fonts[at].get_or_insert_with(|| name.to_owned());
                    }
                }
                _ => {}
            }
        }
        fonts
    }

    /// Whether any text in it has Chinese, Japanese or Korean letters.
    pub(super) fn has_east_asian(&self) -> bool {
        let is_one = |c: char| {
            matches!(c, '\u{1100}'..='\u{11ff}' | '\u{2e80}'..='\u{a4cf}' | '\u{a960}'..='\u{a97f}'
                | '\u{ac00}'..='\u{d7ff}' | '\u{f900}'..='\u{faff}' | '\u{fe30}'..='\u{fe4f}'
                | '\u{ff00}'..='\u{ffef}' | '\u{1b000}'..='\u{1b16f}' | '\u{20000}'..='\u{3ffff}')
        };
        let parts = [&self.document, &self.footnotes, &self.endnotes].into_iter().chain(self.bands.values());
        parts.into_iter().any(|part| part.text.chars().any(is_one))
    }

    /// The fonts that have signs in the place of letters.
    pub(super) fn sign_fonts(&self) -> HashSet<String> {
        let mut fonts = HashSet::new();
        let mut xml = Xml::new(&self.fonts);
        while let Some(event) = xml.next() {
            let Event::Start(e) = event else { continue };
            if e.is(Ns::W, "font") {
                let node = xml.node(e);
                let set = node.child("charset").and_then(|n| n.val());
                if let (Some("02" | "2"), Some(name)) = (set, node.get("name")) {
                    fonts.insert(name.to_owned());
                }
            }
        }
        fonts
    }

    /// What the file says of each font for a program that has not got it: whether it has serifs, whether all of its
    /// letters are as wide and which other one is like it.
    pub(super) fn looks_of_fonts(&self) -> Vec<(String, String)> {
        const LOOKS: [&str; 7] = ["altName", "panose1", "charset", "family", "notTrueType", "pitch", "sig"];
        let mut fonts: Vec<(String, String)> = Vec::new();
        let mut xml = Xml::new(&self.fonts);
        while let Some(event) = xml.next() {
            let Event::Start(e) = event else { continue };
            if e.is(Ns::W, "font") {
                if fonts.len() == MOST_FONTS {
                    break;
                }
                fonts.push((e.get("name").unwrap_or_default().to_owned(), String::new()));
            } else if e.ns == Ns::W
                && LOOKS.contains(&e.name)
                && let Some((_, looks)) = fonts.last_mut().filter(|(_, looks)| looks.len() < 1000)
            {
                lists::element(&e, &[], looks);
            }
        }
        fonts.retain(|(_, looks)| !looks.is_empty());
        fonts
    }

    /// The language of the text, as `en-GB`: the first that the styles name is that of all of it.
    pub(super) fn language(&self) -> String {
        let mut xml = Xml::new(&self.styles);
        while let Some(event) = xml.next() {
            if let Event::Start(e) = event
                && e.is(Ns::W, "lang")
                && let Some(language) = e.val()
            {
                return language.trim().to_owned();
            }
        }
        String::new()
    }
}

/// Whether the main part is Word's.
fn is_text(text: &str) -> bool {
    let mut xml = Xml::new(text);
    loop {
        match xml.next() {
            Some(Event::Start(e)) => {
                return e.is(Ns::W, "document") || e.ns == Ns::Other && e.name == "document";
            }
            None => return text.is_empty(),
            _ => {}
        }
    }
}

fn relations(text: &str, folder: &str) -> Vec<Relation> {
    let mut out = Vec::new();
    let mut xml = Xml::new(text);
    while let Some(event) = xml.next() {
        let Event::Start(e) = event else { continue };
        let (Some(id), Some(kind), Some(target)) = (e.get("Id"), e.get("Type"), e.get("Target")) else {
            continue;
        };
        let outside = e.get("TargetMode") == Some("External");
        out.push(Relation {
            id: id.to_owned(),
            kind: kind.rsplit('/').next().unwrap_or_default().to_owned(),
            target: if outside { target.to_owned() } else { from_folder(folder, target) },
            outside,
        });
    }
    out
}

/// The name of a part that another one in this folder names.
fn from_folder(folder: &str, target: &str) -> String {
    let mut path: Vec<&str> = if target.starts_with('/') {
        Vec::new()
    } else {
        folder.split('/').filter(|p| !p.is_empty()).collect()
    };
    for step in target.split('/') {
        match step {
            "" | "." => {}
            ".." => _ = path.pop(),
            step => path.push(step),
        }
    }
    plain_name(&path.join("/"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert_eq!(from_folder("word", "styles.xml"), "word/styles.xml");
        assert_eq!(from_folder("word", "/word/Styles.xml"), "word/styles.xml");
        assert_eq!(from_folder("word", "../customXml/item1.xml"), "customxml/item1.xml");
        assert_eq!(from_folder("", "../../word/./document.xml"), "word/document.xml");
    }

    #[test]
    fn kinds() {
        let ole = |name: &str| {
            let mut file = b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1".to_vec();
            file.resize(1024, 0);
            file.extend(name.encode_utf16().flat_map(u16::to_le_bytes));
            file.resize(2048, 0);
            file
        };
        assert_eq!(kind(&ole("EncryptedPackage")), Some(Kind::Locked));
        assert_eq!(kind(&ole("WordDocument")), Some(Kind::OldWord));
        assert_eq!(kind(&ole("Workbook")), None);
        assert_eq!(kind(b"\xdb\xa5\x2d\x00"), Some(Kind::OldWord));
        assert_eq!(kind(b"PK\x03\x04"), None);
        assert_eq!(kind(b""), None);
    }
}
