//! Writing a document as .docx, Word's format of today (docs/docx.md).
//!
//! It is written from the published standard, ECMA-376 (the same as ISO/IEC 29500), in the Transitional form
//! that Word writes itself. Somebody is to go on with it in Word, so styles are styles under the names that
//! Word has for them, and a paragraph and its text say only what differs from their styles. Elements stand in
//! the order of the standard's schemas, on which Word insists. `docx_read.rs` reads it back the same but for
//! what its test names.

pub(crate) mod xml;
pub(crate) mod zip;

mod pictures;
mod styles;
mod tables;

use std::collections::HashMap;
use std::fmt::Write;

use crate::document::{Break, Document, Marks, Pages, Paragraph, Position, Story, special};
use crate::format::{Alignment, CharFormat, LineSpacing, ParaFormat, TabKind, Underline, VerticalPosition};
use crate::graphic::Graphic;
use crate::layout::{self, Metrics};
use crate::mac_roman;
use crate::rtf::{BELOW_BAND, COLUMN_MARGIN, MARGIN, Pngs};
use crate::style;
use crate::units::Twips;
use pictures::Media;
pub(crate) use pictures::{ORIGINAL, POINT};
pub(crate) use styles::OWN_STYLES;
use styles::{Height, Styles};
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

const HEAD: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n";
const SPACES: &str = "xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\" \
                      xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" \
                      xmlns:wp=\"http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing\"";
const OFFICE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/";
const WORD_TYPE: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml.";

/// Writes `doc` as .docx. `metrics` tell which tab stop a tab with a leader goes to; `language` is that of the
/// text, such as "en-US", if it is known.
pub fn to_docx(doc: &Document, metrics: &dyn Metrics, language: Option<&str>) -> Vec<u8> {
    to_docx_with(doc, metrics, language, &|_| None)
}

/// The same with the PNG files that `png` has of the pictures. No program of today shows one without.
pub fn to_docx_with(doc: &Document, metrics: &dyn Metrics, language: Option<&str>, png: Pngs) -> Vec<u8> {
    let origin = if doc.paper.columns > 1 { COLUMN_MARGIN } else { MARGIN };
    let mut w = Writer {
        doc,
        metrics,
        origin,
        styles: Styles::new(doc),
        part: Part::default(),
        parts: Vec::new(),
        notes: Part::default(),
        in_body: true,
        seen: Marks::default(),
        second_page: from_second_page(doc, metrics),
        section: String::new(),
        media: Media::new(png),
    };
    w.document();
    let Writer { styles, mut parts, part: mut document, notes, seen, media, .. } = w;
    let whole = |text: String| Part { text, ..Part::default() };
    parts.push(("styles.xml".to_owned(), "styles", whole(styles.part(doc, origin, language))));
    parts.push(("settings.xml".to_owned(), "settings", whole(settings(doc, seen.notes > 0))));
    parts.push(("fontTable.xml".to_owned(), "fontTable", whole(fonts(doc))));
    if seen.notes > 0 {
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
    types.push_str(
        "<Override PartName=\"/docProps/app.xml\" \
         ContentType=\"application/vnd.openxmlformats-officedocument.extended-properties+xml\"/></Types>",
    );
    let mut root = Relations::default();
    root.add("officeDocument", "word/document.xml");
    root.add("extended-properties", "docProps/app.xml");
    let program = format!(
        "{HEAD}<Properties xmlns=\"http://schemas.openxmlformats.org/officeDocument/2006/extended-properties\">\
         <Application>{PROGRAM}</Application></Properties>"
    );

    let mut zip = ZipWriter::default();
    zip.add("[Content_Types].xml", types.as_bytes());
    zip.add("_rels/.rels", root.part().as_bytes());
    zip.add("docProps/app.xml", program.as_bytes());
    parts.insert(0, ("document.xml".to_owned(), "document.main", document));
    for (name, _, part) in parts {
        if !part.relations.0.is_empty() {
            zip.add(&format!("word/_rels/{name}.rels"), part.relations.part().as_bytes());
        }
        zip.add(&format!("word/{name}"), part.text.as_bytes());
    }
    for (name, data) in media.files() {
        zip.add(&format!("word/{name}"), data);
    }
    zip.finish()
}

/// What a part names: the others that belong to it.
#[derive(Default)]
struct Relations(Vec<(String, String)>, HashMap<String, usize>);

impl Relations {
    /// The name for a part that has this one as its `target`.
    fn add(&mut self, kind: &str, target: &str) -> String {
        let next = self.0.len() + 1;
        let n = *self.1.entry(target.to_owned()).or_insert(next);
        if n == next {
            self.0.push((kind.to_owned(), target.to_owned()));
        }
        format!("rId{n}")
    }

    fn part(&self) -> String {
        let mut out = String::from(HEAD);
        out.push_str(
            "<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">",
        );
        for (i, (kind, target)) in self.0.iter().enumerate() {
            write!(out, "<Relationship Id=\"rId{}\" Type=\"{OFFICE}{kind}\" Target=\"{target}\"/>", i + 1)
                .unwrap();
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

fn settings(doc: &Document, has_notes: bool) -> String {
    let mut out = format!("{HEAD}<w:settings {SPACES}>");
    if doc.paper.fractional {
        out.push_str("<w:printFractionalCharacterWidth/>");
    }
    if doc.paper.alternate {
        out.push_str("<w:mirrorMargins/>");
    }
    write!(out, "<w:defaultTabStop w:val=\"{FARTHEST}\"/>").unwrap();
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
    // The way of Word 2013 and later; without a word on it the document is one for Word 2007.
    out.push_str(
        "<w:compat><w:compatSetting w:name=\"compatibilityMode\" \
         w:uri=\"http://schemas.microsoft.com/office/word\" w:val=\"15\"/></w:compat></w:settings>",
    );
    out
}

fn has_facing_pages(doc: &Document) -> bool {
    doc.header_pages.iter().chain(&doc.footer_pages).any(|p| *p != Pages::Both)
}

/// The fonts, with what helps a program to find another one where a font is missing.
fn fonts(doc: &Document) -> String {
    let mut names: Vec<&str> = Vec::new();
    let stories = [&doc.body].into_iter().chain(&doc.headers).chain(&doc.footers).chain(&doc.footnotes);
    stories.for_each(|s| fonts_of(s, &mut names));
    names.extend(doc.styles.0.iter().flatten().map(|s| s.chars.font.as_str()));
    names.sort_unstable();
    names.dedup();
    let mut out = format!("{HEAD}<w:fonts {SPACES}>");
    for name in names {
        out.push_str("<w:font w:name=\"");
        escape(name, &mut out);
        out.push_str("\">");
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
            if names.last() != Some(&f.font.as_str()) {
                names.push(&f.font);
            }
        });
        p.table_before.iter().flat_map(|t| &t.cells).for_each(|c| fonts_of(&c.story, names));
    }
}

/// How large, in half points, the end of the paragraph is that parts a table from the paragraph it stands before.
pub(crate) const FILLER: u16 = 2;

struct Writer<'a> {
    doc: &'a Document,
    metrics: &'a dyn Metrics,
    /// What paragraph indents are given relative to.
    origin: Twips,
    styles: Styles,
    /// The part that is being written.
    part: Part,
    /// The others beside the main one, each with its name and its kind.
    parts: Vec<(String, &'static str, Part)>,
    /// The footnotes so far.
    notes: Part,
    /// The main text is being written, which alone has notes and sections.
    in_body: bool,
    /// The markers so far.
    seen: Marks,
    /// The paragraph with the headers and footers that begin on the second page.
    second_page: Option<usize>,
    /// What the section that is being written is like. Word has it in the section's last paragraph.
    section: String,
    media: Media<'a>,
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

    /// Begins a section, whose headers and footers are those that the `markers` bring in. Before the first
    /// one's there is one of each that applies already. The first section may have others from its second page on.
    fn begin_section(&mut self, starts: Break, markers: &[char], first: bool, from_second: Option<&[char]>) {
        let doc = self.doc;
        let mut bands: Vec<(bool, usize)> = Vec::new();
        for (marker, stories) in [(special::HEADER, &doc.headers), (special::FOOTER, &doc.footers)] {
            let text = |s: &Story| s.paragraphs.iter().any(|p| !p.text().is_empty());
            if first && !markers.contains(&marker) && stories.first().is_some_and(text) {
                bands.push((marker == special::FOOTER, 0));
            }
        }
        let on_first = bands.len() + markers.len();
        for marker in markers.iter().chain(from_second.unwrap_or_default()) {
            let footer = *marker == special::FOOTER;
            let count = if footer { &mut self.seen.footers } else { &mut self.seen.headers };
            *count += 1;
            bands.push((footer, *count));
        }
        // A section has one for all pages, or one for the odd and one for the even ones: of several the last.
        let facing = has_facing_pages(doc);
        let mut taken = [[false; 2]; 2];
        let mut kept: Vec<(bool, usize, Vec<&str>)> = Vec::new();
        for (at, (footer, n)) in bands.into_iter().enumerate().rev() {
            let (stories, pages) =
                if footer { (&doc.footers, &doc.footer_pages) } else { (&doc.headers, &doc.header_pages) };
            if stories.get(n).is_none() {
                continue;
            }
            let pages = pages.get(n).copied().unwrap_or_default();
            let on = [pages != Pages::Even || !facing, pages != Pages::Odd && facing];
            let mut kinds = Vec::new();
            for (side, kind) in ["default", "even"].into_iter().enumerate() {
                if on[side] && !std::mem::replace(&mut taken[usize::from(footer)][side], true) {
                    kinds.push(kind);
                }
            }
            if from_second.is_some() && at < on_first {
                kinds.push("first");
            }
            if !kinds.is_empty() {
                kept.push((footer, n, kinds));
            }
        }
        let mut out = String::from("<w:sectPr>");
        for (footer, n, kinds) in kept.into_iter().rev() {
            let id = self.band(footer, n);
            let word = if footer { "footer" } else { "header" };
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
        self.page(&mut out, first);
        if from_second.is_some() {
            out.push_str("<w:titlePg/>");
        }
        out.push_str("</w:sectPr>");
        self.section = out;
    }

    /// Writes a header or a footer as a part of its own, and gives the name that the text has for it.
    fn band(&mut self, footer: bool, n: usize) -> String {
        let doc = self.doc;
        let (kind, root, own, story) = match footer {
            true => ("footer", "ftr", style::FOOTER, &doc.footers[n]),
            false => ("header", "hdr", style::HEADER, &doc.headers[n]),
        };
        let name = format!("{kind}{}.xml", n + 1);
        let around = std::mem::take(&mut self.part);
        let in_body = std::mem::replace(&mut self.in_body, false);
        self.part.text = format!("{HEAD}<w:{root} {SPACES}>");
        self.story(story, own);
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
        let n = self.seen.notes;
        self.seen.notes += 1;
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

    /// The paper, its margins and how pages are numbered.
    fn page(&self, out: &mut String, first: bool) {
        let paper = &self.doc.paper;
        let [inside, outside] = paper.binding.map(|b| b.0);
        let [width, height] =
            [paper.width.0 + inside + outside, paper.height.0].map(|side| side.clamp(144, FARTHEST));
        write!(out, "<w:pgSz w:w=\"{width}\" w:h=\"{height}\"").unwrap();
        if width > height {
            out.push_str(" w:orient=\"landscape\"");
        }
        out.push_str("/>");
        // Of a page with columns the binding margins are a part of the margins; otherwise Word has one, at the
        // left.
        let gutter = if paper.columns > 1 { 0 } else { inside };
        let margin = self.origin.0;
        write!(
            out,
            "<w:pgMar w:top=\"{}\" w:right=\"{}\" w:bottom=\"{}\" w:left=\"{}\" w:header=\"{BELOW_BAND}\" \
             w:footer=\"{BELOW_BAND}\" w:gutter=\"{gutter}\"/>",
            paper.header.0 + BELOW_BAND,
            margin + outside,
            paper.footer.0 + BELOW_BAND,
            margin + inside - gutter,
        )
        .unwrap();
        if first && self.doc.numbering.first_page != 1 {
            write!(out, "<w:pgNumType w:start=\"{}\"/>", self.doc.numbering.first_page).unwrap();
        }
        if paper.columns > 1 {
            write!(out, "<w:cols w:num=\"{}\" w:space=\"{}\"/>", paper.columns, 2 * COLUMN_MARGIN.0).unwrap();
        }
    }

    /// The headers and footers that begin in the table before a paragraph of the main text and in the paragraph.
    fn bands_at(&self, paragraph: usize) -> [Vec<char>; 2] {
        if self.second_page == Some(paragraph) {
            return Default::default();
        }
        bands_of(&self.doc.body.paragraphs[paragraph])
    }

    /// Writes a story's paragraphs. Those that name no style have `own`.
    fn story(&mut self, story: &Story, own: u8) {
        for (i, p) in story.paragraphs.iter().enumerate() {
            let mut breaks = p.break_before;
            if self.in_body {
                let [in_cells, in_text] = self.bands_at(i);
                let at_start = if p.table_before.is_some() { in_cells } else { in_text };
                if i == 0 || !at_start.is_empty() {
                    let later = self.second_page.filter(|_| i == 0);
                    let later = later.map(|at| bands_of(&self.doc.body.paragraphs[at])[1].clone());
                    self.begin_section(breaks, &at_start, i == 0, later.as_deref());
                    breaks = if i == 0 { breaks } else { Break::None };
                }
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
            if let Some(table) = &p.table_before {
                self.table(table, std::mem::take(&mut on_new_page));
                let [_, in_text] = if self.in_body { self.bands_at(i) } else { Default::default() };
                if !in_text.is_empty() {
                    // A section ends with a paragraph, and here with one that hardly shows.
                    let section = std::mem::take(&mut self.section);
                    write!(
                        self.part.text,
                        "<w:p><w:pPr><w:spacing w:before=\"0\" w:after=\"0\" w:line=\"20\" \
                         w:lineRule=\"exact\"/><w:rPr><w:sz w:val=\"{FILLER}\"/></w:rPr>{section}</w:pPr></w:p>"
                    )
                    .unwrap();
                    self.begin_section(Break::None, &in_text, false, None);
                }
            }
            let next = story.paragraphs.get(i + 1);
            let together = next.is_some_and(|next| next.keep && !next.keep_anew);
            let ends_section = self.in_body
                && next.is_some_and(|next| {
                    let [in_cells, in_text] = self.bands_at(i + 1);
                    !(if next.table_before.is_some() { in_cells } else { in_text }).is_empty()
                });
            let section = if ends_section { std::mem::take(&mut self.section) } else { String::new() };
            self.paragraph(p, own, None, [p.keep && together, p.keep, on_new_page], &section);
        }
    }

    /// Writes a paragraph, in a cell this wide or on the page. `keeps` are whether it stays with the next one, on
    /// one page and starts one; `section` is the section that ends with it.
    fn paragraph(&mut self, p: &Paragraph, own: u8, cell: Option<Twips>, keeps: [bool; 3], section: &str) {
        let n = self.styles.number(if p.format.style == 0 { own } else { p.format.style }, own);
        // A leader is a tab stop's, in a document a tab's own (LD1).
        let mut leaders = Vec::new();
        if p.runs().iter().any(|r| r.leader.is_some()) {
            let width = cell.unwrap_or(self.doc.paper.column_width());
            for (at, stop) in layout::stops(p, self.metrics, width) {
                leaders.extend(stop.zip(p.leader_at(at)));
            }
        }
        self.part.text.push_str("<w:p>");
        let mut says = String::new();
        if n != style::BODY {
            write!(says, "<w:pStyle w:val=\"{}\"/>", self.styles.id(n)).unwrap();
        }
        for (_, word) in keeps.into_iter().zip(["keepNext", "keepLines", "pageBreakBefore"]).filter(|k| k.0) {
            write!(says, "<w:{word}/>").unwrap();
        }
        let origin = if cell.is_some() { Twips(0) } else { self.origin };
        paragraph_format(&mut says, &p.format, origin, &leaders, self.styles.ruler(n, self.origin).as_ref());
        // The mark's own format, which an empty line is as high as and the next text may go on with.
        let mark = p.mark.as_ref().or(p.runs().last().map(|r| &r.format));
        if let Some(mark) = mark {
            let of_mark = self.styles.props(mark, n, Height::Differs);
            if !of_mark.is_empty() {
                write!(says, "<w:rPr>{of_mark}</w:rPr>").unwrap();
            }
        }
        says.push_str(section);
        if !says.is_empty() {
            write!(self.part.text, "<w:pPr>{says}</w:pPr>").unwrap();
        }
        // LibreOffice raises all text of the paragraph that says nothing of it as the mark is.
        let raised_mark = mark.is_some_and(|f| f.vertical != VerticalPosition::Normal);
        let mut offset = 0;
        for (i, run) in p.runs().iter().enumerate() {
            if run.len == 0 {
                continue;
            }
            let text = &p.text()[offset..offset + run.len];
            offset += run.len;
            let height = match self.is_raised_by_name(p, i) {
                true => Height::ByName,
                false if raised_mark => Height::Said,
                false => Height::Differs,
            };
            let props = self.styles.props(&run.format, n, height);
            self.run(text, &run.format, &props, run.graphic.as_deref());
        }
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

    /// Writes text in one format, or a picture.
    fn run(&mut self, text: &str, format: &CharFormat, props: &str, graphic: Option<&Graphic>) {
        let props = if props.is_empty() { String::new() } else { format!("<w:rPr>{props}</w:rPr>") };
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
                write!(self.part.text, "<w:fldSimple w:instr=\" {field} \"><w:r>{props}<w:t>").unwrap();
                escape(shown.as_deref().unwrap_or("?"), &mut self.part.text);
                self.part.text.push_str("</w:t></w:r></w:fldSimple>");
                continue;
            }
            let sign = match c {
                '\t' => "<w:tab/>".to_owned(),
                special::SOFT_HYPHEN => "<w:softHyphen/>".to_owned(),
                '\u{2011}' => "<w:noBreakHyphen/>".to_owned(),
                special::FOOTNOTE_NUMBER => "<w:footnoteRef/>".to_owned(),
                special::FOOTNOTE if self.in_body => {
                    format!("<w:footnoteReference w:id=\"{}\"/>", self.note())
                }
                special::GRAPHIC => match graphic {
                    Some(graphic) => self.media.drawing(graphic, &mut self.part.relations),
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
            begin(&mut self.part.text, &mut open);
            flush(&mut self.part.text, &mut plain);
            self.part.text.push_str(&sign);
        }
        flush(&mut self.part.text, &mut plain);
        if open {
            self.part.text.push_str("</w:r>");
        }
    }
}

/// The paragraph whose headers and footers begin where the second page does, with none before it but on the first
/// page: Word says of these that the first page is another, and they stay so when the text changes.
fn from_second_page(doc: &Document, metrics: &dyn Metrics) -> Option<usize> {
    let paragraphs = &doc.body.paragraphs;
    let at = (1..paragraphs.len()).find(|&i| bands_of(&paragraphs[i]) != [const { Vec::new() }; 2])?;
    let ([in_cells, _], [cells_of_first, of_first]) = (bands_of(&paragraphs[at]), bands_of(&paragraphs[0]));
    let on_first = [cells_of_first, of_first].concat();
    let one_of = |marker: char, pages: &[Pages]| {
        let count = on_first.iter().filter(|c| **c == marker).count();
        count == 0 || count == 1 && pages.get(1).copied().unwrap_or_default() == Pages::Both
    };
    if !in_cells.is_empty()
        || paragraphs[0].table_before.is_some() && !on_first.is_empty()
        || !one_of(special::HEADER, &doc.header_pages)
        || !one_of(special::FOOTER, &doc.footer_pages)
    {
        return None;
    }
    let is_band = |c: char| matches!(c, special::HEADER | special::FOOTER);
    let text = paragraphs[at].text();
    let start = text.find(is_band)?;
    let end = start + text[start..].find(|c| !is_band(c)).unwrap_or(text.len() - start);
    if text[end..].contains(is_band) {
        return None;
    }
    let mut without = doc.clone();
    without.body.paragraphs[at].delete(start..end);
    (crate::rtf_read::second_page(&without, metrics)? == Position::new(at, start)).then_some(at)
}

/// The markers of headers and footers in the table before a paragraph, and in its text. Word changes these between
/// paragraphs, where a new section starts.
fn bands_of(p: &Paragraph) -> [Vec<char>; 2] {
    let bands = |c: &char| matches!(*c, special::HEADER | special::FOOTER);
    let has = |marks: Marks| marks.headers + marks.footers > 0;
    let cells = p.table_before.iter().filter(|_| has(p.table_marks())).flat_map(|t| &t.cells);
    [
        cells.flat_map(|c| c.story.markers()).filter(bands).collect(),
        if has(p.marks()) { p.text().chars().filter(bands).collect() } else { Vec::new() },
    ]
}

/// How far the Style menu raises and lowers text in this format, in points (L9).
fn raise_of(format: &CharFormat, metrics: &dyn Metrics) -> u16 {
    let level = CharFormat { vertical: VerticalPosition::Normal, ..format.clone() };
    (metrics.vertical(&level).0 * 3.0 / 8.0).floor().clamp(1.0, 100.0) as u16
}

/// Writes what differs of a ruler from that of the paragraph's style, whose measures are from `origin`s of their
/// own. `leaders` fill the room before the tab stops at these places.
fn paragraph_format(
    out: &mut String,
    f: &ParaFormat,
    origin: Twips,
    leaders: &[(Twips, char)],
    of_style: Option<&Ruler>,
) {
    let own = Ruler::new(f, origin);
    let nothing = Ruler::default();
    let under = of_style.unwrap_or(&nothing);
    let gone = under.tabs.iter().filter(|(at, _)| !own.tabs.iter().any(|(a, _)| a == at));
    let mut tabs: Vec<(i32, String)> =
        gone.map(|(at, _)| (*at, format!("<w:tab w:val=\"clear\" w:pos=\"{at}\"/>"))).collect();
    for &(at, kind) in &own.tabs {
        let leader = leaders.iter().find(|(stop, _)| (*stop - origin).0 == at).map(|(_, c)| c);
        let leader = match leader {
            None if under.tabs.contains(&(at, kind)) => continue,
            None => "",
            Some('-' | '–' | '—') => " w:leader=\"hyphen\"",
            Some('_') => " w:leader=\"underscore\"",
            Some('·' | '•') => " w:leader=\"middleDot\"",
            Some(_) => " w:leader=\"dot\"",
        };
        let kind = match kind {
            TabKind::Left => "left",
            TabKind::Center => "center",
            TabKind::Right => "right",
            TabKind::Decimal => "decimal",
        };
        tabs.push((at, format!("<w:tab w:val=\"{kind}\"{leader} w:pos=\"{at}\"/>")));
    }
    if !tabs.is_empty() {
        tabs.sort_by_key(|(at, _)| *at);
        out.push_str("<w:tabs>");
        tabs.iter().for_each(|(_, tab)| out.push_str(tab));
        out.push_str("</w:tabs>");
    }
    if own.spacing != under.spacing {
        let (line, rule) = match f.line_spacing {
            LineSpacing::Flexible(t) => (t.0, "atLeast"),
            LineSpacing::Fixed(t) => (t.0, "exact"),
        };
        write!(out, "<w:spacing w:line=\"{line}\" w:lineRule=\"{rule}\"/>").unwrap();
    }
    if (own.left, own.right, own.first) != (under.left, under.right, under.first) {
        out.push_str("<w:ind");
        if own.left != under.left {
            write!(out, " w:left=\"{}\"", own.left).unwrap();
        }
        if own.right != under.right {
            write!(out, " w:right=\"{}\"", own.right).unwrap();
        }
        if own.first != under.first {
            let word = if own.first < 0 { "hanging" } else { "firstLine" };
            write!(out, " w:{word}=\"{}\"", own.first.abs()).unwrap();
        }
        out.push_str("/>");
    }
    if f.alignment != under.alignment {
        let word = match f.alignment {
            Alignment::Left => "left",
            Alignment::Center => "center",
            Alignment::Right => "right",
            Alignment::Justify => "both",
        };
        write!(out, "<w:jc w:val=\"{word}\"/>").unwrap();
    }
}

/// A ruler as Word has it: from the page's margins.
#[derive(Clone, Debug, Default, PartialEq)]
struct Ruler {
    left: i32,
    first: i32,
    right: i32,
    alignment: Alignment,
    spacing: Option<LineSpacing>,
    tabs: Vec<(i32, TabKind)>,
}

impl Ruler {
    fn new(f: &ParaFormat, origin: Twips) -> Ruler {
        let mut tabs: Vec<_> = f.tabs.iter().map(|t| ((t.position - origin).0, t.kind)).collect();
        tabs.dedup_by_key(|(at, _)| *at);
        tabs.retain(|(at, _)| at.abs() <= FARTHEST);
        let within = |measure: Twips| measure.0.clamp(-FARTHEST, FARTHEST);
        Ruler {
            left: within(f.left_margin - origin),
            first: within(f.first_line - f.left_margin),
            right: within(f.right_margin - origin),
            alignment: f.alignment,
            spacing: Some(f.line_spacing),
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
