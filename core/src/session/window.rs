//! What part of the pages the window shows: how it follows the insertion point, and the keys
//! that move by what is in it (spec/screen.md, "Scrolling"; K4, K5).

use super::{Habits, Home, Part, Session, ViewKind};
use crate::document::Position;
use crate::layout::Metrics;
use crate::navigate::{Move, Selection};

/// What a page up or down leaves in the window of what it showed.
const OVERLAP: f64 = 20.0;

/// In today's habits what is left free beyond a line that had to be brought into the window: half of it, but no more
/// than this. So a line below the last one never fits in there, and while lines are typed the text goes up by one each
/// time, with the insertion point at the same height; with a whole line free it would go by two every second time.
const ROOM: f64 = 8.0;

/// A stretch of the view: a line's top and bottom.
type Span = (f64, f64);

/// What of the selection was in the window before a step.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Seen {
    /// Some of the line that it starts on.
    start: bool,
    /// Anything between its ends.
    any: bool,
}

impl<M: Metrics> Session<M> {
    /// How tall all pages are, or all headers, footers or notes in their view.
    fn view_end(&self) -> f64 {
        if self.view_kind == ViewKind::Document {
            let pages = self.pages();
            pages.pages.len() as f64 * (pages.page_height + crate::screen::BAND)
        } else {
            self.stack().1.end
        }
    }

    /// How far the window can be scrolled. What a shell shows above the first page it shows below the last as well.
    fn scroll_end(&self) -> f64 {
        let below = if self.above > 0.0 && self.view_kind == ViewKind::Document {
            self.above - crate::screen::BAND
        } else {
            self.above
        };
        (self.view_end() + below - self.window_height).max(0.0)
    }

    /// How much of the pages the window shows, wherever it is scrolled to.
    fn height(&self) -> f64 {
        (self.window_height - self.above).max(0.0)
    }

    /// Where the window ends in the view.
    fn bottom(&self) -> f64 {
        let above =
            if self.scroll > 0.0 { 0.0 } else { self.over.map_or(self.above, |over| over.min(self.above)) };
        self.scroll + (self.window_height - above).max(0.0)
    }

    /// Scrolls the window to have `y` at its top, as far as the pages go.
    pub fn scroll_to(&mut self, y: f64) {
        self.low = false;
        (self.scroll, self.over) = (y.min(self.scroll_end()).max(0.0), None);
    }

    /// The window was scrolled by its scroll bar, as shells tell: less than 0 is within what they show above the
    /// first page.
    pub fn scrolled(&mut self, y: f64) {
        self.over = (y < 0.0).then_some(-y);
        if y != self.scroll {
            (self.scroll, self.low) = (y.max(0.0), false);
        }
    }

    /// Page Up and Page Down: only the window moves (K4, K5).
    fn scroll_page(&mut self, down: bool) {
        let page = self.height() - OVERLAP;
        self.scroll_to(self.scroll + if down { page } else { -page });
    }

    /// Home, End, Page Up and Page Down. Whether the key is one of them.
    pub(super) fn scroll_key(&mut self, key: &str) -> bool {
        match key {
            "Home" => self.scroll_to(0.0),
            "End" => self.scroll_to(f64::INFINITY),
            "Prior" | "Page_Up" => self.scroll_page(false),
            "Next" | "Page_Down" => self.scroll_page(true),
            _ => return false,
        }
        true
    }

    /// The number View ▸ Go to Page… proposes, as pages are numbered on paper (V10 gotoshown): that of
    /// the page after the one at the window's top (K5 gotoself); on the last page its own (assumed).
    pub fn next_page(&self) -> usize {
        let pages = &self.pages().pages;
        pages.partition_point(|&top| top <= self.scroll).min(pages.len() - 1) + self.first_page()
    }

    /// Go to Page…: the top of the page with the number `n` comes to the window's top, and the insertion
    /// point stays (V1, K5 goto; V10 goto6). A number below the first page's goes to that (goto2), one
    /// past the last page's to the last (assumed).
    pub fn go_to_page(&mut self, n: usize) {
        self.show_page(n.saturating_sub(self.first_page()));
    }

    /// The `n`th page, from 0, whatever its number, at the window's top: Print Preview's third tool (V9).
    pub fn show_page(&mut self, n: usize) {
        if self.view_kind == ViewKind::Document {
            let view = self.pages();
            self.scroll_to(view.pages[n.min(view.pages.len() - 1)]);
        }
    }

    fn first_page(&self) -> usize {
        self.rest.numbering.first_page.into()
    }

    /// View ▸ Go to Selection: the insertion point or the start of the selection shows, as before
    /// typing.
    pub fn go_to_selection(&mut self) {
        self.reveal(self.selection.start());
    }

    /// The page, counted from 0, that the insertion point or the start of the selection is on (V9
    /// at3: Print Preview opens with it). Outside the document view the first (assumed).
    pub fn selection_page(&self) -> usize {
        if self.view_kind != ViewKind::Document {
            return 0;
        }
        let top = self.line_span(self.selection.start()).0;
        self.pages().pages.partition_point(|&page| page <= top).saturating_sub(1)
    }

    /// The line `at` is on, in the view.
    fn line_span(&self, at: Position) -> Span {
        self.span_of(self.target, at.paragraph, self.line_shown(at))
    }

    /// The line on which a place shows.
    pub(super) fn line_shown(&self, at: Position) -> usize {
        let is_end = at == self.selection.active && self.at_line_end();
        self.layout().line_of(at) - usize::from(is_end)
    }

    /// A line of a story or a cell, in the view.
    fn span_of(&self, part: Part, paragraph: usize, line: usize) -> Span {
        let layout = self.layout_of(part);
        let line = &layout.paragraphs[paragraph][line];
        let home = part.home();
        let y = self.down_in_story(part, layout.tops[paragraph] + line.top);
        let top = if home == Home::Body {
            self.pages().place(y).1
        } else {
            let (parts, stack) = self.stack();
            let story = parts.iter().position(|&p| p == home.into());
            story.map_or(0.0, |k| stack.tops[k]) + y
        };
        (top, top + line.height)
    }

    /// How far down in its story a point of a cell's text lies.
    fn down_in_story(&self, part: Part, y: f64) -> f64 {
        y + match part {
            Part::Cell(home, p, c) => {
                let story = self.now(home);
                let table = story.paragraphs[p].table_before.as_deref().expect("a table");
                let cell = f64::from(table.cells[c].rect.top) + crate::table::INSET;
                self.layout_of(home.into()).table_top(p, table) + cell
            }
            _ => 0.0,
        }
    }

    /// Before a key moves the insertion point or types, and after any other step: when the line
    /// `at` is on is not whole in the window, the window scrolls until the line starts a quarter
    /// of its height down, or ends there when it was below the window. After ⌘↓ the line at the
    /// window's bottom counts as above it. In today's habits a line that shows in part comes in as after an arrow.
    pub(super) fn reveal(&mut self, at: Position) {
        let today = self.habits == Habits::Today;
        let (top, bottom) = if today { self.text_span(at) } else { self.line_span(at) };
        if today && self.meets((top, bottom)) {
            self.follow(at);
        } else if top < self.scroll || self.low && !today {
            self.scroll_to(top - self.quarter());
        } else if bottom > self.bottom() {
            self.scroll_to(bottom - self.quarter());
        }
    }

    /// The line with the insertion point a quarter of the window down, wherever it was.
    pub(super) fn show_from_quarter(&mut self) {
        let (top, _) = self.line_span(self.selection.start());
        self.scroll_to(top - self.quarter());
    }

    fn quarter(&self) -> f64 {
        (self.height() / 4.0).floor()
    }

    /// Scrolls as little as shows the whole line the insertion point is on: after an arrow and
    /// a click.
    pub(super) fn show_line(&mut self) {
        if self.habits == Habits::Today {
            return self.follow(self.selection.active);
        }
        let (top, bottom) = self.line_span(self.selection.active);
        if top < self.scroll {
            self.scroll_to(top);
        } else if bottom > self.bottom() {
            self.scroll_to(bottom - self.window_height);
        }
    }

    /// Today's habits: the text stands still for as long as the line `at` is on is whole in the window. Else it goes
    /// up or down by as little as shows it, with a little room beyond it.
    fn follow(&mut self, at: Position) {
        let (top, bottom) = self.text_span(at);
        let high = bottom - top;
        let room = ROOM.min(high / 2.0).min((self.height() - high) / 2.0).max(0.0);
        if top < self.scroll {
            self.scroll_to(top - room);
        } else if bottom > self.bottom() {
            // At the start the shell may show something above the first page, which then goes first.
            self.scroll_to((bottom + room - self.window_height).max(1.0));
        }
    }

    /// The line `at` is on, in the view; of one that is higher than the window, as with a large picture in it, as much
    /// as the window has room for, round where its letters stand.
    fn text_span(&self, at: Position) -> Span {
        let (top, bottom) = self.line_span(at);
        let height = self.height();
        if bottom - top <= height {
            return (top, bottom);
        }
        let line = &self.layout().paragraphs[at.paragraph][self.line_shown(at)];
        let end = bottom.min(top + line.baseline + height / 4.0).max(top + height);
        (end - height, end)
    }

    /// Whether some of a stretch of the view is in the window.
    fn meets(&self, (top, bottom): Span) -> bool {
        top < self.bottom() && bottom > self.scroll
    }

    /// Whether all of the line `at` is on is.
    fn has(&self, at: Position) -> bool {
        let (top, bottom) = self.text_span(at);
        top >= self.scroll && bottom <= self.bottom()
    }

    /// From the top of the selection's first line to the bottom of its last. In columns the last one may be higher up.
    fn selected_span(&self) -> Span {
        let [from, to] = [self.selection.start(), self.selection.end()].map(|at| self.line_span(at));
        (from.0.min(to.0), from.1.max(to.1))
    }

    /// Before a step: what of the selection is in the window. WriteNow does not ask.
    pub(super) fn note_seen(&mut self) {
        if self.habits == Habits::Today {
            self.seen = self.sees();
        }
    }

    /// What of the selection is in the window.
    pub(super) fn sees(&self) -> Seen {
        let start = self.meets(self.text_span(self.selection.start()));
        Seen { start, any: start || self.meets(self.selected_span()) }
    }

    /// After a step that is no typing: the insertion point or the start of the selection is to be seen. In today's
    /// habits the window follows what was in it, and stays where some of a selection shows.
    pub(super) fn show_step(&mut self) {
        let start = self.selection.start();
        if self.habits == Habits::WriteNow {
            return self.reveal(start);
        }
        self.stay_on_pages();
        let (top, bottom) = self.selected_span();
        if self.selection.is_empty() {
            if self.seen.start { self.follow(start) } else { self.reveal(start) }
        } else if bottom - top > self.height() && self.meets((top, bottom)) || self.has(self.selection.active)
        {
        } else if self.seen.any {
            self.follow(self.selection.active);
        } else {
            self.reveal(start);
        }
    }

    /// After Undo and Redo in today's habits, with `seen` in the window of where the step was made: the window follows
    /// as after any other step. But what is out of sight, or so far off that nothing of what was seen stays, is shown
    /// from where the window was `then`.
    pub(super) fn show_undone(&mut self, seen: Seen, then: f64) {
        self.stay_on_pages();
        let at = self.selection.start();
        let (top, bottom) = self.text_span(at);
        let off = (self.scroll - top).max(bottom - self.bottom());
        if !seen.any && !self.meets(self.selected_span()) || off > self.height() {
            self.scroll_to(then);
        }
        self.seen = seen;
        self.show_step();
    }

    /// Where the document got shorter, the window goes no further than its end. A shell's own end may be a dot off.
    fn stay_on_pages(&mut self) {
        if self.scroll > self.scroll_end() + 1.0 {
            self.scroll_to(self.scroll);
        }
    }

    /// A drag with the mouse at `y`, above or below the window: the window scrolls on, to the pages'
    /// own top and end (M4 scroll, scrollup; not from within its last row, scrollnear). WriteNow
    /// goes as fast as the machine; the shells call this twenty times a second.
    pub(super) fn follow_pointer(&mut self, y: f64) {
        const STEP: f64 = 36.0;
        if self.scaling.is_some() || self.column.is_some() {
        } else if y < self.scroll {
            self.scroll_to(self.scroll - STEP);
        } else if y >= self.bottom() {
            self.scroll_to(self.scroll + STEP);
        }
    }

    /// Before typing or deleting: where the insertion point then is in the window, and how far
    /// that is scrolled.
    pub(super) fn place_in_window(&mut self) -> (f64, f64) {
        let at = self.selection.start();
        self.reveal(at);
        (self.line_span(at).0 - self.scroll, self.scroll)
    }

    /// After typing or deleting: the text moves and the insertion point stays at its height in
    /// the window, except that it goes down until it is a third of the window down. When it comes to
    /// a line of 27 points or more, the window stays as long as that line shows whole (K8). In today's habits
    /// the text stands still instead, for as long as that line is in the window.
    pub(super) fn keep_place(&mut self, (before, scroll): (f64, f64)) {
        const TALL: f64 = 27.0;
        const NEAR: f64 = 4.0; // K8: 0 (x27) and 3 (x33) pixels are, 5 (x61) are not
        if self.habits == Habits::Today {
            self.scroll = scroll;
            self.stay_on_pages();
            return self.follow(self.selection.active);
        }
        let (top, bottom) = self.line_span(self.selection.active);
        let third = (self.height() / 3.0).floor();
        let now = top - scroll;
        let below = self.window_height - (bottom - scroll);
        let stays = bottom - top >= TALL && now >= 0.0 && below >= 0.0;
        let place = match stays {
            true => now,
            false if now > before && bottom - top < TALL => before.max(now.min(third)),
            false => before,
        };
        self.scroll_to(top - place);
        self.low = stays && below < NEAR;
    }

    /// ⌘↑ and ⌘↓, but in a table's cell: to the first or the last line that shows in the window, which
    /// then shows whole. From that line itself, one window further, and on by as much while only white
    /// shows (T20 dragpage, dragcolumn). In the other views the line may be in another header or note (SA2
    /// top, bottom, shiftbottom).
    pub(super) fn move_to_edge(&mut self, down: bool, extend: bool) {
        let mv = if down { Move::Bottom } else { Move::Top };
        let from = if extend { self.selection.active } else { self.selection.leave(mv) };
        let layout = self.layout();
        let on = (self.target.home(), from.paragraph, layout.line_of(from));
        let mut to = self.edge_line(down);
        if to == Some(on) {
            self.scroll_page(down);
            to = self.edge_line(down);
        }
        while to.is_none() {
            let before = self.scroll;
            self.scroll_page(down);
            if self.scroll == before {
                break;
            }
            to = self.edge_line(down);
        }
        // Nothing but white up to the pages' end: the text's own.
        let to = to.unwrap_or_else(|| self.text_edge(down));
        let x = self.selection.goal_x.unwrap_or_else(|| layout.x_of(from));
        let active = if to != on {
            self.layout_of(to.0.into()).nearest(to.1, to.2, x)
        } else if down {
            // Already on the text's last line, ⌘↓ goes to its end, and ⌘↑ to its start (S1).
            Position::new(to.1, self.story.paragraphs[to.1].text().len())
        } else {
            Position::new(0, 0)
        };
        let active = (to.0, active);
        self.select_over(if extend { self.anchor() } else { active }, active, Some(x));
        self.show_line();
        self.low = down && self.line_span(self.selection.active).1 == self.scroll + self.window_height;
    }

    /// The insertion point goes as far up or down as Page Up and Page Down scroll, keeping the horizontal
    /// position, and the window with it; over white further on, to the first line that comes. On the text's
    /// first or last line it goes to the text's start or end. With `extend` a selection in a cell stays in
    /// it, and one in the text goes over tables.
    pub(super) fn go_a_page(&mut self, down: bool, extend: bool) {
        let page = (self.height() - OVERLAP).max(OVERLAP);
        let page = if down { page } else { -page };
        let layout = self.layout();
        let from = self.selection.active;
        let own = (self.target, from.paragraph, layout.line_of(from));
        let x = self.selection.goal_x.unwrap_or_else(|| layout.x_of(from));
        let (top, bottom) = self.line_span(from);
        let in_cell = extend && self.table().is_some();
        let line = &layout.paragraphs[own.1][own.2];
        let to = if in_cell {
            let (p, l) = layout.line_at(layout.tops[own.1] + line.top + line.height / 2.0 + page);
            Some((own.0, p, l, x))
        } else {
            // A point of the page's column that the line is in.
            let column = if self.view_kind == ViewKind::Document {
                let down = self.down_in_story(own.0, layout.tops[own.1] + line.top);
                self.pages().place(down).0 + 1.0
            } else {
                0.0
            };
            let x = x + self.left_of_text();
            let further = |&(part, p, l, _): &(Part, usize, usize, f64)| {
                let there = self.span_of(part, p, l).0;
                if down { there > top } else { there < top }
            };
            let mut y = (top + bottom) / 2.0 + page;
            let mut to = None;
            while to.is_none() && (0.0..self.view_end()).contains(&y) {
                to = self.line_in_view((column, y), x, !extend).filter(further);
                y += page;
            }
            to
        };
        let (part, p, l, x) = to.unwrap_or_else(|| {
            let (home, p, l) = self.text_edge(down);
            (home.into(), p, l, x + self.left_of_text())
        });
        let there = self.layout_of(part);
        let at = match (part, p, l) == own {
            false => there.nearest(p, l, x),
            true if down => self.story.end(),
            true => Position::new(0, 0),
        };
        if in_cell {
            self.select(Selection { active: at, goal_x: Some(x), ..self.selection });
        } else if let Part::Cell(..) = part {
            self.retarget(part);
            self.choose_cell();
            self.select(Selection { anchor: at, active: at, goal_x: Some(x) });
        } else {
            let at = (part.home(), at);
            self.select_over(if extend { self.anchor() } else { at }, at, Some(x));
        }
        self.scroll_to(self.scroll + self.line_span(self.selection.active).0 - top);
        self.show_line();
    }

    /// How far right the text being edited starts in its story: in a table's cell.
    fn left_of_text(&self) -> f64 {
        let (Part::Cell(home, _, c), Some(table)) = (self.target, self.table()) else { return 0.0 };
        let left = table.left(self.width_of(home.into()).as_points());
        left + f64::from(table.cells[c].rect.left) + crate::table::INSET
    }

    /// The line at a point of the view, for headers and notes at its height only, and `x`, from the left of
    /// the story, as counted in the text the line is in: a table's cell, with `cells`, or the story. None on
    /// a page without text.
    fn line_in_view(
        &self,
        (column, y): (f64, f64),
        x: f64,
        cells: bool,
    ) -> Option<(Part, usize, usize, f64)> {
        let (home, down) = if self.view_kind == ViewKind::Document {
            (Home::Body, self.pages().line_near(column, y)?)
        } else {
            let (part, down) = self.stories_at(y)?;
            (part.home(), down)
        };
        let cell = if cells { self.cell_at(home, x, down) } else { None };
        let (part, x, down) = match cell {
            Some((p, c, x, down)) => (Part::Cell(home, p, c), x, down),
            None => (home.into(), x, down),
        };
        let (p, l) = self.layout_of(part).line_at(down);
        Some((part, p, l, x))
    }

    /// To the start or the end of all that the view has, in today's habits.
    pub(super) fn go_to_end(&mut self, last: bool, extend: bool) {
        let homes = self.homes_of(self.view_kind);
        let home = homes[if last { homes.len() - 1 } else { 0 }];
        let end = self.now(home).end();
        let at = (home, if last { end } else { Position::new(0, 0) });
        self.select_over(if extend { self.anchor() } else { at }, at, None);
        self.show_line();
    }

    /// The view's first or last line: its story, paragraph and number.
    fn text_edge(&self, last: bool) -> (Home, usize, usize) {
        let homes = self.homes_of(self.view_kind);
        let home = homes[if last { homes.len() - 1 } else { 0 }];
        let layout = self.layout_of(home.into());
        let p = layout.paragraphs.len() - 1;
        if last { (home, p, layout.paragraphs[p].len() - 1) } else { (home, 0, 0) }
    }

    /// The first or last line of which something shows in the window: its story, paragraph and number.
    fn edge_line(&self, last: bool) -> Option<(Home, usize, usize)> {
        let pages = (self.view_kind == ViewKind::Document).then(|| self.pages());
        let homes = self.homes_of(self.view_kind);
        let tops = if pages.is_some() { vec![0.0] } else { self.stack().1.tops };
        let mut found = None;
        for (&home, story_top) in homes.iter().zip(tops) {
            let layout = self.layout_of(home.into());
            for (p, l) in (0..layout.paragraphs.len())
                .flat_map(|p| (0..layout.paragraphs[p].len()).map(move |l| (p, l)))
            {
                let line = &layout.paragraphs[p][l];
                let y = layout.tops[p] + line.top;
                let top = pages.as_ref().map_or(story_top + y, |pages| pages.place(y).1);
                if self.meets((top, top + line.height)) {
                    if !last {
                        return Some((home, p, l));
                    }
                    found = Some((home, p, l));
                }
            }
        }
        found
    }
}

/// Whether a move goes to the window's bottom line (⌘↓) or its top one (⌘↑).
pub(super) fn to_edge(mv: Move) -> Option<bool> {
    match mv {
        Move::Top => Some(false),
        Move::Bottom => Some(true),
        _ => None,
    }
}
