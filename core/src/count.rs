//! Edit ▸ Count… (spec/count.md, experiments N1 and N2): words, characters and paragraphs of the
//! main text, the headers and footers, the notes or the selection, as WriteNow counts them.

use crate::cluster::clusters;
use crate::document::special;

/// What was counted: the selection, or without one what the view shows (N2 headview, noteview).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Counted {
    #[default]
    Document,
    HeadersAndFooters,
    Footnotes,
    Selection,
}

/// What the dialog shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Count {
    pub of: Counted,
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
/// digits. A hyphen parts words, unlike for a double click. A page number, a date or a time that is
/// updated and the number before a note are one letter each (N2 page, marker, noteview).
fn in_word(chars: &[char], i: usize) -> bool {
    let beside = |of: fn(char) -> bool| i > 0 && of(chars[i - 1]) && chars.get(i + 1).is_some_and(|&c| of(c));
    match chars[i] {
        '\'' | '\u{2019}' => beside(char::is_alphanumeric),
        '.' | ',' => beside(|c| c.is_ascii_digit()),
        c => c.is_alphanumeric() || special::is_field(c),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// N1 and N2: what the dialog showed for each text typed into an empty document: words,
    /// characters, paragraphs, characters per word, words per paragraph.
    #[test]
    fn counts_as_writenow() {
        let cases: [(&str, [&str; 5]); 27] = [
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
            ("\u{2019}tis so", ["2", "8", "1", "2.5", "2"]),
            ("dogs\u{2019} tails", ["2", "12", "1", "4.5", "2"]),
            ("rock \u{2018}n\u{2019} roll", ["3", "14", "1", "3", "3"]),
            ("one\u{e010}two", ["1", "8", "1", "7", "1"]),
            ("one \u{e011} two", ["3", "10", "1", "2.33", "3"]),
            ("\u{e013}three", ["1", "7", "1", "6", "1"]),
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

    /// N2's logs, and what the dialog then showed: of what, words, characters, paragraphs, characters per
    /// word, words per paragraph. (notesall and allnote differ: docs/deviations.md.)
    #[test]
    fn lab_replay_counts() {
        use Counted::*;
        let cases = [
            ("head", Document, "2 8 1 3 2"),
            ("foot", Document, "2 8 1 3 2"),
            ("note", Document, "2 8 1 3 2"),
            ("headview", HeadersAndFooters, "1 9 1 5 1"),
            ("noteview", Footnotes, "1 7 1 6 1"),
            ("notesel", Selection, "1 4 0 4 n/a"),
            ("cellcaret", Document, "4 31 2 3 2"),
            ("cellsel", Selection, "1 4 0 4 n/a"),
            ("cells", Selection, "2 14 2 3 1"),
            ("all", Selection, "4 30 2 3 2"),
            ("page", Document, "1 8 1 7 1"),
            ("date", Document, "6 26 1 3 6"),
            ("marker", Document, "3 10 1 2.33 3"),
            ("line", Document, "2 9 2 3 1"),
            ("column", Document, "2 8 2 3 1"),
            ("allone", Selection, "2 7 0 3 n/a"),
            ("alltwo", Selection, "2 7 1 3 2"),
            ("allhead", Selection, "2 13 0 4.5 n/a"),
            ("notekeys", Selection, "2 11 0 5 n/a"),
            ("notelast", Selection, "2 9 0 4 n/a"),
            ("tabcell", Selection, "2 8 1 3 2"),
            ("allcell", Selection, "3 27 2 3.33 1.5"),
            ("shifted", Selection, "1 4 0 3 n/a"),
            ("triple", Selection, "1 4 1 3 1"),
        ];
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = crate::layout::ScreenMetrics::parse(&metrics);
        let mut failures = Vec::new();
        for (name, of, want) in cases {
            let Ok(log) = std::fs::read_to_string(lab.join(format!("docs/N2/{name}.log"))) else { continue };
            let mut s = crate::session::Session::new(&metrics);
            s.set_clock(crate::clock::Clock { year: 2026, month: 12, day: 24, hour: 7, minute: 30 });
            log.lines().for_each(|line| s.apply(line).unwrap_or_else(|e| panic!("{name}: {e}")));
            let c = s.count();
            let got = format!(
                "{} {} {} {} {}",
                c.words,
                c.characters,
                c.paragraphs,
                c.characters_per_word(),
                c.words_per_paragraph()
            );
            if (c.of, &*got) != (of, want) {
                failures.push(format!("{name}: WriteNow {of:?} {want}, ours {:?} {got}", c.of));
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }
}
