//! Writing a document as .docx, Word's format of today (docs/docx.md).
//!
//! It is written from the published standard, ECMA-376 (the same as ISO/IEC 29500), in the Transitional form
//! that Word writes itself. Somebody is to go on with it in Word, so styles are styles under the names that
//! Word has for them, and a paragraph and its text say only what differs from their styles. Elements stand in
//! the order of the standard's schemas, on which Word insists. `docx_read.rs` reads it back the same but for
//! what its test names.

pub(crate) mod language;
mod links;
mod lists;
#[cfg(test)]
pub(crate) mod strict;
pub(crate) mod xml;
pub(crate) mod zip;

mod pictures;
mod properties;
mod styles;
mod tables;
mod written;

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write;
use std::rc::Rc;

use crate::document::{Break, Cell, Document, Paper, Paragraph, Run, Story, Table, special};
use crate::format::{
    Alignment, CharFormat, LineSpacing, ParaFormat, Room, TabKind, Underline, VerticalPosition,
};
use crate::graphic::Graphic;
use crate::layout::{self, Metrics};
use crate::mac_roman;
use crate::of_word::{OfWord, Unseen};
use crate::rtf::{BELOW_BAND, COLUMN_MARGIN, FILLER, MARGIN, Pngs, room_beside_tables};
use crate::rtf_read::{BLANK, blanks, quarter, rooms_of_word};
use crate::sections::{self, Section, has_facing_pages};
use crate::style;
use crate::units::Twips;
use language::Languages;
use lists::Numbers;
use pictures::Media;
pub(crate) use pictures::{ORIGINAL, POINT, ending};
use styles::{Height, Styles};
pub(crate) use styles::{OWN_STYLES, number};
pub(crate) use tables::{BESIDE_TEXT, OWN_ROOM};
pub use written::Written;
use xml::escape;
use zip::ZipWriter;

/// The name of the program that a file has in it.
pub(crate) const PROGRAM: &str = "WriteThen";
/// The colour of an underline that WriteNow has in grey, single or thick.
pub(crate) const GRAY: &str = "808080";
/// Word's largest measure, 22 inches: its largest paper, and as far as a tab stop can be. Default tab stops
/// this far apart are none.
const FARTHEST: i32 = 31_680;
/// How many stretches of text beside a raised one are looked at for the size of the text around it.
const BESIDE: usize = 8;

/// Stands for a line break in a paragraph that is put together for the file.
const LINE: char = '\u{2028}';
const HEAD: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n";
const SPACES: &str = "xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\" \
                      xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" \
                      xmlns:wp=\"http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing\"";
const OFFICE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/";
const WORD_TYPE: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml.";

/// Writes `doc` as .docx. `metrics` tell which tab stop a tab with a leader goes to.
pub fn to_docx(doc: &Document, metrics: &dyn Metrics) -> Vec<u8> {
    to_docx_with(doc, metrics, &|_| None).bytes
}

/// The same for [`crate::of_word::copy`], which reads it without a shell that decodes images.
pub(crate) fn to_docx_whole(doc: &Document, metrics: &dyn Metrics) -> Vec<u8> {
    written(doc, metrics, &|_| None, true).bytes
}

/// The same with the PNG files that `png` has of the pictures. No program of today shows one without.
pub fn to_docx_with(doc: &Document, metrics: &dyn Metrics, png: Pngs) -> Written {
    written(doc, metrics, png, false)
}

fn written(doc: &Document, metrics: &dyn Metrics, png: Pngs, whole: bool) -> Written {
    let of_page = of_page(doc);
    let origin = Edges::of(doc, of_page);
    let margins = margins_of_word(doc, metrics);
    let mut w = Writer {
        doc,
        metrics,
        origin,
        of_page,
        styles: Styles::new(doc, metrics, origin, margins.map(|[_, edges]| edges)),
        part: Part::default(),
        parts: Vec::new(),
        notes: Part::default(),
        in_body: true,
        count: 0,
        sections: sections::sections(doc, metrics).into_iter().map(Rc::new).collect(),
        section: String::new(),
        below_footer: 0,
        margins,
        has_far_stops: doc.stories().any(|story| has_far_stops(story, origin)),
        media: Media::new(doc, png, whole),
        languages: Languages::new(doc),
        numbers: Numbers::new(doc),
        own: has_own(doc),
    };
    w.document();
    let Writer {
        styles, mut parts, part: mut document, notes, count, media, languages, numbers, own, ..
    } = w;
    let whole = |text: String| Part { text, ..Part::default() };
    parts.push(("styles.xml".to_owned(), "styles", whole(styles.part(doc, languages.main(), &numbers))));
    parts.push(("settings.xml".to_owned(), "settings", whole(settings(doc, count > 0, origin))));
    parts.push(("fontTable.xml".to_owned(), "fontTable", whole(fonts(doc))));
    if let Some(numbers) = numbers.part(&styles) {
        parts.push(("numbering.xml".to_owned(), "numbering", whole(numbers)));
    }
    if count > 0 {
        parts.push(("footnotes.xml".to_owned(), "footnotes", notes));
    }

    let mut types = String::from(HEAD);
    types.push_str(
        "<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">\
         <Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\
         <Default Extension=\"xml\" ContentType=\"application/xml\"/>",
    );
    for (ending, kind) in media.types() {
        write!(types, "<Default Extension=\"{ending}\" ContentType=\"{kind}\"/>").unwrap();
    }
    write!(types, "<Override PartName=\"/word/document.xml\" ContentType=\"{WORD_TYPE}document.main+xml\"/>")
        .unwrap();
    for (name, kind, _) in &parts {
        write!(types, "<Override PartName=\"/word/{name}\" ContentType=\"{WORD_TYPE}{kind}+xml\"/>").unwrap();
        document.relations.add(kind, name);
    }
    let mut root = Relations::default();
    root.add("officeDocument", "word/document.xml");
    let said = properties::parts(doc.word.as_ref().map(|word| &word.properties));
    for part in &said {
        let (name, content) = (part.name, part.content);
        write!(types, "<Override PartName=\"/{name}\" ContentType=\"{content}\"/>").unwrap();
        root.add(part.kind, name);
    }
    types.push_str("</Types>");

    let mut zip = ZipWriter::default();
    zip.add("[Content_Types].xml", types.as_bytes());
    zip.add("_rels/.rels", root.part().as_bytes());
    said.iter().for_each(|part| zip.add(part.name, part.text.as_bytes()));
    parts.insert(0, ("document.xml".to_owned(), "document.main", document));
    for (name, _, part) in parts {
        if !part.relations.0.is_empty() {
            zip.add(&format!("word/_rels/{name}.rels"), part.relations.part().as_bytes());
        }
        zip.add(&format!("word/{name}"), with_own_words(part.text).as_bytes());
    }
    for (name, data) in media.files() {
        zip.add(&format!("word/{name}"), data);
    }
    let is_large = |side: i32| side > FARTHEST;
    let too_large = paper_size(&doc.paper).into_iter().any(is_large);
    Written { bytes: zip.finish(), unseen: media.unseen, too_large, own }
}

/// Whether a document has what only WriteThen's own files hold, of Page Setup and of the notes.
fn has_own(doc: &Document) -> bool {
    let Paper { wrap, scale, ruler, .. } = Paper::LETTER;
    let paper = &doc.paper;
    (paper.wrap, paper.scale, paper.ruler) != (wrap, scale, ruler) || !doc.numbering.auto_notes
}

/// Whether the tabs of a paragraph are filled in a way that only WriteThen has: Word has four signs for it, and a tab
/// stop has one of them for all tabs that end there.
fn has_own_leaders(tabs: &[(Option<Twips>, Option<char>)]) -> bool {
    let is_own = |(stop, leader): &(Option<Twips>, Option<char>)| {
        leader.is_some_and(|c| stop.is_none() || !matches!(c, '.' | '-' | '_' | '·'))
            || stop.is_some() && tabs.iter().any(|(s, l)| s == stop && l != leader)
    };
    tabs.iter().any(is_own)
}

/// Where a paragraph is measured from.
#[derive(Clone, Copy)]
struct Edges<'a> {
    left: Twips,
    right: Twips,
    /// How wide the page's column is; none in a cell.
    column: Option<Twips>,
    /// The same as they are in the document's Word file, and the places that are in it (`WordFile::places`).
    exact: [i32; 2],
    places: &'a [i32],
    /// Behind the last of its own tab stops there are more of them, as Word has them by itself: from here on, and so
    /// far apart.
    every: Option<(i32, i32)>,
}

/// Where one in a cell is measured from: its edges.
const IN_CELL: Edges<'static> =
    Edges { left: Twips(0), right: Twips(0), column: None, exact: [0; 2], places: &[], every: None };

impl<'a> Edges<'a> {
    fn of(doc: &'a Document, of_page: [i32; 2]) -> Edges<'a> {
        let [left, right] = of_page.map(quarter);
        let every = doc.word.as_ref().and_then(|word| word.default_tab).map(|every| (of_page[0], every));
        let width = doc.paper.column_width();
        let edges = Edges { left, right, column: Some(width), exact: of_page, places: places(doc), every };
        let ends = |p: &Paragraph| {
            let ends = |cell: &Cell| {
                // One of WriteThen's own has all its tab stops said, but Word has more behind them.
                let every = every.map(|(_, every)| (0, every));
                let edges = if cell.of_word.is_some() {
                    edges.in_cell(doc, cell)
                } else {
                    Edges { every, ..IN_CELL }
                };
                let width = crate::table::text_width(cell);
                cell.story.paragraphs.iter().all(|p| edges.ends(p, width))
            };
            edges.ends(p, width) && p.table_before.iter().flat_map(|table| &table.cells).all(ends)
        };
        let notes = doc.footnotes.iter().chain(&doc.headers).chain(&doc.footers);
        let all = [&doc.body].into_iter().chain(notes).flat_map(|story| &story.paragraphs).all(ends);
        Edges { every: every.filter(|_| all), ..edges }
    }

    /// Those in a cell of a story with these.
    fn in_cell(self, doc: &'a Document, cell: &Cell) -> Edges<'a> {
        let Some(of_word) = &cell.of_word else { return IN_CELL };
        let [_, _, _, room] = of_word.table.room;
        let room = (room - OWN_ROOM[2]).clamp(0, 2000);
        let every = self.every.map(|(_, every)| (room, every));
        let [left, right] = [quarter(room); 2];
        Edges { left, right, column: None, exact: [room; 2], places: places(doc), every }
    }

    /// A place as far as this from another one, as the file had it if that is the same but for the rounding.
    fn place(self, from: i32, far: Twips) -> i32 {
        let same = |at: &&i32| quarter(from.saturating_add(**at)) - quarter(from) == far;
        let known = self.places.iter().filter(|_| far != Twips(0)).find(same);
        known.copied().unwrap_or(far.0).clamp(-FARTHEST, FARTHEST)
    }

    /// Whether no tab of a paragraph, whose lines are at most this wide, finds a tab stop in Word that it has not
    /// here.
    fn ends(self, p: &Paragraph, width: Twips) -> bool {
        let last =
            p.format.tabs.last().map_or(p.format.left_margin, |t| t.position).max(p.format.left_margin);
        !p.text().contains('\t') || self.next(last).is_none_or(|next| next > width - p.format.right_margin)
    }

    /// The first of Word's own tab stops behind a place.
    fn next(self, after: Twips) -> Option<Twips> {
        // A place is rounded.
        let next = |(from, every): (i32, i32)| from + ((after.0 - from + 2).div_euclid(every) + 1) * every;
        self.every.map(next).map(quarter)
    }

    /// How many of a paragraph's tab stops are its own.
    fn own_tabs(self, f: &ParaFormat) -> usize {
        let is_own = |&i: &usize| {
            let before = i.checked_sub(1).map_or(f.left_margin, |i| f.tabs[i].position.max(f.left_margin));
            f.tabs[i].kind != TabKind::Left || self.next(before) != Some(f.tabs[i].position)
        };
        (0..f.tabs.len()).rev().find(is_own).map_or(0, |last| last + 1)
    }
}

/// The places of tab stops and indents in the document's Word file.
fn places(doc: &Document) -> &[i32] {
    doc.word.as_ref().map_or(&[], |word| &word.places)
}

/// The margins of the page in the file: those of the file that it was read from as long as the text has the same as
/// then.
fn of_page(doc: &Document) -> [i32; 2] {
    let now = margins(doc);
    let of_word = doc.word.as_ref().and_then(|word| word.margins);
    of_word.filter(|(_, then)| *then == now).map_or(now.map(|n| n.0), |(of_page, _)| of_page)
}

/// The margins that the page has in Word, which knows them for the page and not for each paragraph: those of most
/// paragraphs, so that these need no indents.
pub(crate) fn margins(doc: &Document) -> [Twips; 2] {
    if doc.paper.columns > 1 {
        return [COLUMN_MARGIN; 2];
    }
    let most = |of: fn(&ParaFormat) -> Twips| {
        let mut count: BTreeMap<Twips, usize> = BTreeMap::new();
        doc.body.paragraphs.iter().for_each(|p| *count.entry(of(&p.format)).or_default() += 1);
        // Of two that as many have it is the smaller one.
        let most = count.into_iter().rev().max_by_key(|&(_, n)| n);
        most.map_or(MARGIN, |(at, _)| at)
    };
    let edges = [most(|f| f.left_margin.min(f.first_line)), most(|f| f.right_margin)];
    let fit = edges[0] >= Twips(0) && edges[1] >= Twips(0);
    let room = doc.paper.column_width() - edges[0] - edges[1];
    if fit && room >= Twips::inches(1) { edges } else { [MARGIN; 2] }
}

/// A part that says at its start what the file's own words for WriteThen itself are, if it has any, so that other
/// programs pass them over. Without that they cannot read it at all. The same of the words of newer versions of Word.
fn with_own_words(text: String) -> String {
    let is_own = |(at, sign): (usize, &str)| {
        let name = &text[at + sign.len()..];
        name.trim_start_matches(|c: char| c.is_ascii_alphabetic()).starts_with("=\"")
    };
    let own = [
        ("o", ORIGINAL, text.match_indices(" o:").any(is_own)),
        ("w14", "http://schemas.microsoft.com/office/word/2010/wordml", text.contains("<w14:")),
    ];
    let own: Vec<_> = own.iter().filter(|(.., is_there)| *is_there).collect();
    if own.is_empty() {
        return text;
    }
    let names: Vec<_> = own.iter().map(|(name, ..)| *name).collect();
    let own: String = own.iter().map(|(name, space, _)| format!(" xmlns:{name}=\"{space}\"")).collect();
    let spaces = format!(
        "{SPACES} xmlns:mc=\"http://schemas.openxmlformats.org/markup-compatibility/2006\"{own} \
         mc:Ignorable=\"{}\"",
        names.join(" ")
    );
    text.replacen(SPACES, &spaces, 1)
}

/// How wide and high the paper is in Word: with its binding margins.
fn paper_size(paper: &Paper) -> [i32; 2] {
    let [inside, outside] = paper.binding.map(|b| b.0);
    [paper.width.0 + inside + outside, paper.height.0]
}

/// A length that a document has in points.
fn whole_points(twips: i32) -> i32 {
    (f64::from(twips) / 20.0).round() as i32 * 20
}

/// The margins of the document's Word file at the top and at the bottom, and how far its headers and footers are from
/// the paper's edge: as long as they lead to the room that there is here, and the empty lines that keep headers and
/// footers from the edge are all there.
fn margins_of_word(doc: &Document, metrics: &dyn Metrics) -> Option<[[i32; 2]; 2]> {
    let of_word = doc.word.as_ref()?.page.margins?;
    let [margins, edges] = of_word;
    if rooms_of_word(doc, margins, metrics) != [doc.paper.header, doc.paper.footer] {
        return None;
    }
    let mut bands = doc.headers.iter().map(|h| (h, false)).chain(doc.footers.iter().map(|f| (f, true)));
    bands.all(|(story, footer)| without_blanks(story, footer, edges).is_some()).then_some(of_word)
}

/// A header or a footer (true) without the empty lines between it and the paper's edge, if they are all there. One that
/// shows nothing gets none when it is read, and keeps those that it has since there was text in it.
fn without_blanks(story: &Story, footer: bool, edges: [i32; 2]) -> Option<&[Paragraph]> {
    let all = &story.paragraphs[..];
    if !story.shows() {
        return Some(all);
    }
    let count = blanks(edges[usize::from(footer)]);
    let rest = all.len().checked_sub(count).filter(|&rest| rest > 0)?;
    let (blanks, rest) = if footer { (&all[rest..], &all[..rest]) } else { all.split_at(count) };
    let is_blank = |p: &Paragraph| {
        p.text().is_empty()
            && p.table_before.is_none()
            && p.format.line_spacing == LineSpacing::Fixed(BLANK)
            && p.format.alignment == Alignment::Center
            && p.format.room == Room::default()
    };
    blanks.iter().all(is_blank).then_some(rest)
}

/// What a part names: the others that belong to it.
#[derive(Default)]
struct Relations(Vec<Relation>, HashMap<(bool, String), usize>);

struct Relation {
    kind: String,
    target: String,
    outside: bool,
}

impl Relations {
    /// The name for a part that has this one as its `target`.
    fn add(&mut self, kind: &str, target: &str) -> String {
        self.name(kind, target, false)
    }

    /// The name for an address.
    fn outside(&mut self, kind: &str, target: &str) -> String {
        self.name(kind, target, true)
    }

    fn name(&mut self, kind: &str, target: &str, outside: bool) -> String {
        let next = self.0.len() + 1;
        let n = *self.1.entry((outside, target.to_owned())).or_insert(next);
        if n == next {
            self.0.push(Relation { kind: kind.to_owned(), target: target.to_owned(), outside });
        }
        format!("rId{n}")
    }

    fn part(&self) -> String {
        let mut out = String::from(HEAD);
        out.push_str(
            "<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">",
        );
        for (i, Relation { kind, target, outside }) in self.0.iter().enumerate() {
            // One of all packages, not only of Office's.
            let from = if kind.starts_with("http") { "" } else { OFFICE };
            write!(out, "<Relationship Id=\"rId{}\" Type=\"{from}{kind}\" Target=\"", i + 1).unwrap();
            escape(target, &mut out);
            out.push_str(if *outside { "\" TargetMode=\"External\"/>" } else { "\"/>" });
        }
        out.push_str("</Relationships>");
        out
    }
}

/// A part of the file while it is written, and what it names.
#[derive(Default)]
struct Part {
    text: String,
    relations: Relations,
}

fn settings(doc: &Document, has_notes: bool, origin: Edges) -> String {
    let mut out = format!("{HEAD}<w:settings {SPACES}>");
    let of_word = doc.word.as_ref().map(|word| word.settings.clone()).unwrap_or_default();
    out.push_str(&of_word.first);
    if doc.paper.fractional {
        out.push_str("<w:printFractionalCharacterWidth/>");
    }
    if doc.paper.alternate {
        out.push_str("<w:mirrorMargins/>");
    }
    out.push_str(&of_word.before);
    let every = origin.every.map_or(FARTHEST, |(_, every)| every);
    write!(out, "<w:defaultTabStop w:val=\"{every}\"/>").unwrap();
    out.push_str(&of_word.behind);
    if has_facing_pages(doc) {
        out.push_str("<w:evenAndOddHeaders/>");
    }
    if doc.numbering.first_note != 1 || has_notes {
        out.push_str("<w:footnotePr>");
        if doc.numbering.first_note != 1 {
            write!(out, "<w:numStart w:val=\"{}\"/>", doc.numbering.first_note).unwrap();
        }
        if has_notes {
            out.push_str("<w:footnote w:id=\"-1\"/><w:footnote w:id=\"0\"/>");
        }
        out.push_str("</w:footnotePr>");
    }
    // What WriteThen makes is laid out as Word 2013 and later do it.
    let mode = Some(of_word.mode.unwrap_or(15)).filter(|mode| *mode > 0);
    let mode = mode.map(|mode| compat_setting("compatibilityMode", &mode.to_string())).unwrap_or_default();
    write!(out, "<w:compat>{}{mode}{}</w:compat></w:settings>", of_word.compat, of_word.newer).unwrap();
    out
}

/// A setting that the standard has not, for how Word lays out the document.
pub(crate) fn compat_setting(name: &str, says: &str) -> String {
    let uri = "http://schemas.microsoft.com/office/word";
    format!("<w:compatSetting w:name=\"{name}\" w:uri=\"{uri}\" w:val=\"{says}\"/>")
}

/// The fonts, with what helps a program to find another one where a font is missing.
fn fonts(doc: &Document) -> String {
    let mut names: Vec<&str> = Vec::new();
    let stories = [&doc.body].into_iter().chain(&doc.headers).chain(&doc.footers).chain(&doc.footnotes);
    stories.for_each(|s| fonts_of(s, &mut names));
    names.extend(doc.styles.0.iter().flatten().map(|s| &*s.chars.font));
    names.sort_unstable();
    names.dedup();
    let mut out = format!("{HEAD}<w:fonts {SPACES}>");
    let of_word = doc.word.as_ref().map_or(&[][..], |word| &word.fonts);
    for name in names {
        out.push_str("<w:font w:name=\"");
        escape(name, &mut out);
        out.push_str("\">");
        if let Some((_, looks)) = of_word.iter().find(|(font, _)| font == name) {
            out.push_str(looks);
            out.push_str("</w:font>");
            continue;
        }
        // The old Mac's fonts, which other computers lack.
        let (set, family, pitch) = match name {
            "Symbol" | "Zapf Dingbats" => ("02", "auto", "variable"),
            "Geneva" | "Chicago" | "Helvetica" | "Avant Garde" | "Charcoal" => ("00", "swiss", "variable"),
            "New York" | "Times" | "Palatino" | "Bookman" | "New Century Schlbk" => {
                ("00", "roman", "variable")
            }
            "Monaco" | "Courier" => ("00", "modern", "fixed"),
            _ => ("", "", ""),
        };
        if !set.is_empty() {
            write!(
                out,
                "<w:charset w:val=\"{set}\"/><w:family w:val=\"{family}\"/><w:pitch w:val=\"{pitch}\"/>"
            )
            .unwrap();
        }
        out.push_str("</w:font>");
    }
    out.push_str("</w:fonts>");
    out
}

fn fonts_of<'a>(story: &'a Story, names: &mut Vec<&'a str>) {
    for p in &story.paragraphs {
        let new = p.runs().iter().map(|r| &r.format).chain(&p.mark);
        new.for_each(|f| {
            if names.last() != Some(&&*f.font) {
                names.push(&f.font);
            }
        });
        p.table_before.iter().flat_map(|t| &t.cells).for_each(|c| fonts_of(&c.story, names));
    }
}

struct Writer<'a> {
    doc: &'a Document,
    metrics: &'a dyn Metrics,
    /// What paragraph indents are given relative to, at the left and at the right: the margins of the page.
    origin: Edges<'a>,
    of_page: [i32; 2],
    styles: Styles<'a>,
    /// The part that is being written.
    part: Part,
    /// The others beside the main one, each with its name and its kind.
    parts: Vec<(String, &'static str, Part)>,
    /// The footnotes so far.
    notes: Part,
    /// The main text is being written, which alone has notes and sections.
    in_body: bool,
    /// How many notes there have been.
    count: usize,
    sections: Vec<Rc<Section>>,
    /// What the section that is being written is like. Word has it in the section's last paragraph.
    section: String,
    /// How far the text of the latest footer ends above the paper's end, in twips.
    below_footer: i32,
    /// The margins of the document's Word file at the top and at the bottom, and how far headers and footers are from
    /// the paper's edge there, if they hold still.
    margins: Option<[[i32; 2]; 2]>,
    /// Some of the file's tab stops are beyond the end of the lines.
    has_far_stops: bool,
    media: Media<'a>,
    languages: Languages,
    numbers: Numbers,
    /// There is what only WriteThen's own files hold.
    own: bool,
}

impl Writer<'_> {
    fn document(&mut self) {
        self.part.text = format!("{HEAD}<w:document {SPACES}><w:body>");
        self.notes.text = format!("{HEAD}<w:footnotes {SPACES}>");
        // The line between the text and its notes, and the longer one where a note goes on.
        for (id, kind) in [(-1, "separator"), (0, "continuationSeparator")] {
            write!(
                self.notes.text,
                "<w:footnote w:type=\"{kind}\" w:id=\"{id}\"><w:p><w:r><w:{kind}/></w:r></w:p></w:footnote>"
            )
            .unwrap();
        }
        let doc = self.doc;
        self.story(&doc.body, style::BODY);
        self.part.text.push_str(&self.section);
        self.part.text.push_str("</w:body></w:document>");
        self.notes.text.push_str("</w:footnotes>");
    }

    /// Begins a section.
    fn begin_section(&mut self, section: &Section, starts: Break) {
        let first = section.at == (0, false);
        let mut out = String::from("<w:sectPr>");
        for (band, kinds) in section.kinds(self.doc) {
            let id = self.band(band);
            let word = if band.0 { "footer" } else { "header" };
            for kind in kinds {
                write!(out, "<w:{word}Reference w:type=\"{kind}\" r:id=\"{id}\"/>").unwrap();
            }
        }
        if !first {
            let kind = match starts {
                Break::None => "continuous",
                Break::Page => "nextPage",
                Break::Column => "nextColumn",
            };
            write!(out, "<w:type w:val=\"{kind}\"/>").unwrap();
        }
        if let Some(below) = section.below_footer(self.doc, self.metrics) {
            self.below_footer = below.min(FARTHEST);
        }
        self.page(&mut out, first);
        if section.from_second.is_some() {
            out.push_str("<w:titlePg/>");
        }
        if let Some(grid) = self.doc.word.as_ref().and_then(|word| word.page.grid) {
            write!(out, "<w:docGrid w:type=\"{}\"", grid.kind).unwrap();
            for (name, says) in ["linePitch", "charSpace"].iter().zip(grid.says) {
                says.iter().for_each(|n| write!(out, " w:{name}=\"{n}\"").unwrap());
            }
            out.push_str("/>");
        }
        out.push_str("</w:sectPr>");
        self.section = out;
    }

    /// Writes a header or a footer as a part of its own, and gives the name that the text has for it.
    fn band(&mut self, (footer, n): sections::Band) -> String {
        let doc = self.doc;
        let (kind, root, own, story) = match footer {
            true => ("footer", "ftr", style::FOOTER, &doc.footers[n]),
            false => ("header", "hdr", style::HEADER, &doc.headers[n]),
        };
        let name = format!("{kind}{}.xml", n + 1);
        let around = std::mem::take(&mut self.part);
        let in_body = std::mem::replace(&mut self.in_body, false);
        self.part.text = format!("{HEAD}<w:{root} {SPACES}>");
        match self.margins.and_then(|[_, edges]| without_blanks(story, footer, edges)) {
            Some(paragraphs) => {
                self.story(&Story { paragraphs: paragraphs.to_vec().into() }, own);
            }
            None => self.story(story, own),
        }
        write!(self.part.text, "</w:{root}>").unwrap();
        self.in_body = in_body;
        let part = std::mem::replace(&mut self.part, around);
        let id = self.part.relations.add(kind, &name);
        self.parts.push((name, kind, part));
        id
    }

    /// Writes the next note, and gives its number in the file.
    fn note(&mut self) -> usize {
        let doc = self.doc;
        let n = self.count;
        self.count += 1;
        let around = std::mem::replace(&mut self.part, std::mem::take(&mut self.notes));
        let in_body = std::mem::replace(&mut self.in_body, false);
        write!(self.part.text, "<w:footnote w:id=\"{}\">", n + 1).unwrap();
        match doc.footnotes.get(n) {
            Some(story) => self.story(story, style::FOOTNOTE),
            None => self.part.text.push_str("<w:p/>"),
        }
        self.part.text.push_str("</w:footnote>");
        self.in_body = in_body;
        self.notes = std::mem::replace(&mut self.part, around);
        n + 1
    }

    /// What of the margin at the right binds the pages, where Word has no word for it.
    fn outer(&self) -> i32 {
        if self.doc.paper.columns > 1 { 0 } else { self.doc.paper.binding[1].0 }
    }

    /// The paper, its margins and how pages are numbered.
    fn page(&self, out: &mut String, first: bool) {
        let paper = &self.doc.paper;
        let [inside, outside] = paper.binding.map(|b| b.0);
        let of_word = self.doc.word.as_ref().map(|word| word.page).unwrap_or_default();
        let [width, height] = match paper_size(paper) {
            // Points there are, and Word has twentieths of them.
            size if of_word.size.map(whole_points) == size => of_word.size,
            size => size.map(|side| side.clamp(144, FARTHEST)),
        };
        write!(out, "<w:pgSz w:w=\"{width}\" w:h=\"{height}\"").unwrap();
        if width > height {
            out.push_str(" w:orient=\"landscape\"");
        }
        out.push_str("/>");
        // Of a page with columns the binding margins are a part of the margins; otherwise Word has one, at the
        // left.
        let gutter = if paper.columns > 1 { 0 } else { inside };
        let [left, right] = self.of_page;
        // Which part of the right one binds the pages is only for WriteThen itself.
        let mut own = match self.outer() {
            0 => String::new(),
            outer => format!(" o:outer=\"{outer}\""),
        };
        if self.margins.is_some() {
            own.push_str(" o:word=\"1\"");
        } else if self.has_far_stops {
            // These are WriteThen's own by now, and the tab stops are still Word's.
            own.push_str(" o:tabs=\"word\"");
        }
        let here = [paper.header, paper.footer].map(|room| (room.0 + BELOW_BAND).min(FARTHEST));
        let [[top, bottom], [header, footer]] = self.margins.unwrap_or([here, [0, self.below_footer]]);
        write!(
            out,
            "<w:pgMar w:top=\"{top}\" w:right=\"{}\" w:bottom=\"{bottom}\" w:left=\"{}\" w:header=\"{header}\" \
             w:footer=\"{footer}\" w:gutter=\"{gutter}\"{own}/>",
            right + outside,
            left + inside - gutter,
        )
        .unwrap();
        if of_word.trays != [None; 2] {
            out.push_str("<w:paperSrc");
            for (pages, tray) in ["first", "other"].iter().zip(of_word.trays) {
                if let Some(tray) = tray {
                    write!(out, " w:{pages}=\"{tray}\"").unwrap();
                }
            }
            out.push_str("/>");
        }
        if first && self.doc.numbering.first_page != 1 {
            write!(out, "<w:pgNumType w:start=\"{}\"/>", self.doc.numbering.first_page).unwrap();
        }
        if paper.columns > 1 {
            write!(out, "<w:cols w:num=\"{}\" w:space=\"{}\"/>", paper.columns, left + right).unwrap();
        }
    }

    /// The section that starts with a paragraph of the main text, or only with its text and not the table before it.
    fn section_at(&self, at: (usize, bool)) -> Option<Rc<Section>> {
        let found = self.sections.binary_search_by_key(&at, |section| section.at).ok()?;
        self.in_body.then(|| Rc::clone(&self.sections[found]))
    }

    /// The tables at a paragraph and at those behind it that are one in the document's Word file, where it is longer
    /// than a page. Between them are empty lines, if nobody has written there.
    fn parts_of_table<'a>(&self, story: &'a Story, i: usize) -> Vec<&'a Table> {
        let part = |i: usize| {
            let table = story.paragraphs.get(i)?.table_before.as_deref()?;
            let of_word = table.cells.first()?.of_word.as_deref()?;
            Some((table, of_word.table.number, of_word.part))
        };
        let mut tables: Vec<_> = story.paragraphs[i].table_before.as_deref().into_iter().collect();
        for (i, p) in (i..).zip(&story.paragraphs[i..]) {
            let in_between = [(i, true), (i + 1, false)].into_iter().all(|at| self.section_at(at).is_none())
                && p.text().is_empty()
                && story.paragraphs.get(i + 1).is_some_and(|next| next.break_before == Break::None);
            match (part(i), part(i + 1)) {
                (Some((_, one, n)), Some((table, other, next)))
                    if in_between && (one, n + 1) == (other, next) =>
                {
                    tables.push(table);
                }
                _ => break,
            }
        }
        tables
    }

    /// Writes a story's paragraphs. Those that name no style have `own`.
    fn story(&mut self, story: &Story, own: u8) {
        let mut within = 0;
        // Those that were written with one before them.
        let mut written = 0;
        for (i, p) in story.paragraphs.iter().enumerate() {
            if i < written {
                continue;
            }
            // It stands between two parts of a table.
            if within > 1 {
                within -= 1;
                continue;
            }
            let mut breaks = p.break_before;
            if let Some(section) = self.section_at((i, false)) {
                self.begin_section(&section, breaks);
                breaks = if i == 0 { breaks } else { Break::None };
            }
            // Before the first paragraph a page that is empty; a column break is a sign in the text.
            let before = match breaks {
                Break::None => "",
                Break::Page if i > 0 => "",
                Break::Page => "page",
                Break::Column => "column",
            };
            if !before.is_empty() {
                write!(self.part.text, "<w:p><w:r><w:br w:type=\"{before}\"/></w:r></w:p>").unwrap();
            }
            let mut on_new_page = breaks == Break::Page && i > 0;
            // The last part of a table that was written with the first.
            let is_written = std::mem::take(&mut within) == 1;
            if p.table_before.is_some() {
                if !is_written {
                    let tables = self.parts_of_table(story, i);
                    self.table(&tables, std::mem::take(&mut on_new_page));
                    if tables.len() > 1 {
                        within = tables.len() - 1;
                        continue;
                    }
                }
                if let Some(next) = self.section_at((i, true)) {
                    // A section ends with a paragraph, and here with one that hardly shows.
                    let section = std::mem::take(&mut self.section);
                    write!(
                        self.part.text,
                        "<w:p><w:pPr><w:spacing w:before=\"0\" w:after=\"0\" w:line=\"20\" \
                         w:lineRule=\"exact\"/><w:rPr><w:sz w:val=\"{FILLER}\"/></w:rPr>{section}</w:pPr></w:p>"
                    )
                    .unwrap();
                    self.begin_section(&next, Break::None);
                }
            }
            let starts_section = |i: usize| self.section_at((i, false)).is_some();
            let lines = self.lines(&story.paragraphs[i..], own, None, |n| starts_section(i + n));
            let last = i + lines.len() - 1;
            written = last + 1;
            let together =
                |i: usize| story.paragraphs.get(i + 1).is_some_and(|next| next.keep && !next.keep_anew);
            let [_, whole, starts] = keeps(p, together(i), on_new_page, i == 0);
            let [next, ..] = keeps(&story.paragraphs[last], together(last), false, false);
            let ends_section = starts_section(last + 1);
            let section = if ends_section { std::mem::take(&mut self.section) } else { String::new() };
            let room = Room { below: room_beside_tables(story, last).below, ..room_beside_tables(story, i) };
            self.paragraph(lines, room, own, None, [next, whole, starts], &section);
        }
    }

    /// The first of these paragraphs, and those behind it that are one with it in the document's Word file, where
    /// line breaks are between them: as long as all of them look as one does there.
    fn lines<'a>(
        &self,
        paragraphs: &'a [Paragraph],
        own: u8,
        cell: Option<(Twips, Edges<'_>)>,
        starts_section: impl Fn(usize) -> bool,
    ) -> &'a [Paragraph] {
        let goes_on = |(n, p): &(usize, &Paragraph)| {
            let has_label = |run: &Run| run.of_word.as_ref().is_some_and(|of| of.label.is_some());
            p.same_in_word
                && p.break_before == Break::None
                && p.table_before.is_none()
                && !(p.keep && p.keep_anew)
                && !p.runs().iter().any(has_label)
                && !starts_section(*n)
        };
        let more = paragraphs.iter().enumerate().skip(1).take_while(goes_on).count();
        let whole = |p: &Paragraph| p.keeps_in_word.map_or(p.keep, |[_, whole]| whole);
        let style =
            |p: &Paragraph| self.styles.number(if p.format.style == 0 { own } else { p.format.style }, own);
        let origin = cell.map_or(self.origin, |(_, edges)| edges);
        let ruler = |p: &Paragraph| {
            let spacing = self.styles.spacing(&p.format, tallest(p), style(p));
            Ruler { spacing, ..Ruler::of(p, &p.format, origin) }
        };
        let is_like = |n: usize| {
            let [before, p] = [&paragraphs[n - 1], &paragraphs[n]];
            let [one, mut other] = [ruler(&paragraphs[0]), ruler(p)];
            let level = other.first == 0 && other.room.above == Twips(0);
            (other.first, other.room.above, other.room.below) = (one.first, one.room.above, one.room.below);
            level
                && before.format.room.below == Twips(0)
                && one == other
                && (style(before), whole(before), &before.unseen) == (style(p), whole(p), &p.unseen)
        };
        let more = if more > 0 { (1..=more).take_while(|n| is_like(*n)).count() } else { 0 };
        &paragraphs[..=more]
    }

    /// Writes a paragraph, in a cell this wide or on the page, with line breaks between its `lines` if there are
    /// several. `keeps` are those of [`keeps`]; `room` is that above and below it; `section` is the section that ends
    /// with it.
    fn paragraph(
        &mut self,
        lines: &[Paragraph],
        room: Room,
        own: u8,
        cell: Option<(Twips, Edges<'_>)>,
        keeps: [Option<bool>; 3],
        section: &str,
    ) {
        let all;
        let p = match lines {
            [p] => p,
            _ => {
                all = in_one(lines);
                &all
            }
        };
        let n = self.styles.number(if p.format.style == 0 { own } else { p.format.style }, own);
        // A leader is a tab stop's, in a document a tab's own (LD1).
        let mut leaders = Vec::new();
        if lines.iter().any(|p| p.runs().iter().any(|r| r.leader.is_some())) {
            let width = cell.map_or(self.doc.paper.column_width(), |(width, _)| width);
            // The indent of the lines below the first one is not one of its own, and has no leader in Word.
            let own = |stop: &Twips| p.format.tabs.iter().any(|tab| tab.position == *stop);
            let mut tabs = Vec::new();
            for p in lines {
                let stops = layout::stops_in_word(p, self.metrics, width);
                tabs.extend(stops.into_iter().map(|(at, stop)| (stop.filter(own), p.leader_at(at))));
            }
            self.own |= has_own_leaders(&tabs);
            leaders.extend(tabs.into_iter().filter_map(|(stop, leader)| stop.zip(leader)));
        }
        self.part.text.push_str("<w:p>");
        let mut says = String::new();
        if n != style::BODY {
            write!(says, "<w:pStyle w:val=\"{}\"/>", self.styles.id(n)).unwrap();
        }
        keep_words(&mut says, keeps, self.styles.keeps(n));
        let nothing = Unseen::default();
        let unseen = lines[0].unseen.as_deref().unwrap_or(&nothing);
        says.push_str(unseen.at(Unseen::KEEPS));
        let item = self.numbers.item(p);
        says.push_str(&self.numbers.words(item.as_ref(), n, &self.styles));
        says.push_str(unseen.at(Unseen::NUMBER));
        let in_full = self.numbers.has_indents(item.as_ref(), n, &self.styles);
        let origin = match cell {
            Some((width, edges)) if leaders.is_empty() && edges.ends(p, width) => edges,
            Some((_, edges)) => Edges { every: None, ..edges },
            None if leaders.is_empty() => self.origin,
            None => Edges { every: None, ..self.origin },
        };
        let format = ParaFormat { room, ..p.format.clone() };
        let beyond =
            |at: i32| beyond(p, origin).filter(|(here, _)| *here == at).map_or(at, |(_, there)| there);
        let leaders = leaders.into_iter().map(|(at, c)| (origin.place(origin.exact[0], at - origin.left), c));
        let leaders: Vec<_> = leaders.map(|(at, c)| (beyond(at), c)).collect();
        let spacing = self.styles.spacing(&format, tallest(&lines[0]), n);
        let ruler = Ruler { spacing, ..Ruler::of(p, &format, origin) };
        paragraph_format(&mut says, &ruler, &leaders, self.styles.ruler(n), in_full, unseen);
        // The mark's own format, which an empty line is as high as and the next text may go on with.
        let of_item = item.as_ref().and_then(|item| item.mark.as_ref());
        if let Some(mark) = of_item.or(p.mark.as_ref()).or(p.runs().last().map(|r| &r.format)) {
            // LibreOffice raises all text of a paragraph whose mark is raised by so much. By name it does not. But of
            // an item it is the number that is raised, which nothing else tells.
            let is_raised = mark.vertical != VerticalPosition::Normal;
            let text = item.as_ref().map_or(p.text(), |item| &p.text()[item.end..]);
            let of_mark = match end_of_text(p).filter(|_| text.contains(is_written)) {
                Some(last) if is_raised && last.vertical == mark.vertical => {
                    self.styles.props(mark, n, Height::ByName)
                }
                Some(last) if is_raised && of_item.is_some() => {
                    let is_by_name = last.size == mark.size
                        && mark.vertical.shift().unsigned_abs() == raise_of(mark, self.metrics);
                    let height = if is_by_name { Height::ByName } else { Height::Differs };
                    self.styles.props(mark, n, height)
                }
                Some(_) => {
                    let level = CharFormat { vertical: VerticalPosition::Normal, ..mark.clone() };
                    self.styles.props(&level, n, Height::Differs)
                }
                None => self.styles.props(mark, n, Height::Differs),
            };
            if !of_mark.is_empty() {
                write!(says, "<w:rPr>{of_mark}</w:rPr>").unwrap();
            }
        }
        says.push_str(section);
        if !says.is_empty() {
            write!(self.part.text, "<w:pPr>{says}</w:pPr>").unwrap();
        }
        let known = language::of(p.text());
        let mut offset = 0;
        // The number of an item is Word's own.
        let from = item.map_or(0, |item| item.end);
        let within = links::within(p);
        let mut before = links::Within::default();
        for (i, run) in p.runs().iter().enumerate() {
            let text = &p.text()[offset..offset + run.len];
            offset += run.len;
            if run.len == 0 || offset <= from {
                continue;
            }
            // Of a page number, a date and a time it only says how they look.
            let mut now = within[i];
            let mut marker = text.chars();
            let is_marker = marker.next().is_some_and(special::is_field) && marker.next().is_none();
            let own = now.field.take_if(|_| is_marker).map(|field| field.instruction.as_str());
            now.go_on(before, &mut self.part.relations, &mut self.part.text);
            before = now;
            let language = self.languages.of_run(known, text, run.format.exact.language.as_deref());
            let by_name = self.is_raised_by_name(p, i);
            // The sign of a note is raised as Word's are, if it looks as WriteNow makes it.
            let sign = text.chars().find_map(|c| match c {
                special::FOOTNOTE_NUMBER => Some(style::FOOTNOTE_NUMBER),
                special::FOOTNOTE => Some(style::FOOTNOTE_REFERENCE),
                _ => None,
            });
            let height = match by_name {
                true if sign.is_some() => Height::Sign,
                true => Height::ByName,
                false => Height::Differs,
            };
            let with_language = |mut props: String| {
                language.into_iter().for_each(|name| styles::add_language(&mut props, name));
                props
            };
            let props = with_language(self.styles.props(&run.format, n, height));
            let sign = sign.and_then(|sign| self.styles.of_sign(&run.format, n, sign));
            let sign = sign.map(with_language);
            let props = [&props, sign.as_ref().unwrap_or(&props)];
            let description = run.of_word.as_ref().and_then(|of| of.description.as_deref());
            let graphic = run.graphic.as_deref().map(|graphic| (graphic, description));
            let tab = run.of_word.as_ref().and_then(|of| of.tab.as_ref());
            let tab = tab.filter(|tab| tab.stops == p.format.tabs).map(|tab| tab.says.as_str());
            self.run(text, &run.format, props.map(String::as_str), graphic, [own, tab]);
        }
        links::Within::default().go_on(before, &mut self.part.relations, &mut self.part.text);
        self.part.text.push_str("</w:p>");
    }

    /// Whether a run is raised or lowered as Superscript and Subscript do it, and as large as the text beside
    /// it: Word's own superscript, for which Word takes smaller letters. One that has smaller letters already
    /// is written as raised by so much.
    fn is_raised_by_name(&self, p: &Paragraph, run: usize) -> bool {
        let format = &p.runs()[run].format;
        let shift = format.vertical.shift();
        if shift == 0 || shift.unsigned_abs() != raise_of(format, self.metrics) {
            return false;
        }
        let level = |f: &&CharFormat| f.vertical == VerticalPosition::Normal;
        let beside = p.runs()[..run].iter().rev().take(BESIDE).map(|r| &r.format).find(level);
        let beside = beside.or_else(|| p.runs()[run..].iter().take(BESIDE).map(|r| &r.format).find(level));
        beside.is_none_or(|f| f.size == format.size)
    }

    /// Writes text in one format, or a picture with its description. The properties are those of text and of the signs
    /// of notes. What the file that the document came from says of it is the instruction of a field, and where a tab
    /// goes to.
    fn run(
        &mut self,
        text: &str,
        format: &CharFormat,
        props: [&str; 2],
        graphic: Option<(&Graphic, Option<&str>)>,
        [instruction, tab]: [Option<&str>; 2],
    ) {
        let [props, of_sign] = props.map(|props| match props {
            "" => String::new(),
            props => format!("<w:rPr>{props}</w:rPr>"),
        });
        let mut plain = String::new();
        let mut open = false;
        let begin = |out: &mut String, open: &mut bool| {
            if !std::mem::replace(open, true) {
                write!(out, "<w:r>{props}").unwrap();
            }
        };
        let flush = |out: &mut String, plain: &mut String| {
            if !plain.is_empty() {
                out.push_str("<w:t xml:space=\"preserve\">");
                escape(plain, out);
                out.push_str("</w:t>");
                plain.clear();
            }
        };
        for c in text.chars() {
            let field = match c {
                special::PAGE_NUMBER => "PAGE",
                special::DATE => "DATE",
                special::TIME => "TIME",
                _ => "",
            };
            if !field.is_empty() {
                flush(&mut self.part.text, &mut plain);
                if std::mem::take(&mut open) {
                    self.part.text.push_str("</w:r>");
                }
                // What it shows until Word looks.
                let shown = if c == special::PAGE_NUMBER { Some("1".into()) } else { self.metrics.field(c) };
                links::field(instruction.unwrap_or(field), &mut self.part.text);
                write!(self.part.text, "<w:r>{props}<w:t>").unwrap();
                escape(shown.as_deref().unwrap_or("?"), &mut self.part.text);
                self.part.text.push_str("</w:t></w:r></w:fldSimple>");
                continue;
            }
            let sign = match c {
                '\t' => tab.map_or("<w:tab/>".to_owned(), |says| format!("<w:ptab{says}/>")),
                LINE => "<w:br/>".to_owned(),
                special::SOFT_HYPHEN => "<w:softHyphen/>".to_owned(),
                '\u{2011}' => "<w:noBreakHyphen/>".to_owned(),
                special::FOOTNOTE_NUMBER => "<w:footnoteRef/>".to_owned(),
                special::FOOTNOTE if self.in_body => {
                    format!("<w:footnoteReference w:id=\"{}\"/>", self.note())
                }
                special::GRAPHIC => match graphic {
                    Some((graphic, description)) => {
                        self.media.drawing(graphic, description, &mut self.part.relations)
                    }
                    None => continue,
                },
                // Those that are nothing in Word.
                c if special::is_private(c) => continue,
                c => {
                    begin(&mut self.part.text, &mut open);
                    plain.push(mac_roman::shown_in(&format.font, c));
                    continue;
                }
            };
            // LibreOffice takes text in the run of a note's sign for the sign; Word gives each a run of its own.
            let alone = matches!(c, special::FOOTNOTE | special::FOOTNOTE_NUMBER | special::GRAPHIC);
            flush(&mut self.part.text, &mut plain);
            if alone && std::mem::take(&mut open) {
                self.part.text.push_str("</w:r>");
            }
            if alone {
                let props = if c == special::GRAPHIC { &props } else { &of_sign };
                write!(self.part.text, "<w:r>{props}{sign}</w:r>").unwrap();
            } else {
                begin(&mut self.part.text, &mut open);
                self.part.text.push_str(&sign);
            }
        }
        flush(&mut self.part.text, &mut plain);
        if open {
            self.part.text.push_str("</w:r>");
        }
    }
}

/// Paragraphs that are one in Word, with line breaks between them.
fn in_one(lines: &[Paragraph]) -> Paragraph {
    let mut pieces = Vec::new();
    for (i, p) in lines.iter().enumerate() {
        if let Some(before) = i.checked_sub(1).map(|i| &lines[i]) {
            let mark = before.mark.as_ref().unwrap_or_else(|| before.format_at(before.text().len()));
            // A link goes on over it.
            let beside = [before.runs().last(), p.runs().first()].map(|run| run?.of_word.as_ref());
            let of_word = OfWord::link_only(beside[0]).filter(|_| OfWord::is_same_link(beside[0], beside[1]));
            pieces.push((LINE.to_string(), mark.clone(), None, of_word));
        }
        let mut offset = 0;
        for run in p.runs().iter().filter(|run| run.len > 0) {
            let text = p.text()[offset..offset + run.len].to_owned();
            offset += run.len;
            pieces.push((text, run.format.clone(), run.graphic.clone(), run.of_word.clone()));
        }
    }
    let last = &lines[lines.len() - 1];
    let mark = last.mark.as_ref().unwrap_or_else(|| last.format_at(last.text().len()));
    Paragraph::from_word(pieces, mark.clone(), lines[0].format.clone())
}

/// The tallest format of a paragraph's text. What brings in a header is no text in Word, and a line without any is as
/// high as its mark.
fn tallest(p: &Paragraph) -> &CharFormat {
    let mut from = 0;
    let has_text = |run: &&Run| {
        from += run.len;
        let is_band = |c: char| matches!(c, special::HEADER | special::FOOTER);
        !p.text()[from - run.len..from].chars().all(is_band)
    };
    let formats = p.runs().iter().filter(has_text).map(|run| &run.format);
    formats.max_by_key(|f| f.half_points()).or(p.mark.as_ref()).unwrap_or_else(|| p.format_at(0))
}

/// How far the Style menu raises and lowers text in this format, in points (L9).
fn raise_of(format: &CharFormat, metrics: &dyn Metrics) -> u16 {
    let level = CharFormat { vertical: VerticalPosition::Normal, ..format.clone() };
    (metrics.vertical(&level).0 * 3.0 / 8.0).floor().clamp(1.0, 100.0) as u16
}

/// Whether a paragraph stays with the next one, is all on one page and starts one; None where its style may say it.
fn keeps(p: &Paragraph, together: bool, on_new_page: bool, is_first: bool) -> [Option<bool>; 3] {
    let [next, whole] = p.keeps_in_word.unwrap_or([p.keep && together, p.keep]);
    // At the start of the text or of a section there is a page already, but not below a table there.
    let is_at_top = (is_first || p.break_before == Break::Page) && p.table_before.is_none();
    let starts = (on_new_page || !is_at_top).then_some(on_new_page);
    [Some(next), Some(whole), starts]
}

/// The words for that, on a style of which these are true.
fn keep_words(out: &mut String, keeps: [Option<bool>; 3], of_style: [bool; 3]) {
    for ((word, own), under) in ["keepNext", "keepLines", "pageBreakBefore"].iter().zip(keeps).zip(of_style) {
        match own.filter(|own| *own != under) {
            Some(true) => write!(out, "<w:{word}/>").unwrap(),
            Some(false) => write!(out, "<w:{word} w:val=\"0\"/>").unwrap(),
            None => {}
        }
    }
}

/// Writes what differs of a ruler from that of the paragraph's style. `leaders` fill the room before the tab stops
/// at these places. With `in_full` the indents at the left are said whatever the style has.
fn paragraph_format(
    out: &mut String,
    own: &Ruler,
    leaders: &[(i32, char)],
    of_style: Option<&Ruler>,
    in_full: bool,
    unseen: &Unseen,
) {
    let nothing = Ruler::default();
    let under = of_style.unwrap_or(&nothing);
    let gone = under.tabs.iter().filter(|(at, _)| !own.tabs.iter().any(|(a, _)| a == at));
    let mut tabs: Vec<(i32, String)> =
        gone.map(|(at, _)| (*at, format!("<w:tab w:val=\"clear\" w:pos=\"{at}\"/>"))).collect();
    for &(at, kind) in &own.tabs {
        let leader = leaders.iter().find(|(stop, _)| *stop == at).map(|(_, c)| c);
        let leader = match leader {
            None if under.tabs.contains(&(at, kind)) => continue,
            None => "",
            Some('-' | '–' | '—') => " w:leader=\"hyphen\"",
            Some('_') => " w:leader=\"underscore\"",
            Some('·' | '•') => " w:leader=\"middleDot\"",
            Some(_) => " w:leader=\"dot\"",
        };
        let kind = tab_word(kind);
        tabs.push((at, format!("<w:tab w:val=\"{kind}\"{leader} w:pos=\"{at}\"/>")));
    }
    if !tabs.is_empty() {
        tabs.sort_by_key(|(at, _)| *at);
        out.push_str("<w:tabs>");
        tabs.iter().for_each(|(_, tab)| out.push_str(tab));
        out.push_str("</w:tabs>");
    }
    out.push_str(unseen.at(Unseen::TABS));
    let (room, under_room) = (own.room, under.room);
    if own.spacing != under.spacing || (room.above, room.below) != (under_room.above, under_room.below) {
        out.push_str("<w:spacing");
        for (word, own, under) in
            [("before", room.above, under_room.above), ("after", room.below, under_room.below)]
        {
            if own != under {
                write!(out, " w:{word}=\"{}\"", own.0).unwrap();
            }
        }
        if let Some((line, rule)) = own.spacing.filter(|_| own.spacing != under.spacing) {
            write!(out, " w:line=\"{line}\" w:lineRule=\"{rule}\"").unwrap();
        }
        out.push_str("/>");
    }
    if in_full || (own.left, own.right, own.first) != (under.left, under.right, under.first) {
        out.push_str("<w:ind");
        if in_full || own.left != under.left {
            write!(out, " w:left=\"{}\"", own.left).unwrap();
        }
        if own.right != under.right {
            write!(out, " w:right=\"{}\"", own.right).unwrap();
        }
        if in_full || own.first != under.first {
            let word = if own.first < 0 { "hanging" } else { "firstLine" };
            write!(out, " w:{word}=\"{}\"", own.first.abs()).unwrap();
        }
        out.push_str("/>");
    }
    if room.none_between != under_room.none_between {
        out.push_str(if room.none_between {
            "<w:contextualSpacing/>"
        } else {
            "<w:contextualSpacing w:val=\"0\"/>"
        });
    }
    out.push_str(unseen.at(Unseen::INDENTS));
    if own.alignment != under.alignment {
        let word = match own.alignment {
            Alignment::Left => "left",
            Alignment::Center => "center",
            Alignment::Right => "right",
            Alignment::Justify => "both",
        };
        write!(out, "<w:jc w:val=\"{word}\"/>").unwrap();
    }
    out.push_str(unseen.at(Unseen::ALIGNMENT));
}

fn tab_word(kind: TabKind) -> &'static str {
    match kind {
        TabKind::Left => "left",
        TabKind::Center => "center",
        TabKind::Right => "right",
        TabKind::Decimal => "decimal",
    }
}

/// The height of lines, and Word's word for what that is: twips at least or exactly, or lines, 240 to one.
type Spacing = (i32, &'static str);

/// A ruler as Word has it: from the page's margins.
#[derive(Clone, Debug, Default, PartialEq)]
struct Ruler {
    left: i32,
    first: i32,
    right: i32,
    alignment: Alignment,
    /// `Styles::spacing` knows it.
    spacing: Option<Spacing>,
    room: Room,
    tabs: Vec<(i32, TabKind)>,
}

/// The format of the last character that is written, which a header's marker is not.
pub(crate) fn end_of_text(p: &Paragraph) -> Option<&CharFormat> {
    p.text().rfind(is_written).map(|at| p.format_after(at))
}

fn is_written(c: char) -> bool {
    !matches!(c, special::HEADER | special::FOOTER) && (!c.is_control() || matches!(c, '\t' | '\n'))
}

/// Where a tab stop at the end of the lines of a paragraph is by the file's measure, and where the file had it. None if
/// the lines end elsewhere by now: then it is where it stands here.
fn beyond(p: &Paragraph, edges: Edges) -> Option<(i32, i32)> {
    let (here, there) = p.unseen.as_ref()?.1?;
    if here != end_of_lines(edges.column?, &p.format) {
        return None;
    }
    Some((edges.place(edges.exact[0], here - edges.left), there.saturating_sub(edges.exact[0])))
}

/// Where the lines of a paragraph end in a column this wide, as far as a tab stop can be told.
pub(crate) fn end_of_lines(column: Twips, format: &ParaFormat) -> Twips {
    Twips((column - format.right_margin).0.div_euclid(5) * 5)
}

/// Whether a story has such a stop.
fn has_far_stops(story: &Story, edges: Edges) -> bool {
    story.paragraphs.iter().any(|p| beyond(p, edges).is_some())
}

impl Ruler {
    /// That of a paragraph, whose format is this one.
    fn of(p: &Paragraph, format: &ParaFormat, edges: Edges) -> Ruler {
        let mut ruler = Ruler::new(format, edges);
        if let Some((here, there)) = beyond(p, edges)
            && let Some(stop) = ruler.tabs.iter_mut().find(|stop| **stop == (here, TabKind::Right))
        {
            stop.0 = there;
            ruler.tabs.sort_unstable_by_key(|(at, _)| *at);
        }
        ruler
    }

    fn new(f: &ParaFormat, edges: Edges) -> Ruler {
        let Edges { left, right, exact, .. } = edges;
        let tabs = f.tabs[..edges.own_tabs(f)].iter().map(|t| (t.position - left, t.kind));
        let tabs = tabs.filter(|(at, _)| at.0.abs() <= FARTHEST);
        let mut tabs: Vec<_> = tabs.map(|(at, kind)| (edges.place(exact[0], at), kind)).collect();
        tabs.dedup_by_key(|(at, _)| *at);
        let indent = edges.place(exact[0], f.left_margin - left);
        Ruler {
            left: indent,
            first: edges.place(exact[0] + indent, f.first_line - f.left_margin),
            right: edges.place(exact[1], f.right_margin - right),
            alignment: f.alignment,
            spacing: None,
            room: Room {
                above: f.room.above.clamp(Twips(0), Room::MOST),
                below: f.room.below.clamp(Twips(0), Room::MOST),
                ..f.room
            },
            tabs,
        }
    }
}

fn underline(kind: Underline) -> (&'static str, &'static str) {
    let gray = " w:color=\"808080\"";
    match kind {
        Underline::None => ("none", ""),
        Underline::Single => ("single", ""),
        Underline::Double => ("double", ""),
        Underline::Thick => ("thick", ""),
        // Word has none of these, but other colours.
        Underline::Gray => ("single", gray),
        Underline::Charcoal => ("thick", gray),
        Underline::Dashed => ("dash", ""),
        Underline::Dotted => ("dotted", ""),
    }
}

#[cfg(test)]
mod tests;
