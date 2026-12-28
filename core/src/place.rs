//! Where a document's window is: what it shows, how far it is scrolled and what is selected in it. A
//! document is saved with its place, and opens there again (spec/screen.md, "Where a document opens";
//! WP1).

use crate::document::{Paper, Position};
use crate::navigate::Selection;
use crate::print::Part;
use crate::session::{ViewKind, opening_scroll};

/// What the View menu shows or hides, which a document keeps (MK9).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Switches {
    pub markers: bool,
    pub invisibles: bool,
    /// Hide Graphics.
    pub no_graphics: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowPlace {
    pub view: ViewKind,
    /// The story the selection is in.
    pub part: Part,
    pub selection: Selection,
    /// How far the window is scrolled, in points.
    pub scroll: f64,
    /// How far the main text is, while the window shows something else.
    pub main_scroll: f64,
    pub switches: Switches,
}

impl WindowPlace {
    /// Where a document opens that says nothing: at the start of its main text.
    pub fn start(paper: &Paper) -> WindowPlace {
        let scroll = opening_scroll(paper);
        let selection = Selection::caret(Position::new(0, 0));
        let (view, part) = (ViewKind::Document, Part::Body);
        WindowPlace { view, part, selection, scroll, main_scroll: scroll, switches: Switches::default() }
    }

    /// The selection, if it is in the main text itself; its start otherwise.
    pub fn in_main_text(&self) -> Selection {
        if self.part == Part::Body { self.selection } else { Selection::caret(Position::new(0, 0)) }
    }
}
