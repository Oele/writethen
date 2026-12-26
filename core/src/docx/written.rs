//! A .docx that was written, and what its reader is told of it.

use crate::docx_read::{Loss, Losses};
use crate::words::Language;

/// The file, and what Word has no place for that somebody would miss there (docs/docx.md has the rest).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Written {
    pub bytes: Vec<u8>,
    /// How many pictures are in it only as QuickDraw's, because there was no PNG file of them.
    pub unseen: usize,
    /// Whether the pages are larger than Word's largest, and so are smaller in the file.
    pub too_large: bool,
    /// Whether the document has settings of WriteNow's own, which are gone when the file is opened again.
    pub own: bool,
}

impl Written {
    /// What of the document would be gone if this were its only file.
    pub fn lost(&self) -> Losses {
        let mut lost = Losses::default();
        lost.add(Loss::Unseen, self.unseen);
        lost.add(Loss::TooLarge, usize::from(self.too_large));
        lost.add(Loss::Own, usize::from(self.own));
        lost
    }

    /// What the user is told once the copy is saved, if there is anything to tell.
    pub fn said(&self, language: Language) -> Option<String> {
        let pictures = match self.unseen {
            0 => None,
            1 => Some("Word cannot show 1 picture in the copy. WriteThen still shows it.".to_owned()),
            n => Some(format!("Word cannot show {n} pictures in the copy. WriteThen still shows them.")),
        };
        let pages = "Word has no pages larger than 22 inches (56 cm), so those of the copy are smaller.";
        let said: Vec<_> = pictures
            .into_iter()
            .chain(self.too_large.then(|| pages.to_owned()))
            .map(|text| language.say(&text, ""))
            .collect();
        (!said.is_empty()).then(|| said.join(" "))
    }
}
