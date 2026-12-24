//! The clipboard and the world outside: other documents, and other programs. A session copies
//! and pastes by itself; these functions give what it copied to the shell, for the system's
//! clipboard, and take what came from there.

use std::collections::BTreeSet;
use std::sync::Arc;

use super::{Clip, Part, Session, adopt_attached, adopt_story, as_styled, fit};
use crate::cluster::compose;
use crate::document::{Attached, Break, Document, Marks, Paragraph, Position, Story, special};
use crate::format::{CharFormat, ParaFormat};
use crate::graphic::Graphic;
use crate::layout::Metrics;
use crate::style::{self, StyleSheet};
use crate::{rtf, table, wn, wn_write};

/// The first byte of `Session::clipboard`: what a WriteNow document cannot tell of a clip.
const CELLS: u8 = 1;
const WORDS: u8 = 2;

/// Where a clip's text comes from.
#[derive(Clone, Default)]
pub(super) enum Source {
    /// This document.
    #[default]
    Here,
    /// Another document, with these styles.
    Document(StyleSheet),
    /// Another program, as text alone: it takes the format and the ruler it is pasted in.
    Text,
}

impl Clip {
    /// Whether pasting it may give the document new styles.
    pub(super) fn brings_styles(&self) -> bool {
        matches!(self.source, Source::Document(_))
    }

    /// The document it was copied from, with these styles, gives way to another.
    pub(super) fn leave(&mut self, styles: &StyleSheet) {
        if let Source::Here = self.source {
            self.story.name_styles(self.own, style::BODY);
            (self.own, self.source) = (style::BODY, Source::Document(styles.clone()));
        }
    }
}

/// Everything in a document's main text as a clip.
fn clip_of(doc: Document, flags: u8) -> Clip {
    let attached = doc.attached(Marks::default(), doc.body.marks());
    Clip {
        story: doc.body,
        attached,
        cells: flags & CELLS != 0,
        words: flags & WORDS != 0,
        own: style::BODY,
        source: Source::Document(doc.styles),
    }
}

impl<M: Metrics> Session<M> {
    /// What was copied or cut, as a document with this one's styles.
    fn clip_document(&self, clip: &Clip) -> Document {
        let Attached { headers, footers, notes } = clip.attached.clone();
        // The first header and footer are the ones that apply before any marker.
        let first = (Story::header_footer(), Default::default());
        let (headers, header_pages) = std::iter::once(first.clone()).chain(headers).unzip();
        let (footers, footer_pages) = std::iter::once(first).chain(footers).unzip();
        let styles = match &clip.source {
            Source::Document(styles) => styles.clone(),
            _ => self.rest.styles.clone(),
        };
        let mut body = clip.story.clone();
        body.name_styles(clip.own, style::BODY);
        Document {
            body,
            headers,
            footers,
            footnotes: notes,
            header_pages,
            footer_pages,
            styles,
            ..Document::default()
        }
    }

    /// The clipboard for `set_clipboard` of another document; None if there is nothing on it.
    pub fn clipboard(&self) -> Option<Vec<u8>> {
        let clip = self.clipboard.as_ref()?;
        let mut bytes = vec![u8::from(clip.cells) * CELLS + u8::from(clip.words) * WORDS];
        bytes.extend(wn_write::write(&self.clip_document(clip), &self.metrics));
        Some(bytes)
    }

    /// The clipboard as a document, for Edit ▸ Show Clipboard.
    pub fn clipboard_document(&self) -> Option<Document> {
        self.clipboard.as_ref().map(|clip| self.clip_document(clip))
    }

    /// The clipboard as RTF, with the PNG files that `png` has of its pictures.
    pub fn clipboard_rtf(&self, png: rtf::Pngs) -> Option<String> {
        self.clipboard.as_ref().map(|clip| rtf::to_rtf_with(&self.clip_document(clip), &self.metrics, png))
    }

    /// The clipboard as the text of an RTFD package, with the names that `file` has for its pictures' files.
    pub fn clipboard_rtfd(&self, file: &dyn Fn(&Graphic) -> Option<String>) -> Option<String> {
        self.clipboard.as_ref().map(|clip| rtf::to_rtfd(&self.clip_document(clip), &self.metrics, file))
    }

    /// The picture that is all there is on the clipboard.
    pub fn clipboard_picture(&self) -> Option<&Arc<Graphic>> {
        match &self.clipboard.as_ref()?.story.paragraphs[..] {
            [only] if only.table_before.is_none() && only.text().chars().eq([special::GRAPHIC]) => {
                only.graphic_at(0)
            }
            _ => None,
        }
    }

    /// The clipboard as text, a line for each paragraph; a table's cells each have their own.
    pub fn clipboard_text(&self) -> Option<String> {
        let clip = self.clipboard.as_ref()?;
        let mut story = clip.story.clone();
        story.flatten_tables(clip.cells);
        let lines: Vec<String> = story
            .paragraphs
            .iter()
            .map(|p| p.text().chars().filter(|&c| !special::is_marker(c) && !private(c)).collect())
            .collect();
        Some(lines.join("\n"))
    }

    /// Puts on the clipboard what `clipboard` of another document gave. Whether it could.
    pub fn set_clipboard(&mut self, bytes: &[u8]) -> bool {
        let Some((&flags, bytes)) = bytes.split_first() else { return false };
        let Ok(doc) = wn::read(bytes) else { return false };
        self.clipboard = Some(clip_of(doc, flags));
        true
    }

    /// Puts another program's text with its formats on the clipboard, as `rtf_read::read_clipping` gave it.
    /// `ended` says that its last paragraph was copied whole: what follows where it is pasted starts a new
    /// one. RTF does not tell, for some programs always end the paragraph; the same text without formats
    /// does.
    pub fn set_clipboard_document(&mut self, mut doc: Document, ended: bool) {
        if ended && let Some(last) = doc.body.paragraphs.last_mut() {
            last.end_with_mark();
            let (chars, format) = (last.format_at(last.text().len()).clone(), last.format.clone());
            doc.body.paragraphs.push(Paragraph::new("", chars, format));
        }
        self.clipboard = Some(clip_of(doc, 0));
    }

    /// Puts another program's text on the clipboard, with any kind of line ends.
    pub fn set_clipboard_text(&mut self, text: &str) {
        let text = text.replace("\r\n", "\n");
        let paragraphs = text
            .split(['\n', '\r', '\u{2028}', '\u{2029}'])
            .map(|line| {
                let line: String =
                    line.chars().filter(|&c| c == '\t' || !(c.is_control() || private(c))).collect();
                Paragraph::new(&compose(&line), CharFormat::default(), ParaFormat::default())
            })
            .collect();
        self.clipboard = Some(Clip {
            story: Story { paragraphs },
            attached: Attached::default(),
            cells: false,
            words: false,
            own: style::BODY,
            source: Source::Text,
        });
    }

    /// Puts a clip in the chosen cells, which stay chosen: its first line or row in their first row, what
    /// is between its tabs in cells next to each other, and what is left over in the last of them, each
    /// piece a paragraph (PA1 tabs-22 to cells-3).
    pub(super) fn paste_in_cells(&mut self, mut clip: Clip) {
        let Part::Cell(home, p, _) = self.target else { return };
        let (in_text, only_text) = (self.target.in_main_text(), clip.own != style::TABLE);
        let (states, chosen) = {
            let story = self.now(home);
            let Some(table) = story.paragraphs[p].table_before.as_deref() else { return };
            let mut chosen = table::rows(table);
            chosen.iter_mut().for_each(|row| row.retain(|&i| table.cells[i].is_chosen()));
            chosen.retain(|row| !row.is_empty());
            (table.cells.iter().map(|c| c.format.state).collect::<Vec<_>>(), chosen)
        };
        self.clear_cells();
        self.go_to_first_chosen();
        let (format, ruler) = {
            let first = &self.story.paragraphs[0];
            (first.format_at(0).clone(), first.format.clone())
        };
        self.own_clip(&mut clip, &format, &ruler);
        clip.story.name_styles(clip.own, self.own_style());

        // The paragraphs and what their markers bring in, for each cell.
        let mut cells: Vec<(Vec<Paragraph>, Attached)> = states.iter().map(|_| Default::default()).collect();
        for (r, row) in grid(clip.story).into_iter().enumerate() {
            let to = &chosen[r.min(chosen.len() - 1)];
            for (c, paragraphs) in row.into_iter().enumerate() {
                let marks = paragraphs.iter().map(|p| p.marks_to(p.text().len())).sum();
                let cell = &mut cells[to[c.min(to.len() - 1)]];
                cell.0.extend(paragraphs);
                cell.1.append(clip.attached.take(marks));
            }
        }
        let own = self.own_style();
        let sheet = self.rest.styles.clone();
        let mut brought = Vec::new();
        self.edit_table(|t, m| {
            for (i, (mut paragraphs, attached)) in cells.into_iter().enumerate() {
                t.cells[i].format.state = states[i];
                let Some(last) = paragraphs.len().checked_sub(1) else { continue };
                let mut ruler = t.cells[i].story.paragraphs[0].format.clone();
                // As in one cell (T21 pastemany; from cells assumed).
                if only_text {
                    ruler = as_styled(&ruler, &sheet, own, table::ruler_width(&t.cells[i]));
                }
                paragraphs[..last].iter_mut().for_each(Paragraph::end_with_mark);
                for p in &mut paragraphs {
                    fit(p, &ruler, &sheet, own);
                    (p.break_before, p.keep, p.keep_anew) = (Break::None, false, false);
                }
                t.cells[i].story = Story { paragraphs };
                brought.push((i, attached));
            }
            table::refit(t, m, &[]);
        });
        // Markers go into the main text only (paste refuses others).
        for (i, attached) in brought.into_iter().filter(|_| in_text) {
            let at = self.main_now().marks_before(p, Some(i));
            self.rest.attach(at, attached);
        }
        // What needs less room now does not make the rows lower (PA1 tabs-joined).
        self.note_needs();
        let last = self.story.paragraphs.len() - 1;
        self.caret(Position::new(last, self.story.paragraphs[last].text().len()));
    }

    /// A clip as this document's own: its styles are this document's of the same name or new
    /// ones, as for Insert Document/Graphic…, and text alone gets `format` and
    /// `ruler`.
    pub(super) fn own_clip(&mut self, clip: &mut Clip, format: &CharFormat, ruler: &ParaFormat) {
        match std::mem::take(&mut clip.source) {
            Source::Here => {}
            Source::Document(from) => {
                let used = used_styles(clip, &from);
                let mut taken = from.clone();
                for (n, style) in taken.0.iter_mut().enumerate() {
                    // The first place in the sheet is style 1's.
                    if !used.contains(&(n as u8 + 1)) {
                        *style = None;
                    }
                }
                let numbers = self.adopt_styles(&taken);
                let number = |n: u8| numbers[usize::from(n)];
                let sheet = &self.rest.styles;
                adopt_attached(&mut clip.attached, &from, sheet, &number);
                adopt_story(&mut clip.story, (&from, style::BODY), (sheet, style::BODY), &number);
                // Their text may be larger in the styles here.
                let paragraphs = clip.story.paragraphs.iter_mut();
                for t in paragraphs.filter_map(|p| p.table_before.as_deref_mut()) {
                    table::refit(t, &self.metrics, &[]);
                }
            }
            Source::Text => {
                clip.own = self.own_style();
                for p in &mut clip.story.paragraphs {
                    *p = Paragraph::new(p.text(), format.clone(), ruler.clone());
                }
            }
        }
    }
}

/// The rows of a clip and what is in the columns of each: those of a table that stands alone, or a row for
/// each paragraph, with as many pieces between tabs as the paragraph with most of them has. As with Text to
/// Table an empty last paragraph is none.
fn grid(mut story: Story) -> Vec<Vec<Vec<Paragraph>>> {
    if let Some(t) = story.lone_table() {
        let texts = |row: Vec<usize>| row.into_iter().map(|i| t.cells[i].story.paragraphs.clone()).collect();
        return table::rows(t).into_iter().map(texts).collect();
    }
    story.flatten_tables(false);
    let mut lines = story.paragraphs;
    if lines.len() > 1 && lines.last().is_some_and(|p| p.text().is_empty()) {
        lines.pop();
    }
    let mut rows: Vec<Vec<Paragraph>> = lines.into_iter().map(Paragraph::split_at_tabs).collect();
    let columns = rows.iter().map(Vec::len).max().unwrap_or(1);
    for row in &mut rows {
        let last = &row[row.len() - 1];
        let chars = last.format_at(last.text().len()).clone();
        row.resize(columns, Paragraph::new("", chars, last.format.clone()));
    }
    rows.into_iter().map(|row| row.into_iter().map(|p| vec![p]).collect()).collect()
}

/// A character of the ones WriteThen keeps markers, fields and pictures as.
pub(super) fn private(c: char) -> bool {
    ('\u{e000}'..='\u{e0ff}').contains(&c)
}

/// The styles a clip's text has, those they are based on and those that follow them included.
fn used_styles(clip: &Clip, styles: &StyleSheet) -> BTreeSet<u8> {
    fn collect(story: &Story, used: &mut BTreeSet<u8>) {
        for p in &story.paragraphs {
            used.insert(p.format.style);
            used.extend(p.runs().iter().map(|r| r.format.style));
            if let Some(table) = p.table_before.as_deref() {
                used.insert(table.ruler.style);
                table.cells.iter().for_each(|c| collect(&c.story, used));
            }
        }
    }
    let mut used = BTreeSet::new();
    collect(&clip.story, &mut used);
    let own = &clip.attached;
    own.headers.iter().chain(&own.footers).map(|(s, _)| s).chain(&own.notes).for_each(|s| {
        collect(s, &mut used);
    });
    // Text that names no style has its story's.
    used.extend(1..=style::TABLE);
    loop {
        let more: BTreeSet<u8> =
            used.iter().filter_map(|&n| styles.get(n)).flat_map(|s| [s.based_on, s.next]).collect();
        let before = used.len();
        used.extend(more);
        if used.len() == before {
            return used;
        }
    }
}
