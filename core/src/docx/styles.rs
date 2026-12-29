//! The style sheet of a .docx that WriteThen writes, and what text says beside its styles.

use std::collections::HashSet;
use std::fmt::Write;
use std::sync::Arc;

use super::lists::Numbers;
use super::{
    Edges, HEAD, IN_CELL, Ruler, SPACES, Spacing, escape, paragraph_format, raise_of, tab_word, underline,
};
use crate::document::{Document, Paragraph, Story};
use crate::docx_read::ligatures;
use crate::format::{
    CharFormat, Exact, FontName, Kerning, LineSpacing, ParaFormat, Rgb, TabKind, Underline, VerticalPosition,
};
use crate::layout::Metrics;
use crate::of_word::{Lines, Unseen};
use crate::rtf_read::spaced;
use crate::style::{self, Style, StyleKind, StyleSheet, affects};

/// A style that every document has: what Word calls it, and what it is called here.
pub(crate) struct OwnStyle {
    pub(crate) number: u8,
    pub(crate) id: &'static str,
    pub(crate) word_name: &'static str,
    pub(crate) name: &'static str,
}

const fn own(number: u8, id: &'static str, word_name: &'static str, name: &'static str) -> OwnStyle {
    OwnStyle { number, id, word_name, name }
}

pub(crate) const OWN_STYLES: [OwnStyle; 7] = [
    own(style::BODY, "Normal", "Normal", "Body Style"),
    own(style::HEADER, "Header", "header", "Header Style"),
    own(style::FOOTER, "Footer", "footer", "Footer Style"),
    own(style::FOOTNOTE, "FootnoteText", "footnote text", "Footnote Style"),
    own(style::FOOTNOTE_NUMBER, "FootnoteNumber", "Footnote Number Style", "Footnote Number Style"),
    own(style::FOOTNOTE_REFERENCE, "FootnoteReference", "footnote reference", "Footnote Reference Style"),
    own(style::TABLE, "TableText", "Table Style", "Table Style"),
];

/// What people call the headings of a text, in the languages of Word's own names for them; a number may
/// follow.
const HEADINGS: [&str; 24] = [
    "heading",
    "head",
    "header level",
    "kop",
    "tussenkop",
    "hoofdstuk",
    "überschrift",
    "titre",
    "título",
    "titolo",
    "rubrik",
    "overskrift",
    "otsikko",
    "nagłówek",
    "заголовок",
    "nadpis",
    "başlık",
    "chapter",
    "chapter title",
    "chapter heading",
    "kapitel",
    "chapitre",
    "capítulo",
    "capitolo",
];

/// What Word calls a paragraph style of this name: a heading and its level, or another of its own.
fn word_name(name: &str) -> Option<(String, String, Option<usize>)> {
    let name = name.trim().to_lowercase();
    let stem = name.trim_end_matches(|c: char| c.is_ascii_digit());
    let level = match &name[stem.len()..] {
        "" => 1,
        digits => digits.parse().ok().filter(|n| (1..=9).contains(n))?,
    };
    if HEADINGS.contains(&stem.trim_end()) {
        return Some((format!("Heading{level}"), format!("heading {level}"), Some(level - 1)));
    }
    let own = match name.as_str() {
        "title" | "titel" => ("Title", "Title"),
        "subtitle" | "ondertitel" | "untertitel" | "sous-titre" => ("Subtitle", "Subtitle"),
        "subheading" | "subhead" => return Some(("Heading2".into(), "heading 2".into(), Some(1))),
        "quote" | "citaat" | "zitat" | "citation" => ("Quote", "Quote"),
        "caption" | "bijschrift" | "beschriftung" | "légende" => ("Caption", "caption"),
        _ => return None,
    };
    Some((own.0.to_owned(), own.1.to_owned(), None))
}

/// A style's names in the file.
#[derive(Clone, Debug)]
struct Named {
    id: String,
    name: String,
    /// Its name here, where Word has another for it.
    alias: Option<String>,
    outline: Option<usize>,
    custom: bool,
    /// Whether and where Word shows it in its lists of styles.
    listed: String,
}

/// A new style is offered to whoever writes.
const LISTED: &str = "<w:qFormat/>";

/// What a style, or text beside its styles, says of characters: nothing of what is None.
#[derive(Clone, Debug, Default, PartialEq)]
struct Says {
    font: Option<FontName>,
    /// The font of Chinese, Japanese and Korean letters, and whether signs are of it.
    east_asian: Option<FontName>,
    east_asian_signs: Option<bool>,
    /// In half points.
    size: Option<u16>,
    bold: Option<bool>,
    italic: Option<bool>,
    strike: Option<bool>,
    outline: Option<bool>,
    shadow: Option<bool>,
    color: Option<Rgb>,
    /// Room between the letters, in twentieths of a point: a point less if condensed, or more if extended.
    spacing: Option<i16>,
    /// With its place among those of Word that a document has not ([`Underline::in_word`]).
    underline: Option<(Underline, u8)>,
    vertical: Option<VerticalPosition>,
    /// From which size on its letters stand closer, and which are one sign ([`Kerning`]).
    kerning: Option<u16>,
    ligatures: Option<u8>,
}

impl Says {
    /// Everything that a format is.
    fn all(f: &CharFormat) -> Says {
        Says {
            font: Some(f.font.clone()),
            east_asian: f.exact.east_asian.clone(),
            east_asian_signs: Some(f.exact.east_asian_signs),
            size: Some(f.half_points()),
            bold: Some(f.bold),
            italic: Some(f.italic),
            strike: Some(f.strike),
            outline: Some(f.outline),
            shadow: Some(f.shadow),
            color: Some(f.color),
            spacing: Some(f.spacing()),
            underline: Some((f.underline, f.underline.in_word(f.exact.line).map_or(0, |_| f.exact.line))),
            vertical: Some(f.vertical),
            kerning: Some(f.exact.kerning.from),
            ligatures: Some(f.exact.kerning.ligatures),
        }
    }

    /// Without what `known` says too.
    fn beside(self, known: &Says) -> Says {
        fn new<T: PartialEq>(own: Option<T>, known: &Option<T>) -> Option<T> {
            if own == *known { None } else { own }
        }
        Says {
            font: new(self.font, &known.font),
            east_asian: new(self.east_asian, &known.east_asian),
            east_asian_signs: new(self.east_asian_signs, &known.east_asian_signs),
            size: new(self.size, &known.size),
            bold: new(self.bold, &known.bold),
            italic: new(self.italic, &known.italic),
            strike: new(self.strike, &known.strike),
            outline: new(self.outline, &known.outline),
            shadow: new(self.shadow, &known.shadow),
            color: new(self.color, &known.color),
            spacing: new(self.spacing, &known.spacing),
            underline: new(self.underline, &known.underline),
            vertical: new(self.vertical, &known.vertical),
            kerning: new(self.kerning, &known.kerning),
            ligatures: new(self.ligatures, &known.ligatures),
        }
    }

    /// What it is with that of the style that it is based on.
    fn on(self, base: &Says) -> Says {
        Says {
            font: self.font.or_else(|| base.font.clone()),
            east_asian: self.east_asian.or_else(|| base.east_asian.clone()),
            east_asian_signs: self.east_asian_signs.or(base.east_asian_signs),
            size: self.size.or(base.size),
            bold: self.bold.or(base.bold),
            italic: self.italic.or(base.italic),
            strike: self.strike.or(base.strike),
            outline: self.outline.or(base.outline),
            shadow: self.shadow.or(base.shadow),
            color: self.color.or(base.color),
            spacing: self.spacing.or(base.spacing),
            underline: self.underline.or(base.underline),
            vertical: self.vertical.or(base.vertical),
            kerning: self.kerning.or(base.kerning),
            ligatures: self.ligatures.or(base.ligatures),
        }
    }

    /// What a character style says itself, if the one it is based on says `base`. An opaque one says of
    /// everything among the styles whether it is on, a transparent one what is on.
    fn of_style(s: &Style, base: &Says) -> Says {
        let (f, defines) = (&s.chars, |bit: u32| s.char_defines & bit == bit);
        let all = Says::all(f);
        let others = Says {
            font: all.font.filter(|_| defines(affects::FONT)),
            east_asian: all.east_asian.filter(|own| base.east_asian.as_ref() != Some(own)),
            east_asian_signs: all
                .east_asian_signs
                .filter(|&own| own != base.east_asian_signs.unwrap_or(false)),
            size: all.size.filter(|_| defines(affects::SIZE)),
            color: all.color.filter(|_| defines(affects::COLOR)),
            vertical: all.vertical.filter(|_| defines(affects::SUPER_SUB)),
            kerning: all.kerning.filter(|&own| own != base.kerning.unwrap_or_default()),
            ligatures: all.ligatures.filter(|&own| own != base.ligatures.unwrap_or_default()),
            ..Says::default()
        };
        let others = others.beside(base);
        if !defines(affects::STYLE) {
            return others;
        }
        let looks = Says {
            bold: all.bold,
            italic: all.italic,
            strike: all.strike,
            outline: all.outline,
            shadow: all.shadow,
            spacing: all.spacing,
            underline: all.underline,
            ..others
        };
        if !s.transparent() {
            return looks;
        }
        let switch = |on: Option<bool>, base: Option<bool>| on.filter(|&on| on != base.unwrap_or(false));
        let mut says = Says {
            bold: switch(looks.bold, base.bold),
            italic: switch(looks.italic, base.italic),
            strike: switch(looks.strike, base.strike),
            outline: switch(looks.outline, base.outline),
            shadow: switch(looks.shadow, base.shadow),
            spacing: looks.spacing.filter(|&n| n != base.spacing.unwrap_or(0)),
            underline: looks.underline.filter(|&kind| kind != base.underline.unwrap_or((Underline::None, 0))),
            ..looks
        };
        if !says.has_looks() && !base.has_looks() {
            // It is one for the looks of text all the same.
            says.bold = Some(false);
        }
        says
    }

    fn has_looks(&self) -> bool {
        [self.bold, self.italic, self.strike, self.outline, self.shadow].iter().any(Option::is_some)
            || self.spacing.is_some()
            || self.underline.is_some()
    }

    /// What Word makes of text in a character style that says this, and that is `under` without it: bold
    /// turns bold into plain (ECMA-376 part 1, 17.7.3), and what is not bold leaves it.
    fn in_text(&self, under: &CharFormat) -> CharFormat {
        let switch = |under: bool, own: Option<bool>| under != own.unwrap_or(false);
        let apart = self.spacing.unwrap_or(under.spacing());
        let size = self.size.unwrap_or(under.half_points());
        let (underline, line) = self.underline.unwrap_or((under.underline, under.exact.line));
        let east_asian = self.east_asian.as_ref().or(under.exact.east_asian.as_ref());
        CharFormat {
            font: self.font.as_ref().unwrap_or(&under.font).clone(),
            size: size / 2,
            bold: switch(under.bold, self.bold),
            italic: switch(under.italic, self.italic),
            strike: switch(under.strike, self.strike),
            outline: switch(under.outline, self.outline),
            shadow: switch(under.shadow, self.shadow),
            color: self.color.unwrap_or(under.color),
            condense: apart <= -5,
            extend: apart >= 5,
            underline,
            vertical: self.vertical.unwrap_or(under.vertical),
            style: 0,
            exact: Exact {
                kerning: Kerning {
                    from: self.kerning.unwrap_or(under.exact.kerning.from),
                    ligatures: self.ligatures.unwrap_or(under.exact.kerning.ligatures),
                },
                line,
                east_asian: east_asian.cloned(),
                east_asian_signs: self.east_asian_signs.unwrap_or(under.exact.east_asian_signs),
                ..Exact::of(size, apart)
            },
        }
    }

    /// Writes it as the children of a `w:rPr`. Text is raised or lowered `by_name` if it is as Word's own
    /// superscript, or is not for all that its style says.
    fn write(&self, out: &mut String, by_name: Option<&str>) {
        fonts(out, self);
        let switches = [
            (["b", "bCs"].as_slice(), self.bold),
            (&["i", "iCs"], self.italic),
            (&["strike"], self.strike),
            (&["outline"], self.outline),
            (&["shadow"], self.shadow),
        ];
        for (words, on) in switches {
            let Some(on) = on else { continue };
            let off = if on { "" } else { " w:val=\"0\"" };
            words.iter().for_each(|word| write!(out, "<w:{word}{off}/>").unwrap());
        }
        if let Some(color) = self.color {
            let Rgb { red, green, blue } = color;
            match color {
                // Black is white on a dark ground, where nothing else is said.
                Rgb::BLACK => out.push_str("<w:color w:val=\"auto\"/>"),
                _ => write!(out, "<w:color w:val=\"{:02X}{:02X}{:02X}\"/>", red >> 8, green >> 8, blue >> 8)
                    .unwrap(),
            }
        }
        if let Some(n) = self.spacing {
            write!(out, "<w:spacing w:val=\"{n}\"/>").unwrap();
        }
        if let Some(from) = self.kerning {
            write!(out, "<w:kern w:val=\"{from}\"/>").unwrap();
        }
        if let Some(vertical) = self.vertical {
            write!(out, "<w:position w:val=\"{}\"/>", 2 * vertical.shift()).unwrap();
        }
        if let Some(size) = self.size {
            write!(out, "<w:sz w:val=\"{size}\"/><w:szCs w:val=\"{size}\"/>").unwrap();
        }
        if let Some((here, line)) = self.underline {
            let (kind, color) = underline(here);
            let kind = here.in_word(line).unwrap_or(kind);
            write!(out, "<w:u w:val=\"{kind}\"{color}/>").unwrap();
        }
        if let Some(word) = by_name {
            write!(out, "<w:vertAlign w:val=\"{word}\"/>").unwrap();
        }
        if let Some(kinds) = self.ligatures {
            write!(out, "<w14:ligatures w14:val=\"{}\"/>", ligatures(kinds)).unwrap();
        }
    }
}

/// How the styles of Word's numbers of notes raise them.
#[derive(Clone, Copy, PartialEq)]
enum Raised {
    /// By so many points, as Word can do it beside its superscript.
    ByPoints,
    /// As WriteNow does by itself, of a size and by points that need no saying: what is Word's superscript for whom
    /// opens the file there.
    AsNumber,
    /// As the Style menu does: Word's superscript.
    ByName,
}

/// How a text says that it is raised or lowered.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Height {
    /// As everything else, where it differs from its styles.
    Differs,
    /// As Word's own superscript and subscript.
    ByName,
    /// The same with its size, for the sign of a note that would without it be one as WriteNow makes them.
    Sign,
}

pub(super) struct Styles<'a> {
    metrics: &'a dyn Metrics,
    /// By number, from 0, which is none.
    names: Vec<Option<Named>>,
    /// What the character styles say, with what they are based on.
    says: Vec<Option<Says>>,
    sheet: StyleSheet,
    /// Line spacing in lines, of a document that came from Word.
    lines: Vec<(u8, Lines)>,
    /// What the styles of its file keep together: [`crate::of_word::WordFile::keeps`].
    keeps: Vec<(u8, [bool; 3])>,
    /// What else they say there: [`crate::of_word::WordFile::unseen`].
    unseen: Vec<(u8, Arc<Unseen>)>,
    /// Text of which no style says anything.
    default: CharFormat,
    /// The rulers of the paragraph styles as other programs see them.
    rulers: Vec<Option<Ruler>>,
    /// The tab stops that a style has in truth, where these programs see others: what differs from the style that it
    /// is based on. Behind a line stands what the file shows, as Word keeps these words also when somebody changes the
    /// style there.
    tabs: Vec<Option<String>>,
}

impl<'a> Styles<'a> {
    /// `edges` are how far headers and footers are from the paper's edge, if no empty lines are written for that.
    pub(super) fn new(
        doc: &Document,
        metrics: &'a dyn Metrics,
        origin: Edges,
        edges: Option<[i32; 2]>,
    ) -> Styles<'a> {
        let sheet = &doc.styles;
        let mut names: Vec<Option<Named>> = vec![None; usize::from(u8::MAX) + 1];
        // Names are the same whatever their capitals.
        let mut taken: HashSet<String> = HashSet::new();
        let mut ids: HashSet<String> = HashSet::new();
        for own in &OWN_STYLES {
            taken.insert(own.word_name.to_lowercase());
            ids.insert(own.id.to_lowercase());
            let of_doc = sheet.get(own.number);
            // Older documents have styles of their own under some of these numbers.
            let same = of_doc.is_some_and(|s| (s.kind == StyleKind::Character) == is_character(own.number));
            if own.number == style::BODY || same && of_doc.is_some_and(|s| s.name == own.name) {
                names[usize::from(own.number)] = Some(Named {
                    id: own.id.to_owned(),
                    name: own.word_name.to_owned(),
                    alias: None,
                    outline: None,
                    custom: own.word_name == own.name,
                    listed: LISTED.to_owned(),
                });
            }
        }
        // Those of a file of Word are called there what they were.
        for (n, here, in_file) in doc.word.iter().flat_map(|word| &word.names) {
            if sheet.get(*n).is_none_or(|s| s.name != *here) {
                continue;
            }
            if let Some(own) = &mut names[usize::from(*n)] {
                own.listed.clone_from(&in_file.listed);
                continue;
            }
            // Word tells names by their capitals.
            if names.iter().flatten().any(|other| other.name == in_file.name) {
                continue;
            }
            let id = in_file.id.chars().filter(|c| c.is_alphanumeric() || matches!(c, '-' | '_')).collect();
            let named = Named {
                id: free(id, "", &ids),
                name: in_file.name.clone(),
                alias: in_file.alias.then(|| clean(here)),
                // The file says it itself.
                outline: None,
                custom: in_file.custom,
                listed: in_file.listed.clone(),
            };
            taken.insert(named.name.to_lowercase());
            ids.insert(named.id.to_lowercase());
            names[usize::from(*n)] = Some(named);
        }
        for n in sheet.numbers() {
            if names[usize::from(n)].is_some() {
                continue;
            }
            let s = sheet.get(n).expect("one of the numbers");
            let known = word_name(&s.name).filter(|_| s.kind == StyleKind::Paragraph);
            let known = known.filter(|(id, name, _)| {
                !ids.contains(&id.to_lowercase()) && !taken.contains(&name.to_lowercase())
            });
            let named = match known {
                Some((id, name, outline)) => {
                    let alias = Some(clean(&s.name)).filter(|own| *own != capital(&name));
                    Named { id, name, alias, outline, custom: false, listed: LISTED.to_owned() }
                }
                None => {
                    let name = free(clean(&s.name), " ", &taken);
                    let letters: String = name.chars().filter(char::is_ascii_alphanumeric).collect();
                    let id = if letters.is_empty() { format!("Style{n}") } else { letters };
                    let outline = word_name(&s.name).and_then(|(.., level)| level);
                    let outline = outline.filter(|_| s.kind == StyleKind::Paragraph);
                    let id = free(id, "", &ids);
                    Named { id, name, alias: None, outline, custom: true, listed: LISTED.to_owned() }
                }
            };
            taken.insert(named.name.to_lowercase());
            ids.insert(named.id.to_lowercase());
            names[usize::from(n)] = Some(named);
        }
        let default = sheet.get(style::BODY).map(|s| CharFormat {
            font: s.chars.font.clone(),
            size: s.chars.size,
            exact: Exact {
                kerning: s.chars.exact.kerning,
                east_asian: s.chars.exact.east_asian.clone(),
                ..Exact::of(s.chars.half_points(), 0)
            },
            ..CharFormat::default()
        });
        let default = default.unwrap_or_default();
        let (rulers, tabs) = (Vec::new(), Vec::new());
        let lines = doc.word.as_ref().map(|word| word.lines.clone()).unwrap_or_default();
        let keeps = doc.word.iter().flat_map(|word| &word.keeps);
        let keeps = keeps.filter(|(n, name, _)| doc.styles.get(*n).is_some_and(|s| s.name == *name));
        let keeps = keeps.map(|(n, _, keeps)| (*n, *keeps)).collect();
        let unseen = doc.word.iter().flat_map(|word| &word.unseen);
        let unseen = unseen.filter(|(n, name, _)| doc.styles.get(*n).is_some_and(|s| s.name == *name));
        let unseen = unseen.map(|(n, _, unseen)| (*n, Arc::clone(unseen))).collect();
        let mut styles = Styles {
            metrics,
            names,
            says: Vec::new(),
            sheet: sheet.clone(),
            lines,
            keeps,
            unseen,
            default,
            rulers,
            tabs,
        };
        styles.says = (0..=u8::MAX).map(|n| styles.says(n).map(|(own, base)| own.on(&base))).collect();
        styles.rule(doc, origin, edges);
        styles
    }

    /// Decides what the file shows of the styles' tab stops. Word in a browser gives no tab of a paragraph any width
    /// if that takes one of its style's stops away. So a style has only those that all of its paragraphs have too, and
    /// these say themselves which others they have.
    fn rule<'d>(&mut self, doc: &'d Document, origin: Edges, edges: Option<[i32; 2]>) {
        let count = usize::from(u8::MAX) + 1;
        let mut common: Vec<Option<Vec<(i32, TabKind)>>> = vec![None; count];
        let notes = doc.footnotes.iter().map(|story| (story, style::FOOTNOTE));
        // The first is of a document without any, and has empty lines.
        let shown = |stories: &'d [Story]| stories.iter().filter(|story| story.shows());
        let headers = shown(&doc.headers).map(|story| (story, style::HEADER));
        let footers = shown(&doc.footers).map(|story| (story, style::FOOTER));
        for (story, own) in [(&doc.body, style::BODY)].into_iter().chain(notes).chain(headers).chain(footers)
        {
            let edges = edges.filter(|_| matches!(own, style::HEADER | style::FOOTER));
            let without = edges.and_then(|edges| super::without_blanks(story, own == style::FOOTER, edges));
            let paragraphs = without.unwrap_or(&story.paragraphs);
            self.common_tabs(doc, paragraphs, own, origin, &mut common);
        }

        let mut own: Vec<Option<Ruler>> = vec![None; count];
        for n in self.sheet.numbers() {
            let origin = if n == style::TABLE { IN_CELL } else { origin };
            let Some(s) = self.sheet.get(n) else { continue };
            let ruler = |para| Ruler { spacing: self.spacing(para, &s.chars, n), ..Ruler::new(para, origin) };
            own[usize::from(n)] = s.para.as_ref().map(ruler);
        }
        let (mut used, mut shown) = (vec![false; count], vec![true; count]);
        for n in self.sheet.numbers() {
            let Some(common) = &common[usize::from(n)] else { continue };
            for n in self.chain(n).into_iter().map(usize::from) {
                used[n] = true;
                shown[n] &= own[n].as_ref().is_none_or(|r| r.tabs.iter().all(|tab| common.contains(tab)));
            }
        }
        (self.rulers, self.tabs) = (vec![None; count], vec![None; count]);
        for n in self.sheet.numbers() {
            // As others see it, from the first style that it is based on.
            let mut seen: Vec<(i32, TabKind)> = Vec::new();
            let mut under = seen.clone();
            for at in self.chain(n).into_iter().rev().map(usize::from) {
                under.clone_from(&seen);
                let Some(own) = &own[at] else { continue };
                if !used[at] {
                    seen.clone_from(&own.tabs);
                } else if shown[at] {
                    seen.extend(own.tabs.iter().filter(|tab| !under.contains(tab)));
                    seen.sort_unstable_by_key(|(at, _)| *at);
                }
            }
            let Some(ruler) = own[usize::from(n)].clone() else { continue };
            let base = self.base(n).and_then(|base| own[usize::from(base)].as_ref());
            let truly = tab_words(&ruler.tabs, base.map_or(&[], |base| &base.tabs));
            let shown = tab_words(&seen, &under);
            self.tabs[usize::from(n)] = (truly != shown).then(|| format!("{truly}|{shown}"));
            self.rulers[usize::from(n)] = Some(Ruler { tabs: seen, ..ruler });
        }
    }

    /// Which tab stops all paragraphs of each style have.
    fn common_tabs(
        &self,
        doc: &Document,
        paragraphs: &[Paragraph],
        own: u8,
        origin: Edges,
        common: &mut [Option<Vec<(i32, TabKind)>>],
    ) {
        for p in paragraphs {
            for cell in p.table_before.iter().flat_map(|table| &table.cells) {
                self.common_tabs(
                    doc,
                    &cell.story.paragraphs,
                    style::TABLE,
                    origin.in_cell(doc, cell),
                    common,
                );
            }
            let n = self.number(if p.format.style == 0 { own } else { p.format.style }, own);
            let tabs = Ruler::of(p, &p.format, origin).tabs;
            match &mut common[usize::from(n)] {
                Some(common) => common.retain(|tab| tabs.contains(tab)),
                none => *none = Some(tabs),
            }
        }
    }

    /// A style and those that it is based on, one after the other.
    pub(super) fn chain(&self, n: u8) -> Vec<u8> {
        let mut chain = vec![n];
        while let Some(base) = self.base(chain[chain.len() - 1]).filter(|b| !chain.contains(b)) {
            chain.push(base);
        }
        chain
    }

    /// The style that one is based on, if there is one of its kind.
    fn base(&self, n: u8) -> Option<u8> {
        let kind = self.sheet.get(n)?.kind;
        self.sheet
            .bases(n)
            .first()
            .copied()
            .filter(|&b| b != n && self.sheet.get(b).is_some_and(|b| b.kind == kind))
    }

    /// What a character style says itself, and what those say that it is based on.
    fn says(&self, n: u8) -> Option<(Says, Says)> {
        self.sheet.get(n).filter(|s| s.kind == StyleKind::Character)?;
        let mut both = (Says::default(), Says::default());
        for n in self.chain(n).into_iter().rev() {
            let base = both.0.on(&both.1);
            both = (Says::of_style(self.sheet.get(n)?, &base), base);
        }
        Some(both)
    }

    /// How a style raises its text. Those of the notes' numbers do it by Word's own word for it if they can: Word in a
    /// browser knows no other.
    fn raised(&self, n: u8) -> Raised {
        let (Some(s), Some(says)) =
            (self.sheet.get(n).filter(|_| is_character(n)), &self.says[usize::from(n)])
        else {
            return Raised::ByPoints;
        };
        let (shift, usual) = (s.chars.vertical.shift(), number(n));
        match says.vertical {
            Some(_)
                if *says
                    == (Says {
                        size: Some(usual.half_points()),
                        vertical: Some(usual.vertical),
                        ..Says::default()
                    }) =>
            {
                Raised::AsNumber
            }
            Some(_) if shift > 0 && shift.unsigned_abs() == raise_of(&s.chars, self.metrics) => {
                Raised::ByName
            }
            _ => Raised::ByPoints,
        }
    }

    /// The number of the style that a paragraph has in the file: `own`, that of its story, if the document has
    /// not got the one it names.
    pub(super) fn number(&self, n: u8, own: u8) -> u8 {
        let has = |n: u8| self.sheet.get(n).is_some_and(|s| s.kind == StyleKind::Paragraph);
        [n, own].into_iter().find(|&n| has(n)).unwrap_or(style::BODY)
    }

    pub(super) fn id(&self, n: u8) -> &str {
        self.names[usize::from(n)].as_ref().map_or("Normal", |named| &named.id)
    }

    /// The ruler of a paragraph style as other programs see it, whose measures are from the page's margins, or in a
    /// cell from its edges.
    pub(super) fn ruler(&self, n: u8) -> Option<&Ruler> {
        self.rulers[usize::from(n)].as_ref()
    }

    /// Whether style `n` keeps a paragraph with the next one, all of it on one page, and begins a page with it.
    pub(super) fn keeps(&self, n: u8) -> [bool; 3] {
        self.keeps.iter().find(|(style, _)| *style == n).map(|(_, keeps)| *keeps).unwrap_or_default()
    }

    /// The line spacing of a paragraph of style `n` with text of this format, its tallest. As the file that the document
    /// came from had it, if that is as high as it is here.
    pub(super) fn spacing(&self, f: &ParaFormat, text: &CharFormat, n: u8) -> Option<Spacing> {
        let of = |style: u8| self.lines.iter().filter(move |(n, _)| *n == style).map(|(_, lines)| *lines);
        let lines = of(n).chain(of(0)).find(|&lines| spaced(lines, text, self.metrics) == f.line_spacing);
        Some(match (lines, f.line_spacing) {
            (Some(Lines::Times(lines)), _) => (lines, "auto"),
            (Some(Lines::Twips(twips)), _) if twips < 0 => (twips.saturating_neg(), "exact"),
            (Some(Lines::Twips(twips)), _) => (twips, "atLeast"),
            (None, LineSpacing::Flexible(t)) => (t.0, "atLeast"),
            (None, LineSpacing::Fixed(t)) => (t.0, "exact"),
        })
    }

    /// What a `w:rPr` says of text in a paragraph of style `n`: its character style, and what differs from what
    /// that and the paragraph's give it.
    pub(super) fn props(&self, f: &CharFormat, n: u8, height: Height) -> String {
        let mut out = String::new();
        let under = self.sheet.get(n).map_or(&self.default, |s| &s.chars);
        let style = usize::from(f.style);
        let known = match (&self.names[style], &self.says[style]) {
            (Some(named), Some(says)) => {
                write!(out, "<w:rStyle w:val=\"{}\"/>", named.id).unwrap();
                Says::all(&says.in_text(under))
            }
            _ => Says::all(under),
        };
        let mut says = Says::all(f).beside(&known);
        let raised = if f.style == 0 { Raised::ByPoints } else { self.raised(f.style) };
        let shift = f.vertical.shift();
        let by_name = if shift > 0 { "superscript" } else { "subscript" };
        let word = match (raised, height) {
            (Raised::AsNumber, _) if says.vertical.is_none() => None,
            (Raised::ByName, Height::Differs)
                if shift > 0 && shift.unsigned_abs() == raise_of(f, self.metrics) =>
            {
                says.vertical = None;
                None
            }
            (Raised::ByName, Height::ByName | Height::Sign) => {
                says.vertical = None;
                (shift < 0).then_some(by_name)
            }
            // Not raised twice where its style raises it too.
            (_, Height::ByName | Height::Sign) => {
                let level = Some(VerticalPosition::Normal);
                if height == Height::Sign {
                    says.size = Some(f.half_points());
                }
                says.vertical = if known.vertical == level { None } else { level };
                Some(by_name)
            }
            (Raised::ByPoints, Height::Differs) => None,
            (_, Height::Differs) => {
                says.vertical = Some(f.vertical);
                Some("baseline")
            }
        };
        says.write(&mut out, word);
        out
    }

    /// The same of the sign of a note that WriteNow made, by the number of the style that has its looks: it is raised
    /// by Word's own word for it, which is the only one that Word in a browser knows.
    pub(super) fn of_sign(&self, f: &CharFormat, n: u8, sign: u8) -> Option<String> {
        let usual = number(sign);
        if f.style != 0 || (f.half_points(), f.vertical) != (usual.half_points(), usual.vertical) {
            return None;
        }
        let known = Says::all(self.sheet.get(n).map_or(&self.default, |s| &s.chars));
        let mut says = Says::all(f).beside(&known);
        (says.size, says.vertical) = (None, Some(VerticalPosition::Normal));
        let mut out = String::new();
        says.write(&mut out, Some("superscript"));
        Some(out)
    }

    /// The part with the styles.
    pub(super) fn part(&self, doc: &Document, language: Option<&str>, numbers: &Numbers) -> String {
        let mut out = format!("{HEAD}<w:styles {SPACES}><w:docDefaults><w:rPrDefault><w:rPr>");
        let Kerning { from, ligatures: kinds } = self.default.exact.kerning;
        let own = Says {
            font: Some(self.default.font.clone()),
            east_asian: self.default.exact.east_asian.clone(),
            size: Some(self.default.half_points()),
            kerning: Some(from).filter(|&from| from != 0),
            ligatures: Some(kinds).filter(|&kinds| kinds != 0),
            ..Says::default()
        };
        let mut says = String::new();
        own.write(&mut says, None);
        if let Some(language) = language.filter(|l| is_language(l)) {
            add_language(&mut says, language);
        }
        out.push_str(&says);
        // WriteNow lets a page end after a paragraph's first line.
        let alone = !doc.word.as_ref().is_some_and(|word| word.widow_control);
        let alone = if alone { "<w:pPr><w:widowControl w:val=\"0\"/></w:pPr>" } else { "" };
        write!(out, "</w:rPr></w:rPrDefault><w:pPrDefault>{alone}</w:pPrDefault></w:docDefaults>").unwrap();
        for n in doc.styles.numbers() {
            let style = doc.styles.get(n).expect("one of the numbers");
            self.style(&mut out, n, style, numbers);
        }
        out.push_str("</w:styles>");
        out
    }

    fn style(&self, out: &mut String, n: u8, s: &Style, numbers: &Numbers) {
        let Some(named) = &self.names[usize::from(n)] else { return };
        let character = s.kind == StyleKind::Character;
        let (kind, default) = match (character, n) {
            (true, _) => ("character", ""),
            (false, style::BODY) => ("paragraph", " w:default=\"1\""),
            _ => ("paragraph", ""),
        };
        let custom = if named.custom { " w:customStyle=\"1\"" } else { "" };
        let tabs = self.tabs[usize::from(n)].as_ref().filter(|_| !character);
        let tabs = tabs.map(|tabs| format!(" o:tabs=\"{tabs}\"")).unwrap_or_default();
        write!(out, "<w:style w:type=\"{kind}\"{default}{custom} w:styleId=\"{}\"{tabs}>", named.id).unwrap();
        out.push_str("<w:name w:val=\"");
        escape(&named.name, out);
        out.push_str("\"/>");
        if let Some(alias) = &named.alias {
            out.push_str("<w:aliases w:val=\"");
            escape(alias, out);
            out.push_str("\"/>");
        }
        let base = self.base(n);
        if let Some(base) = base {
            write!(out, "<w:basedOn w:val=\"{}\"/>", self.id(base)).unwrap();
        }
        let next = if s.next == 0 { n } else { s.next };
        if !character && next != n && self.sheet.get(next).is_some_and(|s| s.kind == StyleKind::Paragraph) {
            write!(out, "<w:next w:val=\"{}\"/>", self.id(next)).unwrap();
        }
        out.push_str(&named.listed);
        let mut says = String::new();
        if let Some(ruler) = self.ruler(n).filter(|_| !character) {
            let under = base.map(|base| self.keeps(base)).unwrap_or_default();
            super::keep_words(&mut says, self.keeps(n).map(Some), under);
            let unseen = self.unseen.iter().find(|(style, _)| *style == n).map(|(_, unseen)| &**unseen);
            let mut unseen = unseen.cloned().unwrap_or_default();
            // Of the headings that Word knows it is known.
            if let Some(level) = named.outline {
                unseen.take("outlineLvl", Some(&level.to_string()));
            }
            says.push_str(unseen.at(Unseen::KEEPS));
            says.push_str(&numbers.words_of_style(n));
            says.push_str(unseen.at(Unseen::NUMBER));
            let in_full = numbers.has_indents(None, n, self);
            // Word in a browser sets lines without a word on them further apart than those of 240, so what the file
            // did not say it does not say here either.
            let single = Lines::Times(240);
            let says_lines = self.lines.iter().any(|(style, _)| *style == n);
            let without = Ruler { spacing: Some((240, "auto")), ..Ruler::default() };
            let under = match base {
                Some(base) => self.ruler(base),
                None => (!says_lines && self.lines.contains(&(0, single))).then_some(&without),
            };
            paragraph_format(&mut says, ruler, &[], under, in_full, &unseen);
            if !says.is_empty() {
                write!(out, "<w:pPr>{says}</w:pPr>").unwrap();
            }
        }
        let mut own = match self.says(n) {
            Some((own, _)) => own,
            None => {
                let base = base.and_then(|base| self.sheet.get(base)).map_or(&self.default, |b| &b.chars);
                Says::all(&s.chars).beside(&Says::all(base))
            }
        };
        // Quick Look of macOS and iOS takes no font from the document's defaults.
        if base.is_none() && !character {
            own.font.get_or_insert_with(|| s.chars.font.clone());
            own.size.get_or_insert(s.chars.half_points());
        }
        let raised = self.raised(n);
        match raised {
            Raised::ByPoints => {}
            Raised::AsNumber => (own.vertical, own.size) = (Some(VerticalPosition::Normal), None),
            Raised::ByName => own.vertical = None,
        }
        let mut says = String::new();
        own.write(&mut says, (raised != Raised::ByPoints).then_some("superscript"));
        if !says.is_empty() {
            write!(out, "<w:rPr>{says}</w:rPr>").unwrap();
        }
        out.push_str("</w:style>");
    }
}

/// What a style says of its tab stops beside those of the one under it, in words of WriteThen's own.
fn tab_words(own: &[(i32, TabKind)], under: &[(i32, TabKind)]) -> String {
    let gone = under.iter().filter(|(at, _)| !own.iter().any(|(a, _)| a == at));
    let gone = gone.map(|(at, _)| (at, "clear"));
    let new = own.iter().filter(|tab| !under.contains(tab)).map(|(at, kind)| (at, tab_word(*kind)));
    let mut tabs: Vec<_> = gone.chain(new).collect();
    tabs.sort_unstable();
    tabs.iter().map(|(at, word)| format!("{word} {at}")).collect::<Vec<_>>().join(" ")
}

fn is_character(n: u8) -> bool {
    matches!(n, style::FOOTNOTE_NUMBER | style::FOOTNOTE_REFERENCE)
}

/// What the number of a note looks like in a new document, by the number of its style.
pub(crate) fn number(n: u8) -> CharFormat {
    let size = if n == style::FOOTNOTE_NUMBER { 9 } else { 10 };
    CharFormat { size, vertical: VerticalPosition::Superscript(4), ..CharFormat::default() }
}

/// Says of text in which language it is, before what only newer versions of Word say.
pub(super) fn add_language(props: &mut String, language: &str) {
    let at = props.find("<w14:").unwrap_or(props.len());
    props.insert_str(at, &format!("<w:lang w:val=\"{language}\"/>"));
}

/// Whether it looks like the name of a language, "nl", "en-US" or "es-ES_tradnl".
pub(super) fn is_language(name: &str) -> bool {
    (2..=20).contains(&name.len())
        && name.bytes().all(|b| matches!(b, b'-' | b'_') || b.is_ascii_alphanumeric())
}

/// A name without what means something else in Word: a comma stands between two names of the same style.
fn clean(name: &str) -> String {
    name.split(',').map(str::trim).collect::<Vec<&str>>().join(" ").trim().to_owned()
}

fn capital(name: &str) -> String {
    let mut letters = name.chars();
    letters.next().into_iter().flat_map(char::to_uppercase).chain(letters).collect()
}

/// The name, with a number behind it if it is taken.
fn free(name: String, between: &str, taken: &HashSet<String>) -> String {
    if !name.is_empty() && !taken.contains(&name.to_lowercase()) {
        return name;
    }
    let name = if name.is_empty() { "Style".to_owned() } else { name };
    let mut more = (2..).map(|k| format!("{name}{between}{k}"));
    more.find(|name| !taken.contains(&name.to_lowercase())).expect("a free name")
}

/// Writes the fonts, if any are said.
fn fonts(out: &mut String, says: &Says) {
    let mut words = String::new();
    // `default` is what is without a word.
    if let Some(signs) = says.east_asian_signs {
        write!(words, " w:hint=\"{}\"", if signs { "eastAsia" } else { "default" }).unwrap();
    }
    let latin = says.font.iter().flat_map(|font| ["ascii", "hAnsi", "cs"].map(|kind| (kind, font)));
    for (kind, font) in latin.chain(says.east_asian.iter().map(|font| ("eastAsia", font))) {
        write!(words, " w:{kind}=\"").unwrap();
        escape(font, &mut words);
        words.push('"');
    }
    if !words.is_empty() {
        write!(out, "<w:rFonts{words}/>").unwrap();
    }
}
