//! Headers and footers that begin where a page does.

use super::Band;
use crate::document::{Attached, Document, Marks, Paragraph, Story, special};
use crate::format::{CharFormat, VerticalPosition};
use crate::layout::Metrics;
use crate::print::{Starts, Top, starts};

/// Word shows on a page the headers and footers of the section at its top. Those of a section that starts further down
/// are for the pages after it, so their markers go to the top of the next page. `flowing` are the sections' that start
/// where the one before ends: whether each is a footer, and its number in the document.
///
/// Returns how many there is no page for that show something the document has not got.
pub(super) fn to_next_page(doc: &mut Document, flowing: &[(bool, usize)], metrics: &dyn Metrics) -> usize {
    // Each with the page it is for, once that is known. More than so many no document has that is meant to be read.
    let mut due: Vec<_> = flowing.iter().take(500).map(|band| (*band, None)).collect();
    let mut lost = Vec::new();
    // In a word that is parted between two pages, a marker may part it elsewhere: then once more.
    for _ in 0..3 {
        if due.is_empty() {
            break;
        }
        move_to(doc, &mut due, &mut lost, metrics);
    }
    let has = |(footer, text): &&(bool, String)| {
        let stories = if *footer { &doc.footers } else { &doc.headers };
        text.chars().all(char::is_whitespace) || stories.iter().any(|s| all_text(s) == *text)
    };
    lost.iter().filter(|band| !has(band)).count()
}

/// Moves the markers of these headers and footers to the top of their pages, and leaves those that have moved.
fn move_to(
    doc: &mut Document,
    due: &mut Vec<((bool, usize), Option<usize>)>,
    lost: &mut Vec<(bool, String)>,
    metrics: &dyn Metrics,
) {
    let Starts { bands, mut tops } = starts(doc, metrics);
    // The last one first: so the numbers of the others stay, and it comes behind them.
    for ((footer, n), is_for) in std::mem::take(due).into_iter().rev() {
        let Some(&(page, _)) = bands.iter().find(|(_, band)| *band == (footer, n)) else { continue };
        let Some((paragraph, cell, offset)) = marker(doc, footer, n) else { continue };
        let is_at_top =
            |top: Top| (top.paragraph, top.after_table, top.offset) == (paragraph, cell.is_none(), 0);
        let target = is_for.unwrap_or(if tops[page].is_some_and(is_at_top) { page } else { page + 1 });
        if page >= target {
            continue;
        }
        let marks = |n: usize| match footer {
            true => Marks { footers: n, ..Marks::default() },
            false => Marks { headers: n, ..Marks::default() },
        };
        let own = doc.detach(marks(n - 1), marks(n));
        let length = special::HEADER.len_utf8();
        paragraph_at(doc, paragraph, cell).delete(offset..offset + length);
        for top in tops.iter_mut().flatten().filter(|t| t.paragraph == paragraph && t.after_table) {
            top.offset -= if cell.is_none() && offset < top.offset { length } else { 0 };
        }
        let gone = |due: &mut Vec<((bool, usize), _)>| {
            due.iter_mut().filter(|(band, _)| band.0 == footer).for_each(|(band, _)| band.1 -= 1);
        };
        let Some(&top) = tops[target.min(tops.len())..].iter().flatten().next() else {
            lost.extend(
                own.headers.into_iter().chain(own.footers).map(|(story, _)| (footer, all_text(&story))),
            );
            gone(due);
            continue;
        };
        let cell = (!top.after_table).then_some((0, 0));
        let mut before = doc.body.marks_before(top.paragraph, cell.map(|_| 0));
        if cell.is_none() {
            before = before + doc.body.paragraphs[top.paragraph].marks_to(top.offset);
        }
        // Another has come in between, and it is that one's page.
        if (if footer { before.footers } else { before.headers }) >= n {
            gone(due);
            continue;
        }
        put(doc, top, &marker_of(footer).to_string(), own, metrics);
        due.push(((footer, n), Some(target)));
    }
    due.reverse();
}

/// Puts the headers and footers that a title page does not have where the second page starts. If there
/// is none, there is no place for them, and it is false.
pub(crate) fn from_second_page(doc: &mut Document, bands: Vec<Band>, metrics: &dyn Metrics) -> bool {
    let Some(top) = second_page(doc, metrics) else { return false };
    let mut attached = Attached::default();
    let mut markers = String::new();
    for Band { footer, pages, story } in bands {
        let list = if footer { &mut attached.footers } else { &mut attached.headers };
        list.push((story, pages));
        markers.push(marker_of(footer));
    }
    put(doc, top, &markers, attached, metrics);
    true
}

/// Where the second page begins, or the next one that has any of the main text.
pub(crate) fn second_page(doc: &Document, metrics: &dyn Metrics) -> Option<Top> {
    starts(doc, metrics).tops.into_iter().skip(1).flatten().next()
}

/// Puts markers at the top of a page, and the headers and footers that they bring in. In a cell they may take a
/// word to the next line.
fn put(doc: &mut Document, top: Top, markers: &str, bands: Attached, metrics: &dyn Metrics) {
    let cell = (!top.after_table).then_some((0, 0));
    let p = paragraph_at(doc, top.paragraph, cell);
    // Only after a space can a line end before a marker, and not if a tab follows: elsewhere it would stay on the
    // line before, and is put after the page's first character.
    let mut at = top.offset;
    let (before, after) = p.text().split_at(at);
    if !before.is_empty() && (!before.ends_with(' ') || after.starts_with('\t')) {
        at = crate::cluster::end(p.text(), at);
    }
    let format = CharFormat { vertical: VerticalPosition::Normal, ..p.format_after(at).clone() };
    let own = p.marks_to(at);
    p.insert(at, markers, &format);
    if cell.is_some()
        && let Some(table) = doc.body.paragraphs[top.paragraph].table_before.as_deref_mut()
    {
        crate::table::refit(table, metrics, &[]);
    }
    let before = doc.body.marks_before(top.paragraph, cell.map(|_| 0));
    doc.attach(before + own, bands);
}

/// The text of a story with that of its tables.
fn all_text(story: &Story) -> String {
    let mut out = String::new();
    for p in &story.paragraphs {
        p.table_before.iter().flat_map(|t| &t.cells).for_each(|cell| out += &all_text(&cell.story));
        out.push_str(p.text());
        out.push('\r');
    }
    out
}

fn marker_of(footer: bool) -> char {
    if footer { special::FOOTER } else { special::HEADER }
}

/// A place in the main text: the paragraph, a cell of the table before it and the paragraph in that, and how far in.
type Place = (usize, Option<(usize, usize)>, usize);

/// Where the marker of a header or a footer is.
fn marker(doc: &Document, footer: bool, n: usize) -> Option<Place> {
    let mut left = n;
    let mut find = |p: &Paragraph| {
        for (at, _) in p.text().match_indices(marker_of(footer)) {
            left -= 1;
            if left == 0 {
                return Some(at);
            }
        }
        None
    };
    for (i, p) in doc.body.paragraphs.iter().enumerate() {
        for (c, cell) in p.table_before.iter().flat_map(|t| t.cells.iter().enumerate()) {
            for (k, p) in cell.story.paragraphs.iter().enumerate() {
                if let Some(at) = find(p) {
                    return Some((i, Some((c, k)), at));
                }
            }
        }
        if let Some(at) = find(p) {
            return Some((i, None, at));
        }
    }
    None
}

fn paragraph_at(doc: &mut Document, paragraph: usize, cell: Option<(usize, usize)>) -> &mut Paragraph {
    let p = &mut doc.body.paragraphs[paragraph];
    match cell {
        Some((cell, k)) => {
            let table = p.table_before.as_mut().expect("the cell's table");
            &mut table.cells[cell].story.paragraphs[k]
        }
        None => p,
    }
}
