//! Writing a document as .docx, Word's format of today (docs/docx.md).
//!
//! It is written from the published standard, ECMA-376 (the same as ISO/IEC 29500), in the Transitional form
//! that Word writes itself. Somebody is to go on with it in Word, so styles are styles under the names that
//! Word has for them, and a paragraph and its text say only what differs from their styles. Elements stand in
//! the order of the standard's schemas, on which Word insists. `docx_read.rs` reads it back the same but for
//! what its test names.

pub(crate) mod xml;
pub(crate) mod zip;

mod styles;

use std::fmt::Write;

use crate::document::{Break, Document, Pages, Paragraph, Story, special};
use crate::format::{Alignment, CharFormat, LineSpacing, ParaFormat, TabKind, Underline, VerticalPosition};
use crate::layout::{self, Metrics};
use crate::mac_roman;
use crate::rtf::{BELOW_BAND, COLUMN_MARGIN, MARGIN};
use crate::style;
use crate::units::Twips;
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
                      xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\"";
const OFFICE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/";
const WORD_TYPE: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml.";

/// Writes `doc` as .docx. `metrics` tell which tab stop a tab with a leader goes to; `language` is that of the
/// text, such as "en-US", if it is known.
pub fn to_docx(doc: &Document, metrics: &dyn Metrics, language: Option<&str>) -> Vec<u8> {
    let origin = if doc.paper.columns > 1 { COLUMN_MARGIN } else { MARGIN };
    let mut w = Writer { doc, metrics, origin, styles: Styles::new(doc), out: String::new() };
    w.document();
    let mut parts = vec![
        ("word/document.xml", "document.main", "officeDocument", w.out),
        ("word/styles.xml", "styles", "styles", w.styles.part(doc, origin, language)),
        ("word/settings.xml", "settings", "settings", settings(doc)),
        ("word/fontTable.xml", "fontTable", "fontTable", fonts(doc)),
    ];

    let mut types = String::from(HEAD);
    types.push_str(
        "<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">\
         <Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\
         <Default Extension=\"xml\" ContentType=\"application/xml\"/>",
    );
    let mut relations = Relations::default();
    for (name, kind, relation, _) in &parts {
        write!(types, "<Override PartName=\"/{name}\" ContentType=\"{WORD_TYPE}{kind}+xml\"/>").unwrap();
        if *relation != "officeDocument" {
            relations.add(relation, name.trim_start_matches("word/"));
        }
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
    zip.add("word/_rels/document.xml.rels", relations.part().as_bytes());
    for (name, _, _, text) in parts.drain(..) {
        zip.add(name, text.as_bytes());
    }
    zip.finish()
}

/// What a part names: the others that belong to it.
#[derive(Default)]
struct Relations(Vec<(String, String)>);

impl Relations {
    fn add(&mut self, kind: &str, target: &str) -> String {
        self.0.push((kind.to_owned(), target.to_owned()));
        format!("rId{}", self.0.len())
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

fn settings(doc: &Document) -> String {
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
    if doc.numbering.first_note != 1 {
        write!(out, "<w:footnotePr><w:numStart w:val=\"{}\"/></w:footnotePr>", doc.numbering.first_note)
            .unwrap();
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

struct Writer<'a> {
    doc: &'a Document,
    metrics: &'a dyn Metrics,
    /// What paragraph indents are given relative to.
    origin: Twips,
    styles: Styles,
    /// The part that is being written.
    out: String,
}

impl Writer<'_> {
    fn document(&mut self) {
        write!(self.out, "{HEAD}<w:document {SPACES}><w:body>").unwrap();
        let doc = self.doc;
        self.story(&doc.body, style::BODY);
        self.section();
        self.out.push_str("</w:body></w:document>");
    }

    /// The paper, its margins and how pages are numbered.
    fn section(&mut self) {
        let paper = &self.doc.paper;
        let out = &mut self.out;
        out.push_str("<w:sectPr>");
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
        if self.doc.numbering.first_page != 1 {
            write!(out, "<w:pgNumType w:start=\"{}\"/>", self.doc.numbering.first_page).unwrap();
        }
        if paper.columns > 1 {
            write!(out, "<w:cols w:num=\"{}\" w:space=\"{}\"/>", paper.columns, 2 * COLUMN_MARGIN.0).unwrap();
        }
        out.push_str("</w:sectPr>");
    }

    /// Writes a story's paragraphs. Those that name no style have `own`.
    fn story(&mut self, story: &Story, own: u8) {
        for (i, p) in story.paragraphs.iter().enumerate() {
            for cell in p.table_before.iter().flat_map(|t| &t.cells) {
                self.story(&cell.story, style::TABLE);
            }
            // Before the first paragraph a page that is empty; a column break is a sign in the text.
            let before = match p.break_before {
                Break::None => "",
                Break::Page if i > 0 => "",
                Break::Page => "page",
                Break::Column => "column",
            };
            if !before.is_empty() {
                write!(self.out, "<w:p><w:r><w:br w:type=\"{before}\"/></w:r></w:p>").unwrap();
            }
            let next = story.paragraphs.get(i + 1).is_some_and(|next| next.keep && !next.keep_anew);
            let on_new_page = p.break_before == Break::Page && i > 0;
            self.paragraph(p, own, None, [p.keep && next, p.keep, on_new_page]);
        }
    }

    /// Writes a paragraph, in a cell this wide or on the page. `keeps` are whether it stays with the next one, on
    /// one page and starts one.
    fn paragraph(&mut self, p: &Paragraph, own: u8, cell: Option<Twips>, keeps: [bool; 3]) {
        let n = self.styles.number(if p.format.style == 0 { own } else { p.format.style }, own);
        // A leader is a tab stop's, in a document a tab's own (LD1).
        let mut leaders = Vec::new();
        if p.runs().iter().any(|r| r.leader.is_some()) {
            let width = cell.unwrap_or(self.doc.paper.column_width());
            for (at, stop) in layout::stops(p, self.metrics, width) {
                leaders.extend(stop.zip(p.leader_at(at)));
            }
        }
        self.out.push_str("<w:p>");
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
        if !says.is_empty() {
            write!(self.out, "<w:pPr>{says}</w:pPr>").unwrap();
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
            self.run(text, &run.format, &self.styles.props(&run.format, n, height));
        }
        self.out.push_str("</w:p>");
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

    /// Writes text in one format.
    fn run(&mut self, text: &str, format: &CharFormat, props: &str) {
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
                flush(&mut self.out, &mut plain);
                if std::mem::take(&mut open) {
                    self.out.push_str("</w:r>");
                }
                // What it shows until Word looks.
                let shown = if c == special::PAGE_NUMBER { Some("1".into()) } else { self.metrics.field(c) };
                write!(self.out, "<w:fldSimple w:instr=\" {field} \"><w:r>{props}<w:t>").unwrap();
                escape(shown.as_deref().unwrap_or("?"), &mut self.out);
                self.out.push_str("</w:t></w:r></w:fldSimple>");
                continue;
            }
            let sign = match c {
                '\t' => "tab",
                special::SOFT_HYPHEN => "softHyphen",
                '\u{2011}' => "noBreakHyphen",
                special::FOOTNOTE_NUMBER => "footnoteRef",
                // Those that are nothing in Word.
                c if special::is_private(c) => continue,
                c => {
                    begin(&mut self.out, &mut open);
                    plain.push(mac_roman::shown_in(&format.font, c));
                    continue;
                }
            };
            begin(&mut self.out, &mut open);
            flush(&mut self.out, &mut plain);
            write!(self.out, "<w:{sign}/>").unwrap();
        }
        flush(&mut self.out, &mut plain);
        if open {
            self.out.push_str("</w:r>");
        }
    }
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
