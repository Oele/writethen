//! Breaking paragraphs into lines.
//!
//! Widths are in screen pixels, 72 to the inch, as WriteNow lays out text on screen. The rules
//! are being worked out against WriteNow's own line breaks (experiment L1, "Text with line
//! breaks"); what is not yet confirmed is marked as such.

use std::collections::HashMap;
use std::ops::Range;

use crate::document::Paragraph;
use crate::format::{CharFormat, ParaFormat};
use crate::units::Twips;

/// How wide characters are.
pub trait Metrics {
    /// The advance width of `c` in `format`, in pixels.
    fn advance(&self, format: &CharFormat, c: char) -> f64;
}

/// Pixels in a length (72 per inch).
fn px(t: Twips) -> f64 {
    f64::from(t.0) / 20.0
}

/// The width available to the first line and to the other lines of a paragraph on paper of
/// width `paper`.
pub fn line_widths(format: &ParaFormat, paper: Twips) -> (f64, f64) {
    let right = px(paper - format.right_margin);
    (right - px(format.first_line), right - px(format.left_margin))
}

/// Breaks a paragraph into lines; returns the byte range of each line in the paragraph's text.
///
/// A line ends at the last break opportunity where the text before it fits. Break
/// opportunities are after a run of spaces (the spaces may stick out past the margin) and after
/// a hyphen or soft hyphen. A word too long for a whole line is broken after the last
/// character that fits. (Hypotheses, to be checked against L1.)
pub fn break_lines(p: &Paragraph, metrics: &dyn Metrics, first: f64, rest: f64) -> Vec<Range<usize>> {
    let text = p.text();
    let mut lines = Vec::new();
    if text.is_empty() {
        lines.push(0..0);
        return lines;
    }
    let mut start = 0;
    while start < text.len() {
        let width = if lines.is_empty() { first } else { rest };
        let mut x = 0.0;
        // The end of the line if it is broken at the last opportunity seen so far.
        let mut last_break: Option<usize> = None;
        let mut end = text.len();
        let mut prev: Option<char> = None;
        for (i, c) in text[start..].char_indices() {
            let at = start + i;
            if let Some(q) = prev
                && is_break_after(q)
                && c != ' '
            {
                last_break = Some(at);
            }
            let w = if c == '\u{ad}' { 0.0 } else { metrics.advance(p.format_at(at), c) };
            if c != ' ' && x + w > width {
                end = match last_break {
                    Some(b) => b,
                    // Nothing to break at: break inside the word, keeping at least one character.
                    None if at > start => at,
                    None => at + c.len_utf8(),
                };
                break;
            }
            x += w;
            prev = Some(c);
        }
        lines.push(start..end);
        start = end;
    }
    lines
}

fn is_break_after(c: char) -> bool {
    matches!(c, ' ' | '-' | '\u{ad}')
}

/// Screen metrics read from a file written by `harness/fontmetrics` (lab data: Apple's fonts).
/// Bitmap fonts only; a size without a bitmap font is not supported yet.
#[derive(Default)]
pub struct BitmapMetrics {
    families: HashMap<String, i32>,
    /// (family, size) to the first character code and the widths from there.
    fonts: HashMap<(i32, u16), (u32, Vec<i32>)>,
}

impl BitmapMetrics {
    pub fn parse(text: &str) -> BitmapMetrics {
        let mut m = BitmapMetrics::default();
        for line in text.lines() {
            let f: Vec<&str> = line.split(' ').collect();
            match f.first() {
                Some(&"family") if f.len() > 2 => {
                    if let Ok(id) = f[2].parse() {
                        m.families.insert(f[1].replace('_', " "), id);
                    }
                }
                Some(&"bitmap") if f.len() > 8 => {
                    let n = |i: usize| f[i].parse::<i32>().unwrap_or(0);
                    if n(3) != 0 {
                        continue; // only plain bitmaps; styles are made from them
                    }
                    let widths = f[8..].iter().map(|w| w.parse().unwrap_or(-1)).collect();
                    m.fonts.insert((n(1), n(2) as u16), (n(7) as u32, widths));
                }
                _ => {}
            }
        }
        m
    }
}

impl Metrics for BitmapMetrics {
    fn advance(&self, format: &CharFormat, c: char) -> f64 {
        let Some(&family) = self.families.get(&format.font) else { return 0.0 };
        let Some((first, widths)) = self.fonts.get(&(family, format.size)) else { return 0.0 };
        let code = crate::mac_roman::encode_char(c).map_or(u32::from(b'?'), u32::from);
        let w = code.checked_sub(*first).and_then(|i| widths.get(i as usize)).copied().unwrap_or(-1);
        // Missing characters draw the font's missing-glyph shape, which follows the last code.
        let w = if w < 0 { widths.last().copied().unwrap_or(0).max(0) } else { w };
        // QuickDraw's default extra width for styles drawn from the plain bitmap. (To check.)
        let extra = i32::from(format.bold) + i32::from(format.outline) + 2 * i32::from(format.shadow)
            - i32::from(format.condense)
            + i32::from(format.extend);
        f64::from(w + extra)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::ParaFormat;

    /// Every character 1 pixel wide.
    struct Mono;
    impl Metrics for Mono {
        fn advance(&self, _: &CharFormat, _: char) -> f64 {
            1.0
        }
    }

    fn lines(text: &str, width: u32) -> Vec<String> {
        let width = f64::from(width);
        let p = Paragraph::new(text, CharFormat::default(), ParaFormat::default());
        break_lines(&p, &Mono, width, width).into_iter().map(|r| text[r].to_owned()).collect()
    }

    #[test]
    fn greedy_at_spaces() {
        assert_eq!(lines("aaa bbb ccc", 7), ["aaa bbb ", "ccc"]);
        // Trailing spaces stick out.
        assert_eq!(lines("aaa   bbb", 3), ["aaa   ", "bbb"]);
        assert_eq!(lines("", 5), [""]);
    }

    #[test]
    fn hyphens_and_long_words() {
        assert_eq!(lines("well-known", 6), ["well-", "known"]);
        assert_eq!(lines("abcdefghij", 4), ["abcd", "efgh", "ij"]);
    }

    #[test]
    fn widths_from_rulers() {
        let f = ParaFormat::default();
        assert_eq!(line_widths(&f, Twips::inches(17) / 2), (468.0, 468.0));
    }

    /// Lays out each L1 document from the private lab with the lab's screen font metrics and
    /// compares the lines with WriteNow's own, saved as "Text with line breaks".
    #[test]
    fn lab_corpus_l1() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = BitmapMetrics::parse(&metrics);
        let Ok(entries) = std::fs::read_dir(lab.join("docs/L1")) else { return };
        let mut failures = Vec::new();
        let mut seen = 0;
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().is_none_or(|e| e != "wn") {
                continue;
            }
            let name = path.file_stem().unwrap().to_string_lossy().into_owned();
            let Ok(want) = std::fs::read(path.with_extension("txt")) else { continue };
            let want: Vec<String> = crate::mac_roman::decode(&want).split('\r').map(str::to_owned).collect();
            let doc = crate::wn::read(&std::fs::read(&path).unwrap()).unwrap();
            let p = &doc.body.paragraphs[0];
            let (first, rest) = line_widths(&p.format, doc.paper.width);
            let got: Vec<String> =
                break_lines(p, &metrics, first, rest).into_iter().map(|r| p.text()[r].to_owned()).collect();
            if got != want {
                failures.push(format!("{name}:\n  WriteNow: {want:?}\n  ours:     {got:?}"));
            }
            seen += 1;
        }
        assert!(seen >= 13, "only {seen} L1 documents");
        assert!(failures.is_empty(), "{} of {seen} differ:\n{}", failures.len(), failures.join("\n"));
    }
}
