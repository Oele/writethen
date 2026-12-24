//! What part of the pages the window shows: how it follows the insertion point, and the keys
//! that move by what is in it (spec/screen.md, "Scrolling"; K4, K5).

use super::{Part, Session, ViewKind};
use crate::document::Position;
use crate::layout::Metrics;
use crate::navigate::{Move, Selection};

/// What a page up or down leaves in the window of what it showed.
const OVERLAP: f64 = 20.0;

/// A stretch of the view: a line's top and bottom.
type Span = (f64, f64);

impl<M: Metrics> Session<M> {
    /// How far the window can be scrolled.
    fn scroll_end(&self) -> f64 {
        let height = if self.view_kind == ViewKind::Document {
            let pages = self.page_view();
            pages.pages.len() as f64 * (pages.page_height + crate::screen::BAND)
        } else {
            self.view().pages.iter().map(|r| r.y + r.height).fold(0.0, f64::max)
        };
        (height - self.window_height).max(0.0)
    }

    /// Scrolls the window to have `y` at its top, as far as the pages go.
    pub fn scroll_to(&mut self, y: f64) {
        self.low = false;
        self.scroll = y.min(self.scroll_end()).max(0.0);
    }

    /// The window was scrolled by its scroll bar, as shells tell.
    pub fn scrolled(&mut self, y: f64) {
        if y != self.scroll {
            (self.scroll, self.low) = (y.max(0.0), false);
        }
    }

    /// Page Up and Page Down: only the window moves (K4, K5).
    fn scroll_page(&mut self, down: bool) {
        let page = self.window_height - OVERLAP;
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

    /// The number View ▸ Go to Page… proposes, counted from 1: that of the page after the one at
    /// the window's top (K5 gotoself); on the last page its own (assumed).
    pub fn next_page(&self) -> usize {
        let pages = self.page_view().pages;
        (pages.partition_point(|&top| top <= self.scroll) + 1).min(pages.len())
    }

    /// Go to Page…: page `n`'s top comes to the window's top, and the insertion point stays (V1,
    /// K5 goto). A number past the last page goes to that (assumed).
    pub fn go_to_page(&mut self, n: usize) {
        if self.view_kind == ViewKind::Document {
            let pages = self.page_view().pages;
            self.scroll_to(pages[n.clamp(1, pages.len()) - 1]);
        }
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
        self.page_view().pages.partition_point(|&page| page <= top).saturating_sub(1)
    }

    /// The line `at` is on, in the view.
    fn line_span(&self, at: Position) -> Span {
        let layout = self.layout();
        let line = &layout.paragraphs[at.paragraph][layout.line_of(at)];
        let y = layout.tops[at.paragraph] + line.top;
        let top = match self.target {
            Part::Body => self.page_view().place(y).1,
            Part::Cell(p, c) => {
                let main = self.main_now();
                let body = self.layout_of(Part::Body);
                let table = main.paragraphs[p].table_before.as_deref().expect("a table");
                let cell = f64::from(table.cells[c].rect.top) + crate::table::INSET;
                self.page_view().place(body.tops[p] - table.height() + cell + y).1
            }
            _ => {
                let (parts, stack) = self.stack();
                let story = parts.iter().position(|&p| p == self.target);
                story.map_or(0.0, |k| stack.tops[k]) + y
            }
        };
        (top, top + line.height)
    }

    /// Before a key moves the insertion point or types, and after any other step: when the line
    /// `at` is on is not whole in the window, the window scrolls until the line starts a quarter
    /// of its height down, or ends there when it was below the window. After ⌘↓ the line at the
    /// window's bottom counts as above it.
    pub(super) fn reveal(&mut self, at: Position) {
        let (top, bottom) = self.line_span(at);
        let quarter = (self.window_height / 4.0).floor();
        if top < self.scroll || self.low {
            self.scroll_to(top - quarter);
        } else if bottom > self.scroll + self.window_height {
            self.scroll_to(bottom - quarter);
        }
    }

    /// Scrolls as little as shows the whole line the insertion point is on: after an arrow and
    /// a click.
    pub(super) fn show_line(&mut self) {
        let (top, bottom) = self.line_span(self.selection.active);
        if top < self.scroll {
            self.scroll_to(top);
        } else if bottom > self.scroll + self.window_height {
            self.scroll_to(bottom - self.window_height);
        }
    }

    /// A drag with the mouse at `y`, above or below the window: the window scrolls on, to the pages'
    /// own top and end (M4 scroll, scrollup; not from within its last row, scrollnear). WriteNow
    /// goes as fast as the machine; the shells call this twenty times a second.
    pub(super) fn follow_pointer(&mut self, y: f64) {
        const STEP: f64 = 36.0;
        if self.scaling.is_some() {
        } else if y < self.scroll {
            self.scroll_to(self.scroll - STEP);
        } else if y >= self.scroll + self.window_height {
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
    /// a line of 27 points or more, the window stays as long as that line shows whole (K8).
    pub(super) fn keep_place(&mut self, (before, scroll): (f64, f64)) {
        const TALL: f64 = 27.0;
        const NEAR: f64 = 4.0; // K8: 0 (x27) and 3 (x33) pixels are, 5 (x61) are not
        let (top, bottom) = self.line_span(self.selection.active);
        let third = (self.window_height / 3.0).floor();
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

    /// ⌘↑ and ⌘↓ in the main text: to the first or the last line that shows in the window,
    /// which then shows whole. From that line itself, one window further.
    pub(super) fn move_to_edge(&mut self, down: bool, extend: bool) {
        let layout = self.layout();
        let mv = if down { Move::Bottom } else { Move::Top };
        let from = if extend { self.selection.active } else { self.selection.leave(mv) };
        let on = (from.paragraph, layout.line_of(from));
        let mut target = self.edge_line(&layout, down);
        if target == on {
            self.scroll_page(down);
            target = self.edge_line(&layout, down);
        }
        let x = self.selection.goal_x.unwrap_or_else(|| layout.x_of(from));
        let active = if target != on {
            layout.nearest(target.0, target.1, x)
        } else if down {
            // Already on the text's last line, ⌘↓ goes to its end, and ⌘↑ to its start (S1).
            Position::new(target.0, self.story.paragraphs[target.0].text().len())
        } else {
            Position::new(0, 0)
        };
        let anchor = if extend { self.selection.anchor } else { active };
        self.selection = Selection { anchor, active, goal_x: Some(x) };
        self.show_line();
        self.low = down && self.line_span(active).1 == self.scroll + self.window_height;
    }

    /// The first or last line of which something shows in the window.
    fn edge_line(&self, layout: &crate::navigate::Layout, last: bool) -> (usize, usize) {
        let pages = self.page_view();
        let mut lines = (0..layout.paragraphs.len())
            .flat_map(|p| (0..layout.paragraphs[p].len()).map(move |l| (p, l)))
            .filter(|&(p, l)| {
                let line = &layout.paragraphs[p][l];
                let top = pages.place(layout.tops[p] + line.top).1;
                top < self.scroll + self.window_height && top + line.height > self.scroll
            });
        let found = if last { lines.next_back() } else { lines.next() };
        found.unwrap_or_else(|| {
            // Nothing but white shows: the text's own end that is nearest.
            let p = layout.paragraphs.len() - 1;
            if last { (p, layout.paragraphs[p].len() - 1) } else { (0, 0) }
        })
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
