//! Which sections a document has in Word's files, a .docx and RTF. There a header or a footer is a section's, and a page
//! shows those of the section at its top; in a WriteNow document one is a page's from its marker's page on, wherever on
//! the page that is.

#[cfg(test)]
pub(crate) mod tests;

use crate::document::{Document, Pages, Story};
use crate::layout::Metrics;
use crate::print::{Starts, Top, band_height, starts};

/// A header or a footer (true), by its number in the document.
pub(crate) type Band = (bool, usize);

/// Where a section starts and what begins with it.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct Section {
    /// The paragraph, and whether it is only that one's text and not the table before it.
    pub(crate) at: (usize, bool),
    pub(crate) bands: Vec<Band>,
    /// Those from the section's second page on. Only the first section has any: Word knows of one page that is
    /// another, and the headers stay where they are when the text changes.
    pub(crate) from_second: Option<Vec<Band>>,
}

impl Section {
    /// Its headers and footers, each with the pages it is for: the "first", the "even" ones and all others, the
    /// "default".
    pub(crate) fn kinds(&self, doc: &Document) -> Vec<(Band, Vec<&'static str>)> {
        let from_second = self.from_second.as_deref().unwrap_or_default();
        let all = [&self.bands, from_second].concat();
        let kept = kept(doc, &all);
        // Of those on the first page all that show there are also for the others, as far as these have none.
        let on_first = if self.from_second.is_some() { self::kept(doc, &self.bands) } else { Vec::new() };
        let is = |band: Band| move |of: &&(Band, Vec<&'static str>)| of.0 == band;
        let kinds = all.into_iter().map(|band| {
            let mut kinds: Vec<_> = kept.iter().filter(is(band)).flat_map(|of| of.1.clone()).collect();
            if on_first.iter().any(|of| is(band)(&of)) {
                kinds.push("first");
            }
            (band, kinds)
        });
        kinds.filter(|(_, kinds)| !kinds.is_empty()).collect()
    }

    /// How far its footer's text ends above the paper's end, in twips, if it has a footer. In Word that is given, and
    /// WriteNow's starts at the top of its room (P6).
    pub(crate) fn below_footer(&self, doc: &Document, metrics: &dyn Metrics) -> Option<i32> {
        let (_, n) = self.from_second.iter().chain([&self.bands]).flatten().find(|band| band.0)?;
        let height = band_height(doc, &doc.footers[*n], metrics);
        Some((doc.paper.footer.0 - (height * 20.0).ceil() as i32).max(0))
    }
}

pub(crate) fn has_facing_pages(doc: &Document) -> bool {
    doc.header_pages.iter().chain(&doc.footer_pages).any(|p| *p != Pages::Both)
}

/// Of the bands that begin in a section those that show, each with the pages it is for, as Word has names for them: of
/// several for the same pages the last.
pub(crate) fn kept(doc: &Document, bands: &[Band]) -> Vec<(Band, Vec<&'static str>)> {
    let facing = has_facing_pages(doc);
    let mut taken = [[false; 2]; 2];
    let mut out = Vec::new();
    for &(footer, n) in bands.iter().rev() {
        let pages = if n == 0 { Pages::Both } else { doc.pages(footer, n) };
        let on = [pages != Pages::Even || !facing, pages != Pages::Odd && facing];
        let mut kinds = Vec::new();
        for (side, kind) in ["default", "even"].into_iter().enumerate() {
            if on[side] && !std::mem::replace(&mut taken[usize::from(footer)][side], true) {
                kinds.push(kind);
            }
        }
        if !kinds.is_empty() {
            out.push(((footer, n), kinds));
        }
    }
    out.reverse();
    out
}

/// The sections, the first of which starts with the document. All of their bands are there: a damaged document can have
/// markers of some that are not.
pub(crate) fn sections(doc: &Document, metrics: &dyn Metrics) -> Vec<Section> {
    // One of each applies before any marker, if there is something to it.
    let always = [(false, &doc.headers), (true, &doc.footers)];
    let always = always.into_iter().filter(|(_, stories)| stories.first().is_some_and(Story::shows));
    let mut first = Section { bands: always.map(|(footer, _)| (footer, 0)).collect(), ..Section::default() };
    let marks = doc.body.marks();
    if marks.headers + marks.footers == 0 {
        return vec![first];
    }
    let Starts { bands, tops } = starts(doc, metrics);
    let there = |(footer, n): Band| n < if footer { &doc.footers } else { &doc.headers }.len();
    let on =
        |page: usize| bands.iter().filter(move |(p, band)| *p == page && there(*band)).map(|(_, band)| *band);
    first.bands.extend(on(0));
    let last = bands.iter().map(|(page, _)| *page).max().unwrap_or(0);
    let mut sections = vec![first];
    for page in 1..=last {
        let begin: Vec<Band> = on(page).collect();
        if begin.is_empty() {
            continue;
        }
        let whole = if has_facing_pages(doc) { 2 } else { 1 };
        if page == 1 && kept(doc, &sections[0].bands).iter().all(|(_, kinds)| kinds.len() == whole) {
            sections[0].from_second = Some(begin);
            continue;
        }
        // The paragraph at the top of the page. If the page before begins with it too, the next one: a page late, but
        // not where there is no later page.
        let place = |top: &Top| (top.paragraph, top.after_table);
        let mut at = tops[page..].iter().flatten().next().map(place).unwrap_or_default();
        let next = (at.0 + 1, false);
        if tops[..page].iter().flatten().next_back().map(place) == Some(at)
            && tops[page..].iter().flatten().any(|top| place(top) >= next)
        {
            at = next;
        }
        at.1 &= doc.body.paragraphs[at.0].table_before.is_some();
        match sections.last_mut() {
            Some(section) if section.at >= at => section.bands.extend(begin),
            _ => sections.push(Section { at, bands: begin, from_second: None }),
        }
    }
    sections
}
