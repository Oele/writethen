//! For the tests of a .docx and of RTF: which headers and footers their pages have.

use std::rc::Rc;

use super::*;
use crate::document::{Paragraph, Position, Story, special};
use crate::rtf_read::tests::said;

/// A document of so many short paragraphs with a header that starts in one of them.
pub(crate) fn with_header(paragraphs: usize, at: Position, header: &str) -> Document {
    let mut doc = Document::from_text(&vec!["alpha bravo"; paragraphs].join("\n"), false);
    let format = doc.body.paragraphs[0].format_at(0).clone();
    doc.body.insert(at, special::HEADER.encode_utf8(&mut [0; 4]), &format);
    let mut story = Story::header_footer();
    story.paragraphs[0].insert(0, header, &format);
    doc.headers = vec![Story::header_footer(), story];
    doc.header_pages = vec![Pages::Both; 2];
    doc
}

/// The document without the markers of its headers and footers, and without these but for the first ones' height.
pub(crate) fn without_bands(doc: &Document) -> Document {
    let mut out = doc.clone();
    let is = |c: char| matches!(c, special::HEADER | special::FOOTER);
    for p in &mut out.body.paragraphs {
        let without = |p: &mut Paragraph| {
            while let Some(at) = p.text().find(is) {
                p.delete(at..at + special::HEADER.len_utf8());
            }
        };
        let cells = p.table_before.iter_mut().flat_map(|t| &mut t.cells);
        cells.flat_map(|c| &mut c.story.paragraphs).for_each(without);
        without(p);
    }
    (out.header_pages, out.footer_pages) = (vec![Pages::Both], vec![Pages::Both]);
    out.headers = vec![Story::header_footer()];
    out.footers = vec![Story::header_footer()];
    out
}

/// The headers and footers of each page, given their numbers; those without text as none.
fn on_pages(held: &Document, bands: &[[usize; 2]], metrics: &dyn Metrics) -> Vec<[Rc<String>; 2]> {
    let text = |story: &Story| {
        let shows = story.paragraphs.iter().any(|p| !p.text().is_empty() || p.table_before.is_some());
        let of =
            |body| Document { body, styles: held.styles.clone(), paper: held.paper, ..Document::default() };
        Rc::new(if shows { said(&of(story.clone()), &[], metrics).join("\n") } else { String::new() })
    };
    let [headers, footers] = [&held.headers, &held.footers].map(|s| s.iter().map(text).collect::<Vec<_>>());
    let of = |texts: &[Rc<String>], n: usize| texts.get(n).cloned().unwrap_or_default();
    bands.iter().map(|[h, f]| [of(&headers, *h), of(&footers, *f)]).collect()
}

/// Where the pages of a document that was read back have other headers and footers than Word gives them; and whether
/// Word's are others than the document's own, as with a paragraph that is longer than a page, or cannot be compared.
///
/// `held` is what the file can have of a document.
pub(crate) fn bands_differ(
    [doc, back]: [&Document; 2],
    held: impl Fn(&Document) -> Document,
    metrics: &dyn Metrics,
) -> (Option<String>, bool) {
    let own = on_pages(&held(doc), &crate::print::bands(doc, metrics), metrics);
    let word = on_pages(&held(doc), &bands_in_word(doc, metrics), metrics);
    let read = on_pages(&held(back), &crate::print::bands(back, metrics), metrics);
    let other = word.iter().zip(&read).position(|(a, b)| a != b);
    let say = |page: usize| {
        let sections = sections(doc, metrics);
        let [doc, back] = [doc, back].map(|doc| {
            let Starts { bands, tops } = starts(doc, metrics);
            let tops = tops.iter().map(|t| t.map(|t| (t.paragraph, t.after_table, t.offset)));
            format!("{bands:?} {:?}", tops.collect::<Vec<_>>())
        });
        let [own, word, read] =
            [&own, &word, &read].map(|b| b[page].each_ref().map(|s| s.as_str()).join("\n"));
        let (mut word, mut read) = (word.lines(), read.lines());
        let (word, read) = std::iter::from_fn(|| Some((word.next()?, read.next().unwrap_or("nothing"))))
            .find(|(a, b)| a != b)
            .unwrap_or_default();
        let parted = crate::random::parted(word, read).unwrap_or_default();
        format!(
            "page {page}, in the file and read:{parted}\n  own {own:.300}\n  {sections:.300?}\n  {doc:.2000}\n  {back:.2000}"
        )
    };
    // A marker beside a large picture or in a word that is parted may give the line another end.
    if word.len() != read.len() {
        return (None, true);
    }
    (other.map(say), own != word)
}

/// The headers and footers of each page as Word finds them in what is written.
fn bands_in_word(doc: &Document, metrics: &dyn Metrics) -> Vec<[usize; 2]> {
    let sections = sections(doc, metrics);
    let tops = starts(doc, metrics).tops;
    let (mut out, mut at) = (Vec::new(), (0, false));
    for (page, top) in tops.iter().enumerate() {
        let number = page + usize::from(doc.numbering.first_page);
        let kind = if number % 2 == 0 && has_facing_pages(doc) { "even" } else { "default" };
        at = top.map_or(at, |top| (top.paragraph, top.after_table));
        let mut on_page = [0, 0];
        for (i, section) in sections.iter().enumerate().filter(|(i, s)| *i == 0 || s.at <= at) {
            let mut bands = section.bands.clone();
            if page > 0 && i == 0 {
                bands.extend(section.from_second.iter().flatten());
            }
            for ((footer, n), kinds) in kept(doc, &bands) {
                if kinds.contains(&kind) {
                    on_page[usize::from(footer)] = n;
                }
            }
        }
        out.push(on_page);
    }
    out
}
