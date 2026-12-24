//! Edit ▸ Count… (spec/count.md, experiment N1): words, characters and paragraphs of the
//! document or of the selection, as WriteNow counts them.

use crate::cluster::clusters;
use crate::document::special;

/// What the dialog shows. `entire` is whether the whole document was counted, not a selection.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Count {
    pub entire: bool,
    pub words: usize,
    pub characters: usize,
    pub paragraphs: usize,
    /// The characters within words, for the characters per word.
    pub letters: usize,
}

impl Count {
    /// "Characters per word", as the dialog writes it.
    pub fn characters_per_word(&self) -> String {
        average(self.letters, self.words)
    }

    /// "Words per paragraph", as the dialog writes it.
    pub fn words_per_paragraph(&self) -> String {
        average(self.words, self.paragraphs)
    }
}

/// With at most two decimals: 4.33, 4.5, 3; "n/a" without anything to divide by.
fn average(sum: usize, n: usize) -> String {
    if n == 0 {
        return "n/a".to_owned();
    }
    let text = format!("{:.2}", sum as f64 / n as f64);
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// Counts pieces of text, each with whether its paragraph's end is counted with it: the mark, or
/// the end of the document. An end is a character; the paragraph counts when the piece before
/// its end is not empty.
pub fn count<'a>(pieces: impl IntoIterator<Item = (&'a str, bool)>) -> Count {
    let mut count = Count::default();
    for (text, end) in pieces {
        // Footnote references and soft hyphens are no characters.
        let chars: Vec<char> = clusters(text).map(|c| c.head).filter(|&c| !uncounted(c)).collect();
        count.characters += chars.len() + usize::from(end);
        count.paragraphs += usize::from(end && !chars.is_empty());
        let mut inside = false;
        for i in 0..chars.len() {
            let word = in_word(&chars, i);
            count.words += usize::from(word && !inside);
            count.letters += usize::from(word);
            inside = word;
        }
    }
    count
}

fn uncounted(c: char) -> bool {
    matches!(
        c,
        special::FOOTNOTE | special::HEADER | special::FOOTER | special::SOFT_HYPHEN | special::GRAPHIC
    )
}

/// Letters and digits, an apostrophe between two of them, and a full stop or comma between two
/// digits. A hyphen parts words, unlike for a double click.
fn in_word(chars: &[char], i: usize) -> bool {
    let beside = |of: fn(char) -> bool| i > 0 && of(chars[i - 1]) && chars.get(i + 1).is_some_and(|&c| of(c));
    match chars[i] {
        '\'' | '\u{2019}' => beside(char::is_alphanumeric),
        '.' | ',' => beside(|c| c.is_ascii_digit()),
        c => c.is_alphanumeric(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// N1: what the dialog showed for each text typed into an empty document: words,
    /// characters, paragraphs, characters per word, words per paragraph.
    #[test]
    fn counts_as_writenow() {
        let cases: [(&str, [&str; 5]); 21] = [
            ("", ["0", "1", "0", "n/a", "n/a"]),
            ("a", ["1", "2", "1", "1", "1"]),
            ("Hello world", ["2", "12", "1", "5", "2"]),
            ("one  two ", ["2", "10", "1", "3", "2"]),
            ("  one", ["1", "6", "1", "3", "1"]),
            ("   ", ["0", "4", "1", "n/a", "0"]),
            ("don\u{2019}t stop", ["2", "11", "1", "4.5", "2"]),
            ("well-known fact", ["3", "16", "1", "4.33", "3"]),
            ("3.14 and 1,000", ["3", "15", "1", "4", "3"]),
            ("123 456", ["2", "8", "1", "3", "2"]),
            ("one, two; three.", ["3", "17", "1", "3.67", "3"]),
            ("one,two.three", ["3", "14", "1", "3.67", "3"]),
            ("a/b c&d", ["4", "8", "1", "1", "4"]),
            ("one\u{2014}two", ["2", "8", "1", "3", "2"]),
            ("one - two", ["2", "10", "1", "3", "2"]),
            ("!!! ???", ["0", "8", "1", "n/a", "0"]),
            ("one\ttwo", ["2", "8", "1", "3", "2"]),
            ("one\rtwo", ["2", "8", "2", "3", "1"]),
            ("one\r\r\rtwo", ["2", "10", "2", "3", "1"]),
            ("one\r", ["1", "5", "1", "3", "1"]),
            ("mis\u{ad}take", ["1", "8", "1", "7", "1"]),
        ];
        for (text, want) in cases {
            let c = count(text.split('\r').map(|p| (p, true)));
            let numbers = [c.words, c.characters, c.paragraphs].map(|n| n.to_string());
            let got =
                [&numbers[0], &numbers[1], &numbers[2], &c.characters_per_word(), &c.words_per_paragraph()];
            assert_eq!(got, want, "{text:?}");
        }
    }

    /// N1 select, part, middle, twoparas: a selection has no end of its own, and a mark counts a
    /// paragraph only with text before it in the selection.
    #[test]
    fn counts_a_selection() {
        let numbers = |c: Count| (c.words, c.characters, c.paragraphs);
        assert_eq!(numbers(count([("three", false)])), (1, 5, 0));
        assert_eq!(numbers(count([("ee", false)])), (1, 2, 0));
        assert_eq!(numbers(count([(" two", false)])), (1, 4, 0));
        assert_eq!(numbers(count([("", true), ("two", false)])), (1, 4, 0));
    }
}
