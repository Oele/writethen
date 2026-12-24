//! Check Spelling (spec/spelling.md, experiments SP1 to SP3): a list of words, which of a text's
//! words are not in it, and the guesses for one that is not. The list comes with the shell
//! (words/english.txt), which may put one of the user's beside it; WriteNow's own dictionary is not
//! used.

use crate::cluster::compose;
use crate::document::{Position, special};
use crate::find::{Flat, Place};

/// The most guesses given: WriteNow shows those that fit in two lines, 20 for "com" (SP3 marks).
const MOST_GUESSES: usize = 20;

/// A list of words, in lower case and without possessives.
#[derive(Clone, Debug, Default)]
pub struct Words {
    text: String,
    /// Where each word starts in `text` and how long it is, in the words' order.
    entries: Vec<(u32, u8)>,
}

impl Words {
    /// Reads a list with a word on each line, in any order; lines that start with # are left out.
    pub fn parse(list: &str) -> Words {
        let text = compose(list).to_lowercase().replace('\u{2019}', "'");
        let mut entries = Vec::new();
        let mut start = 0;
        for line in text.split(['\n', '\r']) {
            let word = line.trim_end();
            if let (Ok(at), Ok(len)) = (u32::try_from(start), u8::try_from(word.len()))
                && len > 0
                && !word.starts_with('#')
            {
                entries.push((at, len));
            }
            start += line.len() + 1;
        }
        let word = |&(at, len): &(u32, u8)| &text[at as usize..at as usize + usize::from(len)];
        entries.sort_unstable_by(|a, b| word(a).cmp(word(b)));
        Words { text, entries }
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// How many words a text of the user's has as such a list; 0 if it is something else: more than one
    /// line in ten is not a single word. (With a slash and letters after each word it is a list for a
    /// program that makes the other forms by rules.)
    pub fn count(list: &str) -> usize {
        let lines =
            || list.split(['\n', '\r']).map(str::trim_end).filter(|l| !l.is_empty() && !l.starts_with('#'));
        let word = |l: &&str| {
            l.len() <= usize::from(u8::MAX)
                && l.chars().any(char::is_alphabetic)
                && !l.contains(|c: char| {
                    c.is_whitespace() || c.is_control() || ['/', char::REPLACEMENT_CHARACTER].contains(&c)
                })
        };
        let words = lines().filter(word).count();
        if words * 10 >= lines().count() * 9 { words } else { 0 }
    }

    fn word(&self, i: usize) -> &str {
        let (at, len) = self.entries[i];
        &self.text[at as usize..at as usize + usize::from(len)]
    }

    /// Whether the list has a word, given in lower case.
    pub(crate) fn has(&self, word: &str) -> bool {
        let i = self.entries.partition_point(|&(at, len)| {
            let entry = &self.text[at as usize..at as usize + usize::from(len)];
            entry < word
        });
        i < self.entries.len() && self.word(i) == word
    }
}

/// A word as the lists have it: in lower case, with straight apostrophes and without soft hyphens.
pub fn plain(word: &str) -> String {
    word.chars()
        .filter(|&c| c != special::SOFT_HYPHEN)
        .map(|c| if c == '\u{2019}' { '\'' } else { c })
        .flat_map(char::to_lowercase)
        .collect()
}

/// Whether a word is right: in one of the lists by `known`, as it is or without its possessive
/// ending ("dog's", SP3 quotes), or a number (SP3 marks: "5" and "100", but not "1990s").
pub fn is_right(word: &str, known: impl Fn(&str) -> bool) -> bool {
    let word = plain(word);
    known(&word) || word.strip_suffix("'s").is_some_and(&known) || word.chars().all(|c| c.is_ascii_digit())
}

/// The guesses for a word: the list's words that one change makes of it, two letters swapped, a
/// letter put in, a letter left out or another letter in its place (SP2, SP3: all 250
/// guesses for 43 words were one change away, and "seperatly", "enuf" and "thequick" had none). WriteNow's order
/// follows no rule that SP2 shows; here they come in that order of changes, each by the alphabet.
/// A capital, or a word in capitals, comes back in them (SP1, SP2 letters).
pub fn guesses(word: &str, words: &Words) -> Vec<String> {
    let letters: Vec<char> = plain(word).chars().collect();
    let alphabet = || ('a'..='z').chain(['\'']);
    let mut found: Vec<String> = Vec::new();
    let mut add = |changed: &mut dyn Iterator<Item = Vec<char>>| {
        let mut new: Vec<String> = changed
            .map(|w| w.into_iter().collect::<String>())
            .filter(|w| words.has(w) && !found.contains(w))
            .collect();
        new.sort_unstable();
        new.dedup();
        found.append(&mut new);
    };
    let with = |change: &dyn Fn(&mut Vec<char>)| {
        let mut w = letters.clone();
        change(&mut w);
        w
    };
    let n = letters.len();
    add(&mut (1..n).map(|i| with(&|w| w.swap(i - 1, i))));
    add(&mut (0..=n).flat_map(|i| alphabet().map(move |c| (i, c))).map(|(i, c)| with(&|w| w.insert(i, c))));
    add(&mut (0..n).map(|i| {
        with(&|w| {
            w.remove(i);
        })
    }));
    add(&mut (0..n).flat_map(|i| alphabet().map(move |c| (i, c))).map(|(i, c)| with(&|w| w[i] = c)));
    found.truncate(MOST_GUESSES);
    let cased = word.chars().filter(|c| c.is_alphabetic());
    let capitals = cased.clone().filter(|c| c.is_uppercase()).count();
    let all = capitals > 1 && capitals == cased.count();
    let first = word.chars().next().is_some_and(char::is_uppercase);
    for guess in &mut found {
        if all {
            *guess = guess.to_uppercase();
        } else if first {
            let mut rest = guess.chars();
            *guess = rest.next().into_iter().flat_map(char::to_uppercase).chain(rest.clone()).collect();
        }
    }
    found
}

/// The words of a stretch of text with their places: letters and digits, with an apostrophe or a
/// soft hyphen between two of them (SP1 parts, SP3 marks: hyphens, slashes, full stops,
/// underscores and the like part words).
pub fn words(place: &Place) -> Vec<(Position, Position, String)> {
    let flat = Flat::new(place);
    let letter = |i: usize| flat.heads().get(i).is_some_and(|c| c.is_alphanumeric());
    let joins = |i: usize| matches!(flat.heads().get(i), Some(&('\'' | '\u{2019}' | special::SOFT_HYPHEN)));
    let mut out = Vec::new();
    let mut i = 0;
    while i < flat.heads().len() {
        if !letter(i) {
            i += 1;
            continue;
        }
        let start = i;
        while letter(i) || joins(i) && letter(i + 1) {
            i += 1;
        }
        let (from, to) = flat.span(start..i);
        out.push((from, to, flat.text(start..i)));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::Story;
    use crate::format::CharFormat;

    const LIST: &str = "# a list\nthe\nquick\nTech\njumps\namps\nimps\ntea\nit\nand\nor\nbe\n";

    #[test]
    fn right_and_wrong() {
        let words = Words::parse(LIST);
        let right = |w: &str| is_right(w, |w| words.has(w));
        for w in ["the", "The", "THE", "tech", "it\u{2019}s", "it's", "100"] {
            assert!(right(w), "{w}");
        }
        for w in ["teh", "1990s", "# a list", "a"] {
            assert!(!right(w), "{w}");
        }
    }

    #[test]
    fn a_list_of_the_users() {
        let list = "# Nederlands\r\nfiets\r\nfoto\u{2019}s\r\nAmsterdam\r\n\r\nre\u{eb}el\r\n";
        assert_eq!(Words::count(list), 4);
        let words = Words::parse(&format!("{LIST}\n{list}"));
        for w in ["Fiets", "foto's", "foto\u{2019}s", "amsterdam", "RE\u{cb}EL", "quick"] {
            assert!(is_right(w, |w| words.has(w)), "{w}");
        }
        // The lines of a Macintosh.
        assert_eq!(Words::count("een\rtwee\rdrie"), 3);
        assert!(Words::parse("een\rtwee\rdrie").has("twee"));
        for text in [
            "",
            "# nothing",
            "Dear Sir,\nHere is the letter.\nYours",
            "PK\u{3}\u{4}\u{0}\n\u{fffd}\u{fffd}",
            "1\n2\n3",
            "2\nfiets/Zb\nhuis/A",
        ] {
            assert_eq!(Words::count(text), 0, "{text:?}");
        }
    }

    #[test]
    fn guesses_are_one_change_away() {
        let words = Words::parse(LIST);
        assert_eq!(guesses("quikc", &words), ["quick"]);
        assert_eq!(guesses("jmps", &words), ["jumps", "amps", "imps"]);
        assert_eq!(guesses("Teh", &words), ["The", "Tech", "Tea"]);
        assert_eq!(guesses("TEH", &words), ["THE", "TECH", "TEA"]);
        assert_eq!(guesses("B", &words), ["Be"]);
        assert!(guesses("qiukc", &words).is_empty());
    }

    #[test]
    fn where_words_part() {
        let mut story = Story::default();
        let text = "a_wrod wrod\u{2019}s (e.g.) well-knwon \u{2018}quoted\u{2019} $5 mis\u{ad}take";
        let text = text.replace('\u{ad}', &special::SOFT_HYPHEN.to_string());
        story.insert(Position::new(0, 0), &text, &CharFormat::default());
        let place = Place { story: &story, paragraphs: 0..1 };
        let found: Vec<String> = super::words(&place).into_iter().map(|(_, _, w)| plain(&w)).collect();
        assert_eq!(found, ["a", "wrod", "wrod's", "e", "g", "well", "knwon", "quoted", "5", "mistake"]);
    }
}
