//! Tables among the rest of the text: the keys beside them, their notes and bands, and other kinds of files.

use super::notes_tests::Tens;
use super::*;

/// The text before each note's reference, with the note's own.
fn notes(s: &Session<Tens>) -> Vec<(String, String)> {
    fn go(story: &Story, out: &mut Vec<String>) {
        for p in &story.paragraphs {
            for c in p.table_before.iter().flat_map(|t| &t.cells) {
                go(&c.story, out);
            }
            let text = p.text();
            for (i, _) in text.match_indices(special::FOOTNOTE) {
                let word = text[..i].rsplit(|c: char| !c.is_alphanumeric()).next().unwrap_or("");
                out.push(word.to_owned());
            }
        }
    }
    let doc = s.document();
    let mut words = Vec::new();
    go(&doc.body, &mut words);
    let notes = doc.footnotes.iter().map(|n| n.text().replace(special::FOOTNOTE_NUMBER, ""));
    words.into_iter().zip(notes).collect()
}

#[test]
fn text_to_table_keeps_each_note_with_its_reference() {
    for habits in [Habits::WriteNow, Habits::Today] {
        for format in 1..=8 {
            let mut s = Session::new(Tens);
            s.set_habits(habits);
            for (text, note) in [("h\ti\ra\tb", "b"), ("\rc", "c"), ("\td", "")] {
                s.type_text(text);
                if !note.is_empty() {
                    s.insert_footnote();
                    s.type_text(note);
                    s.show(ViewKind::Document);
                }
            }
            s.key("alt+a").unwrap();
            s.text_to_table(format);
            let notes = notes(&s);
            assert!(
                notes.len() == 2 && notes.iter().all(|(word, note)| word == note),
                "format {format}: {notes:?}"
            );
        }
    }
}

#[test]
fn replace_all_with_a_return_before_the_cell_worked_in() {
    for habits in [Habits::WriteNow, Habits::Today] {
        let mut s = Session::new(Tens);
        s.set_habits(habits);
        s.type_text("a cat\r");
        s.insert_table_with(1, 2, 1);
        s.type_text("cat");
        (s.find.find_text, s.find.replace_text) = ("cat".to_owned(), "x^Ry".to_owned());
        s.replace_all();
        s.alert = None;
        assert_eq!(s.target, Part::Cell(Home::Body, 2, 0));
        assert_eq!(s.story.text(), "x\ry");
        assert_eq!(s.document().body.text(), "a x\ry\r");
        s.type_text("z");
        assert_eq!(s.story.text(), "x\ryz");
        s.undo();
        if habits == Habits::Today {
            s.undo();
            assert_eq!(s.document().body.text(), "a cat\r");
        }
    }
}

/// Tab in the last cell of a table in a header adds a row, for which the header must have room.
#[test]
fn a_row_added_with_tab_in_a_header() {
    for habits in [Habits::WriteNow, Habits::Today] {
        let mut s = Session::new(Tens);
        s.set_habits(habits);
        s.insert_header_footer(false);
        s.insert_table_with(1, 1, 1);
        assert!(matches!(s.target, Part::Cell(Home::Header(1), _, 0)));
        s.type_text("one");
        for text in ["two", "three", "four", "five"] {
            s.key("Tab").unwrap();
            let band = s.paper.header;
            s.fit_bands(true, true);
            assert_eq!(band, s.paper.header, "{habits:?} before {text}");
            s.type_text(text);
        }
    }
}

/// Deleting by words stops at a table, as Backspace does (T5).
#[test]
fn deleting_words_leaves_a_table() {
    for (key, place) in [
        ("BackSpace", (1, 0)),
        ("delete-word-left", (1, 0)),
        ("delete-line-start", (1, 0)),
        ("Delete", (0, 5)),
        ("delete-word-right", (0, 5)),
        ("delete-word-next", (0, 5)),
        ("delete-paragraph-end", (0, 5)),
    ] {
        let mut s = Session::new(Tens);
        s.set_habits(Habits::Today);
        s.type_text("Alpha\rBravo");
        s.caret(Position::new(1, 0));
        s.insert_table_with(1, 2, 1);
        s.retarget(Part::Body);
        s.caret(Position::new(place.0, place.1));
        let before = s.document().unchosen();
        s.key(key).unwrap();
        assert!(s.document().unchosen() == before, "{key}: {:?}", s.story.text());
    }
}

/// The margins of a cell that has become narrower than its indent stay in it.
#[test]
fn a_margin_beyond_the_cell_and_the_first_line_dragged() {
    use crate::ruler::{Change, DragKey, Marker};
    let mut s = Session::new(Tens);
    s.set_habits(Habits::Today);
    s.insert_table_with(1, 2, 1);
    s.retarget(Part::Cell(Home::Body, 1, 0));
    s.type_text("one");
    s.change_ruler(Change::Margin(Marker::LeftMargin, Twips::points(150)), DragKey::None);
    s.window_height = 700.0;
    let line = s.window_view().columns[0];
    let (x, y) = (line.x + 2.0, line.y + line.height / 2.0);
    s.click_view(x, y, 1);
    s.extend_view(x - 100.0, y);
    s.window_view();
    s.extend_view(x - 200.0, y);
    s.release();
    s.change_ruler(Change::Margin(Marker::FirstLine, Twips::points(10)), DragKey::None);
    assert!(s.shown_ruler().right_margin >= Twips(0));
}

/// A table in a header, a footer or a note keeps its text in every kind of file.
#[test]
fn tables_outside_the_main_text_in_other_files() {
    let mut s = Session::new(Tens);
    s.type_text("Main");
    s.insert_footnote();
    s.type_text("note");
    s.insert_table_with(1, 1, 1);
    s.type_text("inNote");
    s.show(ViewKind::Document);
    s.insert_header_footer(false);
    s.insert_table_with(1, 1, 1);
    s.type_text("inHeader");
    s.show(ViewKind::Document);
    s.insert_header_footer(true);
    s.insert_table_with(1, 1, 1);
    s.type_text("inFooter");
    let doc = s.document();
    let text = |doc: &Document| {
        let mut doc = doc.clone();
        let others = doc.headers.iter_mut().chain(&mut doc.footers).chain(&mut doc.footnotes);
        others
            .chain([&mut doc.body])
            .map(|s| {
                s.flatten_tables(false);
                s.text()
            })
            .collect::<Vec<_>>()
            .join("|")
    };
    let files = [
        ("WriteNow", crate::wn::read(&crate::wn_write::write(&doc, &Tens)).ok()),
        ("RTF", crate::rtf_read::read(crate::rtf::to_rtf(&doc, &Tens).as_bytes(), &[], &Tens)),
        (
            "MacWrite",
            crate::macwrite::write(&doc, &Tens).ok().and_then(|w| crate::macwrite::read(&w.bytes, &Tens)),
        ),
        ("WriteNow 2", crate::wn2::write(&doc).and_then(|data| crate::wn2::read(&data).ok())),
    ];
    for (kind, back) in files {
        let text = text(&back.expect(kind));
        for word in ["Main", "note", "inNote", "inHeader", "inFooter"] {
            assert!(text.contains(word), "{kind} has no {word}: {text:?}");
        }
    }
}

/// A row of two cells, chosen by a drag from the first to the second, with "one" and "two" in them.
fn two_cells(habits: Habits) -> Session<Tens> {
    let mut s = Session::new(Tens);
    s.window_height = 700.0;
    s.set_habits(habits);
    s.insert_table_with(1, 2, 1);
    s.retarget(Part::Cell(Home::Body, 1, 0));
    s.choose_cell();
    s.type_text("one");
    s.key("Tab").unwrap();
    s.type_text("two");
    let (left, wide) = s.ruler_place();
    let view = s.window_view();
    let y = view.lines.iter().find(|l| l.pieces.iter().any(|p| p.text == "one")).unwrap().top + 6.0;
    s.click_view(left - 60.0, y, 1);
    s.extend_view(left + wide - 5.0, y);
    s.release();
    assert_eq!(s.chosen_cells(), 2);
    s
}

/// T25: a character style, a new one too, and both commands Remove go to all the chosen cells.
#[test]
fn styles_for_several_chosen_cells() {
    let formats = |s: &Session<Tens>| -> Vec<CharFormat> {
        let table = s.document().body.paragraphs[1].table_before.clone().unwrap();
        table.cells.iter().map(|c| c.story.paragraphs[0].runs()[0].format.clone()).collect()
    };
    for habits in [Habits::WriteNow, Habits::Today] {
        let removals = [Session::remove_character_changes, Session::remove_paragraph_changes];
        for remove in removals {
            let mut s = two_cells(habits);
            let plain = formats(&s);
            s.style(StyleCommand::Italic);
            assert!(formats(&s).iter().all(|f| f.italic));
            remove(&mut s);
            assert_eq!((formats(&s), s.chosen_cells()), (plain, 2));
            s.undo();
            assert!(formats(&s).iter().all(|f| f.italic), "{habits:?}");
        }
        let mut s = two_cells(habits);
        s.new_character_style();
        s.style(StyleCommand::Bold);
        s.key("Return").unwrap();
        let made = s.styles().numbers().last().unwrap();
        assert!(formats(&s).iter().all(|f| f.bold && f.style == made), "{habits:?}");
        s.apply_character_style(0);
        assert!(formats(&s).iter().all(|f| !f.bold && f.style == 0));
        s.apply_character_style(made);
        assert!(formats(&s).iter().all(|f| f.bold && f.style == made));
        s.undo();
        assert!(formats(&s).iter().all(|f| !f.bold && f.style == 0));
    }
}
