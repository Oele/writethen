//! What a reader sees as one character: a letter with accents of its own, a flag, a family of five
//! code points (Unicode's extended grapheme clusters, UAX 29). The insertion point is never inside
//! one, and it has one format. Every character of Mac OS Roman is one by itself.

use std::borrow::Cow;

use unicode_normalization::char::compose as composed;
use unicode_segmentation::{GraphemeCursor, UnicodeSegmentation};

use crate::document::special;

/// The first accent: before it nothing goes together.
const FIRST: char = '\u{300}';

/// Whether a character goes together with none, beside another of these: the ones of most text, to be
/// told at a look. Latin, typographic signs, Greek, Cyrillic.
#[inline]
fn plain(c: char) -> bool {
    c < FIRST || matches!(c, '\u{2010}'..='\u{2027}' | '\u{370}'..='\u{482}' | '\u{48a}'..='\u{52f}')
}

/// Whether two characters side by side are apart whatever is around them. What WriteThen keeps markers,
/// fields and pictures as stands by itself, and so does a space, which lines are broken at.
fn apart(a: char, b: char) -> bool {
    let own = |c: char| c == ' ' || special::is_private(c);
    plain(a) && plain(b) || own(a) || own(b)
}

/// Where the character that starts at `at` ends.
pub fn end(text: &str, at: usize) -> usize {
    let rest = &text[at..];
    let mut chars = rest.chars();
    let Some(first) = chars.next() else { return at };
    let one = first.len_utf8();
    if chars.next().is_none_or(|next| apart(first, next)) {
        return at + one;
    }
    let cluster = rest.graphemes(true).next().map_or(one, str::len);
    at + cuts(&rest[..cluster]).next().unwrap_or(cluster)
}

/// Where a cluster of Unicode's has characters that are apart all the same: an Arabic number sign takes
/// what follows along, also a space or a marker.
fn cuts(cluster: &str) -> impl DoubleEndedIterator<Item = usize> {
    let before = |at: usize| cluster[..at].chars().next_back();
    cluster.char_indices().filter(move |&(at, c)| before(at).is_some_and(|b| apart(b, c))).map(|(at, _)| at)
}

/// Where the character that ends at `at` starts.
pub fn start(text: &str, at: usize) -> usize {
    let mut chars = text[..at].chars();
    let Some(last) = chars.next_back() else { return at };
    let one = at - last.len_utf8();
    if chars.next_back().is_none_or(|before| apart(before, last)) {
        return one;
    }
    let mut cursor = GraphemeCursor::new(at, text.len(), true);
    let start = cursor.prev_boundary(text, 0).ok().flatten().unwrap_or(one);
    start + cuts(&text[start..at]).next_back().unwrap_or(0)
}

/// Whether a character ends and another starts at `at`.
pub fn is_edge(text: &str, at: usize) -> bool {
    match (text[..at].chars().next_back(), text[at..].chars().next()) {
        (Some(a), Some(b)) => {
            apart(a, b) || GraphemeCursor::new(at, text.len(), true).is_boundary(text, 0).unwrap_or(true)
        }
        _ => true,
    }
}

/// `at`, or where the character ends that it is inside.
pub fn next_edge(text: &str, mut at: usize) -> usize {
    while !is_edge(text, at) {
        at += text[at..].chars().next().map_or(0, char::len_utf8);
    }
    at
}

/// What a reader sees as one character, and where it is in its text.
#[derive(Clone, Copy, Debug)]
pub struct Cluster<'a> {
    pub at: usize,
    pub end: usize,
    /// The first of its code points, which says what kind it is: a letter, a digit or something else.
    pub head: char,
    text: &'a str,
}

impl<'a> Cluster<'a> {
    pub fn text(&self) -> &'a str {
        &self.text[self.at..self.end]
    }

    /// Whether it has more than one code point.
    pub fn is_several(&self) -> bool {
        self.end - self.at > self.head.len_utf8()
    }
}

/// The characters of a text from `from` on.
pub fn clusters_from(text: &str, from: usize) -> impl Iterator<Item = Cluster<'_>> {
    let mut chars = text[from..].chars();
    let mut next = chars.next();
    let mut at = from;
    std::iter::from_fn(move || {
        let head = next?;
        let start = at;
        at += head.len_utf8();
        next = chars.next();
        if next.is_some_and(|c| !apart(head, c)) {
            let end = end(text, start);
            while at < end {
                at += next.map_or(1, char::len_utf8);
                next = chars.next();
            }
        }
        Some(Cluster { at: start, end: at, head, text })
    })
}

pub fn clusters(text: &str) -> impl Iterator<Item = Cluster<'_>> {
    clusters_from(text, 0)
}

/// Counts a character once, however many code points it has: asked for some of a text's code points, from
/// the first on, it knows the ones that belong to the same character as the last.
pub struct Once<'a> {
    ends: Box<dyn Iterator<Item = usize> + 'a>,
    /// Where the character ends that was asked for last.
    end: usize,
}

impl Once<'_> {
    pub fn new(text: &str) -> Once<'_> {
        Once { ends: Box::new(clusters(text).map(|cluster| cluster.end)), end: 0 }
    }

    /// Whether the code point at `at` is of another character than the one asked for before.
    pub fn is_new(&mut self, at: usize) -> bool {
        let new = at >= self.end;
        if new {
            self.end = self.ends.find(|&end| end > at).unwrap_or(usize::MAX);
        }
        new
    }
}

/// Text with one character for a letter and its accents, where Unicode has one: Mac OS Roman has é, not e
/// and an accent. macOS gives the names of files with the two apart.
pub fn compose(text: &str) -> Cow<'_, str> {
    if text.chars().all(|c| c < FIRST) {
        return text.into();
    }
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        push(&mut out, c);
    }
    out.into()
}

/// The one character for `before` and `c` behind it, if there is one: é for e and an accent of its own.
pub fn joined(before: Option<char>, c: char) -> Option<char> {
    if c < FIRST { None } else { composed(before?, c) }
}

/// Adds a character to a text, as `compose` does.
pub fn push(text: &mut String, c: char) {
    let c = match c {
        // Signs that Unicode has twice.
        '\u{2126}' => 'Ω',
        '\u{212a}' => 'K',
        '\u{212b}' => 'Å',
        c => c,
    };
    match joined(text.chars().next_back(), c) {
        Some(both) => {
            text.pop();
            text.push(both);
        }
        None => text.push(c),
    }
}

#[cfg(test)]
pub(crate) mod tests;
