//! What the copy that a shell keeps of a changed document has of its Word file.
//!
//! The copy is a file of WriteNow, which has a place for all that is seen and for nothing that this module's parent is
//! about. So the document stands behind it once more as .docx, for that alone, and with it what was left out of its
//! file when it was opened. WriteNow's files say themselves where their blocks are, so nobody minds what stands behind.

use std::collections::HashMap;
use std::sync::Arc;

use crate::document::{Document, Paragraph};
use crate::docx::to_docx;
use crate::docx_read::{self, Losses};
use crate::format::{CharFormat, LineSpacing, ParaFormat};
use crate::layout::Metrics;
use crate::of_word::OfCell;
use crate::units::Twips;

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
    let (file, beside) = match &doc.word {
        Some(word) => (to_docx(doc, &Unmeasured), beside(doc, &word.lines)),
        None => (Vec::new(), String::new()),
    };
    copy.extend(&file);
    copy.extend(beside.as_bytes());
    told.iter().for_each(|lost| copy.extend(lost.bytes()));
    [file.len(), beside.len()].iter().for_each(|length| copy.extend((*length as u32).to_le_bytes()));
    copy.extend(MARK);
}

/// What is only right with the heights of letters, or where a table is parted: the line spacing that is known in lines,
/// and then a line for each cell of a table.
fn beside(doc: &Document, lines: &[(u8, i32)]) -> String {
    let mut out: String = lines.iter().map(|(style, lines)| format!("{style} {lines};")).collect();
    paragraphs(&mut doc.clone(), &mut |p| {
        for cell in p.table_before.iter().flat_map(|table| &table.cells) {
            out.push('\n');
            cell.of_word.iter().for_each(|of_word| of_word.write(&mut out));
        }
    });
    out
}

/// Gives a document that was read from such a copy what stands behind it.
pub fn take(copy: &[u8], doc: &mut Document) -> Option<Told> {
    fn split(rest: &[u8], length: [u8; 4]) -> Option<(&[u8], &[u8])> {
        rest.split_at_checked(rest.len().checked_sub(u32::from_le_bytes(length) as usize)?)
    }
    let rest = copy.strip_suffix(MARK)?;
    let (rest, of_beside) = rest.split_last_chunk::<4>()?;
    let (rest, of_file) = rest.split_last_chunk::<4>()?;
    let (rest, agreed) = rest.split_last_chunk::<{ Losses::BYTES }>()?;
    let (rest, lost) = rest.split_last_chunk::<{ Losses::BYTES }>()?;
    let (rest, beside) = split(rest, *of_beside)?;
    let (_, file) = split(rest, *of_file)?;
    if !file.is_empty() {
        give(doc, docx_read::read(file, &[], &Unmeasured).ok()?.document);
        let mut beside = std::str::from_utf8(beside).ok()?.split('\n');
        let of_line = |line: &str| {
            let (style, lines) = line.split_once(' ')?;
            Some((style.parse().ok()?, lines.parse().ok()?))
        };
        Arc::make_mut(doc.word.as_mut()?).lines = beside.next()?.split(';').filter_map(of_line).collect();
        paragraphs(doc, &mut |p| {
            let Some(table) = &mut p.table_before else { return };
            for cell in &mut table.cells {
                cell.of_word = beside.next().and_then(OfCell::read).map(Arc::new);
            }
            if let Some(of_word) = table.cells.first().and_then(|cell| cell.of_word.as_ref()) {
                of_word.place.right(&mut table.ruler);
            }
        });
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
            style.para.iter_mut().zip(&other.para).for_each(|(own, other)| rule(own, other));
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
        let Some(other) = other else { return };
        rule(&mut p.format, &other.format);
        p.keeps_in_word = other.keeps_in_word;
        p.take_of_word(other);
    });
}

/// A ruler of the copy is rounded to whole points: this makes it what it was.
fn rule(own: &mut ParaFormat, other: &ParaFormat) {
    let measures = |f: &ParaFormat| {
        let (kind, lines) = match f.line_spacing {
            LineSpacing::Fixed(lines) => (0, lines),
            LineSpacing::Flexible(lines) => (1, lines),
        };
        let tabs = f.tabs.iter().flat_map(|tab| [(2 + tab.kind as i32, tab.position)]);
        let all = [(kind, lines), (0, f.left_margin), (0, f.first_line), (0, f.right_margin)];
        all.into_iter().chain(tabs).collect::<Vec<_>>()
    };
    let (rounded, exact) = (measures(own), measures(other));
    let is_near = |((kind, at), (other, exact)): (&(i32, Twips), &(i32, Twips))| {
        kind == other && (at.0 - exact.0).abs() < Twips::points(1).0
    };
    if rounded.len() == exact.len() && rounded.iter().zip(&exact).all(is_near) {
        let own_format = std::mem::replace(own, other.clone());
        (own.style, own.alignment, own.room) = (own_format.style, own_format.alignment, own_format.room);
    }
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
