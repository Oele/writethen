//! The widths of a table's columns in today's habits: a line between two of them can be dragged, and new columns
//! get their room from the others. WriteNow has only its tools (spec/tables.md, "The palette").

use super::{Habits, Home, Part, Session, ViewKind};
use crate::document::{Position, Table};
use crate::format::Alignment;
use crate::layout::{Frame, Metrics};
use crate::table;
use crate::view::Rect;

/// How far beside a line it can be taken: less than from there to a cell's text ([`table::INSET`]).
const REACH: f64 = 2.0;

/// A line between two columns, or at the right of the last one.
#[derive(Clone, Copy, Debug)]
struct Line {
    /// Whose table it is: the one before this paragraph of a story.
    home: Home,
    paragraph: usize,
    /// How far it is from the table's left edge.
    at: i16,
    /// Whether it is the right end of a table in the middle, whose left end then goes as far the other way.
    both: bool,
    /// Where it can be taken, in the view.
    place: Rect,
    /// The table's top in the view, and its height.
    table: (f64, f64),
}

/// The drag of a line going on: where it was taken, and how far it has come.
#[derive(Clone, Copy, Debug)]
pub(super) struct Drag {
    line: Line,
    from: (f64, f64),
    by: f64,
}

impl<M: Metrics> Session<M> {
    fn column_lines(&self, visible: &std::ops::Range<f64>) -> Vec<Line> {
        if self.habits() == Habits::WriteNow {
            return Vec::new();
        }
        let document = self.view_kind == ViewKind::Document;
        // Of a story in another view only what the window shows of it, too.
        let homes: Vec<(Home, f64)> = if document {
            vec![(Home::Body, 0.0)]
        } else {
            let (parts, stack) = self.stack();
            let homes = parts.iter().map(|part| part.home()).zip(stack.tops).zip(stack.spans);
            let shown = homes.filter(|(_, span)| span.0 < visible.end && visible.start < span.1);
            shown.map(|(home, _)| home).collect()
        };
        let mut lines = Vec::new();
        for (home, above) in homes {
            let (story, layout) = (self.now(home), self.layout_of(home.into()));
            let within = if document {
                self.pages().column_in(visible)
            } else {
                visible.start - above..visible.end - above
            };
            for paragraph in layout.paragraphs_in(&within) {
                self.worked(|work| work.looked += 1);
                let Some(t) = story.paragraphs[paragraph].table_before.as_deref() else { continue };
                let height = t.height();
                let top = layout.table_top(paragraph, t);
                let (right, top) = if document { self.pages().place(top) } else { (0.0, above + top) };
                if top >= visible.end || top + height <= visible.start {
                    continue;
                }
                let left = right + t.left(layout.width);
                // The one at the right end of a table that stands against the right margin would stay there.
                let ends = t.ruler.alignment == Alignment::Right;
                for (at, from, to) in table::column_lines(t).into_iter().filter(|l| !ends || !is_last(t, l.0))
                {
                    let place = Rect {
                        x: left + f64::from(at) - REACH,
                        y: top + f64::from(from),
                        width: 2.0 * REACH + 1.0,
                        height: f64::from(to - from),
                    };
                    let both = is_last(t, at) && t.ruler.alignment == Alignment::Center;
                    lines.push(Line { home, paragraph, at, both, place, table: (top, height) });
                }
            }
        }
        lines
    }

    /// Where the view has lines that can be dragged, and the line where a drag has brought it.
    pub(super) fn show_columns(&self, view: &mut crate::view::View, visible: &std::ops::Range<f64>) {
        view.columns = self.column_lines(visible).iter().map(|line| line.place).collect();
        if let Some(Drag { line, .. }) = self.column.filter(|drag| drag.by != 0.0) {
            let by = f64::from(self.dragged_to() - line.at);
            let x = line.place.x + REACH + if line.both { (by / 2.0).floor() } else { by };
            view.rules.push(Rect { x, y: line.table.0, width: 1.0, height: line.table.1 });
        }
    }

    /// A press on a line takes it; what is done to the text there waits until it is known that the mouse
    /// does not move.
    pub(super) fn press_column(&mut self, x: f64, y: f64) -> bool {
        let lines = self.column_lines(&(y..y + 1.0));
        let holds = |r: &Rect| (r.x..r.x + r.width).contains(&x) && (r.y..r.y + r.height).contains(&y);
        let line = lines.into_iter().find(|line| holds(&line.place));
        self.column = line.map(|line| Drag { line, from: (x, y), by: 0.0 });
        self.column.is_some()
    }

    /// Lets go of a line that the window shows no more: a key can bring the notes while the button is down.
    fn leave_line_out_of_view(&mut self) {
        if self.column.is_some_and(|drag| !self.homes_of(self.view_kind).contains(&drag.line.home)) {
            self.column = None;
        }
    }

    /// Whether a line is being dragged, which is then moved on to there.
    pub(super) fn drag_column(&mut self, x: f64) -> bool {
        self.leave_line_out_of_view();
        if let Some(drag) = &mut self.column {
            drag.by = x - drag.from.0;
        }
        self.column.is_some()
    }

    /// Where the dragged line is now, as far as the columns beside it and the margins let it.
    fn dragged_to(&self) -> i16 {
        let Some(Drag { line, by, .. }) = self.column else { return 0 };
        let story = self.now(line.home);
        let paragraph = story.paragraphs.get(line.paragraph);
        let Some(t) = paragraph.and_then(|p| p.table_before.as_deref()) else { return line.at };
        let [least, mut most] = table::line_reach(t, line.at);
        if is_last(t, line.at) {
            most = self.room(line.home, t) - 1;
        }
        let by = if line.both { 2.0 * by } else { by };
        let to = (f64::from(line.at) + by).round().clamp(f64::from(i16::MIN), f64::from(i16::MAX));
        (to as i16).clamp(least, most.max(least))
    }

    /// How wide a table may become: as wide as its margins allow, or as it is.
    fn room(&self, home: Home, t: &Table) -> i16 {
        let frame = Frame::new(&t.ruler, self.width_of(home.into()));
        ((frame.right - frame.left).floor() as i16).max(t.rect.right)
    }

    /// The end of a drag of a line is a step of its own. Where it was taken and let go at the same place, that
    /// was a click in the text.
    pub(super) fn finish_column(&mut self) {
        self.leave_line_out_of_view();
        let to = self.dragged_to();
        let Some(Drag { line, from, by }) = self.column.take() else { return };
        if by == 0.0 {
            self.drop_at(from.0, from.1);
            if self.view_kind == ViewKind::Document {
                self.show_line();
            }
            return;
        }
        if to == line.at {
            return;
        }
        self.begin("Set Column Width");
        let (home, p) = (line.home, line.paragraph);
        if !matches!(self.target, Part::Cell(h, q, _) if (h, q) == (home, p)) {
            self.retarget(Part::Cell(home, p, 0));
            self.choose_cell();
            self.caret(Position::new(0, 0));
        }
        self.edit_table(|t, metrics| {
            let before = table::needs(t, metrics);
            table::move_line(t, line.at, to);
            table::refit(t, metrics, &before);
        });
        self.finish();
    }

    /// Whether the columns of `span` can be copied (tool 1) in today's habits: the table with the new ones, no
    /// wider than its margins allow, the others narrower where they have to be.
    pub(super) fn with_columns(&self, home: Home, t: &Table, span: crate::document::CellRect) -> Option<i16> {
        let room = self.room(home, t);
        let mut wide = t.clone();
        table::add_columns_right(&mut wide, span);
        table::fits(&wide, room).then_some(room)
    }
}

/// Whether a line is the one at the right end of the table.
fn is_last(t: &Table, at: i16) -> bool {
    at == t.rect.right - 1
}
