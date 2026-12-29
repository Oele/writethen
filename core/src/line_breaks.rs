//! Whether the lines of a text file were broken by hand. WriteNow asks that of each (spec/editing.md); the text often
//! shows it by itself.

/// No program breaks lines that are shorter than this, or leaves longer ones, when it breaks them by hand.
const USUAL: std::ops::RangeInclusive<usize> = 40..=100;
/// Hardly a word is longer: what is may be an address on the Web, which has a line of its own in a list.
const LONGEST_WORD: usize = 25;
/// How much of the text is shown with the question.
const SAMPLE_LINES: usize = 6;

/// What a text file's lines are.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineBreaks {
    /// Whether only an empty line parts its paragraphs, as `Document::from_text` takes it; none where the text does not
    /// tell.
    pub by_hand: Option<bool>,
    /// What is more likely then.
    pub likely: bool,
    /// A few lines of it as paragraphs, when each line is one and when only an empty line parts them.
    pub samples: [Vec<String>; 2],
}

/// The text's paragraphs, with a return between them. With `by_hand` a line end between two lines with text becomes a
/// space, unless there is one already.
pub fn paragraphs(text: &str, by_hand: bool) -> String {
    let text = text.replace("\r\n", "\r").replace('\n', "\r");
    let mut joined = String::with_capacity(text.len());
    let mut lines = text.split('\r').peekable();
    while let Some(line) = lines.next() {
        joined.push_str(line);
        let Some(next) = lines.peek() else { break };
        if !by_hand || line.is_empty() || next.is_empty() {
            joined.push('\r');
        } else if !line.ends_with(' ') {
            joined.push(' ');
        }
    }
    joined
}

impl LineBreaks {
    pub fn of(text: &str) -> LineBreaks {
        let text = text.replace("\r\n", "\n").replace('\r', "\n");
        let lines: Vec<&str> = text.split('\n').collect();
        let length = |line: &str| line.trim_end().chars().count();
        let longest = lines.iter().map(|line| length(line)).max().unwrap_or(0);
        // Of two lines with text the first was broken by hand if the next one's first word had no room on it. The next
        // one then often begins in the middle of a sentence, and in a poem with a capital.
        let (mut pairs, mut full, mut small) = (0, 0, 0);
        for pair in lines.windows(2).filter(|pair| pair.iter().all(|line| !line.trim().is_empty())) {
            let word = pair[1].split_whitespace().next().unwrap_or("");
            pairs += 1;
            // Nor do lines with fields go on, however alike they are in length.
            let inside = word.trim_end_matches(|c: char| !c.is_alphanumeric());
            let has_fields = pair[1].trim().contains('\t') || inside.contains([',', ';', '@']);
            if has_fields || word.chars().count() > LONGEST_WORD {
                continue;
            }
            full += usize::from(length(pair[0]) + 1 + word.chars().count() > longest);
            small += usize::from(word.starts_with(char::is_lowercase));
        }
        let goes_on = small * 3 >= pairs;
        let by_hand = if pairs == 0 || !USUAL.contains(&longest) || full * 10 <= pairs * 3 {
            Some(false)
        } else {
            (pairs >= 3 && goes_on && full * 10 >= pairs * 9).then_some(true)
        };
        let first =
            lines.windows(2).position(|pair| pair.iter().all(|line| !line.trim().is_empty())).unwrap_or(0);
        let sample = lines[first..].iter().take(SAMPLE_LINES).copied().collect::<Vec<_>>().join("\n");
        let samples = [false, true].map(|by_hand| {
            paragraphs(sample.trim_end(), by_hand)
                .split('\r')
                .map(str::to_owned)
                .filter(|p| !p.is_empty())
                .collect()
        });
        LineBreaks { by_hand, likely: by_hand.unwrap_or(goes_on && full * 2 > pairs), samples }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LETTER: &str = "Dear Ann,\n\nThank you for the parcel that you sent me last week. It came on\n\
        Monday, with everything in it as it should be, and the children were\n\
        very glad with the books. They have read the first of them already,\n\
        and ask for more.\n\nWith kind regards,\n\nBob\n";

    #[test]
    fn what_the_lines_show() {
        let told = |text: &str| LineBreaks::of(text).by_hand;
        assert_eq!(told(LETTER), Some(true));
        assert_eq!(told(&LETTER.replace('\n', "\r\n")), Some(true));
        // One paragraph a line, as programs save a letter now.
        assert_eq!(told(&paragraphs(LETTER, true).replace('\r', "\n")), Some(false));
        for list in [
            "",
            "One",
            "One\n\nTwo\n\nThree",
            "Milk\nBread\nA pound of apples",
            "Name\tCity\nAnn\tParis\nBob\tRome",
            "https://example.com/a-page-with-a-long-name\nhttps://example.com/another-long-name\n\
                https://example.com/and-one-page-more\nhttps://example.com/the-last-of-these-pages",
            "ann@example.com,Ann Alder,12 Long Street\nbob@example.com,Bob Birch,1 Short Street\n\
                cas@example.com,Cas Cedar,5 Other Street\ndee@example.com,Dee Elder,9 Little Lane",
            "de-1001\tblue garden chair\t25.00 euros each\nde-1002\tgreen garden chair\t25.00 euros each\n\
                de-1003\tyellow garden chair\t27.00 euros each\nde-1004\tred garden chair\t27.00 euros each",
        ] {
            assert_eq!(told(list), Some(false), "{list}");
        }
        // The lines of an address and a poem end where they like.
        let poem = "The curfew tolls the knell of parting day,\nThe lowing herd winds slowly o'er the lea,\n\
            The plowman homeward plods his weary way,\nAnd leaves the world to darkness and to me.";
        assert_eq!(told(poem), None);
        let two = "This is the first line of a note, which goes on in\nthe second.";
        let looked = LineBreaks::of(two);
        assert_eq!((looked.by_hand, looked.likely), (None, true));
        assert_eq!(looked.samples[0].len(), 2);
        assert_eq!(looked.samples[1], ["This is the first line of a note, which goes on in the second."]);
    }
}
