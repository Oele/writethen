//! Check Spelling (spec/spelling.md, experiments SP1 to SP3): a list of words, which of a text's
//! words are not in it, and the guesses for one that is not. The list comes with the shell
//! (words/english.txt), which may put one of the user's beside it; WriteNow's own dictionary is not
//! used.

use crate::cluster::compose;
use crate::document::{Position, special};
use crate::find::{Flat, Place};

mod dutch;

/// The most guesses given: WriteNow shows those that fit in two lines, 20 for "com" (SP3 marks).
const MOST_GUESSES: usize = 20;

/// The language of a list, by which its words are put together and its guesses are made.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    #[default]
    English,
    Dutch,
}

/// What a line of words/dutch.txt can say of its word.
mod mark {
    /// It is no word itself, only a part of others.
    pub const PART: u8 = 1;
    /// It is wrong, whatever its parts are.
    pub const SLIP: u8 = 2;
    /// It is a name, or another word that has a capital.
    pub const CAPITAL: u8 = 4;
    /// Its capitals are others than the first letter's: how it is written then stands behind it in the text.
    pub const WRITTEN: u8 = 8;
    /// Compounds begin with it, or end with it.
    pub const FIRST: u8 = 16;
    pub const LAST: u8 = 32;
}

#[derive(Clone, Copy, Debug)]
struct Entry {
    /// Where the word starts in the list's text, and how long it is.
    at: u32,
    len: u8,
    marks: u8,
}

impl Entry {
    fn has(self, mark: u8) -> bool {
        self.marks & mark != 0
    }
}

/// A list of words, in lower case and without possessives.
#[derive(Clone, Debug, Default)]
pub struct Words {
    language: Language,
    text: String,
    /// In the words' order.
    entries: Vec<Entry>,
}

impl Words {
    /// Reads a list with a word on each line, in any order; lines that start with # are left out. Between
    /// "#language nl" and "#end" they have the marks of words/make_dutch.py, and the list is a Dutch one.
    pub fn parse(list: &str) -> Words {
        // Room for all at once: what growing leaves behind the web page never gives back.
        let lines = list.split(['\n', '\r']);
        let mut words = Words {
            text: String::with_capacity(list.len()),
            entries: Vec::with_capacity(lines.clone().count()),
            ..Words::default()
        };
        let mut marked = false;
        for line in lines.map(str::trim_end) {
            match line {
                "#language nl" => (words.language, marked) = (Language::Dutch, true),
                "#end" => marked = false,
                _ if line.starts_with('#') => {}
                _ if marked => words.add_marked(line),
                _ => words.add(line, 0),
            }
        }
        words.sort();
        words
    }

    fn add_marked(&mut self, line: &str) {
        let (first, last) = (line.ends_with('+'), line.trim_start_matches('*').starts_with('+'));
        let marks = [
            (mark::PART, line.starts_with('*')),
            (mark::SLIP, line.starts_with('-')),
            (mark::FIRST, first),
            (mark::LAST, last),
        ];
        let marks = marks.iter().filter(|m| m.1).map(|m| m.0).sum();
        self.add(line.trim_start_matches(['*', '-', '+']).trim_end_matches('+'), marks);
        // Its capitals.
        let written = line.trim_matches(['*', '-', '+']);
        if let Some(entry) = self.entries.last_mut()
            && written.contains(char::is_uppercase)
        {
            entry.marks |= mark::CAPITAL;
            if !is_name(written) && written.len() == usize::from(entry.len) {
                entry.marks |= mark::WRITTEN;
                self.text.push_str(written);
            }
        }
    }

    fn add(&mut self, word: &str, marks: u8) {
        let start = self.text.len();
        if word.bytes().all(|b| b.is_ascii() && !b.is_ascii_uppercase()) {
            self.text.push_str(word);
        } else {
            self.text.push_str(&compose(word).to_lowercase().replace('\u{2019}', "'"));
        }
        match (u32::try_from(start), u8::try_from(self.text.len() - start)) {
            (Ok(at), Ok(len)) if len > 0 => self.entries.push(Entry { at, len, marks }),
            _ => self.text.truncate(start),
        }
    }

    /// Puts the words in their order, each once: one that is in it with and without a mark, as in a list of
    /// the user's behind another, is a word as it is.
    fn sort(&mut self) {
        let text = &self.text;
        let word = |e: &Entry| &text[e.at as usize..e.at as usize + usize::from(e.len)];
        self.entries.sort_unstable_by(|a, b| word(a).cmp(word(b)).then(a.at.cmp(&b.at)));
        self.entries.dedup_by(|b, a| {
            let same = word(a) == word(b);
            if same {
                let either = mark::FIRST | mark::LAST;
                a.marks = a.marks & b.marks | (a.marks | b.marks) & either;
            }
            same
        });
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn language(&self) -> Language {
        self.language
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

    fn word(&self, entry: Entry) -> &str {
        &self.text[entry.at as usize..entry.at as usize + usize::from(entry.len)]
    }

    fn entry(&self, word: &str) -> Option<Entry> {
        let i = self.entries.partition_point(|&e| self.word(e) < word);
        self.entries.get(i).copied().filter(|&e| self.word(e) == word)
    }

    /// The entries that a word starts with, and where each ends in it, from the shortest.
    fn starts<'a>(&'a self, word: &'a str) -> impl Iterator<Item = (usize, Entry)> {
        // Those that start with what is read of the word; a shorter one stands before a longer.
        let mut left = &self.entries[..];
        word.bytes()
            .enumerate()
            .map_while(move |(i, byte)| {
                let at =
                    |e: &Entry| (i < usize::from(e.len)).then(|| self.text.as_bytes()[e.at as usize + i]);
                left = &left[left.partition_point(|e| at(e) < Some(byte))..];
                left = &left[..left.partition_point(|e| at(e) == Some(byte))];
                left.first().map(|&e| (i + 1, e))
            })
            .filter(|&(end, e)| usize::from(e.len) == end)
    }

    /// Whether the list has a word, given in lower case, or its language makes one of others it has.
    pub(crate) fn has(&self, word: &str) -> bool {
        match self.language {
            Language::English => self.entry(word).is_some(),
            Language::Dutch => dutch::knows(self, word, true),
        }
    }

    /// The same for a word with the capitals it has in the text, which count in Dutch only: "Amsterdam" has
    /// one, and "IJs" two.
    fn has_written(&self, word: &str, written: &str) -> bool {
        match self.language {
            Language::English => self.has(word),
            Language::Dutch => dutch::is_right(self, word, written),
        }
    }

    /// A word of the list with the capitals that it always has.
    fn written(&self, word: &str) -> String {
        match self.entry(word) {
            Some(e) if e.has(mark::WRITTEN) => {
                let at = e.at as usize + usize::from(e.len);
                self.text[at..at + usize::from(e.len)].to_owned()
            }
            Some(e) if e.has(mark::CAPITAL) => capitalized(word),
            _ => word.to_owned(),
        }
    }
}

/// Whether a word has one capital, the first letter.
fn is_name(word: &str) -> bool {
    word.starts_with(char::is_uppercase) && word.chars().filter(|c| c.is_uppercase()).count() == 1
}

fn capitalized(word: &str) -> String {
    let mut rest = word.chars();
    rest.next().into_iter().flat_map(char::to_uppercase).chain(rest.clone()).collect()
}

/// A word as the lists have it: in lower case, with straight apostrophes and without hyphens.
pub fn plain(word: &str) -> String {
    word.trim_end_matches('-')
        .chars()
        .filter(|&c| c != special::SOFT_HYPHEN)
        .map(|c| if c == '\u{2019}' { '\'' } else { c })
        .flat_map(char::to_lowercase)
        .collect()
}

/// Whether a word is right: in the list and not `forgotten`, or one of the user's `own`, as it is or without
/// its possessive ending ("dog's", SP3 quotes), or a number (SP3 marks: "5" and "100", but not "1990s").
/// Dutch has rules of its own for both (dutch.rs).
pub fn is_right(
    word: &str,
    words: &Words,
    forgotten: impl Fn(&str) -> bool,
    own: impl Fn(&str) -> bool,
) -> bool {
    let plain = plain(word);
    let known = |w: &str| own(w) || words.has_written(w, word) && !forgotten(w);
    known(&plain)
        || words.language == Language::English
            && (plain.strip_suffix("'s").is_some_and(known) || plain.chars().all(|c| c.is_ascii_digit()))
}

/// What one change makes of a word: two letters swapped, a letter put in, a letter left out or another
/// letter in its place, each kind by itself.
fn changes(word: &str) -> [Vec<String>; 4] {
    let letters: Vec<char> = word.chars().collect();
    let alphabet = || ('a'..='z').chain(['\'']);
    let with = |change: &dyn Fn(&mut Vec<char>)| {
        let mut w = letters.clone();
        change(&mut w);
        w.into_iter().collect::<String>()
    };
    let n = letters.len();
    let each = |places: usize| (0..places).flat_map(|i| alphabet().map(move |c| (i, c)));
    [
        (1..n).map(|i| with(&|w| w.swap(i - 1, i))).collect(),
        each(n + 1).map(|(i, c)| with(&|w| w.insert(i, c))).collect(),
        (0..n).map(|i| with(&|w| _ = w.remove(i))).collect(),
        each(n).map(|(i, c)| with(&|w| w[i] = c)).collect(),
    ]
}

/// The guesses for a word: the list's words that one change makes of it (SP2, SP3: all 250
/// guesses for 43 words were one change away, and "seperatly", "enuf" and "thequick" had none). WriteNow's order
/// follows no rule that SP2 shows; here they come in the order of [`changes`], each by the alphabet.
/// A capital, or a word in capitals, comes back in them (SP1, SP2 letters).
pub fn guesses(word: &str, words: &Words) -> Vec<String> {
    let letters = plain(word);
    let mut found: Vec<String> = Vec::new();
    if words.language == Language::Dutch {
        found = dutch::guesses(&letters, words);
    } else {
        for kind in changes(&letters) {
            let mut new: Vec<String> =
                kind.into_iter().filter(|w| words.entry(w).is_some() && !found.contains(w)).collect();
            new.sort_unstable();
            new.dedup();
            found.append(&mut new);
        }
    }
    found.truncate(MOST_GUESSES);
    let cased = word.chars().filter(|c| c.is_alphabetic());
    let capitals = cased.clone().filter(|c| c.is_uppercase()).count();
    let all = capitals > 1 && capitals == cased.count();
    let first = word.chars().next().is_some_and(char::is_uppercase);
    for guess in &mut found {
        let written = words.written(guess);
        *guess = match words.language {
            _ if all => guess.to_uppercase(),
            _ if written != *guess => written,
            Language::Dutch if first && guess.starts_with("ij") => guess.replacen("ij", "IJ", 1),
            // "'s Avonds": the apostrophe's word has none.
            Language::Dutch if first && guess.starts_with('\'') => match guess.split_once(' ') {
                Some((loose, word)) => format!("{loose} {}", capitalized(word)),
                None => written,
            },
            _ if first => capitalized(guess),
            _ => written,
        };
    }
    found.retain(|guess| guess != word);
    found
}

/// The words that are not offered as guesses in the look of today, for each language.
const COARSE: &str = include_str!("../../words/coarse.txt");

/// Whether a guess for a word is a coarse one, or in Dutch a compound with one. It is none if only its
/// capitals differ from the word's.
pub fn is_coarse(guess: &str, word: &str, words: &Words) -> bool {
    let (guess, word) = (plain(guess), plain(word));
    let (english, dutch) = COARSE.split_once("#language nl").unwrap_or((COARSE, ""));
    let list = if words.language == Language::Dutch { dutch } else { english };
    let is_there = list.lines().map(|line| line.trim_start_matches('+')).any(|line| {
        let start = line.strip_suffix('*');
        start.map_or(line == guess, |start| guess.starts_with(start))
    });
    let has_part = || {
        let parts = dutch::parts(words, &guess).unwrap_or_default();
        list.lines().filter_map(|line| line.strip_prefix('+')).any(|line| parts.contains(&line))
    };
    let is_compound = words.language == Language::Dutch && words.entry(&guess).is_none();
    guess != word && (is_there || is_compound && has_part())
}

/// The words of a stretch of text with their places: letters and digits, with an apostrophe or a
/// soft hyphen between two of them (SP1 parts, SP3 marks: hyphens, slashes, full stops,
/// underscores and the like part words). One that ends with a hyphen, as in "well- and badly made", has it.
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
        let hyphen = flat.heads().get(i) == Some(&'-') && !letter(i + 1);
        out.push((from, to, flat.text(start..i) + if hyphen { "-" } else { "" }));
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
        let right = |w: &str| is_right(w, &words, |_| false, |_| false);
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
            assert!(is_right(w, &words, |_| false, |_| false), "{w}");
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

    /// The guesses of the English list, as they were before there was a Dutch one.
    #[test]
    fn guesses_in_english() {
        let words = Words::parse(include_str!("../../words/english.txt"));
        assert_eq!(words.language(), Language::English);
        for (word, want) in [
            ("teh", "the tech eh th meh tea ted tee tel ten tet tex"),
            ("recieve", "receive relieve"),
            ("seperate", "separate"),
            ("dont", "don't donut don dot cont dent dint dolt dona done donn dons font mont wont"),
            ("hte", "the hate he ht ate gte hie hoe hue rte ute"),
            ("wich", "which winch witch mich rich wick wish with"),
            ("tommorow", ""),
            ("beleive", "believe"),
            ("jmps", "jumps amps imps umps"),
        ] {
            assert_eq!(guesses(word, &words).join(" "), want, "{word}");
        }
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
