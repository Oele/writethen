//! Tables in today's habits: columns made wider and narrower, and what a new table begins with.

use super::notes_tests::Tens;
use super::*;

type S = Session<Tens>;

/// A document with a table of this size, the insertion point in its first cell.
fn with_table(columns: usize, rows: usize) -> S {
    let mut s = Session::new(Tens);
    s.set_habits(Habits::Today);
    s.type_text("Alpha");
    s.insert_table_with(1, columns, rows);
    s
}

fn table(s: &S) -> crate::document::Table {
    s.document().body.paragraphs.iter().find_map(|p| p.table_before.as_deref().cloned()).expect("a table")
}

/// The left edges of the first row's cells, and the last one's right.
fn edges(s: &S) -> Vec<i16> {
    let t = table(s);
    let first = t.cells.iter().filter(|c| c.rect.top == 0);
    first.map(|c| c.rect.left).chain([t.rect.right]).collect()
}

/// Drags the line at the right of a column by so much, and says where it can be taken.
fn drag(s: &mut S, column: usize, by: f64) -> crate::view::Rect {
    let line = s.view().columns[column];
    let (x, y) = (line.x + 2.0, line.y + 5.0);
    s.click_view(x, y, 1);
    s.extend_view(x + by / 2.0, y);
    s.extend_view(x + by, y + 3.0);
    line
}

#[test]
fn a_new_table_begins_in_its_first_cell() {
    let mut s = with_table(3, 2);
    assert_eq!((s.chosen_cells(), s.target), (1, Part::Cell(Home::Body, 1, 0)));
    s.type_text("one");
    assert_eq!(table(&s).cells[0].story.text(), "one");
}

#[test]
fn a_line_between_two_columns_is_dragged() {
    let mut s = with_table(3, 2);
    assert_eq!(edges(&s), [0, 155, 310, 466]);
    let lines = s.view().columns;
    assert_eq!(lines.len(), 3);
    assert!(lines.iter().all(|line| line.width == 5.0 && line.height == f64::from(table(&s).rect.bottom)));
    let taken = drag(&mut s, 0, 40.0);
    // While it moves only the line shows where it is.
    let rule = s.view().rules.last().copied().unwrap();
    assert_eq!((rule.x, rule.y, rule.width), (taken.x + 42.0, taken.y, 1.0));
    assert_eq!(edges(&s), [0, 155, 310, 466]);
    s.release();
    assert_eq!(edges(&s), [0, 195, 310, 466]);
    assert_eq!(s.undo_item(), "Undo Set Column Width");
    s.undo();
    assert_eq!(edges(&s), [0, 155, 310, 466]);
    // As far as a letter needs, and no wider than the margins allow.
    drag(&mut s, 1, 1000.0);
    s.release();
    assert_eq!(edges(&s), [0, 155, 441, 466]);
    drag(&mut s, 0, -1000.0);
    s.release();
    assert_eq!(edges(&s), [0, 24, 441, 466]);
    drag(&mut s, 2, 1000.0);
    s.release();
    assert_eq!(edges(&s), [0, 24, 441, 468]);
    drag(&mut s, 2, -1000.0);
    s.release();
    assert_eq!(edges(&s), [0, 24, 441, 466]);
}

/// Room above the paragraph below a table is not the table's.
#[test]
fn the_lines_are_where_the_table_is() {
    let mut doc = with_table(3, 2).document();
    let lines = |doc: &Document| {
        let mut s = Session::open(doc.clone(), Tens);
        s.set_habits(Habits::Today);
        s.view().columns
    };
    let before = lines(&doc);
    doc.body.paragraphs[1].format.room.above = crate::units::Twips::points(40);
    assert_eq!((lines(&doc).len(), lines(&doc)), (3, before));
}

/// In the middle, a table gets wider on both sides, and its line stays under the hand.
#[test]
fn the_end_of_a_table_in_the_middle() {
    let mut s = with_table(2, 1);
    drag(&mut s, 1, -100.0);
    s.release();
    s.show(ViewKind::Document);
    let p = s.document().body.paragraphs.iter().position(|p| p.table_before.is_some()).unwrap();
    s.key("document-start").unwrap();
    s.select(Selection { anchor: Position::new(0, 0), active: Position::new(p, 0), goal_x: None });
    s.change_ruler(crate::ruler::Change::Align(Alignment::Center), crate::ruler::DragKey::None);
    assert_eq!(table(&s).ruler.alignment, Alignment::Center);
    let before = s.view().columns;
    let width = table(&s).rect.right;
    drag(&mut s, 1, 20.0);
    s.release();
    let after = s.view().columns;
    assert_eq!((table(&s).rect.right, after[1].x), (width + 40, before[1].x + 20.0));
}

/// The rows are as high as the text needs then, and a click on the line is one in the text.
#[test]
fn rows_go_by_the_new_width() {
    let mut s = with_table(2, 1);
    s.type_text("one two three four five");
    let height = |s: &S| table(s).rect.bottom;
    let before = height(&s);
    drag(&mut s, 0, -150.0);
    s.release();
    let narrow = height(&s);
    assert!(narrow > before, "{before} {narrow}");
    drag(&mut s, 0, 150.0);
    s.release();
    assert_eq!(height(&s), before);
    s.key("alt+a").unwrap();
    let steps = s.steps();
    let line = s.view().columns[0];
    s.click_view(line.x + 1.0, line.y + 8.0, 1);
    s.release();
    assert_eq!((s.steps(), s.selection.is_empty()), (steps, true));
}

/// From the text outside, and in a header; a line that a joined cell covers is there above and below it.
#[test]
fn lines_of_another_table() {
    let mut s = with_table(2, 3);
    s.key("Tab").unwrap();
    s.key("Tab").unwrap();
    s.key("shift+Tab").unwrap();
    s.key("document-start").unwrap();
    assert!(!s.palette_shown());
    drag(&mut s, 0, 20.0);
    s.release();
    assert_eq!(edges(&s), [0, 253, 467]);
    assert!(s.palette_shown());

    s.show(ViewKind::Document);
    s.key("document-start").unwrap();
    s.insert_header_footer(false);
    s.insert_table_with(1, 2, 1);
    drag(&mut s, 0, 20.0);
    s.release();
    let header = s.document().headers[1].clone();
    let t = header.paragraphs.iter().find_map(|p| p.table_before.as_deref()).expect("its table");
    assert_eq!(t.cells[0].rect.right - 1, 253);
}

#[test]
fn new_columns_get_their_room_from_the_others() {
    let mut s = with_table(3, 2);
    s.type_text("one");
    s.table_tool(1).unwrap();
    assert_eq!((s.alert.as_deref(), table(&s).cells.len()), (None, 8));
    let e = edges(&s);
    assert_eq!((e.len(), e[4]), (5, 468), "{e:?}");
    assert!(e.windows(2).all(|w| (w[1] - w[0] - 117).abs() < 2), "{e:?}");
    // Until a cell has no room for a letter.
    while s.alert.is_none() {
        assert!(table(&s).cells.len() < 100);
        s.table_tool(1).unwrap();
    }
    assert_eq!(s.alert.as_deref(), Some(TABLE_TOO_WIDE));
    assert!(table(&s).cells.iter().all(|c| c.rect.right - c.rect.left > 24));
}

/// WriteNow's habits have none of this.
#[test]
fn as_writenow_has_it() {
    let mut s = with_table(3, 2);
    s.set_habits(Habits::WriteNow);
    assert!(s.view().columns.is_empty());
    s.table_tool(1).unwrap();
    s.table_tool(1).unwrap();
    s.table_tool(1).unwrap();
    assert_eq!(s.alert.as_deref(), Some(TABLE_TOO_WIDE));
}

/// What the Borders dialog of Modern begins with.
#[test]
fn the_lines_that_cells_have() {
    use crate::table::line;
    let mut s = with_table(2, 2);
    let one = Some(line::SINGLE);
    assert_eq!(s.borders(), [one, one, one, one, None, None]);
    s.set_borders([
        Some(line::DOUBLE),
        Some(line::DOTTED),
        Some(line::HAIRLINE),
        Some(line::NONE),
        None,
        None,
    ]);
    let now = [Some(line::DOUBLE), Some(line::DOTTED), Some(line::HAIRLINE), Some(line::NONE), None, None];
    assert_eq!(s.borders(), now);
    // With all four chosen the edges differ, and each line inside is one.
    s.choose_from(0, 3);
    let [top, right, bottom, left, level, upright] = s.borders();
    assert_eq!((top, right, bottom, left), (None, one, one, None));
    assert_eq!((level, upright), (None, None));
    for style in line::STYLES {
        s.set_borders([Some(style); 6]);
        assert_eq!(s.borders(), [Some(style); 6], "{style}");
    }
    s.key("document-start").unwrap();
    assert_eq!(s.borders(), [None; 6]);
}

/// A key can bring the notes while the button is down on a line of the main text: the line stays where it is, and
/// what is typed goes in the note.
#[test]
fn a_line_that_is_out_of_view_is_let_go() {
    let mut s = with_table(3, 2);
    let line = s.view().columns[0];
    s.click_view(line.x + 2.0, line.y + 5.0, 1);
    s.insert_footnote();
    s.extend_view(line.x + 42.0, line.y + 5.0);
    s.release();
    s.type_text("note");
    assert_eq!((s.target, edges(&s)), (Part::Footnote(0), vec![0, 155, 310, 466]));
    assert!(s.document().footnotes[0].text().ends_with("note"));
}

/// Nor one in a header that Revert takes away while the button is down.
#[test]
fn a_line_goes_with_its_header() {
    let mut s = Session::new(Tens);
    s.set_habits(Habits::Today);
    s.type_text("Alpha");
    let saved = s.document();
    s.insert_header_footer(false);
    s.insert_table_with(1, 3, 2);
    let line = s.view().columns[0];
    s.click_view(line.x + 2.0, line.y + 5.0, 1);
    s.extend_view(line.x + 42.0, line.y + 5.0);
    s.revert(saved.clone(), Selection::caret(Position::new(0, 0)));
    s.view();
    s.release();
    assert_eq!(s.document(), saved);
}

/// A joined cell that reaches further than the chosen ones is not among them: they cannot be joined over it, and
/// copied without it they close up (T22 overjoin, overwide).
#[test]
fn cells_chosen_over_a_joined_one() {
    let mut s = with_table(2, 3);
    let texts = |t: &crate::document::Table| -> Vec<String> {
        t.cells.iter().map(|c| c.story.paragraphs[0].text().to_owned()).collect()
    };
    for text in ["A1", "B1", "A2", "B2", "A3"] {
        s.type_text(text);
        s.key("Tab").unwrap();
    }
    s.type_text("B3");
    assert!(!s.can_join(), "one cell");
    let choose = |s: &mut S, from: &str, to: &str| {
        let view = s.view();
        let at = |text: &str| {
            let line = view.lines.iter().find(|l| l.pieces.first().is_some_and(|p| p.text == text));
            line.map(|l| (l.pieces[0].x + 2.0, l.top + 5.0)).expect("the cell")
        };
        let [from, to] = [from, to].map(at);
        s.click_view(from.0, from.1, 1);
        s.extend_view(to.0, to.1);
        s.release();
    };
    choose(&mut s, "A2", "B2");
    assert!(s.can_join(), "a row");
    s.table_tool(7).unwrap();
    let joined = table(&s);
    assert_eq!(texts(&joined), ["A1", "B1", "A2", "A3", "B3"]);

    choose(&mut s, "A1", "A3");
    assert_eq!((s.chosen_cells(), s.can_join()), (2, false));
    s.table_tool(7).unwrap();
    assert_eq!(texts(&table(&s)), texts(&joined));
    let copied = crate::table::chosen_cells(&table(&s), ParaFormat::default()).unwrap();
    assert_eq!(texts(&copied), ["A1", "A3"]);
    let [first, last] = [copied.cells[0].rect, copied.cells[1].rect];
    assert_eq!((first.top, first.bottom - 1, last.bottom), (0, last.top, copied.rect.bottom));
}

/// Text in a cell stands where the insertion point has it, whatever shows in it: an updating date is as wide as what it
/// shows, and the row is as high as that makes it (T24). Icons push what stands behind them on, and are not seen outside
/// the cell (T23 shown).
#[test]
fn what_shows_in_a_cell() {
    let line = |s: &S, start: &str| {
        let view = s.view();
        let line = view.lines.iter().find(|l| l.pieces.first().is_some_and(|p| p.text.starts_with(start)));
        (line.expect("the cell's line").clone(), view.caret.expect("the insertion point"))
    };
    let mut s = with_table(2, 1);
    s.set_clock(Clock::default());
    s.type_text("words in a cell ");
    assert_eq!(table(&s).height(), 22.0);
    s.type_text(&special::DATE.to_string());
    s.type_text("b");
    let (there, caret) = line(&s, "Sat");
    assert_eq!(there.pieces[0].text, "Sat, Jan 1, 2000b");
    assert_eq!((caret.x, table(&s).height()), (there.pieces[0].x + 170.0, 38.0));
    // A longer date on another day has room too.
    s.click_view(there.pieces[0].x + 165.0, there.top + 5.0, 1);
    s.type_text("fives");
    assert_eq!(table(&s).height(), 38.0);
    assert!(s.set_clock(Clock { year: 2000, month: 1, day: 10, hour: 9, minute: 0 }));
    assert_eq!(table(&s).height(), 54.0);
    s.set_clock(Clock { year: 2000, month: 1, day: 1, hour: 9, minute: 0 });

    s.toggle_markers();
    let view = s.view();
    let there = view.lines.iter().find(|l| !l.icons.is_empty()).expect("the date's line");
    let (date, text) = (there.icons[0].rect.x, &there.pieces[0]);
    assert_eq!((text.text.as_str(), text.x, view.caret.unwrap().x), ("bfives", date + 10.0, text.x + 60.0));

    // Three icons in a line that has room for a letter more.
    let mut s = with_table(2, 1);
    s.type_text("wo\u{ad}rds\u{ad} in a ce\u{ad}ll full");
    s.show_invisibles = true;
    let (hidden, _) = line(&s, "wo");
    s.toggle_markers();
    let (shown, _) = line(&s, "wo");
    let text = |line: &crate::view::ViewLine| line.pieces.iter().map(|p| p.text.as_str()).collect::<String>();
    assert_eq!((text(&hidden), text(&shown)), ("words in a cell full".into(), "words in a cell ful".into()));
    assert_eq!((shown.icons.len(), table(&s).height()), (3, 22.0));
    // The signs of four spaces and the paragraph's end, which goes over the edge too.
    assert_eq!((hidden.invisibles.len(), shown.invisibles.len()), (5, 4));
}
