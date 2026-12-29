//! What a screen reader finds. The text is drawn, and a drawing says nothing: beside it stands the text of
//! the page with the insertion point, or of the header, note or cell it is in, line by line as they are drawn,
//! with what is selected (spec/screen.md, "For a screen reader").

use std::ops::Range;

use super::history::Typed;
use super::{Part, Session, compose};
use crate::cluster;
use crate::document::{Position, Story, special};
use crate::layout::Metrics;
use crate::navigate::Selection;
use crate::view::Rect;

/// Outside the main text, which goes by pages, so many lines are read at a time.
const LINES: usize = 100;
/// So many pages at a time where somebody listens: most of an hour, read aloud.
const PAGES: usize = 20;

/// How a shell has the text of [`Session::reading`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Reads {
    /// Somebody listens. Reading aloud ends where the text does, so it has more than the page with the insertion
    /// point then, which is more to work out after each key.
    pub on: bool,
    /// No line has a break at its end but the last one of a paragraph, for a voice stops there: [`Reading::lines`]
    /// says where they are.
    pub joined: bool,
}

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
    /// Where each line begins, if the text does not tell ([`Reads::joined`]).
    pub lines: Vec<usize>,
}

/// The lines read, and where in them each character of the story is: in UTF-16 units, and the last one
/// where they end.
struct Lines {
    text: String,
    places: Vec<(usize, Position)>,
    begins: Vec<usize>,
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
        let begins = if self.reads.joined { lines.begins } else { Vec::new() };
        Reading {
            text: lines.text,
            selected,
            backward: active < anchor,
            place: self.place_name(),
            lines: begins,
        }
    }

    /// Where a part of the text of [`Self::reading`] is.
    fn places_of(&self, part: Range<usize>) -> Option<(Position, Position)> {
        let places = self.lines_read().places;
        let find = |n: usize| {
            let k = places.partition_point(|&(at, _)| at < n);
            let &(_, Position { paragraph, offset }) = places.get(k).or(places.last())?;
            let text = self.story.paragraphs[paragraph].text();
            Some(Position::new(paragraph, cluster::next_edge(text, offset)))
        };
        Some((find(part.start)?, find(part.end)?))
    }

    /// Types in the place of a part of the text of [`Self::reading`], as an input method does: the accent that is
    /// chosen for a letter that is there already, or what dictation takes for another word. Behind the letter it is
    /// one step for Undo with it. Without a text the part is only taken out.
    pub fn type_over(&mut self, part: Range<usize>, text: &str) {
        let here = self.types_in_text() && self.pieces().is_none();
        let Some((anchor, active)) = self.places_of(part).filter(|_| here) else {
            return self.type_text(text);
        };
        let text = &compose(text);
        let over = Selection { anchor, active, goal_x: None };
        let goes_on = self.typing_open && self.selection == Selection::caret(active);
        self.select(over);
        self.words = None;
        if self.deletes_marker(false) {
            // It asks first, and what it asks about stays selected.
            return if text.is_empty() { self.delete_by_key(false) } else { self.type_text(text) };
        }
        let place = self.place_in_window();
        // Undo puts the insertion point back behind the letter.
        self.caret(active);
        self.typing_open = goes_on;
        let there = &self.story.paragraphs[active.paragraph].text()[..active.offset];
        let there = there.get(anchor.offset..).filter(|_| anchor.paragraph == active.paragraph);
        self.begin_typing(Typed::over(text, there.unwrap_or_default()));
        self.select(over);
        if text.is_empty() {
            let format = self.typing_format_for_selection();
            self.take_out(false);
            self.typing = Some(format);
        } else {
            self.put_typed(text);
        }
        self.end_step();
        self.typing_open = true;
        self.keep_place(place);
    }

    /// The reader, or whatever else works on the text of [`Self::reading`], selects a part of it.
    pub fn read_at(&mut self, selected: Range<usize>, backward: bool) {
        let Some((start, end)) = self.places_of(selected) else { return };
        let (anchor, active) = if backward { (end, start) } else { (start, end) };
        // Elsewhere what is typed next is a step of its own, as after a click.
        self.typing_open &= (self.selection.anchor, self.selection.active) == (anchor, active);
        self.select(Selection { anchor, active, goal_x: None });
        self.typing = None;
        self.low = false;
        self.show_line();
    }

    /// Where a part of the text of [`Self::reading`] shows, or as much of it as its first line has.
    pub fn read_rect(&self, part: Range<usize>) -> Option<Rect> {
        let places = self.lines_read().places;
        let find = |n: usize| places.get(places.partition_point(|&(at, _)| at < n)).or(places.last());
        let (&(_, from), &(_, to)) = (find(part.start)?, find(part.end)?);
        let start = self.caret_at(self.target, from)?;
        let end = self.caret_at(self.target, to).filter(|end| end.y == start.y);
        let width = end.map_or_else(|| self.rest_of_line(self.target, from), |end| end.x - start.x);
        Some(Rect { width: width.max(0.0), ..start })
    }

    /// The character that shows at a point of the view, by its place.
    fn shown_at(&self, x: f64, y: f64) -> Option<(Part, Position)> {
        let (part, x_in, y_in) = self.text_at(x, y)?;
        let layout = self.layout_of(part);
        let (p, line) = layout.line_at(y_in);
        let line = &layout.paragraphs[p][line];
        let mut edges = line.edges.iter().zip(line.edges.iter().skip(1));
        let ((offset, _), _) = edges.find(|(start, end)| (start.1..end.1).contains(&x_in))?;
        let at = Position::new(p, offset);
        // Beside the text the nearest line does not count.
        let there = self.caret_at(part, at)?;
        (there.y..there.y + there.height).contains(&y).then_some((part, at))
    }

    /// The place in the text of [`Self::reading`] of the character that shows at a point of the view; none if that
    /// is not in it.
    pub fn read_point(&self, x: f64, y: f64) -> Option<usize> {
        let (_, at) = self.shown_at(x, y).filter(|(part, _)| *part == self.target)?;
        let places = self.lines_read().places;
        places.iter().find(|(_, place)| *place == at).map(|&(n, _)| n)
    }

    /// How wide the text is from a place to the end of its line.
    fn rest_of_line(&self, part: Part, at: Position) -> f64 {
        let layout = self.layout_of(part);
        let line = &layout.paragraphs[at.paragraph][layout.line_of(at)];
        line.edges.last().map_or(0.0, |(_, x)| x - layout.x_of(at))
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
        self.language().say(&name, "")
    }

    /// The page of the main text with the moving end of the selection, from 0, and its number on paper.
    fn page_read(&self) -> (usize, usize) {
        let layout = self.layout();
        let at = self.selection.active;
        let page = self.pages().page_of_line(layout.before(at.paragraph).lines + layout.line_of(at));
        (page, page + usize::from(self.rest.numbering.first_page))
    }

    fn lines_read(&self) -> Lines {
        let (story, layout) = (&self.story, self.layout());
        let at = self.selection.active;
        let in_body = self.target == Part::Body;
        let pages = self.pages();
        let last = story.paragraphs.len() - 1;
        let read = if in_body {
            let (page, count) = (self.page_read().0, layout.before(last + 1).lines);
            let some = if self.reads.on { PAGES } else { 1 };
            let from = page / some * some;
            pages.lines_of(from, count).start..pages.lines_of(from + some - 1, count).end
        } else {
            let block = (layout.before(at.paragraph).lines + layout.line_of(at)) / LINES;
            block * LINES..(block + 1) * LINES
        };
        let is_read = |n: usize| read.contains(&n);

        // The page of a line as it is numbered on paper.
        let number = |line: usize| {
            if in_body { pages.page_of_line(line) + usize::from(self.rest.numbering.first_page) } else { 0 }
        };

        let (mut text, mut places, mut begins, mut units) = (String::new(), Vec::new(), Vec::new(), 0);
        let mut say = |what: &str| {
            text.push_str(what);
            units += what.encode_utf16().count();
            units
        };
        let first = layout.paragraph_of(read.start);
        let mut n = layout.before(first).lines;
        for (p, paragraph) in story.paragraphs.iter().enumerate().skip(first) {
            if n >= read.end {
                break;
            }
            self.worked(|work| work.looked += 1);
            let count = layout.paragraphs[p].len();
            for (l, line) in layout.paragraphs[p].iter().enumerate() {
                n += 1;
                if !is_read(n - 1) {
                    continue;
                }
                let mut from = say("");
                begins.push(from);
                if l == 0
                    && let Some(table) = &paragraph.table_before
                {
                    let rows = crate::table::rows(table);
                    let columns = rows.iter().map(Vec::len).max().unwrap_or(0);
                    let table = format!("[table of {} rows and {columns} columns]", rows.len());
                    from = say(&(self.language().say(&table, "") + "\n"));
                    begins.push(from);
                }
                for (k, c) in paragraph.text()[line.range.clone()].char_indices() {
                    let place = Position::new(p, line.range.start + k);
                    places.push((from, place));
                    from = match self.said(c, story, place, || number(n - 1)) {
                        Some(what) => say(&what),
                        None => say(c.encode_utf8(&mut [0; 4])),
                    };
                }
                if l + 1 == count {
                    places.push((from, Position::new(p, line.range.end)));
                }
                if l + 1 < count || p < last {
                    let next = say(if l + 1 < count && self.reads.joined { "" } else { "\n" });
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
        Lines { text, places, begins }
    }

    /// What stands for a character that has no letter of its own: the number or date it shows, or its name.
    fn said(&self, c: char, story: &Story, at: Position, page: impl Fn() -> usize) -> Option<String> {
        if !special::is_private(c) {
            return None;
        }
        let numbers = self.numbers_at(self.target);
        Some(match c {
            special::FOOTNOTE if numbers.auto => {
                let before = self.layout().before(at.paragraph).notes
                    + story.paragraphs[at.paragraph].table_marks().notes;
                let number = numbers.reference + before + story.paragraphs[at.paragraph].notes_to(at.offset);
                self.language().say(&format!("[footnote {number}]"), "")
            }
            special::FOOTNOTE_NUMBER if numbers.auto => numbers.note.to_string(),
            special::FOOTNOTE | special::FOOTNOTE_NUMBER => self.language().say("[footnote]", ""),
            special::PAGE_NUMBER => match page() {
                0 => self.language().say("[page number]", ""),
                page => page.to_string(),
            },
            special::DATE => self.clock().date_text(self.language()),
            special::TIME => self.clock().time_text(self.language()),
            special::GRAPHIC => self.language().say("[picture]", ""),
            special::HEADER => self.language().say("[header]", ""),
            special::FOOTER => self.language().say("[footer]", ""),
            _ => self.language().say("[field]", ""),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Habits, ViewKind};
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

    /// The letter behind the insertion point gives way, as the accents of a held key have it.
    fn accent(s: &mut S, accent: &str) {
        let end = s.reading().selected.end;
        s.type_over(end - 1..end, accent);
    }

    /// In WriteNow's habits that is what Undo does next.
    fn redo(s: &mut S) {
        if s.habits() == Habits::Today { s.redo() } else { s.undo() }
    }

    #[test]
    fn an_accent_takes_the_place_of_its_letter() {
        for habits in [Habits::WriteNow, Habits::Today] {
            let mut s = Session::new(Tens);
            s.set_habits(habits);
            s.type_text("Dear ");
            s.end_typing();
            s.key("alt+b").unwrap();
            for c in ["R", "e", "n", "e"] {
                s.type_text(c);
            }
            let typed = s.undo_item();
            accent(&mut s, "é");
            assert_eq!(read(&s), "Dear René|");
            let bold = s.story.paragraphs[0].format_at(9).bold;
            assert!(bold, "as the letter was");
            // With the rest of the word it is one step.
            s.type_text("e");
            assert_eq!((read(&s), s.undo_item()), ("Dear Renée|".to_owned(), typed));
            s.undo();
            assert_eq!(read(&s), "Dear |");
            redo(&mut s);
            assert_eq!(read(&s), "Dear Renée|");
            // One that was typed before comes back.
            s.end_typing();
            accent(&mut s, "ë");
            assert_eq!(read(&s), "Dear Renéë|");
            s.undo();
            assert_eq!(read(&s), "Dear Renée|");
        }
    }

    #[test]
    fn a_letter_taken_back_for_another() {
        for habits in [Habits::WriteNow, Habits::Today] {
            let mut s = Session::new(Tens);
            s.set_habits(habits);
            s.type_text("Rene");
            accent(&mut s, "");
            assert_eq!(read(&s), "Ren|");
            s.type_text("é");
            s.type_text("e");
            assert_eq!(read(&s), "Renée|");
            s.undo();
            assert_eq!(read(&s), "|", "{habits:?}: one step");
            // And when it was not the last thing typed.
            redo(&mut s);
            s.end_typing();
            accent(&mut s, "");
            s.type_text("ë");
            assert_eq!(read(&s), "Renéë|");
            s.undo();
            assert_eq!(read(&s), "Renée|");
        }
    }

    /// A text without spaces is parted after twenty letters, but not between a letter and its accent.
    #[test]
    fn an_accent_at_the_end_of_a_long_step() {
        let mut s = Session::new(Tens);
        s.set_habits(Habits::Today);
        (0..20).for_each(|_| s.type_text("e"));
        accent(&mut s, "é");
        s.undo();
        assert_eq!(read(&s), "|");
    }

    #[test]
    fn an_accent_behind_characters_of_several() {
        for before in ["👨‍👩‍👧", "🇳🇱", "e\u{331}", "𝄞", "’", "\t"] {
            let mut s = Session::new(Tens);
            s.type_text(before);
            s.type_text("e");
            accent(&mut s, "é");
            assert_eq!(read(&s), format!("{before}é|"));
        }
        // A letter that is one of several goes as a whole.
        let mut s = Session::new(Tens);
        s.type_text("xe\u{331}");
        s.type_over(1..3, "é");
        assert_eq!(read(&s), "xé|");
    }

    #[test]
    fn an_accent_in_every_text() {
        type Go = fn(&mut S);
        let to_each: [(&str, Go); 3] = [
            ("Header 1", |s| keys(s, &["alt+shift+h"])),
            ("Footnote 1", S::insert_footnote),
            ("Table, row 1, column 1", |s| s.insert_table_with(1, 3, 2)),
        ];
        for (place, go) in to_each {
            let mut s = Session::new(Tens);
            s.type_text("Above\r");
            go(&mut s);
            s.type_text("One cafe");
            accent(&mut s, "é");
            assert_eq!(s.reading().place, place);
            assert!(read(&s).ends_with("One café|"), "{place}: {}", read(&s));
            s.type_text(".");
            s.undo();
            assert!(!read(&s).contains("caf"), "{place}: {}", read(&s));
        }
    }

    /// Dictation puts right what it took for another word, wherever that is, and goes on from there.
    #[test]
    fn a_word_put_right() {
        let mut s = Session::new(Tens);
        s.type_text("there are too of them");
        s.type_over(10..13, "two");
        assert_eq!(read(&s), "there are two| of them");
        s.undo();
        assert!(read(&s).contains("too"), "a step of its own: {}", read(&s));
        // A footnote is not typed over without a question.
        let mut s = Session::new(Tens);
        s.type_text("one");
        s.insert_footnote();
        s.show(ViewKind::Document);
        let end = s.reading().text.len();
        s.type_over(2..end, "x");
        assert!(s.alert.is_some() && s.reading().text.starts_with("one"));
    }

    /// A screen reader frames what it reads: characters of ten points, from the margin at 72.
    #[test]
    fn where_the_text_that_is_read_shows() {
        let mut s = Session::new(Tens);
        s.type_text(&format!("One two {}\rthree", "a".repeat(60)));
        let line = s.read_rect(0..3).expect("the first line");
        let caret = s.view().caret.expect("an insertion point");
        assert_eq!((line.x, line.width, line.height), (72.0, 30.0, caret.height));
        assert_eq!(s.read_rect(4..7).map(|r| (r.x, r.y, r.width)), Some((112.0, line.y, 30.0)));
        let text = s.reading().text;
        let (second, last) = (text.find('a').unwrap(), text.find('t').unwrap());
        assert_eq!((last, text.rfind("three")), (4, Some(text.len() - 5)));
        // Over more lines the first one counts, and at the end of all there is nothing to show.
        assert_eq!(s.read_rect(0..second + 5).map(|r| (r.x, r.y, r.width)), Some((72.0, line.y, 80.0)));
        let end = s.read_rect(text.len()..text.len()).expect("the end");
        assert_eq!((end.x, end.y, end.width), (caret.x, caret.y, 0.0));
        // And back from a place.
        for (n, across) in [(0, 0.0), (0, 9.0), (5, 52.0), (7, 70.0)] {
            assert_eq!(s.read_point(72.0 + across, line.y + 5.0), Some(n), "{across} points across");
        }
        for (x, y) in [(caret.x + 9.0, caret.y + 5.0), (71.0, line.y + 5.0), (80.0, 300.0), (80.0, 10.0)] {
            assert_eq!(s.read_point(x, y), None, "nothing at {x}, {y}");
        }
    }

    /// What is read is one text, a cell's alone.
    #[test]
    fn a_place_in_another_text() {
        let mut s = Session::new(Tens);
        s.type_text("above\r");
        let above = s.read_rect(1..2).expect("a letter that shows");
        let (x, y) = (above.x + above.width / 2.0, above.y + above.height / 2.0);
        s.key("alt+shift+t").unwrap();
        s.key("Return").unwrap();
        s.type_text("cell");
        let caret = s.view().caret.expect("an insertion point");
        assert_eq!(s.read_point(caret.x - 9.0, caret.y + 5.0), Some(3));
        assert_eq!(s.read_point(x, y), None, "that is the main text");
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

    /// To whom it is read aloud it goes on after the page.
    #[test]
    fn more_than_the_page_for_whoever_listens() {
        let text = (1..=1200).map(|n| format!("Line {n}")).collect::<Vec<_>>().join("\r");
        let mut s = Session::open(Document::from_text(&text, false), Tens);
        s.type_text(&special::PAGE_NUMBER.to_string());
        s.caret(Position::new(0, 0));
        let page = s.reading().text;
        s.reads.on = true;
        let read = s.reading();
        assert!(read.text.starts_with(&page) && read.lines.is_empty());
        // The page number is of the page that it is on.
        let count = page.lines().count();
        let next = s.story.paragraphs.len().min(count + 3);
        s.caret(Position::new(next, 0));
        s.type_text(&special::PAGE_NUMBER.to_string());
        assert!(s.reading().text.contains(&format!("\n2Line {}\n", next + 1)), "in {}", next + 1);
        // The place in it follows, and what is said of that; the text stays as it is.
        let whole = s.reading();
        assert_eq!(whole.place, "Page 2");
        s.read_at(0..0, false);
        assert_eq!((s.reading().text, s.reading().place), (whole.text.clone(), "Page 1".to_owned()));
        // All of what is selected is.
        keys(&mut s, &["alt+a"]);
        let last = s.reading();
        assert!(last.text.ends_with("Line 1200") && last.selected.end == last.text.encode_utf16().count());
        assert!(!last.text.contains("Line 700\n"), "but not a whole book");
    }

    /// A voice does not stop where a line only goes on in the next.
    #[test]
    fn lines_without_a_break() {
        let mut s = Session::new(Tens);
        let long = format!("{} {} {}", "a".repeat(30), "b".repeat(30), "c".repeat(30));
        s.type_text(&format!("{long}\rEnd"));
        let broken = s.reading();
        assert_eq!(broken.text.lines().count(), 4);
        s.reads.joined = true;
        let joined = s.reading();
        assert_eq!((joined.text.as_str(), joined.lines), (&*format!("{long}\nEnd"), vec![0, 31, 62, 93]));
        assert_eq!(joined.selected, 96..96);
        for at in [0, 30, 31, 32, 61, 62, 92, 93, 94] {
            s.read_at(at..at, false);
            assert_eq!(s.reading().selected, at..at);
            assert_eq!(s.selection.active, Position::new(at / 93, at % 93));
        }
        // Where the page ends in a paragraph, too.
        s.read_at(96..96, false);
        s.type_text(&format!("\r{}", format!("{} ", "d".repeat(30)).repeat(100)));
        s.caret(Position::new(0, 0));
        let (page, end) = (s.reading(), s.reading().text.len());
        assert!(page.place == "Page 1" && page.text.ends_with("d "), "{page:?}");
        s.read_at(end..end, false);
        let next = s.reading();
        assert_eq!((next.place.as_str(), next.selected, next.lines[1]), ("Page 2", 0..0, 31));
    }

    /// What is typed where a reader or an input method has put the insertion point is a step of its own, and Redo
    /// of the one before leaves it where that ended.
    #[test]
    fn typing_goes_on_only_where_it_was() {
        let mut s = Session::new(Tens);
        s.set_habits(Habits::Today);
        s.type_text("al");
        s.read_at(2..2, false);
        s.type_text("pha");
        assert_eq!(s.steps(), [1, 0]);
        s.read_at(0..0, false);
        s.type_over(0..0, "");
        assert_eq!((s.steps(), read(&s).as_str()), ([1, 0], "|alpha"));
        s.undo();
        s.redo();
        assert_eq!(read(&s), "alpha|");
        s.read_at(0..0, false);
        s.type_text("x");
        s.undo();
        assert_eq!(read(&s), "|alpha");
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
        // Without numbers of their own a note begins with the same words as its reference.
        s.show(ViewKind::Document);
        let mut setup = s.page_setup();
        setup.numbering.auto_notes = false;
        assert!(s.set_page_setup(setup));
        assert_eq!(read(&s).replace('|', ""), "Alpha[footnote][header]1");
        s.show(ViewKind::Footnotes);
        assert_eq!(read(&s), "[footnote]One|");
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
