//! Writing a document as RTF.
//!
//! WriteNow can save as "RTF (Microsoft Word)"; WriteThen's RTF is written from the RTF
//! specification, not from WriteNow's output, but uses the same conventions where WriteNow's
//! export shows them: a 1-inch left and right page margin with paragraph indents relative to
//! it, Condense and Extend as one point less or more letter spacing (`\expnd-4`, `\expnd4`),
//! and Strike Thru as `\strike`.

use std::fmt::Write;

use crate::document::{Document, Story, special};
use crate::format::{
    Alignment, CharFormat, LineSpacing, ParaFormat, Rgb, TabKind, Underline, VerticalPosition,
};
use crate::units::Twips;

/// The page margin that paragraph indents are given relative to.
const MARGIN: Twips = Twips::inches(1);

pub fn to_rtf(doc: &Document) -> String {
    let mut fonts: Vec<&str> = Vec::new();
    let mut colors: Vec<Rgb> = vec![Rgb::BLACK];
    let stories = std::iter::once(&doc.body).chain(&doc.headers).chain(&doc.footers).chain(&doc.footnotes);
    for story in stories {
        for p in &story.paragraphs {
            for r in p.runs() {
                if !fonts.contains(&r.format.font.as_str()) {
                    fonts.push(&r.format.font);
                }
                if !colors.contains(&r.format.color) {
                    colors.push(r.format.color);
                }
            }
        }
    }
    let w = Writer { fonts: &fonts, colors: &colors, footnotes: &doc.footnotes };

    let mut out = String::from("{\\rtf1\\mac\\deff0\n{\\fonttbl");
    for (i, name) in fonts.iter().enumerate() {
        write!(out, "{{\\f{i}\\fnil {};}}", escape(name)).unwrap();
    }
    out.push_str("}\n{\\colortbl");
    for c in &colors {
        write!(out, "\\red{}\\green{}\\blue{};", c.red >> 8, c.green >> 8, c.blue >> 8).unwrap();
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
    for (stories, word) in [(&doc.headers, "header"), (&doc.footers, "footer")] {
        if let Some(story) = stories.iter().find(|s| s.paragraphs.iter().any(|p| !p.text().is_empty())) {
            writeln!(out, "{{\\{word}").unwrap();
            w.story(&mut out, story, &mut 0);
            out.push_str("}\n");
        }
    }
    w.story(&mut out, &doc.body, &mut 0);
    out.push('}');
    out
}

struct Writer<'a> {
    fonts: &'a [&'a str],
    colors: &'a [Rgb],
    footnotes: &'a [Story],
}

impl Writer<'_> {
    /// Writes a story's paragraphs. `next_note` counts the footnote references written so far.
    fn story(&self, out: &mut String, story: &Story, next_note: &mut usize) {
        for p in &story.paragraphs {
            // Tables have no RTF form here yet, so their notes go too.
            *next_note += p.table_before.as_ref().map_or(0, |t| t.notes());
            out.push_str("\\pard");
            paragraph_format(out, &p.format);
            let mut offset = 0;
            for run in p.runs() {
                out.push_str("\\plain");
                char_format(out, &run.format, self.fonts, self.colors);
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
                                self.story(out, note, &mut none);
                                out.push('}');
                            }
                        }
                        special::FOOTNOTE_NUMBER => out.push_str("{\\chftn}"),
                        special::PAGE_NUMBER => out.push_str("{\\chpgn}"),
                        // Header and footer changes and unknown fields have no RTF form here.
                        c if ('\u{e000}'..='\u{e0ff}').contains(&c) => {}
                        c => out.push_str(&escape(c.encode_utf8(&mut [0; 4]))),
                    }
                }
                offset += run.len;
            }
            out.push_str("\\par\n");
        }
    }
}

fn paragraph_format(out: &mut String, f: &ParaFormat) {
    let li = f.left_margin - MARGIN;
    let fi = f.first_line - f.left_margin;
    let ri = f.right_margin - MARGIN;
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
        write!(out, "\\tx{}", (tab.position - MARGIN).0).unwrap();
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
        assert!(rtf.contains("\\pard\\li0\\fi0\\ri0\\ql\\sl320\\tx720\\tx1440\\tx7200"), "{rtf}");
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
