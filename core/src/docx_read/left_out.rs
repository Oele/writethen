//! What of a .docx did not come into the document, and what its reader is told of that.

use crate::words::Language;

/// What of a file did not come into the document, or not as it was.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LeftOut {
    pub comments: usize,
    /// Stretches of text that a tracked change took out.
    pub deletions: usize,
    /// Pictures that cannot be shown. Words stand for most of them.
    pub pictures: usize,
    /// Charts, and drawings that are no pictures.
    pub drawings: usize,
    /// Documents within the document.
    pub documents: usize,
    /// Addresses that a link goes to and its text does not show.
    pub links: usize,
    /// Headers and footers that there is no place for: those of the first page of a section after the first, and
    /// those for pages that there are none of.
    pub bands: usize,
    /// Formulas, which came as text.
    pub formulas: usize,
    /// Lists and the like that Word draws, whose text came as paragraphs.
    pub diagrams: usize,
    /// Rows of tables that are longer than a page, whose text came as paragraphs.
    pub tall_rows: usize,
    /// Letters larger than a page, which are as large as WriteNow makes them.
    pub too_large: bool,
    /// Some of the file could not be read.
    pub damaged: bool,
}

impl LeftOut {
    /// What the user is told once the document is there, if there is anything to tell: what somebody would miss
    /// who has read it in Word. Links, formulas, diagrams and long rows are there, in another form (docs/docx.md).
    pub fn said(&self, language: Language) -> Option<String> {
        let say = |text: &str| language.say(text, "left out");
        let some = |count: usize, one: &str, more: String| match count {
            0 => None,
            1 => Some(say(one)),
            _ => Some(say(&more)),
        };
        let pictures = self.pictures + self.drawings;
        let parts = [
            some(self.comments, "1 comment", format!("{} comments", self.comments)),
            (self.deletions > 0).then(|| say("the text that was marked as deleted")),
            some(
                pictures,
                "1 picture that it cannot show",
                format!("{pictures} pictures that it cannot show"),
            ),
            some(self.bands, "1 header or footer", format!("{} headers or footers", self.bands)),
            some(self.documents, "1 document within it", format!("{} documents within it", self.documents)),
        ];
        let parts: Vec<String> = parts.into_iter().flatten().collect();
        let list = match parts.as_slice() {
            [] => None,
            [one] => Some(one.clone()),
            [first @ .., last] => Some(say(&format!("{} and {last}", first.join(", ")))),
        };
        let left_out = list.map(|list| language.say(&format!("WriteThen left out {list}."), ""));
        let damaged = "The file is damaged. What could be read of it is here.";
        let damaged = self.damaged.then(|| language.say(damaged, ""));
        let said: Vec<String> = damaged.into_iter().chain(left_out).collect();
        (!said.is_empty()).then(|| said.join(" "))
    }
}
