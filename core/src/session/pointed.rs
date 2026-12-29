//! What the menu of a right click needs, in the look of today: WriteNow's Macintosh had one button on its mouse.

use super::{Part, Session};
use crate::document::Position;
use crate::graphic::Graphic;
use crate::layout::Metrics;
use crate::navigate::Selection;
use crate::screen::Beside;
use crate::view::Rect;

/// So many guesses there is room for in a menu that is about other things too.
const GUESSES: usize = 5;

impl<M: Metrics> Session<M> {
    /// A right click, before its menu opens: what is selected there stays selected, a picture is chosen, and
    /// elsewhere the insertion point goes there. On a header, footer or footnote of the pages nothing moves, as
    /// with a click; it returns which, if there is one.
    pub fn point_at(&mut self, x: f64, y: f64) -> Option<Beside> {
        let holds = |r: &Rect| (r.x..r.x + r.width).contains(&x) && (r.y..r.y + r.height).contains(&y);
        let view = self.view_of(&(y..y + 1.0));
        if view.highlight.iter().any(holds) || view.chosen.is_some_and(|c| holds(&c.frame)) {
            return None;
        }
        let Some((part, x_in, y_in)) = self.text_at(x, y) else { return self.beside(x, y) };
        let on_picture = self.is_picture(part, x_in, y_in);
        self.low = false;
        self.click_at(x, y, if on_picture { 2 } else { 1 });
        None
    }

    fn beside(&self, x: f64, y: f64) -> Option<Beside> {
        let view = self.pages();
        let beside = view.beside_text(x, y, &self.paper)?;
        let there = |footer, page| view.band_on(&self.document(), footer, page) > 0;
        let is_there = match beside {
            Beside::Header(page) => there(false, page),
            Beside::Footer(page) => there(true, page),
            Beside::Note(_) => true,
        };
        is_there.then_some(beside)
    }

    /// Whether a picture is at a point of a story or a cell.
    fn is_picture(&self, part: Part, x: f64, y: f64) -> bool {
        let layout = self.layout_of(part);
        let at = layout.char_at(x, y);
        let graphic = self.story_of(part).paragraphs[at.paragraph].graphic_at(at.offset);
        graphic.is_some_and(|g| (0.0..g.width()).contains(&(x - layout.x_of(at))))
    }

    /// The word the insertion point is in or beside, or that has the selection.
    fn word_here(&self) -> Option<(Position, Position, String)> {
        let (start, end) = (self.selection.start(), self.selection.end());
        if start.paragraph != end.paragraph || self.pieces().is_some() || self.chosen_cells() > 1 {
            return None;
        }
        self.words_in(self.target, start.paragraph)
            .into_iter()
            .find(|(from, to, _)| *from <= start && end <= *to)
    }

    /// The first guesses for the word there, if it is wrong. The text does not show which words are, so there are
    /// none where most others of the paragraph are in no list either: that is another language.
    pub fn guesses_here(&self) -> Vec<String> {
        let Some((from, _, word)) = self.word_here() else { return Vec::new() };
        let list = self.list_at(self.target, from.paragraph);
        let others = self.words_in(self.target, from.paragraph);
        if self.spelling.lists[list].is_empty()
            || self.is_spelled(&word, list)
            || self.is_foreign(&others, Some(from), list)
        {
            return Vec::new();
        }
        let mut guesses = self.guesses_for(&word, list);
        guesses.truncate(GUESSES);
        guesses
    }

    /// A guess takes the word's place, with the insertion point behind it.
    pub fn put_guess(&mut self, guess: &str) {
        let Some((from, to, _)) = self.word_here() else { return };
        self.select(Selection { anchor: from, active: to, goal_x: None });
        self.replace_selection(guess);
        self.caret(self.selection.end());
        self.end_step();
    }

    /// The chosen picture as it was put in, if it is not so now.
    fn whole_picture(&self) -> Option<Graphic> {
        let graphic = self.chosen_graphic()?;
        graphic.whole().filter(|whole| *whole != **graphic)
    }

    /// Whether [`Self::original_size`] does something.
    pub fn is_resized(&self) -> bool {
        self.whole_picture().is_some()
    }

    /// Takes back all that scaling, cropping and moving have done to the chosen picture.
    pub fn original_size(&mut self) {
        let Some(whole) = self.whole_picture() else { return };
        let at = self.selection.start();
        self.begin("Original Size");
        self.story.paragraphs[at.paragraph].set_graphic(at.offset, whole.into());
        self.finish();
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::document::special;
    use crate::format::CharFormat;
    use crate::graphic::Handle;
    use crate::session::{Habits, ViewKind};
    use crate::spelling::Words;

    struct Tens;

    impl Metrics for Tens {
        fn advance(&self, _: &CharFormat, _: char) -> f64 {
            10.0
        }
    }

    type S = Session<Tens>;

    fn with(text: &str) -> S {
        let mut s = Session::new(Tens);
        s.type_text(text);
        s
    }
    /// The middle of the insertion point's line, so far from it across.
    fn from_caret(s: &S, across: f64) -> (f64, f64) {
        let caret = s.view().caret.expect("an insertion point");
        (caret.x + across, caret.y + caret.height / 2.0)
    }
    fn selected(s: &S) -> (usize, usize) {
        (s.selection.start().offset, s.selection.end().offset)
    }

    #[test]
    fn the_selection_under_it_stays_and_elsewhere_the_insertion_point_moves() {
        let mut s = with("one two three");
        let at = |n: f64| from_caret(&s, 10.0 * n - 130.0);
        let (two, three) = (at(5.2), at(9.8));
        s.point_at(two.0, two.1);
        assert_eq!(selected(&s), (5, 5));
        s.click_view(two.0, two.1, 2);
        s.release();
        assert_eq!(selected(&s), (4, 7));
        s.point_at(two.0, two.1);
        assert_eq!(selected(&s), (4, 7));
        s.point_at(three.0, three.1);
        assert_eq!(selected(&s), (10, 10));
    }

    #[test]
    fn the_chosen_cells_under_it_stay_chosen() {
        let mut s = with("");
        s.insert_table_with(1, 2, 2);
        s.type_text("a");
        let first = from_caret(&s, 2.0);
        s.key("Tab").unwrap();
        s.type_text("b");
        let second = from_caret(&s, 2.0);
        s.click_view(first.0, first.1, 1);
        s.extend_view(second.0, second.1);
        s.release();
        assert_eq!(s.chosen_cells(), 2);
        s.point_at(second.0, second.1);
        assert_eq!(s.chosen_cells(), 2);
        s.key("Tab").unwrap();
        s.point_at(first.0, first.1);
        assert_eq!(s.chosen_cells(), 1);
    }

    #[test]
    fn on_a_header_nothing_moves() {
        let mut s = with("text");
        let text = from_caret(&s, 0.0);
        let band = (text.0, s.paper.header.as_points() / 2.0);
        assert_eq!(s.point_at(band.0, band.1), None, "there is none yet");
        s.key("alt+shift+h").unwrap();
        s.show(ViewKind::Document);
        let before = s.selection;
        assert_eq!(s.point_at(band.0, band.1), Some(Beside::Header(0)));
        assert_eq!(s.selection, before);
        assert_eq!(s.point_at(text.0, text.1), None);
    }

    #[test]
    fn a_picture_under_it_is_chosen_and_gets_its_own_size_back() {
        let mut s = with("ab");
        let whole = Graphic::new(100, 60, vec![1]);
        s.insert_graphic(whole.clone());
        let (x, y) = from_caret(&s, -50.0);
        s.point_at(x, y);
        assert!(s.view().chosen.is_some() && !s.is_resized());
        assert_eq!(selected(&s), (2, 2 + special::GRAPHIC.len_utf8()));
        let small = whole.dragged(Handle::Corner, -50, -30).dragged(Handle::Right, -10, 0);
        let small = small.dragged(Handle::Inside, 3, 3);
        s.story.paragraphs[0].set_graphic(2, small.clone().into());
        assert!(s.is_resized());
        s.original_size();
        let now = |s: &S| Graphic::clone(s.story.paragraphs[0].graphic_at(2).expect("the picture"));
        assert_eq!(now(&s), whole);
        assert!(s.view().chosen.is_some() && !s.is_resized());
        assert_eq!(s.undo_item(), "Undo Original Size");
        s.key("alt+z").unwrap();
        assert_eq!(now(&s), small);
    }

    /// The button may come up over another program, which then hears of it instead (found by the fuzzer).
    #[test]
    fn a_drag_whose_end_was_never_told_moves_nothing_later() {
        let mut s = with("ab");
        s.insert_graphic(Graphic::new(100, 60, vec![1]));
        let (x, y) = from_caret(&s, -50.0);
        s.click_view(x, y, 2);
        s.release();
        s.click_view(x, y, 1);
        s.extend_view(x + 20.0, y + 10.0);
        s.key("Right").unwrap();
        let (before, step) = (s.document(), s.undo_item());
        s.click_view(x, y, 2);
        s.release();
        assert!(s.view().chosen.is_some());
        assert_eq!((s.document().unchosen(), s.undo_item()), (before.unchosen(), step));
    }

    #[test]
    fn a_guess_takes_the_place_of_a_wrong_word() {
        let mut s = with("The qick fox.");
        let (x, y) = from_caret(&s, -73.0);
        s.point_at(x, y);
        assert_eq!(selected(&s), (6, 6));
        assert!(s.guesses_here().is_empty(), "there is no list yet");
        s.set_words(Words::parse("the\nquick\nquack\nfox\nice\nnice\nkick\npick\n").into());
        assert_eq!(s.guesses_here(), ["quick", "kick", "pick"]);
        s.put_guess("quick");
        assert_eq!(s.export_text(false), "The quick fox.");
        assert_eq!(selected(&s), (9, 9));
        assert!(s.guesses_here().is_empty(), "it is right now");
        s.key("alt+z").unwrap();
        assert_eq!(s.export_text(false), "The qick fox.");
    }

    /// In today's habits; WriteNow's have them all.
    #[test]
    fn coarse_words_are_no_guesses() {
        let english: Arc<Words> = Words::parse(include_str!("../../../words/english.txt")).into();
        let dutch: Arc<Words> = Words::parse(include_str!("../../../words/dutch.txt")).into();
        let session = |list: &Arc<Words>, text: &str, habits| {
            let mut s = with(text);
            s.set_habits(habits);
            s.set_words(list.clone());
            s
        };
        for (list, text, coarse) in [
            (&english, "qick", "dick"),
            (&english, "Shitt", "Shit"),
            (&dutch, "lulk", "lul"),
            (&dutch, "kakk", "kak"),
        ] {
            let has = |habits| session(list, text, habits).guesses_here().iter().any(|g| g == coarse);
            assert_eq!((has(Habits::WriteNow), has(Habits::Today)), (true, false), "{text}");
            // In a text the word is right.
            assert!(session(list, text, Habits::Today).is_spelled(coarse, 0), "{coarse}");
        }
        // The window of Check Spelling has the same guesses.
        for (habits, there) in [(Habits::WriteNow, true), (Habits::Today, false)] {
            let mut s = session(&english, "qick", habits);
            s.selection = Selection::caret(Position::new(0, 0));
            s.open_spelling();
            s.check_spelling();
            assert_eq!(s.spelling.guesses.iter().any(|g| g == "dick"), there);
            assert_eq!(s.spelling.guesses[0], "quick");
        }
        // Only its capitals differ: a name in the Dutch list.
        let list: Arc<Words> = Words::parse("#language nl\nJap\n#end\n").into();
        assert_eq!(session(&list, "jap", Habits::Today).guesses_here(), ["Jap"]);
    }

    #[test]
    fn another_language_has_no_guesses() {
        let words = || Words::parse("the\nquick\nfox\nover\nvow\n").into();
        let mut s = with("de snelle fox sprong over de vos");
        s.set_words(words());
        assert_eq!(s.word_here().expect("a word").2, "vos");
        assert!(s.guesses_here().is_empty());
        let mut s = with("vos");
        s.set_words(words());
        assert_eq!(s.guesses_here(), ["vow"], "a word alone may be a mistake");
    }

    /// A Dutch paragraph and an English one in the same document, with either list. The user's own words go
    /// with the user, whichever it is.
    #[test]
    fn a_paragraph_in_the_other_language() {
        let mut s = with("We hebben gisteren de trein gemist, maar het feest was erg gezelig");
        let dutch = s.selection;
        s.type_text("\rWe missed our train again, but the party was great and we had some wonderfull");
        let english = s.selection;
        let lists = [include_str!("../../../words/dutch.txt"), include_str!("../../../words/english.txt")];
        for (k, list) in lists.into_iter().enumerate() {
            s.set_words(Words::parse(list).into());
            let first = [dutch, english].map(|at| {
                s.select(at);
                s.guesses_here().first().cloned()
            });
            let want = [Some("gezellig".to_owned()), Some("wonderfully".to_owned())];
            assert_eq!((&first[k], &first[1 - k]), (&want[k], &None));
        }
        s.set_learned_words(["zork", "-party"].into_iter());
        for list in lists {
            s.set_words(Words::parse(list).into());
            assert!(s.is_spelled("zork", 0) && !s.is_spelled("party", 0));
        }
    }
}
