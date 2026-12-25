//! Opening MacWrite documents (spec/macwrite.md, experiment MW2): those of the versions before MacWrite
//! II, whose format Apple's Technical Notes describe.
//!
//! What a file holds is in `file.rs`; here it becomes a document, as WriteNow makes one of it, but for
//! what WriteNow loses and its own documents can hold.

mod file;
#[cfg(test)]
mod tests;
mod write;

use std::sync::Arc;

use crate::document::{Break, Document, Numbering, Pages, Paper, Paragraph, Position, Story, special};
use crate::format::{
    Alignment, CharFormat, FontName, LineSpacing, ParaFormat, Room, Tab, TabKind, Underline, VerticalPosition,
};
use crate::graphic::Graphic;
use crate::layout::{Metrics, Shown};
use crate::mac_roman;
use crate::navigate::Layout;
use crate::rtf_read::{Band, fit_band, from_second_page};
use crate::style::{self, StyleSheet};
use crate::units::Twips;
use file::{File, Item, Ruler, Window};

pub use file::is_macwrite;
pub use write::{Refused, Written, write};

/// Where a ruler's 0 is: an inch from the paper's left edge.
const ORIGIN: Twips = Twips(1440);

/// The empty lines that WriteNow keeps the text from the paper's edge with (MW2).
const BLANK: Twips = Twips::points(16);

/// No document has more paragraphs than this: a file can say in few bytes that it has.
const MOST_PARAGRAPHS: usize = 400_000;

/// How many runs a paragraph can have to get another text of the file: joining looks at each of them.
const MOST_RUNS_JOINED: usize = 1000;

/// About how high an icon is.
const ICON: i16 = 14;

/// Reads a MacWrite document; None if it is none.
pub fn read(data: &[u8], metrics: &dyn Metrics) -> Option<Document> {
    let file = file::parts(data, &file::LETTERS)?;
    let reader = Reader::new(&file, metrics);
    let mut document = Document {
        body: story(reader.text(&file.main).0),
        paper: reader.paper,
        numbering: Numbering { first_page: file.first_page.max(0) as u16, ..Numbering::default() },
        styles: reader.styles(),
        ..Document::default()
    };
    reader.bands(&mut document);
    Some(document)
}

/// Reads one that is to be put in another document. MacWrite has no styles, so the text keeps its looks
/// there, as in WriteNow (MW3 insert): it follows no style that happens to look the same.
pub fn read_to_insert(data: &[u8], metrics: &dyn Metrics) -> Option<Document> {
    let mut document = read(data, metrics)?;
    for own in document.styles.0.iter_mut().flatten() {
        (own.chars.font, own.chars.size, own.para) = (FontName::from(""), 0, None);
    }
    Some(document)
}

/// A story of these paragraphs, of which there is at least one.
fn story(mut paragraphs: Vec<Paragraph>) -> Story {
    match paragraphs.last_mut() {
        Some(last) => last.mark = None,
        None => return Story::default(),
    }
    let mut kept = false;
    for p in &mut paragraphs {
        // Each picture is kept by itself.
        p.keep_anew = p.keep && kept && p.break_before == Break::None;
        kept = p.keep;
    }
    Story::new(paragraphs)
}

struct Reader<'a> {
    file: &'a File<'a>,
    metrics: &'a dyn Metrics,
    paper: Paper,
    /// How many of the printer's dots go in an inch, across.
    across: i32,
    /// Empty lines above the header and below the footer.
    blank: [usize; 2],
}

/// The formats that hold where the reader is in a window.
struct State {
    /// The last ruler, as the file has it and as a paragraph's.
    ruler: Ruler,
    format: ParaFormat,
    chars: CharFormat,
}

impl<'a> Reader<'a> {
    fn new(file: &'a File<'a>, metrics: &'a dyn Metrics) -> Reader<'a> {
        // The Print Manager's record: the printer's dots per inch, and in them the part of the paper that
        // it reaches and the paper around that.
        let word = |at: usize| i32::from(file::signed(file.record, at).unwrap_or(0));
        let dots = |at: usize| Some(word(at)).filter(|n| (36..=1200).contains(n)).unwrap_or(72);
        let (down, across) = (dots(4), dots(6));
        let [_, _, reached, _, top, left, bottom, right] = std::array::from_fn(|k| word(8 + 2 * k));
        let scale = crate::wn::laser_writer_scale(file.record).unwrap_or(100);
        let size = |from: i32, to: i32, dots: i32| {
            f64::from(to - from) * 72.0 / f64::from(dots) * f64::from(scale) / 100.0
        };
        let paper = Paper::of_size(size(left, right, across), size(top, bottom, down), scale);
        let lines = |room: i32| blank_lines(room.max(0) * 72 / down);
        let blank = if paper.is_some() { [lines(-top), lines(bottom - reached)] } else { [2, 2] };
        Reader { file, metrics, paper: paper.unwrap_or(Paper::LETTER), across, blank }
    }

    /// So many of the printer's dots, in points.
    fn dots(&self, n: i32) -> f64 {
        f64::from(n) * 72.0 / f64::from(self.across)
    }

    /// Where a place of a ruler is from the paper's left edge.
    fn place(&self, dots: i32) -> Twips {
        whole(ORIGIN.as_points() + self.dots(dots)).clamp(Twips(0), self.paper.width)
    }

    fn ruler(&self, r: &Ruler) -> ParaFormat {
        // Nothing stands outside the paper: a WriteNow document cannot say so.
        let width = self.paper.width;
        let mut tabs: Vec<Tab> = Vec::new();
        for &at in &r.tabs {
            let kind = if at < 0 { TabKind::Decimal } else { TabKind::Left };
            let tab = Tab { position: self.place(i32::from(at).abs()), kind };
            if tabs.iter().all(|t| t.position != tab.position) {
                tabs.push(tab);
            }
        }
        tabs.sort_by_key(|t| t.position);
        let left = self.place(r.left.into());
        // Rounded from the left margin on (MW2 margins, halves).
        let first = left + whole(self.dots(i32::from(r.first) - i32::from(r.left)));
        let right = width.as_points() - ORIGIN.as_points() - self.dots(r.right.into());
        let mut right = whole(right).clamp(Twips(0), width);
        // In a damaged file there may be no room for a text.
        let mut most = width;
        if width - left - right < Twips::points(36) {
            (most, right) = (width - Twips::points(72), Twips(0));
        }
        let height = Twips::points(12 + 6 * i32::from(r.spacing));
        ParaFormat {
            style: 0,
            left_margin: left.min(most),
            first_line: first.clamp(Twips(0), most),
            right_margin: right,
            alignment: r.alignment,
            line_spacing: match (r.spacing, r.six_lines) {
                (0..=2, true) => LineSpacing::Fixed(height),
                (0..=2, false) => LineSpacing::Flexible(height),
                // MacWrite's rulers have no others, and WriteNow takes them so (MW2 spacing).
                _ => LineSpacing::Flexible(Twips::points(1)),
            },
            tabs,
            room: Room::default(),
        }
    }

    /// The ruler and the format that hold until a window has its own.
    fn state(&self) -> State {
        // MacWrite's own: an eighth of an inch from both sides of six inches.
        let eighth = (self.across / 8) as i16;
        let ruler = Ruler {
            left: eighth,
            first: eighth,
            right: 6 * self.across as i16,
            alignment: Alignment::Left,
            spacing: 0,
            six_lines: false,
            tabs: Vec::new(),
        };
        State { format: self.ruler(&ruler), ruler, chars: CharFormat::default() }
    }

    /// The styles of a new document, but that Body Style is what the text starts with: MacWrite has none.
    fn styles(&self) -> StyleSheet {
        let mut state = self.state();
        for (_, item) in &self.file.main.items {
            match item {
                Item::Ruler(r) => state.format = self.ruler(r),
                Item::Text { runs, .. } => {
                    if let Some((_, size, _, font)) = file::runs(runs).next() {
                        state.chars = chars(size, 0, font);
                    }
                    break;
                }
                _ => {}
            }
        }
        let mut sheet = StyleSheet::default();
        for number in sheet.numbers().collect::<Vec<_>>() {
            let Some(own) = sheet.get_mut(number) else { continue };
            // What they do not set themselves is Body Style's.
            let sets = if number == style::BODY { (0, 0) } else { (own.char_sets, own.para_sets) };
            own.chars = style::masked_chars(&own.chars, &state.chars, sets.0);
            own.para = own.para.as_ref().map(|p| style::masked_para(p, &state.format, sets.1));
        }
        sheet
    }

    /// A window's paragraphs, and for those that hold a text of the file how far down it starts.
    fn text(&self, window: &Window) -> (Vec<Paragraph>, Vec<(i16, usize)>) {
        let mut state = self.state();
        let (mut paragraphs, mut tops) = (Vec::new(), Vec::new());
        let mut new_page = false;
        // Whether the last text has no carriage return, and so goes on in the next one.
        let mut open = false;
        let empty = |state: &State| {
            let line_spacing = self.spacing(&state.ruler, state.format.line_spacing, &state.chars);
            let format = ParaFormat { line_spacing, ..state.format.clone() };
            Paragraph::from_pieces([], state.chars.clone(), format)
        };
        for (top, item) in &window.items {
            if paragraphs.len() >= MOST_PARAGRAPHS {
                break;
            }
            let from = paragraphs.len();
            let goes_on = std::mem::take(&mut open);
            match item {
                Item::Ruler(r) => (state.format, state.ruler) = (self.ruler(r), r.clone()),
                Item::PageBreak => {
                    // What comes next starts the page: only one with nothing on it needs a paragraph.
                    if new_page || paragraphs.is_empty() {
                        paragraphs.push(empty(&state));
                    }
                }
                Item::Picture { rect, pict } => {
                    paragraphs.push(self.picture(*rect, pict, &state).unwrap_or_else(|| empty(&state)));
                }
                Item::Text { text, runs, alignment } => {
                    // MacWrite starts a line with each: an empty one after such a text is to be seen, and
                    // stays, though not in WriteNow (MW2 nocr).
                    let goes_on = goes_on
                        && !matches!(text[..], [] | [b'\r'])
                        && paragraphs[from - 1].runs().len() < MOST_RUNS_JOINED;
                    open = !text.is_empty() && !text.ends_with(b"\r");
                    tops.push((*top, from - usize::from(goes_on)));
                    self.lines(text, runs, *alignment, &mut state, &mut paragraphs);
                    if goes_on && paragraphs.len() > from {
                        let more = paragraphs.remove(from);
                        paragraphs[from - 1].join(more);
                    }
                }
            }
            if let (true, Some(first)) = (new_page, paragraphs.get_mut(from)) {
                first.break_before = Break::Page;
                new_page = false;
            }
            new_page |= *item == Item::PageBreak;
        }
        if new_page {
            let mut last = empty(&state);
            last.break_before = Break::Page;
            paragraphs.push(last);
        }
        (paragraphs, tops)
    }

    /// Adds the paragraphs of a text: one, unless there are carriage returns before its end.
    fn lines(
        &self,
        text: &[u8],
        runs: &[u8],
        alignment: Option<Alignment>,
        state: &mut State,
        paragraphs: &mut Vec<Paragraph>,
    ) {
        let text = text.strip_suffix(b"\r").unwrap_or(text);
        let format =
            ParaFormat { alignment: alignment.unwrap_or(state.format.alignment), ..state.format.clone() };
        let mut runs = file::runs(runs).peekable();
        let mut at = 0;
        for line in text.split(|&b| b == b'\r').take(MOST_PARAGRAPHS - paragraphs.len()) {
            let end = at + line.len();
            let mut pieces = Vec::new();
            loop {
                while let Some((_, size, style, font)) = runs.next_if(|run| run.0 <= at) {
                    state.chars = chars(size, style, font);
                }
                if at == end {
                    break;
                }
                let next = runs.peek().map_or(end, |run| run.0.min(end));
                // These two WriteNow leaves out (MW2 chars).
                let shown = text[at..next].iter().filter(|&&b| b != 0 && b != b'\n');
                let piece = shown.map(|&b| mac_roman::decode_byte(b)).collect();
                pieces.push((piece, state.chars.clone(), None));
                at = next;
            }
            let tallest = pieces.iter().map(|p| &p.1).max_by_key(|c| c.size).unwrap_or(&state.chars);
            let line_spacing = self.spacing(&state.ruler, format.line_spacing, tallest);
            let format = ParaFormat { line_spacing, ..format.clone() };
            paragraphs.push(Paragraph::from_pieces(pieces, state.chars.clone(), format));
            at += 1;
        }
    }

    /// One and a half or two lines of text whose tallest letters are `chars`: WriteNow makes them 18 and 24
    /// points in every size (MW2 spacingfonts).
    fn spacing(&self, ruler: &Ruler, given: LineSpacing, chars: &CharFormat) -> LineSpacing {
        if ruler.six_lines || !(1..=2).contains(&ruler.spacing) {
            return given;
        }
        // A WriteNow document has it in whole points.
        let points = line_height(chars, self.metrics) * f64::from(2 + ruler.spacing) / 2.0;
        LineSpacing::Flexible(Twips::points(points.round() as i32))
    }

    /// A paragraph with a picture; None if there is nothing to see.
    fn picture(&self, rect: [i16; 4], pict: &[u8], state: &State) -> Option<Paragraph> {
        let [top, left, bottom, right] = rect.map(i32::from);
        let side = |n: i32| u16::try_from(n).ok().filter(|&n| n > 0);
        let (width, height) = (side(right - left)?, side(bottom - top)?);
        if pict.is_empty() {
            return None;
        }
        // It stands where it is in the window, wherever the ruler would put it.
        let r = &state.ruler;
        let room = i32::from(r.right) - i32::from(r.left) - i32::from(width);
        let by_ruler = match r.alignment {
            Alignment::Left | Alignment::Justify => r.first.into(),
            Alignment::Center => i32::from(r.left) + room / 2,
            Alignment::Right => i32::from(r.left) + room,
        };
        let mut format = state.format.clone();
        if (left - by_ruler).abs() > 2 {
            let at = self.place(left).min(self.paper.width - Twips::points(36));
            (format.left_margin, format.first_line, format.alignment) = (at, at, Alignment::Left);
        }
        let graphic = Arc::new(Graphic::new(width, height, pict.to_vec()));
        let piece = (special::GRAPHIC.to_string(), state.chars.clone(), Some(graphic));
        let mut paragraph = Paragraph::from_pieces([piece], state.chars.clone(), format);
        paragraph.keep = true;
        Some(paragraph)
    }

    /// Gives the document its header and footer.
    fn bands(&self, document: &mut Document) {
        let mut bands = Vec::new();
        for (footer, window) in [(false, &self.file.header), (true, &self.file.footer)] {
            let stories = if footer { &mut document.footers } else { &mut document.headers };
            stories.push(first_band());
            // MacWrite keeps the text of one that was taken out, but shows and prints it nowhere, and nor
            // does WriteNow (MW2 bandshidden).
            if self.file.shown[usize::from(footer)] {
                let story = self.band(footer, window);
                stories.push(story.clone());
                bands.push(Band { footer, pages: Pages::Both, story });
            }
        }
        // They take the same room on a title page.
        let paper = document.paper;
        document.paper.header = fit_band(&mut document.headers, None, &paper, self.metrics);
        document.paper.footer = fit_band(&mut document.footers, None, &paper, self.metrics);
        if bands.is_empty() {
            return;
        }
        if self.file.title_page {
            let whole = document.clone();
            document.headers.truncate(1);
            document.footers.truncate(1);
            from_second_page(document, bands.clone(), self.metrics);
            if document.headers.len() + document.footers.len() > 2 {
                return;
            }
            // There is no second page. WriteNow has them on the first one then, as always (MW2 title).
            *document = whole;
        }
        let marker = |band: &Band| if band.footer { special::FOOTER } else { special::HEADER };
        let markers: String = bands.iter().map(marker).collect();
        let chars = document.body.paragraphs[0].format_after(0).clone();
        let chars = CharFormat { vertical: VerticalPosition::Normal, ..chars };
        document.body.insert(Position::new(0, 0), &markers, &chars);
    }

    fn band(&self, footer: bool, window: &Window) -> Story {
        let (paragraphs, tops) = self.text(window);
        let mut story = story(paragraphs);
        for p in &mut story.paragraphs {
            (p.break_before, p.keep) = (Break::None, false);
            p.keep_anew = false;
        }
        self.icons(window, &tops, &mut story);
        let blank = Paragraph::from_pieces(
            [],
            CharFormat::default(),
            ParaFormat {
                line_spacing: LineSpacing::Fixed(BLANK),
                alignment: Alignment::Center,
                ..self.state().format
            },
        );
        let blank = std::iter::repeat_n(blank, self.blank[usize::from(footer)]);
        let paragraphs = &mut story.paragraphs;
        if footer {
            paragraphs.last_mut().expect("a story has a paragraph").end_with_mark();
            paragraphs.extend(blank);
        } else {
            // An empty header is no more than these lines (MW2 bare).
            if self.blank[0] > 0 && paragraphs.iter().all(|p| p.text().is_empty()) {
                paragraphs.pop();
            }
            paragraphs.splice(0..0, blank);
        }
        self::story(std::mem::take(paragraphs))
    }

    /// Puts the page number, the date and the time where their icons are. WriteNow has them all at the end
    /// of the last paragraph (MW2 icons).
    fn icons(&self, window: &Window, tops: &[(i16, usize)], story: &mut Story) {
        let mut icons: Vec<_> = window.icons.into_iter().zip(0..).filter(|(at, _)| at[0] >= 0).collect();
        icons.sort_by_key(|([_, across], _)| *across);
        for ([down, across], field) in icons {
            // The line that has the icon's middle.
            let middle = down.saturating_add(ICON / 2);
            let (top, at) = tops.iter().rfind(|(top, _)| *top <= middle).copied().unwrap_or_default();
            let down = f64::from(middle.saturating_sub(top).max(0));
            self.put_icon(&mut story.paragraphs[at], down, across, special::field(field));
        }
    }

    /// Puts a field in a paragraph where its icon was, `down` from its top and `across` the page.
    fn put_icon(&self, p: &mut Paragraph, down: f64, across: i16, field: char) {
        let left = matches!(p.format.alignment, Alignment::Left | Alignment::Justify);
        let layout = |wide: bool| {
            let mut alone = p.clone();
            if wide {
                alone.format.right_margin = Twips::inches(-200);
            }
            let [_, date, time] = FIELDS;
            let metrics = Shown { metrics: self.metrics, markers: false, page_icons: true, date, time };
            Layout::new(&story(vec![alone]), &metrics, self.paper.width)
        };
        let folded = layout(false);
        // MacWrite had more on a line where a printer has 80 dots to the inch: what was one line there
        // counts as one.
        let one = left && down < 1.5 * folded.paragraphs[0][0].height;
        let layout = if one { layout(true) } else { folded };
        let (_, line) = layout.line_at(down);
        let mut at = layout.nearest(0, line, self.in_text(p, &layout, line, across)).offset;
        let x = ORIGIN.as_points() + self.dots(across.into());
        // In the room that a tab makes it does not go with the text after it.
        while p.text()[..at].ends_with('\t') && x + 9.0 < layout.x_of(Position::new(0, at)) {
            at -= 1;
        }
        let word = |c: char| !c.is_whitespace() && !special::is_private(c);
        if p.text()[..at].ends_with(word) {
            let rest = &p.text()[at..];
            at += rest.find(|c| !word(c)).unwrap_or(rest.len());
        }
        let before = layout.x_of(Position::new(0, at));
        let end = (self.paper.width - p.format.right_margin).as_points();
        // Near the right margin the number ends there, or it would go to the next line.
        let (stop, kind) = if x + 24.0 > end { (end, TabKind::Right) } else { (x, TabKind::Left) };
        let mut text = String::new();
        if left && x - before > 18.0 && stop > before {
            let position = Twips::points(stop.round() as i32);
            let within = |t: &&Tab| t.position.as_points() > before && t.position < position;
            text.extend(std::iter::repeat_n('\t', p.format.tabs.iter().filter(within).count() + 1));
            p.format.tabs.retain(|t| t.position != position);
            p.format.tabs.push(Tab { position, kind });
            p.format.tabs.sort_by_key(|t| t.position);
        } else if p.text()[..at].ends_with(word) && !p.text()[at..].starts_with(ROOM) {
            text.push(' ');
        }
        text.push(field);
        if p.text()[at..].starts_with(word) {
            text.push(' ');
        }
        let format = p.format_at(at).clone();
        // MacWrite prints it over the spaces that were left for it.
        let mut free = 0;
        for space in [' ', ROOM] {
            let after = p.text()[at..].trim_start_matches(space);
            let spaces = (p.text().len() - at - after.len()) / space.len_utf8();
            let kept = usize::from(space == ' ' && after.starts_with(word));
            if space == ROOM || kept == 1 {
                free +=
                    room(field, &format, self.metrics).min(spaces.saturating_sub(kept)) * space.len_utf8();
            }
        }
        p.delete(at..at + free);
        p.insert(at, &text, &format);
    }

    /// Where a place so many dots across is in a line's text. A letter is as many points wide as it had
    /// dots, also where there are 80 to the inch: only margins and tabs keep their places on the paper.
    fn in_text(&self, p: &Paragraph, layout: &Layout, line: usize, across: i16) -> f64 {
        let x_of = |at: usize| layout.x_of(Position::new(0, at));
        let line = &layout.paragraphs[0][line];
        let start = x_of(line.range.start);
        let end = line.edges.last().map_or(start, |e| e.1);
        let line_at = match p.format.alignment {
            Alignment::Left | Alignment::Justify => start,
            Alignment::Center => (start + end) / 2.0,
            Alignment::Right => end,
        };
        let dots = |x: f64| (x - ORIGIN.as_points()) * f64::from(self.across) / 72.0;
        let across = f64::from(across);
        let tabs = p.text()[line.range.clone()].match_indices('\t').map(|(at, _)| line.range.start + at + 1);
        let from = tabs.map(x_of).filter(|&x| dots(x) <= across).fold(line_at, f64::max);
        from + across - dots(from)
    }
}

/// How many empty lines a header or footer gets for the points that the printer does not reach: as many of
/// 16 points as fit best (MW2: 2 in 36 and 31, 1 in 18, none in 4).
fn blank_lines(room: i32) -> usize {
    ((room.max(0) + 8) / 16).min(20) as usize
}

/// What a header's fields are taken to show where it matters how wide they are.
const FIELDS: [&str; 3] = ["10", "Wed, Dec 30, 2026", "12:00 PM"];

/// The space that WriteThen leaves for an icon with, which stays at a line's end too.
const ROOM: char = '\u{a0}';

/// How many spaces are as wide as a field.
fn room(field: char, format: &CharFormat, metrics: &dyn Metrics) -> usize {
    let width = |s: &str| s.chars().map(|c| metrics.advance(format, c)).sum::<f64>();
    let shown = (0..).zip(FIELDS).find(|(k, _)| special::field(*k) == field).map_or("", |(_, shown)| shown);
    (width(shown) / width(" ").max(1.0)).ceil() as usize
}

/// How high a line of this text is.
fn line_height(chars: &CharFormat, metrics: &dyn Metrics) -> f64 {
    let (up, down) = metrics.vertical(chars);
    // A font that is not there has no height.
    if up + down > 0.0 { up + down } else { f64::from(chars.size) * 1.2 }
}

/// A ruler's measures are in whole points, and WriteNow makes them so: of two that are as near, the one
/// closer to 0 (MW2 halves).
fn whole(points: f64) -> Twips {
    Twips::points(((points.abs() - 0.5).ceil() * points.signum()) as i32)
}

/// The header or footer of pages that have none: a new document's, in lines as high as their text (MW2
/// bandshidden).
fn first_band() -> Story {
    let mut story = Story::header_footer();
    for p in &mut story.paragraphs {
        p.format.line_spacing = LineSpacing::Flexible(Twips::points(1));
    }
    story
}

/// The look of text with this size, style and font number.
fn chars(size: u8, style: u8, font: u16) -> CharFormat {
    let known = crate::wn2::FONTS.iter().find(|(n, _)| u16::from(*n) == font);
    let on = |bit: u8| style & bit != 0;
    CharFormat {
        font: known.map_or("Geneva", |(_, name)| name).into(),
        size: match size {
            1..=127 => u16::from(size).max(4),
            _ => 12,
        },
        bold: on(1),
        italic: on(2),
        underline: if on(4) { Underline::Single } else { Underline::None },
        outline: on(8),
        shadow: on(16),
        // By 3 points in every size (MW2 raise).
        vertical: match (on(32), on(64)) {
            (_, true) => VerticalPosition::Subscript(3),
            (true, false) => VerticalPosition::Superscript(3),
            _ => VerticalPosition::Normal,
        },
        ..CharFormat::default()
    }
}
