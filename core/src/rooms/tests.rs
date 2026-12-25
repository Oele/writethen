use super::*;
use crate::document::{Break, Document, Position, Story, special};
use crate::format::{CharFormat, LineSpacing, ParaFormat, SomeRoom};
use crate::layout::Metrics;
use crate::navigate::Selection;
use crate::ruler::{Change, DragKey};
use crate::session::{Habits, Session};
use crate::{wn, wn_write, wn2};

struct Tens;

impl Metrics for Tens {
    fn advance(&self, _: &CharFormat, _: char) -> f64 {
        10.0
    }
}

fn room(above: i32, below: i32) -> Room {
    Room { above: Twips::points(above), below: Twips::points(below), none_between: false }
}

/// Every paragraph's text and room, those of cells and the tables' own among them.
fn rooms(doc: &Document) -> Vec<(String, Room)> {
    fn of(story: &Story, out: &mut Vec<(String, Room)>) {
        for p in &story.paragraphs {
            if let Some(table) = p.table_before.as_deref() {
                out.push(("table".to_owned(), table.ruler.room));
                table.cells.iter().for_each(|cell| of(&cell.story, out));
            }
            out.push((p.text().to_owned(), p.format.room));
        }
    }
    let mut out = Vec::new();
    let bands = doc.headers.iter().chain(&doc.footers).chain(&doc.footnotes);
    std::iter::once(&doc.body).chain(bands).for_each(|story| of(story, &mut out));
    out
}

/// A document with room everywhere: in the main text, a table and its cells, a header, a footer, a note and
/// the styles.
fn full() -> Document {
    let mut s = Session::new(Tens);
    s.type_text("One\rTwo\rThree");
    s.insert_table_with(1, 2, 2);
    s.type_text("cell");
    let mut doc = s.document();
    doc.body.insert(Position::new(0, 3), &special::FOOTNOTE.to_string(), &CharFormat::default());
    doc.footnotes = vec![Story::default()];
    doc.footnotes[0].insert(Position::new(0, 0), "note\rmore", &CharFormat::default());
    doc.headers = vec![Story::header_footer()];
    doc.footers = vec![Story::header_footer()];
    let mut n = 0;
    let mut next = |ruler: &mut ParaFormat| {
        n += 1;
        ruler.room = Room { above: Twips(n), below: Twips(200 * (n % 3)), none_between: n % 4 == 0 };
    };
    let bands = doc.headers.iter_mut().chain(&mut doc.footers).chain(&mut doc.footnotes);
    for story in std::iter::once(&mut doc.body).chain(bands) {
        story.rulers_mut().for_each(&mut next);
        for table in story.paragraphs.iter_mut().filter_map(|p| p.table_before.as_deref_mut()) {
            table.cells.iter_mut().flat_map(|c| c.story.rulers_mut()).for_each(&mut next);
        }
    }
    doc.styles.0.iter_mut().flatten().filter_map(|s| s.para.as_mut()).step_by(2).for_each(next);
    doc
}

#[test]
fn kept_in_both_formats() {
    let doc = full();
    assert!(rooms(&doc).iter().all(|(_, room)| *room != Room::default()));
    let back = wn::read(&wn_write::write(&doc, &Tens)).unwrap();
    assert_eq!(rooms(&back), rooms(&doc));
    assert_eq!(back.styles, doc.styles);
    // 2.2 has no tables and no styles.
    let mut plain = doc.clone();
    plain.body.flatten_tables(false);
    let old = wn2::read(&wn2::write(&doc).unwrap()).unwrap();
    assert_eq!(rooms(&old), rooms(&plain));
}

/// The rest of the file does not change, and without room there is nothing beside it.
#[test]
fn beside_the_text() {
    let doc = full();
    let mut plain = doc.clone();
    let none = |ruler: &mut ParaFormat| ruler.room = Room::default();
    let bands = plain.headers.iter_mut().chain(&mut plain.footers).chain(&mut plain.footnotes);
    for story in std::iter::once(&mut plain.body).chain(bands) {
        story.rulers_mut().for_each(none);
        for table in story.paragraphs.iter_mut().filter_map(|p| p.table_before.as_deref_mut()) {
            table.cells.iter_mut().flat_map(|c| c.story.rulers_mut()).for_each(none);
        }
    }
    plain.styles.0.iter_mut().flatten().filter_map(|s| s.para.as_mut()).for_each(none);
    let (with, without) = (wn_write::write(&doc, &Tens), wn_write::write(&plain, &Tens));
    let find = |data: &[u8]| data.windows(16).position(|w| w == MARK);
    let at = find(&with).unwrap() - 16;
    assert_eq!(find(&without), None);
    assert_eq!(with[0x30..at], without[0x30..at]);
    // The root says where it is itself.
    let len = u32_at(&with, at).unwrap() as usize;
    assert_eq!(with.len(), without.len() + len);
}

#[test]
fn long_records_are_parted() {
    let mut written = Written::default();
    let text: Vec<u8> = b"a\r".repeat(100);
    let own: Rooms = (0..100).map(|n| (2 * n + 1, room(n as i32 % 7, 0))).collect();
    written.text(0x30, &text, &own);
    let whole = written.records(usize::MAX);
    let parts = written.records(200);
    assert_eq!((whole.len(), parts.len()), (1, 8));
    for records in [whole, parts] {
        assert!(records.len() == 1 || records.iter().all(|r| r.len() <= 200));
        let blocks = std::iter::once((0x30, kind::TEXT, &text[..]));
        let blocks = blocks.chain(records.iter().enumerate().map(|(i, r)| (0x1000 + i, 0, &r[..])));
        let some: Rooms = own.iter().copied().filter(|r| r.1 != Room::default()).collect();
        assert_eq!(Recorded::find(blocks).text(0x30, &text), some);
    }
}

/// A damaged record, one of another version and one of another text say nothing.
#[test]
fn records_that_say_nothing() {
    let mut written = Written::default();
    written.text(0x30, b"a\rb\r", &[(1, room(8, 0))]);
    let record = written.records(usize::MAX).remove(0);
    let read = |record: &[u8], text: &[u8]| {
        Recorded::find([(0x30, kind::TEXT, text), (0x100, 0, record)].into_iter()).text(0x30, text)
    };
    assert_eq!(read(&record, b"a\rb\r"), [(1, room(8, 0))]);
    assert_eq!(read(&record, b"a\rc\r"), []);
    for at in 16..record.len() {
        let mut damaged = record.clone();
        damaged[at] ^= 1;
        assert_eq!(read(&damaged, b"a\rb\r"), [], "byte {at}");
    }
}

/// What becomes of the rooms when another program has written the text anew: `was` and `now` are paragraphs,
/// a digit after each for its room, `?` where it is not known.
fn changed(was: &str, now: &str) -> String {
    let text = |s: &str| {
        s.split(' ').map(|w| format!("{}\r", w.trim_end_matches(char::is_numeric))).collect::<String>()
    };
    let own: Vec<Room> = was.split(' ').map(|w| room(w[w.len() - 1..].parse().unwrap(), 0)).collect();
    let (was, now) = (text(was).into_bytes(), text(now).into_bytes());
    let places = paragraphs(&was).into_iter().map(|p| p.at).zip(own);
    let mut written = Written::default();
    written.text(0x30, &was, &places.filter(|p| p.1 != Room::default()).collect::<Vec<_>>());
    let record = written.records(usize::MAX).remove(0);
    let blocks = [(0x30, kind::TEXT, &was[..]), (0x1000, 0, &record[..]), (0x2000, kind::TEXT, &now[..])];
    let rooms = Recorded::find(blocks.into_iter()).text(0x2000, &now);
    let of = |piece: &Piece| match rooms.iter().find(|r| r.0 == piece.at) {
        None => "0".to_owned(),
        Some((_, UNKNOWN)) => "?".to_owned(),
        Some((_, room)) => format!("{}", room.above.as_points()),
    };
    let word = |piece: &Piece| String::from_utf8(piece.bytes.clone()).unwrap() + &of(piece);
    pieces(&now).iter().map(word).collect::<Vec<_>>().join(" ")
}

#[test]
fn after_changes_elsewhere() {
    let was = "alpha8 bravo4 charlie0 delta6 echo8";
    for (now, expected) in [
        ("alpha bravo charlie delta echo", "alpha8 bravo4 charlie0 delta6 echo8"),
        // Changed where it stands, also the first and the last one.
        ("alpha brave charlie delta echo", "alpha8 brave4 charlie0 delta6 echo8"),
        ("alfa bravo charlie delta echoes", "alfa8 bravo4 charlie0 delta6 echoes8"),
        ("alpha bravo x y echo", "alpha8 bravo4 x0 y6 echo8"),
        // Something new, something gone, moved, parted and joined.
        ("alpha bravo new charlie delta echo", "alpha8 bravo4 new? charlie0 delta6 echo8"),
        ("alpha charlie delta echo", "alpha8 charlie0 delta6 echo8"),
        ("delta alpha bravo charlie echo", "delta6 alpha8 bravo4 charlie0 echo8"),
        ("alpha bra vo charlie delta echo", "alpha8 bra4 vo4 charlie0 delta6 echo8"),
        ("alphabravo charlie delta echo", "alphabravo? charlie0 delta6 echo8"),
        ("alpha bravo x y z echo", "alpha8 bravo4 x? y? z? echo8"),
        // Nothing left of it.
        ("x y", "x? y?"),
    ] {
        assert_eq!(changed(was, now), expected);
    }
    // Those that are there more than once go by the ones beside them, or by all of them.
    let was = "title8 same4 same5 other0 same6 end0";
    assert_eq!(
        changed(was, "title same same other same end new"),
        "title8 same4 same5 other0 same6 end0 new?"
    );
    assert_eq!(changed(was, "new same new"), "new? same? new?");
    assert_eq!(changed("a8 same4 b0 same4", "x same y z q"), "x? same4 y? z? q?");
}

/// The room between two paragraphs, above the first one and below the last.
#[test]
fn between_paragraphs() {
    let ruler = |style: u8, above: i32, below: i32, none_between: bool| ParaFormat {
        style,
        room: Room { none_between, ..room(above, below) },
        ..ParaFormat::default()
    };
    for (upper, lower, expected) in [
        ((0, 0, 10, false), (0, 4, 0, false), 10.0),
        ((0, 0, 4, false), (0, 10, 0, false), 10.0),
        // As LibreOffice has it, and Word by its own description of .doc files: a paragraph's own goes.
        ((0, 0, 10, true), (0, 12, 0, false), 12.0),
        ((0, 0, 12, false), (0, 10, 0, true), 12.0),
        ((0, 0, 10, true), (0, 12, 0, true), 0.0),
        ((0, 0, 10, true), (8, 0, 0, true), 10.0),
    ] {
        let of = |(style, above, below, none): (u8, i32, i32, bool)| ruler(style, above, below, none);
        assert_eq!(Room::between(&of(upper), &of(lower)), expected, "{upper:?} {lower:?}");
    }
    let mut odd = ruler(0, 0, 0, false);
    (odd.room.above, odd.line_spacing) = (Twips(171), LineSpacing::Fixed(Twips::points(20)));
    assert_eq!(Room::between(&ParaFormat::default(), &odd), 9.0);
}

/// The tops of the lines on each page, and of the tables: `t` and the line's text.
fn tops(doc: &Document) -> Vec<Vec<String>> {
    let pages = crate::print::print(doc, &Tens);
    let line = |l: &crate::print::PrintedLine| {
        let story = match l.part {
            crate::print::Part::Body => &doc.body,
            crate::print::Part::Footnote(n) => &doc.footnotes[n],
            crate::print::Part::Header(n) => &doc.headers[n],
            crate::print::Part::Footer(n) => &doc.footers[n],
            crate::print::Part::Cell(..) => return None,
        };
        Some((l.top, story.paragraphs[l.paragraph].text()[l.range.clone()].to_owned()))
    };
    let page = |page: &crate::print::PrintedPage| {
        let boxes = page.boxes.iter().map(|b| (b.y, "table".to_owned()));
        let mut tops: Vec<_> = page.lines.iter().filter_map(line).chain(boxes).collect();
        tops.sort_by(|a, b| a.0.total_cmp(&b.0));
        tops.dedup();
        tops.into_iter().filter(|t| !t.1.is_empty()).map(|(top, text)| format!("{text} {top}")).collect()
    };
    pages.iter().map(page).collect()
}

/// Paragraphs of 16 points each, with room above and below.
fn lines(rooms: &[(&str, i32, i32)]) -> Document {
    let texts: Vec<&str> = rooms.iter().map(|r| r.0).collect();
    let mut doc = Document::from_text(&texts.join("\r"), false);
    for (p, (_, above, below)) in doc.body.paragraphs.iter_mut().zip(rooms) {
        p.format.room = room(*above, *below);
        p.format.line_spacing = LineSpacing::Fixed(Twips::points(16));
    }
    doc
}

#[test]
fn on_the_page() {
    // The first page of a new document has its text from 80 points down (P3).
    let plain = tops(&lines(&[("a", 0, 0), ("b", 0, 0), ("c", 0, 0)]));
    assert_eq!(plain, [["a 80", "b 96", "c 112"]]);
    // Above the first paragraph too; the larger one of two.
    let some = tops(&lines(&[("a", 10, 4), ("b", 6, 12), ("c", 3, 99)]));
    assert_eq!(some, [["a 90", "b 112", "c 140"]]);
}

/// None at the top of a page or a column, wherever the page before ends.
#[test]
fn at_a_pages_top() {
    let names: Vec<String> = (0..60).map(|n| format!("{n}")).collect();
    let all: Vec<(&str, i32, i32)> = names.iter().map(|n| (n.as_str(), 8, 0)).collect();
    let doc = lines(&all);
    let pages = tops(&doc);
    let top = |line: &str| line.split_once(' ').unwrap().1.parse::<f64>().unwrap();
    // 24 points for each line: 26 of them after the 8 points above the first.
    assert_eq!(pages.iter().map(Vec::len).collect::<Vec<_>>(), [26, 26, 8]);
    for page in &pages {
        assert!(page.windows(2).all(|two| top(&two[1]) - top(&two[0]) == 24.0));
    }
    let plain = tops(&lines(&names.iter().map(|n| (n.as_str(), 0, 0)).collect::<Vec<_>>()));
    assert!((top(&pages[1][0]) - top(&plain[1][0])).abs() < 16.0, "{} {}", pages[1][0], plain[1][0]);
    // After a page break there is none either, and with two columns none at the top of the second.
    let mut broken = lines(&[("a", 8, 0), ("b", 20, 0)]);
    broken.body.paragraphs[1].break_before = crate::document::Break::Page;
    let without = |mut doc: Document| {
        doc.body.paragraphs[1].format.room = Room::default();
        doc
    };
    assert_eq!(tops(&broken), tops(&without(broken.clone())));
    broken.paper.columns = 2;
    broken.body.paragraphs[1].break_before = crate::document::Break::Column;
    assert_eq!(tops(&broken), tops(&without(broken.clone())));
}

/// More room than a page has: the next paragraph starts at the top of the next one.
#[test]
fn more_than_a_page() {
    let doc = lines(&[("a", 1584, 1584), ("b", 0, 0), ("c", 0, 0)]);
    let pages = tops(&doc);
    assert_eq!(pages.iter().map(Vec::len).collect::<Vec<_>>(), [1, 2], "{pages:?}");
    assert!(crate::whole::missing(&doc, &Tens).is_empty());
}

/// Nor is it above a kept run that fills the first page.
#[test]
fn above_a_kept_run() {
    let texts: Vec<String> = (0..60).map(|n| n.to_string()).collect();
    let room = |count: usize| {
        let mut doc = lines(&texts.iter().map(|t| (t.as_str(), 0, 0)).collect::<Vec<_>>());
        let first = tops(&doc)[0][0].clone();
        doc.body.paragraphs[0].format.room = super::Room { above: Twips::points(100), ..Room::default() };
        doc.body.paragraphs[..count].iter_mut().for_each(|p| p.keep = true);
        assert!(crate::whole::missing(&doc, &Tens).is_empty());
        (first, tops(&doc)[0].clone())
    };
    let (_, with) = room(30);
    // Between 65 points of header and as many of footer the text is put in the middle.
    assert!(with[0].ends_with(" 182"), "{with:?}");
    let (first, without) = room(38);
    assert_eq!((without[0].as_str(), without.len() >= 38), (first.as_str(), true), "{without:?}");
}

/// A table has room around it as a paragraph has, by its own ruler, and a cell grows with the room above its
/// first paragraph and below its last.
#[test]
fn around_and_in_a_table() {
    let mut s = Session::new(Tens);
    s.type_text("Above");
    s.insert_table_with(1, 2, 2);
    s.type_text("cell");
    let height = |s: &Session<Tens>| {
        s.document().body.paragraphs.iter().find_map(|p| p.table_before.as_deref()).unwrap().height()
    };
    let before = height(&s);
    let change = Change::Room(SomeRoom {
        above: Some(Twips::points(5)),
        below: Some(Twips::points(7)),
        none_between: None,
    });
    s.change_ruler(change, DragKey::None);
    assert_eq!(height(&s), before + 12.0);
    s.undo();
    assert_eq!(height(&s), before);
    let mut doc = s.document();
    let places = |doc: &Document| -> Vec<f64> {
        let lines = &tops(doc)[0];
        lines.iter().map(|l| l.rsplit_once(' ').unwrap().1.parse().unwrap()).collect()
    };
    let plain = places(&doc);
    let after = doc.body.paragraphs.iter().position(|p| p.table_before.is_some()).unwrap();
    doc.body.insert(Position::new(after, 0), "below", &CharFormat::default());
    let plain_below = *places(&doc).last().unwrap();
    doc.body.paragraphs[after].table_before.as_deref_mut().unwrap().ruler.room = room(10, 20);
    doc.body.paragraphs[after].format.room = room(6, 0);
    let roomy = places(&doc);
    assert_eq!((roomy[0], roomy[1]), (plain[0], plain[1] + 10.0));
    assert_eq!(*roomy.last().unwrap(), plain_below + 30.0);
}

#[test]
fn change_undo_and_copy() {
    let rooms =
        |s: &Session<Tens>| -> Vec<Room> { s.story.paragraphs.iter().map(|p| p.format.room).collect() };
    let mut s = Session::new(Tens);
    s.type_text("One\rTwo\rThree");
    let set = |s: &mut Session<Tens>, above: Option<i32>, below: Option<i32>, none_between: Option<bool>| {
        let [above, below] = [above, below].map(|n| n.map(Twips::points));
        s.change_ruler(Change::Room(SomeRoom { above, below, none_between }), DragKey::None);
    };
    set(&mut s, Some(3), Some(8), None);
    assert_eq!(rooms(&s), [Room::default(), Room::default(), room(3, 8)]);
    // Only what is given changes, and there are limits to it.
    set(&mut s, None, Some(5000), Some(true));
    let most = Room { above: Twips::points(3), below: Room::MOST, none_between: true };
    assert_eq!(rooms(&s)[2], most);
    assert_eq!(s.undo_item(), "Undo Ruler Change");
    s.undo();
    assert_ne!(rooms(&s)[2], most);
    s.undo();
    // Return goes on with it; Copy Ruler and Paste Ruler take it along.
    set(&mut s, Some(0), Some(8), Some(false));
    s.type_text("\rFour");
    assert_eq!(rooms(&s)[2..], [room(0, 8), room(0, 8)]);
    s.copy_ruler();
    s.selection = Selection::caret(Position::new(0, 0));
    s.paste_ruler();
    assert_eq!(rooms(&s), [room(0, 8), Room::default(), room(0, 8), room(0, 8)]);
    // Copied text has it, also for another document.
    s.key("alt+a").unwrap();
    s.copy();
    let mut other = Session::new(Tens);
    assert!(other.set_clipboard(&s.clipboard().unwrap()));
    other.paste();
    assert_eq!(rooms(&other)[..3], rooms(&s)[..3]);
}

/// A paragraph style holds it with the line spacing, and its paragraphs follow a change of the style.
#[test]
fn in_a_style() {
    let mut s = Session::new(Tens);
    s.type_text("One\rTwo");
    let set = |s: &mut Session<Tens>, below: i32| {
        let below = Some(Twips::points(below));
        s.change_ruler(Change::Room(SomeRoom { below, ..SomeRoom::default() }), DragKey::None);
    };
    s.key("alt+a").unwrap();
    s.new_paragraph_style();
    set(&mut s, 10);
    let words: Vec<String> = s.style_definition().into_iter().flatten().collect();
    assert!(words.contains(&"Space below = 10 pt.".to_owned()), "{words:?}");
    s.key("Return").unwrap();
    let rooms =
        |s: &Session<Tens>| -> Vec<Room> { s.story.paragraphs.iter().map(|p| p.format.room).collect() };
    assert_eq!(rooms(&s), [room(0, 10); 2]);
    // One that differs from its style stays as it is.
    s.selection = Selection::caret(Position::new(0, 0));
    set(&mut s, 4);
    let number = s.paragraph_style();
    s.edit_delete_style();
    s.select_listed_style(number);
    s.edit_listed_style();
    set(&mut s, 6);
    s.key("Return").unwrap();
    assert_eq!(rooms(&s), [room(0, 4), room(0, 6)]);
}

/// A header grows with the room above its first paragraph and below its last, as a cell does; a footnote has
/// its own above and below it.
#[test]
fn in_headers_and_notes() {
    let mut s = Session::new(Tens);
    s.type_text("text");
    s.insert_header_footer(false);
    s.type_text("head");
    let change = Change::Room(SomeRoom {
        above: Some(Twips::points(5)),
        below: Some(Twips::points(7)),
        none_between: None,
    });
    let before = s.document().paper.header;
    s.change_ruler(change, DragKey::None);
    let own = |s: &Session<Tens>| s.document().headers.iter().map(|h| h.paragraphs.len()).max().unwrap();
    assert!(own(&s) > 0);
    assert_eq!(s.document().paper.header, before + Twips::points(12));

    let mut doc = lines(&[("text", 0, 0)]);
    doc.body.insert(Position::new(0, 4), &special::FOOTNOTE.to_string(), &CharFormat::default());
    doc.footnotes = vec![Story::default()];
    doc.footnotes[0].insert(Position::new(0, 0), "note\rmore", &CharFormat::default());
    let places = |doc: &Document| -> Vec<f64> {
        tops(doc)[0].iter().map(|l| l.rsplit_once(' ').unwrap().1.parse().unwrap()).collect()
    };
    let plain = places(&doc);
    doc.footnotes[0].paragraphs[0].format.room = room(3, 4);
    doc.footnotes[0].paragraphs[1].format.room = room(0, 5);
    // The notes stand at the bottom.
    assert_eq!(places(&doc), [plain[0], plain[1] - 9.0, plain[2] - 5.0]);
}

/// The command shows what the selected paragraphs have in common, and leaves alone what it is not told of.
#[test]
fn of_several() {
    let some = |above: Option<i32>, below: Option<i32>, none_between| {
        let [above, below] = [above, below].map(|n| n.map(Twips::points));
        SomeRoom { above, below, none_between }
    };
    let open = |own: &[(&str, i32, i32)]| Session::open(lines(own), Tens);
    let mut s = open(&[("a", 3, 8), ("b", 6, 8), ("c", 6, 1)]);
    assert_eq!(s.shown_room(), some(Some(3), Some(8), Some(false)));
    let select = |s: &mut Session<Tens>, from: (usize, usize), to: (usize, usize)| {
        let [anchor, active] = [from, to].map(|(p, at)| Position::new(p, at));
        s.selection = Selection { anchor, active, goal_x: None };
    };
    select(&mut s, (0, 1), (1, 1));
    assert_eq!(s.shown_room(), some(None, Some(8), Some(false)));
    // The one it only comes to the start of does not count.
    select(&mut s, (0, 0), (1, 0));
    assert_eq!(s.shown_room(), some(Some(3), Some(8), Some(false)));
    select(&mut s, (2, 1), (0, 0));
    assert_eq!(s.shown_room(), some(None, None, Some(false)));
    s.change_ruler(Change::Room(some(None, Some(2), None)), DragKey::None);
    let own = |s: &Session<Tens>| -> Vec<Room> { s.story.paragraphs.iter().map(|p| p.format.room).collect() };
    assert_eq!(own(&s), [room(3, 2), room(6, 2), room(6, 2)]);
    assert_eq!(s.shown_room(), some(None, Some(2), Some(false)));

    // In a style's dialog it is the style's.
    s.new_paragraph_style();
    assert_eq!(s.shown_room(), some(Some(3), Some(2), Some(false)));
    s.change_ruler(Change::Room(some(Some(9), None, Some(true))), DragKey::None);
    assert_eq!(s.shown_room(), some(Some(9), Some(2), Some(true)));
    s.key("alt+period").unwrap();
    assert_eq!(s.shown_room(), some(None, Some(2), Some(false)));

    // With cells chosen that of all their paragraphs; from paragraph to paragraph the table's own too.
    let mut s = Session::new(Tens);
    s.type_text("Above");
    s.insert_table_with(1, 2, 1);
    s.change_ruler(Change::Room(some(Some(4), None, None)), DragKey::None);
    assert_eq!(s.chosen_cells(), 2);
    assert_eq!(s.shown_room(), some(Some(4), Some(0), Some(false)));
    s.click_view(100.0, 100.0, 1);
    s.key("alt+a").unwrap();
    let mut doc = s.document();
    let table = doc.body.paragraphs.iter_mut().find_map(|p| p.table_before.as_deref_mut()).unwrap();
    table.cells[1].story.paragraphs[0].format.room = room(1, 1);
    assert_eq!(table.ruler.room, Room::default());
    table.ruler.room = room(0, 7);
    let mut s = Session::open(doc, Tens);
    let end = s.story.end();
    select(&mut s, (0, 0), (end.paragraph, 0));
    assert_eq!(s.shown_room(), some(Some(0), None, Some(false)));
}

/// The highlight goes on from paragraph to paragraph through the room between them, from edge to edge, but not
/// under the last line of a page or a column.
#[test]
fn the_highlight_between() {
    let mut doc = lines(&[("One", 0, 8), ("Two", 20, 3), ("Three", 0, 0), ("Four", 0, 0)]);
    let shown = |doc: &Document, from: (usize, usize), to: (usize, usize)| -> Vec<(f64, f64, f64, f64)> {
        let mut s = Session::open(doc.clone(), Tens);
        let [anchor, active] = [from, to].map(|(p, at)| Position::new(p, at));
        s.selection = Selection { anchor, active, goal_x: None };
        s.view().highlight.iter().map(|r| (r.y, r.x, r.width, r.height)).collect()
    };
    let first = shown(&doc, (0, 0), (0, 1))[0].0;
    assert_eq!(
        shown(&doc, (0, 1), (2, 1)),
        [
            (first, 82.0, 530.0, 16.0),
            (first + 16.0, 0.0, 612.0, 20.0),
            (first + 36.0, 0.0, 612.0, 16.0),
            (first + 52.0, 0.0, 612.0, 3.0),
            (first + 55.0, 0.0, 82.0, 16.0),
        ]
    );
    // With the next one's margin, as after three clicks.
    assert_eq!(
        shown(&doc, (0, 0), (1, 0))[1..],
        [(first + 16.0, 0.0, 612.0, 20.0), (first + 36.0, 0.0, 72.0, 16.0)]
    );
    // In today's habits neither that nor the room above it.
    let mut s = Session::open(doc.clone(), Tens);
    s.set_habits(Habits::Today);
    s.selection = Selection { anchor: Position::new(0, 0), active: Position::new(1, 0), goal_x: None };
    assert_eq!(s.view().highlight.iter().map(|r| (r.y, r.height)).collect::<Vec<_>>(), [(first, 16.0)]);
    // None where the next page begins.
    doc.body.paragraphs[1].break_before = Break::Page;
    let two = shown(&doc, (0, 1), (1, 1));
    assert_eq!(two.len(), 2);
    assert!(two[1].0 > 792.0);

    // Pages of paragraphs in columns, with tables between them: on each no hole, and nothing under the last line.
    for columns in [1, 2, 3] {
        let mut s = Session::new(Tens);
        s.insert_table_with(1, 2, 2);
        let table = s.document().body.paragraphs.iter().find_map(|p| p.table_before.clone());
        let own: Vec<(&str, i32, i32)> = (0..200).map(|p| ("some words", 7 * p % 40, 11 * p % 30)).collect();
        let mut doc = lines(&own);
        doc.paper.columns = columns;
        for p in [3, 50, 51, 90, 199] {
            doc.body.paragraphs[p].table_before = table.clone();
        }
        let end = doc.body.end();
        let mut s = Session::open(doc, Tens);
        s.selection = Selection { anchor: Position::new(0, 0), active: end, goal_x: None };
        let view = s.view();
        let across = s.layout().width;
        assert!(view.pages.len() > 1);
        let mut seen = 0;
        for page in &view.pages {
            for column in 0..columns {
                let left = page.x + f64::from(column) * across;
                let mut there: Vec<_> = view.highlight.iter().filter(|r| r.x == left).collect();
                there.retain(|r| r.y >= page.y && r.y < page.y + page.height);
                there.sort_by(|a, b| a.y.total_cmp(&b.y));
                let Some(last) = there.last() else { continue };
                let holes = there.windows(2).filter(|w| w[0].y + w[0].height != w[1].y).count();
                assert_eq!(holes, 0, "{columns} columns, {page:?}");
                let line = view.lines.iter().any(|l| l.top == last.y && l.height == last.height);
                assert!(line || last.width < across, "{columns} columns, {page:?}");
                seen += 1;
            }
        }
        assert!(seen > usize::from(columns));
    }
}

/// So it does in a header and in a cell. A table has it above and below, and not above where the selection
/// starts with the table.
#[test]
fn the_highlight_elsewhere() {
    let heights = |s: &Session<Tens>| -> Vec<f64> { s.view().highlight.iter().map(|r| r.height).collect() };
    // The last two paragraphs, from the first one's start.
    let check = |s: &mut Session<Tens>| {
        let end = s.story.end();
        s.selection = Selection { anchor: Position::new(end.paragraph - 1, 0), active: end, goal_x: None };
        assert_eq!(heights(s), [16.0; 2]);
        let above = Some(Twips::points(5));
        s.change_ruler(Change::Room(SomeRoom { above, ..SomeRoom::default() }), DragKey::None);
        assert_eq!(heights(s), [16.0, 5.0, 16.0]);
    };
    let mut s = Session::new(Tens);
    s.type_text("text");
    s.insert_header_footer(false);
    s.type_text("a\rb");
    check(&mut s);
    let mut s = Session::new(Tens);
    s.type_text("above");
    s.insert_table_with(1, 1, 1);
    s.type_text("a\rb");
    check(&mut s);

    let mut doc = s.document();
    let after = doc.body.paragraphs.iter().position(|p| p.table_before.is_some()).unwrap();
    doc.body.paragraphs[after].table_before.as_deref_mut().unwrap().ruler.room = room(7, 9);
    let mut s = Session::open(doc, Tens);
    let of_table = |s: &Session<Tens>| -> Vec<f64> {
        heights(s).into_iter().filter(|height| [7.0, 9.0].contains(height)).collect()
    };
    let (above, below) = (Position::new(after - 1, 0), Position::new(after, 0));
    s.selection = Selection { anchor: above, active: below, goal_x: None };
    assert_eq!(of_table(&s), [7.0, 9.0]);
    // A drag up from below into the table.
    let under = s.view().highlight.iter().find(|r| r.height == 9.0).unwrap().y;
    s.click_view(80.0, under + 17.0, 1);
    s.extend_view(80.0, under - 5.0);
    s.release();
    assert!(!s.selection.is_empty());
    assert_eq!(of_table(&s), [9.0]);
}

/// A new paragraph has the room of the one above, as after Return, if that has its style, or its style's.
#[test]
fn new_ones_in_the_document() {
    let mut doc =
        lines(&[("a", 0, 8), ("new", 0, 0), ("Heading", 0, 0), ("b", 0, 0), ("c", 3, 0), ("new", 0, 0)]);
    for n in [1, 2, 3, 5] {
        doc.body.paragraphs[n].format.room = UNKNOWN;
    }
    doc.body.paragraphs[2].format.style = crate::style::HEADER;
    let header = usize::from(crate::style::HEADER) - 1;
    doc.styles.0[header].as_mut().unwrap().para.as_mut().unwrap().room = room(20, 5);
    doc.give_new_rooms();
    let rooms: Vec<Room> = doc.body.paragraphs.iter().map(|p| p.format.room).collect();
    assert_eq!(rooms, [room(0, 8), room(0, 8), room(20, 5), Room::default(), room(3, 0), room(3, 0)]);
}

/// WriteNow makes a row and a header as high as the text needs without the room, and they grow again when the
/// document is opened here; what is high enough stays.
#[test]
fn rows_and_headers_that_writenow_made() {
    let mut s = Session::new(Tens);
    s.insert_table_with(1, 2, 2);
    s.type_text("cell");
    let change = Change::Room(SomeRoom {
        above: Some(Twips::points(5)),
        below: Some(Twips::points(7)),
        none_between: None,
    });
    s.change_ruler(change, DragKey::None);
    s.key("alt+Up").unwrap();
    s.insert_header_footer(false);
    s.type_text("head");
    s.change_ruler(change, DragKey::None);
    let doc = s.document();
    let table = |doc: &Document| {
        let table = doc.body.paragraphs.iter().find_map(|p| p.table_before.as_deref()).unwrap();
        (table.rect, table.cells.iter().map(|c| c.rect).collect::<Vec<_>>())
    };
    assert_eq!(table(&Session::open(doc.clone(), Tens).document()), table(&doc));
    let mut low = doc.clone();
    low.paper.header -= Twips::points(12);
    let t = low.body.paragraphs.iter_mut().find_map(|p| p.table_before.as_deref_mut()).unwrap();
    t.rect.bottom -= 12;
    for rect in t.cells.iter_mut().map(|c| &mut c.rect) {
        rect.bottom -= 12;
        rect.top = (rect.top - 12).max(0);
    }
    assert_ne!(table(&low), table(&doc));
    let opened = Session::open(low.clone(), Tens).document();
    assert_eq!((table(&opened), opened.paper), (table(&doc), doc.paper));
    low.paper.header = Twips::points(200);
    assert_eq!(Session::open(low, Tens).document().paper.header, Twips::points(200));
}
