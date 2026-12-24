//! What a screen reader finds. The text is drawn, and a drawing says nothing: beside it stands the text of
//! the page with the insertion point, or of the header, note or cell it is in, line by line as they are drawn,
//! with what is selected (spec/screen.md, "For a screen reader").

use std::ops::Range;

use super::{Part, Session};
use crate::cluster;
use crate::document::{Position, Story, special};
use crate::layout::Metrics;
use crate::navigate::Selection;

/// Outside the main text, which goes by pages, so many lines are read at a time.
const LINES: usize = 100;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reading {
    /// The lines, each ending where it does in the window.
    pub text: String,
    /// What is selected of it, in UTF-16 units, as every shell's strings count.
    pub selected: Range<usize>,
    /// The end that moves with Shift is the first one.
    pub backward: bool,
    /// Where the insertion point is, to be said when that changes: "Page 2", "Footnote 1".
    pub place: String,
}

/// The lines read, and where in them each character of the story is: in UTF-16 units, and the last one
/// where they end.
struct Lines {
    text: String,
    places: Vec<(usize, Position)>,
}

impl<M: Metrics> Session<M> {
    pub fn reading(&self) -> Reading {
        let lines = self.lines_read();
        let find = |at: Position| {
            let k = lines.places.partition_point(|&(_, place)| place < at);
            lines.places.get(k).or(lines.places.last()).map_or(0, |&(n, _)| n)
        };
        let Selection { anchor, active, .. } = self.selection;
        let selected = find(self.selection.start())..find(self.selection.end());
        Reading { text: lines.text, selected, backward: active < anchor, place: self.place_name() }
    }

    /// The reader, or whatever else works on the text of [`Self::reading`], selects a part of it.
    pub fn read_at(&mut self, selected: Range<usize>, backward: bool) {
        let places = self.lines_read().places;
        let find = |n: usize| {
            let k = places.partition_point(|&(at, _)| at < n);
            let &(_, Position { paragraph, offset }) = places.get(k).or(places.last())?;
            let text = self.story.paragraphs[paragraph].text();
            Some(Position::new(paragraph, cluster::next_edge(text, offset)))
        };
        let (Some(start), Some(end)) = (find(selected.start), find(selected.end)) else { return };
        let (anchor, active) = if backward { (end, start) } else { (start, end) };
        self.select(Selection { anchor, active, goal_x: None });
        self.typing = None;
        self.low = false;
        self.show_line();
    }

    /// The page as it is numbered on paper, or what else is being edited.
    fn place_name(&self) -> String {
        let first_note = usize::from(self.rest.numbering.first_note.max(1));
        let name = match self.target {
            Part::Body => format!("Page {}", self.page_read().1),
            Part::Header(i) => format!("Header {i}"),
            Part::Footer(i) => format!("Footer {i}"),
            Part::Footnote(i) => format!("Footnote {}", i + first_note),
            Part::Cell(_, _, c) => {
                let chosen = self.chosen_cells();
                let rows = self.table().map(crate::table::rows).unwrap_or_default();
                let place = rows.iter().enumerate().find_map(|(r, row)| {
                    row.iter().position(|&cell| cell == c).map(|column| (r + 1, column + 1))
                });
                match place {
                    _ if chosen > 1 => format!("Table, {chosen} cells selected"),
                    Some((row, column)) => format!("Table, row {row}, column {column}"),
                    None => "Table".to_owned(),
                }
            }
        };
        self.language.say(&name, "")
    }

    /// The page of the main text with the moving end of the selection, from 0, and its number on paper.
    fn page_read(&self) -> (usize, usize) {
        let layout = self.layout();
        let at = self.selection.active;
        let before: usize = layout.paragraphs[..at.paragraph].iter().map(|lines| lines.len()).sum();
        let page = self.pages().page_of_line(before + layout.line_of(at));
        (page, page + usize::from(self.rest.numbering.first_page))
    }

    fn lines_read(&self) -> Lines {
        let (story, layout) = (&self.story, self.layout());
        let at = self.selection.active;
        let in_body = self.target == Part::Body;
        let (page, number) = if in_body { self.page_read() } else { (0, 0) };
        let pages = self.pages();
        let before: usize = layout.paragraphs[..at.paragraph].iter().map(|lines| lines.len()).sum();
        let block = (before + layout.line_of(at)) / LINES;
        let is_read = |n: usize| if in_body { pages.page_of_line(n) == page } else { n / LINES == block };

        let (mut text, mut places, mut units) = (String::new(), Vec::new(), 0);
        let mut say = |what: &str| {
            text.push_str(what);
            units += what.encode_utf16().count();
            units
        };
        let mut n = 0;
        let last = story.paragraphs.len() - 1;
        for (p, paragraph) in story.paragraphs.iter().enumerate() {
            let count = layout.paragraphs[p].len();
            // Quick over what is not read.
            if !(0..count).any(|l| is_read(n + l)) {
                n += count;
                continue;
            }
            for (l, line) in layout.paragraphs[p].iter().enumerate() {
                n += 1;
                if !is_read(n - 1) {
                    continue;
                }
                let mut from = say("");
                if l == 0
                    && let Some(table) = &paragraph.table_before
                {
                    let rows = crate::table::rows(table);
                    let columns = rows.iter().map(Vec::len).max().unwrap_or(0);
                    let table = format!("[table of {} rows and {columns} columns]", rows.len());
                    from = say(&(self.language.say(&table, "") + "\n"));
                }
                for (k, c) in paragraph.text()[line.range.clone()].char_indices() {
                    let place = Position::new(p, line.range.start + k);
                    places.push((from, place));
                    from = match self.said(c, story, place, number) {
                        Some(what) => say(&what),
                        None => say(c.encode_utf8(&mut [0; 4])),
                    };
                }
                if l + 1 == count {
                    places.push((from, Position::new(p, line.range.end)));
                }
                if l + 1 < count || p < last {
                    let next = say("\n");
                    // Where what is read ends, the insertion point can still go on.
                    if !is_read(n) {
                        let end = l + 1 == count;
                        places.push((
                            next,
                            Position::new(p + usize::from(end), if end { 0 } else { line.range.end }),
                        ));
                    }
                }
            }
        }
        Lines { text, places }
    }

    /// What stands for a character that has no letter of its own: the number or date it shows, or its name.
    fn said(&self, c: char, story: &Story, at: Position, page: usize) -> Option<String> {
        if !special::is_private(c) {
            return None;
        }
        let numbers = self.numbers_at(self.target);
        Some(match c {
            special::FOOTNOTE if numbers.auto => {
                let before = story.notes_before(at.paragraph, None);
                let number = numbers.reference + before + story.paragraphs[at.paragraph].notes_to(at.offset);
                self.language.say(&format!("[footnote {number}]"), "")
            }
            special::FOOTNOTE => self.language.say("[footnote]", ""),
            special::FOOTNOTE_NUMBER if numbers.auto => numbers.note.to_string(),
            special::PAGE_NUMBER if page > 0 => page.to_string(),
            special::PAGE_NUMBER => self.language.say("[page number]", ""),
            special::DATE => self.clock.date_text(self.language),
            special::TIME => self.clock.time_text(self.language),
            special::GRAPHIC => self.language.say("[picture]", ""),
            special::HEADER => self.language.say("[header]", ""),
            special::FOOTER => self.language.say("[footer]", ""),
            _ => self.language.say("[field]", ""),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::ViewKind;
    use super::*;
    use crate::document::Document;
    use crate::format::CharFormat;

    struct Tens;

    impl Metrics for Tens {
        fn advance(&self, _: &CharFormat, _: char) -> f64 {
            10.0
        }
    }

    type S = Session<Tens>;

    fn keys(s: &mut S, keys: &[&str]) {
        keys.iter().for_each(|k| s.key(k).unwrap());
    }

    /// The text with the selection in it, between bars.
    fn read(s: &S) -> String {
        let Reading { text, selected, .. } = s.reading();
        let units: Vec<u16> = text.encode_utf16().collect();
        let part = |range: Range<usize>| String::from_utf16(&units[range]).expect("whole characters");
        let (before, after) = (part(0..selected.start), part(selected.end..units.len()));
        if selected.is_empty() {
            format!("{before}|{after}")
        } else {
            format!("{before}|{}|{after}", part(selected))
        }
    }

    #[test]
    fn the_lines_as_they_are_drawn() {
        let mut s = Session::new(Tens);
        s.type_text(&format!("{} {}\rEnd 👍🏽.", "a".repeat(30), "b".repeat(30)));
        let lines = format!("{} \n{}\nEnd 👍🏽.", "a".repeat(30), "b".repeat(30));
        assert_eq!(read(&s), format!("{lines}|"));
        keys(&mut s, &["shift+Left", "shift+Left"]);
        assert_eq!(read(&s), lines.replace("👍🏽.", "|👍🏽.|"));
        assert!(s.reading().backward);
        // At the end of a line that goes on is where the next one starts.
        keys(&mut s, &["Up", "alt+Left"]);
        assert_eq!(read(&s), lines.replacen("\nb", "\n|b", 1));
        s.read_at(31..31, false);
        assert_eq!(read(&s), lines.replacen("\nb", "\n|b", 1), "and the other way round");
        // Half of a character is none.
        let at = lines.encode_utf16().count() - 3;
        s.read_at(at..at + 3, false);
        assert_eq!(read(&s), lines.replace("👍🏽.", "👍🏽|.|"));
        s.type_text("!");
        assert!(read(&s).ends_with("End 👍🏽!|"));
    }

    #[test]
    fn the_page_with_the_insertion_point() {
        let text = (1..=100).map(|n| format!("Line {n}")).collect::<Vec<_>>().join("\r");
        let mut s = Session::open(Document::from_text(&text, false), Tens);
        let first = s.reading();
        assert_eq!((first.place.as_str(), &first.text[..7]), ("Page 1", "Line 1\n"));
        let count = first.text.lines().count();
        assert!((30..60).contains(&count) && first.text.ends_with(&format!("Line {count}\n")));
        // Behind its last line the reader comes to the next page.
        let end = first.text.encode_utf16().count();
        s.read_at(end..end, false);
        let second = s.reading();
        assert_eq!((second.place.as_str(), second.selected.clone()), ("Page 2", 0..0));
        assert!(second.text.starts_with(&format!("Line {}\n", count + 1)));
        // What is selected on other pages is as good as at the edge.
        keys(&mut s, &["alt+a"]);
        let all = s.reading();
        assert_eq!((all.selected, all.place.as_str()), (0..all.text.len(), "Page 3"));
    }

    #[test]
    fn what_has_no_letters_has_a_name() {
        let mut s = Session::new(Tens);
        s.type_text("Alpha");
        s.insert_footnote();
        s.type_text("One");
        assert_eq!((s.reading().place.as_str(), read(&s).as_str()), ("Footnote 1", "1One|"));
        s.show(ViewKind::Document);
        s.type_text(&special::PAGE_NUMBER.to_string());
        assert_eq!(read(&s), "Alpha[footnote 1]1|");
        keys(&mut s, &["Left", "shift+Left"]);
        assert_eq!(read(&s), "Alpha|[footnote 1]|1");
        // In the middle of a name is at its end.
        s.read_at(9..9, false);
        assert_eq!(read(&s), "Alpha[footnote 1]|1");
        keys(&mut s, &["alt+shift+h"]);
        s.type_text("Top");
        assert_eq!(s.reading().place, "Header 1");
        assert!(read(&s).ends_with("Top|"));
    }

    #[test]
    fn a_table_and_its_cells() {
        let mut s = Session::new(Tens);
        s.type_text("Above\r");
        s.insert_table_with(1, 3, 2);
        s.type_text("One");
        keys(&mut s, &["Tab"]);
        s.type_text("Two");
        assert_eq!((s.reading().place.as_str(), read(&s).as_str()), ("Table, row 1, column 2", "Two|"));
        s.show(ViewKind::Document);
        let table = s.document().body.paragraphs.iter().position(|p| p.table_before.is_some()).unwrap();
        s.retarget(Part::Body);
        s.caret(Position::new(table, 0));
        assert_eq!(read(&s), "Above\n[table of 2 rows and 3 columns]\n|");
        s.read_at(8..8, false);
        assert_eq!(
            s.selection.active,
            Position::new(table, 0),
            "a table's name is in front of the line under it"
        );
    }
}
