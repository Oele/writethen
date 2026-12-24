//! Find/Replace (spec/find.md, experiments S1 to S3): searching stories for a text with the
//! window's four options.

use std::ops::Range;

use crate::cluster::{Cluster, clusters, compose};
use crate::document::{Position, Story, special};

/// The Find/Replace window's check boxes; all off at first.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FindOptions {
    pub backward: bool,
    pub wrap_around: bool,
    pub whole_word: bool,
    pub match_case: bool,
}

/// What a reader sees as characters, one after another: the first code point of each, and what follows
/// it in the few that have more, such as an accent that Unicode has no letter with.
#[derive(Default)]
struct Letters {
    heads: Vec<char>,
    tails: Vec<(usize, String)>,
}

impl Letters {
    fn new(text: &str) -> Letters {
        let mut out = Letters::default();
        clusters(&compose(text)).for_each(|c| out.push(c));
        out
    }

    fn push(&mut self, cluster: Cluster) {
        if !cluster.is_several() {
            return self.heads.push(cluster.head);
        }
        let whole = compose(cluster.text());
        let mut chars = whole.chars();
        self.heads.push(chars.next().unwrap_or(cluster.head));
        if !chars.as_str().is_empty() {
            self.tails.push((self.heads.len() - 1, chars.as_str().to_owned()));
        }
    }

    fn tail(&self, i: usize) -> &str {
        self.tails.binary_search_by_key(&i, |t| t.0).map_or("", |k| &self.tails[k].1)
    }
}

/// What one of the window's fields stands for: they show a tab as ^T, a return as ^R and ^ as ^^
/// (S3 signs, caret, caretlow, retfind), and a ^ before anything else is one (caretsign).
pub fn field(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        let sign = match chars.peek() {
            Some('T' | 't') if c == '^' => '\t',
            Some('R' | 'r') if c == '^' => '\r',
            Some('^') if c == '^' => '^',
            _ => {
                out.push(c);
                continue;
            }
        };
        chars.next();
        out.push(sign);
    }
    out
}

/// What Find passes over, also in the middle of a match (S3 soft, notein, headin).
fn unseen(c: char) -> bool {
    matches!(c, special::SOFT_HYPHEN | special::FOOTNOTE | special::HEADER | special::FOOTER)
}

/// A place's characters in one list, with where each one starts and ends. The last is the mark of its
/// last paragraph.
pub(crate) struct Flat {
    letters: Letters,
    places: Vec<(Position, Position)>,
}

impl Flat {
    pub(crate) fn new(place: &Place) -> Flat {
        Flat::without(place, |_| false)
    }

    fn without(place: &Place, unseen: fn(char) -> bool) -> Flat {
        let paragraphs =
            place.story.paragraphs.iter().take(place.paragraphs.end).skip(place.paragraphs.start);
        let room = paragraphs.map(|p| p.text().len() + 1).sum();
        let mut letters = Letters { heads: Vec::with_capacity(room), tails: Vec::new() };
        let mut places = Vec::with_capacity(room);
        for (i, p) in place.story.paragraphs.iter().enumerate().take(place.paragraphs.end) {
            if i < place.paragraphs.start {
                continue;
            }
            for c in clusters(p.text()).filter(|c| !unseen(c.head)) {
                letters.push(c);
                places.push((Position::new(i, c.at), Position::new(i, c.at + c.text().len())));
            }
            letters.heads.push('\r');
            places.push((Position::new(i, p.text().len()), Position::new(i + 1, 0)));
        }
        Flat { letters, places }
    }

    /// The first code point of each character.
    pub(crate) fn heads(&self) -> &[char] {
        &self.letters.heads
    }

    pub(crate) fn text(&self, range: Range<usize>) -> String {
        range.flat_map(|i| std::iter::once(self.heads()[i]).chain(self.letters.tail(i).chars())).collect()
    }

    /// The index of the first character at or after `at`.
    fn index(&self, at: Position) -> usize {
        self.places.partition_point(|p| p.0 < at)
    }

    /// Where some of the characters start and end.
    pub(crate) fn span(&self, range: Range<usize>) -> (Position, Position) {
        (self.places[range.start].0, self.places[range.end - 1].1)
    }

    fn matches_at(&self, at: usize, pattern: &Letters, o: &FindOptions) -> bool {
        let (chars, length) = (self.heads(), pattern.heads.len());
        if length == 0 || at + length >= chars.len() {
            return false;
        }
        let same = |a: char, b: char| a == b || (!o.match_case && fold(a) == fold(b));
        if !pattern.heads.iter().enumerate().all(|(i, &p)| same(chars[at + i], p)) {
            return false;
        }
        // An accent of its own counts as little without Match Case as one in the letter, and so does
        // what says whether a sign is shown as an emoji.
        let counts = |c: &char| o.match_case || !matches!(c, '\u{300}'..='\u{36f}' | '\u{fe0e}' | '\u{fe0f}');
        let rest = |letters: &Letters, i: usize| letters.tail(i).chars().filter(counts).collect::<String>();
        let more = !(self.letters.tails.is_empty() && pattern.tails.is_empty());
        if more && (0..length).any(|i| rest(&self.letters, at + i) != rest(pattern, i)) {
            return false;
        }
        if o.whole_word {
            // Letters and digits go on a word, and so does an apostrophe between two of them;
            // hyphens and underscores do not (S2 words, quotes), nor a return in the match (S3 caretword).
            let word = |i: usize| chars.get(i).is_some_and(|c| c.is_alphanumeric());
            let apostrophe = |i: usize| matches!(chars.get(i), Some('\'' | '\u{2019}'));
            let end = at + length;
            let goes_back = at > 0 && (word(at - 1) || at > 1 && apostrophe(at - 1) && word(at - 2));
            let goes_on = word(end) || apostrophe(end) && word(end + 1);
            if word(at) && goes_back || word(end - 1) && goes_on {
                return false;
            }
        }
        true
    }
}

/// Letters that differ only in case or accents are the same without Match Case (S2 accent: é
/// found é, É, e and E; accento: o found ø too), and so are straight, curly and
/// French quotation marks, but not those on the line (S3 apos, quotes, guillemets, lowquotes): typing
/// makes curly ones in the text, but not in the window's field. So are the
/// letters that Mac OS Roman lacks, as far as the languages in Latin letters have them.
fn fold(c: char) -> char {
    match c.to_lowercase().next().unwrap_or(c) {
        'à' | 'á' | 'â' | 'ä' | 'ã' | 'å' | 'ā' | 'ă' | 'ą' => 'a',
        'ç' | 'ć' | 'ĉ' | 'ċ' | 'č' => 'c',
        'ď' | 'đ' => 'd',
        'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ĕ' | 'ė' | 'ę' | 'ě' => 'e',
        'ĝ' | 'ğ' | 'ġ' | 'ģ' => 'g',
        'ĥ' | 'ħ' => 'h',
        'ì' | 'í' | 'î' | 'ï' | 'ĩ' | 'ī' | 'ĭ' | 'į' | 'ı' => 'i',
        'ĵ' => 'j',
        'ķ' => 'k',
        'ĺ' | 'ļ' | 'ľ' | 'ŀ' | 'ł' => 'l',
        'ñ' | 'ń' | 'ņ' | 'ň' => 'n',
        'ò' | 'ó' | 'ô' | 'ö' | 'õ' | 'ø' | 'ō' | 'ŏ' | 'ő' => 'o',
        'ŕ' | 'ŗ' | 'ř' => 'r',
        'ś' | 'ŝ' | 'ş' | 'š' | 'ș' => 's',
        'ţ' | 'ť' | 'ŧ' | 'ț' => 't',
        'ù' | 'ú' | 'û' | 'ü' | 'ũ' | 'ū' | 'ŭ' | 'ů' | 'ű' | 'ų' => 'u',
        'ŵ' => 'w',
        'ý' | 'ÿ' | 'ŷ' => 'y',
        'ź' | 'ż' | 'ž' => 'z',
        '‘' | '’' => '\'',
        '“' | '”' | '«' | '»' => '"',
        '\u{a0}' => ' ', // S3 hard, hardcase
        c => c,
    }
}

/// A stretch of paragraphs a search goes through: a whole story, or the main text between two
/// tables.
pub struct Place<'a> {
    pub story: &'a Story,
    pub paragraphs: Range<usize>,
}

/// Where Find finds `pattern` in `places`, which it goes through as one text, given the selection
/// (`start`, `end`) in the place `at`: searching forward from the selection's end, which with an
/// insertion point is where it is, so that a match starting there counts (S1 "atmatch");
/// backward, the last match that starts before the selection's start. With Wrap Around the
/// search goes on from the other end. Returns the match's place, start and end, or None
/// ("Text not found.").
pub fn find(
    places: &[Place],
    at: usize,
    start: Position,
    end: Position,
    pattern: &str,
    o: &FindOptions,
) -> Option<(usize, Position, Position)> {
    let pattern = Letters::new(&field(pattern));
    let search = |place: usize, before: Option<Position>, after: Option<Position>| {
        let flat = Flat::without(&places[place], unseen);
        let from = after.map_or(0, |p| flat.index(p));
        let to = before.map_or(flat.heads().len(), |p| flat.index(p));
        let mut starts = from..to;
        let hit = |i: &usize| flat.matches_at(*i, &pattern, o);
        let i = if o.backward { starts.rfind(hit) } else { starts.find(hit) }?;
        let (start, end) = flat.span(i..i + pattern.heads.len());
        Some((place, start, end))
    };
    if o.backward {
        let earlier =
            || search(at, Some(start), None).or_else(|| (0..at).rev().find_map(|k| search(k, None, None)));
        let wrapped = || {
            let rest = (at + 1..places.len()).rev().find_map(|k| search(k, None, None));
            rest.or_else(|| search(at, None, Some(start)))
        };
        earlier().or_else(|| if o.wrap_around { wrapped() } else { None })
    } else {
        let later = || {
            search(at, None, Some(end)).or_else(|| (at + 1..places.len()).find_map(|k| search(k, None, None)))
        };
        let wrapped = || (0..at).find_map(|k| search(k, None, None)).or_else(|| search(at, Some(end), None));
        later().or_else(|| if o.wrap_around { wrapped() } else { None })
    }
}

/// Every match of `pattern` in a place, from its start, not overlapping: what Replace All
/// replaces (S1 "all": also inside a longer word without Whole Word, with no change of case).
pub fn all_matches(place: &Place, pattern: &str, o: &FindOptions) -> Vec<(Position, Position)> {
    let flat = Flat::without(place, unseen);
    let pattern = Letters::new(&field(pattern));
    let mut out = Vec::new();
    let mut i = 0;
    while i < flat.heads().len() {
        if flat.matches_at(i, &pattern, o) {
            out.push(flat.span(i..i + pattern.heads.len()));
            i += pattern.heads.len();
        } else {
            i += 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::CharFormat;

    fn story(text: &str) -> Story {
        let mut s = Story::default();
        s.insert(Position::new(0, 0), text, &CharFormat::default());
        s
    }

    /// The fields' signs (S3), and the marks that Find goes over or leaves.
    #[test]
    fn signs() {
        assert_eq!(field("a^Tb^rc^^T^x^"), "a\tb\rc^T^x^");
        let s = story("one\rtwo\u{a0}three\r");
        let places = [Place { story: &s, paragraphs: 0..3 }];
        let all = |pattern: &str, o: FindOptions| {
            let ends = |(a, b): (Position, Position)| ((a.paragraph, a.offset), (b.paragraph, b.offset));
            all_matches(&places[0], pattern, &o).into_iter().map(ends).collect::<Vec<_>>()
        };
        let none = FindOptions::default();
        // The mark of the last paragraph has to stay: it is none of them.
        assert_eq!(all("^R", none), [((0, 3), (1, 0)), ((1, 10), (2, 0))]);
        assert_eq!(all("e^rt", FindOptions { whole_word: true, ..none }), []);
        assert_eq!(all("one^r", FindOptions { whole_word: true, ..none }), [((0, 0), (1, 0))]);
        assert_eq!(all("two three", none), [((1, 0), (1, 10))]);
        assert_eq!(all("two three", FindOptions { match_case: true, ..none }), []);
    }

    /// S1's text and what each variant found, as offsets.
    #[test]
    fn s1() {
        let s = story("catalog Cat cat CAT cat.");
        let at = |o: usize| Position::new(0, o);
        let whole = [Place { story: &s, paragraphs: 0..1 }];
        let found = |from: usize, to: usize, pattern: &str, o: FindOptions| {
            find(&whole, 0, at(from), at(to), pattern, &o).map(|(_, a, b)| (a.offset, b.offset))
        };
        let none = FindOptions::default();
        assert_eq!(found(0, 0, "cat", none), Some((0, 3)));
        assert_eq!(found(0, 3, "cat", none), Some((8, 11)));
        assert_eq!(found(0, 0, "cat", FindOptions { whole_word: true, ..none }), Some((8, 11)));
        assert_eq!(found(0, 0, "Cat", FindOptions { match_case: true, ..none }), Some((8, 11)));
        let both = FindOptions { whole_word: true, match_case: true, ..none };
        assert_eq!(found(0, 0, "cat", both), Some((12, 15)));
        assert_eq!(found(24, 24, "cat", FindOptions { backward: true, ..none }), Some((20, 23)));
        let backcase = FindOptions { backward: true, match_case: true, ..none };
        assert_eq!(found(24, 24, "CAT", backcase), Some((16, 19)));
        assert_eq!(found(24, 24, "cat", none), None);
        assert_eq!(found(24, 24, "cat", FindOptions { wrap_around: true, ..none }), Some((0, 3)));
        assert_eq!(found(8, 8, "cat", none), Some((8, 11)));
        assert_eq!(found(0, 7, "cat", none), Some((8, 11)));
        assert_eq!(found(0, 0, "xyz", none), None);
        assert_eq!(all_matches(&whole[0], "cat", &none).len(), 5);
        assert_eq!(all_matches(&whole[0], "cat", &FindOptions { whole_word: true, ..none }).len(), 4);
        assert_eq!(all_matches(&whole[0], "cat", &FindOptions { match_case: true, ..none }).len(), 3);
    }

    /// S2 accent, accentcase, accento, words and quotes.
    #[test]
    fn accents_and_words() {
        let count = |text: &str, pattern: &str, o: FindOptions| {
            let s = story(text);
            all_matches(&Place { story: &s, paragraphs: 0..1 }, pattern, &o).len()
        };
        let none = FindOptions::default();
        assert_eq!(count("é É e E", "é", none), 4);
        assert_eq!(count("é É e E", "e", none), 4);
        assert_eq!(count("é É e E", "e", FindOptions { match_case: true, ..none }), 1);
        assert_eq!(count("ö o ø ç c ñ n", "o", none), 3);
        // The same for letters a file of WriteNow's cannot have.
        assert_eq!(count("Łódź łódź LODZ Lodz Łodź", "lodz", none), 5);
        assert_eq!(count("ПРИВЕТ, привет 😀", "Привет", none), 2);
        assert_eq!(count("→ 😀😁 →", "😁", none), 1);
        let word = FindOptions { whole_word: true, ..none };
        assert_eq!(count("cat’s cat-tail cat_x cat9 9cat cat. (cat) cat,cat cat/cat", "cat", word), 8);
        assert_eq!(count("‘cat’ x’cat cat’ cat’s don’t", "cat", word), 2);
    }

    #[test]
    fn across_paragraphs_and_at_the_end() {
        let s = story("one\rtwo cat");
        let whole = [Place { story: &s, paragraphs: 0..2 }];
        let start = Position::new(0, 0);
        let none = FindOptions::default();
        assert_eq!(
            find(&whole, 0, start, start, "cat", &none),
            Some((0, Position::new(1, 4), Position::new(1, 7)))
        );
        assert_eq!(find(&whole, 0, start, start, "", &none), None);
        // In several places, as one text.
        let t = story("cat");
        let places = [
            Place { story: &t, paragraphs: 0..1 },
            Place { story: &s, paragraphs: 0..2 },
            Place { story: &t, paragraphs: 0..1 },
        ];
        let from = |at: usize, backward: bool, wrap_around: bool| {
            let o = FindOptions { backward, wrap_around, ..none };
            find(&places, at, Position::new(0, 0), Position::new(0, 3), "cat", &o).map(|f| f.0)
        };
        assert_eq!(
            [from(0, false, false), from(1, false, false), from(2, false, false)],
            [Some(1), Some(1), None]
        );
        assert_eq!(
            [from(2, false, true), from(2, true, false), from(1, true, false)],
            [Some(0), Some(1), Some(0)]
        );
        assert_eq!([from(0, true, false), from(0, true, true)], [None, Some(2)]);
    }
}
