//! Breaking paragraphs into lines, and how tall the lines are.
//!
//! Lengths are in screen pixels, 72 to the inch, as WriteNow lays out text on screen. The rules
//! come from WriteNow's own line breaks (experiments L1 to L3, "Text with line breaks") and the
//! text heights its files record; what is not yet confirmed is marked as such.

use std::collections::HashMap;
use std::ops::Range;

use crate::cluster::{Cluster, clusters_from};
use crate::document::{Numbering, Paragraph, special};
use crate::format::{Alignment, CharFormat, LineSpacing, ParaFormat, TabKind};
use crate::units::Twips;

/// How wide and tall characters are.
pub trait Metrics {
    /// The advance width of `c` in `format`, in pixels.
    fn advance(&self, format: &CharFormat, c: char) -> f64;

    /// The advance width of `c` with Page Setup's Fractional Widths on.
    fn fractional_advance(&self, format: &CharFormat, c: char) -> f64 {
        self.advance(format, c)
    }

    /// How wide `c` is drawn, if that is not its advance width, and how many times as wide as the font has it
    /// that is: the characters of a word are then drawn as much further apart, or closer together, as fills
    /// its room (see [`Word`]).
    fn drawn(&self, _format: &CharFormat, _c: char) -> Option<(f64, f64)> {
        None
    }

    /// The advance width of what a reader sees as one character though it is several, such as a letter
    /// with an accent of its own or an emoji of five ([`crate::cluster`]).
    fn cluster_advance(&self, format: &CharFormat, cluster: &str) -> f64 {
        cluster.chars().map(|c| self.advance(format, c)).sum()
    }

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

    /// Whether a field shows its number (see [`Numbers`]); if not, `advance` says how wide it is.
    fn numbers(&self, _c: char) -> bool {
        true
    }

    /// Whether lines are placed for paper: they break as in the window, but italic text keeps
    /// no room for its slant (L17).
    fn on_paper(&self) -> bool {
        false
    }

    /// The advance width of the font's widest character: a tab's leader stands once in each such
    /// width (LD2).
    fn widest(&self, format: &CharFormat) -> f64 {
        (0x20..=0xff).map(|b| self.advance(format, crate::mac_roman::decode_byte(b))).fold(0.0, f64::max)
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
    fn fractional_advance(&self, format: &CharFormat, c: char) -> f64 {
        (**self).fractional_advance(format, c)
    }
    fn drawn(&self, format: &CharFormat, c: char) -> Option<(f64, f64)> {
        (**self).drawn(format, c)
    }
    fn cluster_advance(&self, format: &CharFormat, cluster: &str) -> f64 {
        (**self).cluster_advance(format, cluster)
    }
    fn shows_markers(&self) -> bool {
        (**self).shows_markers()
    }
    fn on_paper(&self) -> bool {
        (**self).on_paper()
    }
    fn field(&self, c: char) -> Option<String> {
        (**self).field(c)
    }
    fn widest(&self, format: &CharFormat) -> f64 {
        (**self).widest(format)
    }
    fn vertical(&self, format: &CharFormat) -> (f64, f64) {
        (**self).vertical(format)
    }
    fn hides(&self, c: char) -> bool {
        (**self).hides(c)
    }
    fn numbers(&self, c: char) -> bool {
        (**self).numbers(c)
    }
}

impl<T: Metrics + ?Sized> Metrics for Box<T> {
    fn advance(&self, format: &CharFormat, c: char) -> f64 {
        (**self).advance(format, c)
    }
    fn fractional_advance(&self, format: &CharFormat, c: char) -> f64 {
        (**self).fractional_advance(format, c)
    }
    fn drawn(&self, format: &CharFormat, c: char) -> Option<(f64, f64)> {
        (**self).drawn(format, c)
    }
    fn cluster_advance(&self, format: &CharFormat, cluster: &str) -> f64 {
        (**self).cluster_advance(format, cluster)
    }
    fn shows_markers(&self) -> bool {
        (**self).shows_markers()
    }
    fn on_paper(&self) -> bool {
        (**self).on_paper()
    }
    fn field(&self, c: char) -> Option<String> {
        (**self).field(c)
    }
    fn widest(&self, format: &CharFormat) -> f64 {
        (**self).widest(format)
    }
    fn vertical(&self, format: &CharFormat) -> (f64, f64) {
        (**self).vertical(format)
    }
    fn hides(&self, c: char) -> bool {
        (**self).hides(c)
    }
    fn numbers(&self, c: char) -> bool {
        (**self).numbers(c)
    }
}

/// The metrics of a document: with Page Setup's Fractional Widths on, `metrics`' fractional
/// advances take the place of the others. An updating date or time is as wide as what it shows `now`, if that is known.
#[derive(Clone, Copy, Debug)]
pub struct Widths<M> {
    pub metrics: M,
    pub fractional: bool,
    pub now: Option<(crate::clock::Clock, crate::words::Language)>,
}

impl<M: Metrics> Widths<M> {
    pub fn new(metrics: M, fractional: bool) -> Widths<M> {
        Widths { metrics, fractional, now: None }
    }

    /// The same with other metrics.
    pub fn of<N>(&self, metrics: N) -> Widths<N> {
        Widths { metrics, fractional: self.fractional, now: self.now }
    }

    /// What such a field shows now.
    fn shows(&self, c: char) -> Option<String> {
        let (clock, language) = self.now?;
        match c {
            special::DATE => Some(clock.date_text(language)),
            special::TIME => Some(clock.time_text(language)),
            _ => None,
        }
    }
}

impl<M: Metrics> Metrics for Widths<M> {
    fn advance(&self, format: &CharFormat, c: char) -> f64 {
        if let special::DATE | special::TIME = c
            && let Some(text) = self.shows(c)
        {
            return text.chars().map(|c| self.advance(format, c)).sum();
        }
        if self.fractional {
            self.metrics.fractional_advance(format, c)
        } else {
            self.metrics.advance(format, c)
        }
    }
    fn fractional_advance(&self, format: &CharFormat, c: char) -> f64 {
        match self.shows(c) {
            Some(text) => text.chars().map(|c| self.metrics.fractional_advance(format, c)).sum(),
            None => self.metrics.fractional_advance(format, c),
        }
    }
    fn drawn(&self, format: &CharFormat, c: char) -> Option<(f64, f64)> {
        if self.fractional { None } else { self.metrics.drawn(format, c) }
    }
    fn cluster_advance(&self, format: &CharFormat, cluster: &str) -> f64 {
        self.metrics.cluster_advance(format, cluster)
    }
    fn shows_markers(&self) -> bool {
        self.metrics.shows_markers()
    }
    fn on_paper(&self) -> bool {
        self.metrics.on_paper()
    }
    fn field(&self, c: char) -> Option<String> {
        self.shows(c).or_else(|| self.metrics.field(c))
    }
    fn widest(&self, format: &CharFormat) -> f64 {
        self.metrics.widest(format)
    }
    fn vertical(&self, format: &CharFormat) -> (f64, f64) {
        self.metrics.vertical(format)
    }
    fn hides(&self, c: char) -> bool {
        self.metrics.hides(c)
    }
    fn numbers(&self, c: char) -> bool {
        self.metrics.numbers(c)
    }
}

/// Metrics for the printed pages (`Metrics::on_paper`).
pub struct OnPaper<M>(pub M);

impl<M: Metrics> Metrics for OnPaper<M> {
    fn advance(&self, format: &CharFormat, c: char) -> f64 {
        self.0.advance(format, c)
    }
    fn fractional_advance(&self, format: &CharFormat, c: char) -> f64 {
        self.0.fractional_advance(format, c)
    }
    fn drawn(&self, format: &CharFormat, c: char) -> Option<(f64, f64)> {
        self.0.drawn(format, c)
    }
    fn cluster_advance(&self, format: &CharFormat, cluster: &str) -> f64 {
        self.0.cluster_advance(format, cluster)
    }
    fn widest(&self, format: &CharFormat) -> f64 {
        self.0.widest(format)
    }
    fn vertical(&self, format: &CharFormat) -> (f64, f64) {
        self.0.vertical(format)
    }
    fn hides(&self, c: char) -> bool {
        self.0.hides(c)
    }
    fn numbers(&self, c: char) -> bool {
        self.0.numbers(c)
    }
    fn shows_markers(&self) -> bool {
        self.0.shows_markers()
    }
    fn on_paper(&self) -> bool {
        true
    }
    fn field(&self, c: char) -> Option<String> {
        self.0.field(c)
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
    fn fractional_advance(&self, format: &CharFormat, c: char) -> f64 {
        if c == special::FOOTNOTE || c == special::FOOTNOTE_NUMBER {
            0.0
        } else {
            self.0.fractional_advance(format, c)
        }
    }
    fn drawn(&self, format: &CharFormat, c: char) -> Option<(f64, f64)> {
        self.0.drawn(format, c)
    }
    fn cluster_advance(&self, format: &CharFormat, cluster: &str) -> f64 {
        self.0.cluster_advance(format, cluster)
    }
    fn widest(&self, format: &CharFormat) -> f64 {
        self.0.widest(format)
    }
    fn vertical(&self, format: &CharFormat) -> (f64, f64) {
        self.0.vertical(format)
    }
    fn hides(&self, c: char) -> bool {
        c == special::FOOTNOTE || self.0.hides(c)
    }
    fn numbers(&self, c: char) -> bool {
        c == special::PAGE_NUMBER && self.0.numbers(c)
    }
    fn shows_markers(&self) -> bool {
        self.0.shows_markers()
    }
    fn on_paper(&self) -> bool {
        self.0.on_paper()
    }
    fn field(&self, c: char) -> Option<String> {
        self.0.field(c)
    }
}

/// Metrics by which lines end: the icons of Show Markers have no part in that (G5 fullshown, fullcut).
struct WithoutIcons<'a>(&'a dyn Metrics);

impl Metrics for WithoutIcons<'_> {
    fn advance(&self, format: &CharFormat, c: char) -> f64 {
        self.0.advance(format, c)
    }
    fn fractional_advance(&self, format: &CharFormat, c: char) -> f64 {
        self.0.fractional_advance(format, c)
    }
    fn drawn(&self, format: &CharFormat, c: char) -> Option<(f64, f64)> {
        self.0.drawn(format, c)
    }
    fn cluster_advance(&self, format: &CharFormat, cluster: &str) -> f64 {
        self.0.cluster_advance(format, cluster)
    }
    fn widest(&self, format: &CharFormat) -> f64 {
        self.0.widest(format)
    }
    fn vertical(&self, format: &CharFormat) -> (f64, f64) {
        self.0.vertical(format)
    }
    fn hides(&self, c: char) -> bool {
        self.0.hides(c)
    }
    fn numbers(&self, c: char) -> bool {
        self.0.numbers(c)
    }
    fn on_paper(&self) -> bool {
        self.0.on_paper()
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

impl Shown<'_> {
    /// How wide `c` shows when `advance` gives the characters' widths.
    fn wide(&self, c: char, advance: impl Fn(char) -> f64) -> f64 {
        match c {
            special::DATE => self.date.chars().map(advance).sum(),
            special::TIME => self.time.chars().map(advance).sum(),
            special::PAGE_NUMBER if self.page_icons => MARKER_ADVANCE,
            c => advance(c),
        }
    }
}

impl Metrics for Shown<'_> {
    fn advance(&self, format: &CharFormat, c: char) -> f64 {
        self.wide(c, |c| self.metrics.advance(format, c))
    }
    fn fractional_advance(&self, format: &CharFormat, c: char) -> f64 {
        self.wide(c, |c| self.metrics.fractional_advance(format, c))
    }
    fn drawn(&self, format: &CharFormat, c: char) -> Option<(f64, f64)> {
        self.metrics.drawn(format, c)
    }
    fn cluster_advance(&self, format: &CharFormat, cluster: &str) -> f64 {
        self.metrics.cluster_advance(format, cluster)
    }
    fn widest(&self, format: &CharFormat) -> f64 {
        self.metrics.widest(format)
    }
    fn vertical(&self, format: &CharFormat) -> (f64, f64) {
        self.metrics.vertical(format)
    }
    fn hides(&self, c: char) -> bool {
        self.metrics.hides(c)
    }
    fn numbers(&self, c: char) -> bool {
        !(c == special::PAGE_NUMBER && self.page_icons) && self.metrics.numbers(c)
    }
    fn shows_markers(&self) -> bool {
        self.markers
    }
    fn on_paper(&self) -> bool {
        self.metrics.on_paper()
    }
    fn field(&self, c: char) -> Option<String> {
        match c {
            special::DATE => Some(self.date.to_owned()),
            special::TIME => Some(self.time.to_owned()),
            _ => None,
        }
    }
}

/// The numbers the fields in a paragraph show: its text holds only that they are there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Numbers {
    /// Whether notes show theirs (Auto-Number Footnotes).
    pub auto: bool,
    /// The first footnote reference's; those after it count on.
    pub reference: usize,
    /// The note's, at its start.
    pub note: usize,
    pub page: usize,
}

impl Default for Numbers {
    fn default() -> Numbers {
        Numbers::of(&Numbering::default())
    }
}

impl Numbers {
    /// Those at a document's start.
    pub fn of(numbering: &Numbering) -> Numbers {
        let note = usize::from(numbering.first_note.max(1));
        Numbers { auto: numbering.auto_notes, reference: note, note, page: numbering.first_page.into() }
    }

    /// With `count` footnote references more before the paragraph.
    pub fn after(self, count: usize) -> Numbers {
        Numbers { reference: self.reference + count, ..self }
    }

    /// Whether a paragraph shows any of them.
    pub fn shown_by(p: &Paragraph) -> bool {
        [special::FOOTNOTE, special::FOOTNOTE_NUMBER, special::PAGE_NUMBER].iter().any(|&c| p.has(c))
    }

    /// What the field `c` at byte `at` of a paragraph shows.
    fn at(&self, p: &Paragraph, at: usize, c: char) -> Option<usize> {
        match c {
            special::FOOTNOTE => Some(self.reference + p.notes_to(at)),
            special::FOOTNOTE_NUMBER => Some(self.note),
            special::PAGE_NUMBER => Some(self.page),
            _ => None,
        }
    }
}

/// Breaks a paragraph into lines (spec/layout.md), with the numbers its fields show.
///
/// Where lines break, a number has room for three digits, whatever it is; the text after it starts right
/// behind the digits it has (P19).
pub fn lay_out_in(p: &Paragraph, metrics: &dyn Metrics, frame: &Frame, numbers: &Numbers) -> Vec<Line> {
    if numbers.auto {
        lay_out_with(p, metrics, frame, numbers)
    } else {
        lay_out_with(p, &Unnumbered(metrics), frame, numbers)
    }
}

/// Where the characters of the line `range` of a paragraph stand with other numbers.
pub fn renumbered(
    p: &Paragraph,
    metrics: &dyn Metrics,
    frame: &Frame,
    range: &Range<usize>,
    numbers: &Numbers,
) -> Vec<(usize, f64)> {
    let unnumbered = Unnumbered(metrics);
    let metrics = if numbers.auto { metrics } else { &unnumbered };
    lay_line(p, metrics, frame, range.start, numbers, Some(range.end)).1
}

/// [`lay_out_in`] with the numbers a new document starts with.
pub fn lay_out(p: &Paragraph, metrics: &dyn Metrics, frame: &Frame) -> Vec<Line> {
    lay_out_in(p, metrics, frame, &Numbers::default())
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
    /// Where a line starts. Centred and right-aligned text has no first-line indent (L17).
    fn start(&self, format: &ParaFormat, is_first: bool) -> f64 {
        let has_indent = !matches!(format.alignment, Alignment::Center | Alignment::Right);
        if is_first && has_indent { self.first } else { self.left }
    }

    /// A left margin beyond the right one, as in a cell cut in two, leaves the first line the room up to the
    /// left margin, or to the paper's edge if that comes first (T21 hanging, hangrows, splitmore).
    pub fn new(format: &ParaFormat, paper: Twips) -> Frame {
        Frame {
            first: px(format.first_line),
            left: px(format.left_margin),
            right: px((paper - format.right_margin).max(format.left_margin.min(paper))),
            tabs: format.tabs.iter().map(|t| (px(t.position), t.kind)).collect(),
        }
    }

    /// The first tab stop right of `x`, if there is one before the right margin. In the
    /// paragraph's first line the left indent is one too (L17).
    fn next_stop(&self, x: f64, first: bool) -> Option<(f64, TabKind)> {
        let indent = first.then_some((self.left, TabKind::Left));
        self.tabs
            .iter()
            .copied()
            .chain(indent)
            .filter(|&(t, _)| t > x && t <= self.right)
            .reduce(|a, b| if b.0 < a.0 { b } else { a })
    }
}

/// Where each tab of a paragraph is in its text and which tab stop it goes to, on paper `paper` wide;
/// None for one that takes the rest of its line.
pub fn stops(p: &Paragraph, metrics: &dyn Metrics, paper: Twips) -> Vec<(usize, Option<Twips>)> {
    stops_and(p, metrics, paper, None)
}

/// The same, with a stop `far` beyond the end of the lines.
fn stops_and(
    p: &Paragraph,
    metrics: &dyn Metrics,
    paper: Twips,
    far: Option<Twips>,
) -> Vec<(usize, Option<Twips>)> {
    let frame = Frame::new(&p.format, paper);
    let mut out = Vec::new();
    // Where the line before ends, if a tab there would find no stop but the far one.
    let mut open = None;
    for line in lay_out(p, metrics, &frame) {
        let first = line.range.start == 0;
        let is_moved = open.is_some_and(|x| far.is_some_and(|far| x < px(far)));
        open = line.edges.last().map(|(_, x)| x).filter(|&x| frame.next_stop(x, first).is_none());
        for (i, _) in p.text()[line.range.clone()].match_indices('\t') {
            let at = line.range.start + i;
            let stop = line.edges.x_at(at).and_then(|x| frame.next_stop(x, first)).map(|(stop, _)| stop);
            let stop = stop.map(|stop| Twips((stop * 20.0).round() as i32)).filter(|_| i > 0 || !is_moved);
            out.push((at, stop.or(far)));
        }
    }
    out
}

/// The same as Word has it: there a tab also goes to a stop at the right that is beyond the end of the lines, as in a
/// table of contents that somebody took from a wider document. Here it takes the rest of its line, or begins the next.
pub(crate) fn stops_in_word(
    p: &Paragraph,
    metrics: &dyn Metrics,
    paper: Twips,
) -> Vec<(usize, Option<Twips>)> {
    let end = paper - p.format.right_margin;
    let far = p.format.tabs.iter().find(|tab| tab.position > end).filter(|tab| tab.kind == TabKind::Right);
    stops_and(p, metrics, paper, far.map(|tab| tab.position))
}

/// The edges of a line's characters, from its first one's start to its last one's end: of each the byte offset
/// in the paragraph's text and the horizontal position, in pixels from the paper's left edge. A book has as many
/// as it has letters, so they take no more room than they need.
#[derive(Clone, Debug, PartialEq)]
pub struct Edges {
    start: usize,
    /// How many bytes after the first each is; nothing if all characters are of one byte.
    after: Box<[u32]>,
    x: Box<[f64]>,
}

impl Edges {
    pub fn len(&self) -> usize {
        self.x.len()
    }

    pub fn is_empty(&self) -> bool {
        self.x.is_empty()
    }

    fn at(&self, i: usize) -> usize {
        self.start + self.after.get(i).map_or(i, |&after| after as usize)
    }

    /// The `i`-th one.
    pub fn get(&self, i: usize) -> (usize, f64) {
        (self.at(i), self.x[i])
    }

    pub fn first(&self) -> Option<(usize, f64)> {
        self.iter().next()
    }

    pub fn last(&self) -> Option<(usize, f64)> {
        self.iter().next_back()
    }

    pub fn iter(&self) -> impl DoubleEndedIterator<Item = (usize, f64)> + ExactSizeIterator + Clone + '_ {
        (0..self.len()).map(|i| self.get(i))
    }

    /// Where the one at a byte is, if there is one.
    pub fn x_at(&self, byte: usize) -> Option<f64> {
        let after = byte.checked_sub(self.start)?;
        let i = match self.after.is_empty() {
            true => after,
            false => self.after.binary_search(&u32::try_from(after).ok()?).ok()?,
        };
        self.x.get(i).copied()
    }

    /// Moves them to the right.
    pub(crate) fn shift(&mut self, by: f64) {
        self.x.iter_mut().for_each(|x| *x += by);
    }
}

impl From<Vec<(usize, f64)>> for Edges {
    fn from(edges: Vec<(usize, f64)>) -> Edges {
        let start = edges.first().map_or(0, |edge| edge.0);
        let after = edges.iter().map(|edge| (edge.0 - start) as u32);
        let single = after.clone().enumerate().all(|(i, after)| i == after as usize);
        Edges {
            start,
            after: if single { Box::default() } else { after.collect() },
            x: edges.iter().map(|edge| edge.1).collect(),
        }
    }
}

/// One laid-out line: its byte range in the paragraph's text and its characters' edges.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub range: Range<usize>,
    pub edges: Edges,
    /// What fills the room of its tabs.
    pub leaders: Vec<Leader>,
    /// The top of the line, from the top of its paragraph.
    pub top: f64,
    pub height: f64,
    /// The baseline, from the top of the line.
    pub baseline: f64,
    /// The edges in and at the end of italic text.
    pub slants: Vec<Slant>,
    /// Its words, if some are drawn wider or narrower than their characters are.
    pub words: Vec<Word>,
}

/// A stretch of a line in one format, up to and with the spaces after it, that starts at byte `at`. Its
/// characters are drawn `spread` pixels further apart than they are wide, or closer together, and `wide` times
/// as wide as the font has them: so it ends where the layout says. The LaserWriter driver spreads the difference over a whole stretch of text (P17).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Word {
    pub at: usize,
    pub spread: f64,
    pub wide: f64,
}

/// What fills the room of the tab at byte `at`: its leader, once in every `step` pixels (LD2). Where it
/// stands goes by the place on the paper, which a line in a column or in a table's cell does not know.
/// A tab without a leader has one, of no steps, if it takes the rest of its line: it says how much that is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Leader {
    pub at: usize,
    pub room: f64,
    /// The advance width of the font's widest character.
    pub step: f64,
    /// The first one stands further than this from the tab's start: half of what the leader leaves
    /// free of its step.
    pub gap: f64,
}

impl Leader {
    /// Where the leader stands when the tab starts at `x`, and the steps count from `origin`: so
    /// those of lines below each other are in columns. The last one's step ends before the text
    /// after the tab.
    pub fn places(&self, x: f64, origin: f64) -> Vec<f64> {
        if self.step < 1.0 {
            return Vec::new();
        }
        let first = ((x + self.gap - origin) / self.step).floor() + 1.0;
        let place = |k| origin + (first + f64::from(k)) * self.step;
        (0..).map(place).take_while(|at| at + self.step < x + self.room).collect()
    }
}

/// A character edge after an italic character, in byte `at`: the insertion point and the ends of
/// a selection show `caret` pixels right of it (half the overhang between italic characters, all
/// of it after the last: L15, L16), and clicks count from `click` pixels left of it, where the
/// text would end without the overhang (L16).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slant {
    pub at: usize,
    pub caret: f64,
    pub click: f64,
}

impl Line {
    fn slant(&self, at: usize) -> Option<&Slant> {
        self.slants.iter().find(|s| s.at == at)
    }

    /// Where the insertion point shows at byte `at`.
    pub fn caret(&self, at: usize) -> Option<f64> {
        let x = self.edges.x_at(at)?;
        Some(x + self.slant(at).map_or(0.0, |s| s.caret))
    }

    /// Edge `i` as clicks count it.
    pub fn click_edge(&self, i: usize) -> (usize, f64) {
        let (at, x) = self.edges.get(i);
        (at, x - self.slant(at).map_or(0.0, |s| s.click))
    }
}

/// Breaks a paragraph into lines; returns the byte range of each line in the paragraph's text.
pub fn break_lines(p: &Paragraph, metrics: &dyn Metrics, frame: &Frame) -> Vec<Range<usize>> {
    lay_out(p, metrics, frame).into_iter().map(|l| l.range).collect()
}

/// How far the slant of italic text makes it reach past its last character's advance: half its
/// ascent, rounded down (L12, L13). Plain text after it starts that much further, and a line
/// must have the room too when it ends in italic text; from one italic text to another none
/// is kept, whatever their fonts and sizes.
fn overhang(metrics: &dyn Metrics, format: &CharFormat) -> f64 {
    if format.italic { (metrics.vertical(format).0 / 2.0).floor() } else { 0.0 }
}

/// Where the text being measured has got to. The width of a run of characters of one format
/// counts as whole pixels, the nearest (it matters with Fractional Widths: L11 to L14).
struct Pen<'a> {
    metrics: &'a dyn Metrics,
    /// Where the run starts, and how wide it is so far.
    start: f64,
    run: f64,
    format: Option<&'a CharFormat>,
    /// Whether italic text keeps room for its slant.
    slants: bool,
}

impl<'a> Pen<'a> {
    fn new(metrics: &'a dyn Metrics, x: f64) -> Pen<'a> {
        Pen { metrics, start: x, run: 0.0, format: None, slants: true }
    }

    /// One like it that starts at `x`.
    fn at(&self, x: f64) -> Pen<'a> {
        Pen { start: x, run: 0.0, format: None, ..*self }
    }

    fn overhang(&self, format: &CharFormat) -> f64 {
        if self.slants { overhang(self.metrics, format) } else { 0.0 }
    }

    /// Goes on in `format`; returns where its text starts.
    fn change(&mut self, format: &'a CharFormat) -> f64 {
        if let Some(before) = self.format
            && !std::ptr::eq(before, format)
        {
            let hang = if format.italic { 0.0 } else { self.overhang(before) };
            *self = self.at(self.end() + hang);
        }
        self.format = Some(format);
        self.start + self.run
    }

    fn end(&self) -> f64 {
        self.start + (self.run + 0.5).floor()
    }

    /// How far the text reaches if `w` more in the same format is its last.
    fn reach(&self, w: f64) -> f64 {
        let hang = self.format.map_or(0.0, |f| self.overhang(f));
        self.start + (self.run + w + 0.5).floor() + hang
    }
}

/// Breaks a paragraph into lines (spec/layout.md).
///
/// A line ends at the last break opportunity where the text before it fits. Break
/// opportunities are after a run of spaces (the spaces may stick out past the margin) and after
/// a hyphen, an em dash or a soft hyphen; at a soft hyphen the hyphen it then draws must fit
/// too. A word too long for a whole line is broken after the last character that fits. A tab
/// goes to the next tab stop right of the text; when no stop is left before the right margin,
/// the line ends before the tab. A tab that fits is no break opportunity, but a line can end
/// after it when no character more fits (L17).
fn lay_out_with(p: &Paragraph, metrics: &dyn Metrics, frame: &Frame, numbers: &Numbers) -> Vec<Line> {
    let text = p.text();
    let mut lines = Vec::new();
    let mut start = 0;
    let has_icons = metrics.shows_markers() && text.contains(special::is_marker);
    let without = WithoutIcons(metrics);
    let by = if has_icons { &without } else { metrics };
    let again =
        has_icons || Numbers::shown_by(p) || metrics.on_paper() && p.runs().iter().any(|r| r.format.italic);
    loop {
        let (end, mut edges, filled) = lay_line(p, by, frame, start, numbers, None);
        let wide = edges[edges.len() - 1].1 - edges[0].1;
        if again {
            edges = lay_line(p, metrics, frame, start, numbers, Some(end)).1;
        }
        let top = lines.last().map_or(0.0, |l: &Line| l.top + l.height);
        // The paragraph's mark has no part in the line of a picture that is wider than that (G5 wide, wideend).
        let is_over = wide > frame.right - frame.start(&p.format, start == 0);
        let has_mark = end == text.len() && !(is_over && text.ends_with(special::GRAPHIC));
        let (height, baseline) = line_height(p, metrics, start..end, has_mark);
        let slants = slants(p, metrics, &edges);
        let words = words(p, metrics, &edges);
        // In the window, not on paper, a leader also fills the rest of a line; there one more fits
        // that ends on the right margin (LD2 stops).
        let rest = (filled && !metrics.on_paper()).then_some(frame.right + 1.0);
        let leaders = leaders(p, metrics, &edges, rest);
        let edges = Edges::from(edges);
        lines.push(Line { range: start..end, edges, leaders, top, height, baseline, slants, words });
        // A tab that takes the rest of the line has an empty line after it (L17 breaks).
        if end >= text.len() && !filled {
            break;
        }
        start = end;
    }
    lines
}

/// Lays out the line from byte `start` on: its end, its edges, and whether a tab without a stop
/// took the rest of it. The line ends where the frame makes it, and numbers then have room for three
/// digits (P19); or at `to`, once that is known: then they are as wide as they are, and on paper italic
/// text keeps no room (L17).
fn lay_line(
    p: &Paragraph,
    metrics: &dyn Metrics,
    frame: &Frame,
    start: usize,
    numbers: &Numbers,
    to: Option<usize>,
) -> (usize, Vec<(usize, f64)>, bool) {
    let first = start == 0;
    let text = &p.text()[..to.unwrap_or(p.text().len())];
    let last = |end: usize| end >= p.text().len();
    // Centred and right-aligned text has no first-line indent, and its tabs are spaces (L17).
    let tabs_are_spaces = matches!(p.format.alignment, Alignment::Center | Alignment::Right);
    let x0 = frame.start(&p.format, first);
    let mut pen = Pen::new(metrics, x0);
    pen.slants = to.is_none() || !metrics.on_paper();
    let mut edges = vec![(start, x0)];
    // The stretches of text at centre, right and decimal stops. The edges in them are where
    // the text would be if it started at the tab.
    let mut stretches: Vec<Stretch> = Vec::new();
    // The end of the line if it is broken at the last opportunity seen so far.
    let mut last_break: Option<usize> = None;
    // Whether spaces, and maybe tabs after them, followed the last other character.
    let mut spaced = false;
    let mut filled = false;
    let mut end = text.len();
    let mut prev: Option<char> = None;
    // Whether the last hyphen or dash, or the hyphen a soft one draws at a line's end, stays
    // clear of the right margin: one that reaches it is no place to break (L17).
    let mut hyphen_fits = false;
    // A line is broken between what a reader sees as characters, never in one.
    for shown in clusters_from(text, start) {
        let (at, next, c) = (shown.at, shown.end, shown.head);
        if prev.is_some_and(is_hyphen) && c != ' ' && hyphen_fits {
            last_break = Some(at);
        }
        let format = format_of(p, at);
        let x = pen.change(format);
        if let Some(edge) = edges.last_mut() {
            edge.1 = x;
        }
        let mut before_tab = None;
        match c {
            // The line can end after the spaces.
            ' ' if !spaced && prev != Some(' ') => {
                let spaces = text[at..].len() - text[at..].trim_start_matches(' ').len();
                last_break = Some(at + spaces);
                spaced = prev != Some('\t');
            }
            ' ' => {}
            // Once a tab fits, the line can no longer be broken before it, but for right before
            // it if there are spaces (L17).
            '\t' if spaced => last_break = Some(at),
            '\t' => before_tab = last_break.take(),
            _ => spaced = false,
        }
        let shift = |reach: f64| stretches.last().map_or(0.0, |s| s.shift(reach));
        let w = match c {
            '\u{ad}' => {
                let reach = pen.reach(metrics.advance(format, '-'));
                hyphen_fits = reach + shift(reach) < frame.right;
                0.0
            }
            c if metrics.shows_markers() && special::is_marker(c) && !is_pushing(c) => MARKER_ADVANCE,
            '\t' if tabs_are_spaces => {
                let w = metrics.advance(format, ' ');
                // One that starts on the margin takes the word before it along. The first
                // character always stays, however narrow the frame.
                if to.is_none() && at > start && x >= frame.right {
                    end = before_tab.or(last_break).unwrap_or(at);
                    break;
                }
                if to.is_none() && at > start && x + w > frame.right {
                    end = at;
                    break;
                }
                w
            }
            '\t' => {
                let unshifted = x;
                let x = x + shift(x);
                match frame.next_stop(x, first) {
                    // The text after it is measured from there.
                    Some((stop, TabKind::Left)) => {
                        stretches.push(Stretch::fixed(edges.len()));
                        pen = pen.at(stop);
                        0.0
                    }
                    Some((stop, kind)) => {
                        let mut comma = None;
                        if kind == TabKind::Decimal {
                            // All of it, also what does not fit in this line.
                            let after = p.text()[next..].split('\t').next().unwrap_or("");
                            comma = decimal_comma(after).map(|i| next + i);
                        }
                        stretches.push(Stretch {
                            first: edges.len(),
                            from: x,
                            stop,
                            kind,
                            comma,
                            point: None,
                        });
                        pen = pen.at(x);
                        0.0
                    }
                    // It goes to the next line, unless this one has no stop at all.
                    None if at > start && to.is_none() && frame.next_stop(x0, false).is_some() => {
                        // A word that ends on the right margin goes with it.
                        end = before_tab.filter(|_| x >= frame.right).unwrap_or(at);
                        break;
                    }
                    // Icons before it took the room up to its stop.
                    None if to.is_some() && next < text.len() => metrics.advance(format, ' '),
                    // Then it takes the rest of it (L17).
                    None => {
                        edges.push((at + 1, unshifted));
                        end = at + 1;
                        filled = true;
                        break;
                    }
                }
            }
            // Header and footer markers take no room (V2c); for their icons see below.
            special::HEADER | special::FOOTER => 0.0,
            _ => match numbers.at(p, at, c).filter(|_| metrics.numbers(c)) {
                Some(number) => {
                    let digits = number.max(1).ilog10() + 1;
                    let digits = if to.is_none() { digits.max(3) } else { digits };
                    metrics.advance(format, '0') * f64::from(digits)
                }
                None => char_width(p, metrics, shown),
            },
        };
        if let Some(s) = stretches.last_mut()
            && s.comma.map_or(c == '.', |comma| comma == at)
        {
            s.point.get_or_insert(pen.end());
        }
        let reach = pen.reach(w);
        let shift = stretches.last().map_or(0.0, |s| s.shift(reach));
        if matches!(c, '-' | '\u{2014}') {
            hyphen_fits = reach + shift < frame.right;
        }
        if to.is_none() && c != ' ' && c != '\t' && !is_band(c) && reach + shift > frame.right {
            end = match last_break {
                Some(b) => b,
                // Nothing to break at: break inside the word, keeping at least one character. The marker of a header
                // or a footer is none, whether it shows or not, and no line ends for it (G5).
                None if text[start..at].contains(|c| !is_band(c)) => at,
                // The spaces after it stay on its line (G1 wide).
                None => {
                    let after = &text[next..];
                    text.len() - after.trim_start_matches(' ').len()
                }
            };
            if end > at {
                edges.push((end, x + w));
            }
            break;
        }
        pen.run += w;
        edges.push((next, pen.start + pen.run));
        prev = Some(c);
    }
    edges.retain(|&(o, _)| o <= end);
    // The line's last italic character needs its room in the frame as well (L13 places).
    let mut shown = text[start..end].trim_end_matches(' ');
    stretches.retain(|s| s.first < edges.len());
    let reach = edges.last().map_or(0.0, |e| e.1);
    let reach = reach + stretches.last().map_or(0.0, |s| s.shift(reach));
    // A tab that the next line starts with and that has room in this one: a centred or
    // right-aligned line counts it (L17 tabs3).
    let next_tab = p.text()[end..].starts_with('\t');
    let tab = if tabs_are_spaces && next_tab && reach < frame.right {
        metrics.advance(format_of(p, end), ' ')
    } else {
        0.0
    };
    // If they fit, the spaces at the line's end count when they follow a tab, end the paragraph
    // or stand before a tab (L17).
    let after_tab = shown.ends_with('\t');
    if reach <= frame.right && (after_tab || last(end) || tab > 0.0 || (next_tab && !tabs_are_spaces)) {
        shown = &text[start..end];
    }
    // Where plain text follows, that room is in the edge already.
    let next = start + shown.len();
    let hang = match shown.chars().next_back() {
        Some(_) if next < text.len() && !format_of(p, next).italic => 0.0,
        Some(c) if c != '\t' => pen.overhang(format_of(p, start + shown.len() - c.len_utf8())),
        _ => 0.0,
    };
    let end_edge = edges.iter().rposition(|e| e.0 <= start + shown.len()).unwrap_or(0);
    for (k, stretch) in stretches.iter().enumerate() {
        let to = stretches.get(k + 1).map_or(edges.len(), |next| next.first);
        // Up to the next tab, or without the spaces at the line's end.
        let last_edge =
            if to < edges.len() { text_end(p, &edges, to - 1) } else { text_end(p, &edges, end_edge) + hang };
        let shift = stretch.shift(last_edge.max(stretch.from));
        edges[stretch.first..to].iter_mut().for_each(|e| e.1 += shift);
    }
    let spare = frame.right - hang - tab - text_end(p, &edges, end_edge);
    align(text, &mut edges, end_edge, spare, p.format.alignment, last(end));
    if metrics.shows_markers() {
        let mut by = 0.0;
        for i in 1..edges.len() {
            let c = text[edges[i - 1].0..].chars().next();
            by += if c.is_some_and(is_pushing) { MARKER_ADVANCE } else { 0.0 };
            edges[i].1 += by;
        }
    }
    (end, edges, filled)
}

/// Where the text before edge `i` of a line ends for what is aligned with it, at a tab stop or a margin: the
/// width of its last run counts as whole pixels there too (FW1).
fn text_end(p: &Paragraph, edges: &[(usize, f64)], i: usize) -> f64 {
    let format = |i: usize| format_of(p, edges[i].0);
    let run = |k: usize| std::ptr::eq(format(k), format(i - 1)) && !p.text()[edges[k].0..].starts_with('\t');
    let from = (0..i).rev().take_while(|&k| run(k)).last().unwrap_or(i);
    edges[from].1 + (edges[i].1 - edges[from].1 + 0.5).floor()
}

/// The leaders in a line's tabs. `rest` is where the room of the last one ends if it takes the rest of
/// the line.
fn leaders(p: &Paragraph, metrics: &dyn Metrics, edges: &[(usize, f64)], rest: Option<f64>) -> Vec<Leader> {
    let mut out = Vec::new();
    for (i, edge) in edges.windows(2).enumerate() {
        let [(at, from), (_, to)] = *edge else { continue };
        let rest = rest.filter(|_| i + 2 == edges.len());
        let to = rest.unwrap_or(to);
        let Some(leader) = p.leader_at(at) else {
            out.extend(rest.map(|to| Leader { at, room: to - from, step: 0.0, gap: 0.0 }));
            continue;
        };
        let format = format_of(p, at);
        let step = metrics.widest(format);
        let gap = (step - metrics.advance(format, leader)) / 2.0;
        out.push(Leader { at, room: to - from, step, gap });
    }
    out
}

/// The words among a line's edges, if their characters are not drawn as wide as they are laid out.
fn words(p: &Paragraph, metrics: &dyn Metrics, edges: &[(usize, f64)]) -> Vec<Word> {
    // How much wider than it is drawn a character is laid out.
    let more = |format, c| metrics.drawn(format, c).map(|(drawn, _)| metrics.advance(format, c) - drawn);
    let mut out: Vec<Word> = Vec::new();
    // Of the word so far: its format, how many characters it has, how much wider all of them are, and
    // whether its spaces have begun.
    let (mut before, mut count, mut wider, mut spaced) = (None::<&CharFormat>, 0.0, 0.0, false);
    for edge in edges.windows(2) {
        let (at, next) = (edge[0].0, edge[1].0);
        let format = format_of(p, at);
        let mut chars = p.text()[at..next].chars();
        let Some(c) = chars.next() else { continue };
        let alone = c == '\t' || special::is_private(c);
        let same = before.is_some_and(|b| std::ptr::eq(b, format));
        if !same || alone || spaced && c != ' ' {
            let wide = metrics.drawn(format, c).map_or(1.0, |(_, wide)| wide);
            out.push(Word { at, spread: 0.0, wide });
            (count, wider, spaced) = (0.0, 0.0, false);
        }
        before = (!alone).then_some(format);
        // One that a reader sees and Unicode has as several is laid out as wide as the font has it.
        let several = chars.next().is_some();
        let (n, by) = match c {
            // A space that is as much wider as the letters are does not end the stretch.
            ' ' => match more(format, c) {
                Some(by) if !spaced && count > 0.0 && (by - wider / count).abs() < 1e-6 => (1, Some(by)),
                _ => {
                    spaced = true;
                    continue;
                }
            },
            '\t' | '\u{ad}' | special::GRAPHIC => continue,
            special::DATE | special::TIME => {
                let shown = metrics.field(c).unwrap_or_default();
                (shown.chars().count(), shown.chars().map(|c| more(format, c)).sum())
            }
            // Every digit of a number is as wide as a 0.
            c if special::is_private(c) => (1, more(format, '0')),
            _ if several => {
                let wide = out.last().map_or(1.0, |w| w.wide);
                (1, Some(metrics.cluster_advance(format, &p.text()[at..next]) * (1.0 - wide)))
            }
            c => (1, more(format, c)),
        };
        let Some(by) = by else { return Vec::new() };
        (count, wider) = (count + n as f64, wider + by);
        if let Some(word) = out.last_mut().filter(|_| count > 0.0) {
            word.spread = wider / count;
        }
    }
    if out.iter().all(|w| w.spread.abs() < 1e-6 && w.wide == 1.0) { Vec::new() } else { out }
}

/// The edges after italic characters among a line's.
fn slants(p: &Paragraph, metrics: &dyn Metrics, edges: &[(usize, f64)]) -> Vec<Slant> {
    let mut out = Vec::new();
    for (i, &(at, _)) in edges.iter().enumerate().skip(1) {
        let before = edges[i - 1].0;
        let hang = overhang(metrics, format_of(p, before));
        if hang == 0.0 || p.text()[before..].starts_with('\t') {
            continue;
        }
        let (caret, click) = match edges.get(i + 1) {
            None => (hang, 0.0),
            Some(_) if format_of(p, at).italic => ((hang / 2.0).floor(), 0.0),
            Some(_) => (0.0, hang),
        };
        out.push(Slant { at, caret, click });
    }
    out
}

/// The format of the character that starts at byte `at`.
fn format_of(p: &Paragraph, at: usize) -> &CharFormat {
    let len = p.text()[at..].chars().next().map_or(0, char::len_utf8);
    p.format_at(at + len)
}

/// How wide a character is; a picture is as wide as it is (G1).
fn char_width(p: &Paragraph, metrics: &dyn Metrics, shown: Cluster) -> f64 {
    match shown.head {
        special::GRAPHIC => p.graphic_at(shown.at).map_or(0.0, |g| g.width()),
        _ if shown.is_several() => metrics.cluster_advance(format_of(p, shown.at), shown.text()),
        c => metrics.advance(format_of(p, shown.at), c),
    }
}

/// The text after a tab, up to the next tab or the line's end (spec/layout.md, L7, L17). A right
/// stop ends it there and a centre stop centres it there, rounding the start down; a decimal
/// stop puts the first full stop there, or a decimal comma before it (L18), or acts as a right
/// stop when there is none. The text moves left as it grows, no further than the tab, so only
/// the text in the line counts.
struct Stretch {
    /// The first edge in it: the tab's right edge.
    first: usize,
    /// Where the tab is.
    from: f64,
    stop: f64,
    kind: TabKind,
    /// The byte of the decimal comma that takes the full stop's place at a decimal stop.
    comma: Option<usize>,
    /// Where the full stop or the comma would be if the text started at the tab.
    point: Option<f64>,
}

impl Stretch {
    /// At a left stop, where the pen starts at the stop.
    fn fixed(first: usize) -> Stretch {
        Stretch { first, from: 0.0, stop: 0.0, kind: TabKind::Left, comma: None, point: None }
    }

    /// How far right the text goes when it would reach `reach` from the tab.
    fn shift(&self, reach: f64) -> f64 {
        let width = reach - self.from;
        let start = match self.kind {
            TabKind::Left => return 0.0,
            TabKind::Right => self.stop - width,
            TabKind::Center => (self.stop - width / 2.0).floor(),
            TabKind::Decimal => self.stop - self.point.map_or(width, |point| point - self.from),
        };
        (start - self.from).max(0.0)
    }
}

/// Where the text after a tab has the decimal comma that a decimal stop puts on the stop, if there is one before
/// the first full stop: "4,50", "1.234,50", "4,-". WriteNow knows the full stop alone (L18); this is a deviation
/// (spec/layout.md), and it reads nothing but the text, so that a document is the same everywhere.
fn decimal_comma(text: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    let digit = |i: usize| bytes.get(i).is_some_and(u8::is_ascii_digit);
    let mut at = 0;
    loop {
        at += text[at..].find(|c: char| c == '.' || c.is_ascii_digit())?;
        if bytes[at] == b'.' {
            return None;
        }
        // A number: digits, and the points and commas between them.
        let mut end = at;
        while digit(end) || matches!(bytes.get(end), Some(b'.' | b',')) && digit(end + 1) {
            end += 1;
        }
        // "4,-" and "4,–" are whole amounts.
        let rest = &text[end..];
        let whole = [",-", ",\u{2013}"].iter().any(|sign| rest.starts_with(sign) && !digit(end + sign.len()));
        let number = &text[at..if whole { end + 1 } else { end }];
        if let Some((before, after)) = number.split_once(',')
            && (whole && after.is_empty()
                || matches!(after.len(), 1 | 2) && after.bytes().all(|b| b.is_ascii_digit()))
            && is_whole_number(before)
        {
            // Beside a number with a decimal point, commas do something else: "items 1,2 cost 4.50".
            let point = text[end..].match_indices('.').any(|(i, _)| digit(end + i + 1));
            return (!point).then_some(at + before.len());
        }
        if number.contains('.') {
            return None;
        }
        at = end;
    }
}

/// Digits, or digits whose thousands are parted by points.
fn is_whole_number(text: &str) -> bool {
    let mut groups = text.split('.');
    let first = groups.next().unwrap_or("");
    let mut others = groups.peekable();
    first.bytes().all(|b| b.is_ascii_digit())
        && (others.peek().is_none() || (1..=3).contains(&first.len()))
        && others.all(|group| group.len() == 3 && group.bytes().all(|b| b.is_ascii_digit()))
}

/// Moves a laid-out line's edges for its paragraph's alignment (spec/layout.md). The text that counts ends
/// at edge `end_edge`, `spare` pixels before the right margin. Centred text is shifted by half the spare
/// room, rounded down, right-aligned text by all of it. A justified line but the paragraph's last spreads
/// the spare room over the spaces after its last tab, each the same whole number of pixels, the pixels left
/// over one each to the last spaces.
fn align(
    text: &str,
    edges: &mut [(usize, f64)],
    end_edge: usize,
    spare: f64,
    alignment: Alignment,
    last: bool,
) {
    match alignment {
        Alignment::Left => {}
        Alignment::Center | Alignment::Right => {
            let shift = if alignment == Alignment::Right { spare } else { (spare / 2.0).floor() };
            for e in edges.iter_mut() {
                e.1 += shift;
            }
        }
        Alignment::Justify if !last => {
            let is = |i: usize, c: &str| text[edges[i].0..edges[i + 1].0] == *c;
            let from = (0..end_edge).rfind(|&i| is(i, "\t")).map_or(0, |tab| tab + 1);
            let gaps: Vec<usize> = (from..end_edge).filter(|&i| is(i, " ")).collect();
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
/// text or a mark (G2 two) it is as tall as the picture. The marker of a header or footer has no part in it, however
/// large its letters would be (G5 bigmark, bigbox).
fn line_height(p: &Paragraph, metrics: &dyn Metrics, range: Range<usize>, has_mark: bool) -> (f64, f64) {
    let (mut ascent, mut descent) = (0.0f64, 0.0f64);
    let mut measure = |f: &CharFormat| {
        let (a, d) = metrics.vertical(f);
        let shift = f64::from(f.vertical.shift());
        ascent = ascent.max(a + shift);
        descent = descent.max(d - shift);
    };
    // An empty paragraph's line is as high as its mark, whatever is chosen for typing there
    // (E6 sizeleave: 18 points chosen, and the line stayed 16 pixels high).
    let mark = p.mark.as_ref().unwrap_or_else(|| p.format_at(range.end));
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
                None if p.text()[run_range].chars().all(|c| is_band(c) || metrics.hides(c)) => {}
                None => {
                    measure(&run.format);
                    first.get_or_insert(&run.format);
                }
            }
        }
        at += run.len;
    }
    // A marker by itself is as high as its letters would be.
    let is_alone = || first.is_none() && pictures.is_empty() && p.text()[range.clone()].contains(is_band);
    if has_mark || is_alone() {
        let format = if range.end == p.text().len() { mark } else { p.format_at(range.start) };
        measure(format);
        first.get_or_insert(format);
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

/// Whether the icon that Show Markers gives `c` pushes all behind it on, also what stands at a tab stop, in the middle or
/// at the right. Others stand for text, and the line is laid out with them (G5 icontab, fulljust to iconhyphen).
fn is_pushing(c: char) -> bool {
    is_band(c) || c == '\u{ad}'
}

/// Whether it is the marker of a header or a footer.
fn is_band(c: char) -> bool {
    matches!(c, special::HEADER | special::FOOTER)
}

/// The characters besides spaces that a line may break after.
fn is_hyphen(c: char) -> bool {
    matches!(c, '-' | '\u{2014}' | '\u{ad}')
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
/// size and rounded. Styles the font has no bitmap or outline for are drawn from the nearest one
/// it has (a part of the styles) and make it wider or narrower: by whole pixels for some
/// families, by a part of the size for others, as the family record's flags say (L11, L14).
///
/// With Fractional Widths, a size with a bitmap font takes the family record's width tables,
/// if the family has them and its flags allow it, and otherwise the bitmap's whole widths;
/// other sizes take the TrueType font's advance widths unrounded (L11, L12, L14).
#[derive(Default)]
pub struct ScreenMetrics {
    families: HashMap<String, i32>,
    /// The family that all others are measured as; otherwise nothing is known of them, and they have no size.
    others: Option<i32>,
    /// (family, size, style) to the first character code and the widths from there.
    bitmaps: HashMap<(i32, u16, u8), (u32, Vec<i32>)>,
    /// (family, size, style) to the bitmap font's ascent and descent.
    bitmap_vertical: HashMap<(i32, u16, u8), (i32, i32)>,
    /// (family, size, style) to what the font says its widest character is; at size 0 in the
    /// outline font's units.
    widest: HashMap<(i32, u16, u8), i32>,
    /// (family, style) to the units per em and the advance of each code from 0.
    outlines: HashMap<(i32, u8), (f64, Vec<i32>)>,
    /// (family, style) to the units per em, ascender and descender (negative).
    outline_vertical: HashMap<(i32, u8), (f64, i32, i32)>,
    /// (family, style, size) to the width of each code from 0.
    hdmx: HashMap<(i32, u8, u16), Vec<i32>>,
    /// A family record's flags, and how much wider each style makes its characters at a size of
    /// one point, in 4096ths of a point: plain, bold, italic, underline, outline, shadow,
    /// condense, extend.
    flags: HashMap<i32, i32>,
    extras: HashMap<i32, Vec<i32>>,
    /// (family, style) to the first code and the widths from there, in 4096ths of a point at a
    /// size of one point.
    family_widths: HashMap<(i32, u8), (u32, Vec<i32>)>,
}

/// A family record's flags: its styles' extra widths are whole pixels; they come from the record
/// also without Fractional Widths; its width tables are not used.
const WHOLE_EXTRAS: i32 = 0x2000;
const OWN_EXTRAS: i32 = 0x1000;
const NO_TABLES: i32 = 0x4000;

impl ScreenMetrics {
    /// Every font that it does not know is as wide and as high as this one, for documents with the fonts of today.
    pub fn with_others_as(mut self, font: &str) -> ScreenMetrics {
        self.others = self.families.get(font).copied();
        self
    }

    fn family(&self, format: &CharFormat) -> Option<i32> {
        self.families.get(&*format.font).copied().or(self.others)
    }

    pub fn parse(text: &str) -> ScreenMetrics {
        let mut m = ScreenMetrics::default();
        for line in text.lines() {
            let f: Vec<&str> = line.split(' ').collect();
            let n = |i: usize| f.get(i).and_then(|v| v.parse::<i32>().ok()).unwrap_or(0);
            let list = |from: usize| f[from..].iter().map(|w| w.parse().unwrap_or(-1)).collect::<Vec<i32>>();
            match f.first() {
                Some(&"family") if f.len() > 2 => {
                    m.families.insert(f[1].replace('_', " "), n(2));
                    // A negative one may be stored as a sign bit and an amount (Palatino's).
                    let signed = |v: i32| if v < -0x4000 { -(v & 0x7fff) } else { v };
                    m.extras.insert(n(2), f[3..].iter().map(|v| signed(v.parse().unwrap_or(0))).collect());
                }
                Some(&"flags") if f.len() > 2 => {
                    m.flags.insert(n(1), n(2));
                }
                Some(&"glyphwidths") if f.len() > 4 => {
                    m.family_widths.insert((n(1), n(2) as u8), (n(3) as u32, list(4)));
                }
                Some(&"bitmap") if f.len() > 8 => {
                    let key = (n(1), n(2) as u16, n(3) as u8);
                    m.bitmaps.insert(key, (n(7) as u32, list(8)));
                    m.bitmap_vertical.insert(key, (n(4), n(5)));
                }
                Some(&"widest") if f.len() > 4 => {
                    m.widest.insert((n(1), n(2) as u16, n(3) as u8), n(4));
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

    /// The styles `wanted` is drawn from: those of the bitmap font of this size that has the
    /// most of them and no others, or of the outline font if there is no bitmap of this size.
    /// And whether it is a bitmap font.
    fn drawn(&self, family: i32, size: u16, wanted: u8) -> (u8, bool) {
        let nearest = |styles: &mut dyn Iterator<Item = u8>| {
            styles
                .filter(|s| s & !wanted == 0)
                .max_by_key(|s| (s.count_ones(), std::cmp::Reverse(*s)))
                .unwrap_or(0)
        };
        let mut bitmaps =
            self.bitmaps.keys().filter(|k| (k.0, k.1) == (family, size)).map(|k| k.2).peekable();
        if bitmaps.peek().is_some() {
            return (nearest(&mut bitmaps), true);
        }
        (nearest(&mut self.outlines.keys().filter(|k| k.0 == family).map(|k| k.1)), false)
    }

    /// The width of a code in the font of exactly this style at this size.
    fn width(&self, family: i32, size: u16, (style, bitmap): (u8, bool), code: u32, fractional: bool) -> f64 {
        if bitmap {
            return self.bitmaps.get(&(family, size, style)).map_or(0.0, |(first, w)| {
                let w = pick(w, code.checked_sub(*first));
                f64::from(w)
            });
        }
        if !fractional && let Some(widths) = self.hdmx.get(&(family, style, size)) {
            return f64::from(pick(widths, Some(code)));
        }
        let Some((upem, advances)) = self.outlines.get(&(family, style)) else { return 0.0 };
        let a = advances.get(code as usize).copied().unwrap_or(-1).max(0);
        let w = f64::from(a) * f64::from(size) / upem;
        if fractional { w } else { w.round() }
    }

    /// How much wider the styles `added` make a character than the family record says.
    fn own_extra(&self, family: i32, size: u16, added: u8) -> f64 {
        let Some(extras) = self.extras.get(&family) else { return 0.0 };
        let sum: i32 = (0..7).filter(|b| added & (1 << b) != 0).filter_map(|b| extras.get(b + 1)).sum();
        f64::from(sum) * f64::from(size) / 4096.0
    }

    /// How much wider the styles `added` make a character without Fractional Widths.
    fn added(&self, family: i32, size: u16, added: u8) -> f64 {
        let flags = self.flags.get(&family).copied().unwrap_or(WHOLE_EXTRAS);
        if flags & WHOLE_EXTRAS == 0 && flags & OWN_EXTRAS != 0 {
            (self.own_extra(family, size, added) + 0.5).floor()
        } else {
            whole_extra(added)
        }
    }

    /// Ascent and descent of the font of exactly this style at this size, like `width`.
    fn font_vertical(&self, family: i32, size: u16, (style, bitmap): (u8, bool)) -> (i32, i32) {
        if bitmap {
            return self.bitmap_vertical.get(&(family, size, style)).copied().unwrap_or_default();
        }
        let Some(&(upem, ascender, descender)) = self.outline_vertical.get(&(family, style)) else {
            return (0, 0);
        };
        // The hhea ascender and (negative) descender are scaled and rounded half up, the
        // descender before its sign is dropped: Geneva 30 (30, -7.5) has lines of 37, Times 30
        // (22.5, -7.5) of 30, Helvetica 30 (23.1, -6.9) of 30, Palatino 30 (24.7, -8.3) of 33.
        let rounded = |v: i32| (f64::from(v) * f64::from(size) / upem + 0.5).floor() as i32;
        (rounded(ascender), -rounded(descender))
    }

    /// The family's number and the character's code.
    fn family_and_code(&self, format: &CharFormat, c: char) -> Option<(i32, u32)> {
        let family = self.family(format)?;
        Some((family, crate::mac_roman::encode_char(c).map_or(u32::from(b'?'), u32::from)))
    }
}

/// The width at `i`. Missing characters draw the font's missing-glyph shape; in a bitmap font it
/// follows the last code. (For outlines, unconfirmed.)
fn pick(widths: &[i32], i: Option<u32>) -> i32 {
    let w = i.and_then(|i| widths.get(i as usize)).copied().unwrap_or(-1);
    if w < 0 { widths.last().copied().unwrap_or(0).max(0) } else { w }
}

/// How many pixels wider the styles `added` make a character, whatever its size.
fn whole_extra(added: u8) -> f64 {
    [(style::BOLD, 1), (style::OUTLINE, 1), (style::SHADOW, 2), (style::CONDENSE, -1), (style::EXTEND, 1)]
        .iter()
        .filter(|(bit, _)| added & bit != 0)
        .map(|&(_, e)| f64::from(e))
        .sum()
}

/// How many pixels further text reaches above and below its baseline when it is drawn outlined, with a shadow or both.
pub fn beyond(outline: bool, shadow: bool) -> (f64, f64) {
    let [of_outline, of_shadow] = [outline, shadow].map(|on| f64::from(u8::from(on)));
    (of_outline.max(of_shadow), of_outline + 2.0 * of_shadow)
}

impl Metrics for ScreenMetrics {
    /// Outline and shadow drawn from the plain font reach further: outline one pixel up and down, shadow one up and
    /// two down, and both one up and three down (L19).
    fn vertical(&self, format: &CharFormat) -> (f64, f64) {
        let Some(family) = self.family(format) else { return (0.0, 0.0) };
        let wanted = width_styles(format);
        let drawn = self.drawn(family, format.size, wanted);
        let added = wanted & !drawn.0;
        let (ascent, descent) = self.font_vertical(family, format.size, drawn);
        let (above, below) = beyond(added & style::OUTLINE != 0, added & style::SHADOW != 0);
        (f64::from(ascent) + above, f64::from(descent) + below)
    }

    /// What the bitmap font says its widest character is, or the outline font, rounded up; the
    /// styles add to it what they add to a character (LD2).
    fn widest(&self, format: &CharFormat) -> f64 {
        let Some(family) = self.family(format) else { return 0.0 };
        let wanted = width_styles(format);
        let (style, bitmap) = self.drawn(family, format.size, wanted);
        let of = |size: u16| self.widest.get(&(family, size, style)).copied().map_or(0.0, f64::from);
        let font = if bitmap {
            of(format.size)
        } else {
            let upem = self.outlines.get(&(family, style)).map_or(1.0, |o| o.0);
            (of(0) * f64::from(format.size) / upem).ceil()
        };
        font + self.added(family, format.size, wanted & !style)
    }

    fn advance(&self, format: &CharFormat, c: char) -> f64 {
        let Some((family, code)) = self.family_and_code(format, c) else { return 0.0 };
        let wanted = width_styles(format);
        let drawn = self.drawn(family, format.size, wanted);
        self.width(family, format.size, drawn, code, false)
            + self.added(family, format.size, wanted & !drawn.0)
    }

    fn fractional_advance(&self, format: &CharFormat, c: char) -> f64 {
        let Some((family, code)) = self.family_and_code(format, c) else { return 0.0 };
        let wanted = width_styles(format);
        let flags = self.flags.get(&family).copied().unwrap_or(WHOLE_EXTRAS);
        let drawn = self.drawn(family, format.size, wanted);
        let tables = |s: u8| self.family_widths.get(&(family, s));
        let own = |added: u8| self.own_extra(family, format.size, added);
        let nearest = (0..=wanted)
            .rev()
            .filter(|s| s & !wanted == 0 && tables(*s).is_some())
            .max_by_key(|s| s.count_ones());
        let w = match nearest.filter(|_| drawn.1 && flags & NO_TABLES == 0) {
            Some(style) => {
                let (first, widths) = tables(style).expect("just found");
                let w = pick(widths, code.checked_sub(*first));
                f64::from(w) * f64::from(format.size) / 4096.0 + own(wanted & !style)
            }
            None => {
                let added = wanted & !drawn.0;
                let extra = if flags & WHOLE_EXTRAS == 0 { own(added) } else { whole_extra(added) };
                self.width(family, format.size, drawn, code, true) + extra
            }
        };
        // Widths count in 256ths of a pixel: with finer or coarser ones some of L11's and L12's
        // 130 formats break their lines elsewhere.
        (w * 256.0).floor() / 256.0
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

    /// Every character 5 pixels wide.
    struct Wide;
    impl Metrics for Wide {
        fn advance(&self, _: &CharFormat, _: char) -> f64 {
            5.0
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
        // Nor behind spaces that stick out (G5 hanging).
        assert_eq!(lines("abc   \u{e001}", 3), ["abc   \u{e001}"]);
        assert_eq!(lines("abc   \u{e001}x", 3), ["abc   ", "\u{e001}x"]);
    }

    /// The icons of Show Markers push the rest of a line on, also over the right margin: the lines end where they do
    /// without them (G5 fullshown, fullcut, fullnote; T23 shown).
    #[test]
    fn icons_leave_the_lines_as_they_are() {
        let laid =
            |text: &str, tabs: &[f64], alignment: Alignment, markers: bool| -> Vec<(String, Vec<f64>)> {
                // In small letters an icon is wider than the room for a note's number.
                let metrics: &dyn Metrics = if text.contains("\u{e000}\u{e000}") { &Mono } else { &Wide };
                let tabs = tabs.iter().map(|&t| (t, TabKind::Left)).collect();
                let frame = Frame { first: 0.0, left: 0.0, right: 60.0, tabs };
                let ruler = ParaFormat { alignment, ..ParaFormat::default() };
                let p = Paragraph::new(text, CharFormat::default(), ruler);
                let shown = Shown { metrics, markers, page_icons: false, date: "28 dec", time: "" };
                let lines = lay_out(&p, &shown, &frame);
                let edges = |line: &Line| line.edges.iter().map(|e| e.1).collect();
                lines.iter().map(|line| (text[line.range.clone()].to_owned(), edges(line))).collect()
            };
        let texts = |lines: &[(String, Vec<f64>)]| lines.iter().map(|l| l.0.clone()).collect::<Vec<_>>();
        for text in [
            "aaaa \u{e001}\u{e002}bbbb cc dd",
            "aaaa\u{e000} bb\u{e000} c dddd",
            "\u{e004}\u{e001} bbb cc dd",
            "aa\u{ad}bb\u{ad}cc\u{ad}dd\u{ad}ee\u{ad}ff\u{ad}gg",
            "a\u{e001}\u{e002}\u{e001}\u{e002}b\tc\td e f",
            "a \u{e000}\u{e000}\u{e000}\u{e000}b\tc\td e f",
            "a \u{e011} b c d e",
        ] {
            for alignment in [Alignment::Left, Alignment::Center, Alignment::Right, Alignment::Justify] {
                let [hidden, shown] =
                    [false, true].map(|markers| laid(text, &[30.0, 45.0], alignment, markers));
                assert_eq!(texts(&shown), texts(&hidden), "{alignment:?} {text:?}");
                for ((text, edges), (_, before)) in shown.iter().zip(&hidden) {
                    assert_eq!(edges.len(), before.len(), "{alignment:?} {text:?}");
                    assert!(edges.is_sorted() && edges[0] >= 0.0, "{alignment:?} {text:?}: {edges:?}");
                    let pushing = text.matches(is_pushing).count();
                    if pushing == text.matches(special::is_marker).count() {
                        assert_eq!(edges[0], before[0], "{alignment:?} {text:?}");
                        let by = pushing as f64 * MARKER_ADVANCE;
                        assert_eq!(
                            edges.last().unwrap() - by,
                            *before.last().unwrap(),
                            "{alignment:?} {text:?}"
                        );
                    }
                }
            }
        }
        let [hidden, shown] = [false, true]
            .map(|markers| laid("aaaa \u{e001}\u{e002}bbbb cc dd", &[], Alignment::Left, markers));
        assert_eq!((hidden[0].1.last(), shown[0].1.last()), (Some(&65.0), Some(&87.0)));
    }

    /// A picture that is wider than the column stays beside the marker of a header. Neither that nor the paragraph's
    /// mark has a part in how high its line is. A space gets a line of its own above it (G5).
    #[test]
    fn a_wide_picture_beside_markers() {
        let heights = |before: &str, size: u16, width: u16| -> Vec<f64> {
            let of = |size: u16| CharFormat { font: "Geneva".into(), size, ..CharFormat::default() };
            let picture = std::sync::Arc::new(crate::graphic::Graphic::new(width, 40, Vec::new()));
            let mut pieces = vec![(special::GRAPHIC.to_string(), of(12), Some(picture), None)];
            if !before.is_empty() {
                pieces.insert(0, (before.to_owned(), of(size), None, None));
            }
            let ruler = ParaFormat {
                line_spacing: LineSpacing::Flexible(Twips::points(16)),
                ..ParaFormat::default()
            };
            let frame = Frame { first: 0.0, left: 0.0, right: 468.0, tabs: Vec::new() };
            lay_out(&Paragraph::from_word(pieces, of(12), ruler), &Fonts, &frame)
                .iter()
                .map(|line| line.height)
                .collect()
        };
        for before in ["", "\u{e001}", "\u{e002}", "\u{e001}\u{e002}"] {
            assert_eq!(
                (heights(before, 24, 600), heights(before, 24, 100)),
                (vec![40.0], vec![44.0]),
                "{before:?}"
            );
        }
        assert_eq!(heights(" ", 12, 600), [16.0, 40.0]);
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
        // A hyphen or dash that ends on the right margin is no place to break (L17).
        assert_eq!(lines("x ab-cd", 5), ["x ", "ab-cd"]);
        assert_eq!(lines("x ab-cd", 6), ["x ab-", "cd"]);
        assert_eq!(lines("x ab\u{2014}cd", 5), ["x ", "ab\u{2014}cd"]);
        // A soft hyphen breaks only where its hyphen fits: "x ab" is 4 wide, with a hyphen 5.
        assert_eq!(lines("x ab\u{ad}cd", 4), ["x ", "ab\u{ad}cd"]);
        assert_eq!(lines("x ab\u{ad}cd", 5), ["x ", "ab\u{ad}cd"]);
        assert_eq!(lines("x ab\u{ad}cde", 6), ["x ab\u{ad}", "cde"]);
        assert_eq!(lines("abcdefghij", 4), ["abcd", "efgh", "ij"]);
    }

    #[test]
    fn tabs_go_to_the_next_stop_or_the_next_line() {
        assert_eq!(lines_with_tabs("ab\tcd\tef\tgh", 30, &[10.0, 20.0]), ["ab\tcd\tef", "\tgh"]);
        // In a line without any stop, a tab takes the rest of it (L17).
        assert_eq!(lines_with_tabs("\tab", 30, &[]), ["\t", "ab"]);
        assert_eq!(lines_with_tabs("ab\tcd", 30, &[]), ["ab\t", "cd"]);
        // A tab leaves no place to break before it, and takes a word on the margin along.
        assert_eq!(lines_with_tabs("a b\tcdef", 8, &[5.0]), ["a b\tcde", "f"]);
        assert_eq!(lines_with_tabs("ab cdef\tg", 7, &[5.0]), ["ab ", "cdef\tg"]);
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
            lay_out(&p, &Mono, &frame)[0].edges.get(1).1
        };
        assert_eq!(start_after_tab("\tabcd", 40.0, TabKind::Left), 40.0);
        assert_eq!(start_after_tab("\tabcd", 40.0, TabKind::Right), 36.0);
        assert_eq!(start_after_tab("\tabcde", 40.0, TabKind::Center), 37.0);
        assert_eq!(start_after_tab("\t12.5", 40.0, TabKind::Decimal), 38.0);
        assert_eq!(start_after_tab("\tabcd", 40.0, TabKind::Decimal), 36.0);
        // No room before the stop: the text starts at the tab.
        assert_eq!(start_after_tab("\tabcdefghijklmnopqrstuvwxyz0123456789", 20.0, TabKind::Center), 10.0);
    }

    /// What stands on a decimal stop: the first full stop, as in WriteNow, or a decimal comma before it (L18).
    #[test]
    fn decimal_commas() {
        // The line's text up to what is on the stop; all of it where nothing is, as at a right stop.
        let before = |text: &str| {
            let p = Paragraph::new(&format!("\t{text}"), CharFormat::default(), ParaFormat::default());
            let frame = Frame { first: 0.0, left: 0.0, right: 200.0, tabs: vec![(100.0, TabKind::Decimal)] };
            let start = lay_out(&p, &Mono, &frame)[0].edges.get(1).1;
            text.chars().take((100.0 - start) as usize).collect::<String>()
        };
        for (text, left) in [
            ("4,50", "4"),
            ("4,5", "4"),
            ("1234,50", "1234"),
            ("1.234,50", "1.234"),
            ("1.234.567,50", "1.234.567"),
            ("€ 4,-", "€ 4"),
            ("€ 1.234,–", "€ 1.234"),
            ("-4,50%", "-4"),
            ("2 for 4,50", "2 for 4"),
            // A full stop after it that is in no number.
            ("4,50.", "4"),
            ("4,50 p.p.", "4"),
            ("4,50 incl. btw", "4"),
            // These cannot be told from an amount.
            ("1,2", "1"),
            ("(10,20)", "(10"),
        ] {
            assert_eq!(before(text), left, "{text}");
        }
        // As WriteNow has them: at the first full stop, or as at a right stop.
        for (text, left) in [
            ("4.50", "4"),
            ("1,234.50", "1,234"),
            ("12.34.56", "12"),
            ("3.50 (see notes 1,2)", "3"),
            ("items 1,2 cost 4.50", "items 1,2 cost 4"),
            ("ca. 4,50", "ca"),
            ("1.23,45", "1"),
            ("1234.567,50", "1234"),
            ("1.500", "1"),
        ] {
            assert_eq!(before(text), left, "{text}");
        }
        for text in [
            "450",
            "1,234",
            "1,234,567",
            "1,23,456",
            "1,2,3",
            "1,2,-",
            "(3,-5)",
            "4,505",
            "4, 50",
            ",50",
            "x,-",
        ] {
            assert_eq!(before(text), text);
        }
        // Each tab has its own text, and what is in the next line counts as well.
        let places = |text: &str| {
            let p = Paragraph::new(text, CharFormat::default(), ParaFormat::default());
            let tabs = vec![(20.0, TabKind::Decimal), (40.0, TabKind::Decimal)];
            let lines = lay_out(&p, &Mono, &Frame { first: 0.0, left: 0.0, right: 42.0, tabs });
            (lines.len(), lines[0].edges.get(1).1, lines[0].edges.get(6).1)
        };
        assert_eq!(places("\t4,50\t1,2 of 3.5"), (1, 19.0, 32.0));
        assert_eq!(places("\t4,50\t1,2 and a longer text 3.5"), (2, 19.0, 24.0));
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
                .filter(|&(o, _)| o > 0 && &p.text()[o - 1..o] == "\t")
                .map(|(_, x)| x)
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
            match (&*f.font, f.size) {
                ("Geneva", 12) => (12.0, 3.0),
                ("Geneva", 9) => (10.0, 2.0),
                ("Times", 12) => (9.0, 3.0),
                other => panic!("no metrics for {other:?}"),
            }
        }
    }

    /// T21 hangrows: sixteen letters of 5 points in 58 points that the margins leave no room in. The first line
    /// goes on to the left margin, but not past the 58 points; the others have a letter each.
    #[test]
    fn margins_that_have_passed_each_other() {
        let points = Twips::points;
        for (left, first, fit, count) in [(72, 10, 9, 8), (72, 36, 4, 13), (56, 36, 4, 13), (44, 36, 1, 16)] {
            let (left_margin, first_line) = (points(left), points(first));
            let format =
                ParaFormat { left_margin, first_line, right_margin: points(72), ..ParaFormat::default() };
            let p = Paragraph::new(&"i".repeat(16), CharFormat::default(), format);
            let lines = lay_out(&p, &Wide, &Frame::new(&p.format, points(58)));
            assert_eq!((lines[0].range.end, lines.len()), (fit, count), "{left} {first}");
        }
    }

    /// L12, L13, L15, L16: italic text keeps half its ascent, 6 pixels in Geneva 12, where plain
    /// text follows and at the line's end; the insertion point and clicks go by their own places.
    #[test]
    fn italic_text_keeps_room() {
        let plain = CharFormat { font: "Geneva".into(), size: 12, ..CharFormat::default() };
        let italic = |f: &CharFormat| CharFormat { italic: true, ..f.clone() };
        let lines = |text: &str, slanted: Range<usize>, alignment, right: f64| {
            let format = ParaFormat { alignment, ..ParaFormat::default() };
            let mut p = Paragraph::new(text, plain.clone(), format);
            p.change_format(slanted, italic);
            lay_out(&p, &Fonts, &Frame { first: 0.0, left: 0.0, right, tabs: Vec::new() })
        };
        let line = &lines("aaa bbb ccc", 4..7, Alignment::Left, 100.0)[0];
        let x = |at: usize| (line.edges.get(at).1, line.caret(at).unwrap(), line.click_edge(at).1);
        assert_eq!(x(4), (4.0, 4.0, 4.0));
        assert_eq!(x(5), (5.0, 8.0, 5.0));
        assert_eq!(x(7), (13.0, 13.0, 7.0));
        assert_eq!(x(8), (14.0, 14.0, 14.0));
        // 11 characters and 6 pixels fit in 17, not in 16; the same at the line's end.
        let count =
            |slanted: Range<usize>, right: f64| lines("aaa bbb ccc", slanted, Alignment::Left, right).len();
        assert_eq!((count(4..7, 17.0), count(4..7, 16.0)), (1, 2));
        assert_eq!((count(8..11, 17.0), count(8..11, 16.0)), (1, 2));
        assert_eq!((count(0..0, 11.0), count(0..0, 10.0)), (1, 2));
        let last = &lines("aaa bbb", 4..7, Alignment::Right, 100.0)[0];
        assert_eq!((last.edges.get(0).1, last.edges.get(7).1, last.caret(7)), (87.0, 94.0, Some(100.0)));
        // L17 slants: the room counts once where the line wraps too, and on paper not at all.
        let mut p = Paragraph::new(
            "aaa bbb ccc",
            plain.clone(),
            ParaFormat { alignment: Alignment::Right, ..ParaFormat::default() },
        );
        p.change_format(4..7, italic);
        let frame = Frame { first: 0.0, left: 0.0, right: 14.0, tabs: Vec::new() };
        assert_eq!(lay_out(&p, &Fonts, &frame)[0].edges.get(0).1, 1.0);
        let paper = lay_out(&p, &OnPaper(Fonts), &frame);
        assert_eq!((paper[0].range.clone(), paper[0].edges.get(0).1), (0..8, 7.0));
    }

    /// With Fractional Widths each run counts as whole pixels (L11 to L14).
    #[test]
    fn fractional_runs_count_as_whole_pixels() {
        struct Parts;
        impl Metrics for Parts {
            fn advance(&self, _: &CharFormat, _: char) -> f64 {
                1.0
            }
            fn fractional_advance(&self, _: &CharFormat, _: char) -> f64 {
                0.75
            }
        }
        let mut p = Paragraph::new("aaaaa", CharFormat::default(), ParaFormat::default());
        let x = |p: &Paragraph, fractional: bool| {
            let frame = Frame { first: 0.0, left: 0.0, right: 100.0, tabs: Vec::new() };
            let line = lay_out(p, &Widths::new(Parts, fractional), &frame).remove(0);
            line.edges.iter().map(|e| e.1).collect::<Vec<_>>()
        };
        assert_eq!(x(&p, false), [0.0, 1.0, 2.0, 3.0, 4.0, 5.0]);
        assert_eq!(x(&p, true), [0.0, 0.75, 1.5, 2.25, 3.0, 3.75]);
        p.change_format(3..5, |f| CharFormat { bold: true, ..f.clone() });
        assert_eq!(x(&p, true), [0.0, 0.75, 1.5, 2.0, 2.75, 3.5]);
    }

    /// What is aligned stands where the whole pixels of its last run say (FW1): five characters of 0.75
    /// pixels count as four, and four as three.
    #[test]
    fn fractional_runs_are_aligned_as_whole_pixels() {
        struct Parts;
        impl Metrics for Parts {
            fn advance(&self, _: &CharFormat, _: char) -> f64 {
                0.75
            }
        }
        // Where the first letter stands.
        let start = |text: &str, alignment, kind| {
            let ruler = ParaFormat { alignment, ..ParaFormat::default() };
            let p = Paragraph::new(text, CharFormat::default(), ruler);
            let frame = Frame { first: 0.0, left: 0.0, right: 100.0, tabs: vec![(40.0, kind)] };
            lay_out(&p, &Parts, &frame)[0].edges.get(usize::from(text.starts_with('\t'))).1
        };
        assert_eq!(start("aaaaa", Alignment::Right, TabKind::Left), 96.0);
        assert_eq!(start("aaaa", Alignment::Right, TabKind::Left), 97.0);
        assert_eq!(start("aaaaa", Alignment::Center, TabKind::Left), 48.0);
        assert_eq!(start("\taaaaa", Alignment::Left, TabKind::Right), 36.0);
        assert_eq!(start("\taaaaa", Alignment::Left, TabKind::Center), 38.0);
        assert_eq!(start("\taaaaa.aa", Alignment::Left, TabKind::Decimal), 36.0);
    }

    /// L15 and L16: where the insertion point stood after each Right key through four lines with
    /// italic words, and where clicks put it, in screen pixels (the paper starts at 1, the
    /// insertion point stands a pixel left of the text).
    #[test]
    fn lab_italic_carets_l15() {
        use crate::document::Position;
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        let Ok(data) = std::fs::read(lab.join("sources/L15/lines")) else { return };
        let doc = crate::wn::read(&data).unwrap();
        let layout = crate::navigate::Layout::new(&doc.body, &metrics, doc.paper.width);
        let x = |p: usize| -> Vec<f64> {
            let len = doc.body.paragraphs[p].text().len();
            (0..=len).map(|at| layout.x_of(Position::new(p, at))).collect()
        };
        assert_eq!(x(0), [72, 80, 85, 93, 97, 108, 113, 124, 128, 136, 141, 149].map(f64::from));
        assert_eq!(x(1), [72, 80, 85, 93, 97, 108, 113, 124].map(f64::from));
        assert_eq!(x(2), [72, 85, 91, 104, 109, 125, 131, 148, 153, 166, 172, 185].map(f64::from));
        assert_eq!(x(3)[..6], [72, 85, 91, 104, 109, 125].map(f64::from));
        // Clicks: the first and last pixel seen for each place.
        for (p, y, from, to, at) in [
            (0, 8.0, 94, 95, 3),
            (0, 8.0, 96, 97, 4),
            (0, 8.0, 102, 107, 5),
            (0, 8.0, 110, 114, 6),
            (0, 8.0, 115, 119, 7),
            (0, 8.0, 124, 130, 8),
            (2, 42.0, 106, 107, 3),
            (2, 42.0, 108, 116, 4),
            (2, 42.0, 118, 125, 5),
            (2, 42.0, 126, 135, 6),
            (2, 42.0, 136, 147, 7),
            (2, 42.0, 148, 155, 8),
        ] {
            for screen in from..=to {
                assert_eq!(layout.hit(f64::from(screen - 1), y), Position::new(p, at), "{p} {screen}");
            }
        }
    }

    #[test]
    fn baselines_measured_in_l5() {
        let line = |font: &str, size: u16, spacing: LineSpacing| {
            let chars = CharFormat { font: font.into(), size, ..CharFormat::default() };
            let p = Paragraph::new("H", chars, ParaFormat { line_spacing: spacing, ..ParaFormat::default() });
            line_height(&p, &Fonts, 0..1, true)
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
        // Spaces that end the paragraph count, if they fit; so do tabs, a space wide (L17).
        assert_eq!(starts("ab ", 7, Alignment::Right), [[4.0, 5.0, 6.0, 7.0]]);
        assert_eq!(starts("ab  ", 3, Alignment::Right), [[1.0, 2.0, 3.0, 4.0, 5.0]]);
        assert_eq!(starts("a\tb", 7, Alignment::Right), [[4.0, 5.0, 6.0, 7.0]]);
        assert_eq!(starts("abc defg", 5, Alignment::Right)[0], [2.0, 3.0, 4.0, 5.0, 6.0]);
        // No room at all: a character a line.
        assert_eq!(starts("\t\ta", 0, Alignment::Center).len(), 3);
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

    /// L11 to L14: where WriteNow broke the lines of 626 paragraphs in all fonts, many sizes and
    /// all styles, with Fractional Widths and without: a text of ours it opened and saved with
    /// its line breaks.
    #[test]
    fn lab_widths_l11() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        let mut failures = Vec::new();
        let (mut documents, mut seen) = (0, 0);
        for experiment in ["L11", "L12", "L13", "L14"] {
            let Ok(dir) = std::fs::read_dir(lab.join("docs").join(experiment)) else { continue };
            for path in dir.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "txt"))
            {
                let name = path.file_stem().unwrap().to_string_lossy().into_owned();
                let source = lab.join("sources").join(experiment).join(&name);
                let doc = crate::wn::read(&std::fs::read(source).unwrap()).unwrap();
                let metrics = Widths::new(&metrics, doc.paper.fractional);
                let text = crate::mac_roman::decode(&std::fs::read(&path).unwrap()).replace('\n', "\r");
                let mut theirs = text.split('\r').map(str::trim_end);
                documents += 1;
                for (i, p) in doc.body.paragraphs.iter().enumerate() {
                    let ours: Vec<&str> = break_lines(p, &metrics, &Frame::new(&p.format, doc.paper.width))
                        .into_iter()
                        .map(|r| p.text()[r].trim_end())
                        .collect();
                    // Theirs up to the same amount of text.
                    let letters = |s: &str| s.chars().filter(|c| !c.is_whitespace()).count();
                    let (mut lines, mut left) = (Vec::new(), letters(p.text()));
                    while left > 0 {
                        let Some(line) = theirs.next() else { break };
                        left = left.saturating_sub(letters(line));
                        lines.push(line);
                    }
                    seen += 1;
                    if ours != lines {
                        let at = ours.iter().zip(&lines).position(|(a, b)| a != b).unwrap_or(0);
                        let f = p.format_at(1);
                        failures.push(format!(
                            "{experiment} {name} {i}, {} {}: line {at}: WriteNow {:?}, ours {:?}",
                            f.font,
                            f.size,
                            lines.get(at),
                            ours.get(at)
                        ));
                    }
                }
            }
        }
        assert!(documents == 0 || (documents, seen) == (22, 626), "{documents} documents, {seen} paragraphs");
        assert!(failures.is_empty(), "{} of {seen} differ:\n{}", failures.len(), failures.join("\n"));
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
        // What WriteNow recorded for these is less than it shows (G5).
        let is_short =
            |name: &str| matches!(name, "notewide" | "bigmark" | "hangboth") || name.starts_with("full");
        for experiment in
            ["F1", "F2", "F3", "L5", "L6", "L8", "L9", "L10", "G1", "G2", "G3", "G5", "H1", "H2"]
        {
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
                let name = path.file_stem().unwrap().to_string_lossy();
                if ours != f64::from(recorded) && !(experiment == "G5" && is_short(&name)) {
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
        // A backslash at a line's end carries a string on to the next line.
        let ps = ps.replace("\\\r\n", "").replace("\\\r", "").replace("\\\n", "");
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
            } else if let (Some(open), Some(close)) = (line.find('<'), line.rfind('>'))
                && let Ok(text) = (open + 1..close)
                    .step_by(2)
                    .map(|i| u8::from_str_radix(line.get(i..i + 2).unwrap_or(""), 16))
                    .collect::<Result<Vec<u8>, _>>()
                && let Some(last) = pages.last_mut().and_then(|p| p.last_mut())
            {
                // Text with characters beyond ASCII is in hexadecimal.
                last.2.push_str(&crate::mac_roman::decode(&text));
            }
        }
        pages
    }

    /// LD2 places, small: dots in Geneva 12, 3 pixels wide and 15 apart.
    #[test]
    fn a_leader_stands_in_columns() {
        let leader = |room: f64| Leader { at: 0, room, step: 15.0, gap: 6.0 };
        let places = |from: f64, to: f64| leader(to - from).places(from, 0.0);
        assert_eq!(places(107.0, 216.0), [120.0, 135.0, 150.0, 165.0, 180.0, 195.0]);
        assert_eq!(places(107.0, 225.0).last(), Some(&195.0));
        assert_eq!(places(107.0, 226.0).last(), Some(&210.0));
        assert_eq!(places(97.0, 216.0).first(), Some(&105.0));
        assert_eq!(places(102.0, 216.0).first(), Some(&120.0));
        assert!(places(72.0, 105.0).is_empty());
        assert!(Leader { step: 0.0, ..leader(100.0) }.places(0.0, 0.0).is_empty(), "a font without widths");
    }

    /// LD2: where WriteNow printed the leaders of tabs. LaserWriter 8 gets a leader as one string, a
    /// space after each character, and it counts the steps from the edge of the part of the paper
    /// that the printer can print on, 30 points in.
    #[test]
    fn lab_leaders_ld2() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        let Ok(entries) = std::fs::read_dir(lab.join("docs/LD2")) else { return };
        let mut failures = Vec::new();
        let mut seen = 0;
        for path in entries.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "ps")) {
            let name = path.file_stem().unwrap().to_string_lossy().into_owned();
            let doc = crate::wn::read(&std::fs::read(path.with_extension("wn")).unwrap()).unwrap();
            let ps = crate::mac_roman::decode(&std::fs::read(&path).unwrap());
            let mut printed: Vec<(f64, usize)> = Vec::new();
            for (x, _, text) in printed_lines(&ps).into_iter().flatten() {
                let chars: Vec<char> = text.chars().collect();
                let leader =
                    chars.len().is_multiple_of(2) && chars.chunks(2).all(|c| c[1] == ' ' && c[0] == chars[0]);
                if leader && !chars.is_empty() {
                    printed.push((x + 30.0, chars.len() / 2));
                }
            }
            let mut ours: Vec<(f64, usize, String)> = Vec::new();
            for page in crate::print::print(&doc, &metrics) {
                let mut lines: Vec<_> = page.lines.iter().collect();
                lines.sort_by(|a, b| a.top.total_cmp(&b.top));
                for line in lines {
                    for l in &line.leaders {
                        let x = line.edges.x_at(l.at).unwrap();
                        let places = l.places(x, 30.0);
                        if let Some(first) = places.first() {
                            let text = doc.body.paragraphs[line.paragraph].text();
                            ours.push((*first, places.len(), format!("{text:?} from {x}: {l:?}")));
                        }
                    }
                }
            }
            seen += ours.len();
            if ours.len() != printed.len() {
                failures.push(format!("{name}: {} leaders printed, ours {}", printed.len(), ours.len()));
            }
            for (theirs, ours) in printed.iter().zip(&ours) {
                if *theirs != (ours.0, ours.1) {
                    failures.push(format!("{name}: {theirs:?}, ours {ours:?}"));
                }
            }
        }
        eprintln!("compared {seen} printed leaders");
        assert!(failures.is_empty(), "{} of {seen}:\n{}", failures.len(), failures.join("\n"));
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
