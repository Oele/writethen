//! Writing a document as RTF.
//!
//! WriteNow can save as "RTF (Microsoft Word)"; WriteThen's RTF is written from the RTF
//! specification, not from WriteNow's output, but uses the same conventions where WriteNow's
//! export shows them: a 1-inch left and right page margin with paragraph indents relative to
//! it, Condense and Extend as one point less or more letter spacing (`\expnd-4`, `\expnd4`),
//! and Strike Thru as `\strike`.

use std::collections::BTreeSet;
use std::fmt::Write;

use crate::document::{Break, Cell, Document, Paragraph, Story, Table, special};
use crate::format::{
    Alignment, CharFormat, LineSpacing, ParaFormat, Rgb, TabKind, Underline, VerticalPosition,
};
use crate::graphic::Graphic;
use crate::style;
use crate::table::{INSET, line};
use crate::units::Twips;

/// The page margin that paragraph indents are given relative to.
const MARGIN: Twips = Twips::inches(1);

pub fn to_rtf(doc: &Document) -> String {
    let mut w = Writer { fonts: Vec::new(), colors: vec![Rgb::BLACK], footnotes: &doc.footnotes };
    for story in std::iter::once(&doc.body).chain(&doc.headers).chain(&doc.footers).chain(&doc.footnotes) {
        w.collect(story);
    }

    let mut out = String::from("{\\rtf1\\mac\\deff0\n{\\fonttbl");
    for (i, name) in w.fonts.iter().enumerate() {
        write!(out, "{{\\f{i}\\fnil {};}}", escape(name)).unwrap();
    }
    out.push_str("}\n{\\colortbl");
    for c in &w.colors {
        write!(out, "\\red{}\\green{}\\blue{};", c.red >> 8, c.green >> 8, c.blue >> 8).unwrap();
    }
    out.push_str("}\n{\\stylesheet");
    for (n, style) in (1u8..).zip(doc.styles.0.iter().skip(1)) {
        let Some((style, para)) = style.as_ref().and_then(|s| Some((s, s.para.as_ref()?))) else { continue };
        write!(out, "\n{{\\s{n}").unwrap();
        paragraph_format(&mut out, para, if n == style::TABLE { Twips(0) } else { MARGIN });
        write!(out, "\\snext{} {};}}", if style.next == 0 { n } else { style.next }, escape(&style.name))
            .unwrap();
    }
    out.push_str("}\n");
    writeln!(
        out,
        "\\paperw{}\\paperh{}\\margl{}\\margr{}",
        doc.paper.width.0, doc.paper.height.0, MARGIN.0, MARGIN.0
    )
    .unwrap();
    // RTF gives a section one header and one footer. WriteNow can start new ones on later pages;
    // only the first with any text is written.
    for (stories, word, own) in
        [(&doc.headers, "header", style::HEADER), (&doc.footers, "footer", style::FOOTER)]
    {
        if let Some(story) = stories.iter().find(|s| s.paragraphs.iter().any(|p| !p.text().is_empty())) {
            writeln!(out, "{{\\{word}").unwrap();
            w.story(&mut out, story, own, &mut 0);
            out.push_str("}\n");
        }
    }
    w.story(&mut out, &doc.body, style::BODY, &mut 0);
    out.push('}');
    out
}

struct Writer<'a> {
    fonts: Vec<&'a str>,
    colors: Vec<Rgb>,
    footnotes: &'a [Story],
}

impl<'a> Writer<'a> {
    /// Takes the fonts and colours a story uses into the tables.
    fn collect(&mut self, story: &'a Story) {
        for p in &story.paragraphs {
            for cell in p.table_before.iter().flat_map(|t| &t.cells) {
                self.color(cell.format.fill);
                self.collect(&cell.story);
            }
            for r in p.runs() {
                if !self.fonts.contains(&r.format.font.as_str()) {
                    self.fonts.push(&r.format.font);
                }
                self.color(r.format.color);
            }
        }
    }

    fn color(&mut self, color: Rgb) {
        if !self.colors.contains(&color) {
            self.colors.push(color);
        }
    }

    /// Writes a story's paragraphs. Those that name no style have `own`; `next_note` counts the
    /// footnote references written so far.
    fn story(&self, out: &mut String, story: &Story, own: u8, next_note: &mut usize) {
        for (i, p) in story.paragraphs.iter().enumerate() {
            if let Some(table) = &p.table_before {
                self.table(out, table, p.format.left_margin - MARGIN, next_note);
            }
            out.push_str(match p.break_before {
                Break::None => "",
                Break::Page => "\\page\n",
                Break::Column => "\\column\n",
            });
            out.push_str("\\pard");
            if p.keep {
                out.push_str("\\keep");
                if story.paragraphs.get(i + 1).is_some_and(|next| next.keep) {
                    out.push_str("\\keepn");
                }
            }
            self.paragraph(out, p, own, MARGIN, next_note);
            out.push_str("\\par\n");
        }
    }

    /// Writes a paragraph's format and text, its indents from `origin`.
    fn paragraph(&self, out: &mut String, p: &Paragraph, own: u8, origin: Twips, next_note: &mut usize) {
        write!(out, "\\s{}", if p.format.style == 0 { own } else { p.format.style }).unwrap();
        paragraph_format(out, &p.format, origin);
        let mut offset = 0;
        for run in p.runs() {
            out.push_str("\\plain");
            char_format(out, &run.format, &self.fonts, &self.colors);
            out.push(' ');
            for c in p.text()[offset..offset + run.len].chars() {
                match c {
                    special::FOOTNOTE => {
                        out.push_str("{\\super\\chftn}");
                        if let Some(note) = self.footnotes.get(*next_note) {
                            *next_note += 1;
                            out.push_str("{\\footnote\n");
                            // A footnote holds no footnotes.
                            let mut none = usize::MAX;
                            self.story(out, note, style::FOOTNOTE, &mut none);
                            out.push('}');
                        }
                    }
                    special::FOOTNOTE_NUMBER => out.push_str("{\\chftn}"),
                    special::PAGE_NUMBER => out.push_str("{\\chpgn}"),
                    special::DATE => out.push_str("{\\chdate}"),
                    special::TIME => out.push_str("{\\chtime}"),
                    special::GRAPHIC => run.graphic.iter().for_each(|g| picture(out, g)),
                    // Header and footer changes and unknown fields have no RTF form here.
                    c if ('\u{e000}'..='\u{e0ff}').contains(&c) => {}
                    c => out.push_str(&escape(c.encode_utf8(&mut [0; 4]))),
                }
            }
            offset += run.len;
        }
    }

    /// Writes a table with its left edge at `left`, a row for each height at which a cell
    /// starts. A cell that is higher than its row goes on in the next one. WriteNow writes its
    /// cells as paragraphs with fields between them, which no program reads as a table (X1).
    fn table(&self, out: &mut String, table: &Table, left: Twips, next_note: &mut usize) {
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
                "\\trowd\\trgaph{}\\trleft{}\\trrh{}",
                Twips::points(INSET as i32).0,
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
                        self.paragraph(out, p, style::TABLE, Twips(0), next_note);
                    }
                } else {
                    out.push_str("\\pard\\intbl");
                }
                out.push_str("\\cell\n");
            }
            out.push_str("\\row\n");
        }
    }
}

/// A cell's line of the Borders dialog's styles.
fn border(style: u8) -> Option<&'static str> {
    Some(match style {
        line::NONE => return None,
        line::HAIRLINE => "\\brdrs\\brdrw5",
        line::THICK => "\\brdrs\\brdrw40",
        line::DOUBLE => "\\brdrdb\\brdrw20",
        line::DOTTED => "\\brdrdot\\brdrw20",
        _ => "\\brdrs\\brdrw20",
    })
}

/// Writes a picture as the QuickDraw picture it is, scaled and cropped as it shows.
fn picture(out: &mut String, graphic: &Graphic) {
    let pict = graphic.pict();
    // A QuickDraw picture starts with its size in bytes, then its frame.
    let side = |n: usize| pict.get(2 + 2 * n..4 + 2 * n).map_or(0, |b| i16::from_be_bytes([b[0], b[1]]));
    let ([top, left, bottom, right], shown) = (graphic.picture(), graphic.frame());
    let twips = |points: f64| (points * 20.0).round() as i32;
    write!(
        out,
        "{{\\pict\\macpict\\picw{}\\pich{}\\picwgoal{}\\pichgoal{}",
        i32::from(side(3)) - i32::from(side(1)),
        i32::from(side(2)) - i32::from(side(0)),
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
    for (i, byte) in pict.iter().enumerate() {
        if i % 64 == 0 {
            out.push('\n');
        }
        write!(out, "{byte:02x}").unwrap();
    }
    out.push('}');
}

fn paragraph_format(out: &mut String, f: &ParaFormat, origin: Twips) {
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
    for tab in &f.tabs {
        out.push_str(match tab.kind {
            TabKind::Left => "",
            TabKind::Center => "\\tqc",
            TabKind::Right => "\\tqr",
            TabKind::Decimal => "\\tqdec",
        });
        write!(out, "\\tx{}", (tab.position - origin).0).unwrap();
    }
}

fn char_format(out: &mut String, f: &CharFormat, fonts: &[&str], colors: &[Rgb]) {
    let font = fonts.iter().position(|n| *n == f.font).unwrap_or(0);
    write!(out, "\\f{font}\\fs{}", u32::from(f.size) * 2).unwrap();
    let flags = [
        (f.bold, "\\b"),
        (f.italic, "\\i"),
        (f.outline, "\\outl"),
        (f.shadow, "\\shad"),
        (f.strike, "\\strike"),
        (f.condense, "\\expnd-4"),
        (f.extend, "\\expnd4"),
    ];
    for (on, word) in flags {
        if on {
            out.push_str(word);
        }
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
    match f.vertical {
        VerticalPosition::Normal => {}
        VerticalPosition::Superscript(n) => out.push_str(&format!("\\up{}", 2 * u16::from(n))),
        VerticalPosition::Subscript(n) => out.push_str(&format!("\\dn{}", 2 * u16::from(n))),
    }
    if f.color != Rgb::BLACK {
        let index = colors.iter().position(|c| *c == f.color).unwrap_or(0);
        write!(out, "\\cf{index}").unwrap();
    }
}

/// Escapes RTF's special characters; characters outside ASCII become `\uN?`.
fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' | '{' | '}' => {
                out.push('\\');
                out.push(c);
            }
            '\t' => out.push_str("\\tab "),
            '\u{ad}' => out.push_str("\\-"),
            c if c.is_ascii() && !c.is_ascii_control() => out.push(c),
            c => {
                let mut units = [0u16; 2];
                for unit in c.encode_utf16(&mut units) {
                    write!(out, "\\u{}?", *unit as i16).unwrap();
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

    #[test]
    fn a_bold_word() {
        let mut d = Document::default();
        let plain = CharFormat::default();
        let mut at = d.body.insert(Position::new(0, 0), "Alpha ", &plain);
        at = d.body.insert(at, "bravo", &CharFormat { bold: true, ..plain.clone() });
        d.body.insert(at, " charlie.", &plain);
        let rtf = to_rtf(&d);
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
        assert_eq!(escape("a{b}\\c\td"), "a\\{b\\}\\\\c\\tab d");
        assert_eq!(escape("café “q”"), "caf\\u233? \\u8220?q\\u8221?");
        assert_eq!(escape("bra\u{ad}vo"), "bra\\-vo");
    }
}
