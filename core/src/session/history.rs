//! What Undo takes back and Redo does again. In WriteNow's habits that is one step, the last one, which one
//! menu item takes back and puts back (spec/editing.md); in today's there are many (docs/deviations.md).

use std::collections::{HashSet, VecDeque};
use std::sync::Arc;

use super::window::Seen;
use super::{Across, Clip, Part, Session, Stories, ViewKind};
use crate::document::{Document, Numbering, Paper, Paragraph, Story, shared};
use crate::layout::Metrics;
use crate::navigate::Selection;
use crate::of_word::WordFile;
use crate::style::{Style, StyleSheet};
use crate::units::Twips;

/// Whose habits a session has where those of WriteNow's time and of today differ (docs/deviations.md, "The
/// habits of today").
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Habits {
    #[default]
    WriteNow,
    Today,
}

/// How many steps are kept in today's habits, and how many bytes of what nothing but them still has.
const MOST_STEPS: usize = 1000;
const MOST_ROOM: usize = 64 << 20;

/// So many characters without a space between them are parted all the same: some languages write none.
const LONGEST_WORD: usize = 20;

/// Where the insertion point or the selection is, and what the window shows.
#[derive(Clone, Debug)]
pub(super) struct Spot {
    selection: Selection,
    across: Option<Across>,
    target: Part,
    view: ViewKind,
    /// The main text's selection, part and scroll while another view shows.
    main: (Selection, Part, f64),
    /// What more there is to the selection as long as it is this one: the session's `marked`, `tabled`,
    /// `framed` and `words`.
    more: [Option<Selection>; 4],
}

impl Spot {
    pub(super) fn place(&self) -> (Part, Selection) {
        (self.target, self.selection)
    }
}

/// All of the document that a step may change, and where the insertion point is: a step undone from
/// another story or view goes back to its own (T17, E11).
pub(super) struct Snapshot {
    /// The main text, and the story being edited if that is another one: its place among the others is
    /// empty then.
    text: Story,
    edited: Option<Story>,
    stories: Stories,
    spot: Spot,
    /// The header's and the footer's height, which follow what is typed in them (HB1 undone).
    bands: [Twips; 2],
    /// For a step that changes the styles, and for all in today's habits: them.
    pub(super) styles: Option<StyleSheet>,
    /// The same for Page Setup, which Revert changes too.
    pub(super) setup: Option<(Paper, Numbering)>,
    /// What the numbers and the links in the text go by, which Revert changes too.
    word: Option<Arc<WordFile>>,
    /// For Copy, a step too in WriteNow (US1 ncopy), and Cut: what was on the clipboard.
    pub(super) clipboard: Option<Option<Clip>>,
}

/// How many entries at the start and at the end of a list are those of the step above.
type Shared = (usize, usize);

struct Step {
    /// What the Edit menu calls it: "Typing", "Style Change", "Cut", "Paste".
    name: &'static str,
    /// What Undo exchanges the present state with: the one before the step, or, once undone, the one
    /// it was undone in (E2 clickredo, undomove).
    other: Snapshot,
    /// How far the window was scrolled when the step started, or when it was undone or redone
    /// last: ⌘Z scrolls back there (K5 undo, undostay, redo).
    scroll: f64,
    /// In today's habits: where the insertion point was at this end of the step, right after it, or right
    /// before it once it is undone. There it is again after Redo or Undo, wherever it went meanwhile.
    spot: Spot,
    /// What `other` leaves to the step above, of the text and of the headers, footers and notes.
    shared: Option<[Shared; 4]>,
    /// About how many bytes nothing but `other` still has.
    room: usize,
}

/// Steps, one on the other. The upper one has its whole document, the others only what the one above them
/// does not have.
#[derive(Default)]
struct Steps(VecDeque<Step>);

/// What is typed or deleted at one go: a key, or what an input method gives.
pub(super) struct Typed {
    deleting: bool,
    first: Option<char>,
    last: Option<char>,
    count: usize,
}

pub(super) struct History {
    /// How many steps are kept in each list, and how many bytes.
    pub(super) limits: (usize, usize),
    past: Steps,
    future: Steps,
    /// What could be redone before the last step began, which it still can if that changes nothing.
    given_up: Steps,
    /// What was typed or deleted last in the step going on, with the count of all of it.
    typed: Option<Typed>,
    /// Whether the last step is still there: it began, and was not found to change nothing.
    kept: bool,
}

/// Takes from the start and the end of a list what is the same in the one above it.
fn share<T: Clone, L: AsRef<[T]> + From<Vec<T>>>(
    list: &mut L,
    above: &[T],
    same: impl Fn(&T, &T) -> bool,
) -> Shared {
    let common = shared(list.as_ref(), above, same);
    *list = own(list.as_ref(), common).to_vec().into();
    common
}

/// Gives a list back what [`share`] took.
fn complete<T: Clone, L: AsRef<[T]> + From<Vec<T>>>(list: &mut L, above: &[T], (start, end): Shared) {
    *list = [&above[..start], list.as_ref(), &above[above.len() - end..]].concat().into();
}

/// What is left of a list without what it shares.
fn own<T>(list: &[T], (start, end): Shared) -> &[T] {
    &list[start..list.len() - end]
}

/// Whether nothing was changed in a story since the other was copied from it, or the other way round.
fn is_copy(a: &Story, b: &Story) -> bool {
    a.paragraphs.is_copy_of(&b.paragraphs)
        || a.paragraphs.len() == b.paragraphs.len() && a.shared_with(b).0 == a.paragraphs.len()
}

impl Snapshot {
    fn share(&mut self, above: &Snapshot) -> [Shared; 4] {
        if self.styles == above.styles {
            self.styles = None;
        }
        let (mine, other) = (&mut self.stories, &above.stories);
        [
            share(&mut self.text.paragraphs, &above.text.paragraphs, Paragraph::is_copy_of),
            share(&mut mine.headers, &other.headers, is_copy),
            share(&mut mine.footers, &other.footers, is_copy),
            share(&mut mine.footnotes, &other.footnotes, is_copy),
        ]
    }

    fn complete(&mut self, above: &Snapshot, [text, headers, footers, footnotes]: [Shared; 4]) {
        if self.styles.is_none() {
            self.styles.clone_from(&above.styles);
        }
        let (mine, other) = (&mut self.stories, &above.stories);
        complete(&mut self.text.paragraphs, &above.text.paragraphs, text);
        complete(&mut mine.headers, &other.headers, headers);
        complete(&mut mine.footers, &other.footers, footers);
        complete(&mut mine.footnotes, &other.footnotes, footnotes);
    }

    /// The paragraphs that are not in what it shares.
    fn own(&self, [text, headers, footers, footnotes]: [Shared; 4]) -> impl Iterator<Item = &Paragraph> {
        let s = &self.stories;
        let lists = [own(&s.headers, headers), own(&s.footers, footers), own(&s.footnotes, footnotes)];
        let stories = lists.into_iter().flatten().chain(&self.edited);
        stories.flat_map(|story| &story.paragraphs).chain(own(&self.text.paragraphs, text))
    }

    /// About how many bytes it has that the one above, with which it shares the rest, has not.
    fn room(&self, above: &Snapshot, shared: [Shared; 4]) -> usize {
        let mut known = HashSet::new();
        above.own(shared).for_each(|p| _ = p.room(&mut known));
        let styles = self.styles.as_ref().map_or(0, |s| s.0.len() * size_of::<Style>());
        styles + self.own([(0, 0); 4]).map(|p| p.room(&mut known)).sum::<usize>()
    }
}

impl Steps {
    fn push(&mut self, step: Step) {
        if let Some(below) = self.0.back_mut() {
            let shared = below.other.share(&step.other);
            below.room = below.other.room(&step.other, shared);
            below.shared = Some(shared);
        }
        self.0.push_back(step);
    }

    fn pop(&mut self) -> Option<Step> {
        let step = self.0.pop_back()?;
        if let Some(below) = self.0.back_mut()
            && let Some(shared) = below.shared.take()
        {
            below.other.complete(&step.other, shared);
            below.room = 0;
        }
        Some(step)
    }

    /// Forgets the oldest ones, as many as there are too many of.
    fn limit(&mut self, (count, room): (usize, usize)) {
        let mut all: usize = self.0.iter().map(|step| step.room).sum();
        while self.0.len() > count || (all > room && self.0.len() > 1) {
            all -= self.0.pop_front().map_or(0, |step| step.room);
        }
    }
}

impl Typed {
    pub(super) fn text(text: &str) -> Typed {
        let (first, last) = (text.chars().next(), text.chars().next_back());
        Typed { deleting: false, first, last, count: text.chars().count() }
    }

    /// The same in the place of a text that was there.
    pub(super) fn over(text: &str, there: &str) -> Typed {
        let typed = Typed::text(text);
        Typed { count: typed.count.saturating_sub(there.chars().count()), ..typed }
    }

    /// Delete with a character before the insertion point, or behind it; None for a selection.
    pub(super) fn deleted(c: Option<char>) -> Typed {
        Typed { deleting: true, first: c, last: c, count: c.map_or(LONGEST_WORD, |_| 1) }
    }

    /// Whether it is one step with what was typed before it: up to the end of the word and the spaces behind
    /// it (backwards, those before it). A return is one of its own. What makes the text no longer goes with
    /// everything: an accent that takes the place of its letter.
    fn goes_on(&self, before: &Typed) -> bool {
        let space = |c: Option<char>| c.is_none_or(char::is_whitespace);
        if !self.deleting && !before.deleting && (self.count == 0 || before.count == 0) {
            return true;
        }
        self.deleting == before.deleting
            && self.first != Some('\r')
            && (space(self.first) || !space(before.last))
            && before.count + self.count <= LONGEST_WORD
    }
}

impl Default for History {
    fn default() -> History {
        let steps = Steps::default;
        let limits = (MOST_STEPS, MOST_ROOM);
        History { limits, past: steps(), future: steps(), given_up: steps(), typed: None, kept: false }
    }
}

impl History {
    /// The names of the steps that Undo and Redo would take now.
    fn names(&self) -> [Option<&'static str>; 2] {
        [&self.past, &self.future].map(|steps| steps.0.back().map(|step| step.name))
    }

    /// Whether the last step has that name and is not undone.
    pub(super) fn last_is(&self, name: &str) -> bool {
        self.names()[0] == Some(name)
    }

    /// Whether there is no step but typing.
    pub(super) fn is_typing(&self) -> bool {
        self.names().iter().flatten().all(|&name| name == "Typing")
    }

    fn rename(&mut self, name: &'static str) {
        if let Some(step) = self.past.0.back_mut() {
            step.name = name;
        }
    }

    /// The state before the last step.
    pub(super) fn before(&mut self) -> Option<&mut Snapshot> {
        self.past.0.back_mut().map(|step| &mut step.other)
    }

    /// Whether the headers and the footers are others than before it.
    pub(super) fn bands_changed(&self, now: &Document) -> [bool; 2] {
        let before = self.past.0.back().map(|step| &step.other.stories);
        before.map_or([false; 2], |b| [b.headers != now.headers, b.footers != now.footers])
    }
}

impl<M: Metrics> Session<M> {
    pub fn habits(&self) -> Habits {
        self.habits
    }

    /// Another program's habits, at any time: the text, the selection and what the window shows stay. Of
    /// the steps, the one that Undo would take next stays too, or, if there is none, the one that Redo would;
    /// but a Copy is none in today's habits.
    pub fn set_habits(&mut self, habits: Habits) {
        if habits == self.habits {
            return;
        }
        self.habits = habits;
        self.end_typing();
        let History { mut past, mut future, .. } = std::mem::take(&mut self.history);
        let (past, future) = (past.pop(), future.pop());
        let future = future.filter(|_| past.is_none());
        let kept = |step: Option<Step>| {
            let mut step = step.filter(|step| habits == Habits::WriteNow || step.name != "Copy")?;
            // What a step of WriteNow's habits does not have it did not change.
            step.other.styles.get_or_insert_with(|| self.rest.styles.clone());
            step.other.setup.get_or_insert((self.paper, self.rest.numbering));
            step.other.clipboard = None;
            step.spot = self.spot();
            Some(step)
        };
        let [past, future] = [past, future].map(|step| Steps(kept(step).into_iter().collect()));
        self.history = History { past, future, ..History::default() };
    }

    pub(super) fn spot(&self) -> Spot {
        Spot {
            selection: self.selection,
            across: self.across,
            target: self.target,
            view: self.view_kind,
            main: (self.main_selection, self.main_part, self.main_scroll),
            more: [self.marked, self.tabled, self.framed, self.words],
        }
    }

    /// Goes there, in the document it was taken from.
    pub(super) fn go_to_spot(&mut self, spot: Spot) {
        self.retarget(spot.target);
        self.view_kind = spot.view;
        self.take_spot(spot);
    }

    fn take_spot(&mut self, spot: Spot) {
        (self.selection, self.across) = (spot.selection, spot.across);
        (self.main_selection, self.main_part, self.main_scroll) = spot.main;
        if self.habits == Habits::Today {
            [self.marked, self.tabled, self.framed, self.words] = spot.more;
        }
    }

    fn snapshot(&self) -> Snapshot {
        let (text, edited) = match self.target {
            Part::Body => (&self.story, None),
            _ => (&self.rest.body, Some(self.story.clone())),
        };
        Snapshot {
            text: text.clone(),
            edited,
            stories: Stories::of(&self.rest),
            spot: self.spot(),
            bands: [self.paper.header, self.paper.footer],
            styles: None,
            setup: None,
            word: self.rest.word.clone(),
            clipboard: None,
        }
    }

    /// Whether the document is still what it was then.
    fn is_as(&self, then: &Snapshot) -> bool {
        let (text, edited) = match self.target {
            Part::Body => (&self.story, None),
            _ => (&self.rest.body, Some(&self.story)),
        };
        self.target == then.spot.target
            && *text == then.text
            && edited == then.edited.as_ref()
            && then.stories.are_of(&self.rest)
            && then.bands == [self.paper.header, self.paper.footer]
            && then.styles.as_ref().is_none_or(|styles| *styles == self.rest.styles)
            && then.setup.is_none_or(|setup| setup == (self.paper, self.rest.numbering))
    }

    /// Starts an undoable step with what is there now as the state Undo goes back to.
    pub(super) fn begin(&mut self, name: &'static str) {
        // An alert still unanswered was about what the text was before.
        (self.alert, self.pending) = (None, None);
        self.spelling.before = None;
        let mut other = self.snapshot();
        let history = &mut self.history;
        (history.typed, history.given_up) = (None, std::mem::take(&mut history.future));
        if self.habits == Habits::WriteNow {
            history.past.0.clear();
        } else {
            other.styles = Some(self.rest.styles.clone());
            other.setup = Some((self.paper, self.rest.numbering));
        }
        let spot = other.spot.clone();
        history.past.push(Step { name, other, scroll: self.scroll, spot, shared: None, room: 0 });
        history.past.limit(history.limits);
        history.kept = true;
        self.typing_open = false;
        self.note_needs();
        self.note_seen();
    }

    /// Starts a step that changes the document's styles (ST8: Undo takes a new style away
    /// again, and gives an edited or deleted one and the text in it back).
    pub(super) fn begin_styles(&mut self, name: &'static str) {
        self.begin(name);
        if let Some(before) = self.history.before() {
            before.styles = Some(self.rest.styles.clone());
        }
    }

    /// Starts a Typing step unless the last step is one that typing may still continue: Typing, or a
    /// soft hyphen, page number or break just put in, which becomes part of it (US1 bhyphen, bpagenum,
    /// bbreak). In today's habits it goes on up to the end of a word.
    pub(super) fn begin_typing(&mut self, mut typed: Typed) {
        let before = self.history.typed.take().filter(|_| self.typing_open);
        match before {
            Some(before) if self.habits == Habits::WriteNow || typed.goes_on(&before) => {
                typed.count += before.count;
                typed.last = typed.last.or(before.last);
                self.history.rename("Typing");
            }
            _ => self.begin("Typing"),
        }
        self.history.typed = Some(typed);
        self.note_needs();
        self.note_seen();
    }

    /// What is typed next is a step of its own. Saving, a dialog, also when it is cancelled, and
    /// another window in front do that (US1 bsave, bcount, bsetup, bclip); what the shell does of
    /// these it has to tell.
    pub fn end_typing(&mut self) {
        self.typing_open = false;
    }

    /// Gives the step of what was just typed another name; typing goes on with it.
    pub(super) fn name_typed(&mut self, name: &'static str) {
        if self.typing_open && self.history.typed.is_some() {
            self.history.rename(name);
        }
    }

    /// The end of a step. In today's habits one that changed nothing is none, and what could be redone
    /// before it still can.
    pub(super) fn end_step(&mut self) {
        if self.habits == Habits::WriteNow || !self.history.kept {
            return;
        }
        let changed = !self.history.past.0.back().is_some_and(|step| self.is_as(&step.other));
        let spot = self.spot();
        let history = &mut self.history;
        if !changed {
            history.past.pop();
            history.future = std::mem::take(&mut history.given_up);
            (history.typed, history.kept) = (None, false);
        } else if let Some(step) = history.past.0.back_mut() {
            step.spot = spot;
        }
    }

    /// What the first item of the Edit menu says. With nothing to take back it is dimmed.
    pub fn undo_item(&self) -> String {
        let undone = |name: &str| self.habits == Habits::WriteNow && !name.is_empty();
        match self.history.names() {
            [Some(name), _] => format!("Undo {name}"),
            [None, Some(name)] if undone(name) => format!("Redo {name}"),
            _ if self.habits == Habits::Today => "Undo".to_owned(),
            _ => "Can't Undo".to_owned(),
        }
    }

    /// What the item for [`Self::redo`] says, which only today's habits have.
    pub fn redo_item(&self) -> String {
        match self.history.names()[1] {
            Some(name) if self.habits == Habits::Today => format!("Redo {name}"),
            None if self.habits == Habits::Today => "Redo".to_owned(),
            _ => "Can't Redo".to_owned(),
        }
    }

    /// How many steps Undo can take back and Redo can do again.
    pub fn steps(&self) -> [usize; 2] {
        [&self.history.past, &self.history.future].map(|steps| steps.0.len())
    }

    /// ⌘Z: takes the last step back, or, in WriteNow's habits, puts it back after it was undone. What there
    /// is now and what was then change places, the selection, the story and the view too: undoing typing
    /// leaves the insertion point where the typing started, undoing a cut or a replacement selects the text
    /// again, and redoing puts back the selection there was when it was undone (E2, T17, E11), in today's
    /// habits the one that the step left. Not while a style's dialog or the list of styles is open, as in
    /// WriteNow (ST1b): what they show may be gone then.
    pub fn undo(&mut self) {
        let again = self.habits == Habits::WriteNow && self.history.past.0.is_empty();
        self.exchange(again);
    }

    /// Does what was undone last again, in today's habits.
    pub fn redo(&mut self) {
        if self.habits == Habits::Today {
            self.exchange(true);
        }
    }

    fn exchange(&mut self, again: bool) {
        if self.style_dialog.is_some() || self.style_list.is_some() {
            return;
        }
        let history = &mut self.history;
        let steps = if again { &mut history.future } else { &mut history.past };
        let Some(mut step) = steps.pop() else { return };
        (self.alert, self.pending) = (None, None);
        self.spelling.before = None;
        let (today, view) = (self.habits == Habits::Today, self.view_kind);
        let spot = std::mem::replace(&mut step.spot, step.other.spot.clone());
        if today {
            self.go_to_spot(spot);
        }
        let seen = if self.view_kind == view { self.sees() } else { Seen::default() };
        let mut now = self.snapshot();
        now.styles = step.other.styles.is_some().then(|| self.rest.styles.clone());
        now.setup = step.other.setup.is_some().then_some((self.paper, self.rest.numbering));
        now.clipboard = step.other.clipboard.is_some().then(|| self.clipboard.clone());
        let then = std::mem::replace(&mut step.other, now);
        let scroll = std::mem::replace(&mut step.scroll, self.scroll);
        let history = &mut self.history;
        (history.typed, history.given_up, history.kept) = (None, Steps::default(), false);
        if again { &mut history.past } else { &mut history.future }.push(step);

        (self.target, self.view_kind) = (then.spot.target, then.spot.view);
        // What the palette's tools did to a table goes back with its text (T4c undo), and a
        // table inserted goes (T5 undoinsert).
        (self.story, self.rest.body) = match then.edited {
            Some(edited) => (edited, then.text),
            None => (then.text, Story::default()),
        };
        then.stories.put_in(&mut self.rest);
        self.take_spot(then.spot);
        [self.paper.header, self.paper.footer] = then.bands; // HB1 undone, ST9 undobody, PR1 undo
        self.rest.word = then.word;
        if let Some((paper, numbering)) = then.setup {
            if let Some(copied) = &mut self.copied_ruler {
                crate::ruler::reduce(copied, self.paper.ruler, paper.ruler);
            }
            (self.paper, self.metrics.fractional, self.rest.numbering) = (paper, paper.fractional, numbering);
        }
        if let Some(clipboard) = then.clipboard {
            self.clipboard = clipboard;
        }
        self.ruler = None; // R2 undotwo
        self.clicked = None;
        self.typing = None;
        self.typing_open = false;
        self.low = false;
        if let Some(styles) = then.styles {
            self.take_styles(styles);
        }
        let stays = self.view_kind == view;
        if !today || !stays {
            self.scroll = scroll;
        }
        if today {
            self.show_undone(if stays { seen } else { Seen::default() }, scroll);
        }
    }

    /// The styles as they were. What was copied in today's habits, where they may have been others many steps
    /// ago, keeps its look, but no number that is another style's or none's then.
    fn take_styles(&mut self, styles: StyleSheet) {
        let now = std::mem::replace(&mut self.rest.styles, styles);
        if now == self.rest.styles {
            return;
        }
        self.leave_copied_looks(&now);
        if self.habits == Habits::Today
            && let Some(clip) = &mut self.clipboard
        {
            clip.leave(&now);
        }
    }

    /// A copied ruler, or font, size and style, of when the styles were `now` keeps no number that is another
    /// style's or none's in those there are.
    pub(super) fn leave_copied_looks(&mut self, now: &StyleSheet) {
        let gone = |n: u8| {
            let [now, then] = [now.get(n), self.rest.styles.get(n)].map(|s| s.map(|s| (&s.name, s.kind)));
            now != then
        };
        if let Some(f) = self.copied_chars.as_mut().filter(|f| gone(f.style)) {
            f.style = 0;
        }
        if let Some(f) = self.copied_ruler.as_mut().filter(|f| gone(f.style)) {
            f.style = 0;
        }
    }
}
