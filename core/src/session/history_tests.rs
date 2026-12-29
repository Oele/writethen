//! Undo in many steps and Redo, as in today's habits (docs/deviations.md).

use super::notes_tests::Tens;
use super::*;

type S = Session<Tens>;

fn today() -> S {
    let mut s = Session::new(Tens);
    s.set_habits(Habits::Today);
    s
}

fn typed(s: &mut S, text: &str) {
    text.chars().for_each(|c| s.type_text(&c.to_string()));
}

fn keys(s: &mut S, keys: &[&str]) {
    keys.iter().for_each(|k| s.key(k).unwrap());
}

/// Selects in the first paragraph.
fn select(s: &mut S, from: usize, to: usize) {
    s.select(Selection { anchor: Position::new(0, from), active: Position::new(0, to), goal_x: None });
}

fn align(s: &mut S, to: Alignment) {
    s.change_ruler(crate::ruler::Change::Align(to), crate::ruler::DragKey::None);
}

/// What each Undo leaves, down to the first step; then all of it is done again.
fn undone(s: &mut S) -> Vec<String> {
    let last = s.story.text();
    let mut texts = Vec::new();
    while s.undo_item() != "Undo" {
        s.undo();
        texts.push(s.story.text());
    }
    for text in texts.iter().rev().skip(1).chain([&last]) {
        s.redo();
        assert_eq!(s.story.text(), *text);
    }
    assert_eq!(s.redo_item(), "Redo");
    texts
}

#[test]
fn typing_is_undone_by_words() {
    let mut s = today();
    typed(&mut s, "One two,  three");
    assert_eq!((s.undo_item(), s.redo_item()), ("Undo Typing".to_owned(), "Redo".to_owned()));
    assert_eq!(undone(&mut s), ["One two,  ", "One ", ""]);
    // Deleting is another step than typing, and takes words as well.
    keys(&mut s, &["BackSpace"; 9]);
    assert_eq!(s.story.text(), "One tw");
    assert_eq!(undone(&mut s)[..3], ["One two,", "One two,  three", "One two,  "]);
    typed(&mut s, "ist");
    assert_eq!(undone(&mut s)[..2], ["One tw", "One two,"]);
    // Return is one of its own.
    let mut s = today();
    typed(&mut s, "One\r\rtwo");
    assert_eq!(undone(&mut s), ["One\r\r", "One\r", "One", ""]);
    // A move of the insertion point begins another, there and back again.
    let mut s = today();
    typed(&mut s, "One");
    keys(&mut s, &["Left", "Right"]);
    typed(&mut s, "s");
    s.click(300, 128, 1);
    typed(&mut s, "x");
    assert_eq!(undone(&mut s), ["Ones", "One", ""]);
    // Without spaces it goes on for so long.
    let mut s = today();
    typed(&mut s, &"字".repeat(50));
    assert_eq!(undone(&mut s).iter().map(|t| t.chars().count()).collect::<Vec<_>>(), [40, 20, 0]);
    // What comes at one go is not parted.
    s.type_text("One two three four five six seven");
    assert_eq!(undone(&mut s)[0].chars().count(), 50);
}

#[test]
fn undo_and_redo_go_where_it_was() {
    let mut s = today();
    s.type_text("Alpha bravo charlie");
    select(&mut s, 6, 11);
    s.style(StyleCommand::Bold);
    s.type_text("delta");
    s.key("alt+Up").unwrap();
    s.insert_footnote();
    s.type_text("Note");
    s.show(ViewKind::Document);
    let ends = |s: &S| (s.view_kind, s.selection.start().offset, s.selection.end().offset);
    let mut there = Vec::new();
    for _ in 0..5 {
        s.undo();
        there.push(ends(&s));
    }
    let number = special::FOOTNOTE_NUMBER.len_utf8();
    let (text, notes) = (ViewKind::Document, ViewKind::Footnotes);
    // The note, its reference, the word, bold, and all.
    assert_eq!(there, [(notes, number, number), (text, 0, 0), (text, 6, 11), (text, 6, 11), (text, 0, 0)]);
    assert_eq!(s.undo_item(), "Undo");
    let mut there = Vec::new();
    for _ in 0..5 {
        // Wherever it is now.
        s.key("alt+Down").unwrap();
        s.redo();
        there.push(ends(&s));
    }
    let after = [(text, 19, 19), (text, 6, 11), (text, 11, 11), (notes, number, number)];
    assert_eq!(there[..4], after);
    assert_eq!(there[4], (notes, number + 4, number + 4));
}

/// The window moves only as far as it must to show what came back.
#[test]
fn undo_shows_what_it_did() {
    let mut s = today();
    s.type_text("One");
    for _ in 0..200 {
        s.type_text("\r");
    }
    select(&mut s, 0, 0);
    s.type_text("x");
    s.scroll_to(1500.0);
    s.undo();
    assert!(s.scroll < 100.0, "{}", s.scroll);
    s.scroll_to(40.0);
    s.redo();
    assert_eq!(s.scroll, 40.0);
}

#[test]
fn a_change_ends_what_could_be_redone() {
    let mut s = today();
    typed(&mut s, "One two");
    s.undo();
    assert_eq!(s.redo_item(), "Redo Typing");
    // Neither what changes nothing, nor Copy, nor a move does.
    keys(&mut s, &["alt+a", "alt+c", "Left", "BackSpace"]);
    align(&mut s, Alignment::Left);
    assert_eq!((s.steps(), s.redo_item()), ([1, 1], "Redo Typing".to_owned()));
    align(&mut s, Alignment::Right);
    assert_eq!((s.steps(), s.redo_item()), ([2, 0], "Redo".to_owned()));
    // Each command is a step, the same one twice as well.
    align(&mut s, Alignment::Center);
    assert_eq!((s.steps(), s.undo_item()), ([3, 0], "Undo Ruler Change".to_owned()));
}

/// What was copied or cut stays on the clipboard when it is undone.
#[test]
fn the_clipboard_stays() {
    let mut s = today();
    s.type_text("One two");
    select(&mut s, 0, 3);
    s.cut();
    s.undo();
    assert_eq!((s.story.text(), s.clipboard_text()), ("One two".to_owned(), Some("One".to_owned())));
    keys(&mut s, &["alt+Down", "alt+v"]);
    assert_eq!(s.story.text(), "One twoOne");
    // A style that Undo took away comes along with what has it.
    select(&mut s, 0, 3);
    s.new_character_style();
    s.name_style("Loud");
    s.key("Return").unwrap();
    let number = s.styles().numbers().find(|&n| s.styles().get(n).unwrap().name == "Loud").unwrap();
    s.copy();
    s.undo();
    assert!(s.styles().get(number).is_none());
    s.paste();
    assert!(s.styles().numbers().any(|n| s.styles().get(n).unwrap().name == "Loud"));
}

/// A copied look in a style that Revert to Saved, or Undo in WriteNow's habits, took away.
#[test]
fn a_copied_look_without_its_style() {
    for habits in [Habits::WriteNow, Habits::Today] {
        for reverts in [true, false] {
            let mut s = Session::new(Tens);
            s.set_habits(habits);
            typed(&mut s, "One two");
            let (saved, at) = (s.document(), s.selection);
            select(&mut s, 0, 3);
            s.new_character_style();
            s.style(StyleCommand::Bold);
            s.key("Return").unwrap();
            assert_ne!(s.current_format().style, 0);
            s.copy_chars();
            if reverts {
                s.revert(saved, at)
            } else {
                s.undo()
            }
            select(&mut s, 4, 7);
            s.paste_chars();
            assert_eq!((s.current_format().bold, s.current_format().style), (true, 0));
        }
    }
}

/// Another paper: the right margin stays where it was from the edge, and only what no longer fits is told of.
#[test]
fn another_paper() {
    let set = |s: &mut S, width: i32, columns: u8| {
        let mut setup = s.page_setup();
        (setup.paper.width, setup.paper.columns) = (Twips::points(width), columns);
        assert!(s.set_page_setup(setup));
        s.alert.take()
    };
    let mut s = today();
    typed(&mut s, "One");
    assert_eq!(set(&mut s, 595, 1), None);
    assert_eq!(s.story.paragraphs[0].format.right_margin, Twips::inches(1));
    assert_eq!(set(&mut s, 200, 1).as_deref(), Some(NO_ROOM));
    // It was so before.
    assert_eq!(set(&mut s, 190, 1), None);
    assert_eq!(set(&mut s, 612, 1), None);
    // One as wide as the text.
    s.open_table_dialog();
    s.insert_table();
    assert_eq!(set(&mut s, 595, 1), None);
    assert_eq!(set(&mut s, 500, 1).as_deref(), Some(BEYOND_THE_PAPER));
    assert_eq!(set(&mut s, 595, 3).as_deref(), Some(NO_ROOM));
    s.set_habits(Habits::WriteNow);
    assert_eq!(set(&mut s, 612, 1), None);
    assert_eq!(set(&mut s, 595, 1).as_deref(), Some(NARROWER));
}

/// Styles, the page setup and the boxes for even and odd pages, which WriteNow's Undo knows or not.
#[test]
fn everything_in_the_document_comes_back() {
    let mut s = today();
    s.type_text("One");
    let mut states = vec![s.document()];
    s.new_paragraph_style();
    s.name_style("New");
    s.key("Return").unwrap();
    states.push(s.document());
    let mut setup = s.page_setup();
    (setup.paper.columns, setup.numbering.first_page) = (2, 7);
    assert!(s.set_page_setup(setup));
    states.push(s.document());
    s.insert_header_footer(false);
    states.push(s.document());
    let top = s.stack().1.bars[0].rect.y;
    s.click_view(115.0, top + 5.0, 1);
    s.release();
    assert_ne!(s.document(), *states.last().unwrap());
    assert_eq!(s.undo_item(), "Undo Even/Odd Change");
    states.push(s.document());
    for state in states.iter().rev().skip(1) {
        s.undo();
        assert_eq!(s.document(), *state);
    }
    for state in &states[1..] {
        s.redo();
        assert_eq!(s.document(), *state);
    }
}

/// Page Setup's Fractional Widths may take a cell's text another number of lines: its row grows with it at once, does
/// not shrink again when they go off, and is as it was after Undo (T23).
#[test]
fn rows_follow_fractional_widths() {
    // Letters of 6 points, and of 6.5 with Fractional Widths.
    struct Parts;
    impl Metrics for Parts {
        fn advance(&self, _: &CharFormat, _: char) -> f64 {
            6.0
        }
        fn fractional_advance(&self, _: &CharFormat, _: char) -> f64 {
            6.5
        }
    }
    let rows = |s: &Session<Parts>| -> Vec<Vec<[i16; 2]>> {
        let doc = s.document();
        let tables =
            doc.stories().flat_map(|story| &story.paragraphs).filter_map(|p| p.table_before.as_ref());
        tables.map(|t| t.cells.iter().map(|c| [c.rect.top, c.rect.bottom]).collect()).collect()
    };
    let mut s = Session::new(Parts);
    s.set_habits(Habits::Today);
    s.insert_footnote();
    s.insert_table_with(1, 1, 2);
    s.type_text(&["nnnnn"; 12].join(" "));
    s.show(ViewKind::Document);
    s.insert_table_with(1, 1, 2);
    s.type_text(&["nnnnn"; 12].join(" "));
    let low = [[[0, 22], [21, 43]], [[0, 22], [21, 43]]];
    let high = [[[0, 38], [37, 59]], [[0, 38], [37, 59]]];
    assert_eq!(rows(&s), low);
    let turn = |s: &mut Session<Parts>, on: bool| {
        let mut setup = s.page_setup();
        setup.paper.fractional = on;
        assert!(s.set_page_setup(setup));
    };
    turn(&mut s, true);
    assert_eq!(rows(&s), high);
    s.undo();
    assert_eq!(rows(&s), low);
    s.redo();
    assert_eq!(rows(&s), high);
    turn(&mut s, false);
    assert_eq!(rows(&s), high);
}

/// WriteNow's one step is the first of today's, and the last one of today's is WriteNow's.
#[test]
fn habits_change_at_any_time() {
    let mut s = Session::new(Tens);
    assert_eq!(s.habits(), Habits::WriteNow);
    s.type_text("One");
    s.key("Left").unwrap();
    s.type_text("t");
    s.redo();
    assert_eq!((s.steps(), s.redo_item()), ([1, 0], "Can't Redo".to_owned()));
    let at = s.selection;
    s.set_habits(Habits::Today);
    assert_eq!((s.story.text(), s.selection, s.steps()), ("Onte".to_owned(), at, [1, 0]));
    s.type_text("u");
    assert_eq!(undone(&mut s), ["Onte", "One"]);
    s.undo();
    s.set_habits(Habits::WriteNow);
    assert_eq!((s.undo_item(), s.steps()), ("Undo Typing".to_owned(), [1, 0]));
    s.undo();
    assert_eq!((s.story.text(), s.undo_item()), ("One".to_owned(), "Redo Typing".to_owned()));
    // Undone, it is the one to redo.
    s.set_habits(Habits::Today);
    assert_eq!((s.undo_item(), s.redo_item()), ("Undo".to_owned(), "Redo Typing".to_owned()));
    s.redo();
    assert_eq!(s.story.text(), "Onte");
    // Copy is a step only in WriteNow.
    s.set_habits(Habits::WriteNow);
    keys(&mut s, &["alt+a", "alt+c"]);
    assert_eq!(s.undo_item(), "Undo Copy");
    s.set_habits(Habits::Today);
    assert_eq!((s.steps(), s.clipboard_text()), ([0, 0], Some("Onte".to_owned())));
}

/// The oldest steps go when there are too many, or when they take too much room; the last one stays.
#[test]
fn steps_have_limits() {
    let mut s = today();
    s.history.limits.0 = 100;
    (0..150).for_each(|k| s.type_text(&format!("{k} ")));
    assert_eq!(s.steps(), [100, 0]);
    let last = s.document();
    while s.steps()[0] > 0 {
        s.undo();
    }
    assert!(s.story.text().ends_with(" 48 49 "), "{}", s.story.text());
    while s.steps()[1] > 0 {
        s.redo();
    }
    assert_eq!(s.document(), last);
    // Each of these keeps all of the text once more.
    s.history.limits.1 = 50_000;
    for letter in 'a'..='t' {
        s.key("alt+a").unwrap();
        s.type_text(&letter.to_string().repeat(10_000));
    }
    assert!((3..6).contains(&s.steps()[0]), "{:?}", s.steps());
    // Another look of all of it does not.
    for k in 0..20 {
        s.key("alt+a").unwrap();
        s.size(10 + k);
    }
    assert!(s.steps()[0] > 20, "{:?}", s.steps());
    s.history.limits.1 = 0;
    s.size(9);
    assert_eq!(s.steps(), [1, 0]);
}

/// The insertion point is behind a guess, also after Undo and Redo, so that typing goes on there.
#[test]
fn a_guess_done_again_is_not_selected() {
    let mut s = Session::new(Tens);
    s.set_habits(Habits::Today);
    s.type_text("The qick");
    s.put_guess("quick");
    s.undo();
    s.redo();
    s.type_text("!");
    assert_eq!(s.story.text(), "The quick!");
}
