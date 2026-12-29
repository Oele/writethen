//! Find and Replace All in today's habits (docs/deviations.md).

use super::notes_tests::Tens;
use super::*;

type S = Session<Tens>;

fn select(s: &mut S, from: (usize, usize), to: (usize, usize)) {
    let at = |(paragraph, offset)| Position::new(paragraph, offset);
    s.select(Selection { anchor: at(from), active: at(to), goal_x: None });
}

/// "One cat" with a cat in a header, a note and the first of two cells below it, and "One cat more" after
/// those.
fn cats(habits: Habits) -> S {
    let mut s = Session::new(Tens);
    s.set_habits(habits);
    s.type_text("One cat");
    s.insert_header_footer(false);
    s.type_text("Header cat");
    s.show(ViewKind::Document);
    s.insert_footnote();
    s.type_text("Note cat");
    s.show(ViewKind::Document);
    s.type_text("\rOne cat more");
    select(&mut s, (1, 0), (1, 0));
    s.insert_table_with(1, 2, 1);
    s.type_text("cat");
    s.retarget(Part::Body);
    select(&mut s, (1, 5), (1, 5));
    (s.find.find_text, s.find.replace_text) = ("cat".to_owned(), "tiger".to_owned());
    s
}

/// The alert, answered.
fn alert(s: &mut S) -> String {
    let alert = s.alert.take();
    alert.unwrap_or_default()
}

#[test]
fn find_goes_round_all_of_the_document() {
    let mut s = cats(Habits::Today);
    let mut found = |backward: bool| {
        s.find.options.backward = backward;
        s.find_next();
        assert_eq!((s.alert.take(), s.selection.end().offset - s.selection.start().offset), (None, 3));
        (s.view_kind, s.target)
    };
    let cell = (ViewKind::Document, Part::Cell(Home::Body, 1, 0));
    let body = (ViewKind::Document, Part::Body);
    let (header, note) =
        ((ViewKind::HeaderFooter, Part::Header(1)), (ViewKind::Footnotes, Part::Footnote(0)));
    // The insertion point is in the last word but one of the main text.
    let on = [header, note, body, cell, body];
    assert_eq!([(); 5].map(|()| found(false)), on);
    assert_eq!([(); 4].map(|()| found(true)), [cell, body, note, header]);
    // The only one is found again and again, also with the insertion point in it.
    s.find.options.backward = false;
    s.find.find_text = "more".to_owned();
    s.show(ViewKind::Document);
    for _ in 0..3 {
        select(&mut s, (1, 10), (1, 10));
        s.find_next();
        assert_eq!((s.selection.start().offset, s.selection.end().offset), (8, 12));
        s.find_next();
        assert_eq!((alert(&mut s).as_str(), s.selection.start().offset), ("", 8));
        s.find.options.backward ^= true;
    }
    s.find.find_text = "dog".to_owned();
    s.find_next();
    assert_eq!((alert(&mut s).as_str(), s.selection.start().offset), ("Text not found.", 8));

    // WriteNow's stays in the main text and says so at its end.
    let mut s = cats(Habits::WriteNow);
    s.find_next();
    assert_eq!((alert(&mut s).as_str(), s.target), ("Text not found.", Part::Body));
}

#[test]
fn replace_all_goes_through_all_of_the_document() {
    let mut s = cats(Habits::Today);
    let before = s.document();
    s.replace_all();
    assert_eq!(alert(&mut s), "5 occurrences were replaced.");
    let doc = s.document();
    let texts = |doc: &Document| -> Vec<String> {
        let cells = doc.body.paragraphs[1].table_before.iter().flat_map(|t| &t.cells);
        let stories =
            [&doc.body, &doc.headers[1], &doc.footnotes[0]].into_iter().chain(cells.map(|c| &c.story));
        stories.map(Story::text).collect()
    };
    assert!(texts(&doc).iter().filter(|t| t.contains("tiger")).count() == 4, "{:?}", texts(&doc));
    assert!(texts(&doc).iter().all(|t| !t.contains("cat")), "{:?}", texts(&doc));
    // The insertion point is where it was: in the middle of a word replaced, behind it.
    assert_eq!((s.target, s.selection), (Part::Body, Selection::caret(Position::new(1, 9))));
    s.undo();
    assert!(s.document() == before);
    // From another view too, which stays.
    s.show(ViewKind::Footnotes);
    s.replace_all();
    assert_eq!((alert(&mut s).as_str(), s.view_kind), ("5 occurrences were replaced.", ViewKind::Footnotes));
    // One has no plural.
    s.find.find_text = "more".to_owned();
    s.replace_all();
    assert_eq!(alert(&mut s), "1 occurrence was replaced.");
    s.replace_all();
    assert_eq!(alert(&mut s), "Text not found.");
    // The place in the main text is kept behind another view.
    let mut s = Session::new(Tens);
    s.set_habits(Habits::Today);
    s.type_text("cat two");
    select(&mut s, (0, 4), (0, 7));
    s.show(ViewKind::HeaderFooter);
    (s.find.find_text, s.find.replace_text) = ("cat".to_owned(), "x".to_owned());
    s.replace_all();
    s.show(ViewKind::Document);
    assert_eq!((s.selection.anchor, s.selection.active), (Position::new(0, 2), Position::new(0, 5)));
}

/// As in Word it stays in a selection, but not in a word that is selected, such as the one just found.
#[test]
fn replace_all_in_the_selection() {
    let mut s = Session::new(Tens);
    s.set_habits(Habits::Today);
    s.type_text("cat cat cat cat\rcat");
    (s.find.find_text, s.find.replace_text) = ("cat".to_owned(), "tiger".to_owned());
    select(&mut s, (0, 11), (0, 2));
    s.replace_all();
    assert_eq!(alert(&mut s), "2 occurrences were replaced in the selection.");
    assert_eq!(s.story.text(), "cat tiger tiger cat\rcat");
    // It stays selected, the other way round too.
    assert_eq!((s.selection.anchor, s.selection.active), (Position::new(0, 15), Position::new(0, 2)));
    s.find.find_text = "dog".to_owned();
    s.replace_all();
    assert_eq!(alert(&mut s), "Text not found in the selection.");
    // Two words that are the text looked for are no such selection.
    (s.find.find_text, s.find.replace_text) = ("cat tiger".to_owned(), "x".to_owned());
    select(&mut s, (0, 0), (0, 9));
    s.replace_all();
    assert_eq!(
        (alert(&mut s).as_str(), s.story.text()),
        ("1 occurrence was replaced.", "x tiger cat\rcat".to_owned())
    );
    (s.find.find_text, s.find.replace_text) = ("cat".to_owned(), "dog".to_owned());
    select(&mut s, (0, 2), (0, 8));
    s.replace_all();
    assert_eq!(s.story.text(), "x tiger dog\rdog");
}

/// What Find selected, and what Replace and Replace All left selected of it, is not for the next Replace All to stay in.
#[test]
fn replace_all_after_find() {
    let mut s = Session::new(Tens);
    s.set_habits(Habits::Today);
    s.type_text("one cat one cat dog bird");
    let all = |s: &mut S, find: &str, by: &str| {
        (s.find.find_text, s.find.replace_text) = (find.to_owned(), by.to_owned());
        s.replace_all();
        (alert(s), s.story.text())
    };
    s.find.find_text = "one cat".to_owned();
    s.find_next();
    let once = "1 occurrence was replaced.".to_owned();
    assert_eq!(all(&mut s, "bird", "fish"), (once.clone(), "one cat one cat dog fish".to_owned()));
    let twice = "2 occurrences were replaced.".to_owned();
    assert_eq!(all(&mut s, "one cat", "two cats"), (twice, "two cats two cats dog fish".to_owned()));
    assert_eq!(all(&mut s, "dog", "wolf"), (once.clone(), "two cats two cats wolf fish".to_owned()));
    s.find.replace_text = "a b".to_owned();
    s.replace();
    assert_eq!(all(&mut s, "wolf", "dog"), (once, "a b two cats dog fish".to_owned()));
    // The same words selected by hand are.
    select(&mut s, (0, 0), (0, 3));
    assert_eq!(all(&mut s, "dog", "wolf").0, "Text not found in the selection.");
}

/// The table in a selection goes along; of chosen cells only those; and over several notes the pieces of them.
#[test]
fn replace_all_in_cells_and_notes() {
    let mut s = cats(Habits::Today);
    select(&mut s, (0, 7), (1, 4));
    s.replace_all();
    assert_eq!(alert(&mut s), "1 occurrence was replaced in the selection.");
    s.undo();
    s.retarget(Part::Cell(Home::Body, 1, 0));
    s.caret(Position::new(0, 0));
    s.type_text("cat");
    s.choose_from(0, 1);
    s.replace_all();
    assert_eq!(
        (alert(&mut s).as_str(), s.chosen_cells()),
        ("2 occurrences were replaced in the selection.", 2)
    );
    let mut s = Session::new(Tens);
    s.set_habits(Habits::Today);
    for text in ["cat cat", "cat", "cat cat"] {
        s.insert_footnote();
        s.type_text(text);
        s.show(ViewKind::Document);
    }
    (s.find.find_text, s.find.replace_text) = ("cat".to_owned(), "tiger".to_owned());
    s.show(ViewKind::Footnotes);
    let n = special::FOOTNOTE_NUMBER.len_utf8();
    let at = |note, offset| (Home::Footnote(note), Position::new(0, offset));
    s.select_over(at(0, n + 4), at(2, n + 3), None);
    s.replace_all();
    assert_eq!(alert(&mut s), "3 occurrences were replaced in the selection.");
    let notes: Vec<String> = s.document().footnotes.iter().map(Story::text).collect();
    let notes = notes.iter().map(|t| t.trim_start_matches(special::FOOTNOTE_NUMBER)).collect::<Vec<_>>();
    assert_eq!(notes, ["cat tiger", "tiger", "tiger cat"]);
    assert_eq!((s.anchor(), s.selection.active), (at(0, n + 4), Position::new(0, n + 5)));
}

/// A header grows with what Replace All puts in it, also when the last match is in a footer.
#[test]
fn replace_all_makes_every_band_high_enough() {
    for habits in [Habits::WriteNow, Habits::Today] {
        let mut s = Session::new(Tens);
        s.set_habits(habits);
        s.insert_header_footer(false);
        s.type_text("cat");
        s.show(ViewKind::Document);
        s.insert_header_footer(true);
        s.type_text("cat");
        (s.find.find_text, s.find.replace_text) = ("cat".to_owned(), "x^Rx^Rx^Rx^Rx^Rx".to_owned());
        s.replace_all();
        let have = [s.paper.header, s.paper.footer];
        s.fit_bands(true, true);
        assert_eq!(have, [s.paper.header, s.paper.footer], "{habits:?}");
    }
}
