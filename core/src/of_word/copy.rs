//! What the copy that a shell keeps of a changed document has of its Word file.
//!
//! The copy is a file of WriteNow, which has a place for all that is seen and for nothing that this module's parent is
//! about. So the document stands behind it once more as .docx, for that alone, and with it what was left out of its
//! file when it was opened. WriteNow's files say themselves where their blocks are, so nobody minds what stands behind.

use std::collections::HashMap;

use crate::document::{Document, Paragraph};
use crate::docx::to_docx;
use crate::docx_read::{self, Losses};
use crate::format::CharFormat;
use crate::layout::Metrics;

/// The last bytes of such a copy.
const MARK: &[u8; 8] = b"\0OfWord\x01";

/// What would be lost of a file if the document were saved there, and what the user has agreed to lose.
pub type Told = [Losses; 2];

/// Nobody measures what is only looked through for what belongs to its text.
struct Unmeasured;

impl Metrics for Unmeasured {
    fn advance(&self, format: &CharFormat, _: char) -> f64 {
        f64::from(format.size) / 2.0
    }
}

/// Puts it behind a copy, if there is anything of a Word file to be put there.
pub fn add(copy: &mut Vec<u8>, doc: &Document, told: &Told) {
    if doc.word.is_none() && told.iter().all(Losses::is_empty) {
        return;
    }
    let file = if doc.word.is_some() { to_docx(doc, &Unmeasured) } else { Vec::new() };
    let from = copy.len();
    copy.extend(file);
    let length = (copy.len() - from) as u32;
    told.iter().for_each(|lost| copy.extend(lost.bytes()));
    copy.extend(length.to_le_bytes());
    copy.extend(MARK);
}

/// Gives a document that was read from such a copy what stands behind it.
pub fn take(copy: &[u8], doc: &mut Document) -> Option<Told> {
    let rest = copy.strip_suffix(MARK)?;
    let (rest, length) = rest.split_last_chunk::<4>()?;
    let (rest, agreed) = rest.split_last_chunk::<{ Losses::BYTES }>()?;
    let (rest, lost) = rest.split_last_chunk::<{ Losses::BYTES }>()?;
    let file = &rest[rest.len().checked_sub(u32::from_le_bytes(*length) as usize)?..];
    if !file.is_empty() {
        give(doc, docx_read::read(file, &[], &Unmeasured).ok()?.document);
    }
    Some([Losses::of_bytes(lost), Losses::of_bytes(agreed)])
}

/// Gives a document what the same one has of Word.
fn give(doc: &mut Document, mut from: Document) {
    for (style, other) in doc.styles.0.iter_mut().zip(&from.styles.0) {
        if let (Some(style), Some(other)) = (style, other)
            && style.name == other.name
        {
            style.chars.exact = other.chars.exact.clone();
        }
    }
    doc.word = from.word.take();
    let mut others = Vec::new();
    paragraphs(&mut from, &mut |p| others.push(p.clone()));
    let mut by_text: HashMap<&str, Vec<&Paragraph>> = HashMap::new();
    others.iter().rev().for_each(|p| by_text.entry(p.text()).or_default().push(p));
    // Of several with one text, each has its own. Headers stand more often in one of the two.
    paragraphs(doc, &mut |p| {
        let Some(same) = by_text.get_mut(p.text()) else { return };
        let other = if same.len() > 1 { same.pop() } else { same.last().copied() };
        other.iter().for_each(|other| p.take_of_word(other));
    });
}

/// All paragraphs, in all stories, in the order of the document.
fn paragraphs(doc: &mut Document, each: &mut impl FnMut(&mut Paragraph)) {
    let others = doc.headers.iter_mut().chain(&mut doc.footers).chain(&mut doc.footnotes);
    for p in std::iter::once(&mut doc.body).chain(others).flat_map(|story| &mut story.paragraphs) {
        let cells = p.table_before.iter_mut().flat_map(|table| &mut table.cells);
        cells.flat_map(|cell| &mut cell.story.paragraphs).for_each(&mut *each);
        each(p);
    }
}
