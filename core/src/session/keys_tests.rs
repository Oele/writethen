//! What today's keys do and WriteNow's do not (docs/deviations.md).

use super::notes_tests::Tens;
use super::*;

type S = Session<Tens>;

/// Where the end of the selection is that moves after each key, as paragraph and offset.
fn after(s: &mut S, keys: &[&str]) -> Vec<(usize, usize)> {
    let at = |s: &S| (s.selection.active.paragraph, s.selection.active.offset);
    keys.iter().map(|k| (s.key(k).unwrap(), at(s)).1).collect()
}

fn select(s: &mut S, from: (usize, usize), to: (usize, usize)) {
    let at = |(paragraph, offset)| Position::new(paragraph, offset);
    s.select(Selection { anchor: at(from), active: at(to), goal_x: None });
}

fn with(text: &str) -> S {
    let mut s = Session::new(Tens);
    s.type_text(text);
    select(&mut s, (0, 0), (0, 0));
    s
}

#[test]
fn by_words_and_paragraphs() {
    let mut s = with("One e.g. two\r\r(three) four");
    assert_eq!(
        after(&mut s, &["word-right"; 7]),
        [(0, 3), (0, 5), (0, 7), (0, 12), (2, 6), (2, 12), (2, 12)]
    );
    assert_eq!(after(&mut s, &["word-left"; 7]), [(2, 8), (2, 1), (0, 9), (0, 6), (0, 4), (0, 0), (0, 0)]);
    assert_eq!(
        after(&mut s, &["word-next"; 9]),
        [(0, 4), (0, 6), (0, 9), (0, 12), (1, 0), (2, 0), (2, 1), (2, 8), (2, 12)]
    );
    assert_eq!(after(&mut s, &["paragraph-start"; 4]), [(2, 0), (1, 0), (0, 0), (0, 0)]);
    assert_eq!(after(&mut s, &["paragraph-end"; 4]), [(0, 12), (1, 0), (2, 12), (2, 12)]);
    s.key("document-start").unwrap();
    assert_eq!(after(&mut s, &["paragraph-next"; 3]), [(1, 0), (2, 0), (2, 12)]);
    assert_eq!(after(&mut s, &["document-start", "document-end"]), [(0, 0), (2, 12)]);
}

/// With Shift the other end stays; without it they go on from a selection's start or end.
#[test]
fn selecting_and_from_a_selection() {
    let mut s = with("One two three\rfour");
    select(&mut s, (0, 5), (0, 5));
    after(&mut s, &["shift+word-right", "shift+word-right"]);
    assert_eq!((s.selection.anchor, s.selection.active), (Position::new(0, 5), Position::new(0, 13)));
    assert_eq!(after(&mut s, &["shift+document-start"]), [(0, 0)]);
    assert_eq!(s.selection.anchor, Position::new(0, 5));
    after(&mut s, &["shift+document-end"]);
    assert_eq!((s.selection.anchor, s.selection.active), (Position::new(0, 5), Position::new(1, 4)));
    // Made with the keys, so that WriteNow's would go on from its other end.
    assert_eq!(after(&mut s, &["word-left"]), [(0, 4)]);
    assert!(s.selection.is_empty());
    select(&mut s, (0, 2), (0, 5));
    assert_eq!(after(&mut s, &["word-right"]), [(0, 7)]);
    select(&mut s, (0, 2), (0, 5));
    assert_eq!(after(&mut s, &["paragraph-start"]), [(0, 0)]);
    select(&mut s, (0, 9), (0, 2));
    assert_eq!(after(&mut s, &["paragraph-end"]), [(0, 13)]);
    select(&mut s, (0, 9), (0, 9));
    after(&mut s, &["shift+paragraph-end", "shift+paragraph-end"]);
    assert_eq!((s.selection.anchor, s.selection.active), (Position::new(0, 9), Position::new(1, 4)));
}

#[test]
fn to_the_paragraphs_own_ends() {
    let mut s = with("One two\rthree");
    select(&mut s, (0, 4), (0, 4));
    assert_eq!(after(&mut s, &["this-paragraph-end"; 2]), [(0, 7), (0, 7)]);
    assert_eq!(after(&mut s, &["this-paragraph-start"; 2]), [(0, 0), (0, 0)]);
    select(&mut s, (0, 4), (0, 4));
    assert_eq!(after(&mut s, &["shift+this-paragraph-end"]), [(0, 7)]);
    assert_eq!(s.selection.anchor, Position::new(0, 4));
    // What is deleted up to there, and then the return.
    select(&mut s, (0, 3), (0, 3));
    after(&mut s, &["delete-paragraph-end"]);
    assert_eq!(s.story.text(), "One\rthree");
    after(&mut s, &["delete-paragraph-end"]);
    assert_eq!((s.story.text(), s.selection.active), ("Onethree".to_owned(), Position::new(0, 3)));
    after(&mut s, &["delete-paragraph-end"; 2]);
    assert_eq!(s.story.text(), "One");
}

/// By as much as Page Up and Page Down scroll, which is 501 of the window's 521 points; the lines are 16.
#[test]
fn by_pages() {
    let text = (0..100).map(|n| format!("{n:03} abc")).collect::<Vec<_>>().join("\r");
    let mut s = with(&text);
    select(&mut s, (3, 5), (3, 5));
    s.scroll_to(100.0);
    let (scroll, top) = (s.scroll, s.view().caret.unwrap().y);
    // Within the first page; the insertion point stays where it is in the window.
    assert_eq!(after(&mut s, &["page-down"]), [(34, 5)]);
    assert_eq!(s.view().caret.unwrap().y - s.scroll, top - scroll);
    let there = after(&mut s, &["page-down"; 6]);
    assert!(there.windows(2).all(|p| p[0].0 < p[1].0 || p[1] == (99, 7)), "{there:?}");
    // On the last line, and then at its end.
    assert_eq!(there[4..], [(99, 7), (99, 7)]);
    let back = after(&mut s, &["page-up"; 6]);
    assert!(back.windows(2).all(|p| p[0].0 > p[1].0 || p[1] == (0, 0)), "{back:?}");
    assert_eq!((back[5], s.scroll), ((0, 0), 0.0));
    // With Shift.
    select(&mut s, (1, 2), (1, 2));
    assert_eq!(after(&mut s, &["shift+page-down"]), [(32, 2)]);
    assert_eq!(s.selection.anchor, Position::new(1, 2));
    assert_eq!(after(&mut s, &["shift+page-up"; 2]), [(1, 2), (0, 2)]);
    // From a selection's end.
    select(&mut s, (1, 2), (4, 1));
    assert_eq!(after(&mut s, &["page-down"]), [(35, 1)]);
}

/// In columns they stay in the column, in a table they go from cell to cell, and among notes from one to the
/// next.
#[test]
fn by_pages_elsewhere() {
    let lines = |count: usize| "x\r".repeat(count);
    let mut s = with(&lines(200));
    let mut setup = s.page_setup();
    setup.paper.columns = 2;
    assert!(s.set_page_setup(setup));
    s.alert = None;
    let caret = |s: &S| s.view().caret.unwrap();
    // On the second column's first line.
    let second = (0..200).find(|&p| {
        select(&mut s, (p, 0), (p, 0));
        caret(&s).x > 200.0
    });
    let (x, y) = (caret(&s).x, caret(&s).y);
    after(&mut s, &["page-down"; 2]);
    assert_eq!(caret(&s).x, x);
    assert!(caret(&s).y > y + 900.0);
    after(&mut s, &["page-up"; 2]);
    assert_eq!((caret(&s).x, Some(s.selection.active.paragraph)), (x, second));

    let mut s = with("above\rbelow");
    select(&mut s, (1, 0), (1, 0));
    s.insert_table_with(1, 2, 25);
    s.retarget(Part::Body);
    select(&mut s, (0, 3), (0, 3));
    let mut go = |key| (after(&mut s, &[key])[0], s.target);
    let (first, Part::Cell(Home::Body, 1, cell)) = go("page-down") else { panic!("not in the table") };
    assert_eq!((first, cell % 2), ((0, 0), 0));
    assert!(cell > 30);
    assert_eq!(go("page-down"), ((1, 3), Part::Body));
    let (_, Part::Cell(Home::Body, 1, up)) = go("page-up") else { panic!("not in the table") };
    assert!(up < cell);
    // With Shift not out of the cell, and over the table from outside.
    s.type_text("one\rtwo");
    assert_eq!(after(&mut s, &["shift+page-up"; 2]), [(0, 3), (0, 0)]);
    assert_eq!((s.target, s.selection.anchor), (Part::Cell(Home::Body, 1, up), Position::new(1, 3)));
    s.key("document-start").unwrap();
    assert_eq!((after(&mut s, &["shift+page-down"]), s.target), (vec![(1, 0)], Part::Body));

    let mut s = Session::new(Tens);
    for _ in 0..4 {
        s.insert_footnote();
        s.type_text(&lines(20));
        s.show(ViewKind::Document);
    }
    s.show(ViewKind::Footnotes);
    s.key("document-start").unwrap();
    let mut go = |key| (after(&mut s, &[key]), s.target.home()).1;
    let notes = [go("page-down"), go("page-down"), go("page-down"), go("page-up")];
    assert_eq!(notes, [1, 2, 3, 2].map(Home::Footnote));
}

/// A table is gone through cell by cell, as with the arrows. Selecting stays in the cell.
#[test]
fn in_a_table() {
    let mut s = with("above\rbelow");
    select(&mut s, (1, 0), (1, 0));
    s.insert_table_with(1, 2, 1);
    let cell = |c| Part::Cell(Home::Body, 1, c);
    for (c, text) in [(0, "a b"), (1, "c\rd")] {
        s.retarget(cell(c));
        s.caret(Position::new(0, 0));
        s.type_text(text);
    }
    let body = Part::Body;
    let mut go = |keys: &[&str]| -> Vec<(Part, usize, usize)> {
        let go = |k: &&str| (after(&mut s, &[k])[0], s.target);
        keys.iter().map(go).map(|((p, offset), part)| (part, p, offset)).collect()
    };
    assert_eq!(go(&["document-start"]), [(body, 0, 0)]);
    let words =
        [(body, 0, 5), (cell(0), 0, 1), (cell(0), 0, 3), (cell(1), 0, 1), (cell(1), 1, 1), (body, 1, 5)];
    assert_eq!(go(&["word-right"; 6]), words);
    let words =
        [(body, 1, 0), (cell(1), 1, 0), (cell(1), 0, 0), (cell(0), 0, 2), (cell(0), 0, 0), (body, 0, 0)];
    assert_eq!(go(&["word-left"; 6]), words);
    let words = [(body, 0, 5), (cell(0), 0, 0), (cell(0), 0, 2), (cell(0), 0, 3), (cell(1), 0, 0)];
    assert_eq!(go(&["word-next"; 5]), words);
    let ends = [(cell(1), 0, 1), (cell(1), 1, 1), (body, 1, 5)];
    assert_eq!(go(&["paragraph-end"; 3]), ends);
    let starts = [(body, 1, 0), (cell(1), 1, 0), (cell(1), 0, 0), (cell(0), 0, 0), (body, 0, 0)];
    assert_eq!(go(&["paragraph-start"; 5]), starts);
    assert_eq!(go(&["document-end", "word-left", "word-left"])[2], (cell(1), 1, 0));
    // With Shift to the cell's ends, and then it is chosen with the next one.
    assert_eq!(go(&["shift+document-start"]), [(cell(1), 0, 0)]);
    assert_eq!(go(&["shift+document-end"]), [(cell(1), 1, 1)]);
    go(&["shift+document-start", "shift+word-left"]);
    assert_eq!(s.chosen_cells(), 2);
    // From several chosen cells they go to the first one's start or the last one's end.
    after(&mut s, &["word-right"]);
    assert_eq!((s.target, s.chosen_cells()), (cell(1), 1));
    // Selecting in the text takes the table along.
    s.key("document-start").unwrap();
    assert_eq!(after(&mut s, &["shift+word-right"; 2]), [(0, 5), (1, 5)]);
    assert_eq!(s.target, body);
}

/// In the views of headers, footers and notes they go on from one into the next.
#[test]
fn over_notes() {
    let mut s = Session::new(Tens);
    for text in ["one two", "three\rfour"] {
        s.insert_footnote();
        s.type_text(text);
        s.show(ViewKind::Document);
    }
    s.show(ViewKind::Footnotes);
    let n = special::FOOTNOTE_NUMBER.len_utf8();
    let mut go = |key: &str| {
        let (_, offset) = after(&mut s, &[key])[0];
        let Part::Footnote(note) = s.target else { panic!("{:?}", s.target) };
        (note, s.selection.active.paragraph, offset)
    };
    assert_eq!(go("document-end"), (1, 1, 4));
    assert_eq!(go("document-start"), (0, 0, 0));
    assert_eq!([go("word-right"), go("word-right")], [(0, 0, n + 3), (0, 0, n + 7)]);
    assert_eq!([go("word-right"), go("word-right")], [(1, 0, n + 5), (1, 1, 4)]);
    assert_eq!(
        [go("paragraph-start"), go("paragraph-start"), go("paragraph-start")],
        [(1, 1, 0), (1, 0, 0), (0, 0, 0)]
    );
    assert_eq!([go("paragraph-end"), go("word-next")], [(0, 0, n + 7), (1, 0, 0)]);
    assert_eq!(go("shift+document-start"), (0, 0, 0));
    assert_eq!(s.pieces().map(|p| p.len()), Some(2));
}

#[test]
fn deleting_words() {
    let mut s = with("One two three\rfour");
    s.set_habits(Habits::Today);
    select(&mut s, (0, 9), (0, 9));
    after(&mut s, &["delete-word-left"]);
    assert_eq!((s.story.text(), s.undo_item()), ("One two hree\rfour".to_owned(), "Undo Typing".to_owned()));
    after(&mut s, &["delete-word-left"; 2]);
    assert_eq!(s.story.text(), "hree\rfour");
    after(&mut s, &["delete-word-left"]);
    after(&mut s, &["delete-word-right"]);
    assert_eq!(s.story.text(), "\rfour");
    // Over the end of a paragraph too.
    after(&mut s, &["delete-word-right"]);
    assert_eq!(s.story.text(), "");
    // Each is a step, and the insertion point is where it was before.
    assert_eq!(s.steps(), [6, 0]);
    for text in ["\rfour", "hree\rfour", "One hree\rfour", "One two hree\rfour", "One two three\rfour"] {
        s.undo();
        assert!(s.selection.is_empty());
        assert_eq!(s.story.text(), text);
    }
    assert_eq!(s.selection.active, Position::new(0, 9));
    after(&mut s, &["delete-word-next"]);
    assert_eq!(s.story.text(), "One two t\rfour");
    select(&mut s, (0, 4), (0, 4));
    after(&mut s, &["delete-word-next"]);
    assert_eq!(s.story.text(), "One t\rfour");
    after(&mut s, &["delete-line-start"]);
    assert_eq!(s.story.text(), "t\rfour");
    // What is selected goes instead.
    select(&mut s, (0, 0), (1, 2));
    after(&mut s, &["delete-word-left"]);
    assert_eq!(s.story.text(), "ur");
}

/// Not a table, nor out of a cell; and a header's, footer's or note's place only after a question.
#[test]
fn what_deleting_words_leaves() {
    let mut s = with("above\rbelow");
    select(&mut s, (1, 0), (1, 0));
    s.insert_table_with(1, 2, 1);
    let before = s.document().unchosen();
    let ends = [(Part::Body, (1, 0)), (Part::Cell(Home::Body, 1, 1), (0, 0))];
    for (part, at) in ends {
        s.retarget(part);
        select(&mut s, at, at);
        after(&mut s, &["delete-word-left", "delete-line-start"]);
        assert!(s.document().unchosen() == before);
    }
    s.retarget(Part::Body);
    select(&mut s, (0, 5), (0, 5));
    after(&mut s, &["delete-word-right", "delete-word-next"]);
    assert!(s.document().unchosen() == before);
    s.insert_footnote();
    s.show(ViewKind::Document);
    s.key("delete-word-left").unwrap();
    assert!(s.alert.is_some() && s.rest.footnotes.len() == 1);
    s.key("alt+period").unwrap();
    assert_eq!(s.story.paragraphs[0].text().len(), 5 + special::FOOTNOTE.len_utf8());
    s.key("delete-word-left").unwrap();
    s.key("Return").unwrap();
    assert_eq!((s.story.paragraphs[0].text(), s.rest.footnotes.len()), ("", 0));
}

/// Superscript and Subscript go from the line, and off again, by the menu and by their keys alike.
#[test]
fn raised_and_lowered() {
    let heights = |s: &S| {
        let paragraph = &s.story.paragraphs[0];
        [0, 1, 2].map(|k| paragraph.format_after(k).vertical.shift())
    };
    let mut s = with("abc");
    s.set_habits(Habits::Today);
    let by = {
        s.key("alt+a").unwrap();
        s.style(StyleCommand::Superscript);
        heights(&s)[0]
    };
    assert!(by > 1);
    s.style(StyleCommand::Superscript);
    assert_eq!(heights(&s), [0; 3]);
    for (up, down) in [("alt+h", "alt+l"), ("menu", "menu")] {
        let press = |s: &mut S, key: &str, command| match key {
            "menu" => s.style(command),
            key => s.key(key).unwrap(),
        };
        select(&mut s, (0, 1), (0, 2));
        for (raise, height) in [(false, -by), (true, by), (false, -by), (false, 0), (true, by)] {
            let (key, command) =
                if raise { (up, StyleCommand::Superscript) } else { (down, StyleCommand::Subscript) };
            press(&mut s, key, command);
            assert_eq!(heights(&s), [0, height, 0], "{key} {command:?}");
        }
        // The first character says which way it goes, and all of the selection goes there.
        select(&mut s, (0, 1), (0, 3));
        press(&mut s, up, StyleCommand::Superscript);
        assert_eq!(heights(&s), [0; 3]);
        select(&mut s, (0, 2), (0, 3));
        press(&mut s, down, StyleCommand::Subscript);
        select(&mut s, (0, 0), (0, 3));
        press(&mut s, up, StyleCommand::Superscript);
        assert_eq!(heights(&s), [by; 3]);
        s.style(StyleCommand::NoScript);
        assert_eq!(heights(&s), [0; 3]);
        // What is typed next.
        select(&mut s, (0, 3), (0, 3));
        for wanted in [by, 0] {
            press(&mut s, up, StyleCommand::Superscript);
            assert_eq!(s.typing_format().vertical.shift(), wanted);
        }
    }
    // A height that is none of the menu's own, as a file can have it.
    s.key("alt+a").unwrap();
    s.style(StyleCommand::Shift(1));
    s.key("alt+l").unwrap();
    assert_eq!(heights(&s), [-by; 3]);
    s.style(StyleCommand::NoScript);
    // A style's dialog.
    s.new_paragraph_style();
    let defined = |s: &S| s.style_dialog.as_ref().unwrap().chars.vertical.shift();
    for (key, height) in [("alt+h", by), ("alt+l", -by), ("alt+l", 0)] {
        s.key(key).unwrap();
        assert_eq!(defined(&s), height, "{key}");
    }
    // WriteNow's habits: a point at a time, and from where the text is.
    s.key("Escape").unwrap();
    s.set_habits(Habits::WriteNow);
    s.key("alt+a").unwrap();
    for (key, height) in [("alt+l", -1), ("alt+l", -2), ("alt+h", -1)] {
        s.key(key).unwrap();
        assert_eq!(heights(&s), [height; 3], "{key}");
    }
    for height in [by - 1, 2 * by - 1] {
        s.style(StyleCommand::Superscript);
        assert_eq!(heights(&s), [height; 3]);
    }
    s.new_paragraph_style();
    let was = defined(&s);
    s.key("alt+h").unwrap();
    assert_eq!(defined(&s), was + 1);
}

/// Where a line ends without a space the next one starts at the same place. End and a click behind the line go to its
/// end, and not before its last character as in WriteNow.
#[test]
fn the_end_of_a_line_without_a_space() {
    let shown = |s: &S| s.view().caret.map(|c| (c.x, c.y)).unwrap();
    let mut s = with(&"a".repeat(100));
    s.set_habits(Habits::Today);
    let start = shown(&s);
    let (end, height) = ((start.0 + 460.0, start.1), s.view().caret.unwrap().height);
    assert_eq!(after(&mut s, &["alt+Right", "alt+Right"]), [(0, 46); 2]);
    assert_eq!(shown(&s), end);
    assert_eq!(after(&mut s, &["alt+Left", "alt+Right", "Left"]), [(0, 0), (0, 46), (0, 45)]);
    // Up and down from there, and on along the text.
    let moved = after(&mut s, &["alt+Right", "Down", "Up", "alt+Right", "Right", "Left"]);
    assert_eq!(moved, [(0, 46), (0, 91), (0, 45), (0, 46), (0, 47), (0, 46)]);
    assert_eq!(shown(&s), (start.0, start.1 + height));
    // To select, back and on again.
    select(&mut s, (0, 3), (0, 3));
    assert_eq!(after(&mut s, &["shift+alt+Right", "shift+alt+Right"]), [(0, 46); 2]);
    assert_eq!(s.selection.anchor, Position::new(0, 3));
    assert_eq!(
        after(&mut s, &["shift+alt+Left", "shift+alt+Right", "alt+Right"]),
        [(0, 0), (0, 46), (0, 46)]
    );
    assert!(s.selection.is_empty() && shown(&s) == end);
    // What is selected from there has the line's last character too.
    for (keys, wanted) in [
        (["alt+Right", "shift+alt+Left"], 0),
        (["alt+Right", "shift+Up"], 0),
        (["alt+Right", "shift+Down"], 91),
    ] {
        s.caret(Position::new(0, 3));
        after(&mut s, &keys);
        assert_eq!(
            (s.selection.anchor, s.selection.active),
            (Position::new(0, 46), Position::new(0, wanted))
        );
    }
    s.caret(Position::new(0, 3));
    assert_eq!(after(&mut s, &["alt+Right", "shift+alt+Right"]), [(0, 46); 2]);
    assert!(s.selection.is_empty() && shown(&s) == end);
    // A click behind the line, one at the start of the next, and what is let go there.
    for (x, y, wanted) in
        [(end.0 + 20.0, end.1, end), (start.0, start.1 + height, (start.0, start.1 + height))]
    {
        let there = s.insertion_at(x, y + 3.0).unwrap();
        s.click_view(x, y + 3.0, 1);
        assert_eq!((s.selection.active, shown(&s)), (Position::new(0, 46), wanted));
        assert_eq!((there.x, there.y), wanted);
    }
    // In a line that ends with a space End goes before that, and typing goes on where it was.
    let mut s = with(&"bravo ".repeat(20));
    s.set_habits(Habits::Today);
    assert_eq!(after(&mut s, &["alt+Right"]), [(0, 41)]);
    let mut s = with(&"a".repeat(100));
    s.set_habits(Habits::Today);
    s.key("alt+Right").unwrap();
    s.type_text("X");
    assert_eq!(s.story.text().find('X'), Some(46));
    let mut s = with(&"a".repeat(100));
    s.set_habits(Habits::WriteNow);
    assert_eq!(after(&mut s, &["alt+Right"]), [(0, 45)]);
    s.click_view(end.0 + 20.0, end.1 + 3.0, 1);
    assert_eq!(s.selection.active, Position::new(0, 45));
}

type Command = fn(&mut S);

/// What a command does to whole paragraphs selects them in WriteNow's habits, so that the next letter takes their
/// place. In today's habits typing goes on where it was.
#[test]
fn a_style_leaves_the_insertion_point_where_it_is() {
    let commands: [(&str, Command); 8] = [
        ("style", |s| s.apply_paragraph_style(style::HEADER)),
        ("new style", |s| {
            s.new_paragraph_style();
            s.key("Return").unwrap();
        }),
        ("remove", S::remove_paragraph_changes),
        ("align", |s| s.key("alt+shift+c").unwrap()),
        ("paste ruler", |s| {
            s.copy_ruler();
            s.paste_ruler();
        }),
        ("keep", |s| s.keep_on_page(true)),
        ("cross", |s| s.keep_on_page(false)),
        ("ruler", |s| {
            s.change_ruler(crate::ruler::Change::Align(Alignment::Right), crate::ruler::DragKey::None)
        }),
    ];
    for (name, command) in commands {
        let typed = |habits, text: &str, at: (usize, usize)| {
            let mut s = S::new(Tens);
            s.set_habits(habits);
            s.type_text(text);
            select(&mut s, at, at);
            command(&mut s);
            s.type_text("X");
            s.story.text()
        };
        assert_eq!(typed(Habits::Today, "a\rtitle\rb", (1, 3)), "a\rtitXle\rb", "{name}");
        assert_eq!(typed(Habits::Today, "a\r\rb", (1, 0)), "a\rX\rb", "{name}, an empty line");
        if name != "ruler" {
            assert_eq!(typed(Habits::WriteNow, "a\rtitle\rb", (1, 3)), "a\rXb", "{name}");
        }
        // What is selected stays so, and it is all in the step that Undo takes back.
        let mut s = S::new(Tens);
        s.set_habits(Habits::Today);
        s.type_text("one\rtwo");
        select(&mut s, (0, 1), (1, 2));
        let (selected, before) = (s.selection, s.story.clone());
        command(&mut s);
        assert_eq!(s.selection, selected, "{name}");
        if s.story != before {
            s.undo();
            assert!(s.story == before && s.selection == selected, "{name}");
        }
    }
}

/// Typing after a paragraph took a style, or lost what was changed by hand, looks like the paragraph; after another
/// alignment it keeps the look that was chosen for it.
#[test]
fn what_is_typed_after_a_style() {
    for text in ["", "title"] {
        let start = |s: &mut S| {
            s.set_habits(Habits::Today);
            s.type_text(text);
            s.style(StyleCommand::Bold);
        };
        let typed = |s: &mut S| {
            s.type_text("X");
            s.story.paragraphs[0].format_at(text.len() + 1).bold
        };
        let mut s = S::new(Tens);
        start(&mut s);
        s.key("alt+shift+c").unwrap();
        assert!(typed(&mut s), "{text:?}");
        let removes: [Command; 2] = [S::remove_paragraph_changes, |s| s.apply_paragraph_style(style::HEADER)];
        for remove in removes {
            let mut s = S::new(Tens);
            start(&mut s);
            remove(&mut s);
            assert!(!typed(&mut s), "{text:?}");
        }
    }
}
