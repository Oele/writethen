//! What of a Word document would be gone from its file if WriteThen saved it there.
//!
//! [`LeftOut`] counts what did not come in at all. This looks through the file by itself for what came in only in
//! part: marks of changes, borders, fields that Word keeps up to date. It knows what comes back into the file and what
//! nobody misses there (docs/docx.md); whatever else a file has counts as a loss too, so that nothing goes in silence
//! because nobody thought of it.

use std::collections::HashSet;

use super::left_out::LeftOut;
use super::package::{Package, Text};
use super::{address, field_kind};
use crate::docx::xml::{Element, Event, Node, Ns, Xml};
use crate::of_word::is_kept;
use crate::words::Language;

/// One kind of what can be lost, in the order in which it is told.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Loss {
    Comments,
    Changes,
    Pictures,
    /// Text boxes and other drawings, whose text comes as paragraphs.
    Boxes,
    /// Where pictures stand beside the text, their frames and effects.
    Looks,
    Bands,
    Documents,
    Fields,
    InnerLinks,
    Formulas,
    Endnotes,
    NoteNumbers,
    Hidden,
    Capitals,
    Highlight,
    Borders,
    /// Less than single: a document has no such spacing, and only a style can say it of itself (`of_word.rs`).
    TightLines,
    DropCaps,
    Effects,
    Pages,
    Direction,
    NestedTables,
    /// Tables with a row that fits on no page, which are text here.
    TallRows,
    Tables,
    Forms,
    Signature,
    Fonts,
    Other,
    Damaged,
    /// Of the document as it is now: pictures that Word cannot show, pages that are too large for it, and settings that
    /// it has no place for.
    Unseen,
    TooLarge,
    Own,
}

impl Loss {
    pub const ALL: [Loss; 32] = [
        Loss::Comments,
        Loss::Changes,
        Loss::Pictures,
        Loss::Boxes,
        Loss::Looks,
        Loss::Bands,
        Loss::Documents,
        Loss::Fields,
        Loss::InnerLinks,
        Loss::Formulas,
        Loss::Endnotes,
        Loss::NoteNumbers,
        Loss::Hidden,
        Loss::Capitals,
        Loss::Highlight,
        Loss::Borders,
        Loss::TightLines,
        Loss::DropCaps,
        Loss::Effects,
        Loss::Pages,
        Loss::Direction,
        Loss::NestedTables,
        Loss::TallRows,
        Loss::Tables,
        Loss::Forms,
        Loss::Signature,
        Loss::Fonts,
        Loss::Other,
        Loss::Damaged,
        Loss::Unseen,
        Loss::TooLarge,
        Loss::Own,
    ];

    /// What it is called: one of them, and more, where they are counted.
    fn named(self) -> [&'static str; 2] {
        let same = |name| [name; 2];
        match self {
            Loss::Comments => ["1 comment", "{} comments"],
            Loss::Changes => same("the tracked changes"),
            Loss::Pictures => ["1 picture that it cannot show", "{} pictures that it cannot show"],
            Loss::Boxes => ["1 text box or drawing", "{} text boxes and drawings"],
            Loss::Looks => ["the place or the looks of 1 picture", "the place or the looks of {} pictures"],
            Loss::Bands => ["1 header or footer", "{} headers or footers"],
            Loss::Documents => ["1 document within it", "{} documents within it"],
            Loss::Fields => same("fields that Word brings up to date, such as a table of contents"),
            Loss::InnerLinks => same("links within the document"),
            Loss::Formulas => ["1 formula", "{} formulas"],
            Loss::Endnotes => same("the endnotes, which become footnotes"),
            Loss::NoteNumbers => same("how the notes are numbered or where they stand"),
            Loss::Hidden => same("hidden text, which is hidden no more"),
            Loss::Capitals => same("small caps and all caps"),
            Loss::Highlight => same("highlighting"),
            Loss::Borders => same("borders and background colours"),
            Loss::TightLines => same("line spacing of less than single"),
            Loss::DropCaps => same("drop caps"),
            Loss::Effects => same("text effects"),
            Loss::Pages => same("some of the page settings"),
            Loss::Direction => same("text that runs from right to left or upright"),
            Loss::NestedTables => same("tables within tables"),
            Loss::TallRows => same("tables with a row that is longer than a page, which become text"),
            Loss::Tables => same("some of the looks of the tables"),
            Loss::Forms => same("fields to fill in"),
            Loss::Signature => same("the digital signature"),
            Loss::Fonts => same("the fonts within the file"),
            Loss::Other => same("something that WriteThen does not know"),
            Loss::Damaged => same("what could not be read of the damaged file"),
            Loss::Unseen => ["1 picture, which Word cannot show", "{} pictures, which Word cannot show"],
            Loss::TooLarge => same("the size of the pages"),
            Loss::Own => same("settings that only WriteThen has"),
        }
    }
}

/// What would be lost, each with how often.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Losses([usize; Loss::ALL.len()]);

impl Losses {
    /// How many bytes of a file they are.
    pub(crate) const BYTES: usize = 4 * Loss::ALL.len();

    pub(crate) fn bytes(&self) -> [u8; Losses::BYTES] {
        let mut bytes = [0; Losses::BYTES];
        for (place, n) in bytes.as_chunks_mut::<4>().0.iter_mut().zip(self.0) {
            *place = u32::try_from(n).unwrap_or(u32::MAX).to_le_bytes();
        }
        bytes
    }

    pub(crate) fn of_bytes(bytes: &[u8; Losses::BYTES]) -> Losses {
        let of = |k: usize| u32::from_le_bytes([0, 1, 2, 3].map(|i| bytes[4 * k + i])) as usize;
        Losses(std::array::from_fn(of))
    }

    pub fn add(&mut self, loss: Loss, count: usize) {
        self.0[loss as usize] += count;
    }

    pub fn has(&self, loss: Loss) -> bool {
        self.0[loss as usize] > 0
    }

    pub fn is_empty(&self) -> bool {
        self.0.iter().all(|n| *n == 0)
    }

    /// These and others.
    pub fn and(mut self, others: Losses) -> Losses {
        Loss::ALL.into_iter().for_each(|loss| self.add(loss, others.0[loss as usize]));
        self
    }

    /// Those of which there is nothing among others.
    pub fn beside(mut self, others: &Losses) -> Losses {
        Loss::ALL.into_iter().filter(|&loss| others.has(loss)).for_each(|loss| self.0[loss as usize] = 0);
        self
    }

    /// As a list in a sentence: "3 comments, the tracked changes and highlighting". None if there is nothing.
    pub fn said(&self, language: Language) -> Option<String> {
        let names = Loss::ALL.into_iter().filter_map(|loss| {
            let [one, more] = loss.named();
            match self.0[loss as usize] {
                0 => None,
                1 => Some(language.say(one, "left out")),
                n => Some(language.say(&more.replace("{}", &n.to_string()), "left out")),
            }
        });
        let names: Vec<String> = names.collect();
        match names.as_slice() {
            [] => None,
            [one] => Some(one.clone()),
            [first @ .., last] => Some(language.say(&format!("{} and {last}", first.join(", ")), "left out")),
        }
    }

    /// Those of a file, of whose styles the text uses these.
    pub(super) fn of(package: &Package, used: &HashSet<String>, left_out: &LeftOut) -> Losses {
        let mut scan = Scan::default();
        let bands = package.bands.values();
        let parts = [&package.document, &package.footnotes, &package.endnotes].into_iter().chain(bands);
        parts.for_each(|part| scan.part(part));
        scan.sections(&package.document.text);
        scan.styles(&package.styles, used);
        scan.settings(&package.settings);
        let mut lost = scan.lost;
        // Things that are parts of their own.
        for (name, loss) in [
            ("_xmlsignatures/", Loss::Signature),
            ("word/fonts/", Loss::Fonts),
            ("word/activex/", Loss::Forms),
            ("word/vbaproject.bin", Loss::Other),
            ("docmetadata/", Loss::Other),
        ] {
            lost.add(loss, usize::from(package.has_part_in(name)));
        }
        lost.add(Loss::Comments, left_out.comments);
        lost.add(Loss::Changes, left_out.deletions);
        lost.add(Loss::Pictures, left_out.pictures + left_out.drawings);
        lost.add(Loss::Boxes, left_out.diagrams);
        lost.add(Loss::Bands, left_out.bands);
        lost.add(Loss::TallRows, left_out.tall_rows);
        lost.add(Loss::Documents, left_out.documents);
        lost.add(Loss::Formulas, left_out.formulas);
        lost.add(Loss::Effects, usize::from(left_out.too_large));
        lost.add(Loss::Damaged, usize::from(left_out.damaged));
        lost
    }
}

/// What a drawing has in it.
#[derive(Default)]
struct Drawn {
    /// How deep it is in the part.
    depth: usize,
    pictures: usize,
    shapes: usize,
    boxes: usize,
    objects: usize,
    /// It stands beside the text, or looks as no picture does here.
    is_special: bool,
}

/// A field while it is read.
#[derive(Default)]
struct Instruction {
    text: String,
    /// It is whole, and what comes now is what the field shows.
    shows: bool,
    /// Another field is a part of it.
    is_nested: bool,
    /// It goes back into the file with what it shows: if there is something, all in one paragraph.
    is_kept: bool,
    has_text: bool,
    has_paragraphs: bool,
    simple: bool,
}

#[derive(Default)]
struct Scan {
    lost: Losses,
    fields: Vec<Instruction>,
    drawings: Vec<Drawn>,
    /// The text of this run is said to run from right to left.
    is_leftward: bool,
    /// Somebody may change a part of a text that is protected.
    has_exceptions: bool,
}

/// Whose looks they are.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Of {
    Text,
    /// The sign at the end of a paragraph, of which nothing is seen but its height.
    Mark,
    Style,
}

impl Scan {
    fn lose(&mut self, loss: Loss) {
        self.lost.add(loss, 1);
    }

    fn lose_if(&mut self, loss: Loss, is_lost: bool) {
        self.lost.add(loss, usize::from(is_lost));
    }

    /// Looks through a part with text.
    fn part(&mut self, part: &Text) {
        let mut xml = Xml::new(&part.text);
        // For each open element what its end means.
        let mut ends: Vec<Open> = Vec::new();
        let mut tables = 0;
        while let Some(event) = xml.next() {
            let e = match event {
                Event::Start(e) => e,
                Event::End => {
                    match ends.pop() {
                        Some(Open::Table) => tables -= 1,
                        Some(Open::Drawing) => self.end_drawing(),
                        Some(Open::Field) => self.end_field(),
                        _ => {}
                    }
                    continue;
                }
                Event::Text(text) => {
                    let is_instruction = matches!(ends.last(), Some(Open::Instruction));
                    if let Some(field) = self.fields.last_mut().filter(|f| is_instruction && !f.shows) {
                        field.text.push_str(&text);
                    } else if !text.trim().is_empty() {
                        self.show_in_fields();
                    }
                    if self.is_leftward && text.contains(runs_left) {
                        self.is_leftward = false;
                        self.lose(Loss::Direction);
                    }
                    continue;
                }
            };
            let open = match e.ns {
                Ns::Mc if e.name == "AlternateContent" => Open::Alternate(false),
                Ns::Mc => {
                    if let Some(Open::Alternate(read)) = ends.last_mut() {
                        if *read || !super::is_known(&e) {
                            xml.skip();
                            continue;
                        }
                        *read = true;
                    }
                    Open::Nothing
                }
                Ns::W => match e.name {
                    "rPr" => {
                        let node = xml.node(e);
                        self.of_text(&node, Of::Text);
                        let is_on = |name| node.child(name).is_some_and(|n| super::on(n));
                        self.is_leftward = is_on("rtl") || is_on("cs");
                        continue;
                    }
                    "pPr" | "tblPr" | "tblPrEx" | "trPr" | "tcPr" | "sdtPr" => {
                        let node = xml.node(e);
                        self.properties(&node);
                        self.lose_if(Loss::TightLines, node.name == "pPr" && is_tight(&node));
                        continue;
                    }
                    // White as paper is, unless there is a picture.
                    "background" => {
                        let node = xml.node(e);
                        let color = node.get("color").unwrap_or("auto");
                        let has_picture =
                            node.children.iter().flat_map(|n| &n.children).any(|n| n.name == "fill");
                        self.lose_if(Loss::Borders, has_picture || !is_white(color));
                        continue;
                    }
                    // Sections are compared with each other.
                    "sectPr" => {
                        xml.skip();
                        continue;
                    }
                    "del" | "moveFrom" => {
                        self.lose(Loss::Changes);
                        xml.skip();
                        continue;
                    }
                    "fldChar" => {
                        let node = xml.node(e);
                        self.field_sign(&node);
                        continue;
                    }
                    _ => self.word(&e, part, &mut tables),
                },
                // What stands in the place of a formula is counted where it is read.
                Ns::M => {
                    xml.skip();
                    continue;
                }
                Ns::Pic if e.name == "pic" => {
                    let node = xml.node(e);
                    if let Some(drawn) = self.drawings.last_mut() {
                        drawn.pictures += 1;
                        drawn.is_special |= is_special(&node);
                    }
                    continue;
                }
                _ => {
                    self.drawing(&e);
                    Open::Nothing
                }
            };
            ends.push(open);
        }
        self.fields.clear();
        self.drawings.clear();
    }

    fn word(&mut self, e: &Element, part: &Text, tables: &mut usize) -> Open {
        match e.name {
            "tab" | "ptab" | "br" | "cr" | "sym" | "noBreakHyphen" | "drawing" | "pict" | "object" => {
                self.show_in_fields();
            }
            "p" => self.fields.iter_mut().for_each(|field| field.has_paragraphs = true),
            _ => {}
        }
        match e.name {
            "r" => self.is_leftward = false,
            "permStart" => self.has_exceptions = true,
            "tbl" => {
                *tables += 1;
                self.lose_if(Loss::NestedTables, *tables > 1);
                return Open::Table;
            }
            "drawing" | "pict" | "object" => {
                self.drawings.push(Drawn { depth: self.drawings.len(), ..Drawn::default() });
                return Open::Drawing;
            }
            "instrText" => return Open::Instruction,
            "fldSimple" => {
                self.begin_field(e.get("instr").unwrap_or_default().to_owned(), true);
                self.show_field();
                return Open::Field;
            }
            "hyperlink" => {
                let is_outside = e.get_in(Ns::R, "id").and_then(|id| part.outside(id)).is_some();
                self.lose_if(Loss::InnerLinks, !is_outside && !self.is_in_contents());
            }
            "txbxContent" => {
                if let Some(drawn) = self.drawings.last_mut() {
                    drawn.boxes += 1;
                }
            }
            "endnoteReference" => self.lose(Loss::Endnotes),
            "footnoteReference" => {
                let own = e.get("customMarkFollows").is_some_and(|v| !matches!(v, "0" | "false" | "off"));
                self.lose_if(Loss::NoteNumbers, own);
            }
            "control" => self.lose(Loss::Forms),
            // The mark of a text that was put in, or that came from elsewhere.
            "ins" | "moveTo" | "numberingChange" => self.lose(Loss::Changes),
            name if name.starts_with("customXml") && name.contains("Range")
                || name.starts_with("moveFromRange")
                || name.starts_with("moveToRange") => {}
            // They are read as they are, are counted where they are read, or are nobody's.
            "document"
            | "body"
            | "hdr"
            | "ftr"
            | "footnotes"
            | "footnote"
            | "endnotes"
            | "endnote"
            | "p"
            | "t"
            | "tab"
            | "ptab"
            | "br"
            | "cr"
            | "tr"
            | "tc"
            | "tblGrid"
            | "gridCol"
            | "tblGridChange"
            | "bookmarkStart"
            | "bookmarkEnd"
            | "proofErr"
            | "lastRenderedPageBreak"
            | "commentRangeStart"
            | "commentRangeEnd"
            | "commentReference"
            | "separator"
            | "continuationSeparator"
            | "footnoteRef"
            | "endnoteRef"
            | "noBreakHyphen"
            | "softHyphen"
            | "sym"
            | "pgNum"
            | "smartTag"
            | "smartTagPr"
            | "customXml"
            | "customXmlPr"
            | "attr"
            | "sdt"
            | "sdtContent"
            | "sdtEndPr"
            | "annotationRef"
            | "delText"
            | "delInstrText"
            | "altChunk"
            | "altChunkPr"
            | "matchSrc"
            | "subDoc"
            | "objectEmbed"
            | "objectLink"
            | "permEnd"
            | "placeholder"
            | "docPart"
            | "movie" => {}
            _ => self.lose(Loss::Other),
        }
        Open::Nothing
    }

    // Fields.

    fn field_sign(&mut self, node: &Node) {
        match node.get("fldCharType") {
            Some("begin") => {
                self.lose_if(Loss::Forms, node.child("ffData").is_some());
                self.begin_field(String::new(), false);
            }
            Some("separate") => self.show_field(),
            Some("end") => {
                // One without a result.
                self.show_field();
                self.end_field();
            }
            _ => {}
        }
    }

    fn begin_field(&mut self, text: String, simple: bool) {
        if let Some(around) = self.fields.last_mut().filter(|f| !f.shows) {
            around.is_nested = true;
        }
        self.fields.push(Instruction { text, simple, ..Instruction::default() });
    }

    fn show_field(&mut self) {
        let Some(field) = self.fields.last_mut().filter(|f| !f.shows) else { return };
        field.shows = true;
        let (text, is_nested) = (field.text.trim().to_owned(), field.is_nested);
        let word = text.split_whitespace().next().unwrap_or_default().to_ascii_uppercase();
        let is_in_contents = self.is_in_contents_but_last();
        match word.as_str() {
            // What stands in a table of contents is a part of it.
            _ if is_in_contents => {}
            "FORMTEXT" | "FORMCHECKBOX" | "FORMDROPDOWN" => self.lose(Loss::Forms),
            "HYPERLINK" if address(&text).is_some() => {}
            "HYPERLINK" => self.lose(Loss::InnerLinks),
            // These are counted as formulas, or are the sign itself.
            "EQ" | "SYMBOL" => {}
            "" => {}
            _ if !is_nested && field_kind(&text).is_some() => {}
            _ if !is_nested && is_kept(&text) && !self.fields.iter().any(|field| field.is_kept) => {
                self.fields.last_mut().expect("it was there").is_kept = true;
            }
            _ => self.lose(Loss::Fields),
        }
    }

    fn end_field(&mut self) {
        let Some(field) = self.fields.pop() else { return };
        self.lose_if(Loss::Fields, field.is_kept && (!field.has_text || field.has_paragraphs));
    }

    /// There is something in the fields that show what comes now.
    fn show_in_fields(&mut self) {
        self.fields.iter_mut().filter(|field| field.shows).for_each(|field| field.has_text = true);
    }

    fn is_in_contents(&self) -> bool {
        self.fields.iter().any(Instruction::is_contents)
    }

    fn is_in_contents_but_last(&self) -> bool {
        self.fields.iter().rev().skip(1).any(Instruction::is_contents)
    }

    // Drawings.

    fn drawing(&mut self, e: &Element) {
        let Some(drawn) = self.drawings.last_mut() else { return };
        match (e.ns, e.name) {
            (Ns::Wp, "anchor") => drawn.is_special = true,
            (Ns::A, "hlinkClick") => drawn.is_special = true,
            (Ns::Wps, "wsp") => drawn.shapes += 1,
            // What a shape is filled with is read as a picture.
            (Ns::A, "blip") => drawn.pictures += 1,
            (_, "OLEObject") => drawn.objects += 1,
            (Ns::V, "imagedata") => drawn.pictures += 1,
            (
                Ns::V,
                "shape" | "rect" | "roundrect" | "oval" | "line" | "polyline" | "arc" | "curve" | "image",
            ) => {
                drawn.shapes += 1;
                let style = e.get("style").unwrap_or_default().replace(' ', "");
                drawn.is_special |=
                    ["position:absolute", "rotation:", "flip:"].iter().any(|s| style.contains(s));
                drawn.is_special |= e.get("stroked").is_some_and(|v| matches!(v, "t" | "true" | "1"));
            }
            _ => {}
        }
    }

    fn end_drawing(&mut self) {
        let Some(drawn) = self.drawings.pop() else { return };
        let Drawn { depth, pictures, shapes, boxes, objects, is_special } = drawn;
        (0..objects).for_each(|_| self.lose(Loss::Documents));
        // One without a picture or a text in it is counted where it is read.
        let is_older_picture = boxes == 0 && shapes == pictures;
        self.lose_if(Loss::Boxes, boxes > 0 || (pictures > 0 && shapes > 0 && !is_older_picture));
        self.lose_if(Loss::Looks, pictures > 0 && is_special);
        // What is within another one belongs to that.
        if let Some(around) = self.drawings.last_mut().filter(|_| depth > 0) {
            around.boxes += boxes;
        }
    }

    // Properties.

    fn properties(&mut self, node: &Node) {
        match node.name {
            "rPr" => self.of_text(node, Of::Style),
            "pPr" => self.of_paragraph(node),
            "sdtPr" => self.of_control(node),
            _ => self.of_table(node),
        }
    }

    fn of_text(&mut self, node: &Node, of: Of) {
        for n in &node.children {
            let is_on = super::on(n);
            let val = n.val().unwrap_or_default();
            let is_seen = of != Of::Mark
                || matches!(n.name, "ins" | "del" | "moveFrom" | "moveTo" | "rPrChange" | "vanish");
            let lost = match (n.ns, n.name) {
                _ if !is_seen => continue,
                (
                    Ns::W14,
                    "glow" | "shadow" | "reflection" | "textOutline" | "textFill" | "scene3d" | "props3d",
                ) => Loss::Effects,
                // As it is read elsewhere: signs of newer versions, and what an older one does with them.
                (Ns::Mc, "AlternateContent") => {
                    if let Some(read) = n.children.iter().find(|n| super::is_known(n)) {
                        self.of_text(read, of);
                    }
                    continue;
                }
                // How letters are joined and figures stand, which newer versions say of all text.
                (Ns::W14 | Ns::Other, _) => continue,
                (Ns::W, "ins" | "del" | "moveFrom" | "moveTo" | "rPrChange") => Loss::Changes,
                (Ns::W, "caps" | "smallCaps") if is_on => Loss::Capitals,
                (Ns::W, "vanish") if is_on => Loss::Hidden,
                (Ns::W, "highlight") if !matches!(val, "none" | "white") => Loss::Highlight,
                (Ns::W, "shd") if has_color(n) => Loss::Highlight,
                (Ns::W, "bdr") if is_line(n) => Loss::Borders,
                // Two lines through the text are one here.
                (Ns::W, "emboss" | "imprint" | "dstrike") if is_on => Loss::Effects,
                (Ns::W, "effect" | "em") if val != "none" => Loss::Effects,
                (Ns::W, "u") if !matches!(val, "" | "none") && has_own_color(n, node) => Loss::Effects,
                (Ns::W, "w") if !is_as_wide(val) => Loss::Effects,
                (Ns::W, "fitText" | "eastAsianLayout") => Loss::Effects,
                (Ns::W, "rtl" | "cs") if is_on && of == Of::Style => Loss::Direction,
                (
                    Ns::W,
                    "rStyle" | "rFonts" | "b" | "bCs" | "i" | "iCs" | "caps" | "smallCaps" | "strike"
                    | "dstrike" | "outline" | "shadow" | "emboss" | "imprint" | "noProof" | "snapToGrid"
                    | "vanish" | "webHidden" | "color" | "spacing" | "w" | "kern" | "position" | "sz"
                    | "szCs" | "highlight" | "u" | "effect" | "bdr" | "shd" | "vertAlign" | "rtl" | "cs"
                    | "em" | "lang" | "specVanish" | "oMath",
                ) => continue,
                _ => Loss::Other,
            };
            self.lose(lost);
        }
    }

    fn of_paragraph(&mut self, node: &Node) {
        for n in &node.children {
            let lost = match (n.ns, n.name) {
                (Ns::W, "rPr") => {
                    self.of_text(n, Of::Mark);
                    continue;
                }
                (Ns::W, "pPrChange") => Loss::Changes,
                (Ns::W, "framePr") if n.get("dropCap").is_some_and(|kind| kind != "none") => Loss::DropCaps,
                (Ns::W, "framePr") => Loss::Boxes,
                (Ns::W, "pBdr") if n.children.iter().any(|n| is_line(n)) => Loss::Borders,
                (Ns::W, "shd") if has_color(n) => Loss::Borders,
                (Ns::W, "bidi") if super::on(n) => Loss::Direction,
                // A line down the page at a tab stop.
                (Ns::W, "tabs") if n.children.iter().any(|tab| tab.val() == Some("bar")) => Loss::Borders,
                // Letters that are spread over the line.
                (Ns::W, "jc") if n.val().is_some_and(|v| v.ends_with("istribute")) => Loss::Effects,
                (
                    Ns::W,
                    "pStyle"
                    | "keepNext"
                    | "keepLines"
                    | "pageBreakBefore"
                    | "widowControl"
                    | "numPr"
                    | "suppressLineNumbers"
                    | "pBdr"
                    | "shd"
                    | "tabs"
                    | "suppressAutoHyphens"
                    | "kinsoku"
                    | "wordWrap"
                    | "overflowPunct"
                    | "topLinePunct"
                    | "autoSpaceDE"
                    | "autoSpaceDN"
                    | "bidi"
                    | "adjustRightInd"
                    | "snapToGrid"
                    | "spacing"
                    | "ind"
                    | "contextualSpacing"
                    | "mirrorIndents"
                    | "suppressOverlap"
                    | "jc"
                    | "textDirection"
                    | "textAlignment"
                    | "textboxTightWrap"
                    | "outlineLvl"
                    | "divId"
                    | "cnfStyle"
                    | "sectPr",
                ) => continue,
                (Ns::W, _) => Loss::Other,
                _ => continue,
            };
            self.lose(lost);
        }
    }

    /// A table, a row or a cell.
    fn of_table(&mut self, node: &Node) {
        // Stripes and the like: what is so many hundredths dark is a shade.
        let is_plain = |v: &str| matches!(v, "clear" | "nil" | "solid") || v.starts_with("pct");
        for n in &node.children {
            let lost = match (n.ns, n.name) {
                // Of a row alone.
                (Ns::W, "shd") if node.name == "tblPrEx" && has_color(n) => Loss::Tables,
                (Ns::W, "shd") if n.val().is_some_and(|v| !is_plain(v)) => Loss::Tables,
                (Ns::W, "hidden") if super::on(n) => Loss::Hidden,
                (Ns::W, name) if name.ends_with("Change") || matches!(name, "ins" | "del" | "cellMerge") => {
                    Loss::Changes
                }
                (Ns::W, "cellIns" | "cellDel") => Loss::Changes,
                (Ns::W, "tblCellSpacing") if n.get("w").is_some_and(|w| w != "0") => Loss::Tables,
                // From corner to corner.
                (Ns::W, "tcBorders")
                    if n.children.iter().any(|n| matches!(n.name, "tl2br" | "tr2bl") && is_line(n)) =>
                {
                    Loss::Tables
                }
                (Ns::W, "bidiVisual") if super::on(n) => Loss::Direction,
                (
                    Ns::W,
                    "tblStyle"
                    | "tblpPr"
                    | "tblOverlap"
                    | "bidiVisual"
                    | "tblStyleRowBandSize"
                    | "tblStyleColBandSize"
                    | "tblW"
                    | "jc"
                    | "tblInd"
                    | "tblBorders"
                    | "shd"
                    | "tblLayout"
                    | "tblCellMar"
                    | "tblLook"
                    | "tblCellSpacing"
                    | "tblCaption"
                    | "tblDescription"
                    | "cnfStyle"
                    | "divId"
                    | "gridBefore"
                    | "gridAfter"
                    | "wBefore"
                    | "wAfter"
                    | "cantSplit"
                    | "trHeight"
                    | "tblHeader"
                    | "hidden"
                    | "tcW"
                    | "gridSpan"
                    | "hMerge"
                    | "vMerge"
                    | "tcBorders"
                    | "noWrap"
                    | "tcMar"
                    | "textDirection"
                    | "tcFitText"
                    | "vAlign"
                    | "hideMark"
                    | "headers",
                ) => continue,
                (Ns::W, _) => Loss::Other,
                _ => continue,
            };
            self.lose(lost);
        }
    }

    /// A content control: a place to fill something in, or only the mark that something came from Word's own
    /// collection, such as a page number, or that a program needs to find it again.
    fn of_control(&mut self, node: &Node) {
        /// What somebody sees of it who has the document before them.
        const SEEN: [&str; 10] = [
            "alias",
            "checkbox",
            "comboBox",
            "dataBinding",
            "date",
            "dropDownList",
            "picture",
            "repeatingSection",
            "repeatingSectionItem",
            "showingPlcHdr",
        ];
        let is = |names: &[&str]| node.children.iter().any(|n| names.contains(&n.name));
        if is(&["citation", "bibliography"]) {
            self.lose(Loss::Fields);
        } else if is(&SEEN) {
            self.lose(Loss::Forms);
        }
    }

    // The document as a whole.

    /// The first section's page is that of all, as far as a document has a place for its settings.
    fn sections(&mut self, text: &str) {
        let mut xml = Xml::new(text);
        let mut first: Option<Vec<String>> = None;
        // How far headers and footers are from the edge of the paper, which one hardly sees a point of.
        let edges = |node: &Node| {
            let margins = node.child("pgMar");
            ["header", "footer"].map(|band| margins.and_then(|n| super::twips(n.get(band)?)).unwrap_or(720))
        };
        let mut before: Option<[i32; 2]> = None;
        let mut has_bands = false;
        while let Some(event) = xml.next() {
            let Event::Start(e) = event else { continue };
            if e.is(Ns::W, "sectPrChange") {
                self.lose(Loss::Changes);
                xml.skip();
            }
            if !e.is(Ns::W, "sectPr") {
                continue;
            }
            let node = xml.node(e);
            self.lose_if(Loss::Changes, node.child("sectPrChange").is_some());
            let is_first = first.is_none();
            let page = page(&node);
            let is_other = first.get_or_insert_with(|| page.clone()) != &page;
            has_bands |=
                node.children.iter().any(|n| matches!(n.name, "headerReference" | "footerReference"));
            let (edges, first_edges) = (edges(&node), *before.get_or_insert_with(|| edges(&node)));
            let is_far = edges.iter().zip(first_edges).any(|(here, there)| (here - there).abs() > 40);
            self.lose_if(Loss::Pages, has_bands && is_far);
            let of_page = |n: &Node| match n.name {
                "vAlign" => n.val() != Some("top"),
                "lnNumType" | "pgBorders" => true,
                "pgNumType" => {
                    let is_other =
                        n.get("fmt").is_some_and(|f| f != "decimal") || n.get("chapStyle").is_some();
                    is_other || !is_first && n.get("start").is_some()
                }
                "cols" => {
                    let widths: HashSet<_> =
                        n.children.iter().filter(|c| c.name == "col").map(|c| c.get("w")).collect();
                    n.get("sep").is_some_and(|v| matches!(v, "1" | "true" | "on")) || widths.len() > 1
                }
                "type" => matches!(n.val(), Some("evenPage" | "oddPage")),
                _ => false,
            };
            self.lose_if(Loss::Pages, is_other || node.children.iter().any(of_page));
            for n in &node.children {
                match n.name {
                    "bidi" => self.lose_if(Loss::Direction, super::on(n)),
                    "textDirection" => self.lose_if(Loss::Direction, n.val().is_some_and(|v| v != "lrTb")),
                    "footnotePr" => self.lose_if(Loss::NoteNumbers, is_other_note(n)),
                    _ => {}
                }
            }
        }
    }

    /// The styles that the text has, and those that these are based on.
    fn styles(&mut self, text: &str, used: &HashSet<String>) {
        let mut xml = Xml::new(text);
        let mut styles: Vec<Node> = Vec::new();
        while let Some(event) = xml.next() {
            let Event::Start(e) = event else { continue };
            if e.is(Ns::W, "style") {
                styles.push(xml.node(e));
            } else if e.ns == Ns::W && matches!(e.name, "rPrDefault" | "pPrDefault") {
                let node = xml.node(e);
                node.children.iter().for_each(|n| self.properties(n));
            }
        }
        let of = |name: &str| {
            styles.iter().find(|s| s.get("styleId") == Some(name)).and_then(|s| s.child("basedOn")?.val())
        };
        let mut wanted: HashSet<&str> = HashSet::new();
        let normal =
            styles.iter().filter(|s| s.get("default").is_some_and(|v| matches!(v, "1" | "true" | "on")));
        for name in normal.filter_map(|s| s.get("styleId")).chain(used.iter().map(String::as_str)) {
            let mut next = Some(name);
            while let Some(name) = next.filter(|name| wanted.insert(name)) {
                next = of(name);
            }
        }
        for style in styles.iter().filter(|s| s.get("styleId").is_some_and(|id| wanted.contains(id))) {
            // What a table's style says of its first row, of every second one…
            let parts = style.children.iter().filter(|n| n.name == "tblStylePr").flat_map(|n| &n.children);
            let looks = |n: &&Node| matches!(n.name, "rPr" | "pPr" | "tblPr" | "trPr" | "tcPr");
            style.children.iter().chain(parts).filter(looks).for_each(|n| self.properties(n));
        }
    }

    fn settings(&mut self, text: &str) {
        let mut xml = Xml::new(text);
        while let Some(event) = xml.next() {
            let Event::Start(e) = event else { continue };
            if e.ns != Ns::W || e.name == "settings" {
                continue;
            }
            let node = xml.node(e);
            match node.name {
                "footnotePr" => self.lose_if(Loss::NoteNumbers, is_other_note(&node)),
                "gutterAtTop" | "bookFoldPrinting" | "bookFoldRevPrinting" | "printTwoOnOne" => {
                    self.lose_if(Loss::Pages, super::on(&node));
                }
                "mailMerge" => self.lose(Loss::Other),
                "documentProtection" => {
                    let is_on = node.get("enforcement").is_some_and(|v| matches!(v, "1" | "true" | "on"));
                    let has_places = node.get("edit") == Some("forms") || self.has_exceptions;
                    self.lose_if(Loss::Forms, is_on && has_places);
                }
                _ => {}
            }
        }
    }
}

/// What the end of an element means.
enum Open {
    Nothing,
    Alternate(bool),
    Table,
    Drawing,
    Instruction,
    Field,
}

impl Instruction {
    fn is_contents(&self) -> bool {
        let word = self.text.split_whitespace().next().unwrap_or_default().to_ascii_uppercase();
        self.shows && !self.simple && matches!(word.as_str(), "TOC" | "INDEX" | "TOA" | "BIBLIOGRAPHY")
    }
}

/// What a section says of its page that a whole document has alike.
fn page(node: &Node) -> Vec<String> {
    let says = |name: &str, what: &[(&str, &str)]| -> Vec<String> {
        let n = node.child(name);
        what.iter().map(|&(name, usual)| n.and_then(|n| n.get(name)).unwrap_or(usual).to_owned()).collect()
    };
    let columns = node.child("cols").and_then(|n| n.get("num")).unwrap_or("1") != "1";
    [
        says("pgSz", &[("w", ""), ("h", "")]),
        says("pgMar", &[("left", ""), ("right", ""), ("top", ""), ("bottom", ""), ("gutter", "0")]),
        says("paperSrc", &[("first", "0"), ("other", "0")]),
        says("cols", &[("num", "1")]),
        if columns { says("cols", &[("space", "720")]) } else { Vec::new() },
    ]
    .concat()
}

/// Whether notes are numbered otherwise than 1, 2, 3 to the end, or stand elsewhere than at the foot of the page.
fn is_other_note(node: &Node) -> bool {
    let val = |name: &str| node.child(name).and_then(|n| n.val());
    val("numFmt").is_some_and(|v| v != "decimal")
        || val("numRestart").is_some_and(|v| v != "continuous")
        || val("pos").is_some_and(|v| v != "pageBottom")
}

/// Whether a paragraph's lines are closer to each other than those of its font.
fn is_tight(node: &Node) -> bool {
    let Some(spacing) = node.child("spacing") else { return false };
    let lines = spacing.get("line").and_then(super::twips);
    lines.is_some_and(|n| n < 240) && matches!(spacing.get("lineRule"), None | Some("auto"))
}

fn is_line(node: &Node) -> bool {
    node.val().is_some_and(|kind| !matches!(kind, "nil" | "none"))
}

/// Whether an underline has another colour than the letters above it, as far as these properties tell.
fn has_own_color(line: &Node, props: &Node) -> bool {
    let known = |color: Option<&str>| color.filter(|c| *c != "auto").map(str::to_ascii_lowercase);
    let Some(line) = known(line.get("color")) else { return false };
    match props.child("color") {
        Some(letters) => line != known(letters.val()).as_deref().unwrap_or("000000"),
        None => line != "000000" && props.child("rStyle").is_none(),
    }
}

/// Whether there is something behind the text: a colour or a pattern.
fn has_color(node: &Node) -> bool {
    let fill = node.get("fill").unwrap_or("auto");
    let has_pattern = !matches!(node.val(), None | Some("clear" | "nil"));
    has_pattern || !is_white(fill)
}

/// Whether a colour is that of the paper.
fn is_white(color: &str) -> bool {
    color == "auto" || color.eq_ignore_ascii_case("ffffff")
}

/// Whether letters are as wide as those of their font, as far as anybody sees.
fn is_as_wide(scale: &str) -> bool {
    scale.trim_end_matches('%').parse().is_ok_and(|scale: i32| (97..=103).contains(&scale))
}

/// Whether a letter is one of a writing that runs from right to left.
fn runs_left(c: char) -> bool {
    matches!(c, '\u{590}'..='\u{8ff}' | '\u{fb1d}'..='\u{fdff}' | '\u{fe70}'..='\u{fefc}' | '\u{10800}'..='\u{10fff}' | '\u{1e800}'..='\u{1efff}')
}

/// Whether a picture has a frame, a form or an effect that it would lose.
fn is_special(node: &Node) -> bool {
    let of = |names: &[&str]| {
        let mut node = Some(node);
        for name in names {
            node = node.and_then(|n| n.children.iter().find(|c| c.name == *name));
        }
        node
    };
    let line = of(&["spPr", "ln"])
        .is_some_and(|n| !n.children.is_empty() && !n.children.iter().any(|c| c.name == "noFill"));
    let form = of(&["spPr", "custGeom"]).is_some()
        || of(&["spPr", "prstGeom"]).is_some_and(|n| n.get_in(Ns::None, "prst").is_some_and(|p| p != "rect"));
    let has_effect = |n: &Node| !n.children.is_empty();
    let effect = ["effectLst", "effectDag", "scene3d", "sp3d"]
        .iter()
        .any(|name| of(&["spPr", name]).is_some_and(has_effect));
    // How its colours are changed. What newer versions have besides, such as the drawing that it was made of, says how
    // the picture came about.
    let blip = of(&["blipFill", "blip"]).is_some_and(|blip| {
        blip.children
            .iter()
            .filter(|n| n.name != "extLst")
            .any(|n| n.name != "alphaModFix" || n.get_in(Ns::None, "amt").is_some_and(|amt| amt != "100000"))
    });
    let turned = of(&["spPr", "xfrm"]).and_then(|n| n.get_in(Ns::None, "rot")?.parse().ok());
    turned.is_some_and(|rot: i32| rot % 5_400_000 != 0)
        || line
        || form
        || effect
        || blip
        || of(&["nvPicPr", "cNvPr", "hlinkClick"]).is_some()
}
