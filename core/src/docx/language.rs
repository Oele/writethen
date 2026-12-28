//! The language of text, which Word has to know to check its spelling. A document of WriteNow says nothing of it, and
//! the word lists are the shells' (spec/spelling.md), so a paragraph's small words tell.

use super::styles::is_language;
use crate::document::{Document, Paper, Story};
use crate::docx_read::primary;

/// A language that text is known by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Known {
    Dutch,
    English,
}

/// Words of which there is one in nearly every sentence, and hardly any in text in the other language, or in German,
/// French, Spanish or Danish.
const DUTCH: [&str; 58] = [
    "aan", "als", "bij", "dan", "dat", "deze", "dit", "door", "een", "eén", "één", "geen", "haar", "heb",
    "hebben", "heeft", "het", "hij", "hoe", "hun", "ik", "jij", "jouw", "kunnen", "maar", "meer", "met",
    "mijn", "moet", "naar", "niet", "niets", "nog", "omdat", "onze", "ook", "toen", "uit", "uw", "van",
    "veel", "voor", "waar", "waren", "wat", "wel", "werd", "wij", "worden", "wordt", "zei", "zich", "zij",
    "zijn", "zo", "zou", "zoals", "zullen",
];
const ENGLISH: [&str; 55] = [
    "about", "and", "are", "been", "but", "by", "could", "did", "every", "from", "has", "he", "how", "his",
    "if", "it", "its", "into", "my", "not", "our", "out", "she", "should", "than", "that", "the", "their",
    "them", "then", "there", "these", "they", "this", "those", "to", "were", "what", "when", "where",
    "which", "who", "will", "with", "would", "you", "your", "all", "any", "because", "before", "only",
    "other", "some", "such",
];

/// How many words of a text are among the small ones of either, and how many there are.
fn count(text: &str) -> [usize; 3] {
    let words =
        text.split(|c: char| !(c.is_alphabetic() || matches!(c, '\'' | '’'))).filter(|w| !w.is_empty());
    words.fold([0; 3], |[dutch, english, all], word| {
        let word = word.to_lowercase();
        let is_in = |list: &[&str]| usize::from(list.contains(&word.as_str()));
        [dutch + is_in(&DUTCH), english + is_in(&ENGLISH), all + 1]
    })
}

/// The language that a paragraph is clearly in: with two of its small words, a sixth of all, and few of the
/// other's.
pub(crate) fn of(text: &str) -> Option<Known> {
    let [dutch, english, all] = count(text);
    let clearly = |own: usize, other: usize| own >= 2 && own >= 3 * other && own * 6 >= all;
    match () {
        () if clearly(dutch, english) => Some(Known::Dutch),
        () if clearly(english, dutch) => Some(Known::English),
        () => None,
    }
}

/// The language of most of a document's text.
pub(super) fn of_most(doc: &Document) -> Option<Known> {
    fn add(story: &Story, sum: &mut [usize; 2]) {
        for p in &story.paragraphs {
            match of(p.text()) {
                Some(Known::Dutch) => sum[0] += p.text().len(),
                Some(Known::English) => sum[1] += p.text().len(),
                None => {}
            }
            p.table_before.iter().flat_map(|t| &t.cells).for_each(|cell| add(&cell.story, sum));
        }
    }
    let mut sum = [0; 2];
    let stories = [&doc.body].into_iter().chain(&doc.footnotes).chain(&doc.headers).chain(&doc.footers);
    stories.for_each(|story| add(story, &mut sum));
    match sum {
        [dutch, english] if dutch > english => Some(Known::Dutch),
        [_, english] if english > 0 => Some(Known::English),
        _ => None,
    }
}

/// What a file calls the languages of a document's text.
pub(super) struct Languages {
    /// That of most of it.
    main: Option<String>,
    of_file: Option<String>,
    american: bool,
}

impl Known {
    pub(crate) fn of_name(name: &str) -> Option<Known> {
        match primary(name).as_str() {
            "nl" => Some(Known::Dutch),
            "en" => Some(Known::English),
            _ => None,
        }
    }
}

impl Languages {
    pub(super) fn new(doc: &Document) -> Languages {
        // Where the paper is American so is the English.
        let american =
            [(Paper::LETTER.width, Paper::LETTER.height), (Paper::LETTER.height, Paper::LETTER.width)]
                .contains(&(doc.paper.width, doc.paper.height));
        let of_file = doc.word.as_ref().and_then(|word| word.language.clone());
        let mut languages = Languages { main: None, of_file, american };
        let known = of_most(doc).map(|known| languages.name(known).to_owned());
        // What is neither Dutch nor English is what the file said.
        let other = languages.of_file.clone().filter(|name| Known::of_name(name).is_none());
        languages.main = other.or(known).or_else(|| languages.of_file.clone());
        languages
    }

    pub(super) fn main(&self) -> Option<&str> {
        self.main.as_deref()
    }

    fn name(&self, known: Known) -> &str {
        match known {
            // There is Dutch from Belgium.
            _ if self.of_file.as_deref().and_then(Known::of_name) == Some(known) => {
                self.of_file.as_deref().unwrap_or_default()
            }
            Known::Dutch => "nl-NL",
            Known::English if self.american => "en-US",
            Known::English => "en-GB",
        }
    }

    /// That of text that is in another one than most of it. The paragraph around it is clearly in one of them, or not;
    /// a file of Word said something of the text itself, or nothing. Word itself often has it wrong between the two
    /// that are known here, so there the words count.
    pub(super) fn of_run<'a>(
        &'a self,
        around: Option<Known>,
        text: &str,
        said: Option<&'a str>,
    ) -> Option<&'a str> {
        let said = said.filter(|name| is_language(name));
        let name = match (around, said) {
            (None, said) => said?,
            (Some(known), None) => self.name(known),
            (Some(known), Some(said)) => match Known::of_name(said) {
                Some(other) if other != known && of(text) != Some(other) => self.name(known),
                _ => said,
            },
        };
        Some(name).filter(|name| Some(*name) != self.main())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_words_tell() {
        for text in [
            "Dank je voor je brief van 3 mei.",
            "Het was in de winter van 1962 dat mijn vader zag hoe de rivier dichtvroor.",
            "Dat schreef je ook al in april.",
        ] {
            assert_eq!(of(text), Some(Known::Dutch), "{text}");
        }
        for text in ["Thank you for your letter of 3 May.", "It was the winter that he saw the river freeze."]
        {
            assert_eq!(of(text), Some(Known::English), "{text}");
        }
        for text in [
            "",
            "12",
            "Hoofdstuk 1",
            "Water was in",
            "Es war im Winter, dass mein Vater sah, wie der Fluss zufror, und ich habe nichts gesagt.",
            "C'était en hiver que mon père a vu la rivière geler, et je n'ai rien dit de tout cela.",
            "Fue en el invierno cuando mi padre vio que el río se helaba, y no dije nada de ello.",
            "Det var om vinteren, og jeg har ikke sagt noget om det, for han skal have det i morgen.",
            "Mr. van der Berg met the people from Zijn and Haar",
        ] {
            assert_eq!(of(text), None, "{text}");
        }
    }

    #[test]
    fn most_of_the_text_tells_and_the_others_differ() {
        let dutch = "Het was in de winter van 1962 dat mijn vader zag hoe de rivier dichtvroor.";
        let english = "And that is what he said to them.";
        let mut doc = Document::from_text(&format!("{english}\n{dutch}\nHoofdstuk 1"), false);
        doc.paper = Paper::LETTER;
        let languages = Languages::new(&doc);
        assert_eq!(languages.main(), Some("nl-NL"));
        let other = |p: &str| languages.of_run(of(p), p, None);
        let others: Vec<_> = doc.body.paragraphs.iter().map(|p| other(p.text())).collect();
        assert_eq!(others, [Some("en-US"), None, None]);
        doc.paper.height = crate::units::Twips(16838);
        assert_eq!(Languages::new(&doc).of_run(of(english), english, None), Some("en-GB"));
        assert_eq!(Languages::new(&Document::from_text("Hoofdstuk 1", false)).main(), None);
    }
}
