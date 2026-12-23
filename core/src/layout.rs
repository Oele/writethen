//! Breaking paragraphs into lines, and how tall the lines are.
//!
//! Lengths are in screen pixels, 72 to the inch, as WriteNow lays out text on screen. The rules
//! come from WriteNow's own line breaks (experiments L1 to L3, "Text with line breaks") and the
//! text heights its files record; what is not yet confirmed is marked as such.

use std::collections::HashMap;
use std::ops::Range;

use crate::document::{Paragraph, special};
use crate::format::{Alignment, CharFormat, LineSpacing, ParaFormat, TabKind};
use crate::units::Twips;

/// How wide and tall characters are.
pub trait Metrics {
    /// The advance width of `c` in `format`, in pixels.
    fn advance(&self, format: &CharFormat, c: char) -> f64;

    /// Whether markers show as icons (View ▸ Show Markers), each taking `MARKER_ADVANCE`.
    fn shows_markers(&self) -> bool {
        false
    }

    /// The text a date or time field shows (`special::DATE`, `special::TIME`), as the clock
    /// gives it; none: nothing.
    fn field(&self, _c: char) -> Option<String> {
        None
    }

    /// Whether a character is hidden so that not even its height counts.
    fn hides(&self, _c: char) -> bool {
        false
    }

    /// How far text in `format` reaches above and below its baseline, in pixels.
    fn vertical(&self, format: &CharFormat) -> (f64, f64) {
        let size = f64::from(format.size);
        (size, (size / 4.0).ceil())
    }
}

impl<T: Metrics + ?Sized> Metrics for &T {
    fn advance(&self, format: &CharFormat, c: char) -> f64 {
        (**self).advance(format, c)
    }
    fn shows_markers(&self) -> bool {
        (**self).shows_markers()
    }
    fn field(&self, c: char) -> Option<String> {
        (**self).field(c)
    }
    fn vertical(&self, format: &CharFormat) -> (f64, f64) {
        (**self).vertical(format)
    }
    fn hides(&self, c: char) -> bool {
        (**self).hides(c)
    }
}

impl<T: Metrics + ?Sized> Metrics for Box<T> {
    fn advance(&self, format: &CharFormat, c: char) -> f64 {
        (**self).advance(format, c)
    }
    fn shows_markers(&self) -> bool {
        (**self).shows_markers()
    }
    fn field(&self, c: char) -> Option<String> {
        (**self).field(c)
    }
    fn vertical(&self, format: &CharFormat) -> (f64, f64) {
        (**self).vertical(format)
    }
    fn hides(&self, c: char) -> bool {
        (**self).hides(c)
    }
}

/// Metrics for a document without Auto-Number Footnotes: footnote references and the notes'
/// number fields show nothing and take no room. A reference does not make its line taller either;
/// the height of a note's number still counts (P14).
pub struct Unnumbered<'a>(pub &'a dyn Metrics);

impl Metrics for Unnumbered<'_> {
    fn advance(&self, format: &CharFormat, c: char) -> f64 {
        if c == special::FOOTNOTE || c == special::FOOTNOTE_NUMBER { 0.0 } else { self.0.advance(format, c) }
    }
    fn vertical(&self, format: &CharFormat) -> (f64, f64) {
        self.0.vertical(format)
    }
    fn hides(&self, c: char) -> bool {
        c == special::FOOTNOTE || self.0.hides(c)
    }
    fn shows_markers(&self) -> bool {
        self.0.shows_markers()
    }
    fn field(&self, c: char) -> Option<String> {
        self.0.field(c)
    }
}

/// The room a marker takes while Show Markers is on: its icon, 9 pixels square, and a pixel
/// on either side, whatever the size of the text (MK1: Geneva 12, and the footnote
/// reference's 10 points).
pub const MARKER_ADVANCE: f64 = 11.0;

/// Metrics as the window lays text out: the date and time fields as wide as the text they
/// show, and markers as icons while Show Markers is on (MK1). Printing lays text out the same
/// way, markers hidden, the fields showing the time of printing (P16).
pub struct Shown<'a> {
    pub metrics: &'a dyn Metrics,
    pub markers: bool,
    /// Whether the page number field is an icon whatever `markers` says: in the Header/Footer
    /// View, where there is no page (MK2).
    pub page_icons: bool,
    pub date: &'a str,
    pub time: &'a str,
}

impl Metrics for Shown<'_> {
    fn advance(&self, format: &CharFormat, c: char) -> f64 {
        match c {
            special::DATE => self.date.chars().map(|c| self.metrics.advance(format, c)).sum(),
            special::TIME => self.time.chars().map(|c| self.metrics.advance(format, c)).sum(),
            special::PAGE_NUMBER if self.page_icons => MARKER_ADVANCE,
            c => self.metrics.advance(format, c),
        }
    }
    fn vertical(&self, format: &CharFormat) -> (f64, f64) {
        self.metrics.vertical(format)
    }
    fn hides(&self, c: char) -> bool {
        self.metrics.hides(c)
    }
    fn shows_markers(&self) -> bool {
        self.markers
    }
    fn field(&self, c: char) -> Option<String> {
        match c {
            special::DATE => Some(self.date.to_owned()),
            special::TIME => Some(self.time.to_owned()),
            _ => None,
        }
    }
}

/// The metrics a document is laid out with: without Auto-Number Footnotes, `Unnumbered`.
pub fn lay_out_in(p: &Paragraph, metrics: &dyn Metrics, frame: &Frame, auto_notes: bool) -> Vec<Line> {
    if auto_notes { lay_out(p, metrics, frame) } else { lay_out(p, &Unnumbered(metrics), frame) }
}

/// Pixels in a length (72 per inch).
fn px(t: Twips) -> f64 {
    f64::from(t.0) / 20.0
}

/// The width available to the first line and to the other lines of a paragraph on paper of
/// width `paper`.
pub fn line_widths(format: &ParaFormat, paper: Twips) -> (f64, f64) {
    let f = Frame::new(format, paper);
    (f.right - f.first, f.right - f.left)
}

/// Where a paragraph's lines may go, in pixels from the left edge of the paper.
#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    /// Where the first line starts.
    pub first: f64,
    /// Where the other lines start.
    pub left: f64,
    /// Where every line must end.
    pub right: f64,
    /// The tab stops: position and kind.
    pub tabs: Vec<(f64, TabKind)>,
}

impl Frame {
    pub fn new(format: &ParaFormat, paper: Twips) -> Frame {
        Frame {
            first: px(format.first_line),
            left: px(format.left_margin),
            right: px(paper - format.right_margin),
            tabs: format.tabs.iter().map(|t| (px(t.position), t.kind)).collect(),
        }
    }

    /// The first tab stop right of `x`, if there is one before the right margin.
    fn next_stop(&self, x: f64) -> Option<(f64, TabKind)> {
        self.tabs
            .iter()
            .copied()
            .filter(|&(t, _)| t > x && t <= self.right)
            .reduce(|a, b| if b.0 < a.0 { b } else { a })
    }
}

/// One laid-out line: its byte range in the paragraph's text and, for each character edge in
/// it from `range.start` to `range.end`, the byte offset and the horizontal position in pixels
/// from the paper's left edge.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub range: Range<usize>,
    pub edges: Vec<(usize, f64)>,
    /// The top of the line, from the top of its paragraph.
    pub top: f64,
    pub height: f64,
    /// The baseline, from the top of the line.
    pub baseline: f64,
}

/// Breaks a paragraph into lines; returns the byte range of each line in the paragraph's text.
pub fn break_lines(p: &Paragraph, metrics: &dyn Metrics, frame: &Frame) -> Vec<Range<usize>> {
    lay_out(p, metrics, frame).into_iter().map(|l| l.range).collect()
}

/// Breaks a paragraph into lines (spec/layout.md).
///
/// A line ends at the last break opportunity where the text before it fits. Break
/// opportunities are after a run of spaces (the spaces may stick out past the margin) and after
/// a hyphen, an em dash or a soft hyphen; at a soft hyphen the hyphen it then draws must fit
/// too. A word too long for a whole line is broken after the last character that fits. A tab
/// goes to the next tab stop right of the text; when no stop is left before the right margin,
/// the line ends before the tab. A tab that fits is no break opportunity. (Centre, right and
/// decimal tabs are untested and taken as left tabs.)
pub fn lay_out(p: &Paragraph, metrics: &dyn Metrics, frame: &Frame) -> Vec<Line> {
    let text = p.text();
    let mut lines = Vec::new();
    let mut start = 0;
    loop {
        let x0 = if lines.is_empty() { frame.first } else { frame.left };
        let mut x = x0;
        let mut edges = vec![(start, x0)];
        // The end of the line if it is broken at the last opportunity seen so far.
        let mut last_break: Option<usize> = None;
        let mut end = text.len();
        let mut prev: Option<char> = None;
        // Whether the hyphen a soft hyphen draws at a line end would still fit.
        let mut hyphen_fits = false;
        for (i, c) in text[start..].char_indices() {
            let at = start + i;
            if let Some(q) = prev
                && is_break_after(q)
                && c != ' '
                && (q != '\u{ad}' || hyphen_fits)
            {
                last_break = Some(at);
            }
            let w = match c {
                '\u{ad}' => {
                    hyphen_fits = x + metrics.advance(format_of(p, at), '-') <= frame.right;
                    if metrics.shows_markers() { MARKER_ADVANCE } else { 0.0 }
                }
                c if metrics.shows_markers() && special::is_marker(c) => MARKER_ADVANCE,
                '\t' => match frame.next_stop(x) {
                    Some((stop, kind)) => tab_target(p, metrics, at + 1, stop, kind).max(x) - x,
                    None if at > start => {
                        end = at;
                        break;
                    }
                    None => 0.0,
                },
                // Header and footer markers take no room while Show Markers is off (V2c).
                special::HEADER | special::FOOTER => 0.0,
                _ => char_width(p, metrics, at, c),
            };
            if c != ' ' && c != '\t' && x + w > frame.right {
                end = match last_break {
                    Some(b) => b,
                    // Nothing to break at: break inside the word, keeping at least one character.
                    None if at > start => at,
                    // The spaces after it stay on its line (G1 wide).
                    None => {
                        let after = &text[at + c.len_utf8()..];
                        text.len() - after.trim_start_matches(' ').len()
                    }
                };
                if end > at {
                    edges.push((end, x + w));
                }
                break;
            }
            x += w;
            edges.push((at + c.len_utf8(), x));
            prev = Some(c);
        }
        edges.retain(|&(o, _)| o <= end);
        align(text, &mut edges, frame.right, p.format.alignment, end >= text.len());
        let top = lines.last().map_or(0.0, |l: &Line| l.top + l.height);
        let (height, baseline) = line_height(p, metrics, start..end);
        lines.push(Line { range: start..end, edges, top, height, baseline });
        if end >= text.len() {
            break;
        }
        start = end;
    }
    lines
}

/// The format of the character that starts at byte `at`.
fn format_of(p: &Paragraph, at: usize) -> &CharFormat {
    let len = p.text()[at..].chars().next().map_or(0, char::len_utf8);
    p.format_at(at + len)
}

/// How wide the character that starts at byte `at` is; a picture is as wide as it is (G1).
fn char_width(p: &Paragraph, metrics: &dyn Metrics, at: usize, c: char) -> f64 {
    match c {
        special::GRAPHIC => p.graphic_at(at).map_or(0.0, |g| g.width()),
        c => metrics.advance(format_of(p, at), c),
    }
}

/// Where the text after a tab starts, for a stop at `stop` (spec/layout.md, L7): a left stop
/// starts it there, a right stop ends it there and a centre stop centres it there (rounding
/// the start down); a decimal stop puts the first full stop there, or acts as a right stop
/// when there is none. The text is what follows the tab up to the next tab or the paragraph's
/// end. It never starts left of the tab itself (the caller makes sure of that).
fn tab_target(p: &Paragraph, metrics: &dyn Metrics, from: usize, stop: f64, kind: TabKind) -> f64 {
    let text = p.text();
    let segment = &text[from..from + text[from..].find('\t').unwrap_or(text.len() - from)];
    let width = |s: &str| -> f64 { s.char_indices().map(|(i, c)| char_width(p, metrics, from + i, c)).sum() };
    match kind {
        TabKind::Left => stop,
        TabKind::Right => stop - width(segment),
        TabKind::Center => (stop - width(segment) / 2.0).floor(),
        TabKind::Decimal => match segment.find('.') {
            Some(point) => stop - width(&segment[..point]),
            None => stop - width(segment),
        },
    }
}

/// Moves a laid-out line's edges for its paragraph's alignment (spec/layout.md). The width that
/// counts is the text's without the spaces at its end. Centred text is shifted by half the
/// spare room (rounded down: untested), right-aligned text by all of it. A justified line but
/// the paragraph's last spreads the spare room over its spaces, each the same whole number of
/// pixels, the pixels left over one each to the last spaces.
fn align(text: &str, edges: &mut [(usize, f64)], right: f64, alignment: Alignment, last: bool) {
    // The edge after the last character that is not a trailing space.
    let mut end_edge = edges.len() - 1;
    while end_edge > 0 && text[edges[end_edge - 1].0..edges[end_edge].0] == *" " {
        end_edge -= 1;
    }
    let spare = (right - edges[end_edge].1).max(0.0);
    match alignment {
        Alignment::Left => {}
        Alignment::Center | Alignment::Right => {
            let shift = if alignment == Alignment::Right { spare } else { (spare / 2.0).floor() };
            for e in edges.iter_mut() {
                e.1 += shift;
            }
        }
        Alignment::Justify if !last => {
            let gaps: Vec<usize> =
                (0..end_edge).filter(|&i| text[edges[i].0..edges[i + 1].0] == *" ").collect();
            if gaps.is_empty() {
                return;
            }
            let n = gaps.len() as f64;
            let base = (spare / n).floor();
            let more = (spare - base * n).round() as usize;
            let mut added = 0.0;
            let mut next_gap = 0;
            for (i, edge) in edges.iter_mut().enumerate() {
                edge.1 += added;
                if next_gap < gaps.len() && gaps[next_gap] == i {
                    added += base + if next_gap >= gaps.len() - more { 1.0 } else { 0.0 };
                    next_gap += 1;
                }
            }
        }
        Alignment::Justify => {}
    }
}

/// The height of the line holding `range` of a paragraph, and its baseline from its top.
///
/// With flexible spacing, a line of S points centres the ascent and descent of the font of its
/// first character in S, the odd pixel going below: the baseline is (S + ascent − descent) / 2
/// below the top, rounded down (L5, L6: ten fonts and sizes, spacings of 14 to 40 points; in
/// L6's line of Times 12 then Geneva 12 the Times centring held). Text reaching further,
/// because it is larger or raised or lowered (superscript, subscript), makes the line taller; the
/// centring ignores the raising or lowering. With fixed spacing every line is S tall with its
/// baseline at four fifths of S, rounded down, whatever the font (L4 to L6: 10 to 30 points).
/// (L1 to L10, F1 to F3: the recorded height of every document.)
///
/// A picture's height is centred in S by itself, with nothing below the baseline, and the line
/// is as tall as the text's part and the pictures' need together (G1, G2, H2: heights of 9 to 60
/// points). A line of only a picture that ends its paragraph has its mark's part too; without
/// text or a mark (G2 two) it is as tall as the picture.
fn line_height(p: &Paragraph, metrics: &dyn Metrics, range: Range<usize>) -> (f64, f64) {
    let (mut ascent, mut descent) = (0.0f64, 0.0f64);
    let mut measure = |f: &CharFormat| {
        let (a, d) = metrics.vertical(f);
        let shift = f64::from(f.vertical.shift());
        ascent = ascent.max(a + shift);
        descent = descent.max(d - shift);
    };
    // An empty paragraph's line is as high as its mark, whatever is chosen for typing there
    // (E6 sizeleave: 18 points chosen, and the line stayed 16 pixels high).
    let mark = p.mark.as_ref().unwrap_or_else(|| p.format_at(range.start));
    let mut first = None;
    let mut pictures = Vec::new();
    let mut at = 0;
    for run in p.runs() {
        let run_range = at..at + run.len;
        if run_range.start < range.end && range.start < run_range.end {
            match &run.graphic {
                Some(g) => {
                    let shift = f64::from(run.format.vertical.shift());
                    pictures.push((g.ascent() + shift, g.descent() - shift));
                }
                None if p.text()[run_range].chars().all(|c| metrics.hides(c)) => {}
                None => {
                    measure(&run.format);
                    first.get_or_insert(&run.format);
                }
            }
        }
        at += run.len;
    }
    if range.end == p.text().len() {
        measure(mark);
        first.get_or_insert(mark);
    }
    match p.format.line_spacing {
        LineSpacing::Flexible(s) => {
            let spacing = px(s);
            // What the first text reaches where it is not raised only centres it (L8 tight:
            // Subscript in lines of 10 points, 16 tall); a picture counts whole.
            for (a, d) in pictures {
                let above = ((spacing + a - d) / 2.0).floor();
                ascent = ascent.max(above).max(a);
                descent = descent.max(spacing - above).max(d);
            }
            if let Some((a, d)) = first.map(|f| metrics.vertical(f)) {
                let above = ((spacing + a - d) / 2.0).floor();
                ascent = ascent.max(above);
                descent = descent.max(spacing - above);
            }
            (ascent + descent, ascent)
        }
        LineSpacing::Fixed(s) => {
            let spacing = px(s);
            (spacing, (spacing * 4.0 / 5.0).floor())
        }
    }
}

fn is_break_after(c: char) -> bool {
    matches!(c, ' ' | '-' | '\u{2014}' | '\u{ad}')
}

/// QuickDraw style bits, as font families number their styles.
mod style {
    pub const BOLD: u8 = 0x01;
    pub const ITALIC: u8 = 0x02;
    pub const OUTLINE: u8 = 0x08;
    pub const SHADOW: u8 = 0x10;
    pub const CONDENSE: u8 = 0x20;
    pub const EXTEND: u8 = 0x40;
}

/// The styles of a character format that can change its width.
fn width_styles(f: &CharFormat) -> u8 {
    [
        (f.bold, style::BOLD),
        (f.italic, style::ITALIC),
        (f.outline, style::OUTLINE),
        (f.shadow, style::SHADOW),
        (f.condense, style::CONDENSE),
        (f.extend, style::EXTEND),
    ]
    .iter()
    .filter(|(on, _)| *on)
    .fold(0, |acc, (_, bit)| acc | bit)
}

/// Screen metrics read from a file written by `harness/fontmetrics` (lab data: Apple's fonts).
///
/// A size with a bitmap font is measured with the bitmap; other sizes with the TrueType font,
/// by its hdmx table where it has the size and otherwise by its advance widths scaled to the
/// size and rounded. A style the font has no bitmap or outline for is drawn from the plain one
/// and made wider: bold, outline and extend by a pixel, shadow by two, condense a pixel
/// narrower (QuickDraw's defaults, which L1 confirmed for bold).
#[derive(Default)]
pub struct ScreenMetrics {
    families: HashMap<String, i32>,
    /// (family, size, style) to the first character code and the widths from there.
    bitmaps: HashMap<(i32, u16, u8), (u32, Vec<i32>)>,
    /// (family, size, style) to the bitmap font's ascent and descent.
    bitmap_vertical: HashMap<(i32, u16, u8), (i32, i32)>,
    /// (family, style) to the units per em and the advance of each code from 0.
    outlines: HashMap<(i32, u8), (f64, Vec<i32>)>,
    /// (family, style) to the units per em, ascender and descender (negative).
    outline_vertical: HashMap<(i32, u8), (f64, i32, i32)>,
    /// (family, style, size) to the width of each code from 0.
    hdmx: HashMap<(i32, u8, u16), Vec<i32>>,
}

impl ScreenMetrics {
    pub fn parse(text: &str) -> ScreenMetrics {
        let mut m = ScreenMetrics::default();
        for line in text.lines() {
            let f: Vec<&str> = line.split(' ').collect();
            let n = |i: usize| f.get(i).and_then(|v| v.parse::<i32>().ok()).unwrap_or(0);
            let list = |from: usize| f[from..].iter().map(|w| w.parse().unwrap_or(-1)).collect::<Vec<i32>>();
            match f.first() {
                Some(&"family") if f.len() > 2 => {
                    m.families.insert(f[1].replace('_', " "), n(2));
                }
                Some(&"bitmap") if f.len() > 8 => {
                    let key = (n(1), n(2) as u16, n(3) as u8);
                    m.bitmaps.insert(key, (n(7) as u32, list(8)));
                    m.bitmap_vertical.insert(key, (n(4), n(5)));
                }
                Some(&"vertical") if f.len() > 5 => {
                    m.outline_vertical.insert((n(1), n(2) as u8), (f64::from(n(3)), n(4), n(5)));
                }
                Some(&"outline") if f.len() > 5 => {
                    m.outlines.insert((n(1), n(2) as u8), (f64::from(n(3)), list(5)));
                }
                Some(&"hdmx") if f.len() > 5 => {
                    m.hdmx.insert((n(1), n(2) as u8, n(3) as u16), list(5));
                }
                _ => {}
            }
        }
        m
    }

    /// The width of a code in the font of exactly this style, if there is one at this size.
    fn width(&self, family: i32, size: u16, style: u8, code: u32) -> Option<i32> {
        // Missing characters draw the font's missing-glyph shape; in a bitmap font it follows
        // the last code. (For outlines, unconfirmed.)
        let pick = |widths: &[i32], i: Option<u32>| -> i32 {
            let w = i.and_then(|i| widths.get(i as usize)).copied().unwrap_or(-1);
            if w < 0 { widths.last().copied().unwrap_or(0).max(0) } else { w }
        };
        if let Some((first, widths)) = self.bitmaps.get(&(family, size, style)) {
            return Some(pick(widths, code.checked_sub(*first)));
        }
        if self.bitmaps.keys().any(|&(f, s, _)| f == family && s == size) {
            return None; // a bitmap of another style at this size wins over outlines
        }
        if let Some(widths) = self.hdmx.get(&(family, style, size)) {
            return Some(pick(widths, Some(code)));
        }
        let (upem, advances) = self.outlines.get(&(family, style))?;
        let a = advances.get(code as usize).copied().unwrap_or(-1).max(0);
        Some((f64::from(a) * f64::from(size) / upem).round() as i32)
    }
}

impl ScreenMetrics {
    /// Ascent and descent of the font of exactly this style at this size, like `width`.
    fn font_vertical(&self, family: i32, size: u16, style: u8) -> Option<(i32, i32)> {
        if let Some(&v) = self.bitmap_vertical.get(&(family, size, style)) {
            return Some(v);
        }
        if self.bitmaps.keys().any(|&(f, s, _)| f == family && s == size) {
            return None;
        }
        let &(upem, ascender, descender) = self.outline_vertical.get(&(family, style))?;
        // The hhea ascender and (negative) descender are scaled and rounded half up, the
        // descender before its sign is dropped: Geneva 30 (30, -7.5) has lines of 37, Times 30
        // (22.5, -7.5) of 30, Helvetica 30 (23.1, -6.9) of 30, Palatino 30 (24.7, -8.3) of 33.
        let rounded = |v: i32| (f64::from(v) * f64::from(size) / upem + 0.5).floor() as i32;
        Some((rounded(ascender), -rounded(descender)))
    }
}

impl Metrics for ScreenMetrics {
    /// Outline and shadow drawn from the plain font reach further: outline one pixel up and
    /// down, shadow one up and two down. (The sums give WriteNow's line heights for Geneva 12,
    /// 17 and 18 pixels; how they split around the baseline is an assumption.)
    fn vertical(&self, format: &CharFormat) -> (f64, f64) {
        let Some(&family) = self.families.get(&format.font) else { return (0.0, 0.0) };
        let wanted = width_styles(format);
        let (v, drawn) = match self.font_vertical(family, format.size, wanted) {
            Some(v) => (v, wanted),
            None => (self.font_vertical(family, format.size, 0).unwrap_or((0, 0)), 0),
        };
        let added = wanted & !drawn;
        let (mut ascent, mut descent) = v;
        if added & style::OUTLINE != 0 {
            ascent += 1;
            descent += 1;
        }
        if added & style::SHADOW != 0 {
            ascent += 1;
            descent += 2;
        }
        (f64::from(ascent), f64::from(descent))
    }

    fn advance(&self, format: &CharFormat, c: char) -> f64 {
        let Some(&family) = self.families.get(&format.font) else { return 0.0 };
        let code = crate::mac_roman::encode_char(c).map_or(u32::from(b'?'), u32::from);
        let wanted = width_styles(format);
        let (w, drawn) = match self.width(family, format.size, wanted, code) {
            Some(w) => (w, wanted),
            None => (self.width(family, format.size, 0, code).unwrap_or(0), 0),
        };
        let added = wanted & !drawn;
        let extra = [
            (style::BOLD, 1),
            (style::OUTLINE, 1),
            (style::SHADOW, 2),
            (style::CONDENSE, -1),
            (style::EXTEND, 1),
        ]
        .iter()
        .filter(|(bit, _)| added & bit != 0)
        .map(|(_, e)| e)
        .sum::<i32>();
        f64::from(w + extra)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::format::ParaFormat;

    /// Every character 1 pixel wide.
    struct Mono;
    impl Metrics for Mono {
        fn advance(&self, _: &CharFormat, _: char) -> f64 {
            1.0
        }
    }

    fn lines_with_tabs(text: &str, width: u32, tabs: &[f64]) -> Vec<String> {
        let tabs = tabs.iter().map(|&t| (t, TabKind::Left)).collect();
        let frame = Frame { first: 0.0, left: 0.0, right: f64::from(width), tabs };
        let p = Paragraph::new(text, CharFormat::default(), ParaFormat::default());
        break_lines(&p, &Mono, &frame).into_iter().map(|r| text[r].to_owned()).collect()
    }

    fn lines(text: &str, width: u32) -> Vec<String> {
        lines_with_tabs(text, width, &[])
    }

    /// Hidden header and footer markers take no room (V2c).
    #[test]
    fn markers_take_no_room() {
        assert_eq!(lines("ab\u{e001}\u{e002}c de", 3), ["ab\u{e001}\u{e002}c ", "de"]);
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
        // A soft hyphen breaks only where its hyphen fits: "x ab" is 4 wide, with a hyphen 5.
        assert_eq!(lines("x ab\u{ad}cd", 4), ["x ", "ab\u{ad}cd"]);
        assert_eq!(lines("x ab\u{ad}cd", 5), ["x ab\u{ad}", "cd"]);
        assert_eq!(lines("abcdefghij", 4), ["abcd", "efgh", "ij"]);
    }

    #[test]
    fn tabs_go_to_the_next_stop_or_the_next_line() {
        assert_eq!(lines_with_tabs("ab\tcd\tef\tgh", 30, &[10.0, 20.0]), ["ab\tcd\tef", "\tgh"]);
        // Past the last stop at the start of a line, a tab stays on it, with no width.
        assert_eq!(lines_with_tabs("\tab", 30, &[]), ["\tab"]);
        let p = Paragraph::new("ab\tc", CharFormat::default(), ParaFormat::default());
        let frame = Frame { first: 5.0, left: 0.0, right: 30.0, tabs: vec![(10.0, TabKind::Left)] };
        let edges: Vec<f64> = lay_out(&p, &Mono, &frame)[0].edges.iter().map(|e| e.1).collect();
        assert_eq!(edges, [5.0, 6.0, 7.0, 10.0, 11.0]);
    }

    /// Where the text after a tab starts, as L7 measured it with stops of each kind.
    #[test]
    fn tab_kinds() {
        let start_after_tab = |text: &str, stop: f64, kind: TabKind| -> f64 {
            let p = Paragraph::new(text, CharFormat::default(), ParaFormat::default());
            let frame = Frame { first: 10.0, left: 10.0, right: 100.0, tabs: vec![(stop, kind)] };
            lay_out(&p, &Mono, &frame)[0].edges[1].1
        };
        assert_eq!(start_after_tab("\tabcd", 40.0, TabKind::Left), 40.0);
        assert_eq!(start_after_tab("\tabcd", 40.0, TabKind::Right), 36.0);
        assert_eq!(start_after_tab("\tabcde", 40.0, TabKind::Center), 37.0);
        assert_eq!(start_after_tab("\t12.5", 40.0, TabKind::Decimal), 38.0);
        assert_eq!(start_after_tab("\tabcd", 40.0, TabKind::Decimal), 36.0);
        // No room before the stop: the text starts at the tab.
        assert_eq!(start_after_tab("\tabcdefghijklmnopqrstuvwxyz0123456789", 20.0, TabKind::Center), 10.0);
    }

    /// Lays out L7's documents and compares where the text after each tab starts with where
    /// its ink starts in L7's screenshots (paper x = screen x - 1; "A", "b", "X" and "1" start
    /// their ink 1, 1, 1 and 3 pixels right of their origin, read from the first line).
    #[test]
    fn lab_tabs_l7() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        let mut failures = Vec::new();
        let mut seen = 0;
        for (name, measured) in [
            ("center3", &[179.0][..]),
            ("right3", &[143.0]),
            ("decimal3", &[184.0]),
            ("decimalnone", &[143.0]),
            ("center125", &[72.0]),
            ("rightpast", &[432.0]),
            ("twostops", &[198.0, 326.0]),
        ] {
            let Ok(data) = std::fs::read(lab.join(format!("docs/L7/{name}.wn"))) else { continue };
            let doc = crate::wn::read(&data).unwrap();
            let p = &doc.body.paragraphs[1];
            let line = &lay_out(p, &metrics, &Frame::new(&p.format, doc.paper.width))[0];
            let ours: Vec<f64> = line
                .edges
                .iter()
                .filter(|&&(o, _)| o > 0 && &p.text()[o - 1..o] == "\t")
                .map(|&(_, x)| x)
                .collect();
            if ours != measured {
                failures.push(format!("{name}: WriteNow {measured:?}, ours {ours:?}"));
            }
            seen += 1;
        }
        assert_eq!(seen, 7, "L7 documents");
        assert!(failures.is_empty(), "{} of {seen} differ:\n{}", failures.len(), failures.join("\n"));
    }

    /// Fonts with the ascents and descents of three of the System's bitmap fonts.
    struct Fonts;

    impl Metrics for Fonts {
        fn advance(&self, _: &CharFormat, _: char) -> f64 {
            1.0
        }
        fn vertical(&self, f: &CharFormat) -> (f64, f64) {
            match (f.font.as_str(), f.size) {
                ("Geneva", 12) => (12.0, 3.0),
                ("Geneva", 9) => (10.0, 2.0),
                ("Times", 12) => (9.0, 3.0),
                other => panic!("no metrics for {other:?}"),
            }
        }
    }

    #[test]
    fn baselines_measured_in_l5() {
        let line = |font: &str, size: u16, spacing: LineSpacing| {
            let chars = CharFormat { font: font.to_owned(), size, ..CharFormat::default() };
            let p = Paragraph::new("H", chars, ParaFormat { line_spacing: spacing, ..ParaFormat::default() });
            line_height(&p, &Fonts, 0..1)
        };
        let flexible = |points: i32| LineSpacing::Flexible(Twips(points * 20));
        let fixed = |points: i32| LineSpacing::Fixed(Twips(points * 20));
        // (spacing in points, line height, baseline) as L5 measured them for Geneva 12.
        for (points, height, baseline) in [
            (14, 15, 12),
            (16, 16, 12),
            (18, 18, 13),
            (19, 19, 14),
            (20, 20, 14),
            (21, 21, 15),
            (22, 22, 15),
            (23, 23, 16),
            (24, 24, 16),
            (30, 30, 19),
            (40, 40, 24),
        ] {
            assert_eq!(line("Geneva", 12, flexible(points)), (height as f64, baseline as f64), "{points}");
        }
        assert_eq!(line("Geneva", 9, flexible(20)), (20.0, 14.0));
        assert_eq!(line("Times", 12, flexible(20)), (20.0, 13.0));
        // L6.
        assert_eq!(line("Times", 12, flexible(16)), (16.0, 11.0));
        assert_eq!(line("Times", 12, flexible(17)), (17.0, 11.0));
        assert_eq!(line("Times", 12, flexible(24)), (24.0, 15.0));
        assert_eq!(line("Times", 12, fixed(24)), (24.0, 19.0));
        for (points, baseline) in [(10, 8), (14, 11), (24, 19), (30, 24)] {
            assert_eq!(line("Geneva", 12, fixed(points)), (points as f64, baseline as f64));
        }
        assert_eq!(line("Geneva", 12, fixed(12)), (12.0, 9.0));
        assert_eq!(line("Geneva", 12, fixed(20)), (20.0, 16.0));
        assert_eq!(line("Geneva", 9, fixed(16)), (16.0, 12.0));
    }

    fn starts(text: &str, width: u32, alignment: Alignment) -> Vec<Vec<f64>> {
        let frame = Frame { first: 0.0, left: 0.0, right: f64::from(width), tabs: vec![] };
        let format = ParaFormat { alignment, ..ParaFormat::default() };
        let p = Paragraph::new(text, CharFormat::default(), format);
        lay_out(&p, &Mono, &frame).iter().map(|l| l.edges.iter().map(|e| e.1).collect()).collect()
    }

    #[test]
    fn alignment() {
        assert_eq!(starts("ab", 7, Alignment::Center), [[2.0, 3.0, 4.0]]);
        assert_eq!(starts("ab ", 7, Alignment::Right), [[5.0, 6.0, 7.0, 8.0]]);
        // "a b c d" is 7 wide in 12: 5 spare pixels over 3 spaces, 1 each and the last two 2.
        let lines = starts("a b c d eeeee", 12, Alignment::Justify);
        assert_eq!(lines[0], [0.0, 1.0, 3.0, 4.0, 7.0, 8.0, 11.0, 12.0, 13.0]);
        // The paragraph's last line stays left-aligned.
        assert_eq!(lines[1], [0.0, 1.0, 2.0, 3.0, 4.0, 5.0]);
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
        lab_corpus("L1", 13);
    }

    #[test]
    fn lab_corpus_l2() {
        lab_corpus("L2", 14);
    }

    #[test]
    fn lab_corpus_l3() {
        lab_corpus("L3", 10);
    }

    #[test]
    fn lab_corpus_l4() {
        lab_corpus("L4", 26);
    }

    /// The text heights recorded in the F1 to F3 documents (character and paragraph formats,
    /// breaks, headers and footers), and in those with pictures and horizontal lines, against the heights of our lines.
    #[test]
    fn lab_heights_f() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        let mut failures = Vec::new();
        let mut seen = 0;
        for experiment in ["F1", "F2", "F3", "L5", "L6", "L8", "L9", "L10", "G1", "G2", "G3", "H1", "H2"] {
            let Ok(entries) = std::fs::read_dir(lab.join("docs").join(experiment)) else { continue };
            for path in entries.flatten().map(|e| e.path()) {
                if path.extension().is_none_or(|e| e != "wn") {
                    continue;
                }
                let data = std::fs::read(&path).unwrap();
                let doc = crate::wn::read(&data).unwrap();
                let recorded: u32 = crate::wn::main_text_heights(&data).unwrap().iter().sum();
                let tables = doc.body.paragraphs.iter().filter_map(|p| p.table_before.as_ref());
                let tables: f64 = tables.map(|t| t.height()).sum();
                let ours: f64 = tables
                    + doc
                        .body
                        .paragraphs
                        .iter()
                        .flat_map(|p| lay_out(p, &metrics, &Frame::new(&p.format, doc.paper.width)))
                        .map(|l| l.height)
                        .sum::<f64>();
                if ours != f64::from(recorded) {
                    let name = path.file_stem().unwrap().to_string_lossy();
                    failures.push(format!("{experiment} {name}: text height {recorded}, ours {ours}"));
                }
                seen += 1;
            }
        }
        assert!(failures.is_empty(), "{} of {seen} differ:\n{}", failures.len(), failures.join("\n"));
    }

    /// The text a PostScript file from LaserWriter 8 draws, page by page: each moveto with the
    /// strings shown after it, joined. Enough for P2's files, which draw one line per moveto.
    pub(crate) fn printed_lines(ps: &str) -> Vec<Vec<(f64, f64, String)>> {
        let mut pages: Vec<Vec<(f64, f64, String)>> = Vec::new();
        let Some(body) = ps.find("%%Page: 1 1") else { return pages };
        for line in ps[body..].split(['\r', '\n']) {
            if line.starts_with("%%Page:") {
                pages.push(Vec::new());
            } else if let Some(at) = line.strip_suffix(" :M") {
                let xy: Vec<f64> = at.split(' ').filter_map(|v| v.parse().ok()).collect();
                if let (Some(page), [x, y]) = (pages.last_mut(), xy.as_slice()) {
                    page.push((*x, *y, String::new()));
                }
            } else if let (Some(open), Some(close)) = (line.find('('), line.rfind(')')) {
                let mut text = Vec::new();
                let mut chars = line[open + 1..close].bytes().peekable();
                while let Some(c) = chars.next() {
                    if c != b'\\' {
                        text.push(c);
                        continue;
                    }
                    let mut octal = 0u32;
                    let mut digits = 0;
                    while digits < 3 && chars.peek().is_some_and(|d| (b'0'..=b'7').contains(d)) {
                        octal = octal * 8 + u32::from(chars.next().unwrap() - b'0');
                        digits += 1;
                    }
                    if digits > 0 {
                        text.push(octal as u8);
                    } else if let Some(c) = chars.next() {
                        text.push(c);
                    }
                }
                if let Some(last) = pages.last_mut().and_then(|p| p.last_mut()) {
                    last.2.push_str(&crate::mac_roman::decode(&text));
                }
            }
        }
        pages
    }

    /// P2: what WriteNow printed with LaserWriter 8 to PostScript. Every line starts at the
    /// left margin (72 points from the paper's edge, 42 in the driver's coordinates, whose
    /// origin is the imageable area's corner at 30, 31), holds the text of our line without
    /// its trailing spaces, and lies as far below the page's first line as our layout says.
    #[test]
    fn lab_printed_lines_p2() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        let Ok(entries) = std::fs::read_dir(lab.join("docs/P2")) else { return };
        let mut failures = Vec::new();
        let mut seen = 0;
        for path in entries.flatten().map(|e| e.path()) {
            if path.extension().is_none_or(|e| e != "ps") {
                continue;
            }
            let name = path.file_stem().unwrap().to_string_lossy().into_owned();
            let Ok(data) = std::fs::read(path.with_extension("wn")) else { continue };
            let doc = crate::wn::read(&data).unwrap();
            let ps = crate::mac_roman::decode(&std::fs::read(&path).unwrap());
            let printed: Vec<(f64, f64, String)> = printed_lines(&ps).into_iter().flatten().collect();
            // Our lines: text without trailing spaces, and the baseline from the text's top.
            let mut ours: Vec<(f64, String)> = Vec::new();
            let mut top = 0.0;
            for p in &doc.body.paragraphs {
                for l in lay_out(p, &metrics, &Frame::new(&p.format, doc.paper.width)) {
                    ours.push((
                        top + l.top + l.baseline,
                        p.text()[l.range.clone()].trim_end_matches(' ').to_owned(),
                    ));
                }
                top += lay_out(p, &metrics, &Frame::new(&p.format, doc.paper.width))
                    .iter()
                    .map(|l| l.height)
                    .sum::<f64>();
            }
            let texts = |v: &[(f64, f64, String)]| v.iter().map(|l| l.2.clone()).collect::<Vec<_>>();
            let our_texts: Vec<String> = ours.iter().map(|l| l.1.clone()).collect();
            if texts(&printed) != our_texts {
                failures.push(format!("{name}: printed {:?}\n  ours {:?}", texts(&printed), our_texts));
            }
            if let Some(x) = printed.iter().map(|l| l.0).find(|&x| x != 42.0) {
                failures.push(format!("{name}: a line at x {x}"));
            }
            // Within a page, the baselines lie as far apart as ours.
            let mut i = 0;
            for page in printed_lines(&ps) {
                for (k, line) in page.iter().enumerate() {
                    let (want, got) = (line.1 - page[0].1, ours[i].0 - ours[i - k].0);
                    if want != got {
                        failures.push(format!("{name}: line {i} {want} below the page's first, ours {got}"));
                    }
                    i += 1;
                }
            }
            seen += 1;
        }
        eprintln!("compared {seen} P2 printouts");
        assert!(failures.is_empty(), "{} differences:\n{}", failures.len(), failures.join("\n"));
    }

    /// Lays out every document of an experiment with the lab's screen font widths and compares
    /// the lines with WriteNow's "Text with line breaks" export of it, which leaves out soft
    /// hyphens.
    fn lab_corpus(experiment: &str, at_least: usize) {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        let Ok(entries) = std::fs::read_dir(lab.join("docs").join(experiment)) else { return };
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
            let mut got: Vec<String> = Vec::new();
            for p in &doc.body.paragraphs {
                got.extend(
                    break_lines(p, &metrics, &Frame::new(&p.format, doc.paper.width))
                        .into_iter()
                        .map(|r| p.text()[r].chars().filter(|&c| c != '\u{ad}').collect()),
                );
            }
            if got != want {
                failures.push(format!("{name}:\n  WriteNow: {want:?}\n  ours:     {got:?}"));
            }
            // The text height WriteNow recorded against the height of our lines.
            let data = std::fs::read(&path).unwrap();
            let recorded: u32 = crate::wn::main_text_heights(&data).unwrap().iter().sum();
            let ours: f64 = doc
                .body
                .paragraphs
                .iter()
                .flat_map(|p| lay_out(p, &metrics, &Frame::new(&p.format, doc.paper.width)))
                .map(|l| l.height)
                .sum();
            if ours != f64::from(recorded) {
                failures.push(format!("{name}: text height {recorded}, ours {ours}"));
            }
            seen += 1;
        }
        assert!(seen >= at_least, "only {seen} {experiment} documents");
        assert!(failures.is_empty(), "{} of {seen} differ:\n{}", failures.len(), failures.join("\n"));
    }
}
