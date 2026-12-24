//! Saving as MacWrite, as versions 4.5 to 5.0 have it (spec/macwrite.md, experiment MW1).
//!
//! What MacWrite has no place for is left out, but not the words of the main text: a table's rows are lines
//! with tabs, and footnotes come after the paragraph that names them, where WriteNow puts them too. It has
//! one header and one footer, so of several the first is written.

use super::file::{ENTRY, GLOBALS, PARAGRAPHS, RECORD, WINDOW, status};
use super::{ICON, ORIGIN, ROOM, blank_lines, line_height, room};
use crate::cluster::Once;
use crate::document::{Break, Document, Paragraph, Position, Story, Table, special};
use crate::format::{Alignment, CharFormat, LineSpacing, ParaFormat, Tab, TabKind, Underline};
use crate::graphic::Graphic;
use crate::layout::Metrics;
use crate::mac_roman;
use crate::navigate::Layout;
use crate::units::Twips;
use crate::words::Language;

/// How long a text may be: its length and that of its formats are words.
const MOST_TEXT: usize = 30_000;

/// How many paragraphs a window can have: the length of their list is a word.
const MOST_PARTS: usize = u16::MAX as usize / ENTRY;

/// A ruler's tab stops.
const MOST_TABS: usize = 10;

/// A paragraph of the file.
struct Part {
    /// 0 for a ruler, negative for a picture.
    height: i16,
    page: u8,
    top: i16,
    status: u8,
    content: Vec<u8>,
    /// The heights of its lines, each perhaps with a number of times.
    lines: Vec<u8>,
}

/// A window's paragraphs, and how far down and across its icons are.
#[derive(Default)]
struct Window {
    parts: Vec<Part>,
    icons: [Option<[i16; 2]>; 3],
    /// The words of the last ruler, and its alignment.
    ruler: Vec<u8>,
    alignment: Alignment,
    page: u8,
    /// How far down the page the next part is.
    top: f64,
    /// Whether it is the main text.
    main: bool,
    /// How many question marks stand for something else.
    unknown: usize,
}

struct Writer<'a> {
    doc: &'a Document,
    metrics: &'a dyn Metrics,
}

/// A MacWrite file, and what a reader would miss in it that the format has no place for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Written {
    pub bytes: Vec<u8>,
    /// How many question marks stand for a character that Mac OS Roman lacks.
    pub unknown: usize,
    /// Whether some pages have another header, and another footer, than the one that all have in the file.
    pub others: [bool; 2],
    /// Whether there is room between paragraphs, which MacWrite does not have.
    pub room: bool,
}

impl Written {
    /// What the user is told once the copy is saved, if there is anything to tell.
    pub fn said(&self, language: Language) -> Option<String> {
        let marks = match self.unknown {
            0 => None,
            1 => {
                Some("1 character that MacWrite does not have became a question mark in the copy.".to_owned())
            }
            n => {
                Some(format!("{n} characters that MacWrite does not have became question marks in the copy."))
            }
        };
        let bands = match self.others {
            [false, false] => None,
            [true, false] => Some("MacWrite has one header for all pages, so the copy has only the first."),
            [false, true] => Some("MacWrite has one footer for all pages, so the copy has only the first."),
            [true, true] => Some(
                "MacWrite has one header and one footer for all pages, so the copy has only the first ones.",
            ),
        };
        let room = "MacWrite has no space between paragraphs, so the copy has none.";
        let lacks = bands.into_iter().chain(self.room.then_some(room)).map(str::to_owned);
        let mut said: Vec<String> = marks.into_iter().chain(lacks).collect();
        if said.is_empty() {
            return None;
        }
        said.push("The document itself has not changed.".to_owned());
        Some(said.iter().map(|text| language.say(text, "")).collect::<Vec<_>>().join(" "))
    }
}

/// Why a document cannot be a MacWrite file, in words for the user.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// It has more paragraphs than the file's list of them can.
    Paragraphs,
    /// A paragraph or a picture is too large.
    Paragraph,
    /// The file would be too long.
    Length,
}

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(match self {
            Refused::Paragraphs => {
                "This document is too long for MacWrite, which has room for 4,095 paragraphs, pictures and changes of the ruler."
            }
            Refused::Paragraph => crate::wn2::TOO_LARGE,
            Refused::Length => "This document is too long for MacWrite.",
        })
    }
}

/// Writes `doc` as MacWrite, if the format's numbers have room for it.
pub fn write(doc: &Document, metrics: &dyn Metrics) -> Result<Written, Refused> {
    let writer = Writer { doc, metrics };
    let main = writer.main();
    let Bands { stories: bands, title, others } = writer.bands();
    let shown = bands.each_ref().map(Option::is_some);
    let [header, footer] = [false, true].map(|footer| writer.band(footer, bands[usize::from(footer)]));
    let unknown = [&main, &header, &footer].iter().map(|window| window.unknown).sum();
    if [&main, &header, &footer].iter().any(|window| window.parts.len() > MOST_PARTS) {
        return Err(Refused::Paragraphs);
    }

    let word = |n: usize| u16::try_from(n).map(u16::to_be_bytes);
    let mut out = vec![0; PARAGRAPHS];
    out[..2].copy_from_slice(&6u16.to_be_bytes());
    for (at, window) in [(2, &main), (4, &header), (6, &footer)] {
        out[at..at + 2].copy_from_slice(&(window.parts.len() as u16).to_be_bytes());
    }
    for (at, on) in [(8, title), (11, shown[1]), (12, shown[0])] {
        out[at] = if on { 0xff } else { 0 };
    }
    out[16..18].copy_from_slice(&doc.numbering.first_page.to_be_bytes());
    let record = crate::wn_write::print_record(&doc.paper);
    out[GLOBALS..GLOBALS + RECORD].copy_from_slice(&record[8..8 + RECORD]);
    // The paper's own size, which the driver's rectangle can be a point off (F5 a4).
    let [top, left, ..] = doc.paper.reach;
    for (at, from, size) in [(20, top, doc.paper.height), (22, left, doc.paper.full_width())] {
        let edge = (size.as_points().round() as i16).saturating_sub(from);
        out[GLOBALS + at..GLOBALS + at + 2].copy_from_slice(&edge.to_be_bytes());
    }
    for (number, window) in [footer, header, main].into_iter().enumerate() {
        let (mut entries, mut heights) = (Vec::new(), Vec::new());
        for part in window.parts {
            let at = u32::try_from(out.len()).ok().filter(|at| at >> 24 == 0);
            let at = at.ok_or(Refused::Length)?.to_be_bytes();
            entries.extend([part.height, part.top].map(i16::to_be_bytes).concat());
            entries.extend([part.page, 0, 0, 0, part.status, at[1], at[2], at[3]]);
            entries.extend(word(part.content.len()).or(Err(Refused::Paragraph))?);
            entries.extend([0, 0]);
            heights.extend(word(part.lines.len()).or(Err(Refused::Paragraph))?);
            heights.extend(&part.lines);
            heights.resize(heights.len().next_multiple_of(2), 0);
            out.extend(&part.content);
            out.resize(out.len().next_multiple_of(2), 0);
        }
        debug_assert!(entries.len().is_multiple_of(ENTRY));
        // An insertion point at the start, and a window that shows it.
        let mut variables = vec![0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0];
        for array in [entries, heights] {
            variables.extend(u32::try_from(out.len()).or(Err(Refused::Length))?.to_be_bytes());
            variables.extend(word(array.len()).or(Err(Refused::Length))?);
            out.extend(array);
        }
        for (icon, across) in window.icons.into_iter().zip([30, 236, 442]) {
            variables.extend(icon.unwrap_or([-ICON, across]).map(i16::to_be_bytes).concat());
        }
        // The place of the icons counts rulers' heights, and typing starts in Geneva 12.
        variables.extend([0, 0, 0, 0, 0xff, 0xff, 12, 0, 0, 3]);
        let at = GLOBALS + RECORD + number * WINDOW;
        out[at..at + WINDOW].copy_from_slice(&variables);
    }
    // The places that are free: none before the file's end, which every document names.
    let at = u32::try_from(out.len()).or(Err(Refused::Length))?;
    out[18..26].copy_from_slice(&[&at.to_be_bytes()[..], &[0, 8, 0, 8]].concat());
    out.extend([at + 8, 0].map(u32::to_be_bytes).concat());
    let room = doc.stories().any(Story::has_rooms);
    Ok(Written { bytes: out, unknown, others, room })
}

/// The header and the footer that the pages have in the file.
struct Bands<'a> {
    stories: [Option<&'a Story>; 2],
    /// Whether the first page is without.
    title: bool,
    /// Whether some pages of the document have another header, and another footer.
    others: [bool; 2],
}

impl Writer<'_> {
    fn main(&self) -> Window {
        let mut window = Window { page: 1, main: true, ..Window::default() };
        let mut notes = self.doc.footnotes.iter().zip(usize::from(self.doc.numbering.first_note)..);
        for p in &self.doc.body.paragraphs {
            if p.break_before == Break::Page {
                window.page_break(self);
            }
            self.with_table(p, &mut window, &mut notes);
        }
        window.end();
        window
    }

    /// Writes a paragraph after the rows of the table that stands before it.
    fn with_table(
        &self,
        p: &Paragraph,
        window: &mut Window,
        notes: &mut dyn Iterator<Item = (&Story, usize)>,
    ) {
        for row in p.table_before.iter().flat_map(|table| self.rows(table)) {
            self.paragraph(&row, window, notes);
        }
        self.paragraph(p, window, notes);
    }

    /// Writes a paragraph, and then the footnotes that it names.
    fn paragraph(
        &self,
        p: &Paragraph,
        window: &mut Window,
        notes: &mut dyn Iterator<Item = (&Story, usize)>,
    ) {
        let mut named = Vec::new();
        let mut pieces: Vec<(String, CharFormat)> = Vec::new();
        let (mut at, mut empty) = (0, true);
        for run in p.runs() {
            pieces.push((String::new(), run.format.clone()));
            for c in p.text()[at..at + run.len].chars() {
                let text = &mut pieces.last_mut().expect("just put there").0;
                match c {
                    special::GRAPHIC => {
                        let Some(graphic) = &run.graphic else { continue };
                        if pieces.iter().any(|piece| !piece.0.is_empty()) {
                            self.text(std::mem::take(&mut pieces), p, window);
                            pieces.push((String::new(), run.format.clone()));
                        }
                        self.picture(graphic, p, window);
                        empty = false;
                    }
                    special::FOOTNOTE => {
                        let Some((story, number)) = notes.next() else { continue };
                        if self.doc.numbering.auto_notes {
                            text.push_str(&number.to_string());
                        }
                        named.push((story, number));
                    }
                    special::SOFT_HYPHEN => {}
                    c if window.main && special::is_private(c) => {}
                    c => text.push(c),
                }
            }
            at += run.len;
        }
        if empty || pieces.iter().any(|piece| !piece.0.is_empty()) {
            self.text(pieces, p, window);
        }
        for (story, number) in named {
            let number = if self.doc.numbering.auto_notes { number.to_string() } else { String::new() };
            for p in &story.paragraphs {
                let mut p = p.clone();
                while let Some(at) = p.text().find(special::FOOTNOTE_NUMBER) {
                    let format = p.format_at(at).clone();
                    p.delete(at..at + special::FOOTNOTE_NUMBER.len_utf8());
                    p.insert(at, &number, &format);
                }
                self.with_table(&p, window, &mut std::iter::empty());
            }
        }
    }

    /// Writes a text, with the paragraph's ruler before it unless it is the one that holds.
    fn text(&self, pieces: Vec<(String, CharFormat)>, p: &Paragraph, window: &mut Window) {
        let after = pieces.last().map_or_else(|| p.format_after(0).clone(), |piece| piece.1.clone());
        let end = p.mark.clone().unwrap_or(after);
        // The fields of a header become spaces, where the icons are.
        let (mut fields, mut at) = (Vec::new(), 0);
        let mut plain = Vec::new();
        for (piece, format) in pieces {
            let mut text = String::new();
            for c in piece.chars() {
                match special::is_private(c) {
                    true => {
                        fields.push((c, at + text.len()));
                        text.extend(std::iter::repeat_n(ROOM, room(c, &format, self.metrics)));
                    }
                    false => text.push(c),
                }
            }
            at += text.len();
            plain.push((text, format, None));
        }
        let plain = plain.into_iter().filter(|piece| !piece.0.is_empty());
        let text = Paragraph::from_pieces(plain, end.clone(), p.format.clone());
        window.ruler(self.ruler(&text), false);
        let story = Story { paragraphs: vec![text] };
        let layout = Layout::new(&story, self.metrics, self.doc.paper.width);
        let text = &story.paragraphs[0];
        window.put_icons(&fields, &layout, self.across(Twips(0)));
        let (mut letters, mut runs): (Vec<u8>, Vec<(usize, [u8; 4])>) = Default::default();
        let mut at = 0;
        let mut unknown = Once::new(text.text());
        for run in text.runs() {
            let look = look(&run.format);
            if runs.last().is_none_or(|last| last.1 != look) {
                runs.push((letters.len(), look));
            }
            for (i, c) in text.text()[at..at + run.len].char_indices() {
                match mac_roman::code_in(&run.format.font, c) {
                    Some(code) => letters.push(code),
                    None if unknown.is_new(at + i) => {
                        letters.push(b'?');
                        window.unknown += 1;
                    }
                    None => {}
                }
            }
            at += run.len;
        }
        let end = look(&end);
        if runs.last().is_none_or(|last| last.1 != end) {
            runs.push((letters.len(), end));
        }
        letters.push(b'\r');

        let mut lines: Vec<(u8, u8)> = Vec::new();
        for line in layout.paragraphs[0].iter() {
            let height = line.height.round().clamp(1.0, 127.0) as u8;
            match lines.last_mut() {
                Some((last, times)) if *last == height && *times < 127 => *times += 1,
                _ => lines.push((height, 1)),
            }
        }
        let height: f64 = lines.iter().map(|&(height, times)| f64::from(height) * f64::from(times)).sum();
        let lines =
            lines.iter().flat_map(|&(height, times)| [Some(height), (times > 1).then_some(0x80 | times)]);
        let mut lines: Vec<u8> = lines.flatten().collect();
        let own = match p.format.alignment == window.alignment {
            true => 0,
            false => status::OWN | code(p.format.alignment),
        };
        // One text of the file is not as long as a paragraph can be here.
        let mut from = 0;
        while from < letters.len() {
            let mut to = letters.len().min(from + MOST_TEXT);
            if to < letters.len() {
                to = letters[from..to].iter().rposition(|&c| c == b' ').map_or(to, |space| from + space + 1);
            }
            let first = runs.iter().rposition(|run| run.0 <= from).unwrap_or(0);
            let here = runs[first..].iter().take_while(|run| run.0 < to.max(from + 1));
            let formats: Vec<u8> = here
                .flat_map(|(at, look)| [&((at.max(&from) - from) as u16).to_be_bytes()[..], look].concat())
                .collect();
            let mut content = ((to - from) as u16).to_be_bytes().to_vec();
            content.extend(&letters[from..to]);
            content.resize(content.len().next_multiple_of(2), 0);
            content.extend((formats.len() as u16).to_be_bytes());
            content.extend(formats);
            let lines = std::mem::replace(&mut lines, vec![12]);
            window.part(if from == 0 { height } else { 12.0 }, own, content, lines);
            from = to;
        }
    }

    /// A place across a page's text, in points from where a ruler's 0 is. MacWrite has no binding margin:
    /// the text lies as much further to the right.
    fn across(&self, at: Twips) -> f64 {
        (self.doc.paper.binding[0] + at - ORIGIN).as_points()
    }

    /// The words of a paragraph's ruler, and its alignment, which a text can have itself.
    fn ruler(&self, p: &Paragraph) -> (Vec<u8>, Alignment) {
        let f = &p.format;
        let points = |t: Twips| self.across(t).round().clamp(-72.0, 32_000.0) as i16;
        let right = points(self.doc.paper.width - f.right_margin);
        let (spacing, six_lines) = spacing(p, self.metrics);
        // A tab at the ruler's start or before it cannot be said: a place below 0 is a decimal tab's.
        let stop = |t: &Tab| match (points(t.position), t.kind) {
            (..=0, _) => None,
            // Text that ends at a decimal tab where it has no point: numbers do as at a right one.
            (at, TabKind::Decimal | TabKind::Right) => Some(-at),
            (at, _) => Some(at),
        };
        let mut tabs: Vec<i16> = f.tabs.iter().filter_map(stop).take(MOST_TABS).collect();
        let count = tabs.len() as u8;
        tabs.resize(MOST_TABS, 0);
        let mut words = [points(f.left_margin), right].map(i16::to_be_bytes).concat();
        words.extend([code(f.alignment), count, if six_lines { 0x80 } else { 0 }, spacing]);
        words.extend(points(f.first_line).to_be_bytes());
        words.extend(tabs.into_iter().flat_map(i16::to_be_bytes));
        words.extend([0; 4]);
        (words, f.alignment)
    }

    /// Writes a picture where it stands on its line.
    fn picture(&self, graphic: &Graphic, p: &Paragraph, window: &mut Window) {
        window.ruler(self.ruler(p), true);
        let [top, left, bottom, right] = graphic.picture();
        let (width, height) = ((right - left).clamp(1.0, 32_000.0), (bottom - top).clamp(1.0, 32_000.0));
        let at = match p.format.alignment {
            Alignment::Left | Alignment::Justify => p.format.first_line.as_points(),
            _ => self.starts(&p.format, width),
        };
        let left = (at + self.across(Twips(0))).round();
        let rect = [0.0, left, height, left + width].map(|n: f64| n.round() as i16);
        let mut content = rect.map(i16::to_be_bytes).concat();
        content.extend(graphic.pict());
        window.part(-height, 0, content, Vec::new());
    }

    /// A table's rows as lines, their cells after tabs where the columns are. They are aligned left, as tabs
    /// are only spaces in others, from where the table begins.
    fn rows(&self, table: &Table) -> Vec<Paragraph> {
        let left = Twips::points(self.starts(&table.ruler, f64::from(table.rect.right)).round() as i32);
        let mut cells: Vec<_> = table.cells.iter().collect();
        cells.sort_by_key(|cell| (cell.rect.top, cell.rect.left));
        let mut rows: Vec<Paragraph> = Vec::new();
        let mut top = None;
        for cell in cells {
            let start = left + Twips::points(cell.rect.left.into());
            if top != Some(cell.rect.top) {
                top = Some(cell.rect.top);
                let (alignment, tabs) = (Alignment::Left, Vec::new());
                let format = ParaFormat {
                    tabs,
                    alignment,
                    left_margin: left,
                    first_line: left,
                    ..table.ruler.clone()
                };
                rows.push(Paragraph::new("", CharFormat::default(), format));
            } else if let Some(row) = rows.last_mut() {
                let format = cell.story.paragraphs[0].format_after(0).clone();
                let end = row.text().len();
                row.insert(end, "\t", &format);
                row.format.tabs.push(Tab { position: start, kind: TabKind::Left });
            }
            for (k, p) in cell.story.paragraphs.iter().enumerate() {
                let row = rows.last_mut().expect("just put there");
                let mut p = p.clone();
                p.mark = None;
                if k > 0 {
                    let end = row.text().len();
                    row.insert(end, " ", p.format_after(0));
                }
                let format = row.format.clone();
                row.join(p);
                row.format = format;
            }
        }
        rows
    }

    /// Where something `width` points wide starts with a ruler that is not a line of text.
    fn starts(&self, f: &ParaFormat, width: f64) -> f64 {
        let (from, to) = (f.left_margin.as_points(), (self.doc.paper.width - f.right_margin).as_points());
        match f.alignment {
            Alignment::Left | Alignment::Justify => from,
            Alignment::Center => (from + to - width) / 2.0,
            Alignment::Right => to - width,
        }
    }

    /// MacWrite has one header and one footer for all pages: the first ones with words.
    fn bands(&self) -> Bands<'_> {
        let doc = self.doc;
        let marks = doc.body.marks();
        let whole = |story: &&Story| {
            let words = |p: &Paragraph| !p.text().trim().is_empty();
            let mut cells = story.paragraphs.iter().flat_map(|p| &p.table_before).flat_map(|t| &t.cells);
            story.paragraphs.iter().any(words) || cells.any(|cell| cell.story.paragraphs.iter().any(words))
        };
        let lists = [(&doc.headers, marks.headers), (&doc.footers, marks.footers)];
        let stories = lists.map(|(stories, marks)| stories.iter().take(1 + marks).find(whole));
        if marks.headers + marks.footers == 0 || stories == [None; 2] {
            return Bands { stories, title: false, others: [false; 2] };
        }
        let own = |&[header, footer]: &[usize; 2]| {
            [doc.headers.get(header), doc.footers.get(footer)].map(|story| story.filter(whole))
        };
        let pages: Vec<_> = crate::print::bands(doc, self.metrics).iter().map(own).collect();
        let title = pages.len() > 1 && pages[0] == [None; 2];
        let others = [0, 1].map(|k| pages[usize::from(title)..].iter().any(|page| page[k] != stories[k]));
        Bands { stories, title, others }
    }

    /// A header or footer; for one that is not there, an empty one that is not shown.
    fn band(&self, footer: bool, story: Option<&Story>) -> Window {
        let mut paragraphs =
            story.map_or_else(|| Story::default().paragraphs, |story| story.paragraphs.clone());
        // MacWrite's starts where the printer does, WriteNow's with empty lines before that, which it adds
        // when it opens one (MW2 bands).
        let [top, _, bottom, _] = self.doc.paper.reach.map(i32::from);
        let height = self.doc.paper.height.as_points() as i32;
        let blank = |p: &Paragraph| p.text().is_empty() && p.table_before.is_none();
        for _ in 0..blank_lines(if footer { height - bottom } else { top }) {
            let at = if footer { paragraphs.len() - 1 } else { 0 };
            if paragraphs.len() > 1 && blank(&paragraphs[at]) {
                paragraphs.remove(at);
            }
        }
        let mut window = Window { page: 1, ..Window::default() };
        for p in &paragraphs {
            self.with_table(p, &mut window, &mut std::iter::empty());
        }
        window.end();
        window
    }
}

impl Window {
    fn part(&mut self, height: f64, status: u8, content: Vec<u8>, lines: Vec<u8>) {
        let whole = |n: f64| n.round().clamp(-32_000.0, 32_000.0) as i16;
        let top = whole(self.top);
        self.parts.push(Part { height: whole(height), page: self.page, top, status, content, lines });
        self.top += height.abs();
    }

    /// Writes a ruler if it is another than the last one.
    fn ruler(&mut self, (words, alignment): (Vec<u8>, Alignment), for_picture: bool) {
        // A text can have an alignment of its own, and a picture has a place of its own and no lines.
        let but = |words: &[u8]| match for_picture {
            true => Vec::new(),
            false => [&words[..4], &words[5..]].concat(),
        };
        if self.ruler.is_empty() || but(&self.ruler) != but(&words) {
            self.part(0.0, 0, words.clone(), Vec::new());
            (self.ruler, self.alignment) = (words, alignment);
        }
    }

    /// The last text has no carriage return.
    fn end(&mut self) {
        let Some(last) = self.parts.last_mut().filter(|part| part.height > 0) else { return };
        let count = usize::from(u16::from_be_bytes([last.content[0], last.content[1]]));
        last.content[1 + count] = 0;
        if count % 2 == 1 {
            // It was followed by a zero already.
            last.content.drain(1 + count..3 + count);
        }
        last.content[..2].copy_from_slice(&((count - 1) as u16).to_be_bytes());
    }

    fn page_break(&mut self, writer: &Writer) {
        // The first paragraph is a ruler.
        if self.parts.is_empty() {
            self.ruler(writer.ruler(&writer.doc.body.paragraphs[0]), false);
        }
        self.part(-1.0, 0, b"\0\0\0\0\0\0\0\0\0\x0dMAGICPIC".to_vec(), Vec::new());
        (self.page, self.top) = (self.page.saturating_add(1), 0.0);
    }

    /// Notes where a header's fields are in its text, whose edge lies at `left`. MacWrite has an icon for
    /// each, once.
    fn put_icons(&mut self, fields: &[(char, usize)], layout: &Layout, left: f64) {
        for (k, icon) in self.icons.iter_mut().enumerate() {
            let field = fields.iter().find(|field| field.0 == special::field(k as u8));
            let Some(&(_, at)) = field.filter(|_| icon.is_none()) else { continue };
            let at = Position::new(0, at);
            let line = &layout.paragraphs[0][layout.line_of(at)];
            let down = self.top + line.top + (line.height - f64::from(ICON)).max(0.0) / 2.0;
            *icon = Some([down, layout.x_of(at) + left].map(|n| n.round() as i16));
        }
    }
}

fn code(alignment: Alignment) -> u8 {
    match alignment {
        Alignment::Left => 0,
        Alignment::Center => 1,
        Alignment::Right => 2,
        Alignment::Justify => 3,
    }
}

/// How many half lines there are between two lines, and whether there are six lines to an inch.
fn spacing(p: &Paragraph, metrics: &dyn Metrics) -> (u8, bool) {
    let points = match p.format.line_spacing {
        LineSpacing::Fixed(n) => match n.0 / 20 {
            12 => return (0, true),
            18 => return (1, true),
            24 => return (2, true),
            _ => n.as_points(),
        },
        // One line, also of small text.
        LineSpacing::Flexible(n) if n == Twips::points(12) => return (0, false),
        LineSpacing::Flexible(n) => n.as_points(),
    };
    let line = p.runs().iter().map(|run| line_height(&run.format, metrics)).fold(1.0, f64::max);
    // A new document's 16 points are one line, also of a font that needs less.
    let halves = match points / line {
        ..1.4 => 0,
        ..1.75 => 1,
        _ => 2,
    };
    (halves, false)
}

/// The size, the style and the font's number of a look.
fn look(f: &CharFormat) -> [u8; 4] {
    let bits = [
        (f.bold, 1),
        (f.italic, 2),
        (f.underline != Underline::None, 4),
        (f.outline, 8),
        (f.shadow, 16),
        (f.vertical.shift() > 0, 32),
        (f.vertical.shift() < 0, 64),
    ];
    let style = bits.iter().filter(|(on, _)| *on).map(|(_, bit)| bit).sum();
    let font = crate::wn2::FONTS.iter().find(|(_, name)| *name == f.font).map_or(3, |font| font.0);
    [f.size.clamp(1, 127) as u8, style, 0, font]
}
