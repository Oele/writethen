//! What a session works out and keeps until something in it changes: where every line of its stories is,
//! and the pages. Between two letters typed in a long document nearly all of it stays as it was.
//!
//! Nothing here is told of changes. What is kept stands beside what it was made of, and is asked for with
//! what there is now: if they are the same it is still right. That costs next to nothing, as an unchanged
//! paragraph is known by where it is ([`crate::document::Paragraph`]). [`Session::check_kept`] works
//! everything out anew and compares.

use std::cell::RefMut;
use std::collections::HashMap;
use std::sync::Arc;

use super::{Home, Part, Session};
use crate::clock::Clock;
use crate::document::{Numbering, Paper, Paragraph, Story, special};
use crate::layout::{Frame, Line, Metrics, Numbers, lay_out_in};
use crate::navigate::Layout;
use crate::print::StoryLines;
use crate::screen::PageView;
use crate::units::Twips;
use crate::view::{EVERYWHERE, Rect, ViewLine};
use crate::words::Language;

/// What the lines of a paragraph depend on besides the paragraph, the width and the numbers.
#[derive(Default, PartialEq)]
pub(super) struct Shows {
    pub auto_notes: bool,
    pub markers: bool,
    pub fractional: bool,
}

type Lines = Arc<Vec<Line>>;

/// The lines of a paragraph that shows these numbers.
type Numbered = (Numbers, Lines);

/// The heights of the lines of each note.
type Heights = Arc<Vec<Vec<f64>>>;

#[derive(Default)]
pub(super) struct Kept {
    shows: Shows,
    /// What the date and time in it are of.
    clock: (Clock, Language),
    /// The lines of paragraphs, by the width and whether page numbers are icons; of those that show numbers,
    /// with each set of them.
    lines: HashMap<(Twips, bool), HashMap<Paragraph, Vec<Numbered>>>,
    layouts: HashMap<Part, KeptLayout>,
    notes: Option<KeptNotes>,
    numbered: Option<KeptNumbered>,
    pages: Option<KeptPages>,
    cell: Option<KeptCell>,
}

/// A story, and where its lines are.
struct KeptLayout {
    story: Story,
    width: Twips,
    numbers: Numbers,
    layout: Arc<Layout>,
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
}

/// With how many sets of numbers the lines of one paragraph are kept, besides those in a layout.
const SETS: usize = 64;

/// Whether one of the layouts that are kept has these lines.
fn in_use((_, lines): &Numbered) -> bool {
    Arc::strong_count(lines) > 1
}

/// So many paragraphs' lines are kept that are in no layout now, and as many again as are: Undo and the
/// other view may want them back.
const SPARE: usize = 1_000;

impl Kept {
    /// The date or time that markers show is another: what has one goes.
    fn forget_dated(&mut self) {
        let dated = |p: &Paragraph| p.has(special::DATE) || p.has(special::TIME);
        let is_dated = |story: &Story| story.paragraphs.iter().any(dated);
        for lines in self.lines.values_mut() {
            lines.retain(|p, _| !dated(p));
        }
        self.layouts.retain(|_, kept| !is_dated(&kept.story));
        self.notes.take_if(|kept| kept.notes.iter().any(is_dated));
        // The pages are known by the layout they were made of.
    }

    /// Forgets the lines that are in none of the layouts kept, when they have become many.
    fn tidy(&mut self) {
        let count: usize = self.lines.values().map(HashMap::len).sum();
        let used: usize = self.layouts.values().map(|kept| kept.layout.paragraphs.len()).sum();
        if count <= SPARE + 3 * used {
            return;
        }
        for lines in self.lines.values_mut() {
            lines.retain(|_, sets| {
                sets.retain(in_use);
                !sets.is_empty()
            });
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
        if kept.clock != (self.clock, self.language) {
            kept.forget_dated();
            kept.clock = (self.clock, self.language);
        }
        if kept.shows != shows {
            *kept = Kept { shows, clock: (self.clock, self.language), ..Kept::default() };
        }
        kept
    }

    fn worked(&self, how: impl FnOnce(&mut Work)) {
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
            && there.story == *story
        {
            return there.layout.clone();
        }
        let page_icons = !part.in_main_text();
        let (date, time) = (&self.clock.date_text(self.language), &self.clock.time_text(self.language));
        let shown = &self.shown(page_icons, date, time);
        #[expect(clippy::mutable_key_type, reason = "a paragraph is equal, and has its hash, by its content")]
        let lines = kept.lines.entry((width, page_icons)).or_default();
        let mut broken = 0;
        let layout = Arc::new(Layout::of(story, width, numbers, |p, numbers| {
            let numbers = if Numbers::shown_by(p) { *numbers } else { Numbers::default() };
            let same = |laid: &&Numbered| laid.0 == numbers;
            if let Some((_, lines)) = lines.get(p).and_then(|sets| sets.iter().find(same)) {
                return lines.clone();
            }
            broken += 1;
            let new = Arc::new(lay_out_in(p, shown, &Frame::new(&p.format, width), &numbers));
            let sets = lines.entry(p.clone()).or_default();
            if sets.len() >= SETS {
                sets.retain(in_use);
            }
            sets.push((numbers, new.clone()));
            new
        }));
        self.worked(|work| (work.paragraphs, work.layouts) = (work.paragraphs + broken, work.layouts + 1));
        let now = KeptLayout { story: story.clone(), width, numbers, layout: layout.clone() };
        kept.layouts.insert(part, now);
        kept.tidy();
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
                Arc::new((0..count).map(of).collect::<Vec<_>>())
            }
        };
        let notes = (0..count).map(|i| self.now(Home::Footnote(i)).into_owned()).collect();
        self.kept().notes = Some(KeptNotes { notes, width, numbers, heights: heights.clone() });
        heights
    }

    /// The pages of the main text as it is laid out now.
    pub(super) fn pages(&self) -> Arc<PageView> {
        let (story, layout, notes) = (self.main_now(), self.layout_of(Part::Body), self.note_heights());
        if let Some(there) = &self.kept().pages
            && Arc::ptr_eq(&there.layout, &layout)
            && Arc::ptr_eq(&there.notes, &notes)
            && there.paper == self.paper
            && there.story == *story
        {
            return there.view.clone();
        }
        let view = Arc::new(PageView::of_layout(&story, &layout, &self.paper, &notes));
        self.worked(|work| work.pages += 1);
        let story = story.into_owned();
        self.kept().pages = Some(KeptPages { story, layout, notes, paper: self.paper, view: view.clone() });
        view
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
        check("fills", &part.fills, &all.fills, |(r, _)| seen(r));
        assert!(part.chosen.is_none() || part.chosen == all.chosen, "another picture is chosen");
        assert_eq!((part.selected, part.caret, &part.pages), (all.selected, all.caret, &all.pages));
        assert!((part.decorations, part.bars) == (all.decorations, all.bars));
    }

    /// Works out anew what is kept, and panics if it is something else: then a change was missed. What a
    /// session shows is looked at so in debug builds and by the example `wnmonkey`.
    pub fn check_kept(&self) {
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
        self.work.set(before.1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::{Document, special};
    use crate::format::CharFormat;
    use crate::print::Home;

    struct Even;

    impl Metrics for Even {
        fn advance(&self, _: &CharFormat, _: char) -> f64 {
            7.0
        }
    }

    /// So many paragraphs of a few lines, each fifth with a note, and the insertion point in the middle.
    fn long(paragraphs: usize) -> Session<Even> {
        let text = "Alpha bravo charlie delta echo foxtrot golf hotel india juliet kilo lima. ".repeat(4);
        let mut doc = Document::from_text(&vec![text; paragraphs].join("\r"), false);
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

    /// What `act` makes the session work out, up to and with the view, which has the lines of two pages.
    fn work(session: &mut Session<Even>, act: impl FnOnce(&mut Session<Even>)) -> [usize; 3] {
        let before = session.work();
        act(session);
        let shown = session.window_view().lines.len();
        assert!((20..=130).contains(&shown), "{shown} lines");
        let after = session.work();
        [after.paragraphs - before.paragraphs, after.layouts - before.layouts, after.pages - before.pages]
    }

    /// Counted, not timed: what a key takes does not grow with the document. The numbers are paragraphs
    /// broken into lines, stories put together and times the pages were made.
    #[test]
    fn a_key_takes_as_much_in_a_long_document() {
        for paragraphs in [30, 900] {
            let s = &mut long(paragraphs);
            let key = |key: &'static str| move |s: &mut Session<Even>| s.key(key).expect("a key");
            assert_eq!(work(s, |s| s.type_text("n")), [1, 1, 1], "a letter in {paragraphs}");
            assert_eq!(work(s, |s| s.type_text("n")), [1, 1, 1], "another");
            assert_eq!(work(s, key("Return")), [2, 1, 1], "Return");
            assert_eq!(work(s, key("BackSpace")), [0, 1, 1], "back: the lines are still there");
            assert_eq!(work(s, key("Right")), [0, 0, 0], "an arrow");
            assert_eq!(work(s, |s| s.scrolled(700.0)), [0, 0, 0], "scrolling");
            assert_eq!(work(s, |s| s.click_view(200.0, 300.0, 1)), [0, 0, 0], "a click");
            assert_eq!(work(s, key("alt+z")), [0, 1, 1], "Undo: as it was before typing");
            assert_eq!(work(s, key("alt+a")), [0, 0, 0], "Select All");
        }
    }

    /// Each minute the clock goes on, which is nothing to a text without a date or time.
    #[test]
    fn the_clock_changes_what_shows_it() {
        let s = &mut long(900);
        let minute = |minute| move |s: &mut Session<Even>| s.clock.minute = minute;
        assert_eq!(work(s, minute(1)), [0, 0, 0]);
        s.type_text(&special::TIME.to_string());
        s.rest.footnotes[7].paragraphs[0].insert(2, &special::DATE.to_string(), &CharFormat::default());
        s.window_view();
        assert_eq!(work(s, minute(2)), [1, 1, 1]);
        s.check_kept();
        assert_eq!(work(s, |s| s.clock.day += 9), [1, 1, 1], "two digits");
        s.check_kept();
    }

    /// A long document's lines are not kept in every form they ever had.
    #[test]
    fn lines_do_not_pile_up() {
        let s = &mut long(900);
        s.key("alt+a").expect("a key");
        for size in 9..30 {
            s.size(size);
            s.window_view();
        }
        let count: usize = s.kept.borrow().lines.values().map(HashMap::len).sum();
        assert!(count <= SPARE + 4 * 1_000, "{count}");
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
