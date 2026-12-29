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

/// "up", a table of `columns` and `rows` with "A", "B" and so on in its cells, and "low" below it; the insertion point
/// is in cell `c`, behind its letter.
fn lettered(habits: Habits, columns: usize, rows: usize, c: usize) -> Session<Tens> {
    let mut s = Session::new(Tens);
    s.set_habits(habits);
    s.type_text("up\rlow");
    s.caret(Position::new(1, 0));
    s.insert_table_with(4, columns, rows);
    for (i, letter) in ('A'..='Z').take(columns * rows).enumerate() {
        if i > 0 {
            s.key("Tab").unwrap();
        }
        s.type_text(&letter.to_string());
    }
    for _ in c + 1..columns * rows {
        s.key("shift+Tab").unwrap();
    }
    s.caret(Position::new(0, 1));
    s
}

fn cells(s: &Session<Tens>) -> Vec<String> {
    let document = s.document();
    let table = document.body.paragraphs.iter().find_map(|p| p.table_before.as_deref()).unwrap();
    table.cells.iter().map(|c| c.story.text().replace(special::GRAPHIC, "@")).collect()
}

type Command = fn(&mut Session<Tens>);

/// WriteNow then has all of the cell selected, and the next letter takes its place.
#[test]
fn a_command_in_a_cell_leaves_its_text() {
    let commands: [(Command, &str); 3] = [
        (|s| s.fill_cells(Rgb::BLACK), "AX"),
        (|s| s.set_borders([Some(1); 6]), "AX"),
        (|s| s.insert_graphic(Graphic::new(20, 10, vec![1])), "A@X"),
    ];
    for (command, wanted) in commands {
        for (habits, wanted) in [(Habits::Today, wanted), (Habits::WriteNow, "X")] {
            let mut s = lettered(habits, 2, 1, 0);
            command(&mut s);
            s.type_text("X");
            assert_eq!(cells(&s), [wanted, "B"], "{habits:?}");
        }
    }
    let mut s = Session::new(Tens);
    s.set_habits(Habits::Today);
    s.type_text("a\tb");
    s.key("alt+a").unwrap();
    s.text_to_table(1);
    s.type_text("X");
    assert_eq!(cells(&s), ["Xa", "b"]);
}

/// The same with a cell that is cut in two, and with one that others were joined into.
#[test]
fn typing_goes_on_in_a_cell_that_was_cut_or_joined() {
    for (tool, today, writenow) in
        [(5, ["AX", "B", ""], ["X", "B", ""]), (6, ["AX", "", "B"], ["X", "", "B"])]
    {
        for (habits, wanted) in [(Habits::Today, today), (Habits::WriteNow, writenow)] {
            let mut s = lettered(habits, 2, 1, 0);
            s.table_tool(tool).unwrap();
            s.type_text("X");
            assert_eq!(cells(&s), wanted, "{habits:?}, tool {tool}");
        }
    }
    for (habits, wanted) in [(Habits::Today, "A\rBX"), (Habits::WriteNow, "X")] {
        let mut s = lettered(habits, 2, 1, 0);
        s.key("shift+Right").unwrap();
        assert_eq!(s.chosen_cells(), 2);
        s.table_tool(7).unwrap();
        s.type_text("X");
        assert_eq!(cells(&s), [wanted], "{habits:?}");
        if habits == Habits::Today {
            s.undo();
            s.undo();
            assert_eq!(cells(&s), ["A", "B"]);
        }
    }
}

/// Where one cell alone is new it is the one chosen, and typing goes there.
#[test]
fn one_new_cell_is_typed_in() {
    for habits in [Habits::WriteNow, Habits::Today] {
        for (columns, tool) in [(2, 1), (1, 2)] {
            let mut s = lettered(habits, columns, 3 - columns, 0);
            if habits == Habits::WriteNow && tool == 1 {
                // There is no room for a wider one.
                let table = s.rest.body.paragraphs[1].table_before.as_deref_mut().unwrap();
                crate::table::squeeze(table, 200, &Tens);
            }
            s.table_tool(tool).unwrap();
            assert!(s.alert.is_none());
            s.type_text("X");
            assert_eq!(cells(&s), ["A", "X", "B"], "{habits:?}, tool {tool}");
            s.undo();
            if habits == Habits::Today {
                s.undo();
                assert_eq!(cells(&s), ["A", "B"]);
            }
        }
    }
}

/// WriteNow selects the text of the first cell after a row or a column has gone.
#[test]
fn typing_goes_on_beside_a_row_that_went() {
    for (tool, c, left, typed) in [
        (4, 3, "ABEF", 3), // the second row: the third has come there
        (4, 5, "ABCD", 3),
        (4, 0, "CDEF", 0),
        (3, 2, "BDF", 1),
        (3, 3, "ACE", 1),
    ] {
        for habits in [Habits::Today, Habits::WriteNow] {
            let mut s = lettered(habits, 2, 3, c);
            s.table_tool(tool).unwrap();
            let mut wanted: Vec<String> = left.chars().map(String::from).collect();
            assert_eq!(cells(&s), wanted);
            s.type_text("X");
            match habits {
                Habits::Today => wanted[typed].insert(0, 'X'),
                Habits::WriteNow => wanted[0] = "X".to_owned(),
            }
            assert_eq!(cells(&s), wanted, "{habits:?}, tool {tool} in cell {c}");
        }
    }
}

/// Copied cells come as a table into the text. In WriteNow what is behind them then is in Table Style, whose margins
/// are 4 points from the paper's edge; in today's habits it stays as it was.
#[test]
fn the_text_behind_pasted_cells() {
    for habits in [Habits::WriteNow, Habits::Today] {
        for (offset, behind) in [(0, "Xlow"), (1, "Xow"), (3, "X")] {
            let mut s = lettered(habits, 2, 1, 0);
            s.key("shift+Right").unwrap();
            assert_eq!(s.chosen_cells(), 2);
            s.copy();
            s.retarget(Part::Body);
            s.select(Selection { anchor: Position::new(1, 0), active: Position::new(1, 3), goal_x: None });
            s.style(StyleCommand::Bold);
            let ruler = s.story.paragraphs[1].format.clone();
            s.caret(Position::new(1, offset));
            s.paste();
            s.type_text("X");
            let last = &s.story.paragraphs[2];
            assert!(last.table_before.is_some() && last.text() == behind);
            assert_eq!(last.format == ruler, habits == Habits::Today, "{habits:?}, {behind}");
            assert!(habits == Habits::WriteNow || last.format_at(1).bold, "{behind}");
        }
    }
}

/// So it is with paragraphs copied out of a cell.
#[test]
fn paragraphs_pasted_out_of_a_cell() {
    for habits in [Habits::WriteNow, Habits::Today] {
        let mut s = lettered(habits, 2, 1, 0);
        s.type_text("\rmore\rlast");
        s.select(Selection { anchor: Position::new(0, 0), active: Position::new(2, 4), goal_x: None });
        s.copy();
        s.retarget(Part::Body);
        s.caret(Position::new(1, 3));
        s.paste();
        s.type_text("\rX");
        let story = &s.story;
        assert_eq!(story.text(), "up\rlowA\rmore\rlast\rX");
        let same = story.paragraphs.iter().skip(1).filter(|p| p.format == story.paragraphs[1].format).count();
        assert_eq!(same, if habits == Habits::Today { 4 } else { 1 }, "{habits:?}");
        // Into another cell they come as they are.
        s.retarget(Part::Cell(Home::Body, 1, 1));
        let ruler = s.story.paragraphs[0].format.clone();
        s.caret(Position::new(0, 1));
        s.paste();
        assert_eq!(s.story.text(), "BA\rmore\rlast");
        assert!(s.story.paragraphs.iter().all(|p| p.format == ruler));
    }
}
