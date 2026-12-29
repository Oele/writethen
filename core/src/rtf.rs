//! Writing a document as RTF.
//!
//! WriteNow can save as "RTF (Microsoft Word)"; WriteThen's RTF is written from the RTF
//! specification, not from WriteNow's output, but uses the same conventions where WriteNow's
//! export shows them: a 1-inch left and right page margin with paragraph indents relative to
//! it, no tab stops besides a paragraph's own (`\deftab31680`), Condense and Extend as one point
//! less or more letter spacing (`\expnd-4`, `\expnd4`), and Strike Thru as `\strike`. `rtf_read.rs`
//! reads it back the same but for what its test names.

use std::collections::BTreeSet;
use std::fmt::Write;
use std::sync::Arc;

use crate::document::{Break, Cell, Document, Paragraph, Story, Table, special};
use crate::format::{
    Alignment, CharFormat, LineSpacing, ParaFormat, Rgb, Room, TabKind, Underline, VerticalPosition,
};
use crate::graphic::Graphic;
use crate::layout::{self, Metrics};
use crate::mac_roman;
use crate::sections::{Section, has_facing_pages, sections};
use crate::style::{self, Style, StyleKind, affects};
use crate::table::{INSET, line};
use crate::units::Twips;

/// The page margin that paragraph indents are given relative to, and what stands for it in a column:
/// half the room between two columns that WriteNow takes when a file says nothing (RT2 page).
pub(crate) const MARGIN: Twips = Twips::inches(1);
pub(crate) const COLUMN_MARGIN: Twips = Twips(180);
/// The text starts this far below the header, which itself starts as far from the paper's edge (P1).
pub(crate) const BELOW_BAND: i32 = 300;

/// The end of a section is that of its last paragraph. Apple's reader knows no sections and would join the two
/// paragraphs, but it reads what `\nonshppict` tells Word and LibreOffice to leave out.
const END_OF_SECTION: &str = "{\\nonshppict\\par}\\sect\n";

/// How large, in half points, the end of the paragraph is that parts a table from the paragraph it stands before, where a
/// section starts with that one.
pub(crate) const FILLER: u16 = 2;

/// The PNG file of a whole picture, where the application gives one: the core cannot draw text.
pub type Pngs<'a> = &'a dyn Fn(&Graphic) -> Option<Arc<[u8]>>;

/// Writes `doc` as RTF. `metrics` tell which tab stop a tab with a leader goes to.
pub fn to_rtf(doc: &Document, metrics: &dyn Metrics) -> String {
    to_rtf_with(doc, metrics, &|_| None)
}

/// The same with the PNG files that `png` has beside the QuickDraw pictures.
pub fn to_rtf_with(doc: &Document, metrics: &dyn Metrics, png: Pngs) -> String {
    write(doc, metrics, false, &|out, graphic| picture(out, graphic, png(graphic).as_deref()))
}

/// The same of what was copied. Its last paragraph has no end: another program would put that in too, and part
/// the line in which a word is pasted.
pub fn clip_to_rtf(doc: &Document, metrics: &dyn Metrics, png: Pngs) -> String {
    write(doc, metrics, true, &|out, graphic| picture(out, graphic, png(graphic).as_deref()))
}

/// What was copied as the text of an RTFD package, in which macOS keeps pictures as files of their own: `file` gives
/// the name of a picture's file, or None for one that is to come as the QuickDraw picture it is.
pub fn clip_to_rtfd(
    doc: &Document,
    metrics: &dyn Metrics,
    file: &dyn Fn(&Graphic) -> Option<String>,
) -> String {
    write(doc, metrics, true, &|out, graphic| match file(graphic) {
        Some(name) => attachment(out, graphic, &name),
        None => picture(out, graphic, None),
    })
}

/// `picture` writes a picture.
fn write(
    doc: &Document,
    metrics: &dyn Metrics,
    goes_on: bool,
    picture: &dyn Fn(&mut String, &Graphic),
) -> String {
    let columns = doc.paper.columns > 1;
    let mut w = Writer {
        doc,
        metrics,
        picture,
        origin: if columns { COLUMN_MARGIN } else { MARGIN },
        fonts: Vec::new(),
        colors: vec![Rgb::BLACK],
        rooms: doc.has_rooms(),
        sections: sections(doc, metrics),
        facing: doc.paper.alternate || has_facing_pages(doc),
        goes_on,
    };
    // The first is what other programs take where nothing is said.
    if let Some(body) = doc.styles.get(style::BODY) {
        w.collect_format(&body.chars);
    }
    for story in std::iter::once(&doc.body).chain(&doc.headers).chain(&doc.footers).chain(&doc.footnotes) {
        w.collect(story);
    }
    for style in doc.styles.0.iter().flatten() {
        w.collect_format(&style.chars);
    }

    let mut out = String::from("{\\rtf1\\mac\\deff0\n{\\fonttbl");
    for (i, name) in w.fonts.iter().enumerate() {
        // The codes of these fonts are signs, which other programs show by that charset.
        let kind = if has_signs(name) { "ftech\\fcharset2" } else { "fnil" };
        write!(out, "{{\\f{i}\\{kind} {};}}", name_text(name)).unwrap();
    }
    out.push_str("}\n{\\colortbl");
    for c in &w.colors {
        write!(out, "\\red{}\\green{}\\blue{};", c.red >> 8, c.green >> 8, c.blue >> 8).unwrap();
    }
    out.push_str("}\n{\\stylesheet");
    for n in doc.styles.numbers() {
        w.style(&mut out, n, doc.styles.get(n).expect("one of the numbers"));
    }
    out.push_str("}\n{\\*\\generator WriteThen;}\n");
    w.page(&mut out);
    w.story(&mut out, &doc.body, style::BODY, &mut 0);
    out.push('}');
    out
}

/// Whether a font has a sign of its own for every code (SY1).
fn has_signs(font: &str) -> bool {
    mac_roman::shown_in(font, 'a') != 'a'
}

/// A name in one of the tables, where a semicolon would end it.
fn name_text(name: &str) -> String {
    escape(&name.replace(';', ","), false)
}

struct Writer<'a> {
    doc: &'a Document,
    metrics: &'a dyn Metrics,
    picture: &'a dyn Fn(&mut String, &Graphic),
    /// What paragraph indents are given relative to.
    origin: Twips,
    fonts: Vec<&'a str>,
    colors: Vec<Rgb>,
    /// Whether there is room between any paragraphs, which then all say theirs.
    rooms: bool,
    sections: Vec<Section>,
    /// Whether left and right pages differ, in their margins or in what they have at the top and the bottom.
    facing: bool,
    /// Whether the text where it goes in goes on after the last paragraph.
    goes_on: bool,
}

impl<'a> Writer<'a> {
    /// Takes the fonts and colours a story uses into the tables.
    fn collect(&mut self, story: &'a Story) {
        for p in &story.paragraphs {
            for cell in p.table_before.iter().flat_map(|t| &t.cells) {
                self.color(cell.format.fill);
                self.collect(&cell.story);
            }
            p.runs().iter().for_each(|r| self.collect_format(&r.format));
            p.mark.iter().for_each(|f| self.collect_format(f));
        }
    }

    fn collect_format(&mut self, format: &'a CharFormat) {
        if !self.fonts.contains(&&*format.font) {
            self.fonts.push(&format.font);
        }
        self.color(format.color);
    }

    fn color(&mut self, color: Rgb) {
        if !self.colors.contains(&color) {
            self.colors.push(color);
        }
    }

    fn style(&self, out: &mut String, n: u8, style: &Style) {
        out.push('\n');
        if style.kind == StyleKind::Character {
            write!(out, "{{\\*\\cs{n}").unwrap();
            if style.transparent() {
                out.push_str("\\additive");
            }
            if style.based_on != 0 && style.char_defines & affects::STYLE == affects::STYLE {
                // What it is based on may have them on.
                out.push_str("\\b0\\i0\\outl0\\shad0\\strike0\\expnd0\\ulnone");
            }
            self.char_format(out, &style.chars, Some(style.char_defines));
        } else {
            write!(out, "{{\\s{n}").unwrap();
            if let Some(para) = &style.para {
                let origin = if n == style::TABLE { Twips(0) } else { self.origin };
                paragraph_format(out, para, origin, self.rooms.then_some(para.room), &[]);
            }
            self.char_format(out, &style.chars, None);
            write!(out, "\\snext{}", if style.next == 0 { n } else { style.next }).unwrap();
        }
        if style.based_on != 0 {
            write!(out, "\\sbasedon{}", style.based_on).unwrap();
        }
        write!(out, " {};}}", name_text(&style.name)).unwrap();
    }

    /// The paper, its margins and how pages and footnotes are numbered.
    fn page(&self, out: &mut String) {
        let (paper, numbering) = (&self.doc.paper, &self.doc.numbering);
        let [inside, outside] = paper.binding.map(|b| b.0);
        let width = paper.width.0 + inside + outside;
        write!(out, "\\paperw{width}\\paperh{}", paper.height.0).unwrap();
        // Of a page with columns the binding margins are a part of the margins; otherwise RTF has one, at
        // the left.
        let gutter = if paper.columns > 1 { 0 } else { inside };
        let margin = self.origin.0;
        write!(out, "\\margl{}\\margr{}", margin + inside - gutter, margin + outside).unwrap();
        // The bands' heights are from the edge of what WriteNow prints on.
        write!(out, "\\margt{}", paper.header.0 + BELOW_BAND).unwrap();
        write!(out, "\\margb{}", paper.footer.0 + BELOW_BAND).unwrap();
        if gutter != 0 {
            write!(out, "\\gutter{gutter}").unwrap();
        }
        if paper.alternate {
            out.push_str("\\margmirror");
        }
        if width > paper.height.0 {
            out.push_str("\\landscape");
        }
        if self.facing {
            out.push_str("\\facingp");
        }
        if paper.fractional {
            out.push_str("\\fracwidth");
        }
        write!(out, "\\deftab31680\\ftnbj\\pgnstart{}", numbering.first_page).unwrap();
        writeln!(out, "\\ftnstart{}", numbering.first_note).unwrap();
    }

    /// Begins a section, the first or one that starts so.
    fn section(&self, out: &mut String, n: usize, starts: Break) {
        let section = &self.sections[n];
        let kind = match starts {
            _ if n == 0 => "sbknone",
            Break::None => "sbknone",
            Break::Page => "sbkpage",
            Break::Column => "sbkcol",
        };
        // Without a footer of its own it has that of the one before.
        let below = self.sections[..=n].iter().rev().find_map(|s| s.below_footer(self.doc, self.metrics));
        write!(out, "\\sectd\\{kind}\\headery0\\footery{}", below.unwrap_or(0)).unwrap();
        if section.from_second.is_some() {
            out.push_str("\\titlepg");
        }
        if self.doc.paper.columns > 1 {
            write!(out, "\\cols{}\\colsx{}", self.doc.paper.columns, 2 * COLUMN_MARGIN.0).unwrap();
        }
        out.push('\n');
        // Those of the first page come first.
        let kinds = section.kinds(self.doc);
        let first = kinds.iter().filter(|(_, kinds)| kinds.contains(&"first")).map(|(band, _)| (*band, "f"));
        let sides = kinds.iter().flat_map(|(band, kinds)| {
            // With left and right pages one for both is there for each: not every program shows it on both.
            let [right, left] = ["default", "even"].map(|kind| kinds.contains(&kind));
            let sides = match (right, left || right && !has_facing_pages(self.doc)) {
                (true, true) if !self.facing => &[""][..],
                (true, true) => &["l", "r"],
                (true, false) => &["r"],
                (false, true) => &["l"],
                (false, false) => &[],
            };
            sides.iter().map(|side| (*band, *side))
        });
        for ((is_footer, n), side) in first.chain(sides) {
            let (word, own, story) = match is_footer {
                true => ("footer", style::FOOTER, &self.doc.footers[n]),
                false => ("header", style::HEADER, &self.doc.headers[n]),
            };
            writeln!(out, "{{\\{word}{side}").unwrap();
            self.story(out, story, own, &mut { usize::MAX });
            out.push_str("}\n");
        }
    }

    /// The section that starts with a paragraph of the main text, or only with its text and not the table before it.
    fn section_at(&self, at: (usize, bool)) -> Option<usize> {
        self.sections.binary_search_by_key(&at, |section| section.at).ok()
    }

    /// Writes a story's paragraphs. Those that name no style have `own`; `notes` counts the main text's so far.
    fn story(&self, out: &mut String, story: &Story, own: u8, notes: &mut usize) {
        // RTF changes headers and footers between paragraphs, where a new section starts.
        let section_at = |at| if own == style::BODY { self.section_at(at) } else { None };
        for (i, p) in story.paragraphs.iter().enumerate() {
            let mut breaks = p.break_before;
            if let Some(n) = section_at((i, false)) {
                self.section(out, n, breaks);
                breaks = if i == 0 { breaks } else { Break::None };
            }
            if let Some(table) = &p.table_before {
                out.push_str(break_word(std::mem::take(&mut breaks)));
                let left = table.left(self.doc.paper.column_width().as_points());
                self.table(out, table, Twips((left * 20.0).round() as i32) - self.origin, notes);
                if let Some(n) = section_at((i, true)) {
                    // A section ends with a paragraph, and here with one that hardly shows.
                    writeln!(out, "\\pard\\plain\\sl-20\\slmult0\\fs{FILLER}\\sect").unwrap();
                    self.section(out, n, Break::None);
                }
            }
            out.push_str(break_word(breaks));
            out.push_str("\\pard");
            if p.keep {
                out.push_str("\\keep");
                if story.paragraphs.get(i + 1).is_some_and(|next| next.keep && !next.keep_anew) {
                    out.push_str("\\keepn");
                }
            }
            self.paragraph(out, p, room_beside_tables(story, i), own, None, notes);
            let is_open = self.goes_on && own == style::BODY && i + 1 == story.paragraphs.len();
            out.push_str(match section_at((i + 1, false)) {
                Some(_) => END_OF_SECTION,
                None if is_open => "",
                None => "\\par\n",
            });
        }
    }

    /// Writes a paragraph's format and text, in a cell this wide or on the page.
    fn paragraph(
        &self,
        out: &mut String,
        p: &Paragraph,
        room: Room,
        own: u8,
        cell: Option<Twips>,
        notes: &mut usize,
    ) {
        write!(out, "\\s{}", if p.format.style == 0 { own } else { p.format.style }).unwrap();
        // A leader is a tab stop's, in a document a tab's own (LD1).
        let mut leaders = Vec::new();
        if p.runs().iter().any(|r| r.leader.is_some()) {
            let width = cell.unwrap_or(self.doc.paper.column_width());
            for (at, stop) in layout::stops_in_word(p, self.metrics, width) {
                leaders.extend(stop.zip(p.leader_at(at)));
            }
        }
        let origin = if cell.is_some() { Twips(0) } else { self.origin };
        paragraph_format(out, &p.format, origin, self.rooms.then_some(room), &leaders);
        let mut offset = 0;
        for run in p.runs() {
            let signs = has_signs(&run.format.font);
            out.push_str("\\plain");
            self.char_format(out, &run.format, None);
            out.push(' ');
            for c in p.text()[offset..offset + run.len].chars() {
                match c {
                    special::FOOTNOTE => {
                        out.push_str("\\chftn ");
                        if let Some(note) = self.doc.footnotes.get(*notes) {
                            *notes += 1;
                            out.push_str("{\\footnote\n");
                            // A footnote holds no footnotes.
                            self.story(out, note, style::FOOTNOTE, &mut { usize::MAX });
                            out.push('}');
                        }
                    }
                    special::FOOTNOTE_NUMBER => out.push_str("\\chftn "),
                    special::PAGE_NUMBER => out.push_str("\\chpgn "),
                    special::DATE => out.push_str("\\chdate "),
                    special::TIME => out.push_str("\\chtime "),
                    special::GRAPHIC => run.graphic.iter().for_each(|g| (self.picture)(out, g)),
                    // The section has said it, or it is an unknown field, which has no RTF form.
                    c if ('\u{e000}'..='\u{e0ff}').contains(&c) => {}
                    c => {
                        let sign = mac_roman::shown_in(&run.format.font, c);
                        if mac_roman::in_chicago(sign) == Some(c) {
                            write!(out, "\\u{}\\'{:02x}", u32::from(sign), u32::from(c)).unwrap();
                        } else {
                            out.push_str(&escape(c.encode_utf8(&mut [0; 4]), signs));
                        }
                    }
                }
            }
            offset += run.len;
        }
        // The mark's own format, which the next paragraph's text may go on with.
        if let Some(mark) = &p.mark
            && p.runs().last().is_none_or(|r| r.format != *mark)
        {
            out.push_str("\\plain");
            self.char_format(out, mark, None);
        }
    }

    /// Writes a table with its left edge at `left`, a row for each height at which a cell
    /// starts. A cell that is higher than its row goes on in the next one. WriteNow writes its
    /// cells as paragraphs with fields between them, which no program reads as a table (X1).
    fn table(&self, out: &mut String, table: &Table, left: Twips, notes: &mut usize) {
        let tops: BTreeSet<i16> = table.cells.iter().map(|c| c.rect.top).collect();
        let tops: Vec<i16> = tops.into_iter().collect();
        let points = |n: i16| Twips::points(i32::from(n));
        for (r, &top) in tops.iter().enumerate() {
            let below = tops.get(r + 1).copied();
            // Next cells share the line between them, so a cell ends where the next one starts.
            let mut row: Vec<&Cell> =
                table.cells.iter().filter(|c| c.rect.top <= top && c.rect.bottom - 1 > top).collect();
            row.sort_by_key(|c| c.rect.left);
            let first = row.first().map_or(0, |c| c.rect.left);
            write!(
                out,
                "\\trowd\\trgaph{}{}\\trleft{}\\trrh{}",
                Twips::points(INSET as i32).0,
                match table.ruler.alignment {
                    Alignment::Left | Alignment::Justify => "",
                    Alignment::Center => "\\trqc",
                    Alignment::Right => "\\trqr",
                },
                (left + points(first)).0,
                points(below.unwrap_or(table.rect.bottom - 1) - top).0
            )
            .unwrap();
            for cell in &row {
                if cell.rect.top < top {
                    out.push_str("\\clvmrg");
                } else if below.is_some_and(|below| cell.rect.bottom - 1 > below) {
                    out.push_str("\\clvmgf");
                }
                for (side, word) in ["t", "r", "b", "l"].iter().enumerate() {
                    if let Some(kind) = border(cell.format.borders[side][0]) {
                        write!(out, "\\clbrdr{word}{kind}").unwrap();
                    }
                }
                if cell.format.fill != Rgb::WHITE {
                    let index = self.colors.iter().position(|c| *c == cell.format.fill).unwrap_or(0);
                    write!(out, "\\clcbpat{index}").unwrap();
                }
                write!(out, "\\cellx{}", (left + points(cell.rect.right - 1)).0).unwrap();
            }
            out.push('\n');
            for cell in &row {
                if cell.rect.top == top {
                    for (i, p) in cell.story.paragraphs.iter().enumerate() {
                        out.push_str(if i == 0 { "\\pard\\intbl" } else { "\\par\n\\pard\\intbl" });
                        let width = crate::table::text_width(cell);
                        self.paragraph(out, p, p.format.room, style::TABLE, Some(width), notes);
                    }
                } else {
                    out.push_str("\\pard\\intbl");
                }
                out.push_str("\\cell\n");
            }
            out.push_str("\\row\n");
        }
    }

    /// The words for a format after `\plain`, or for the attributes a character style sets.
    fn char_format(&self, out: &mut String, f: &CharFormat, sets: Option<u32>) {
        let set = |bit: u32| sets.is_none_or(|sets| sets & bit == bit);
        if f.style != 0 {
            write!(out, "\\cs{}", f.style).unwrap();
        }
        if set(affects::FONT) {
            let font = self.fonts.iter().position(|n| f.font == *n).unwrap_or(0);
            write!(out, "\\f{font}").unwrap();
        }
        if set(affects::SIZE) {
            write!(out, "\\fs{}", u32::from(f.size) * 2).unwrap();
        }
        if set(affects::STYLE) {
            let flags = [
                (f.bold, "\\b"),
                (f.italic, "\\i"),
                (f.outline, "\\outl"),
                (f.shadow, "\\shad"),
                (f.strike, "\\strike"),
                (f.condense, "\\expnd-4"),
                (f.extend, "\\expnd4"),
            ];
            flags.iter().filter(|(on, _)| *on).for_each(|(_, word)| out.push_str(word));
            if sets.is_some() && !flags.iter().any(|(on, _)| *on) && f.underline == Underline::None {
                // A style that makes text plain.
                out.push_str("\\b0\\i0\\ulnone");
            }
            out.push_str(match f.underline {
                Underline::None => "",
                Underline::Single => "\\ul",
                Underline::Double => "\\uldb",
                Underline::Thick => "\\ulth",
                Underline::Dotted => "\\uld",
                Underline::Dashed => "\\uldash",
                // RTF has no gray or charcoal underline; these are the nearest kinds.
                Underline::Gray => "\\ul",
                Underline::Charcoal => "\\ulth",
            });
        }
        if set(affects::SUPER_SUB) {
            match f.vertical {
                VerticalPosition::Normal if sets.is_none() => {}
                VerticalPosition::Normal => out.push_str("\\up0"),
                VerticalPosition::Superscript(n) => write!(out, "\\up{}", 2 * u16::from(n)).unwrap(),
                VerticalPosition::Subscript(n) => write!(out, "\\dn{}", 2 * u16::from(n)).unwrap(),
            }
        }
        if set(affects::COLOR) && (f.color != Rgb::BLACK || sets.is_some()) {
            let index = self.colors.iter().position(|c| *c == f.color).unwrap_or(0);
            write!(out, "\\cf{index}").unwrap();
        }
    }
}

/// A cell's line of the Borders dialog's styles, also as a line inside the table keeps them.
fn border(style: u8) -> Option<&'static str> {
    Some(match style & 0x7f {
        line::NONE => return None,
        _ if line::is_hairline(style) => "\\brdrs\\brdrw5",
        line::THICK => "\\brdrs\\brdrw40",
        // Half of one is what each cell has of a double line between them.
        line::DOUBLE | 0x02 => "\\brdrdb\\brdrw20",
        _ if line::is_dotted(style) => "\\brdrdot\\brdrw20",
        _ => "\\brdrs\\brdrw20",
    })
}

fn break_word(kind: Break) -> &'static str {
    match kind {
        Break::None => "",
        Break::Page => "\\page\n",
        Break::Column => "\\column\n",
    }
}

/// Writes a picture as the QuickDraw picture it is, scaled and cropped as it shows. With a `png` it comes in
/// two forms, as programs of today write it: those that know `\\shppict` take the PNG, others the second
/// (RT4 pair).
fn picture(out: &mut String, graphic: &Graphic, png: Option<&[u8]>) {
    let png = png.and_then(|png| Some((png, png_size(png)?)));
    if let Some((png, [width, height])) = png {
        out.push_str("{\\*\\shppict");
        one_picture(out, graphic, "pngblip", [width, height].map(i64::from), png);
        out.push_str("}{\\nonshppict");
    }
    let pict = graphic.pict();
    // A QuickDraw picture starts with its size in bytes, then its frame.
    let side = |n: usize| pict.get(2 + 2 * n..4 + 2 * n).map_or(0, |b| i16::from_be_bytes([b[0], b[1]]));
    let side = |n: usize| i64::from(side(n));
    one_picture(out, graphic, "macpict", [side(3) - side(1), side(2) - side(0)], pict);
    if png.is_some() {
        out.push('}');
    }
}

/// Writes a picture that is a file beside the text, as macOS writes one: the sign after it is for programs that
/// do not know the word.
fn attachment(out: &mut String, graphic: &Graphic, name: &str) {
    let [top, left, bottom, right] = graphic.frame().map(|points| (points * 20.0).round() as i32);
    write!(out, "{{{{\\NeXTGraphic {name} \\width{} \\height{}\n}}\\'c2}}", right - left, bottom - top)
        .unwrap();
}

/// The width and height in pixels of a PNG file; None if it is none.
fn png_size(png: &[u8]) -> Option<[u32; 2]> {
    let head = png.strip_prefix(b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR")?;
    let side = |at: usize| Some(u32::from_be_bytes(head.get(at..at + 4)?.try_into().ok()?));
    Some([side(0)?, side(4)?])
}

/// One form of a picture: `size` is its data's own, in pixels.
fn one_picture(out: &mut String, graphic: &Graphic, form: &str, size: [i64; 2], data: &[u8]) {
    let ([top, left, bottom, right], shown) = (graphic.picture(), graphic.frame());
    let twips = |points: f64| (points * 20.0).round() as i32;
    write!(
        out,
        "{{\\pict\\{form}\\picw{}\\pich{}\\picwgoal{}\\pichgoal{}",
        size[0],
        size[1],
        twips(right - left),
        twips(bottom - top)
    )
    .unwrap();
    let crops =
        [("t", shown[0] - top), ("l", shown[1] - left), ("b", bottom - shown[2]), ("r", right - shown[3])];
    for (side, crop) in crops {
        if crop != 0.0 {
            write!(out, "\\piccrop{side}{}", twips(crop)).unwrap();
        }
    }
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    out.reserve(data.len() * 2 + data.len() / 64 + 2);
    for row in data.chunks(64) {
        out.push('\n');
        for byte in row {
            out.push(char::from(DIGITS[usize::from(byte >> 4)]));
            out.push(char::from(DIGITS[usize::from(byte & 15)]));
        }
    }
    out.push('}');
}

/// A paragraph's room with that of the tables next to it, which have none in RTF and in Word, and no style: what there is
/// between them here.
pub(crate) fn room_beside_tables(story: &Story, i: usize) -> Room {
    let table = |i: usize| story.paragraphs.get(i)?.table_before.as_deref().map(|t| &t.ruler);
    let own = &story.paragraphs[i].format;
    let (mut room, plain) = (own.room, ParaFormat::default());
    let differs = |two: [&ParaFormat; 2], then: [&ParaFormat; 2]| {
        let room = Room::exactly_between(two[0], two[1]);
        Some(room).filter(|room| *room != Room::exactly_between(then[0], then[1]))
    };
    if let Some(above) = table(i).and_then(|table| differs([table, own], [&plain, own])) {
        room.above = above;
    }
    if let Some(below) = table(i + 1).and_then(|table| differs([own, table], [own, &plain])) {
        room.below = below;
    }
    room
}

/// `leaders` fill the room before the tab stops at these places.
fn paragraph_format(
    out: &mut String,
    f: &ParaFormat,
    origin: Twips,
    room: Option<Room>,
    leaders: &[(Twips, char)],
) {
    let li = f.left_margin - origin;
    let fi = f.first_line - f.left_margin;
    let ri = f.right_margin - origin;
    write!(out, "\\li{}\\fi{}\\ri{}", li.0, fi.0, ri.0).unwrap();
    out.push_str(match f.alignment {
        Alignment::Left => "\\ql",
        Alignment::Center => "\\qc",
        Alignment::Right => "\\qr",
        Alignment::Justify => "\\qj",
    });
    // In RTF a positive \sl is a minimum, a negative one an exact height.
    match f.line_spacing {
        LineSpacing::Flexible(t) => write!(out, "\\sl{}", t.0).unwrap(),
        LineSpacing::Fixed(t) => write!(out, "\\sl-{}", t.0).unwrap(),
    }
    if let Some(room) = room {
        write!(out, "\\sb{}\\sa{}", room.above.0, room.below.0).unwrap();
        if room.none_between {
            out.push_str("\\contextualspace");
        }
    }
    for tab in &f.tabs {
        out.push_str(match tab.kind {
            TabKind::Left => "",
            TabKind::Center => "\\tqc",
            TabKind::Right => "\\tqr",
            TabKind::Decimal => "\\tqdec",
        });
        let leader = leaders.iter().find(|(stop, _)| *stop == tab.position);
        out.push_str(match leader.map(|(_, c)| c) {
            None => "",
            Some('-' | '–' | '—') => "\\tlhyph",
            Some('_') => "\\tlul",
            Some('=') => "\\tleq",
            Some('·' | '•') => "\\tlmdot",
            Some(_) => "\\tldot",
        });
        write!(out, "\\tx{}", (tab.position - origin).0).unwrap();
    }
}

/// Escapes RTF's special characters. Characters outside ASCII become `\uN` and, for programs that do not
/// know that word, such as WriteNow, the code in the file's set of characters, Mac OS Roman, or a
/// question mark. In a font of signs only the code tells which sign it is.
fn escape(s: &str, signs: bool) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        let code = mac_roman::encode_char(c);
        match (c, code) {
            ('\\' | '{' | '}', _) => {
                out.push('\\');
                out.push(c);
            }
            ('\t', _) => out.push_str("\\tab "),
            ('\u{ad}', _) => out.push_str("\\-"),
            ('\u{a0}', _) => out.push_str("\\~"),
            (c, _) if c.is_ascii() && !c.is_ascii_control() => out.push(c),
            (_, Some(code)) if signs => write!(out, "\\'{code:02x}").unwrap(),
            (c, code) => {
                let mut units = [0u16; 2];
                for unit in c.encode_utf16(&mut units) {
                    write!(out, "\\u{}", *unit as i16).unwrap();
                    match code {
                        Some(code) => write!(out, "\\'{code:02x}").unwrap(),
                        None => out.push('?'),
                    }
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::Position;

    struct Mono;

    impl Metrics for Mono {
        fn advance(&self, _: &CharFormat, _: char) -> f64 {
            7.0
        }
    }

    #[test]
    fn a_bold_word() {
        let mut d = Document::default();
        let plain = CharFormat::default();
        let mut at = d.body.insert(Position::new(0, 0), "Alpha ", &plain);
        at = d.body.insert(at, "bravo", &CharFormat { bold: true, ..plain.clone() });
        d.body.insert(at, " charlie.", &plain);
        let rtf = to_rtf(&d, &Mono);
        assert!(rtf.starts_with("{\\rtf1\\mac"));
        assert!(rtf.contains("{\\f0\\fnil Geneva;}"));
        assert!(rtf.contains("\\pard\\s1\\li0\\fi0\\ri0\\ql\\sl320\\tx720\\tx1440\\tx7200"), "{rtf}");
        assert!(
            rtf.contains(
                "\\plain\\f0\\fs24 Alpha \\plain\\f0\\fs24\\b bravo\\plain\\f0\\fs24  charlie.\\par"
            ),
            "{rtf}"
        );
    }

    #[test]
    fn escapes() {
        let plain = |s| escape(s, false);
        assert_eq!(plain("a{b}\\c\td"), "a\\{b\\}\\\\c\\tab d");
        assert_eq!(plain("café “q”"), "caf\\u233\\'8e \\u8220\\'d2q\\u8221\\'d3");
        assert_eq!(plain("bra\u{ad}vo я"), "bra\\-vo \\u1103?");
        assert_eq!(escape("a≠", true), "a\\'ad");
    }
}
