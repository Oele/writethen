//! How the window follows the text in today's habits (docs/deviations.md): it stands still for as long as it can.

use super::notes_tests::Tens;
use super::*;

type S = Session<Tens>;

/// A document in a window so high, of which so much is above the first page at the start.
fn today(text: &str, height: f64, above: f64) -> S {
    let mut s = Session::new(Tens);
    s.set_habits(Habits::Today);
    (s.window_height, s.above) = (height, above);
    s.scroll = 0.0;
    s.type_text(text);
    s
}

fn lines(count: usize) -> String {
    (0..count).map(|n| format!("{n:03}")).collect::<Vec<_>>().join("\r")
}

fn go_to(s: &mut S, paragraph: usize, offset: usize) {
    s.select(Selection::caret(Position::new(paragraph, offset)));
    s.typing = None;
    s.end_typing();
}

/// A key, or a letter typed.
fn press(s: &mut S, key: &str) {
    if key.len() == 1 { s.type_text(key) } else { s.key(key).unwrap() }
}

/// The top and bottom of the line with the insertion point, or with the selection's end that moves.
fn line(s: &S) -> (f64, f64) {
    let at = s.caret_at(s.target, s.selection.active).unwrap();
    (at.y, at.y + at.height)
}

/// Where the window begins and ends on the pages.
fn window(s: &S) -> (f64, f64) {
    (s.scroll, s.scroll + s.window_height - if s.scroll > 0.0 { 0.0 } else { s.above })
}

fn shows(s: &S, (top, bottom): (f64, f64)) -> bool {
    let window = window(s);
    window.0 <= top && bottom <= window.1
}

/// The key does what it does without moving the window more than shows its line.
fn calm(s: &mut S, key: &str) {
    let before = s.scroll;
    let was = window(s);
    press(s, key);
    let (top, bottom) = line(s);
    let at = format!(
        "{key} at {:?}: from {before} to {}, the line {top} to {bottom}",
        s.selection.active, s.scroll
    );
    assert!(shows(s, (top, bottom)), "{at}");
    if top >= was.0 && bottom <= was.1 {
        assert_eq!(s.scroll, before, "{at}");
    } else if bottom > was.1 {
        assert!(s.scroll <= (bottom + 8.0 - s.window_height).max(1.0), "{at}");
    } else {
        assert!(s.scroll >= top - 8.0, "{at}");
    }
}

#[test]
fn typing_at_the_bottom() {
    for above in [0.0, 20.0] {
        let mut s = today("", 300.0, above);
        let mut moves = Vec::new();
        for _ in 0..30 {
            let before = s.scroll;
            calm(&mut s, "Return");
            calm(&mut s, "a");
            moves.push(s.scroll - before);
        }
        // It stands still down to the last line that fits. From there each line moves the text by its own height, and
        // the insertion point stays at one height, with half a line below it.
        let still = moves.iter().take_while(|&&by| by == 0.0).count();
        assert_eq!(still, if above > 0.0 { 10 } else { 12 });
        assert!(moves[still] > 0.0 && moves[still] < 30.0, "{moves:?}");
        assert!(moves[still + 3..].iter().all(|&by| by == 16.0), "{moves:?}");
        assert_eq!(window(&s).1 - line(&s).1, 8.0);
        // Back up: nothing moves until the line is above the window.
        let scroll = s.scroll;
        for _ in 0..16 {
            calm(&mut s, "Up");
        }
        assert_eq!(s.scroll, scroll);
        for _ in 0..14 {
            calm(&mut s, "Up");
        }
        assert_eq!(line(&s).0 - s.scroll, 8.0);
        for _ in 0..30 {
            calm(&mut s, "Down");
        }
    }
}

#[test]
fn it_stands_still_within_a_line() {
    let mut s = today(&lines(100), 300.0, 20.0);
    // A line that ends just at the window's edge, and one that begins there.
    go_to(&mut s, 40, 3);
    let (top, bottom) = line(&s);
    for scroll in [top, bottom - s.window_height, top - 100.0] {
        s.scroll_to(scroll);
        for key in ["a", "b", "BackSpace", " ", "Left", "Right", "shift+Left", "c", "alt+b", "d", "alt+z"] {
            press(&mut s, key);
            assert_eq!(s.scroll, scroll, "{key}");
        }
    }
    // A line that shows in part comes in, and no more than that.
    s.scroll_to(top + 5.0);
    calm(&mut s, "a");
    assert_eq!(s.scroll, top - 8.0);
    s.scroll_to(bottom - 5.0 - s.window_height);
    calm(&mut s, "a");
    assert_eq!(s.scroll, bottom + 8.0 - s.window_height);
    // A click in it too, and one in a line that shows moves nothing.
    s.scroll_to(bottom - 5.0 - s.window_height);
    s.click_view(100.0, top + 2.0, 1);
    assert_eq!(s.scroll, bottom + 8.0 - s.window_height);
    s.click_view(100.0, top - 40.0, 1);
    assert_eq!(s.scroll, bottom + 8.0 - s.window_height);
}

/// Where only some of the grey above the first page shows, the window has as much more below.
#[test]
fn with_some_of_the_grey() {
    let mut s = today(&lines(30), 300.0, 20.0);
    s.key("document-start").unwrap();
    let (first, step) = (line(&s).0, 16.0);
    // The last line that is whole in the window with all of the grey, and with 5 points of it.
    let last = |shown: f64| ((shown - first) / step) as usize - 1;
    let (all, some) = (last(280.0), last(295.0));
    assert!(some > all);
    for (told, lines) in [(0.0, all), (-5.0, some), (-20.0, all), (-50.0, all)] {
        go_to(&mut s, 0, 0);
        s.scrolled(told);
        (0..lines).for_each(|_| s.key("Down").unwrap());
        assert_eq!(s.scroll, 0.0, "{told}");
        s.key("Down").unwrap();
        assert!(s.scroll > 0.0 && shows(&s, line(&s)), "{told}: {}", s.scroll);
        s.scroll_to(0.0);
    }
}

/// What was scrolled away from comes back where WriteNow puts it, a quarter of the window down; and so does what is
/// found.
#[test]
fn from_far_off() {
    let quarter = 70.0; // of what shows of the pages everywhere
    let mut s = today(&lines(200), 300.0, 20.0);
    go_to(&mut s, 100, 0);
    let (top, bottom) = line(&s);
    for (scroll, to) in [(0.0, bottom - quarter), (3000.0, top - quarter)] {
        for key in ["x", "BackSpace", "Right", "Left", "alt+b"] {
            s.scroll_to(scroll);
            press(&mut s, key);
            // Bold at the insertion point is a step too.
            assert_eq!(s.scroll, to, "{key} from {scroll}");
        }
    }
    let find = |s: &mut S, text: &str| {
        s.find.find_text = text.to_owned();
        s.find_next();
        let (from, to) = (s.selection.start(), s.selection.end());
        s.story.paragraphs[from.paragraph].text()[from.offset..to.offset].to_owned()
    };
    s.scroll_to(0.0);
    go_to(&mut s, 0, 0);
    assert_eq!(find(&mut s, "150"), "150");
    assert_eq!(s.scroll, line(&s).1 - quarter);
    let there = s.scroll;
    assert_eq!(find(&mut s, "155"), "155");
    assert_eq!(s.scroll, there, "that one is in sight");
    s.go_to_page(1);
    assert_eq!(s.scroll, 0.0);
    s.go_to_selection();
    assert_eq!(s.scroll, line(&s).1 - quarter);
}

#[test]
fn pasting_and_cutting() {
    let mut s = today(&lines(120), 300.0, 20.0);
    s.select(Selection { anchor: Position::new(10, 0), active: Position::new(60, 0), goal_x: None });
    s.copy();
    go_to(&mut s, 70, 0);
    s.scroll_to(line(&s).0 - 150.0);
    let before = s.scroll;
    // Fifty lines: the end of them comes in from below.
    calm(&mut s, "alt+v");
    assert_eq!(window(&s).1 - line(&s).1, 8.0);
    // Back again nothing of what shows would stay, so the window goes to where it was.
    s.undo();
    assert_eq!(s.scroll, before);
    // One line of it stays in the window.
    s.select(Selection { anchor: Position::new(1, 0), active: Position::new(2, 0), goal_x: None });
    s.copy();
    go_to(&mut s, 70, 0);
    for key in ["alt+v", "alt+v", "alt+z", "alt+z"] {
        calm(&mut s, key);
        assert_eq!(s.scroll, before, "{key}");
    }
    // A selection that ends in the window and starts above it: what is left of it begins a quarter down.
    s.select(Selection { anchor: Position::new(30, 0), active: Position::new(70, 0), goal_x: None });
    s.scroll_to(before);
    s.key("alt+b").unwrap();
    assert_eq!(s.scroll, before, "bold, it stays");
    s.cut();
    assert_eq!(line(&s).0 - s.scroll, 70.0);
}

#[test]
fn undoing() {
    let mut s = today(&lines(200), 300.0, 20.0);
    go_to(&mut s, 50, 0);
    s.scroll_to(line(&s).0 - 120.0);
    let there = s.scroll;
    press(&mut s, "x");
    // In sight nothing moves, wherever that is in the window.
    for by in [100.0, -100.0] {
        s.scroll_to(there + by);
        calm(&mut s, "alt+z");
        assert_eq!(s.scroll, there + by);
        s.redo();
        assert_eq!(s.scroll, there + by);
    }
    // From elsewhere the window goes back to where it was.
    s.scroll_to(there);
    s.undo();
    s.redo();
    s.scroll_to(2500.0);
    s.undo();
    assert_eq!(s.scroll, there);
    s.scroll_to(0.0);
    s.redo();
    assert_eq!(s.scroll, 2500.0f64.min(s.scroll), "{}", s.scroll);
    assert!(shows(&s, line(&s)));
}

/// The first line of the next page, or of the next column, comes in by as little as shows it.
#[test]
fn over_a_pages_end() {
    for (columns, height) in [(1, 300.0), (1, 60.0), (2, 300.0), (1, 700.0)] {
        let mut s = today(&lines(180), height, 20.0);
        let mut setup = s.page_setup();
        setup.paper.columns = columns;
        assert!(s.set_page_setup(setup));
        s.alert = None;
        go_to(&mut s, 0, 0);
        s.scroll_to(0.0);
        s.key("Right").unwrap();
        let mut furthest: f64 = 0.0;
        for _ in 0..140 {
            let (before, scroll) = (line(&s).0, s.scroll);
            calm(&mut s, "Down");
            furthest = furthest.max(if line(&s).0 > before { s.scroll - scroll } else { 0.0 });
        }
        assert!(furthest > 100.0, "over the edge of two pages: {furthest}");
        for _ in 0..140 {
            calm(&mut s, "Up");
        }
    }
}

/// With the bands and the notes in windows of their own, and in a table.
#[test]
fn in_other_views_and_cells() {
    for above in [0.0, 20.0] {
        let mut s = today("Alpha", 200.0, above);
        s.insert_footnote();
        for _ in 0..40 {
            calm(&mut s, "Return");
        }
        assert_eq!(window(&s).1 - line(&s).1, 8.0);
        for _ in 0..40 {
            calm(&mut s, "Up");
        }
        s.show(ViewKind::Document);
        s.insert_table_with(1, 2, 1);
        for _ in 0..40 {
            calm(&mut s, "Return");
        }
        assert!(matches!(s.target, Part::Cell(..)) && s.scroll > 300.0);
        calm(&mut s, "Tab");
        calm(&mut s, "shift+Tab");
        let end = s.story.end();
        go_to(&mut s, end.paragraph, end.offset);
        for _ in 0..40 {
            calm(&mut s, "BackSpace");
        }
    }
}

/// A line that is higher than the window shows where its letters stand, and typing in it moves nothing.
#[test]
fn a_line_higher_than_the_window() {
    let mut s = today(&lines(30), 200.0, 20.0);
    go_to(&mut s, 5, 3);
    s.insert_graphic(Graphic::from_rgba(1, 1, &[0; 4], (100, 500)).unwrap());
    let mut there = None;
    for key in ["a", "b", "Left", "Right", "BackSpace", "c"] {
        press(&mut s, key);
        let (_, bottom) = line(&s);
        let window = window(&s);
        assert!(window.0 < bottom - 12.0 && bottom <= window.1, "{key}: {bottom} in {window:?}");
        assert_eq!(*there.get_or_insert(s.scroll), s.scroll, "{key}");
    }
    // A window that has room for part of a usual line only.
    for (height, paragraph) in [(0.0, 26), (5.0, 22), (20.0, 18), (24.0, 14), (30.0, 10)] {
        s.window_height = height;
        go_to(&mut s, paragraph, 3);
        press(&mut s, "a");
        let scroll = s.scroll;
        for key in ["b", "Left", "Right", "c"] {
            press(&mut s, key);
            assert_eq!(s.scroll, scroll, "{key} in a window of {height}");
        }
        for _ in 0..5 {
            s.key("Return").unwrap();
            s.key("Up").unwrap();
        }
    }
}

/// Classic is WriteNow: from a third of the window down the text goes up (K5 typing).
#[test]
fn in_writenows_habits() {
    let mut s = Session::new(Tens);
    s.window_height = 300.0;
    s.scroll = 0.0;
    for _ in 0..30 {
        s.key("Return").unwrap();
    }
    assert_eq!(line(&s).0 - s.scroll, 100.0);
}

/// Where a chosen picture is on the page above those that the window shows, its frame is not there, and the line below
/// it shows nothing of it.
#[test]
fn a_chosen_picture_out_of_view() {
    for habits in [Habits::WriteNow, Habits::Today] {
        let mut s = Session::new(Tens);
        s.set_habits(habits);
        let wide = s.layout().width as u16;
        s.insert_graphic(Graphic::from_rgba(1, 1, &[0; 4], (wide, 600)).unwrap());
        for _ in 0..12 {
            s.insert_graphic(Graphic::from_rgba(1, 1, &[0; 4], (wide, 40)).unwrap());
        }
        let layout = s.layout();
        // The last picture of the first page.
        let lines = s.view().lines;
        let next = (1..lines.len()).find(|&n| s.pages().page_of_line(n) == 1).unwrap();
        let line = &lines[next - 1];
        s.click_view(line.pieces[0].x + 9.0, line.top + 20.0, 2);
        s.release();
        assert_eq!(s.selection.end().offset, layout.paragraphs[0][next].range.start);
        assert!(s.view().chosen.is_some() && s.view().highlight.is_empty());
        let there = lines[next].top;
        let part = s.view_of(&(there..there + 10.0));
        assert_eq!((part.chosen.is_none(), part.highlight), (true, vec![]), "{habits:?}");
    }
}
