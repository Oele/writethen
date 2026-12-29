//! Whether a document's printed pages show all of it: each line once, and on the paper. For the tests here and
//! for `wnmonkey`.

use std::collections::HashMap;
use std::ops::Range;

use crate::document::{Document, Story, special};
use crate::format::ParaFormat;
use crate::layout::Metrics;
use crate::paginate::{NotePart, PageFrame, paginate};
use crate::print::{Column, Home, Part, column, print};

/// What is wrong with a document's pages, in words; nothing if all of its main text and notes is there.
///
/// What may lie beyond the paper is a picture or a table wider than the text, a line with tabs, and a line, a
/// table or a picture that is itself taller than the paper has room for. A document whose header and footer
/// leave no room is not looked at.
pub fn missing(doc: &Document, metrics: &dyn Metrics) -> Vec<String> {
    let mut wrong = Vec::new();
    let pages = print(doc, metrics);
    let mut shown: HashMap<String, Vec<Range<usize>>> = HashMap::new();
    let paper_width = doc.paper.width + doc.paper.binding[0] + doc.paper.binding[1];
    let column_text =
        doc.paper.column_width().as_points() - 2.0 * ParaFormat::default().left_margin.as_points();
    for line in pages.iter().flat_map(|page| &page.lines) {
        let all = line.story(doc).paragraphs[line.paragraph].text();
        let text = &all[line.range.clone()];
        // Spaces hang beyond the margin, with a header's marker behind them (G5 hanging), a picture may be wider than
        // the text (G1 wide), and a tab stop stays where it was set when the columns get narrower.
        let hangs = |c: char| c.is_whitespace() || matches!(c, special::HEADER | special::FOOTER);
        let end = line.range.start + text.trim_end_matches(hangs).len();
        let right = line.edges.iter().filter(|e| e.0 <= end).map(|e| e.1).fold(0.0, f64::max);
        let left = line.edges.first().map_or(0.0, |e| e.1);
        let wide = match line.part {
            Part::Cell(home, p, _) => {
                let story = doc.story(home.into()).expect("a printed story");
                let table = story.paragraphs[p].table_before.as_ref().expect("a printed table");
                // Or it stands where it was on wider paper.
                let column = doc.paper.column_width().as_points();
                f64::from(table.rect.right) > column_text
                    || table.left(column) < 0.0
                    || table.left(column) + f64::from(table.rect.right) > column
            }
            _ => false,
        };
        // One character may be wider than a narrow column's text. A header's marker before it is none.
        let is_shown = |at: usize| at < end && !all[at..].starts_with([special::HEADER, special::FOOTER]);
        let one = line.edges.iter().filter(|e| is_shown(e.0)).count() <= 1;
        // A centred line counts the tab that the next one starts with (L17 tabs3).
        let tabs = text.contains('\t') || all[line.range.end..].starts_with('\t');
        let wide = wide || one || tabs || text.contains(special::GRAPHIC);
        // What fits in whole pixels can be a part of one wider on paper.
        if (left < 0.0 || right > paper_width.as_points() + 1.0) && !wide {
            let at = format!("{:?} {}", line.part, line.paragraph);
            wrong.push(format!(
                "{at}: {text:?} from {left} to {right}, on paper of {}",
                paper_width.as_points()
            ));
        }
        shown.entry(format!("{:?} {}", line.part, line.paragraph)).or_default().push(line.range.clone());
    }
    let mut look = |part: Part, story: &Story| {
        for (i, p) in story.paragraphs.iter().enumerate() {
            let name = format!("{part:?} {i}");
            let mut ranges = shown.remove(&name).unwrap_or_default();
            ranges.sort_by_key(|r| (r.start, r.end));
            let parted = ranges.windows(2).any(|w| w[0].end != w[1].start);
            let ends = (ranges.first().map(|r| r.start), ranges.last().map(|r| r.end));
            if parted || ends != (Some(0), Some(p.text().len())) {
                wrong.push(format!("{name}: {} bytes, printed {ranges:?}", p.text().len()));
            }
        }
    };
    let notes = doc.footnotes.iter().enumerate().map(|(i, story)| (Home::Footnote(i), story));
    for (home, story) in std::iter::once((Home::Body, &doc.body)).chain(notes) {
        look(home.into(), story);
        for (i, p) in story.paragraphs.iter().enumerate() {
            for (c, cell) in p.table_before.iter().flat_map(|t| &t.cells).enumerate() {
                look(Part::Cell(home, i, c), &cell.story);
            }
        }
    }

    let frame = PageFrame::of(&doc.paper);
    if !frame.has_room() {
        return wrong;
    }
    let Column { lines, notes, .. } = column(doc, metrics);
    let paper = frame.paper_height;
    let tall = |i: usize| lines[i].height > frame.printable();
    let tall_note =
        |part: &NotePart| notes[part.note][part.lines.clone()].iter().any(|&h| h > frame.printable());
    for windows in paginate(&lines, &notes, &frame).chunk_by(|a, b| a.page == b.page) {
        // The columns of a page start at the top of its tallest.
        if windows.iter().any(|w| w.lines.clone().any(tall) || w.notes.iter().any(tall_note)) {
            continue;
        }
        for window in windows {
            let name = format!("page {}, column {}", window.page, window.column);
            let text = window.lines.clone().map(|i| (window.line_y(i, lines[i].top), lines[i].height));
            let (top, bottom) =
                text.fold((paper, 0.0), |(top, bottom), (y, h)| (y.min(top), f64::max(bottom, y + h)));
            let feet =
                window.notes.iter().flat_map(|part| &notes[part.note][part.lines.clone()]).sum::<f64>();
            let foot = window.notes_top.map_or(bottom, |y| y + feet + window.spread);
            if top < 0.0 || bottom > paper || foot > paper || window.notes_top.is_some_and(|y| y < 0.0) {
                wrong.push(format!("{name}: from {top} to {bottom}, notes to {foot}, on paper of {paper}"));
            }
            if window.notes_top.is_some_and(|y| !window.lines.is_empty() && bottom > y + window.spread + 0.5)
            {
                wrong.push(format!("{name}: text to {bottom} and notes from {:?}", window.notes_top));
            }
        }
    }
    wrong
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::document::{Break, Paragraph, Position};
    use crate::format::{Alignment, CharFormat, LineSpacing, Room};
    use crate::graphic::Graphic;
    use crate::units::Twips;

    struct Sevens;

    impl Metrics for Sevens {
        fn advance(&self, format: &CharFormat, _: char) -> f64 {
            f64::from(format.size) * 0.6
        }
    }

    /// The same numbers every run (xorshift).
    struct Numbers(u64);

    impl Numbers {
        fn below(&mut self, n: usize) -> usize {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            (self.0 % n as u64) as usize
        }

        fn one_in(&mut self, n: usize) -> bool {
            self.below(n) == 0
        }
    }

    fn paragraph(n: &mut Numbers, in_cell: bool) -> Paragraph {
        let size = [9, 12, 12, 12, 14, 24, 48, 127][n.below(if in_cell { 6 } else { 8 })];
        let words =
            if n.one_in(12) && !in_cell { n.below(600) } else { n.below(if in_cell { 8 } else { 20 }) };
        let alignment = [Alignment::Left, Alignment::Center, Alignment::Justify][n.below(3)];
        let line_spacing = match n.below(20) {
            0 => LineSpacing::Flexible(Twips::points(n.below(300) as i32 + 1)),
            1 => LineSpacing::Fixed(Twips::points(n.below(90) as i32 + 6)),
            _ => ParaFormat::default().line_spacing,
        };
        let mut some = || match n.below(20) {
            0..13 => 0,
            13..19 => n.below(20) as i32,
            _ => n.below(900) as i32,
        };
        let (above, below) = (Twips::points(some()), Twips::points(some()));
        let room = Room { above, below, none_between: n.one_in(6) };
        let format = ParaFormat { alignment, line_spacing, room, ..ParaFormat::default() };
        Paragraph::new(&"word ".repeat(words), CharFormat { size, ..CharFormat::default() }, format)
    }

    fn picture(n: &mut Numbers, p: &mut Paragraph) {
        let (width, height) = (n.below(460) + 8, if n.one_in(8) { n.below(700) } else { n.below(330) } + 8);
        let picture = Graphic::new(width as u16, height as u16, Vec::new());
        p.insert_graphic(0, Arc::new(picture), &CharFormat::default());
    }

    fn story(n: &mut Numbers, most: usize, tables: Option<i32>) -> Story {
        let mut story = Story::new(Vec::new());
        for i in 0..1 + n.below(most) {
            let mut p = paragraph(n, tables.is_none());
            if n.one_in(9) {
                picture(n, &mut p);
            }
            if let Some(width) = tables.filter(|_| i > 0 && n.one_in(8)) {
                let rows = if n.one_in(5) { n.below(32) } else { n.below(6) } + 1;
                let empty = Paragraph::new("", CharFormat::default(), ParaFormat::default());
                let format = crate::table::Format(1);
                let mut table = crate::table::new_table(
                    1 + n.below((width / 60).max(1) as usize),
                    rows,
                    format,
                    width,
                    &empty,
                    &Sevens,
                );
                let before = crate::table::needs(&table, &Sevens);
                for _ in 0..n.below(4) {
                    let cell = n.below(table.cells.len());
                    table.cells[cell].story = self::story(n, 3, None);
                }
                crate::table::refit(&mut table, &Sevens, &before);
                p.table_before = Some(Box::new(table));
            }
            story.paragraphs.push(p);
        }
        let last = story.paragraphs.len() - 1;
        story.paragraphs[last].mark = None;
        story
    }

    fn document(n: &mut Numbers) -> Document {
        let mut doc = Document::default();
        let paper = &mut doc.paper;
        paper.columns = [1, 1, 1, 2, 3][n.below(5)];
        paper.wrap = Twips::points([24, 24, 6, 64][n.below(4)]);
        if n.one_in(3) {
            (paper.header, paper.footer) =
                (Twips::points(n.below(200) as i32 + 20), Twips::points(n.below(200) as i32 + 20));
        }
        if n.one_in(5) {
            paper.binding = [Twips::points(n.below(90) as i32), Twips::points(n.below(90) as i32)];
            paper.alternate = n.one_in(2);
            paper.width = paper.width - paper.binding[0] - paper.binding[1];
        }
        if n.one_in(4) {
            (paper.width, paper.height) = (paper.height, paper.width);
        }
        let tables = Some((paper.column_width().as_points() as i32 - 144).max(40));
        doc.body = story(n, 120, tables);
        let mut kept = false;
        for i in 0..doc.body.paragraphs.len() {
            let more = if kept { !n.one_in(4) } else { n.one_in(8) };
            let p = &mut doc.body.paragraphs[i];
            let picture = p.text().starts_with(special::GRAPHIC);
            p.break_before = match n.below(40) {
                0 if i > 0 => Break::Page,
                1 if i > 0 => Break::Column,
                _ => Break::None,
            };
            p.keep = more || picture && !n.one_in(4);
            p.keep_anew = kept && p.keep && n.one_in(3);
            kept = p.keep;
        }
        for i in 0..doc.body.paragraphs.len() {
            if n.one_in(12) {
                let at = Position::new(i, 0);
                doc.body.insert(at, &special::FOOTNOTE.to_string(), &CharFormat::default());
                let most = if n.one_in(6) { 40 } else { 3 };
                doc.footnotes.push(story(n, most, tables));
            }
        }
        doc
    }

    /// Whatever a document holds: tables, pictures, notes, columns, breaks and kept paragraphs of all heights.
    #[test]
    fn all_of_it_is_on_paper() {
        let mut failures = Vec::new();
        let watch = crate::watch::Watch::of_test();
        for seed in 1..=150u64 {
            watch.on(format!("document {seed}"));
            let mut n = Numbers(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
            let doc = document(&mut n);
            let wrong = missing(&doc, &Sevens);
            if let Some(first) = wrong.first() {
                let paper = (doc.paper.height, doc.paper.header, doc.paper.footer, doc.paper.columns);
                failures.push(format!("{seed} {paper:?}: {} wrong, {first}", wrong.len()));
            }
        }
        assert!(failures.is_empty(), "{} documents:\n{}", failures.len(), failures.join("\n"));
    }
}
