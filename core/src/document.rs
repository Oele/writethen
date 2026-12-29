//! The document: stories (the main text, headers, footers, footnotes), each a list of
//! paragraphs with their text, runs of character formatting and ruler.

use std::collections::HashSet;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::ops::{Deref, DerefMut, Range, RangeInclusive};
use std::sync::{Arc, OnceLock};

use crate::cluster;
use crate::format::{Alignment, CharFormat, LineSpacing, ParaFormat, Rgb, Room};
use crate::graphic::Graphic;
use crate::navigate::Selection;
use crate::of_word::{OfCell, OfWord, Unseen, WordFile};
use crate::paginate::PageFrame;
use crate::print::Part;
use crate::rooms;
use crate::style::{self, StyleSheet};
use crate::units::Twips;

/// A stretch of text with one character format. `len` counts bytes of the paragraph's UTF-8 text.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Run {
    pub len: usize,
    pub format: CharFormat,
    /// The picture its characters, each a `special::GRAPHIC`, stand for.
    pub graphic: Option<Arc<Graphic>>,
    /// The character that fills the room of its characters, which are tabs (LD1).
    pub leader: Option<char>,
    /// What a Word document has here and nothing shows.
    pub of_word: Option<Arc<OfWord>>,
}

impl Run {
    fn text(len: usize, format: CharFormat) -> Run {
        Run { len, format, graphic: None, leader: None, of_word: None }
    }
}

/// What makes a paragraph start a new page or column (Format ▸ Page Break and Column Break,
/// which WriteNow keeps between paragraphs).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Break {
    #[default]
    None,
    Page,
    Column,
}

/// One paragraph, of a [`Content`] that its copies share until one of them is changed: a copy of a long
/// document, as each step for Undo keeps one, takes next to nothing, and whether two paragraphs are the same is
/// known at once as long as they are copies.
#[derive(Clone)]
pub struct Paragraph(Arc<Shared>);

#[derive(Clone)]
struct Shared {
    content: Content,
    facts: OnceLock<Facts>,
}

/// What is asked of a paragraph again and again and takes reading all of it. Whoever can change the content
/// got it by [`Paragraph::deref_mut`], which forgets them.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Facts {
    hash: u64,
    marks: Marks,
    table_marks: Marks,
    /// Which of [`special`]'s characters the text has.
    special: u32,
}

impl Deref for Paragraph {
    type Target = Content;

    fn deref(&self) -> &Content {
        &self.0.content
    }
}

impl DerefMut for Paragraph {
    fn deref_mut(&mut self) -> &mut Content {
        let shared = Arc::make_mut(&mut self.0);
        shared.facts = OnceLock::new();
        &mut shared.content
    }
}

impl PartialEq for Paragraph {
    fn eq(&self, other: &Paragraph) -> bool {
        self.is_copy_of(other) || **self == **other
    }
}

impl Eq for Paragraph {}

impl Hash for Paragraph {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_u64(self.facts().hash);
    }
}

impl std::fmt::Debug for Paragraph {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        self.0.content.fmt(f)
    }
}

/// What a [`Paragraph`] consists of. The paragraph mark that ends it is not part of `text`.
///
/// The runs cover the text exactly. An empty paragraph keeps one empty run: the format that
/// typing there will get.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Content {
    /// Shared with the paragraph as it was before, when only how it looks was changed.
    text: Arc<String>,
    runs: Vec<Run>,
    /// The paragraph mark's own format: that of the Return that was typed. An empty line is as
    /// high as its mark, and keeps the mark's format when another one is chosen for typing
    /// there (E6). None for a story's last paragraph, which has no mark.
    pub mark: Option<CharFormat>,
    /// Places in the text where typing gets a format of its own, in order: a Style, Size or
    /// Font command with an insertion point leaves one behind (E6 word: bold chosen between two
    /// words, a click elsewhere and back, and what was typed was bold).
    held: Vec<(usize, CharFormat)>,
    pub format: ParaFormat,
    /// A page or column break before the paragraph (main text only).
    pub break_before: Break,
    /// Format ▸ Keep on Same Page (MK2; main text only): the kept paragraphs next to each other are one
    /// run, a block in the file, unless `keep_anew` parts them. A table and the paragraph after it are kept
    /// together without it (P20); with it the table is one run with kept paragraphs beside it.
    pub keep: bool,
    /// A run of its own starts here, though the paragraph before is kept too: two pictures below each other
    /// are each kept by themselves (P21, MK7).
    pub keep_anew: bool,
    /// What its Word file says of keeping it with the next paragraph and all of it on one page, where that is not
    /// the same: Word keeps only the first lines of the text below a heading with that.
    pub keeps_in_word: Option<[bool; 2]>,
    /// In its Word file it is the same paragraph as the one before it, and only a line break is between them.
    pub same_in_word: bool,
    /// What its Word file says of it that shows nowhere.
    pub unseen: Option<Arc<Unseen>>,
    /// A table between this paragraph and the one before it (Format ▸ Insert Table, T1; main
    /// text only).
    pub table_before: Option<Box<Table>>,
}

/// A run of paragraphs that are kept on one page (see [`Story::kept_runs`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Kept {
    pub run: usize,
}

/// A table (T1): cells, each with a story of its own and a rectangle on the table's grid.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Table {
    /// The ruler of the place where the table stands: a table is a paragraph of its own, which
    /// keeps its margins when those of the text above or below change (T7).
    pub ruler: ParaFormat,
    /// The fields the table record shares with a cell's: no state, white and without lines in every
    /// file WriteNow wrote (310 of them), and kept as read.
    pub format: CellFormat,
    /// Points from the table's top left corner: its bottom and right edges.
    pub rect: CellRect,
    pub cells: Vec<Cell>,
}

/// One cell of a table.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Cell {
    pub format: CellFormat,
    pub rect: CellRect,
    pub story: Story,
    /// What it has of its Word file.
    pub of_word: Option<Arc<OfCell>>,
}

impl Cell {
    /// Whether the cell is one of those chosen, on which the palette's tools act.
    pub fn is_chosen(&self) -> bool {
        self.format.state != 0
    }
}

/// A rectangle in points from the table's top left corner, as QuickDraw orders one. Next cells
/// overlap by a point: they share the line between them (T1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct CellRect {
    pub top: i16,
    pub left: i16,
    pub bottom: i16,
    pub right: i16,
}

/// What a cell record says besides the rectangle (T1, spec/file-format.md).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CellFormat {
    /// Whether the cell is chosen: [`crate::table::state`], or 0.
    pub state: u8,
    /// The byte after `state`: 0 in every record seen.
    pub byte2: u8,
    /// The fill: white, or black in the heading cells of formats 6 and 8.
    pub fill: Rgb,
    /// The lines along the top, right, bottom and left edges: 1 for a line, 0 for none, then a
    /// byte that was 0 in every record seen.
    pub borders: [[u8; 2]; 4],
    /// Bytes that were 0 in every record seen: six after the borders, two after the rectangle.
    pub rest: [u8; 8],
}

impl Story {
    /// The rulers of all paragraphs, a table's own before that of the paragraph after it.
    pub fn rulers_mut(&mut self) -> impl Iterator<Item = &mut ParaFormat> {
        self.paragraphs.iter_mut().flat_map(|p| {
            let p = &mut **p;
            let table = p.table_before.as_deref_mut().map(|t| &mut t.ruler);
            table.into_iter().chain([&mut p.format])
        })
    }

    /// The rulers of these paragraphs and of the tables between them, and of one before the paragraph
    /// after them if `beyond` (T18 tobravo).
    pub fn rulers_of(
        &mut self,
        paragraphs: RangeInclusive<usize>,
        beyond: bool,
    ) -> impl Iterator<Item = &mut ParaFormat> {
        let count = paragraphs.end() - paragraphs.start() + 1;
        let some = self.paragraphs.iter_mut().skip(*paragraphs.start()).take(count + usize::from(beyond));
        some.enumerate().flat_map(move |(i, p)| {
            let p = &mut **p;
            let table = p.table_before.as_deref_mut().filter(|_| i > 0).map(|t| &mut t.ruler);
            table.into_iter().chain((i < count).then_some(&mut p.format))
        })
    }

    /// The room that each of the rulers has to which a change goes with this selected.
    pub(crate) fn rooms_of(&self, selection: &Selection) -> impl Iterator<Item = Room> {
        let (first, last) = selection.paragraphs().into_inner();
        let count = last - first + 1;
        let some = self.paragraphs[first..].iter().take(count + usize::from(selection.stops_short()));
        some.enumerate().flat_map(move |(i, p)| {
            let table = p.table_before.as_deref().filter(|_| i > 0).map(|t| t.ruler.room);
            table.into_iter().chain((i < count).then_some(p.format.room))
        })
    }
}

impl Table {
    /// The table as lines of text: one for each row, with a tab between its cells; a cell of more
    /// paragraphs breaks the line at each (T9 lines).
    pub fn into_lines(self) -> Vec<Paragraph> {
        let mut lines: Vec<Paragraph> = Vec::new();
        let mut row = None;
        for cell in self.cells {
            let same_row = row == Some(cell.rect.top);
            row = Some(cell.rect.top);
            for (i, paragraph) in cell.story.paragraphs.into_iter().enumerate() {
                match lines.last_mut() {
                    Some(line) if i == 0 && same_row => {
                        let end = line.text().len();
                        let format = line.format_typed_at(end);
                        line.insert(end, "\t", &format);
                        line.join(paragraph);
                    }
                    _ => lines.push(paragraph),
                }
            }
        }
        lines
    }

    /// The markers its cells hold: footnote references (E5 cellnote) and header and footer
    /// markers (T6 header).
    pub fn marks(&self) -> Marks {
        self.cells.iter().map(|c| c.story.marks()).sum()
    }

    /// How many footnote references its cells hold.
    pub fn notes(&self) -> usize {
        self.marks().notes
    }

    /// Where its left edge is, in points from that of a column this many points wide: as a line of
    /// text as wide as the table stands in a paragraph with its ruler, from the first line's indent
    /// (T7 first), centred or against the right margin (T18 center, right).
    pub fn left(&self, column: f64) -> f64 {
        let r = &self.ruler;
        let spare = column - (r.left_margin + r.right_margin).as_points() - f64::from(self.rect.right);
        match r.alignment {
            Alignment::Left | Alignment::Justify => r.first_line.as_points(),
            Alignment::Center => r.left_margin.as_points() + (spare / 2.0).floor(),
            Alignment::Right => r.left_margin.as_points() + spare,
        }
    }

    /// The table's height in points: its rectangle's bottom.
    pub fn height(&self) -> f64 {
        f64::from(self.rect.bottom)
    }
}

impl Default for CellFormat {
    fn default() -> Self {
        CellFormat { state: 0, byte2: 0, fill: Rgb::WHITE, borders: [[1, 0]; 4], rest: [0; 8] }
    }
}

impl From<Content> for Paragraph {
    fn from(content: Content) -> Paragraph {
        Paragraph(Arc::new(Shared { content, facts: OnceLock::new() }))
    }
}

impl Paragraph {
    pub fn new(text: &str, chars: CharFormat, format: ParaFormat) -> Paragraph {
        Paragraph::from(Content {
            text: Arc::new(text.to_owned()),
            runs: vec![Run::text(text.len(), chars)],
            mark: None,
            held: Vec::new(),
            format,
            break_before: Break::None,
            keep: false,
            keep_anew: false,
            keeps_in_word: None,
            same_in_word: false,
            unseen: None,
            table_before: None,
        })
    }

    /// A paragraph of stretches of text, each in its format or a picture, and the format of its mark.
    pub fn from_pieces(
        pieces: impl IntoIterator<Item = (String, CharFormat, Option<Arc<Graphic>>)>,
        mark: CharFormat,
        format: ParaFormat,
    ) -> Paragraph {
        let pieces = pieces.into_iter();
        Paragraph::from_word(
            pieces.map(|(text, format, graphic)| (text, format, graphic, None)),
            mark,
            format,
        )
    }

    /// The same of a Word document, with what it has at each stretch besides.
    pub(crate) fn from_word(
        pieces: impl IntoIterator<Item = (String, CharFormat, Option<Arc<Graphic>>, Option<Arc<OfWord>>)>,
        mark: CharFormat,
        format: ParaFormat,
    ) -> Paragraph {
        let mut p = Paragraph::new("", mark.clone(), format);
        for (text, format, graphic, mut of_word) in pieces {
            if let Some(of_word) = of_word.as_mut().filter(|of_word| of_word.tab.is_some())
                && let Some(tab) = &mut Arc::make_mut(of_word).tab
            {
                tab.stops.clone_from(&p.format.tabs);
            }
            p.runs.push(Run { graphic, of_word, ..Run::text(text.len(), format) });
            Arc::make_mut(&mut p.text).push_str(&text);
        }
        p.normalize();
        p.mark = Some(mark);
        p
    }

    /// The markers the text holds.
    pub fn marks(&self) -> Marks {
        self.facts().marks
    }

    /// The markers in the table before it.
    pub fn table_marks(&self) -> Marks {
        self.facts().table_marks
    }

    /// Whether the text has a page number, date, time, note number or another of [`special`]'s characters in it.
    pub fn has(&self, c: char) -> bool {
        special::bit(c) & self.facts().special != 0
    }

    /// With no cell of the table before it chosen.
    fn unchosen(&self) -> Paragraph {
        let mut p = self.clone();
        // Only a paragraph that is changed is no copy any more.
        if p.table_before.as_ref().is_some_and(|table| table.cells.iter().any(Cell::is_chosen)) {
            let cells = p.table_before.iter_mut().flat_map(|table| &mut table.cells);
            cells.for_each(|cell| cell.format.state = 0);
        }
        p
    }

    /// Whether it is a copy of the other, or the other way round, and neither was changed since. Of others that
    /// are the same it may say no.
    pub fn is_copy_of(&self, other: &Paragraph) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }

    /// About how many bytes it takes, with its cells and pictures, but for what is among the `known` ones, to
    /// which it adds what it has.
    pub(crate) fn room(&self, known: &mut HashSet<*const ()>) -> usize {
        if !known.insert(Arc::as_ptr(&self.0).cast()) {
            return 0;
        }
        let mut room = size_of::<Shared>() + self.runs.len() * size_of::<Run>();
        room += if known.insert(Arc::as_ptr(&self.text).cast()) { self.text.len() } else { 0 };
        for graphic in self.runs.iter().filter_map(|run| run.graphic.as_ref()) {
            let pict = graphic.shared_pict();
            room += if known.insert(pict.as_ptr().cast()) { pict.len() } else { 0 };
        }
        for cell in self.table_before.iter().flat_map(|table| &table.cells) {
            room += size_of::<Cell>() + cell.story.paragraphs.iter().map(|p| p.room(known)).sum::<usize>();
        }
        room
    }

    /// Takes out the markers that bring in a header, a footer or a note.
    pub fn remove_markers(&mut self) {
        if self.marks() == Marks::default() {
            return;
        }
        let brings = |c: char| matches!(c, special::FOOTNOTE | special::HEADER | special::FOOTER);
        let markers: Vec<_> = self.text.char_indices().filter(|&(_, c)| brings(c)).collect();
        markers.into_iter().rev().for_each(|(at, c)| self.delete(at..at + c.len_utf8()));
    }

    /// Another paragraph now follows this one, a story's last: it gets a mark, in the format of
    /// its end, before footnote references there (US2 merge).
    pub fn end_with_mark(&mut self) {
        if self.mark.is_none() {
            let end = self.text.trim_end_matches(special::FOOTNOTE).len();
            let length = self.text.len();
            let end = if end == 0 { length } else { end };
            let content = &mut **self;
            content.mark = Some(content.held_at(length).unwrap_or(content.format_at(end)).clone());
            content.held.retain(|(h, _)| *h < length);
        }
    }

    fn facts(&self) -> &Facts {
        self.0.facts.get_or_init(|| {
            let mut hasher = DefaultHasher::new();
            self.0.content.hash(&mut hasher);
            Facts {
                hash: hasher.finish(),
                marks: self.marks_to(self.text.len()),
                table_marks: self.table_before.as_ref().map_or(Marks::default(), |t| t.marks()),
                special: self.text.chars().fold(0, |found, c| found | special::bit(c)),
            }
        })
    }

    /// Whether what is known of it is so: for [`crate::session::Session::check_kept`].
    pub(crate) fn is_as_known(&self) -> bool {
        let cells = self.table_before.iter().flat_map(|t| &t.cells);
        let anew = Paragraph::from(self.0.content.clone());
        *anew.facts() == *self.facts()
            && cells.flat_map(|cell| &cell.story.paragraphs).all(Paragraph::is_as_known)
    }

    fn into_content(self) -> Content {
        Arc::try_unwrap(self.0).map_or_else(|shared| shared.content.clone(), |shared| shared.content)
    }

    /// The pieces of the text between its tabs, each a paragraph with this one's ruler and no
    /// mark. Typing at a piece's end goes on in its tab's format (PA1 note-22).
    pub fn split_at_tabs(mut self) -> Vec<Paragraph> {
        let mut pieces = Vec::new();
        while let Some(tab) = self.text.find('\t') {
            let format = self.format_at(tab + 1).clone();
            let mut rest = self.split_off(tab);
            rest.delete(0..1);
            self.mark = None;
            if tab > 0 {
                self.hold(tab, &format);
            }
            pieces.push(std::mem::replace(&mut self, rest));
        }
        pieces.push(self);
        pieces.iter_mut().for_each(|p| p.mark = None);
        pieces
    }
}

impl Content {
    /// The markers in the cells of the table before it and in its own text, in order.
    pub fn markers(&self) -> Vec<char> {
        let cells = self.table_before.iter().flat_map(|t| &t.cells);
        let mut out: Vec<char> = cells.flat_map(|c| c.story.markers()).collect();
        out.extend(self.text.chars().filter(|&c| special::is_marker(c)));
        out
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn runs(&self) -> &[Run] {
        &self.runs
    }

    /// The markers the text up to `at` holds.
    pub fn marks_to(&self, at: usize) -> Marks {
        Marks::of(&self.text[..at])
    }

    /// How many footnote references the text up to `at` holds.
    pub fn notes_to(&self, at: usize) -> usize {
        self.marks_to(at).notes
    }

    /// The format of the character before `at`, or of the first character when `at` is 0: what
    /// typing at `at` continues with.
    pub fn format_at(&self, at: usize) -> &CharFormat {
        let mut end = 0;
        for run in &self.runs {
            end += run.len;
            if at <= end && (at > end - run.len || at == 0) {
                return &run.format;
            }
        }
        &self.runs.last().expect("a paragraph always has a run").format
    }

    /// The format of the character after `at`, or of the paragraph's mark at the end.
    pub fn format_after(&self, at: usize) -> &CharFormat {
        match self.text[at..].chars().next() {
            Some(c) => self.format_at(at + c.len_utf8()),
            None => self.mark.as_ref().unwrap_or_else(|| self.format_at(at)),
        }
    }

    pub fn insert(&mut self, at: usize, s: &str, format: &CharFormat) {
        self.insert_run(at, s, Run::text(s.len(), format.clone()));
    }

    /// Puts a picture at `at`.
    pub fn insert_graphic(&mut self, at: usize, graphic: Arc<Graphic>, format: &CharFormat) {
        let s = special::GRAPHIC.to_string();
        let run = Run { graphic: Some(graphic), ..Run::text(s.len(), format.clone()) };
        self.insert_run(at, &s, run);
    }

    /// Puts a tab at `at` whose room is filled with `leader`.
    pub fn insert_leader(&mut self, at: usize, leader: char, format: &CharFormat) {
        self.insert_run(at, "\t", Run { leader: Some(leader), ..Run::text(1, format.clone()) });
    }

    /// Puts another picture in the place of the one that starts at `at`.
    pub fn set_graphic(&mut self, at: usize, graphic: Arc<Graphic>) {
        let mut end = 0;
        for run in &mut self.runs {
            if end == at && run.graphic.is_some() {
                run.graphic = Some(graphic);
                return;
            }
            end += run.len;
        }
    }

    /// The run of the character that starts at `at`.
    fn run_at(&self, at: usize) -> Option<&Run> {
        let mut end = 0;
        self.runs.iter().find(|run| {
            end += run.len;
            at < end
        })
    }

    /// The picture that starts at `at`.
    pub fn graphic_at(&self, at: usize) -> Option<&Arc<Graphic>> {
        self.run_at(at)?.graphic.as_ref()
    }

    /// The character that fills the room of the tab that starts at `at`.
    pub fn leader_at(&self, at: usize) -> Option<char> {
        self.run_at(at)?.leader
    }

    /// Fills the room of the tabs at these bytes, in order.
    pub fn set_leaders(&mut self, tabs: &[(usize, char)]) {
        let mut tabs = tabs.iter().peekable();
        let mut runs = Vec::with_capacity(self.runs.len() + 2 * tabs.len());
        let mut start = 0;
        for run in std::mem::take(&mut self.runs) {
            let end = start + run.len;
            while let Some(&(at, leader)) = tabs.next_if(|(at, _)| *at < end) {
                if at > start {
                    runs.push(Run { len: at - start, ..run.clone() });
                }
                runs.push(Run { len: 1, leader: Some(leader), ..run.clone() });
                start = at + 1;
            }
            if end > start || run.len == 0 {
                runs.push(Run { len: end - start, ..run });
            }
            start = end;
        }
        self.runs = runs;
        self.normalize();
    }

    /// The text without its tabs that have a leader: Count… passes over them (LD1).
    pub fn counted_text(&self) -> String {
        let mut at = 0;
        let runs = self.runs.iter().map(|run| {
            at += run.len;
            if run.leader.is_some() { "" } else { &self.text[at - run.len..at] }
        });
        runs.collect()
    }

    /// The link of a Word document that all of a stretch is in.
    fn link_of(&self, range: Range<usize>) -> Option<Arc<OfWord>> {
        let mut end = 0;
        let mut within = self.runs.iter().filter(|run| {
            end += run.len;
            end > range.start && end - run.len < range.end
        });
        let first = OfWord::link_only(within.next()?.of_word.as_ref())?;
        within.all(|run| OfWord::is_same_link(run.of_word.as_ref(), Some(&first))).then_some(first)
    }

    fn set_of_word(&mut self, range: Range<usize>, of_word: Arc<OfWord>) {
        let first = self.split_runs_at(range.start);
        let last = self.split_runs_at(range.end);
        self.runs[first..last].iter_mut().for_each(|run| run.of_word = Some(Arc::clone(&of_word)));
        self.normalize();
    }

    /// Takes what the same text has of Word in another paragraph. Of some characters either may have others: those
    /// that `counts` is false of.
    pub(crate) fn take_of_word(&mut self, other: &Content, counts: impl Fn(char) -> bool) {
        if let ([run], [of]) = (&mut self.runs[..], &other.runs[..]) {
            run.format.exact = of.format.exact.clone();
        }
        if let (Some(mark), Some(of)) = (&mut self.mark, &other.mark) {
            mark.exact = of.exact.clone();
        }
        let place = |(at, c): (usize, char)| counts(c).then_some(at..at + c.len_utf8());
        let own: Vec<Range<usize>> = self.text.char_indices().filter_map(place).collect();
        let mut own = own.into_iter();
        let mut end = 0;
        let mut before: Option<(usize, &Run)> = None;
        for of in &other.runs {
            let text = &other.text[end..end + of.len];
            end += of.len;
            let same = text.chars().filter(|c| counts(*c)).map_while(|_| own.next());
            let Some(same) = same.reduce(|all, next| all.start..next.end) else { continue };
            // What does not count is in the link that goes on behind it.
            if let Some((from, run)) = before.replace((same.end, of))
                && from < same.start
                && OfWord::is_same_link(run.of_word.as_ref(), of.of_word.as_ref())
            {
                let (first, last) = (self.split_runs_at(from), self.split_runs_at(same.start));
                let link = OfWord::link_only(of.of_word.as_ref());
                self.runs[first..last].iter_mut().for_each(|run| run.of_word.clone_from(&link));
            }
            let (first, last) = (self.split_runs_at(same.start), self.split_runs_at(same.end));
            for run in &mut self.runs[first..last] {
                run.of_word.clone_from(&of.of_word);
                run.format.exact = of.format.exact.clone();
            }
        }
        self.normalize();
    }

    /// Text that corrects what is at `range` is in the same link.
    pub(crate) fn correct(&mut self, range: Range<usize>, s: &str, format: &CharFormat) {
        let link = self.link_of(range.clone());
        let at = range.start;
        self.delete(range);
        self.insert(at, s, format);
        if let Some(link) = link {
            self.set_of_word(at..at + s.len(), link);
        }
    }

    fn insert_run(&mut self, at: usize, s: &str, mut run: Run) {
        assert!(self.text.is_char_boundary(at), "insert inside a character");
        // What is put into a link is a part of it.
        if run.of_word.is_none() && at > 0 {
            let before = self.text[..at].chars().next_back().map_or(0, char::len_utf8);
            let beside = [at - before, at].map(|at| self.run_at(at).and_then(|run| run.of_word.as_ref()));
            if OfWord::is_same_link(beside[0], beside[1]) {
                run.of_word = OfWord::link_only(beside[0]);
            }
        }
        self.held.retain(|(h, _)| *h != at);
        self.held.iter_mut().filter(|(h, _)| *h > at).for_each(|(h, _)| *h += s.len());
        Arc::make_mut(&mut self.text).insert_str(at, s);
        let index = self.split_runs_at(at);
        self.runs.insert(index, run);
        self.normalize();
    }

    /// Makes typing at `at` get `format`, also after the insertion point has left.
    pub fn hold(&mut self, at: usize, format: &CharFormat) {
        self.set_empty_format(format);
        self.held.retain(|(h, _)| *h != at);
        if !self.text.is_empty() {
            let index = self.held.partition_point(|(h, _)| *h < at);
            self.held.insert(index, (at, format.clone()));
        }
        self.tidy_held();
    }

    /// The format [`Self::hold`] left for typing at `at`.
    pub fn held_at(&self, at: usize) -> Option<&CharFormat> {
        self.held.iter().find(|(h, _)| *h == at).map(|(_, f)| f)
    }

    /// The format text typed at `at` gets: one held there, or that of the character before it, footnote
    /// references left out.
    pub fn format_typed_at(&self, at: usize) -> CharFormat {
        if let Some(f) = self.held_at(at) {
            return f.clone();
        }
        let mut offset = at;
        while offset > 0 && self.text[..offset].ends_with(special::FOOTNOTE) {
            offset -= special::FOOTNOTE.len_utf8();
        }
        self.format_at(if offset > 0 { offset } else { at }).clone()
    }

    pub fn held(&self) -> &[(usize, CharFormat)] {
        &self.held
    }

    /// Typing gets the format of the text before it everywhere again.
    pub fn forget_held(&mut self) {
        self.held.clear();
    }

    /// Drops held formats that are no different from the text's before or after them, which
    /// the file could not tell from it.
    pub(crate) fn tidy_held(&mut self) {
        let held = std::mem::take(&mut self.held);
        let after = |at: usize| match self.text[at..].chars().next() {
            Some(c) => Some(self.format_at(at + c.len_utf8())),
            None => self.mark.as_ref(),
        };
        let kept = held
            .into_iter()
            .filter(|(at, f)| !self.text.is_empty() && f != self.format_at(*at) && Some(f) != after(*at))
            .filter(|(at, _)| cluster::is_edge(&self.text, *at));
        self.held = kept.collect();
    }

    /// Whether the main text has a block of its own from here on in the file, after `before`: at a break, where
    /// Keep on Same Page changes, and round a table with the paragraph after it, unless that is kept with the
    /// ones beside it (P20). Long texts have more blocks.
    pub fn starts_block(&self, before: &Paragraph) -> bool {
        let table = self.table_before.is_some() || before.table_before.is_some();
        let keep = self.keep != before.keep || self.keep && self.keep_anew;
        self.break_before != Break::None || keep || table && !self.keep
    }

    /// The format typing in an empty paragraph gets; a paragraph with text keeps its runs.
    pub fn set_empty_format(&mut self, format: &CharFormat) {
        if self.text.is_empty() {
            self.runs = vec![Run::text(0, format.clone())];
        }
    }

    pub fn delete(&mut self, range: Range<usize>) {
        assert!(self.text.is_char_boundary(range.start) && self.text.is_char_boundary(range.end));
        let keep = self.format_at(range.start).clone();
        self.held.retain(|(h, _)| *h < range.start || *h > range.end);
        self.held.iter_mut().filter(|(h, _)| *h > range.end).for_each(|(h, _)| *h -= range.len());
        Arc::make_mut(&mut self.text).replace_range(range.clone(), "");
        let first = self.split_runs_at(range.start);
        let last = self.split_runs_at(range.end);
        self.runs.drain(first..last);
        if self.text.is_empty() {
            self.runs = vec![Run::text(0, keep)];
        }
        self.normalize();
    }

    /// Changes the character format of `range` with `change`.
    pub fn change_format(&mut self, range: Range<usize>, change: impl Fn(&CharFormat) -> CharFormat) {
        let first = self.split_runs_at(range.start);
        let last = self.split_runs_at(range.end);
        for run in &mut self.runs[first..last] {
            run.format = change(&run.format);
        }
        // A place inside gets no format of its own any more (E6 wordspan: after Select All and
        // Italic, "z" typed where bold had been chosen was italic only).
        self.held.retain(|(h, _)| *h <= range.start || *h >= range.end);
        self.normalize();
    }

    /// Changes the format of the text from `from` on and of the paragraph mark, as when a
    /// selection goes on into the next paragraph; in an empty paragraph also that of what is
    /// typed there (E6 selected).
    pub fn change_format_on(&mut self, from: usize, change: impl Fn(&CharFormat) -> CharFormat) {
        if self.text.is_empty() {
            self.runs[0].format = change(&self.runs[0].format);
        } else {
            self.change_format(from..self.text.len(), &change);
        }
        // What is held at the ends of it for typing changes with it: it may name a style that goes.
        self.held.iter_mut().filter(|(h, _)| *h >= from).for_each(|(_, f)| *f = change(f));
        self.mark = self.mark.as_ref().map(change);
        self.tidy_held();
    }

    /// Splits the paragraph at `at`: the text after it becomes a new paragraph with the same
    /// ruler and no break before it, which is returned. The mark goes with it; this paragraph's
    /// new one gets the format of the text before it. An empty one is not kept on one page as
    /// this one may be (MK4 end, twice), one with text is (middle, start).
    pub fn split_off(&mut self, at: usize) -> Paragraph {
        let carry = self.format_at(at).clone();
        let after = self.held.iter().filter(|(h, _)| *h > at);
        let tail_held = after.map(|(h, f)| (h - at, f.clone())).collect();
        self.held.retain(|(h, _)| *h < at);
        let tail_text = Arc::make_mut(&mut self.text).split_off(at);
        let empty = tail_text.is_empty();
        let index = self.split_runs_at(at);
        let mut tail_runs = self.runs.split_off(index);
        if self.runs.is_empty() {
            self.runs.push(Run::text(0, carry.clone()));
        }
        if tail_runs.is_empty() {
            tail_runs.push(Run::text(0, carry));
        }
        self.normalize();
        let mut tail = Content {
            text: Arc::new(tail_text),
            runs: tail_runs,
            mark: self.mark.take(),
            held: tail_held,
            format: self.format.clone(),
            break_before: Break::None,
            keep: self.keep && !empty,
            keep_anew: false,
            keeps_in_word: self.keeps_in_word.filter(|_| !empty),
            same_in_word: false,
            unseen: self.unseen.clone(),
            table_before: None,
        };
        tail.normalize();
        self.mark = Some(self.runs[self.runs.len() - 1].format.clone());
        tail.into()
    }

    /// Appends `other`'s text, runs and mark; this paragraph's ruler stays.
    pub fn join(&mut self, other: Paragraph) {
        let other = other.into_content();
        self.mark = other.mark;
        if other.text.is_empty() {
            self.tidy_held();
            return;
        }
        if self.text.is_empty() {
            self.runs.clear();
        }
        self.held.extend(other.held.into_iter().map(|(h, f)| (self.text.len() + h, f)));
        Arc::make_mut(&mut self.text).push_str(&other.text);
        self.runs.extend(other.runs);
        self.normalize();
    }

    /// Makes `at` a run boundary and returns the index of the run that starts there (which may
    /// be `runs.len()`). Looks only at the runs, so it also works while the text is being changed.
    fn split_runs_at(&mut self, at: usize) -> usize {
        let mut start = 0;
        for i in 0..self.runs.len() {
            let len = self.runs[i].len;
            if at == start {
                return i;
            }
            if at < start + len {
                let head = at - start;
                let tail = Run { len: len - head, ..self.runs[i].clone() };
                self.runs[i].len = head;
                self.runs.insert(i + 1, tail);
                return i + 1;
            }
            start += len;
        }
        self.runs.len()
    }

    /// Drops empty runs (keeping one if the text is empty) and merges neighbours with equal
    /// formats. What a reader sees as one character has the format it starts with.
    fn normalize(&mut self) {
        if self.text.is_empty() {
            self.held.clear();
            let keep = self.runs.iter().find(|r| r.len == 0).or(self.runs.first()).cloned();
            self.runs = vec![Run::text(0, keep.expect("a paragraph always has a run").format)];
            return;
        }
        let mut merged: Vec<Run> = Vec::with_capacity(self.runs.len());
        let mut at = 0;
        for mut run in self.runs.drain(..) {
            let start = at;
            at += run.len;
            if let Some(last) = merged.last_mut()
                && !cluster::is_edge(&self.text, start)
            {
                let taken = run.len.min(cluster::next_edge(&self.text, start) - start);
                last.len += taken;
                run.len -= taken;
            }
            if run.len == 0 {
                continue;
            }
            match merged.last_mut() {
                Some(last)
                    if last.format == run.format
                        && last.graphic == run.graphic
                        && last.leader == run.leader
                        && last.of_word == run.of_word =>
                {
                    last.len += run.len
                }
                _ => merged.push(run),
            }
        }
        self.runs = merged;
        debug_assert_eq!(self.runs.iter().map(|r| r.len).sum::<usize>(), self.text.len());
        self.tidy_held();
    }
}

/// A place in the document: a paragraph and a byte offset into its text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Position {
    pub paragraph: usize,
    pub offset: usize,
}

impl Position {
    pub fn new(paragraph: usize, offset: usize) -> Position {
        Position { paragraph, offset }
    }
}

/// The paper the document is laid out on, and the room its header and footer take: File ▸ Page
/// Setup.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Paper {
    /// The width the text's margins are measured in: the paper's less both binding margins. The
    /// window shows the page this wide (P17).
    pub width: Twips,
    pub height: Twips,
    /// The header's and footer's heights (Document ▸ Set Header/Footer Height): 65 points
    /// each in a new document.
    pub header: Twips,
    pub footer: Twips,
    /// The Page Wrap Factor (File ▸ Page Setup): 24 points in a new document, 6 to 64 allowed
    /// (P9). The text window is this much and 7 points shorter than the room between header and
    /// footer.
    pub wrap: Twips,
    /// Number of Columns (File ▸ Page Setup): each column is the paper's width divided by the
    /// number, and holds a page's window of text (P12).
    pub columns: u8,
    /// The binding margins, left and right: on paper everything lies the left one further to the
    /// right (P17).
    pub binding: [Twips; 2],
    /// Alternate: on even pages the binding margins change places (P17).
    pub alternate: bool,
    /// Set Header/Footer Height: header and footer keep the heights above, whatever they hold.
    pub fixed_bands: bool,
    /// Fractional Widths: text is laid out with the fonts' exact widths. Kept for the file; the
    /// metrics a shell gives decide.
    pub fractional: bool,
    /// Reduce or Enlarge, in percent: a page printed at 75 % is 1056 by 816 points here.
    pub scale: u16,
    /// Ruler Reduction, in percent: the ruler's inch is longer by as much as a page printed at
    /// that size shrinks (D3), see [`crate::ruler::Scale`].
    pub ruler: u16,
    /// How far the paper reaches from the corner of the area the printer reaches: above it and
    /// left of it, below and right of it, in points.
    pub reach: [i16; 4],
}

impl Paper {
    /// One column's width: the text's paragraph indents are measured within it (P12). It is a whole number of
    /// points: four columns on A4, 595 points wide, are 148 each (T22 columns4, body4).
    pub fn column_width(&self) -> Twips {
        Twips::points(self.width.0 / Twips::PER_POINT / i32::from(self.columns.max(1)))
    }

    /// US Letter, 8.5 by 11 inches, with a new document's header and footer: the default in
    /// the lab.
    pub const LETTER: Paper = Paper {
        width: Twips(12240),
        height: Twips(15840),
        header: Twips(1300),
        footer: Twips(1300),
        wrap: Twips(480),
        columns: 1,
        binding: [Twips(0); 2],
        alternate: false,
        fixed_bands: false,
        fractional: false,
        scale: 100,
        ruler: 100,
        reach: [31, 30, 761, 582],
    };

    /// The papers of LaserWriter 8's Page Setup that were measured, upright: width, height and
    /// `reach` (F5: US Letter, US Legal, A4, B5).
    const SIZES: [(u16, u16, [i16; 4]); 4] = [
        (612, 792, [31, 30, 761, 582]),
        (612, 1008, [54, 64, 954, 548]),
        (595, 842, [31, 28, 812, 566]),
        (499, 708, [3, 17, 705, 482]),
    ];

    /// The sheet's height and width in 120ths of an inch, upright and before Reduce or Enlarge, as a Mac's
    /// printer driver has them (F5: 1320 by 1020 for US Letter, also turned and at 75 %, 1403 by 992 for A4).
    pub(crate) fn sheet(&self) -> [i16; 2] {
        let points = |n: Twips| (n.as_points() * f64::from(self.scale) / 100.0).round();
        let sides = [points(self.full_width()), points(self.height)];
        let (across, down) = (sides[0].min(sides[1]), sides[0].max(sides[1]));
        // At 80 % US Letter is 766 points wide, not 765 (D3 reduced), which gives 613 here.
        let known = Self::SIZES
            .iter()
            .map(|(w, h, _)| (f64::from(*w), f64::from(*h)))
            .find(|(w, h)| (across - w).abs() <= 1.0 && (down - h).abs() <= 1.0);
        let (across, down) = known.unwrap_or((across, down));
        [down, across].map(|n| (n * 120.0 / 72.0).round() as i16)
    }

    /// Paper of `width` by `height` points, wider than high for landscape, printed at `scale`
    /// percent: at 75 % US Letter holds 816 by 1056 points (F5 reduce75). A size that was not
    /// measured gets US Letter's unprintable edges (assumed). `None` for sizes no page can have.
    pub fn of_size(width: f64, height: f64, scale: u16) -> Option<Paper> {
        let sizes = 72.0..=5000.0;
        if !sizes.contains(&width) || !sizes.contains(&height) || !(25..=400).contains(&scale) {
            return None;
        }
        let landscape = width > height;
        let (across, down) = if landscape { (height, width) } else { (width, height) };
        let known = Self::SIZES
            .iter()
            .find(|(w, h, _)| (across - f64::from(*w)).abs() < 1.0 && (down - f64::from(*h)).abs() < 1.0);
        let [top, left, bottom, right] =
            known.map_or([31.0, 30.0, down - 31.0, across - 30.0], |k| k.2.map(f64::from));
        // Turned, the paper's left edge is at the top (F5 landscape: 30, 31, 582, 761; A4's
        // came out a point off, 29, 31, 567, 812).
        let reach = if landscape { [left, top, right, bottom] } else { [top, left, bottom, right] };
        let larger = 100.0 / f64::from(scale);
        let points = |n: f64| Twips::points((n * larger).round() as i32);
        Some(Paper {
            width: points(width),
            height: points(height),
            scale,
            reach: reach.map(|n| (n * larger) as i16),
            ..Paper::LETTER
        })
    }

    /// The paper's width with the binding margins.
    pub fn full_width(&self) -> Twips {
        Twips(self.width.0 + self.binding[0].0 + self.binding[1].0)
    }

    /// How far right everything lies on the page with this number.
    pub fn shift(&self, number: usize) -> Twips {
        self.binding[usize::from(self.alternate && number.is_multiple_of(2))]
    }
}

impl Default for Paper {
    fn default() -> Self {
        Paper::LETTER
    }
}

/// Characters that stand in the text for things that are not characters: where a footnote is
/// anchored, where a new header or footer starts, and fields WriteNow fills in. They are taken
/// from Unicode's private use area; the only Mac OS Roman character there is the Apple logo,
/// U+F8FF.
pub mod special {
    /// A footnote reference. The n-th reference in the main text belongs to the n-th footnote.
    pub const FOOTNOTE: char = '\u{e000}';
    /// From the page this is on, the next header applies.
    pub const HEADER: char = '\u{e001}';
    /// From the page this is on, the next footer applies.
    pub const FOOTER: char = '\u{e002}';
    /// A picture; its run says which.
    pub const GRAPHIC: char = '\u{e003}';
    /// Fields, by WriteNow's field number: 0 the page number, 3 the footnote number.
    pub const FIELD_BASE: u32 = 0xe010;
    pub const PAGE_NUMBER: char = '\u{e010}';
    /// Insert Date/Time… as an Updating Marker: field 1 the date, field 2 the time (MK1).
    pub const DATE: char = '\u{e011}';
    pub const TIME: char = '\u{e012}';
    pub const FOOTNOTE_NUMBER: char = '\u{e013}';
    pub const SOFT_HYPHEN: char = '\u{ad}';

    /// Whether `c` shows as an icon while Show Markers is on (MK1, V2c): header and footer
    /// markers, footnote references, the page number, date and time fields, soft hyphens.
    pub fn is_marker(c: char) -> bool {
        matches!(c, FOOTNOTE | HEADER | FOOTER | PAGE_NUMBER | DATE | TIME | SOFT_HYPHEN)
    }

    /// Whether `c` is one of these but the soft hyphen, which is a character of its own.
    pub fn is_private(c: char) -> bool {
        (FOOTNOTE..=GRAPHIC).contains(&c) || is_field(c)
    }

    /// Whether `c` is a field: a page number, a date, a time or the number before a note.
    pub fn is_field(c: char) -> bool {
        (field(0)..=field(0xff)).contains(&c)
    }

    /// One bit for each of them, and one for all other fields; none for other characters.
    pub(crate) fn bit(c: char) -> u32 {
        match c {
            SOFT_HYPHEN => 1,
            _ if !is_private(c) => 0,
            FOOTNOTE..=GRAPHIC => 2 << (c as u32 - FOOTNOTE as u32),
            _ => 0x20 << (c as u32 - FIELD_BASE).min(4),
        }
    }

    /// The character for WriteNow field number `n`.
    pub fn field(n: u8) -> char {
        char::from_u32(FIELD_BASE + u32::from(n)).expect("private use")
    }
}

/// How many entries at the start and how many at the end of a list are those of another.
pub(crate) fn shared<T>(list: &[T], other: &[T], same: impl Fn(&T, &T) -> bool) -> (usize, usize) {
    let start = list.iter().zip(other).take_while(|(a, b)| same(a, b)).count();
    let left = list.len().min(other.len()) - start;
    let ends = list.iter().rev().zip(other.iter().rev()).take(left);
    (start, ends.take_while(|(a, b)| same(a, b)).count())
}

/// A story's paragraphs. Copies share the list, as they share each paragraph, until one of them is changed: so
/// copying a book takes no longer than copying a letter, and it is known at once whether nothing has changed.
#[derive(Clone, Default)]
pub struct Paragraphs(Arc<Vec<Paragraph>>);

impl Paragraphs {
    /// Whether nothing was changed in either since one was copied from the other.
    pub(crate) fn is_copy_of(&self, other: &Paragraphs) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }

    pub fn into_vec(self) -> Vec<Paragraph> {
        Arc::unwrap_or_clone(self.0)
    }
}

impl Deref for Paragraphs {
    type Target = Vec<Paragraph>;

    fn deref(&self) -> &Vec<Paragraph> {
        &self.0
    }
}

impl DerefMut for Paragraphs {
    fn deref_mut(&mut self) -> &mut Vec<Paragraph> {
        Arc::make_mut(&mut self.0)
    }
}

impl AsRef<[Paragraph]> for Paragraphs {
    fn as_ref(&self) -> &[Paragraph] {
        &self.0
    }
}

impl From<Vec<Paragraph>> for Paragraphs {
    fn from(list: Vec<Paragraph>) -> Paragraphs {
        Paragraphs(Arc::new(list))
    }
}

impl IntoIterator for Paragraphs {
    type Item = Paragraph;
    type IntoIter = std::vec::IntoIter<Paragraph>;

    fn into_iter(self) -> Self::IntoIter {
        self.into_vec().into_iter()
    }
}

impl<'a> IntoIterator for &'a Paragraphs {
    type Item = &'a Paragraph;
    type IntoIter = std::slice::Iter<'a, Paragraph>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

impl<'a> IntoIterator for &'a mut Paragraphs {
    type Item = &'a mut Paragraph;
    type IntoIter = std::slice::IterMut<'a, Paragraph>;

    fn into_iter(self) -> Self::IntoIter {
        self.deref_mut().iter_mut()
    }
}

impl PartialEq for Paragraphs {
    fn eq(&self, other: &Paragraphs) -> bool {
        self.is_copy_of(other) || *self.0 == *other.0
    }
}

impl Eq for Paragraphs {}

impl std::hash::Hash for Paragraphs {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl std::fmt::Debug for Paragraphs {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

/// A run of paragraphs that flows on its own: the main text, a header, a footer, a footnote.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Story {
    pub paragraphs: Paragraphs,
}

impl Story {
    pub fn new(paragraphs: Vec<Paragraph>) -> Story {
        Story { paragraphs: paragraphs.into() }
    }
}

impl Default for Story {
    fn default() -> Self {
        Story::new(vec![Paragraph::new("", CharFormat::default(), ParaFormat::default())])
    }
}

impl Story {
    /// A new header or footer, as WriteNow makes one: four empty centred paragraphs (V2d,
    /// F3).
    pub fn header_footer() -> Story {
        let format = ParaFormat { alignment: crate::format::Alignment::Center, ..ParaFormat::default() };
        let mut story = Story::new(vec![Paragraph::new("", CharFormat::default(), format)]);
        story.insert(Position::new(0, 0), "\r\r\r", &CharFormat::default());
        story
    }

    /// Whether there is anything to it but empty lines.
    pub(crate) fn shows(&self) -> bool {
        self.paragraphs.iter().any(|p| !p.text().is_empty() || p.table_before.is_some())
    }

    /// The markers the story holds, its tables' cells included.
    pub fn marks(&self) -> Marks {
        self.paragraphs.iter().map(Story::marks_with_table).sum()
    }

    fn marks_with_table(p: &Paragraph) -> Marks {
        p.table_marks() + p.marks()
    }

    /// How many footnote references the story holds, its tables' cells included.
    pub fn notes(&self) -> usize {
        self.marks().notes
    }

    /// The markers before the text of a paragraph, or before that of a cell of the table in
    /// front of it.
    pub fn marks_before(&self, paragraph: usize, cell: Option<usize>) -> Marks {
        let before: Marks = self.paragraphs[..paragraph].iter().map(Story::marks_with_table).sum();
        let table = self.paragraphs[paragraph].table_before.as_deref();
        let cells = table.map_or(&[][..], |t| &t.cells[..cell.unwrap_or(t.cells.len())]);
        before + cells.iter().map(|c| c.story.marks()).sum()
    }

    /// How many footnote references come before a place (see `marks_before`): the number, from
    /// 0, of the note its first one has.
    pub fn notes_before(&self, paragraph: usize, cell: Option<usize>) -> usize {
        self.marks_before(paragraph, cell).notes
    }

    /// The markers in the story's text and its tables' cells, in order.
    pub fn markers(&self) -> Vec<char> {
        let mut out = Vec::new();
        for p in &self.paragraphs {
            out.extend(p.markers());
        }
        out
    }

    /// The text with a carriage return between paragraphs, as the Mac writes it.
    pub fn text(&self) -> String {
        let parts: Vec<&str> = self.paragraphs.iter().map(|p| p.text()).collect();
        parts.join("\r")
    }

    /// Puts the paragraphs of `other` after this story's.
    pub fn append(&mut self, other: Story) {
        if let Some(last) = self.paragraphs.last_mut() {
            last.end_with_mark();
        }
        self.paragraphs.extend(other.paragraphs);
    }

    /// The table that is all there is in the story.
    pub fn lone_table(&self) -> Option<&Table> {
        let mut tables = self.paragraphs.iter().filter_map(|p| p.table_before.as_deref());
        let table = tables.next()?;
        (tables.next().is_none() && self.paragraphs.iter().all(|p| p.text().is_empty())).then_some(table)
    }

    /// Puts lines of text in the place of the story's tables, as Table to Text makes them, for a document
    /// put in a cell (I1 gridcell).
    pub fn tables_to_text(&mut self) {
        for mut p in std::mem::take(&mut self.paragraphs) {
            let table = p.table_before.take();
            self.paragraphs.extend(table.map(|t| t.into_lines()).unwrap_or_default());
            self.paragraphs.push(p);
        }
        let last = self.paragraphs.len().saturating_sub(1);
        self.paragraphs[..last].iter_mut().for_each(Paragraph::end_with_mark);
    }

    /// Puts the cells' paragraphs in the place of the story's tables, for pasting into a cell;
    /// with `cells` the story is a table alone, and the empty paragraphs around it go too (T5
    /// cellcopy: "A1", "B1", "A2" and "B2" came as four paragraphs).
    pub fn flatten_tables(&mut self, cells: bool) {
        let mut flat = Vec::new();
        for mut p in std::mem::take(&mut self.paragraphs) {
            if let Some(table) = p.table_before.take() {
                flat.extend(table.cells.into_iter().flat_map(|c| c.story.paragraphs));
            }
            if !cells {
                flat.push(p);
            }
        }
        let last = flat.len().saturating_sub(1);
        flat[..last].iter_mut().for_each(Paragraph::end_with_mark);
        self.paragraphs = flat.into();
    }

    /// For text that goes from one story to another: a paragraph that names no style has the
    /// story's own, `from` where it comes from and `to` here. (A table's cells name theirs.)
    pub fn name_styles(&mut self, from: u8, to: u8) {
        for ruler in self.rulers_mut() {
            let style = if ruler.style == 0 { from } else { ruler.style };
            ruler.style = if style == to && to != crate::style::TABLE { 0 } else { style };
        }
    }

    /// Inserts `s` at `at` in `format`. A carriage return or line feed in `s` ends a paragraph:
    /// the new paragraph gets the ruler of the one it was split from. Returns the position after
    /// the inserted text.
    pub fn insert(&mut self, at: Position, s: &str, format: &CharFormat) -> Position {
        let mut pos = at;
        for (i, piece) in s.split(['\r', '\n']).enumerate() {
            if i > 0 {
                let run_goes_on = matches!(&self.paragraphs[pos.paragraph..],
                    [head, next, ..] if head.keep && !next.starts_block(head));
                let head = &mut self.paragraphs[pos.paragraph];
                let mut tail = head.split_off(pos.offset);
                // Inside of a run it is kept too (MK7 returnrun).
                tail.keep |= run_goes_on;
                // The Return's format goes on after it.
                head.mark = Some(format.clone());
                tail.set_empty_format(format);
                self.paragraphs.insert(pos.paragraph + 1, tail);
                pos = Position::new(pos.paragraph + 1, 0);
            }
            if !piece.is_empty() {
                self.paragraphs[pos.paragraph].insert(pos.offset, piece, format);
                pos.offset += piece.len();
            }
        }
        pos
    }

    /// Puts a picture at `at`; returns the position after it.
    pub fn insert_graphic(&mut self, at: Position, graphic: Arc<Graphic>, format: &CharFormat) -> Position {
        self.paragraphs[at.paragraph].insert_graphic(at.offset, graphic, format);
        Position::new(at.paragraph, at.offset + special::GRAPHIC.len_utf8())
    }

    /// Puts a tab at `at` whose room is filled with `leader`; returns the position after it.
    pub fn insert_leader(&mut self, at: Position, leader: char, format: &CharFormat) -> Position {
        self.paragraphs[at.paragraph].insert_leader(at.offset, leader, format);
        Position::new(at.paragraph, at.offset + 1)
    }

    /// Deletes from `from` to `to`, joining paragraphs when the range spans paragraph marks.
    /// The joined paragraph keeps the first paragraph's ruler, unless the range starts at the
    /// start of the first paragraph: then the first paragraph goes as a whole and the last
    /// one's ruler and Keep on Same Page stay (E1, ST10, MK5, MK6). A page or column break before
    /// the first stays in either case (MK6 breakown, breaknext).
    pub fn delete(&mut self, from: Position, to: Position) {
        assert!(from <= to);
        if from.paragraph == to.paragraph {
            self.paragraphs[from.paragraph].delete(from.offset..to.offset);
            return;
        }
        if from.offset == 0 {
            let last = &self.paragraphs[to.paragraph];
            let (format, keep, anew) = (last.format.clone(), last.keep, last.keep_anew);
            let in_word = last.keeps_in_word;
            let first = &mut self.paragraphs[from.paragraph];
            // The file has no place for Keep on Same Page after a table.
            (first.format, first.keep) = (format, keep && first.table_before.is_none());
            first.keep_anew = first.keep && (first.keep_anew || anew);
            first.keeps_in_word = in_word;
        }
        let first_len = self.paragraphs[from.paragraph].text().len();
        self.paragraphs[from.paragraph].delete(from.offset..first_len);
        let mut last = self.paragraphs[to.paragraph].clone();
        last.delete(0..to.offset);
        self.paragraphs.drain(from.paragraph + 1..=to.paragraph);
        self.paragraphs[from.paragraph].join(last);
    }

    /// Gives `change` every character format there is, also those in tables; it says whether it changed it.
    fn each_format(&mut self, change: &mut dyn FnMut(&mut CharFormat) -> bool) {
        for p in &mut self.paragraphs {
            for cell in p.table_before.iter_mut().flat_map(|t| &mut t.cells) {
                cell.story.each_format(change);
            }
            let p = &mut **p;
            let runs = p.runs.iter_mut().map(|run| &mut run.format);
            let all = runs.chain(&mut p.mark).chain(p.held.iter_mut().map(|(_, format)| format));
            // All of them, not only until the first that changes.
            if all.map(&mut *change).fold(false, |some, changed| some | changed) {
                p.normalize();
            }
        }
    }

    /// Puts a text in the place of the one between two places. The markers of notes, headers and footers in
    /// it stay, behind the new text; returns where that ends, and where the markers do.
    pub fn replace(
        &mut self,
        from: Position,
        to: Position,
        text: &str,
        format: &CharFormat,
    ) -> (Position, Position) {
        let (mut end, mut kept) = (to, 0);
        for p in (from.paragraph..=to.paragraph).rev() {
            let paragraph = self.paragraphs[p].text();
            let first = if p == from.paragraph { from.offset } else { 0 };
            let last = if p == to.paragraph { to.offset } else { paragraph.len() };
            let marker = |c: char| matches!(c, special::FOOTNOTE | special::HEADER | special::FOOTER);
            let marks = paragraph[first..last].char_indices().filter(|&(_, c)| marker(c));
            let marks: Vec<usize> = marks.map(|(i, _)| first + i).collect();
            for at in marks.into_iter().rev() {
                self.delete(Position::new(p, at + special::FOOTNOTE.len_utf8()), end);
                end = Position::new(p, at);
                kept += special::FOOTNOTE.len_utf8();
            }
        }
        // A word that is corrected in a link is still in it.
        let within = from.paragraph == end.paragraph && from < end;
        let link = within.then(|| self.paragraphs[from.paragraph].link_of(from.offset..end.offset)).flatten();
        self.delete(from, end);
        let end = self.insert(from, text, format);
        if let Some(link) = link.filter(|_| end.paragraph == from.paragraph) {
            self.paragraphs[from.paragraph].set_of_word(from.offset..end.offset, link);
        }
        (end, Position::new(end.paragraph, end.offset + kept))
    }

    /// Changes the format of the characters between two places and of the paragraphs' marks among them;
    /// `change` also gets the style of the paragraph each is in. An empty line at the story's end takes it
    /// too when that is where they end (SA2 lastempty, headfoot).
    pub fn change_format(
        &mut self,
        start: Position,
        end: Position,
        change: impl Fn(u8, &CharFormat) -> CharFormat,
    ) {
        let to_end = end == self.end() && start < end;
        for (i, p) in self.paragraphs.iter_mut().enumerate().take(end.paragraph + 1).skip(start.paragraph) {
            let from = if i == start.paragraph { start.offset } else { 0 };
            let style = p.format.style;
            if i < end.paragraph || (to_end && end.offset == 0) {
                p.change_format_on(from, |f| change(style, f));
            } else if from < end.offset {
                p.change_format(from..end.offset, |f| change(style, f));
            }
        }
    }

    /// Keeps these paragraphs on one page: one run, together with the runs that their first and last were in
    /// (MK7 joined, grow, again). A run that only lies next to them stays another (apart, up). A single one
    /// with a table before it is kept with that as it is; the file has no place for more, unless the
    /// paragraphs beside it are kept with it (P20 lowkept).
    pub fn keep_on_page(&mut self, chosen: RangeInclusive<usize>) {
        let edges = [*chosen.start(), chosen.end() + 1];
        let joined = edges.map(|p| {
            let before = p.checked_sub(1).and_then(|before| self.paragraphs.get(before));
            before.zip(self.paragraphs.get(p)).is_some_and(|(a, b)| a.keep && b.keep && !b.keep_anew)
        });
        let alone = chosen.start() == chosen.end();
        for p in &mut self.paragraphs[chosen] {
            (p.keep, p.keep_anew) = (!alone || p.table_before.is_none(), false);
        }
        self.forget_word(&edges);
        for (p, joined) in edges.into_iter().zip(joined) {
            if p > 0 && p < self.paragraphs.len() {
                let both = self.paragraphs[p - 1].keep && self.paragraphs[p].keep;
                self.paragraphs[p].keep_anew = both && !joined;
            }
        }
    }

    /// Lets these paragraphs cross a page again, but not one with a picture higher than its line spacing, which
    /// is a run of its own then (P21 loose, looserun, keptloose, loosebox; not loosethin, MK7 hline).
    pub fn allow_to_cross(&mut self, chosen: RangeInclusive<usize>) {
        for p in &mut self.paragraphs[chosen.clone()] {
            let (LineSpacing::Fixed(spacing) | LineSpacing::Flexible(spacing)) = p.format.line_spacing;
            let high = |g: &Graphic| g.ascent() + g.descent() > spacing.as_points();
            let picture = p.runs.iter().any(|run| run.graphic.as_deref().is_some_and(high));
            p.keep &= p.table_before.is_none() && picture;
        }
        for i in (*chosen.start()).max(1)..=(chosen.end() + 1).min(self.paragraphs.len() - 1) {
            self.paragraphs[i].keep_anew = self.paragraphs[i].keep && self.paragraphs[i - 1].keep;
        }
        self.forget_word(&[*chosen.start(), chosen.end() + 1]);
    }

    /// Somebody has chosen for these paragraphs, and with that for the one before them, whether they are kept.
    fn forget_word(&mut self, &[first, end]: &[usize; 2]) {
        for p in &mut self.paragraphs[first.saturating_sub(1)..end] {
            if p.keeps_in_word.is_some() {
                p.keeps_in_word = None;
            }
        }
    }

    /// Whether there is room between any of its paragraphs, or of those of its tables.
    pub(crate) fn has_rooms(&self) -> bool {
        let some = |f: &ParaFormat| f.room != Room::default();
        self.paragraphs.iter().any(|p| {
            let cells = |t: &Table| t.cells.iter().any(|c| c.story.has_rooms());
            some(&p.format) || p.table_before.as_deref().is_some_and(|t| some(&t.ruler) || cells(t))
        })
    }

    /// The room above a paragraph's table and above its first line, in points. A table has room around it as a
    /// paragraph has, by its own ruler.
    pub fn gaps(&self, paragraph: usize) -> [f64; 2] {
        let mut upper = paragraph.checked_sub(1).map(|before| &self.paragraphs[before].format);
        let mut above = |lower| match upper.replace(lower) {
            Some(upper) => Room::between(upper, lower),
            None => Room::points(lower.room.above),
        };
        let p = &self.paragraphs[paragraph];
        let table = p.table_before.as_deref().map_or(0.0, |t| above(&t.ruler));
        [table, above(&p.format)]
    }

    /// The room below the last paragraph, in points.
    pub fn gap_below(&self) -> f64 {
        self.paragraphs.last().map_or(0.0, |last| Room::points(last.format.room.below))
    }

    /// How many paragraphs at the start and how many at the end it has in common with another: those that were
    /// not changed since one was copied from the other.
    pub(crate) fn shared_with(&self, other: &Story) -> (usize, usize) {
        shared(&self.paragraphs, &other.paragraphs, Paragraph::is_copy_of)
    }

    /// The run each paragraph belongs to of those that stay on one page: kept paragraphs next to each other,
    /// and a table with the paragraph after it, which is a run of its own (P20 low, edge, newpair) unless that
    /// paragraph is kept with the ones beside it (lowkept, edgekept).
    pub fn kept_runs(&self) -> Vec<Option<Kept>> {
        let paragraphs = &self.paragraphs;
        let mut out = Vec::with_capacity(paragraphs.len());
        while let Some(first) = paragraphs.get(out.len()) {
            let run = out.len();
            let end = (run + 1..paragraphs.len()).find(|&i| paragraphs[i].starts_block(&paragraphs[i - 1]));
            let block = &paragraphs[run..end.unwrap_or(paragraphs.len())];
            let table = block.iter().any(|p| p.table_before.is_some());
            out.extend(block.iter().map(|_| (first.keep || table).then_some(Kept { run })));
        }
        out
    }

    /// The place behind its last character.
    pub fn end(&self) -> Position {
        let last = self.paragraphs.len() - 1;
        Position::new(last, self.paragraphs[last].text().len())
    }

    /// What Delete, Cut and Clear do with a selection. From a paragraph's start to the end of the story
    /// the empty paragraph left takes the ruler of the one before it; the first paragraph keeps its own
    /// (TH1 gone…).
    pub fn take_out(&mut self, from: Position, to: Position) {
        let all = from.offset == 0 && from < to && to == self.end();
        let first = &self.paragraphs[from.paragraph];
        let before = match from.paragraph {
            p if p > 0 && first.table_before.is_none() => &self.paragraphs[p - 1],
            _ => first,
        };
        let ruler = all.then(|| before.format.clone());
        self.delete(from, to);
        if let Some(ruler) = ruler {
            self.paragraphs[from.paragraph].format = ruler;
        }
    }
}

/// Which pages a header or footer that a marker brings in is for: the Even and Odd check boxes
/// on its bar in Header/Footer View (V6).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Pages {
    #[default]
    Both,
    /// Odd pages only: Even unchecked.
    Odd,
    /// Even pages only: Odd unchecked.
    Even,
}

impl Pages {
    /// Whether a page with this number gets it.
    pub fn includes(self, number: usize) -> bool {
        match self {
            Pages::Both => true,
            Pages::Odd => !number.is_multiple_of(2),
            Pages::Even => number.is_multiple_of(2),
        }
    }
}

/// A whole document. `headers[0]` and `footers[0]` apply from the first page; each
/// [`special::HEADER`] or [`special::FOOTER`] in the body starts the next one in its list.
#[derive(Clone, Debug, Default)]
pub struct Document {
    pub body: Story,
    pub headers: Vec<Story>,
    pub footers: Vec<Story>,
    /// In the order of their references in the body.
    pub footnotes: Vec<Story>,
    pub paper: Paper,
    /// The pages each header and footer is for, by index; missing ones are for both.
    pub header_pages: Vec<Pages>,
    pub footer_pages: Vec<Pages>,
    pub numbering: Numbering,
    pub styles: crate::style::StyleSheet,
    /// The file of Word that it was read from has these besides.
    pub word: Option<Arc<WordFile>>,
}

/// Whether they have the same content. Editing fills in what a document was read or made without, so
/// what one of them leaves out counts as what it stands for.
impl PartialEq for Document {
    fn eq(&self, other: &Document) -> bool {
        self.is_like(other, |one, other| one == other)
    }
}

impl Eq for Document {}

impl Document {
    /// Whether they have the same content but for which cells are chosen in their tables.
    pub fn is_same_but_for_chosen(&self, other: &Document) -> bool {
        self.is_like(other, |one, other| {
            one.paragraphs.is_copy_of(&other.paragraphs)
                || one.paragraphs.len() == other.paragraphs.len()
                    && one.paragraphs.iter().zip(&other.paragraphs).all(|(one, other)| {
                        one == other
                            || one.table_before.is_some()
                                && other.table_before.is_some()
                                && one.unchosen() == other.unchosen()
                    })
        })
    }

    /// Whether they have the same content, their stories being compared by `same`.
    fn is_like(&self, other: &Document, same: impl Fn(&Story, &Story) -> bool) -> bool {
        // By name, so that no new field is forgotten here.
        let Document {
            body,
            headers: _,
            footers: _,
            footnotes,
            paper,
            header_pages: _,
            footer_pages: _,
            numbering,
            styles,
            word: _,
        } = self;
        let mut notes = footnotes.iter().zip(&other.footnotes);
        same(body, &other.body)
            && footnotes.len() == other.footnotes.len()
            && notes.all(|(one, other)| same(one, other))
            && *paper == other.paper
            && *numbering == other.numbering
            && *styles == other.styles
            && self.has_the_bands_of(other, false, &same)
            && self.has_the_bands_of(other, true, &same)
    }
}

impl Document {
    /// The document without which cells are chosen in its tables. That is in the file, but a click changes it.
    pub fn unchosen(&self) -> Document {
        let mut doc = self.clone();
        let bands = doc.headers.iter_mut().chain(&mut doc.footers);
        let stories = bands.chain(&mut doc.footnotes).chain([&mut doc.body]);
        for p in stories.flat_map(|s| &mut s.paragraphs) {
            *p = p.unchosen();
        }
        doc
    }
}

/// How many markers of each kind a text holds, or how many come before a place in it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Marks {
    pub headers: usize,
    pub footers: usize,
    pub notes: usize,
}

impl Marks {
    pub(crate) fn of(text: &str) -> Marks {
        let mut marks = Marks::default();
        for c in text.chars() {
            match c {
                special::HEADER => marks.headers += 1,
                special::FOOTER => marks.footers += 1,
                special::FOOTNOTE => marks.notes += 1,
                _ => {}
            }
        }
        marks
    }
}

impl std::ops::Add for Marks {
    type Output = Marks;

    fn add(self, other: Marks) -> Marks {
        Marks {
            headers: self.headers + other.headers,
            footers: self.footers + other.footers,
            notes: self.notes + other.notes,
        }
    }
}

impl std::ops::Sub for Marks {
    type Output = Marks;

    fn sub(self, other: Marks) -> Marks {
        Marks {
            headers: self.headers - other.headers,
            footers: self.footers - other.footers,
            notes: self.notes - other.notes,
        }
    }
}

impl std::iter::Sum for Marks {
    fn sum<I: Iterator<Item = Marks>>(marks: I) -> Marks {
        marks.fold(Marks::default(), std::ops::Add::add)
    }
}

/// The stories that markers bring in, in the order of the markers.
#[derive(Clone, Default)]
pub struct Attached {
    pub headers: Vec<(Story, Pages)>,
    pub footers: Vec<(Story, Pages)>,
    pub notes: Vec<Story>,
}

impl Attached {
    pub fn is_empty(&self) -> bool {
        self.headers.is_empty() && self.footers.is_empty() && self.notes.is_empty()
    }

    /// Takes the first ones out, as many as `marks` has.
    pub fn take(&mut self, marks: Marks) -> Attached {
        fn first<T>(list: &mut Vec<T>, count: usize) -> Vec<T> {
            list.drain(..count.min(list.len())).collect()
        }
        Attached {
            headers: first(&mut self.headers, marks.headers),
            footers: first(&mut self.footers, marks.footers),
            notes: first(&mut self.notes, marks.notes),
        }
    }

    pub fn append(&mut self, mut more: Attached) {
        self.headers.append(&mut more.headers);
        self.footers.append(&mut more.footers);
        self.notes.append(&mut more.notes);
    }
}

/// How pages and footnotes are numbered (Page Setup: Starting Page Number, Auto-Number
/// Footnotes and its Starting Number).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Numbering {
    pub first_page: u16,
    pub auto_notes: bool,
    pub first_note: u16,
}

impl Default for Numbering {
    fn default() -> Self {
        Numbering { first_page: 1, auto_notes: true, first_note: 1 }
    }
}

/// The largest size that WriteNow makes: ⌘K stops there (BS1 largest).
pub(crate) const LARGEST_MADE: u16 = 127;

impl Document {
    /// Takes a size that no page can hold for [`LARGEST_MADE`]: only a damaged file has one, and a letter would
    /// be as high as many pages. Others stay as they are, also those between that WriteNow shows though it
    /// makes none of them (BS1). Whether there were any.
    pub(crate) fn fit_sizes(&mut self) -> bool {
        // A line of the old fonts is up to a third higher than its size, a letter no wider than that.
        let high = PageFrame::of(&self.paper).window() * 0.75;
        let most = (high.min(self.paper.column_width().as_points()) as u16).max(LARGEST_MADE);
        let mut any = false;
        let mut fit = |format: &mut CharFormat| {
            let fits = format.size <= most;
            if !fits {
                format.size = LARGEST_MADE;
                any = true;
            }
            !fits
        };
        let bands = self.headers.iter_mut().chain(&mut self.footers).chain(&mut self.footnotes);
        std::iter::once(&mut self.body).chain(bands).for_each(|story| story.each_format(&mut fit));
        self.styles.0.iter_mut().flatten().for_each(|style| _ = fit(&mut style.chars));
        any
    }

    /// Gives the text's markers and references their headers, footers and notes, empty ones, where there are
    /// fewer of those: only a damaged file, in which another character became a marker, lacks some.
    pub(crate) fn fit_stories(&mut self) {
        let marks = self.body.marks();
        for (list, count) in [(&mut self.headers, marks.headers), (&mut self.footers, marks.footers)] {
            // The first is the one of a document without markers.
            if count > 0 && list.len() <= count {
                list.resize(count + 1, Story::header_footer());
            }
        }
        if self.footnotes.len() < marks.notes {
            self.footnotes.resize(marks.notes, Story::default());
        }
    }

    /// Gives paragraphs that were added in WriteNow the room of the one above, as Return does, or that of their
    /// style where the one above has another.
    pub(crate) fn give_new_rooms(&mut self) {
        fn give(story: &mut Story, own: u8, styles: &StyleSheet) {
            let mut above: Option<(u8, Room)> = None;
            for p in &mut story.paragraphs {
                if let Some(table) = p.table_before.as_deref_mut() {
                    if table.ruler.room == rooms::UNKNOWN {
                        table.ruler.room = Room::default();
                    }
                    table.cells.iter_mut().for_each(|cell| give(&mut cell.story, style::TABLE, styles));
                }
                if p.format.room == rooms::UNKNOWN {
                    let number = if p.format.style == 0 { own } else { p.format.style };
                    let styled = || styles.get(number)?.para.as_ref().map(|para| para.room);
                    let same = above.filter(|(style, _)| *style == p.format.style).map(|(_, room)| room);
                    p.format.room = same.or_else(styled).unwrap_or_default();
                }
                above = Some((p.format.style, p.format.room));
            }
        }
        let bands = [(&mut self.headers, style::HEADER), (&mut self.footers, style::FOOTER)];
        let notes = [(&mut self.footnotes, style::FOOTNOTE)];
        for (stories, own) in bands.into_iter().chain(notes) {
            stories.iter_mut().for_each(|story| give(story, own, &self.styles));
        }
        give(&mut self.body, style::BODY, &self.styles);
    }

    /// The main text, the headers, the footers and the footnotes.
    pub(crate) fn stories(&self) -> impl Iterator<Item = &Story> {
        let others = self.headers.iter().chain(&self.footers).chain(&self.footnotes);
        std::iter::once(&self.body).chain(others)
    }

    /// Whether there is room between any of its paragraphs, or a style gives some.
    pub fn has_rooms(&self) -> bool {
        let styled = self.styles.0.iter().flatten().filter_map(|s| s.para.as_ref());
        styled.map(|para| para.room).any(|room| room != Room::default())
            || self.stories().any(Story::has_rooms)
    }

    /// Its pictures, in all its stories.
    pub fn pictures(&self) -> Vec<&Arc<Graphic>> {
        fn of<'a>(story: &'a Story, all: &mut Vec<&'a Arc<Graphic>>) {
            for p in &story.paragraphs {
                p.table_before.iter().flat_map(|t| &t.cells).for_each(|cell| of(&cell.story, all));
                all.extend(p.runs().iter().filter_map(|run| run.graphic.as_ref()));
            }
        }
        let mut all = Vec::new();
        let bands = self.headers.iter().chain(&self.footers).chain(&self.footnotes);
        std::iter::once(&self.body).chain(bands).for_each(|story| of(story, &mut all));
        all
    }

    /// The pages the header (`footer` false) or footer `i` is for.
    pub fn pages(&self, footer: bool, i: usize) -> Pages {
        let list = if footer { &self.footer_pages } else { &self.header_pages };
        list.get(i).copied().unwrap_or_default()
    }

    /// Whether the headers (`footer` false) or footers and the pages they are for are the same.
    fn has_the_bands_of(
        &self,
        other: &Document,
        footer: bool,
        equal: impl Fn(&Story, &Story) -> bool,
    ) -> bool {
        let [ours, theirs] = [self, other].map(|doc| if footer { &doc.footers } else { &doc.headers });
        let same = match (ours.as_slice(), theirs.as_slice()) {
            // The first one is there without a marker, and then it is empty.
            ([], [first]) | ([first], []) => *first == Story::header_footer(),
            (ours, theirs) => {
                ours.len() == theirs.len() && ours.iter().zip(theirs).all(|(one, other)| equal(one, other))
            }
        };
        same && (0..ours.len().max(theirs.len())).all(|i| self.pages(footer, i) == other.pages(footer, i))
    }

    /// The story a part is, if there is one.
    pub fn story(&self, part: Part) -> Option<&Story> {
        match part {
            Part::Body => Some(&self.body),
            Part::Header(i) => self.headers.get(i),
            Part::Footer(i) => self.footers.get(i),
            Part::Footnote(i) => self.footnotes.get(i),
            Part::Cell(home, p, c) => {
                let table = self.story(home.into())?.paragraphs.get(p)?.table_before.as_deref()?;
                table.cells.get(c).map(|cell| &cell.story)
            }
        }
    }

    /// The same to change it, with a list of paragraphs that no other story shares.
    pub(crate) fn own_story(&mut self, part: Part) -> Option<&mut Story> {
        let story = match part {
            Part::Body => &mut self.body,
            Part::Header(i) => self.headers.get_mut(i)?,
            Part::Footer(i) => self.footers.get_mut(i)?,
            Part::Footnote(i) => self.footnotes.get_mut(i)?,
            Part::Cell(home, p, c) => {
                let paragraph = self.own_story(home.into())?.paragraphs.get_mut(p)?;
                &mut paragraph.table_before.as_deref_mut()?.cells.get_mut(c)?.story
            }
        };
        story.paragraphs = story.paragraphs.to_vec().into();
        Some(story)
    }

    /// The headers and footers in the order a file has them: the two every document has, then the ones
    /// markers bring in.
    pub fn bands(&self) -> Vec<Part> {
        let (mut headers, mut footers) = (0, 0);
        let mut parts = vec![Part::Header(0), Part::Footer(0)];
        for c in self.body.markers() {
            if c == special::HEADER {
                headers += 1;
                parts.push(Part::Header(headers));
            } else if c == special::FOOTER {
                footers += 1;
                parts.push(Part::Footer(footers));
            }
        }
        parts
    }

    /// A text file as a document (I1): each line is a paragraph. With `line_breaks` its lines
    /// were broken by hand, and only an empty line parts paragraphs: a line end between two lines
    /// with text becomes a space, unless there is one already (quirksyes, wordsyes).
    pub fn from_text(text: &str, line_breaks: bool) -> Document {
        let joined = crate::line_breaks::paragraphs(text, line_breaks);
        let mut doc = Document { body: Story::default(), ..Document::default() };
        doc.body.insert(Position::new(0, 0), &cluster::compose(&joined), &CharFormat::default());
        doc
    }

    /// Where the headers, footers and notes are that the main text's markers from `from` to
    /// `to` bring in. The first header and footer are the default ones, which no marker brings
    /// in.
    fn attached_ranges(&self, from: Marks, to: Marks) -> [std::ops::Range<usize>; 3] {
        let range = |from: usize, to: usize, len: usize| from.min(len)..to.min(len);
        [
            range(from.headers + 1, to.headers + 1, self.headers.len()),
            range(from.footers + 1, to.footers + 1, self.footers.len()),
            range(from.notes, to.notes, self.footnotes.len()),
        ]
    }

    /// Copies of the stories that the main text's markers from `from` to `to` bring in.
    pub fn attached(&self, from: Marks, to: Marks) -> Attached {
        let [headers, footers, notes] = self.attached_ranges(from, to);
        Attached {
            headers: headers.map(|i| (self.headers[i].clone(), self.pages(false, i))).collect(),
            footers: footers.map(|i| (self.footers[i].clone(), self.pages(true, i))).collect(),
            notes: self.footnotes[notes].to_vec(),
        }
    }

    /// Takes them out.
    pub fn detach(&mut self, from: Marks, to: Marks) -> Attached {
        let attached = self.attached(from, to);
        let [headers, footers, notes] = self.attached_ranges(from, to);
        self.pages_mut(false).drain(headers.clone());
        self.pages_mut(true).drain(footers.clone());
        self.headers.drain(headers);
        self.footers.drain(footers);
        self.footnotes.drain(notes);
        attached
    }

    /// Puts stories in for markers that come after those `at` counts.
    pub fn attach(&mut self, at: Marks, attached: Attached) {
        for (footer, at, list) in
            [(false, at.headers, attached.headers), (true, at.footers, attached.footers)]
        {
            if list.is_empty() {
                continue;
            }
            let stories = if footer { &mut self.footers } else { &mut self.headers };
            // The default one comes first.
            if stories.is_empty() {
                stories.push(Story::header_footer());
            }
            let at = (at + 1).min(stories.len());
            self.pages_mut(footer).splice(at..at, list.iter().map(|(_, pages)| *pages));
            let stories = if footer { &mut self.footers } else { &mut self.headers };
            stories.splice(at..at, list.into_iter().map(|(story, _)| story));
        }
        let at = at.notes.min(self.footnotes.len());
        self.footnotes.splice(at..at, attached.notes);
    }

    /// The list of pages for the headers or footers, as long as their list.
    pub fn pages_mut(&mut self, footer: bool) -> &mut Vec<Pages> {
        let (list, len) = if footer {
            (&mut self.footer_pages, self.footers.len())
        } else {
            (&mut self.header_pages, self.headers.len())
        };
        if list.len() < len {
            list.resize(len, Pages::Both);
        }
        list
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bold() -> CharFormat {
        CharFormat { bold: true, ..CharFormat::default() }
    }

    #[test]
    fn what_is_left_out_is_what_it_stands_for() {
        let doc = |headers: usize, pages: &[Pages]| Document {
            headers: vec![Story::header_footer(); headers],
            header_pages: pages.to_vec(),
            ..Document::default()
        };
        assert_eq!(doc(0, &[]), doc(1, &[Pages::Both]));
        assert_eq!(doc(2, &[Pages::Both]), doc(2, &[]));
        assert_eq!(doc(2, &[Pages::Both, Pages::Odd]), doc(2, &[Pages::Both, Pages::Odd]));
        assert_ne!(doc(2, &[Pages::Both, Pages::Odd]), doc(2, &[]));
        assert_ne!(doc(1, &[]), doc(2, &[]));
        let mut written = doc(1, &[]);
        written.headers[0].insert(Position::new(0, 0), "A", &CharFormat::default());
        assert_ne!(written, doc(0, &[]));
        assert_ne!(written, doc(1, &[]));
    }

    /// Copies are the same paragraph until one is changed, and what is known of it changes with it.
    #[test]
    fn copies_share_until_one_is_changed() {
        let paragraph = Paragraph::new("Alpha", CharFormat::default(), ParaFormat::default());
        let mut story = Story::new(vec![paragraph; 3]);
        let before = story.clone();
        assert!(!story.paragraphs[1].has(special::PAGE_NUMBER));
        assert_eq!(story.paragraphs[1].marks(), Marks::default());

        let text = [special::FOOTNOTE, special::HEADER, special::PAGE_NUMBER].iter().collect::<String>();
        story.insert(Position::new(1, 5), &text, &CharFormat::default());
        let copies = |a: &Story, b: &Story| {
            let both = a.paragraphs.iter().zip(&b.paragraphs);
            both.map(|(a, b)| a.is_copy_of(b)).collect::<Vec<_>>()
        };
        assert_eq!(copies(&story, &before), [true, false, true]);
        assert_eq!(
            (before.paragraphs[1].text(), story.paragraphs[1].text().len()),
            ("Alpha", 5 + text.len())
        );
        assert!(story.paragraphs[1].has(special::PAGE_NUMBER) && !story.paragraphs[1].has(special::DATE));
        assert_eq!(story.paragraphs[1].marks(), Marks { headers: 1, footers: 0, notes: 1 });
        assert_eq!(before.paragraphs[1].marks(), Marks::default());

        story.delete(Position::new(1, 5), Position::new(1, 5 + text.len()));
        assert_eq!(copies(&story, &before), [true, false, true]);
        assert_eq!((&story, story.paragraphs[1].marks()), (&before, Marks::default()));
        // The same content is found under the same number, whichever copy it is.
        let state = std::hash::RandomState::new();
        let hash_of = |p: &Paragraph| std::hash::BuildHasher::hash_one(&state, p);
        assert_eq!(hash_of(&story.paragraphs[1]), hash_of(&before.paragraphs[1]));
    }

    /// Its table belongs to a paragraph: what changes in a cell is known of the paragraph.
    #[test]
    fn a_paragraphs_table_is_part_of_it() {
        let cell = CellRect { left: 0, top: 0, right: 100, bottom: 20 };
        let cell = Cell { rect: cell, format: CellFormat::default(), story: Story::default(), of_word: None };
        let rect = CellRect { left: 0, top: 0, right: 100, bottom: 20 };
        let format = CellFormat::default();
        let table = Table { rect, format, ruler: ParaFormat::default(), cells: vec![cell] };
        let mut p = Paragraph::new("", CharFormat::default(), ParaFormat::default());
        p.table_before = Some(Box::new(table));
        let before = p.clone();
        assert_eq!(p.table_marks().notes, 0);
        let story = &mut p.table_before.as_mut().expect("the table").cells[0].story;
        story.insert(Position::new(0, 0), &special::FOOTNOTE.to_string(), &CharFormat::default());
        assert_eq!((p.table_marks().notes, before.table_marks().notes), (1, 0));
        assert_ne!(p, before);
    }

    #[test]
    fn typing_and_runs() {
        let mut d = Story::default();
        let plain = CharFormat::default();
        let mut at = d.insert(Position::new(0, 0), "Alpha ", &plain);
        at = d.insert(at, "bravo", &bold());
        d.insert(at, " charlie.", &plain);
        let p = &d.paragraphs[0];
        assert_eq!(p.text(), "Alpha bravo charlie.");
        let lens: Vec<(usize, bool)> = p.runs().iter().map(|r| (r.len, r.format.bold)).collect();
        assert_eq!(lens, [(6, false), (5, true), (9, false)]);
        assert!(p.format_at(8).bold);
        assert!(p.format_at(11).bold, "typing after a bold word continues bold");
        assert!(!p.format_at(12).bold);
    }

    #[test]
    fn paragraphs_split_and_join() {
        let mut d = Story::default();
        let plain = CharFormat::default();
        d.insert(Position::new(0, 0), "Alpha\rBravo\rCharlie", &plain);
        assert_eq!(d.paragraphs.len(), 3);
        assert_eq!(d.text(), "Alpha\rBravo\rCharlie");
        d.paragraphs[1].format.left_margin = crate::units::Twips::inches(2);
        d.delete(Position::new(0, 3), Position::new(1, 2));
        assert_eq!(d.text(), "Alpavo\rCharlie");
        assert_eq!(d.paragraphs[0].format.left_margin, crate::units::Twips::inches(1));
    }

    #[test]
    fn formatting_a_range() {
        let mut d = Story::default();
        d.insert(Position::new(0, 0), "Alpha bravo charlie.", &CharFormat::default());
        d.paragraphs[0].change_format(6..11, |f| CharFormat { italic: true, ..f.clone() });
        let p = &d.paragraphs[0];
        let lens: Vec<(usize, bool)> = p.runs().iter().map(|r| (r.len, r.format.italic)).collect();
        assert_eq!(lens, [(6, false), (5, true), (9, false)]);
        let mut p2 = p.clone();
        p2.change_format(0..20, |f| CharFormat { italic: false, ..f.clone() });
        assert_eq!(p2.runs().len(), 1);
    }

    #[test]
    fn deleting_everything_keeps_the_format() {
        let mut p = Paragraph::new("bold", bold(), ParaFormat::default());
        p.delete(0..4);
        assert_eq!(p.text(), "");
        assert_eq!(p.runs().len(), 1);
        assert!(p.format_at(0).bold);
    }
}
