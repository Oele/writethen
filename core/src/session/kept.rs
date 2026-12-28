//! What a session works out and keeps until something in it changes: where every line of its stories is,
//! and the pages. Between two letters typed in a long document nearly all of it stays as it was.
//!
//! Nothing here is told of changes. What is kept stands beside what it was made of, and is asked for with
//! what there is now: if they are the same it is still right. That costs next to nothing, as an unchanged
//! paragraph is known by where it is ([`crate::document::Paragraph`]). [`Session::check_kept`] works
//! everything out anew and compares.

use std::cell::RefMut;
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Weak};

use super::{Home, Part, Session};
use crate::clock::Clock;
use crate::document::{Document, Numbering, Paper, Paragraph, Story, special};
use crate::layout::{Frame, Line, Metrics, Numbers, lay_out_in};
use crate::navigate::Layout;
use crate::place::WindowPlace;
use crate::print::StoryLines;
use crate::screen::{PageView, on_same_pages};
use crate::units::Twips;
use crate::view::{EVERYWHERE, Rect, ViewLine};
use crate::wn_write::{self, KnownHeights, ToWrite};
use crate::words::Language;

/// What the lines of a paragraph depend on besides the paragraph, the width and the numbers.
#[derive(Default, PartialEq)]
pub(super) struct Shows {
    pub auto_notes: bool,
    pub markers: bool,
    pub fractional: bool,
}

type Lines = Arc<Vec<Line>>;

/// The width that lines were made for, and whether page numbers are icons in them.
type Form = (Twips, bool);

/// The lines of a paragraph that shows these numbers, as long as a layout or [`Kept::spare`] has them.
type Numbered = (Numbers, Weak<Vec<Line>>);

/// The heights of the lines of each note.
type Heights = Arc<Vec<Vec<f64>>>;

#[derive(Default)]
pub(super) struct Kept {
    shows: Shows,
    /// What the date and time in it are of.
    clock: (Clock, Language),
    /// The lines of paragraphs; of those that show numbers, with each set of them.
    lines: HashMap<Form, HashMap<Paragraph, Vec<Numbered>>>,
    /// Those that are in no layout now, the last one gone at the end, and about how many bytes they have: Undo
    /// and the other view may want them back.
    spare: VecDeque<(Form, Paragraph, Lines)>,
    spare_room: usize,
    layouts: HashMap<Part, KeptLayout>,
    notes: Option<KeptNotes>,
    numbered: Option<KeptNumbered>,
    pages: Option<KeptPages>,
    cell: Option<KeptCell>,
    file: Option<KeptFile>,
}

/// A story, and where its lines are.
struct KeptLayout {
    story: Story,
    width: Twips,
    numbers: Numbers,
    layout: Arc<Layout>,
    /// Whether it shows a date or time that is over.
    dated: bool,
}

struct KeptNotes {
    notes: Vec<Story>,
    width: Twips,
    /// What the first one shows.
    numbers: Numbers,
    heights: Heights,
}

/// The main text's layout with the numbers of its pages in it, made of the one without.
struct KeptNumbered {
    layout: Arc<Layout>,
    notes: Heights,
    paper: Paper,
    numbering: Numbering,
    numbered: Arc<Layout>,
}

/// A story with the cell being edited in its place.
struct KeptCell {
    /// What the story has besides, and the cell's own text.
    around: Story,
    text: Story,
    target: Part,
    now: Story,
}

/// The heights that the last file or copy got, which are not always those of the window's lines.
struct KeptFile {
    body: Story,
    notes: Vec<Story>,
    width: Twips,
    fractional: bool,
    /// What the first paragraph shows.
    numbers: Numbers,
    heights: (Vec<f64>, Vec<f64>),
}

struct KeptPages {
    /// For what is no part of the layout: breaks, and what is kept on one page.
    story: Story,
    layout: Arc<Layout>,
    notes: Heights,
    paper: Paper,
    view: Arc<PageView>,
}

/// How much was worked out anew since the session began, for tests: a letter in a long document takes as much
/// as one in a short one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Work {
    /// Paragraphs broken into lines.
    pub paragraphs: usize,
    /// Stories whose lines were put below each other.
    pub layouts: usize,
    /// Times the lines went on their pages.
    pub pages: usize,
    /// Paragraphs looked at for that and to show the window: the others are only passed on.
    pub looked: usize,
}

/// So many bytes of lines are kept that are in no layout now: twice those of a book of 500 pages.
const MOST_SPARE: usize = 32 << 20;

/// About how many bytes the lines of a paragraph take, with its text, which may be only theirs by now.
fn room(paragraph: &Paragraph, lines: &[Line]) -> usize {
    let line = |line: &Line| size_of::<Line>() + line.edges.len() * size_of::<f64>();
    paragraph.text().len() + lines.iter().map(line).sum::<usize>()
}

impl KeptFile {
    /// The heights of what is as it was.
    fn known(&self, body: &Story, notes: &[Story]) -> KnownHeights {
        let (start, end) = body.shared_with(&self.body);
        let (count, before) = (body.paragraphs.len(), self.body.paragraphs.len());
        // Those after a new note show other numbers.
        let numbered = notes.len() == self.notes.len();
        let height = |(i, p): (usize, &Paragraph)| {
            let same = i < start || i + end >= count && (numbered || !Numbers::shown_by(p));
            same.then(|| self.heights.0[if i < start { i } else { i + before - count }])
        };
        let note = |(note, (before, height)): (&Story, (&Story, &f64))| (note == before).then_some(*height);
        let mut of_notes: Vec<_> =
            notes.iter().zip(self.notes.iter().zip(&self.heights.1)).map(note).collect();
        of_notes.resize(notes.len(), None);
        KnownHeights { body: body.paragraphs.iter().enumerate().map(height).collect(), notes: of_notes }
    }
}

impl Kept {
    /// The date or time that markers show is another: what has one goes.
    fn forget_dated(&mut self) {
        let dated = |p: &Paragraph| p.has(special::DATE) || p.has(special::TIME);
        let is_dated = |story: &Story| story.paragraphs.iter().any(dated);
        for kept in self.layouts.values_mut() {
            kept.dated |= is_dated(&kept.story);
        }
        self.spare.retain(|(_, p, _)| !dated(p));
        self.spare_room = self.spare.iter().map(|(_, p, lines)| room(p, lines)).sum();
        for lines in self.lines.values_mut() {
            lines.retain(|p, sets| {
                sets.retain(|(_, lines)| lines.strong_count() > 0);
                !dated(p) && !sets.is_empty()
            });
        }
        self.notes.take_if(|kept| kept.notes.iter().any(is_dated));
        // The pages are known by the layout they were made of.
    }

    /// Keeps the lines of a layout that are not in the one that takes its place, and forgets the oldest of
    /// those when they have become many.
    fn spare(&mut self, form: Form, gone: &KeptLayout, now: &KeptLayout) {
        let (start, end) = gone.story.shared_with(&now.story);
        let count = gone.layout.paragraphs.len();
        for (p, lines) in gone.layout.paragraphs.iter().enumerate() {
            let same = if p < start {
                Some(p)
            } else {
                (p + end >= count).then(|| p + now.layout.paragraphs.len() - count)
            };
            if same.is_none_or(|same| !Arc::ptr_eq(lines, &now.layout.paragraphs[same])) {
                let paragraph = &gone.story.paragraphs[p];
                self.spare_room += room(paragraph, lines);
                self.spare.push_back((form, paragraph.clone(), lines.clone()));
            }
        }
        while self.spare_room > MOST_SPARE
            && let Some((form, paragraph, lines)) = self.spare.pop_front()
        {
            self.spare_room -= room(&paragraph, &lines);
            drop(lines);
            #[expect(
                clippy::mutable_key_type,
                reason = "a paragraph is equal, and has its hash, by its content"
            )]
            let known = self.lines.entry(form).or_default();
            if let Some(sets) = known.get_mut(&paragraph) {
                sets.retain(|(_, lines)| lines.strong_count() > 0);
                if sets.is_empty() {
                    known.remove(&paragraph);
                }
            }
        }
    }
}

impl<M: Metrics> Session<M> {
    /// What is kept, nothing if it was made with Show Markers the other way.
    fn kept(&self) -> RefMut<'_, Kept> {
        let shows = Shows {
            auto_notes: self.rest.numbering.auto_notes,
            markers: self.show_markers,
            fractional: self.metrics.fractional,
        };
        let mut kept = self.kept.borrow_mut();
        if kept.clock != (self.clock(), self.language()) {
            kept.forget_dated();
            kept.clock = (self.clock(), self.language());
        }
        if kept.shows != shows {
            let file = kept.file.take();
            *kept = Kept { shows, clock: (self.clock(), self.language()), file, ..Kept::default() };
        }
        kept
    }

    pub(super) fn worked(&self, how: impl FnOnce(&mut Work)) {
        let mut work = self.work.get();
        how(&mut work);
        self.work.set(work);
    }

    /// How much was worked out anew since the session began.
    pub fn work(&self) -> Work {
        self.work.get()
    }

    /// Where the lines of a story are. Only paragraphs that were not there before are broken into lines.
    pub(super) fn kept_layout(
        &self,
        part: Part,
        story: &Story,
        width: Twips,
        numbers: Numbers,
    ) -> Arc<Layout> {
        let mut kept = self.kept();
        let kept = &mut *kept;
        if let Some(there) = kept.layouts.get(&part)
            && (there.width, there.numbers) == (width, numbers)
            && !there.dated
            && there.story == *story
        {
            return there.layout.clone();
        }
        let form = (width, !part.in_main_text());
        let (date, time) =
            (&self.clock().date_text(self.language()), &self.clock().time_text(self.language()));
        let shown = &self.shown(form.1, date, time);
        #[expect(clippy::mutable_key_type, reason = "a paragraph is equal, and has its hash, by its content")]
        let lines = kept.lines.entry(form).or_default();
        let (mut looked, mut broken) = (0, 0);
        let made = kept.layouts.get(&part).filter(|there| there.width == width && !there.dated);
        let made = made.map(|there| (&*there.layout, &there.story, there.numbers));
        let layout = Arc::new(Layout::of(story, width, numbers, made, |p, numbers| {
            let numbers = if Numbers::shown_by(p) { *numbers } else { Numbers::default() };
            looked += 1;
            let same = |laid: &Numbered| laid.1.upgrade().filter(|_| laid.0 == numbers);
            if let Some(lines) = lines.get(p).and_then(|sets| sets.iter().find_map(same)) {
                return lines;
            }
            broken += 1;
            let new = Arc::new(lay_out_in(p, shown, &Frame::new(&p.format, width), &numbers));
            lines.entry(p.clone()).or_default().push((numbers, Arc::downgrade(&new)));
            new
        }));
        self.worked(|work| {
            (work.paragraphs, work.layouts) = (work.paragraphs + broken, work.layouts + 1);
            work.looked += looked;
        });
        let now = KeptLayout { story: story.clone(), width, numbers, layout: layout.clone(), dated: false };
        if let Some(gone) = kept.layouts.remove(&part) {
            kept.spare((gone.width, form.1), &gone, &now);
        }
        kept.layouts.insert(part, now);
        layout
    }

    /// The main text's `layout` with page numbers as `number` puts them in.
    pub(super) fn kept_numbered(
        &self,
        layout: Arc<Layout>,
        number: impl FnOnce(&Layout, &[Vec<f64>]) -> Layout,
    ) -> Arc<Layout> {
        let notes = self.note_heights();
        let (paper, numbering) = (self.paper, self.rest.numbering);
        if let Some(there) = &self.kept().numbered
            && Arc::ptr_eq(&there.layout, &layout)
            && Arc::ptr_eq(&there.notes, &notes)
            && (there.paper, there.numbering) == (paper, numbering)
        {
            return there.numbered.clone();
        }
        let numbered = Arc::new(number(&layout, &notes));
        self.worked(|work| work.pages += 1);
        self.kept().numbered =
            Some(KeptNumbered { layout, notes, paper, numbering, numbered: numbered.clone() });
        numbered
    }

    /// The heights of the notes' lines, as they are on a page.
    fn note_heights(&self) -> Heights {
        let count = self.rest.footnotes.len();
        let (width, numbers) = (self.paper.column_width(), Numbers::of(&self.rest.numbering));
        let same = |there: &KeptNotes, i: usize| {
            there.width == width
                && there.numbers == numbers
                && there.notes.get(i).is_some_and(|note| *note == *self.now(Home::Footnote(i)))
        };
        let before = self.kept().notes.take();
        let heights = match &before {
            Some(there) if there.notes.len() == count && (0..count).all(|i| same(there, i)) => {
                let heights = there.heights.clone();
                self.kept().notes = before;
                return heights;
            }
            _ => {
                let doc = self.document();
                let anew = |i| StoryLines::note(i, &doc, &self.metrics).heights();
                let of = |i| match &before {
                    Some(there) if same(there, i) => there.heights[i].clone(),
                    _ => anew(i),
                };
                let heights: Vec<_> = (0..count).map(of).collect();
                match &before {
                    // The pages are known by them.
                    Some(there) if *there.heights == heights => there.heights.clone(),
                    _ => Arc::new(heights),
                }
            }
        };
        let notes = (0..count).map(|i| self.now(Home::Footnote(i)).into_owned()).collect();
        self.kept().notes = Some(KeptNotes { notes, width, numbers, heights: heights.clone() });
        heights
    }

    /// The document as WriteNow 4 saves it, with the window at `place`.
    pub fn saved(&self, place: &WindowPlace) -> Vec<u8> {
        let mut doc = self.document();
        wn_write::fit_rows(&mut doc, &self.metrics);
        self.write_of(doc, place).bytes()
    }

    /// The same, of which only this part needs the session: in a long document it is the small one.
    pub fn to_write(&self, place: &WindowPlace) -> ToWrite {
        self.write_of(self.document(), place)
    }

    fn write_of(&self, doc: Document, place: &WindowPlace) -> ToWrite {
        let (width, fractional, numbers) = (doc.paper.width, doc.paper.fractional, wn_write::numbers(&doc));
        let last = self.kept().file.take();
        let last =
            last.filter(|last| (last.width, last.fractional, last.numbers) == (width, fractional, numbers));
        let (body, notes) = (doc.body.clone(), doc.footnotes.clone());
        let made = ToWrite::new(doc, &self.metrics, place, &self.known_heights(&body, &notes, last.as_ref()));
        let (of_body, of_notes) = made.heights();
        let heights = (of_body.to_vec(), of_notes.to_vec());
        self.kept().file = Some(KeptFile { body, notes, width, fractional, numbers, heights });
        made
    }

    /// The heights a file has, as far as the window's lines or those of the `last` file have the same. A file goes by
    /// the paper's width and has no markers in it, what shows the date or time may be as wide as it was when it was
    /// made, and in a file a page number is that of the first page.
    fn known_heights(&self, body: &Story, notes: &[Story], last: Option<&KeptFile>) -> KnownHeights {
        let mut known = match last {
            None => KnownHeights { body: vec![None; body.paragraphs.len()], notes: vec![None; notes.len()] },
            Some(last) => last.known(body, notes),
        };
        if self.show_markers
            || !self.rest.numbering.auto_notes
            || self.paper.column_width() != self.paper.width
        {
            return known;
        }
        let other = [special::DATE, special::TIME, special::PAGE_NUMBER];
        let same = |p: &Paragraph| !other.iter().any(|&c| p.has(c));
        let layout = self.layout_of(Part::Body);
        for (i, _) in body.paragraphs.iter().enumerate().filter(|(_, p)| same(p)) {
            known.body[i] = Some(layout.height_of(i));
        }
        // The page has the room round a note's paragraphs too, and in a list of its own its tables.
        for (i, heights) in self.note_heights().iter().enumerate() {
            if !notes[i].has_rooms()
                && notes[i].paragraphs.iter().all(|p| same(p) && p.table_before.is_none())
            {
                known.notes[i] = Some(heights.iter().sum());
            }
        }
        known
    }

    /// The pages of the main text as it is laid out now.
    pub(super) fn pages(&self) -> Arc<PageView> {
        let (story, layout, notes) = (self.main_now(), self.layout_of(Part::Body), self.note_heights());
        let before = self.kept().pages.take();
        let before = before.filter(|there| Arc::ptr_eq(&there.notes, &notes) && there.paper == self.paper);
        let view = match before {
            Some(there) if Arc::ptr_eq(&there.layout, &layout) && there.story == *story => {
                let view = there.view.clone();
                self.kept().pages = Some(there);
                return view;
            }
            // A letter in a line moves no other line.
            Some(there) if self.on_same_pages((&story, &layout), &there) => there.view,
            _ => {
                self.worked(|work| work.pages += 1);
                Arc::new(PageView::of_layout(&story, &layout, &self.paper, &notes))
            }
        };
        let story = story.into_owned();
        self.kept().pages = Some(KeptPages { story, layout, notes, paper: self.paper, view: view.clone() });
        view
    }

    /// Whether a story's lines go on their pages as those that are there did.
    fn on_same_pages(&self, now: (&Story, &Layout), there: &KeptPages) -> bool {
        let mut looked = 0;
        let same = on_same_pages(now, (&there.story, &there.layout), there.notes.len(), &mut looked);
        self.worked(|work| work.looked += looked);
        same
    }

    /// The story `around` with what is typed in one of its cells now, as `make` puts it there.
    pub(super) fn kept_cell(&self, around: &Story, make: impl FnOnce() -> Story) -> Story {
        let (text, target) = (&self.story, self.target);
        if let Some(there) = &self.kept().cell
            && there.target == target
            && there.text == *text
            && there.around == *around
        {
            return there.now.clone();
        }
        let now = make();
        let (around, text) = (around.clone(), text.clone());
        self.kept().cell = Some(KeptCell { around, text, target, now: now.clone() });
        now
    }

    /// The view for the window has all that shows there of the whole view, and nothing else.
    fn check_window(&self) {
        let window = self.scroll..self.scroll + self.window_height;
        let (part, all) = (self.view_of(&window), self.view_of(&EVERYWHERE));
        fn check<T: PartialEq>(what: &str, part: &[T], all: &[T], seen: impl Fn(&T) -> bool) {
            let mut part = part.iter().peekable();
            for one in all {
                let there = part.next_if(|&next| next == one).is_some();
                assert!(there || !seen(one), "the window lacks {what}");
            }
            assert!(part.next().is_none(), "the window has other {what}");
        }
        let seen = |r: &Rect| r.y < window.end && r.y + r.height > window.start;
        let line = |l: &ViewLine| l.top < window.end && l.top + l.height > window.start;
        check("lines", &part.lines, &all.lines, line);
        check("highlight", &part.highlight, &all.highlight, seen);
        check("rules", &part.rules, &all.rules, seen);
        check("dotted lines", &part.dotted, &all.dotted, seen);
        check("columns' lines", &part.columns, &all.columns, seen);
        check("fills", &part.fills, &all.fills, |(r, _)| seen(r));
        assert!(part.chosen.is_none() || part.chosen == all.chosen, "another picture is chosen");
        assert_eq!((part.selected, part.caret, &part.pages), (all.selected, all.caret, &all.pages));
        assert!((part.decorations, part.bars) == (all.decorations, all.bars));
    }

    /// Works out anew what is kept, and panics if it is something else: then a change was missed. What a
    /// session shows is looked at so in debug builds and by the example `wnmonkey`.
    pub fn check_kept(&self) {
        let looked = self.work.get().looked;
        self.check_window();
        let parts = || {
            let mut parts = self.view_parts();
            parts.extend([Part::Body, self.target]);
            parts
        };
        let all = || {
            let layouts: Vec<_> = parts().into_iter().map(|part| (part, self.layout_of(part))).collect();
            (self.document(), layouts, self.note_heights(), self.pages())
        };
        let kept = all();
        let before = (self.kept.take(), self.work.get());
        let anew = all();
        assert!(kept.0 == anew.0, "the document is another");
        for ((part, kept), (_, anew)) in kept.1.iter().zip(&anew.1) {
            assert!(kept == anew, "the lines of {part:?} are others");
        }
        assert!(kept.2 == anew.2, "the notes have other heights");
        assert!(kept.3 == anew.3, "the pages are others");
        let doc = &kept.0;
        let stories = [&doc.headers, &doc.footers, &doc.footnotes].into_iter().flatten().chain([&doc.body]);
        let known = stories.flat_map(|story| &story.paragraphs).all(Paragraph::is_as_known);
        assert!(known, "a paragraph was changed and it is not known");
        *self.kept.borrow_mut() = before.0;
        self.work.set(Work { looked, ..before.1 });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::{Document, special};
    use crate::format::{CharFormat, ParaFormat};
    use crate::print::Home;
    use crate::session::{Habits, ViewKind};

    struct Even;

    impl Metrics for Even {
        fn advance(&self, _: &CharFormat, _: char) -> f64 {
            7.0
        }
    }

    /// So many paragraphs of a few lines, each fifth with a note, and the insertion point in the middle.
    fn long(paragraphs: usize) -> Session<Even> {
        let text = "Alpha bravo charlie delta echo foxtrot golf hotel india juliet kilo lima. ".repeat(4);
        let text: Vec<String> = (0..paragraphs).map(|n| format!("{n} {text}")).collect();
        let mut doc = Document::from_text(&text.join("\r"), false);
        for p in doc.body.paragraphs.iter_mut().step_by(5) {
            p.insert(5, &special::FOOTNOTE.to_string(), &CharFormat::default());
            doc.footnotes.push(Document::from_text("Note", false).body);
        }
        let mut session = Session::open(doc, Even);
        session.click_view(200.0, 300.0, 1);
        session.release();
        for _ in 0..paragraphs / 2 {
            session.key("super+Down").expect("a key");
        }
        session.window_view();
        session
    }

    /// What `act` makes the session work out, up to and with the view, which has the lines of two pages, and what
    /// a screen reader gets.
    fn work(session: &mut Session<Even>, act: impl FnOnce(&mut Session<Even>)) -> [usize; 3] {
        let before = session.work();
        act(session);
        let shown = session.window_view().lines.len();
        assert!((20..=130).contains(&shown), "{shown} lines");
        session.reading();
        let after = session.work();
        [after.paragraphs - before.paragraphs, after.layouts - before.layouts, after.pages - before.pages]
    }

    /// Counted, not timed: what a key takes does not grow with the document. The numbers are paragraphs
    /// broken into lines, stories put together and times the pages were made. No more paragraphs are looked at
    /// than are on the pages in the window, a few times.
    #[test]
    fn a_key_takes_as_much_in_a_long_document() {
        let work = |s: &mut Session<Even>, act: &dyn Fn(&mut Session<Even>)| {
            let before = s.work().looked;
            let worked = work(s, act);
            let looked = s.work().looked - before;
            assert!(looked <= 80, "{looked} paragraphs were looked at");
            worked
        };
        let habits = [Habits::WriteNow, Habits::Today];
        for (paragraphs, habits) in [30, 900].into_iter().flat_map(|n| habits.map(|habits| (n, habits))) {
            let s = &mut long(paragraphs);
            s.set_habits(habits);
            let key = |key: &'static str| move |s: &mut Session<Even>| s.key(key).expect("a key");
            assert_eq!(work(s, &|s| s.type_text("n")), [1, 1, 0], "a letter in {paragraphs}");
            assert_eq!(work(s, &|s| s.type_text("n")), [1, 1, 0], "another");
            assert_eq!(work(s, &|s| s.type_text(&"n".repeat(60))), [1, 1, 1], "a line more");
            assert_eq!(work(s, &key("Return")), [2, 1, 1], "Return");
            assert_eq!(work(s, &key("BackSpace")), [0, 1, 1], "back: the lines are still there");
            assert_eq!(work(s, &key("Right")), [0, 0, 0], "an arrow");
            assert_eq!(work(s, &|s| s.scrolled(700.0)), [0, 0, 0], "scrolling");
            assert_eq!(work(s, &|s| s.click_view(200.0, 300.0, 1)), [0, 0, 0], "a click");
            assert_eq!(work(s, &key("alt+z")), [0, 1, 1], "Undo: as it was before typing");
            assert_eq!(work(s, &key("alt+a")), [0, 0, 0], "Select All");
        }
    }

    /// The Footnote View has all the notes one below the other: those out of the window are only passed on.
    #[test]
    fn a_letter_takes_as_much_among_many_notes() {
        let habits = [Habits::WriteNow, Habits::Today];
        for (paragraphs, habits) in [30, 900].into_iter().flat_map(|n| habits.map(|habits| (n, habits))) {
            let s = &mut long(paragraphs);
            s.set_habits(habits);
            s.show(ViewKind::Footnotes);
            s.window_view();
            let before = s.work();
            s.type_text("n");
            assert!(s.window_view().caret.is_some());
            let after = s.work();
            let work = [
                after.paragraphs - before.paragraphs,
                after.layouts - before.layouts,
                after.pages - before.pages,
            ];
            let looked = after.looked - before.looked;
            assert!(work == [1, 1, 0] && looked <= 60, "{work:?}, {looked} looked at of {paragraphs}");
        }
    }

    /// Counts how often a character's width is asked for: that is what breaking lines takes.
    #[derive(Default)]
    struct Asked(std::cell::Cell<usize>);

    impl Metrics for Asked {
        fn advance(&self, f: &CharFormat, _: char) -> f64 {
            self.0.set(self.0.get() + 1);
            f64::from(f.size) / 2.0
        }
    }

    /// A copy against a crash is made while somebody types: the lines are there already.
    #[test]
    fn saving_breaks_no_lines() {
        let mut s = Session::open(long(200).document(), Asked::default());
        s.insert_table_with(1, 3, 2);
        s.key("Return").expect("the dialog's OK");
        s.pages();
        let saved = |s: &Session<Asked>, what: &str| {
            let asked = || s.metrics().metrics.0.replace(0);
            let place = s.place();
            asked();
            let bytes = s.saved(&place);
            let took = asked();
            assert!(bytes == wn_write::write_at(&s.document(), s.metrics(), &place), "{what}");
            (took, asked())
        };
        let (took, all) = saved(&s, "as it is");
        assert!(took < 2_000 && all > 60_000, "{took} of {all}");
        s.type_text(&special::DATE.to_string());
        s.rest.footnotes[7].paragraphs[0].insert(2, &special::TIME.to_string(), &CharFormat::default());
        s.rest.footnotes[8].paragraphs[0].format.room.above = Twips::points(9);
        assert!(saved(&s, "with a date, a time and room above a note").0 < 2_000);
        // The window's lines are others with markers, and those of the last file do.
        s.toggle_markers();
        assert!(saved(&s, "with markers").0 < 2_000);
        s.type_text("n");
        assert!(saved(&s, "and a letter").0 < 4_000);
        s.insert_footnote();
        s.type_text("A note");
        s.insert_table_with(1, 2, 2);
        s.key("Return").expect("the dialog's OK");
        // Those after it show other numbers.
        let (took, all) = saved(&s, "and a note with a table");
        assert!(took < all / 2, "{took} of {all}");
        s.undo();
        saved(&s, "without the table");
        s.toggle_markers();
        let mut setup = s.page_setup();
        setup.paper.columns = 2;
        assert!(s.set_page_setup(setup));
        saved(&s, "in two columns");
        s.type_text("n");
        assert!(saved(&s, "and a letter").0 < 4_000);
        s.rest.numbering.auto_notes = false;
        saved(&s, "without numbers");
    }

    /// A file's rulers are in whole points, a Word document's need not be: what just fits in a cell with 2.5 points
    /// on each side takes a line more with 3, and the row is as high as that in the file. On the screen it stays.
    #[test]
    fn a_file_has_rows_as_high_as_its_rulers_ask_for() {
        let mut s = Session::open(Document::from_text("Text", false), Asked::default());
        s.insert_table_with(1, 1, 1);
        s.key("Return").expect("the dialog's OK");
        let mut doc = s.document();
        let table = |doc: &Document| {
            let tables = doc.body.paragraphs.iter().find_map(|p| p.table_before.as_deref());
            tables.expect("a table").clone()
        };
        let place = doc.body.paragraphs.iter().position(|p| p.table_before.is_some()).unwrap();
        let rows = |side: i32| {
            let mut t = table(&s.document());
            let size = CharFormat { size: 10, ..CharFormat::default() };
            let ruler = ParaFormat {
                left_margin: Twips(side),
                first_line: Twips(side),
                right_margin: Twips(side),
                ..ParaFormat::default()
            };
            // Twelve characters of 5 points.
            t.cells[0].story = Story::new(vec![Paragraph::new("nnnnnn nnnnn", size, ruler)]);
            t.cells[0].rect.right = t.cells[0].rect.left + 65 + 2 * crate::table::INSET as i16;
            t.rect.right = t.cells[0].rect.right;
            t.cells[0].rect.bottom = t.cells[0].rect.top + 2;
            crate::table::refit(&mut t, &Asked::default(), &[]);
            t
        };
        let (exact, whole) = (rows(50), rows(60));
        assert!(whole.rect.bottom > exact.rect.bottom, "a line more");
        doc.body.paragraphs[place].table_before = Some(Box::new(exact.clone()));
        let s = Session::open(doc, Asked::default());
        let back = crate::wn::read(&s.saved(&s.place())).unwrap();
        assert_eq!(table(&back).rect, whole.rect);
        assert_eq!(table(&s.document()).rect, exact.rect);
    }

    /// From the thousandth on a note's number is wider than the room that a line keeps for one.
    #[test]
    fn a_file_has_the_heights_that_long_numbers_give() {
        let text: Vec<String> = (60..120).map(|n| "n ".repeat(n)[..n].to_owned()).collect();
        let mut doc = Document::from_text(&text.join("\r"), false);
        for p in &mut doc.body.paragraphs {
            let end = p.text().len();
            p.insert(end, &special::FOOTNOTE.to_string(), &CharFormat::default());
            doc.footnotes.push(Document::from_text("Note", false).body);
        }
        let mut heights = |first| {
            doc.numbering.first_note = first;
            let s = Session::open(doc.clone(), Even);
            let bytes = s.saved(&s.place());
            assert!(bytes == wn_write::write_at(&s.document(), s.metrics(), &s.place()), "from {first} on");
            crate::wn::main_text_heights(&bytes).unwrap()
        };
        assert_eq!(heights(1), heights(900));
        assert_ne!(heights(1), heights(1000));
    }

    /// Each minute the clock goes on, which is nothing to a text without a date or time.
    #[test]
    fn the_clock_changes_what_shows_it() {
        let s = &mut long(900);
        let minute = |minute| {
            move |s: &mut Session<Even>| {
                s.set_clock(Clock { minute, ..s.clock() });
            }
        };
        assert_eq!(work(s, minute(1)), [0, 0, 0]);
        s.type_text(&special::TIME.to_string());
        s.rest.footnotes[7].paragraphs[0].insert(2, &special::DATE.to_string(), &CharFormat::default());
        s.window_view();
        assert_eq!(work(s, minute(2)), [1, 1, 1]);
        s.check_kept();
        assert_eq!(
            work(s, |s| {
                s.set_clock(Clock { day: s.clock().day + 9, ..s.clock() });
            }),
            [1, 1, 1],
            "two digits"
        );
        s.check_kept();
    }

    /// A long document's lines are not kept in every form they ever had, and those that were there last are.
    #[test]
    fn lines_do_not_pile_up() {
        let s = &mut long(900);
        s.set_habits(crate::session::Habits::Today);
        s.key("alt+a").expect("a key");
        for size in 9..60 {
            s.size(size);
            s.pages();
        }
        let kept = s.kept.borrow();
        let spare: usize = kept.spare.iter().map(|(_, paragraph, lines)| room(paragraph, lines)).sum();
        assert_eq!(spare, kept.spare_room);
        assert!((MOST_SPARE / 2..=MOST_SPARE).contains(&spare), "{spare}");
        let known: usize = kept.lines.values().map(HashMap::len).sum();
        assert_eq!(known, kept.spare.len() + 900);
        drop(kept);
        let before = s.work();
        s.undo();
        s.pages();
        assert_eq!(s.work().paragraphs, before.paragraphs, "Undo breaks no lines");
    }

    /// Nor are those of one very long paragraph for each letter.
    #[test]
    fn one_long_paragraph_does_not_pile_up() {
        let mut s = Session::open(Document::from_text(&"Alpha bravo ".repeat(20_000), false), Even);
        for _ in 0..40 {
            s.type_text("n");
        }
        let kept = s.kept.borrow();
        assert!(kept.spare_room <= MOST_SPARE && kept.spare.len() < 20, "{}", kept.spare.len());
    }

    /// What is kept must go when anything it is made of does, and not only the text: these change nothing else.
    #[test]
    fn what_changes_without_the_text() {
        let s = &mut long(60);
        let body = s.layout();
        s.toggle_markers();
        assert!(*s.layout() != *body, "a marker has a width of its own");
        s.toggle_markers();
        s.check_kept();
        let pages = s.page_view().pages.len();
        let mut setup = s.page_setup();
        setup.paper.header = Twips::inches(4);
        setup.paper.fixed_bands = true;
        assert!(s.set_page_setup(setup));
        assert!(s.page_view().pages.len() > pages);
        s.check_kept();
        s.show(super::super::ViewKind::Footnotes);
        assert!(matches!(s.target.home(), Home::Footnote(_)));
        s.type_text("A longer note ".repeat(90).as_str());
        s.show(super::super::ViewKind::Document);
        s.check_kept();
        assert_eq!(s.pages().pages.len(), s.page_view().pages.len());
    }
}
