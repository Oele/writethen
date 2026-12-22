//! Find/Replace (spec/find.md, experiment S1): searching a story for a text with the window's
//! four options, and replacing.

use crate::document::{Position, Story};

/// The Find/Replace window's check boxes; all off at first.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FindOptions {
    pub backward: bool,
    pub wrap_around: bool,
    pub whole_word: bool,
    pub match_case: bool,
}

/// The story's characters in one list, with where each one is.
struct Flat {
    chars: Vec<char>,
    positions: Vec<Position>,
}

impl Flat {
    fn new(story: &Story) -> Flat {
        let mut chars = Vec::new();
        let mut positions = Vec::new();
        for (i, p) in story.paragraphs.iter().enumerate() {
            for (offset, c) in p.text().char_indices() {
                chars.push(c);
                positions.push(Position::new(i, offset));
            }
            // The paragraph mark, which a search text cannot hold.
            chars.push('\r');
            positions.push(Position::new(i, p.text().len()));
        }
        Flat { chars, positions }
    }

    /// The index of the first character at or after `at`.
    fn index(&self, at: Position) -> usize {
        self.positions.partition_point(|&p| p < at)
    }

    fn position(&self, index: usize) -> Position {
        self.positions
            .get(index)
            .copied()
            .unwrap_or_else(|| *self.positions.last().expect("a paragraph mark"))
    }

    fn matches_at(&self, at: usize, pattern: &[char], o: &FindOptions) -> bool {
        if pattern.is_empty() || at + pattern.len() > self.chars.len() {
            return false;
        }
        let same = |a: char, b: char| a == b || (!o.match_case && fold(a) == fold(b));
        if !pattern.iter().enumerate().all(|(i, &p)| same(self.chars[at + i], p)) {
            return false;
        }
        if o.whole_word {
            let before = at.checked_sub(1).map(|i| self.chars[i]);
            let after = self.chars.get(at + pattern.len()).copied();
            if before.is_some_and(char::is_alphanumeric) || after.is_some_and(char::is_alphanumeric) {
                return false;
            }
        }
        true
    }
}

fn fold(c: char) -> char {
    c.to_lowercase().next().unwrap_or(c)
}

/// Where Find finds `pattern`, given the selection (`start`, `end`): searching forward from the
/// selection's end, which with an insertion point is where it is, so that a match starting
/// there counts (S1 "atmatch"); backward, the last match that starts before the selection's
/// start. With Wrap Around the search goes on from the other end of the story. Returns the
/// match's start and end, or None ("Text not found.").
pub fn find(
    story: &Story,
    start: Position,
    end: Position,
    pattern: &str,
    o: &FindOptions,
) -> Option<(Position, Position)> {
    let flat = Flat::new(story);
    let pattern: Vec<char> = pattern.chars().collect();
    let n = flat.chars.len();
    let hit = |i: usize| (flat.position(i), flat.position(i + pattern.len()));
    if o.backward {
        let from = flat.index(start);
        let earlier = (0..from).rev().find(|&i| flat.matches_at(i, &pattern, o));
        let wrapped = || (from..n).rev().find(|&i| flat.matches_at(i, &pattern, o));
        earlier.or_else(|| if o.wrap_around { wrapped() } else { None }).map(hit)
    } else {
        let from = flat.index(end);
        let later = (from..n).find(|&i| flat.matches_at(i, &pattern, o));
        let wrapped = || (0..from).find(|&i| flat.matches_at(i, &pattern, o));
        later.or_else(|| if o.wrap_around { wrapped() } else { None }).map(hit)
    }
}

/// Every match of `pattern` in the story, from its start, not overlapping: what Replace All
/// replaces (S1 "all": also inside a longer word without Whole Word, with no change of case).
pub fn all_matches(story: &Story, pattern: &str, o: &FindOptions) -> Vec<(Position, Position)> {
    let flat = Flat::new(story);
    let pattern: Vec<char> = pattern.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < flat.chars.len() {
        if flat.matches_at(i, &pattern, o) {
            out.push((flat.position(i), flat.position(i + pattern.len())));
            i += pattern.len();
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

    /// S1's text and what each variant found, as offsets.
    #[test]
    fn s1() {
        let s = story("catalog Cat cat CAT cat.");
        let at = |o: usize| Position::new(0, o);
        let found = |from: usize, to: usize, pattern: &str, o: FindOptions| {
            find(&s, at(from), at(to), pattern, &o).map(|(a, b)| (a.offset, b.offset))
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
        assert_eq!(all_matches(&s, "cat", &none).len(), 5);
        assert_eq!(all_matches(&s, "cat", &FindOptions { whole_word: true, ..none }).len(), 4);
        assert_eq!(all_matches(&s, "cat", &FindOptions { match_case: true, ..none }).len(), 3);
    }

    #[test]
    fn across_paragraphs_and_at_the_end() {
        let s = story("one\rtwo cat");
        assert_eq!(
            find(&s, Position::new(0, 0), Position::new(0, 0), "cat", &FindOptions::default()),
            Some((Position::new(1, 4), Position::new(1, 7)))
        );
        assert_eq!(find(&s, Position::new(0, 0), Position::new(0, 0), "", &FindOptions::default()), None);
    }
}
