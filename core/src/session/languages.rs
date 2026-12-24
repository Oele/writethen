//! The word lists of a session, which are of several languages, and the one that each paragraph goes by. WriteNow has
//! one dictionary; this is WriteThen's own (spec/spelling.md, "In more than one language").

use std::ops::Range;
use std::sync::Arc;

use super::{Habits, Part, Session};
use crate::document::Position;
use crate::find::Place;
use crate::layout::Metrics;
use crate::spelling::{self, Words};

/// The words of a paragraph with their places, as [`spelling::words`] gives them.
type Found = [(Position, Position, String)];
/// The stretches of a document in the order of its text ([`Session::all_places`]).
type Places = [(Part, Range<usize>)];

/// Tells the list for one paragraph after another. Where no list knows more of the words than another it is that of
/// the paragraph before, which is found at once if that was asked for last.
pub(super) struct Lists<'a, M: Metrics> {
    session: &'a Session<M>,
    places: &'a Places,
    /// The place and the paragraph that were asked for last, and what they go by.
    last: Option<((usize, usize), usize)>,
}

impl<M: Metrics> Lists<'_, M> {
    /// The number of the list for a paragraph of a place, given its words.
    pub fn of(&mut self, place: usize, paragraph: usize, words: &Found) -> usize {
        let list = self.session.knows_most(words).unwrap_or_else(|| self.before(place, paragraph));
        self.last = Some(((place, paragraph), list));
        list
    }

    fn before(&self, place: usize, paragraph: usize) -> usize {
        let mut at = (place, paragraph);
        loop {
            while at.1 == self.places[at.0].1.start {
                if at.0 == 0 {
                    return 0;
                }
                at = (at.0 - 1, self.places[at.0 - 1].1.end);
            }
            at.1 -= 1;
            let known = self.last.filter(|last| last.0 == at).map(|last| last.1);
            let words = || self.session.words_in(self.places[at.0].0, at.1);
            if let Some(list) = known.or_else(|| self.session.knows_most(&words())) {
                return list;
            }
        }
    }
}

impl<M: Metrics> Session<M> {
    /// The words Check Spelling knows: a list with one on each line (words/english.txt), in the place of all there were.
    pub fn set_words(&mut self, words: Arc<Words>) {
        self.spelling.lists = vec![words];
    }

    /// Another language's list beside it.
    pub fn add_words(&mut self, words: Arc<Words>) {
        self.spelling.lists.push(words);
    }

    pub(super) fn words_in(&self, part: Part, paragraph: usize) -> Vec<(Position, Position, String)> {
        spelling::words(&Place { story: self.story_of(part), paragraphs: paragraph..paragraph + 1 })
    }

    pub(super) fn lists_in<'a>(&'a self, places: &'a Places) -> Lists<'a, M> {
        Lists { session: self, places, last: None }
    }

    /// The number of the list for a paragraph.
    pub(super) fn list_at(&self, part: Part, paragraph: usize) -> usize {
        if self.spelling.lists.len() < 2 {
            return 0;
        }
        let places = self.all_places();
        let place = places.iter().position(|(at, range)| *at == part && range.contains(&paragraph));
        place.map_or(0, |k| self.lists_in(&places).of(k, paragraph, &self.words_in(part, paragraph)))
    }

    /// The list that knows more of some words than any other. Those with a capital, which can be names, count only
    /// if the others do not tell.
    fn knows_most(&self, words: &Found) -> Option<usize> {
        let lists = &self.spelling.lists;
        if lists.len() < 2 {
            return Some(0);
        }
        let most = |all: bool| {
            let words = words.iter().map(|word| &word.2).filter(|w| all || !w.contains(char::is_uppercase));
            let known = |list: &Arc<Words>| {
                words.clone().filter(|word| spelling::is_right(word, list, |_| false, |_| false)).count()
            };
            let known: Vec<usize> = lists.iter().map(known).collect();
            let best = known.iter().max().copied();
            let mut firsts = (0..known.len()).filter(|&k| Some(known[k]) == best);
            firsts.next().filter(|_| firsts.next().is_none())
        };
        most(false).or_else(|| most(true))
    }

    pub(super) fn is_spelled(&self, word: &str, list: usize) -> bool {
        let s = &self.spelling;
        let own = |w: &str| s.learned.contains(w) || s.ignored.contains(w);
        spelling::is_right(word, &s.lists[list], |w| s.forgotten.contains(w), own)
    }

    /// The guesses for a word, without those that Forget has taken away (SP4 forgetguess) and in today's
    /// habits without coarse ones.
    pub(super) fn guesses_for(&self, word: &str, list: usize) -> Vec<String> {
        let s = &self.spelling;
        let mut guesses = spelling::guesses(word, &s.lists[list]);
        guesses.retain(|g| {
            let coarse = self.habits == Habits::Today && spelling::is_coarse(g, word, &s.lists[list]);
            !coarse && !s.forgotten.contains(&spelling::plain(g))
        });
        guesses
    }

    /// Whether so many words of a paragraph are not in its list that it must be in another language. The word at
    /// `except` does not count.
    pub(super) fn is_foreign(&self, words: &Found, except: Option<Position>, list: usize) -> bool {
        // Names tell nothing, and short words are the same in many languages.
        let tells = |word: &str| word.chars().count() > 3 && word.chars().all(char::is_lowercase);
        let others = words.iter().filter(|word| Some(word.0) != except && tells(&word.2));
        let unknown = others.clone().filter(|word| !self.is_spelled(&word.2, list)).count();
        unknown > 1 && unknown * 3 > others.count()
    }

    /// Whether something is in none of the languages that the lists are of: the paragraph with the insertion point, or
    /// `anywhere` in the document. Then another list may help, if the shell has one.
    pub fn is_in_another_language(&self, anywhere: bool) -> bool {
        if !anywhere {
            let (part, paragraph) = (self.target, self.selection.start().paragraph);
            return self.is_foreign(&self.words_in(part, paragraph), None, self.list_at(part, paragraph));
        }
        let places = self.all_places();
        let mut lists = self.lists_in(&places);
        places.iter().enumerate().any(|(k, (part, paragraphs))| {
            paragraphs.clone().any(|p| {
                let words = self.words_in(*part, p);
                let list = lists.of(k, p, &words);
                self.is_foreign(&words, None, list)
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::CharFormat;
    use crate::session::ViewKind;

    struct Tens;

    impl Metrics for Tens {
        fn advance(&self, _: &CharFormat, _: char) -> f64 {
            10.0
        }
    }

    fn lists() -> [Arc<Words>; 2] {
        let english = include_str!("../../../words/english.txt");
        [english, include_str!("../../../words/dutch.txt")].map(|list| Words::parse(list).into())
    }

    fn with(text: &str, lists: &[&Arc<Words>]) -> Session<Tens> {
        let mut s = Session::new(Tens);
        s.type_text(text);
        s.set_words(lists[0].clone());
        lists[1..].iter().for_each(|list| s.add_words((*list).clone()));
        s
    }

    fn selected(s: &Session<Tens>) -> String {
        let (from, to) = (s.selection.start(), s.selection.end());
        s.story.paragraphs[from.paragraph].text()[from.offset..to.offset].to_owned()
    }

    /// The words that Check stops at, from the insertion point on, until it comes to one again.
    fn stops(s: &mut Session<Tens>) -> Vec<String> {
        let mut all = Vec::new();
        loop {
            s.check_spelling();
            let word = selected(s);
            if word.is_empty() || all.contains(&word) {
                return all;
            }
            all.push(word);
        }
    }

    #[test]
    fn each_paragraph_goes_by_the_list_that_knows_more_of_it() {
        let [english, dutch] = &lists();
        let text = "The letter came yesterday, and this is waht it said:\r\
            Geachte heer, wij hebben uw brief ontvangen en zullen hem beantworden.\r\
            It was written by a verkeersveiligheidsadviseur, who will come here.";
        let both = [[english, dutch], [dutch, english]];
        for lists in both {
            let mut s = with(text, &lists);
            assert_eq!(stops(&mut s), ["waht", "beantworden", "verkeersveiligheidsadviseur"]);
        }
        // By its guesses the paragraph's language shows too.
        let mut s = with(text, &both[0]);
        s.check_spelling();
        assert!(s.spelling.guesses.contains(&"what".to_owned()), "{:?}", s.spelling.guesses);
        s.check_spelling();
        assert_eq!(s.spelling.guesses, ["beantwoorden"]);
    }

    /// "Water" and "was" are words in both.
    #[test]
    fn where_the_words_do_not_tell_it_is_the_language_before() {
        let [english, dutch] = &lists();
        for (first, own) in
            [("The rain came down on us all.", english), ("De regen kwam op ons allen neer.", dutch)]
        {
            let text = format!("{first}\rwater was waterr\r\r12\rwater waterr");
            for lists in [[english, dutch], [dutch, english]] {
                let mut s = with(&text, &lists);
                s.caret(Position::new(4, 0));
                s.check_spelling();
                assert_eq!(s.spelling.guesses, spelling::guesses("waterr", own), "{first}");
            }
        }
        // Without any before it is the first list's.
        for lists in [[english, dutch], [dutch, english]] {
            let mut s = with("waterr", &lists);
            s.check_spelling();
            assert_eq!(s.spelling.guesses, spelling::guesses("waterr", lists[0]));
        }
    }

    /// In a table's cells, and in a header after the text, the paragraph before is the one before in the document.
    #[test]
    fn cells_and_headers_go_on_from_the_text_before_them() {
        let [english, dutch] = &lists();
        let mut s = with("De regen kwam op ons allen neer.\r", &[english, dutch]);
        s.key("alt+shift+h").unwrap();
        s.type_text("fietz");
        s.show(ViewKind::Document);
        s.insert_table_with(1, 2, 1);
        s.type_text("fietz");
        s.key("Tab").unwrap();
        s.type_text("The rain was wett and cold.");
        let by = |s: &mut Session<Tens>| {
            s.check_spelling();
            (selected(s), s.spelling.guesses.clone())
        };
        // From the English cell: the header, the Dutch cell and the English one.
        assert_eq!(by(&mut s), ("fietz".to_owned(), spelling::guesses("fietz", english)));
        assert_eq!(by(&mut s), ("fietz".to_owned(), spelling::guesses("fietz", dutch)));
        assert_eq!(by(&mut s), ("wett".to_owned(), spelling::guesses("wett", english)));
    }

    #[test]
    fn forgotten_and_learned_whatever_the_language() {
        let [english, dutch] = &lists();
        let mut s = with(
            "Wij fietsen naar huis met een zork.\rThe zork and the bicycle are here.",
            &[english, dutch],
        );
        s.caret(Position::new(0, 6));
        s.forget_word();
        assert_eq!(s.learned_words().collect::<Vec<_>>(), ["-fietsen"]);
        s.caret(Position::new(0, 0));
        s.check_spelling();
        assert_eq!(selected(&s), "fietsen");
        s.check_spelling();
        s.learn_word();
        assert_eq!(selected(&s), "fietsen", "zork is known in both paragraphs");
    }

    #[test]
    fn it_tells_when_another_language_is_there() {
        let [english, dutch] = &lists();
        let text =
            "The rain came down on us all, says Mr. Jansen.\rDe regen kwam gisteren met bakken naar beneden.";
        let mut s = with(text, &[english]);
        assert!(s.is_in_another_language(false) && s.is_in_another_language(true));
        s.caret(Position::new(0, 4));
        assert!(!s.is_in_another_language(false) && s.is_in_another_language(true));
        s.add_words(dutch.clone());
        assert!(!s.is_in_another_language(true));
        // A slip or two is no language.
        for text in ["", "The quik brown fox jumps over a dog.", "Ein Hund", "verkeersveiligheid"] {
            assert!(!with(text, &[english]).is_in_another_language(true), "{text}");
        }
    }

    /// A long table of numbers, of which no list knows more than another.
    #[test]
    fn a_long_document_that_does_not_tell_takes_no_long_time() {
        let [english, dutch] = &lists();
        let mut s = with(&"12\r".repeat(5_000), &[english, dutch]);
        let started = std::time::Instant::now();
        s.check_spelling();
        assert!(!s.is_in_another_language(true));
        assert!(started.elapsed().as_secs() < 20, "{:?}", started.elapsed());
    }
}
