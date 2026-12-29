//! Tables, selections and places in headers, footers and notes, without the lab.

use super::*;

/// Every character 10 pixels wide.
pub(super) struct Tens;

impl Metrics for Tens {
    fn advance(&self, _: &CharFormat, _: char) -> f64 {
        10.0
    }
}

type S = Session<Tens>;

fn keys(s: &mut S, keys: &[&str]) {
    keys.iter().for_each(|k| s.key(k).unwrap());
}

/// "Alpha bravo" with a note behind each word, in Document View.
fn two_notes() -> S {
    let mut s = Session::new(Tens);
    s.type_text("Alpha");
    s.insert_footnote();
    s.type_text("One");
    s.show(ViewKind::Document);
    s.type_text(" bravo");
    s.insert_footnote();
    s.type_text("Second");
    s.show(ViewKind::Document);
    s
}

fn texts(stories: &[Story]) -> Vec<String> {
    stories.iter().map(|s| s.text().replace(special::FOOTNOTE_NUMBER, "")).collect()
}

/// A new note looks as the one before it in today's habits, and in WriteNow's as every other.
#[test]
fn a_new_note_looks_as_the_others() {
    for habits in [Habits::WriteNow, Habits::Today] {
        let mut s = two_notes();
        s.set_habits(habits);
        // As a chapter from another program has them.
        for story in &mut s.rest.footnotes {
            let p = &mut story.paragraphs[0];
            (p.format.left_margin, p.format.first_line) = (Twips(2160), Twips(1800));
            p.change_format_on(0, |f| CharFormat { font: "Times".into(), italic: true, ..f.clone() });
        }
        let made = |s: &mut S, at: usize, index: usize| {
            s.show(ViewKind::Document);
            s.caret(Position::new(0, at));
            s.insert_footnote();
            s.type_text("New");
            assert_eq!(s.target, Part::Footnote(index));
            let p = &s.story.paragraphs[0];
            let (number, typed) = (p.format_at(0), p.format_after(special::FOOTNOTE_NUMBER.len_utf8()));
            assert!(!typed.italic && number.vertical == VerticalPosition::Superscript(4));
            (number.font.clone(), typed.font.clone(), typed.size, p.format.left_margin)
        };
        let has = |font: &str, left| (font.into(), font.into(), 10, Twips(left));
        let wanted = if habits == Habits::Today { has("Times", 2160) } else { has("Geneva", 1440) };
        let end = s.main_story().paragraphs[0].text().len();
        assert_eq!(made(&mut s, end, 2), wanted, "behind the others");
        assert_eq!(made(&mut s, 0, 0), wanted, "before them");
    }
}

/// The first note goes by the notes' styles as they are then, and so does its reference (NS1).
#[test]
fn a_new_note_goes_by_its_styles() {
    for habits in [Habits::WriteNow, Habits::Today] {
        let mut s = Session::new(Tens);
        s.set_habits(habits);
        for (style, size) in [(style::BODY, 12), (style::FOOTNOTE, 11), (style::FOOTNOTE_NUMBER, 7)] {
            s.open_style(style);
            s.font("Times");
            s.size(size);
            s.key("Return").unwrap();
        }
        s.open_style(style::FOOTNOTE_REFERENCE);
        s.size(8);
        s.key("Return").unwrap();
        s.type_text("Alpha");
        s.insert_footnote();
        s.type_text("Note");
        let looks = |story: &Story| -> Vec<(String, u16, i16)> {
            let runs = story.paragraphs[0].runs().iter().map(|r| &r.format);
            runs.map(|f| (f.font.to_string(), f.size, f.vertical.shift())).collect()
        };
        let times = |size, up| ("Times".to_owned(), size, up);
        assert_eq!(looks(&s.story), [times(7, 4), times(11, 0)]);
        s.show(ViewKind::Document);
        s.type_text(" bravo");
        assert_eq!(looks(&s.story), [times(12, 0), times(8, 4), times(12, 0)]);
    }
}

/// A header's marker counts also in the cell with the insertion point.
#[test]
fn a_header_from_the_cell_that_is_edited() {
    let mut s = Session::new(Tens);
    s.type_text("Alpha");
    s.insert_table_with(1, 2, 1);
    s.type_text("one");
    s.insert_header_footer(false);
    s.type_text("Head");
    s.show(ViewKind::Document);
    assert!(matches!(s.target, Part::Cell(..)));
    assert!(!s.dimmed().contains(&"Header/Footer View"));
    s.show(ViewKind::HeaderFooter);
    assert_eq!((s.view_kind, s.target), (ViewKind::HeaderFooter, Part::Header(1)));
}

/// Out of a header View ▸ Document View goes behind its marker (TH2). In today's habits typing goes on where it was:
/// the marker may be pages away.
#[test]
fn back_from_a_header() {
    for (habits, text) in [(Habits::WriteNow, "#Alpha bravo"), (Habits::Today, "Alpha #bravo")] {
        let mut s = Session::new(Tens);
        s.set_habits(habits);
        s.insert_header_footer(false);
        s.type_text("Head");
        s.show(ViewKind::Document);
        s.type_text("Alpha bravo");
        s.caret(Position::new(0, special::HEADER.len_utf8() + "Alpha ".len()));
        s.show(ViewKind::HeaderFooter);
        s.type_text("!");
        s.show(ViewKind::Document);
        s.type_text("#");
        assert_eq!(s.document().body.text().replace(special::HEADER, ""), text, "{habits:?}");
        // A note is where it is read.
        s.insert_footnote();
        s.show(ViewKind::Document);
        s.key("alt+Down").unwrap();
        s.show(ViewKind::Footnotes);
        s.show(ViewKind::Document);
        s.type_text("+");
        assert!(s.document().body.text().contains("\u{e000}+"), "{habits:?}");
    }
}

/// Page Setup leaves the band of a short header as high as it was, and on wider paper it is as high as the
/// lines are then.
#[test]
fn page_setup_fits_the_headers_band() {
    for habits in [Habits::WriteNow, Habits::Today] {
        let mut s = Session::new(Tens);
        s.set_habits(habits);
        s.type_text("Alpha");
        s.insert_header_footer(false);
        s.key("alt+a").unwrap();
        s.type_text("one");
        s.show(ViewKind::Document);
        let short = s.paper.header;
        assert!(short < Paper::LETTER.header);
        assert!(s.set_page_setup(s.page_setup()));
        assert_eq!(s.paper.header, short, "{habits:?}");
        s.show(ViewKind::HeaderFooter);
        s.type_text(&" word".repeat(200));
        s.show(ViewKind::Document);
        let upright = s.paper.header;
        let mut wide = s.page_setup();
        std::mem::swap(&mut wide.paper.width, &mut wide.paper.height);
        assert!(s.set_page_setup(wide));
        assert!(short < s.paper.header && s.paper.header < upright, "{habits:?}");
        s.undo();
        assert_eq!(s.paper.header, upright);
    }
}

fn all_bold(story: &Story) -> bool {
    story.paragraphs.iter().flat_map(|p| p.runs()).all(|r| r.format.bold)
}

/// Where a line with this text starts in the view, and the middle of its height.
fn line_at(s: &S, text: &str) -> (f64, f64) {
    let view = s.view();
    let line = view.lines.iter().find(|l| {
        let shown: String = l.pieces.iter().map(|p| p.text.as_str()).collect();
        shown.ends_with(text)
    });
    let line = line.unwrap_or_else(|| panic!("no line {text:?}"));
    (line.pieces.last().unwrap().x, line.top + line.baseline - 3.0)
}

/// The table of a story and what is in its cells.
fn cells(story: &Story) -> Vec<String> {
    let table = story.paragraphs.iter().find_map(|p| p.table_before.as_deref());
    table.map_or(Vec::new(), |t| t.cells.iter().map(|c| c.story.text()).collect())
}

/// TH1: a table in a header, a footer or a note is typed in, clicked into, changed and turned into
/// text like one in the main text.
#[test]
fn tables_outside_the_main_text() {
    for kind in 0..3 {
        let mut s = Session::new(Tens);
        s.type_text("Alpha");
        match kind {
            0 => s.insert_header_footer(false),
            1 => s.insert_header_footer(true),
            _ => s.insert_footnote(),
        }
        let story = |s: &S| {
            let d = s.document();
            [&d.headers, &d.footers, &d.footnotes][kind].last().unwrap().clone()
        };
        s.type_text("Head");
        s.key("Return").unwrap();
        s.insert_table_with(1, 2, 2);
        assert!(s.palette_shown());
        s.type_text("a");
        for text in ["b", "c", "d"] {
            s.key("Tab").unwrap();
            s.type_text(text);
        }
        assert_eq!(cells(&story(&s)), ["a", "b", "c", "d"], "{kind}");
        assert_eq!(s.table_item(), TableItem::ToText);
        let (x, y) = line_at(&s, "b");
        s.click_view(x + 1.0, y, 1);
        s.release();
        s.key("super+Right").unwrap();
        s.type_text("ravo");
        assert_eq!(cells(&story(&s)), ["a", "bravo", "c", "d"], "{kind}");
        // The palette's second tool: a row more.
        s.table_tool(2).unwrap();
        assert_eq!(cells(&story(&s)).len(), 6, "{kind}");
        s.undo();
        assert_eq!(cells(&story(&s)), ["a", "bravo", "c", "d"], "{kind}");
        let whole = s.document();
        s.table_to_text();
        assert!(cells(&story(&s)).is_empty());
        assert!(story(&s).text().contains("a\tbravo\rc\td"), "{:?}", story(&s).text());
        s.undo();
        assert_eq!(cells(&story(&s)), ["a", "bravo", "c", "d"]);
        assert_eq!(whole.body, s.document().body);
        if kind < 2 {
            let paper = s.page_setup().paper;
            let band = if kind == 0 { paper.header } else { paper.footer };
            assert!(band > Twips::points(100), "{band:?}");
        }
        s.show(ViewKind::Document);
        assert!(!s.palette_shown());
    }
}

/// Find and Replace All look in the cells of a note's table too.
#[test]
fn replace_in_a_notes_cells() {
    let mut s = two_notes();
    s.show(ViewKind::Footnotes);
    s.key("Return").unwrap();
    s.insert_table_with(1, 2, 1);
    s.type_text("old");
    s.find.find_text = "old".to_owned();
    s.find.replace_text = "new and longer".to_owned();
    s.replace_all();
    assert_eq!(cells(&s.document().footnotes[1]), ["new and longer", ""]);
}

/// SA1: Select All takes all notes, whose look changes at once and comes back at once; nothing
/// deletes or replaces them.
#[test]
fn all_notes_selected() {
    let mut s = two_notes();
    s.show(ViewKind::Footnotes);
    let before = s.document();
    keys(&mut s, &["alt+a", "alt+b"]);
    assert!(s.document().footnotes.iter().all(all_bold));
    assert_eq!(s.document().body, before.body);
    keys(&mut s, &["alt+z"]);
    assert_eq!(s.document(), before);
    // They are still selected.
    keys(&mut s, &["alt+shift+r"]);
    let ruler = |s: &S| -> Vec<Alignment> {
        s.document().footnotes.iter().map(|n| n.paragraphs[0].format.alignment).collect()
    };
    assert_eq!(ruler(&s), [Alignment::Right, Alignment::Right]);
    let before = s.document();
    let refuse = [
        |s: &mut S| s.type_text("x"),
        |s: &mut S| s.key("BackSpace").unwrap(),
        |s: &mut S| s.key("Delete").unwrap(),
        |s: &mut S| s.key("alt+x").unwrap(),
        |s: &mut S| s.key("Return").unwrap(),
        |s: &mut S| s.clear(),
    ];
    for (i, command) in refuse.iter().enumerate() {
        command(&mut s);
        assert_eq!((s.alert.as_deref(), s.document() == before), (Some(SEVERAL_STORIES), true), "{i}");
        s.key("Return").unwrap();
        assert_eq!(s.alert, None);
    }
    keys(&mut s, &["alt+c"]);
    assert!(s.clipboard_text().unwrap().contains("One") && s.clipboard_text().unwrap().contains("Second"));
    keys(&mut s, &["alt+v"]);
    assert_eq!((s.alert.clone(), s.document()), (None, before));
    // An arrow goes to the end it points to.
    keys(&mut s, &["Right"]);
    s.type_text("#");
    assert_eq!(texts(&s.document().footnotes), ["One", "Second#"]);
    keys(&mut s, &["alt+a", "Left", "Right"]);
    s.type_text("#");
    assert_eq!(texts(&s.document().footnotes), ["#One", "Second#"]);
}

/// SA1, SA2: a drag and Shift with the arrows go on into the next note, from the place they began.
#[test]
fn selected_into_the_next_note() {
    let bold = |s: &S| -> Vec<String> {
        let runs = |p: &Paragraph| {
            let mut at = 0;
            let mut out = String::new();
            for r in p.runs() {
                if r.format.bold {
                    out.push_str(&p.text()[at..at + r.len]);
                }
                at += r.len;
            }
            out.replace(special::FOOTNOTE_NUMBER, "")
        };
        s.document().footnotes.iter().map(|n| runs(&n.paragraphs[0])).collect()
    };
    let mut s = two_notes();
    s.show(ViewKind::Footnotes);
    let (x, y) = line_at(&s, "One");
    let (_, below) = line_at(&s, "Second");
    for (from, to) in [((x, y), (600.0, below)), ((600.0, below), (x, y))] {
        s.click_view(from.0, from.1, 1);
        s.extend_view(to.0, to.1);
        s.release();
        keys(&mut s, &["alt+b"]);
        assert_eq!(bold(&s), ["One", "Second"]);
        keys(&mut s, &["alt+z"]);
    }
    s.click_view(600.0, y, 1);
    s.release();
    // Over the end of the first, the number and "S".
    keys(&mut s, &["shift+Left", "shift+Right", "shift+Right", "shift+Right", "shift+Right", "alt+b"]);
    assert_eq!(bold(&s), ["", "S"]);
    // Without Shift the arrows go from one to the other.
    keys(&mut s, &["Right", "alt+Left", "Left"]);
    s.type_text("1");
    keys(&mut s, &["Right", "Right"]);
    s.type_text("2");
    assert_eq!(texts(&s.document().footnotes), ["One1", "2Second"]);
    // ⌦ at a note's end would join it with the next, ⌫ at a start does nothing (SA2 delend, backstart).
    keys(&mut s, &["alt+Left", "BackSpace"]);
    assert_eq!((s.alert.clone(), s.document().footnotes.len()), (None, 2));
    keys(&mut s, &["Left", "Delete"]);
    assert_eq!((s.alert.as_deref(), s.document().footnotes.len()), (Some(SEVERAL_STORIES), 2));
}

/// A selection that went over two notes and one in the second alone at the same place are not the same.
#[test]
fn a_click_ends_a_selection_over_notes() {
    let mut s = two_notes();
    s.show(ViewKind::Footnotes);
    let (_, y) = line_at(&s, "One");
    let (_, below) = line_at(&s, "Second");
    s.click_view(0.0, y, 1);
    s.extend_view(600.0, below);
    s.release();
    let end = s.selection.active;
    s.click_view(600.0, below, 1);
    s.release();
    assert_eq!(s.selection, Selection::caret(end));
    keys(&mut s, &["alt+shift+Left"]);
    s.type_text("x");
    assert_eq!(s.alert, None);
    assert_eq!(s.document().footnotes[0].text(), two_notes().document().footnotes[0].text());
}

/// TH2: a view opens in the note of the reference at or behind the insertion point, or in the last;
/// Document View goes back to behind the reference of the note that was edited.
#[test]
fn views_open_at_the_marker() {
    let mut s = two_notes();
    s.show(ViewKind::Footnotes);
    assert_eq!((s.target, s.selection.active), (Part::Footnote(1), s.story.end()));
    s.show(ViewKind::Document);
    keys(&mut s, &["alt+Up", "alt+Left"]);
    s.show(ViewKind::Footnotes);
    assert_eq!((s.target, s.selection.active), (Part::Footnote(0), s.story.end()));
    s.show(ViewKind::Document);
    s.type_text("#");
    assert_eq!(s.document().body.text().replace(special::FOOTNOTE, "*"), "Alpha*# bravo*");
    s.insert_header_footer(true);
    s.type_text("Foot");
    s.show(ViewKind::Document);
    s.show(ViewKind::HeaderFooter);
    assert_eq!((s.target, s.selection.active), (Part::Footer(1), Position::new(0, 0)));
}

/// Of thirty notes the one opened shows.
#[test]
fn an_opened_note_shows() {
    let mut s = Session::new(Tens);
    for i in 0..30 {
        s.type_text("a");
        s.insert_footnote();
        s.type_text(&format!("Note {i}"));
        s.show(ViewKind::Document);
    }
    s.insert_footnote();
    let height = s.window_height;
    let caret = s.view().caret.unwrap();
    assert!(caret.y >= s.scroll && caret.y + caret.height <= s.scroll + height, "{caret:?} {}", s.scroll);
}

/// TH1 gone…: what is deleted to a story's end leaves an empty paragraph with the ruler of the one
/// before it, or of the first when all goes; letter by letter it keeps its own.
#[test]
fn the_ruler_left_when_text_goes() {
    let made = || {
        let mut s = Session::new(Tens);
        s.key("alt+shift+c").unwrap();
        s.type_text("one");
        keys(&mut s, &["Return", "alt+shift+l"]);
        s.type_text("two");
        keys(&mut s, &["Return", "alt+shift+r"]);
        s.type_text("three");
        s
    };
    let rulers = |s: &S| -> Vec<Alignment> {
        s.document().body.paragraphs.iter().map(|p| p.format.alignment).collect()
    };
    use Alignment::{Center, Left, Right};
    assert_eq!(rulers(&made()), [Center, Left, Right]);
    let mut s = made();
    keys(&mut s, &["alt+a", "BackSpace"]);
    assert_eq!(rulers(&s), [Center]);
    let mut s = made();
    keys(&mut s, &["shift+alt+Left", "alt+x"]);
    assert_eq!(rulers(&s), [Center, Left, Left]);
    let mut s = made();
    keys(&mut s, &["BackSpace"; 5]);
    assert_eq!((s.document().body.text().as_str(), rulers(&s)), ("one\rtwo\r", vec![Center, Left, Right]));
}

/// Header and footer change together, but for the cells of a table among them (TH1 shift).
#[test]
fn header_with_a_table_and_footer_in_bold() {
    let mut s = Session::new(Tens);
    s.insert_header_footer(false);
    s.type_text("Head");
    s.key("Return").unwrap();
    s.insert_table_with(1, 2, 1);
    s.type_text("one\ttwo");
    s.show(ViewKind::Document);
    s.insert_header_footer(true);
    s.type_text("Foot");
    keys(&mut s, &["alt+a", "alt+b"]);
    let view = s.view();
    let pieces = view.lines.iter().flat_map(|l| &l.pieces).filter(|p| !p.text.is_empty());
    let shown: Vec<(&str, bool)> = pieces.map(|p| (p.text.as_str(), p.format.bold)).collect();
    assert_eq!(shown, [("Head", true), ("one", false), ("two", false), ("Foot", true)]);
}

/// V10: a click on a header, footer or note on the pages does nothing, nor does a drag from there; a
/// double click opens it, wherever it hits, at its end or in a footer at its start.
#[test]
fn clicks_beside_the_text() {
    let mut s = two_notes();
    s.insert_header_footer(false);
    s.type_text("Head");
    s.show(ViewKind::Document);
    s.insert_header_footer(true);
    s.type_text("Foot");
    s.show(ViewKind::Document);
    let view = s.view();
    let below = |text: &str| {
        let line = view.decorations.iter().find(|l| l.pieces.last().is_some_and(|p| p.text.ends_with(text)));
        line.map(|l| l.top + 8.0).unwrap()
    };
    let at = s.selection;
    for (y, kind, x, typed) in [
        (below("Head"), ViewKind::HeaderFooter, 100.0, "Head#"),
        (2.0, ViewKind::HeaderFooter, 300.0, "Head##"),
        (below("Foot"), ViewKind::HeaderFooter, 500.0, "#Foot"),
        (below("One"), ViewKind::Footnotes, 80.0, "One#"),
        (below("Second"), ViewKind::Footnotes, 400.0, "Second#"),
    ] {
        s.click_view(x, y, 1);
        s.extend_view(200.0, 100.0);
        s.release();
        assert_eq!((s.view_kind, s.selection), (ViewKind::Document, at), "{typed}");
        s.click_view(x, y, 1);
        s.release();
        s.click_view(x, y, 2);
        s.extend_view(x, y);
        s.release();
        assert_eq!(s.view_kind, kind, "{typed}");
        s.type_text("#");
        assert_eq!(s.story.text().trim_matches(['\u{e013}', '\r']), typed);
        s.show(ViewKind::Document);
        s.select(at);
    }
    // Where nothing prints there is nothing to open.
    let mut s = Session::new(Tens);
    s.type_text("Alpha");
    s.click_view(100.0, 10.0, 1);
    s.click_view(100.0, 10.0, 2);
    assert_eq!((s.view_kind, s.selection.active), (ViewKind::Document, Position::new(0, 5)));
}

/// V10 goto2, goto6, gotoshown: Go to Page… goes by the numbers on paper, Print Preview by the page.
#[test]
fn go_to_page_by_number() {
    let mut s = Session::new(Tens);
    s.window_height = 300.0;
    (0..100).for_each(|_| s.key("Return").unwrap());
    s.rest.numbering.first_page = 5;
    let tops = s.page_view().pages;
    s.go_to_page(6);
    assert_eq!((s.scroll, s.next_page()), (tops[1], 7));
    s.go_to_page(2);
    assert_eq!((s.scroll, s.next_page()), (tops[0], 6));
    s.show_page(2);
    assert_eq!((s.scroll, s.next_page()), (tops[2], 7));
}

/// What follows a number stands behind its last digit; where the line breaks it has room for three (P19).
#[test]
fn numbers_of_two_digits() {
    let x_of = |s: &S, text: &str| {
        let view = s.view();
        let found = view.lines.iter().flat_map(|l| &l.pieces).find(|p| p.text == text);
        found.unwrap_or_else(|| panic!("no {text:?}")).x
    };
    let mut s = Session::new(Tens);
    for i in 1..=10 {
        s.type_text("a");
        s.insert_footnote();
        s.type_text(&format!("note {i}"));
        s.show(ViewKind::Document);
    }
    s.type_text("b");
    assert_eq!(x_of(&s, "b"), 72.0 + 19.0 * 10.0 + 20.0);
    assert_eq!(s.view().caret.unwrap().x, 72.0 + 19.0 * 10.0 + 30.0);
    let printed = crate::print::print(&s.document(), &Tens);
    assert_eq!(printed[0].lines[0].edges.last().unwrap().1, 72.0 + 19.0 * 10.0 + 30.0);
    s.show(ViewKind::Footnotes);
    assert_eq!((x_of(&s, "note 9"), x_of(&s, "note 10")), (82.0, 92.0));

    // 468 points: 44 characters and the number.
    for (letters, lines) in [(21, 1), (22, 2)] {
        let mut s = Session::new(Tens);
        s.type_text(&format!("{} {}", "a".repeat(21), "b".repeat(letters)));
        s.insert_footnote();
        s.show(ViewKind::Document);
        assert_eq!(s.view().lines.len(), lines, "{letters}");
    }

    // In the main text, on page 10.
    let mut s = Session::new(Tens);
    s.rest.numbering.first_page = 9;
    s.insert_special(special::PAGE_NUMBER);
    s.type_text("a");
    s.insert_break(Break::Page);
    s.insert_special(special::PAGE_NUMBER);
    s.type_text("b");
    assert_eq!((x_of(&s, "9a"), x_of(&s, "10b")), (72.0, 72.0));
    assert_eq!(s.view().caret.unwrap().x, 102.0);
    let printed = crate::print::print(&s.document(), &Tens);
    let ends: Vec<f64> = printed.iter().map(|p| p.lines[0].edges.last().unwrap().1).collect();
    assert_eq!(ends, [92.0, 102.0]);

    // In a note there, and in a cell of the note.
    let mut noted = Session::new(Tens);
    noted.rest.numbering.first_page = 9;
    noted.insert_break(Break::Page);
    noted.insert_footnote();
    noted.insert_special(special::PAGE_NUMBER);
    noted.type_text("b");
    noted.insert_table_with(1, 2, 1);
    noted.insert_special(special::PAGE_NUMBER);
    noted.type_text("c");
    let doc = noted.document();
    let page = &crate::print::print(&doc, &Tens)[1];
    let mut ends = Vec::new();
    for line in page.lines.iter().filter(|l| matches!(l.part.home(), crate::print::Home::Footnote(_))) {
        let text = crate::print::line_text(&doc, page, line, &Tens);
        let [from, to] = [line.edges.first(), line.edges.last()].map(|edge| edge.unwrap().1);
        assert_eq!(to - from, 10.0 * text.chars().count() as f64, "{text}");
        ends.push(text);
    }
    assert!(
        ends.iter().any(|text| text.ends_with("10b")) && ends.iter().any(|text| text == "10c"),
        "{ends:?}"
    );

    // In a cell there, a document's eleventh note.
    s.rest.numbering.first_note = 11;
    s.insert_table_with(1, 2, 1);
    s.insert_special(special::PAGE_NUMBER);
    s.type_text("c");
    let caret = s.view().caret.unwrap().x;
    assert_eq!(caret, x_of(&s, "10c") + 30.0);
    s.insert_footnote();
    s.show(ViewKind::Document);
    s.type_text("d");
    assert_eq!(s.view().caret.unwrap().x, caret + 30.0);
    let printed = crate::print::print(&s.document(), &Tens);
    let cell = printed[1].lines.iter().find(|l| matches!(l.part, crate::print::Part::Cell(_, _, 0))).unwrap();
    assert_eq!(cell.edges.last().unwrap().1, caret + 30.0);
}

/// Three pictures below each other, each kept on one page with its line and each a run of its own (P21 three):
/// two on the first page and one on the next, in the document and in the file.
#[test]
fn pictures_below_each_other() {
    let mut s = Session::new(Tens);
    for i in 0..3 {
        if i > 0 {
            s.type_text("\r");
        }
        s.insert_graphic(Graphic::new(200, 300, Vec::new()));
    }
    let on_pages = |doc: &Document| -> Vec<Vec<usize>> {
        let pages = crate::print::print(doc, &Tens);
        let body = |page: &crate::print::PrintedPage| {
            let lines = page.lines.iter().filter(|l| l.part == crate::print::Part::Body);
            lines.map(|l| l.paragraph).collect()
        };
        pages.iter().map(body).collect()
    };
    let doc = s.document();
    assert_eq!(on_pages(&doc), [vec![0, 1], vec![2]]);
    let again = crate::wn::read(&crate::wn_write::write(&doc, &Tens)).unwrap();
    assert_eq!(on_pages(&again), [vec![0, 1], vec![2]]);
    // WriteThen's older files have them as one run.
    let mut older = doc;
    older.body.paragraphs.iter_mut().for_each(|p| p.keep_anew = false);
    assert!(older.body.kept_runs().iter().all(|kept| kept.is_some_and(|k| k.run == 0)));
    assert_eq!(on_pages(&older), [vec![0, 1], vec![2]]);
}

/// A table goes to the next page with the line below it when that does not fit (P20 edge), and a page number in
/// one of its cells with it.
#[test]
fn page_number_in_a_table_that_goes_on() {
    let mut s = Session::new(Tens);
    s.rest.numbering.first_page = 9;
    s.type_text(&"line\r".repeat(37));
    s.insert_table_with(1, 2, 1);
    s.type_text("two\r");
    s.insert_special(special::PAGE_NUMBER);
    s.type_text("c");
    let printed = crate::print::print(&s.document(), &Tens);
    let on_paper: Vec<usize> = printed.iter().filter(|p| !p.boxes.is_empty()).map(|p| p.number).collect();
    let after = printed.iter().rfind(|p| p.lines.iter().any(|l| l.part == crate::print::Part::Body)).unwrap();
    assert_eq!((on_paper, after.number), (vec![10], 10));
    let view = s.view();
    let cell = view.lines.iter().flat_map(|l| &l.pieces).find(|p| p.text.ends_with('c')).unwrap();
    assert_eq!((cell.text.as_str(), view.caret.unwrap().x), ("10c", cell.x + 30.0));
}

/// Find goes over the references of notes and the markers of headers (S3 notefind, notein, headin). Unlike
/// WriteNow, Replace and Replace All leave them.
#[test]
fn replacing_keeps_notes() {
    let doc = |header: bool| {
        let mut s = Session::new(Tens);
        s.type_text("cat");
        if header {
            s.insert_header_footer(false)
        } else {
            s.insert_footnote()
        }
        s.type_text("Mine");
        s.show(ViewKind::Document);
        s.type_text("tail cattail");
        s.key("alt+Up").unwrap();
        (s.find.find_text, s.find.replace_text) = ("cattail".into(), "x".into());
        s
    };
    let mut s = doc(false);
    s.replace_all();
    assert_eq!(s.alert.as_deref(), Some("2 occurrences were replaced."));
    assert_eq!((s.story.text().as_str(), s.rest.footnotes.len()), ("x\u{e000} x", 1));
    s.undo();
    assert_eq!((s.story.text().as_str(), s.rest.footnotes.len()), ("cat\u{e000}tail cattail", 1));
    s.find_next();
    assert_eq!((s.selection.start().offset, s.selection.end().offset), (0, 10));
    s.replace();
    assert_eq!((s.story.text().as_str(), s.rest.footnotes.len()), ("x\u{e000} cattail", 1));
    assert_eq!((s.selection.start().offset, s.selection.end().offset), (0, 1));
    let mut s = doc(true);
    s.replace_all();
    assert_eq!((s.story.text().as_str(), s.rest.headers.len()), ("x\u{e001} x", 2));
}

/// The styles of the document that a note comes to may be larger: the rows of a table in it follow, as those of
/// a table in the text do, and not only when the insertion point has been there.
#[test]
fn tables_in_notes_that_come_along() {
    let mut s = Session::new(Tens);
    s.type_text("text");
    s.insert_footnote();
    s.insert_table_with(1, 1, 2);
    s.type_text("a");
    s.show(ViewKind::Document);
    let source = s.document();
    let heights = |d: &Document| {
        let tables = d.footnotes[0].paragraphs.iter().filter_map(|p| p.table_before.as_deref());
        tables.map(crate::document::Table::height).collect::<Vec<_>>()
    };
    let before = heights(&source)[0];
    let larger = || {
        let mut s = Session::new(Tens);
        let table = s.rest.styles.0[usize::from(style::TABLE) - 1].as_mut().expect("a style");
        table.chars.size = 36;
        s
    };
    let mut here = larger();
    here.insert_document(source.clone());
    assert!(heights(&here.document())[0] > before + 20.0, "{:?} {before}", heights(&here.document()));
    // The same by the clipboard, from another document.
    let mut there = larger();
    s.key("alt+a").unwrap();
    s.copy();
    assert!(there.set_clipboard(&s.clipboard().unwrap()));
    there.paste();
    assert_eq!(heights(&there.document()), heights(&here.document()));
}

/// A picture dragged over the text shows its place where a click there puts the insertion point, on every page, in
/// a cell and in every view, and nothing changes before it is let go.
#[test]
fn what_is_dragged_shows_its_place() {
    let made = |kind| {
        let mut s = Session::new(Tens);
        s.type_text("Alpha bravo\rcharlie");
        s.insert_footnote();
        s.type_text("A note");
        s.show(ViewKind::Document);
        s.insert_header_footer(false);
        s.type_text("Head");
        s.show(ViewKind::Document);
        s.type_text("\r");
        s.insert_table_with(1, 3, 2);
        s.type_text("One two");
        s.retarget(Part::Body);
        s.caret(s.story.end());
        s.type_text(&"\rmore words ".repeat(60));
        s.show(kind);
        s
    };
    for kind in [ViewKind::Document, ViewKind::HeaderFooter, ViewKind::Footnotes] {
        let (still, mut clicked) = (made(kind), made(kind));
        let (selection, target) = (still.selection, still.target);
        let (mut places, mut cells) = (0, 0);
        for y in (0..1600).step_by(7) {
            for x in (0..612).step_by(29) {
                let (x, y) = (f64::from(x), f64::from(y));
                let before = clicked.view().caret;
                clicked.click_view(x, y, 1);
                clicked.release();
                let there = still.insertion_at(x, y);
                assert_eq!(clicked.view().caret, there.or(before), "{kind:?} at {x}, {y}");
                places += usize::from(there.is_some());
                cells += usize::from(there.is_some() && matches!(clicked.target, Part::Cell(..)));
            }
        }
        assert!(places > 3000 && (cells > 30) == (kind == ViewKind::Document), "{kind:?}: {places}, {cells}");
        assert_eq!((still.selection, still.target), (selection, target));
    }
}

/// Let go on a picture that is chosen it does not take the place of that.
#[test]
fn what_is_dropped_leaves_a_chosen_picture() {
    let mut s = Session::new(Tens);
    s.type_text("Alpha ");
    let picture = || Graphic::from_rgba(100, 50, &[0; 4 * 100 * 50], (100, 50)).unwrap();
    s.insert_graphic(picture());
    let caret = s.view().caret.unwrap();
    let inside = (caret.x - 50.0, caret.y + 20.0);
    s.click_view(inside.0, inside.1, 2);
    assert!(s.chosen_graphic().is_some());
    s.drop_at(inside.0 + 20.0, inside.1);
    assert!(s.chosen_graphic().is_none() && s.selection.is_empty());
    s.insert_graphic(picture());
    assert_eq!(s.document().body.text().matches(special::GRAPHIC).count(), 2);
}

/// Until T22 rows deleted beside a cell that reached into them left cells over others, or without a height. Such
/// a document opens with all its texts, and a cell without a height gets one as soon as the table is typed in.
#[test]
fn tables_with_cells_over_others_open() {
    let mut s = Session::new(Tens);
    s.type_text("above");
    s.insert_table_with(1, 2, 2);
    s.type_text("a");
    for text in ["b", "c", "d"] {
        s.key("Tab").unwrap();
        s.type_text(text);
    }
    let mut doc = s.document();
    let table = doc.body.paragraphs.iter_mut().find_map(|p| p.table_before.as_deref_mut()).unwrap();
    (table.cells[1].rect.top, table.cells[1].rect.bottom) = (42, 44);
    (table.cells[2].rect.top, table.cells[2].rect.bottom) = (10, 43);
    let rects = |s: &S| {
        let doc = s.document();
        let table = doc.body.paragraphs.iter().find_map(|p| p.table_before.as_deref()).unwrap();
        table.cells.iter().map(|c| (c.rect.top, c.rect.bottom)).collect::<Vec<_>>()
    };
    let mut s = Session::open(crate::wn::read(&crate::wn_write::write(&doc, &Tens)).unwrap(), Tens);
    assert_eq!(cells(&s.document().body), ["a", "b", "c", "d"]);
    assert_eq!(rects(&s), [(0, 22), (42, 44), (10, 43), (21, 43)]);
    let (x, y) = line_at(&s, "d");
    s.click_view(x + 1.0, y, 1);
    s.release();
    s.type_text("x");
    assert_eq!(rects(&s), [(0, 22), (42, 64), (10, 43), (21, 43)]);
    // Taken apart, it is whole again.
    s.table_to_text();
    assert!(s.document().body.text().contains('b'), "{:?}", s.document().body.text());
}

/// T22 mid, pair: the joined cell is worked on, its text selected, also when it is not the table's first.
#[test]
fn joined_cells_are_worked_on() {
    let mut s = Session::new(Tens);
    s.insert_table_with(1, 2, 2);
    s.type_text("a");
    for text in ["b", "c", "d"] {
        s.key("Tab").unwrap();
        s.type_text(text);
    }
    let (from, to) = (line_at(&s, "b"), line_at(&s, "d"));
    s.click_view(from.0 + 1.0, from.1, 1);
    s.extend_view(to.0 + 1.0, to.1);
    s.release();
    assert_eq!(s.chosen_cells(), 2);
    s.table_tool(7).unwrap();
    s.type_text("z");
    assert_eq!(cells(&s.document().body), ["a", "z", "c"]);
}

/// Before a marker or a reference is deleted, today's habits say what goes with it.
#[test]
fn what_goes_with_the_text_is_said() {
    let told = |s: &mut S| {
        keys(s, &["alt+a", "BackSpace"]);
        let told = s.alert.clone();
        keys(s, &["alt+period"]);
        told.unwrap()
    };
    let mut s = two_notes();
    assert_eq!(told(&mut s), DELETE_MARKER_ALERT);
    s.set_habits(Habits::Today);
    assert_eq!(told(&mut s), "This also deletes the 2 footnotes that belong to this text.");
    keys(&mut s, &["Right", "BackSpace"]);
    assert_eq!(s.alert.as_deref(), Some(FOOTNOTE_GOES));
    keys(&mut s, &["Return"]);
    assert_eq!((s.alert.clone(), s.document().footnotes.len()), (None, 1));
    s.insert_header_footer(false);
    s.show(ViewKind::Document);
    assert_eq!(told(&mut s), SEVERAL_GO);
    for (footer, goes) in [(false, HEADER_GOES), (true, FOOTER_GOES)] {
        let mut s = Session::new(Tens);
        s.set_habits(Habits::Today);
        s.type_text("Alpha");
        s.insert_header_footer(footer);
        s.show(ViewKind::Document);
        assert_eq!(told(&mut s), goes);
    }
}

/// Three clicks take the paragraph's mark along. In today's habits the next line's margin does not show as
/// selected, in the text, in a header and in a cell.
#[test]
fn a_selected_paragraph_ends_with_its_line() {
    let shown = |s: &S| s.view().highlight.iter().map(|r| r.y).collect::<Vec<_>>();
    let three = |s: &mut S| {
        let line =
            s.view().lines.iter().find(|l| l.pieces.iter().any(|p| p.text == "Alpha")).cloned().unwrap();
        s.click_view(line.pieces[0].x + 8.0, line.top + 5.0, 3);
        s.release();
    };
    let texts: [fn(&mut S); 3] =
        [|_| {}, |s| s.insert_header_footer(false), |s| s.insert_table_with(1, 2, 1)];
    for prepare in texts {
        let mut s = Session::new(Tens);
        prepare(&mut s);
        s.type_text("Alpha");
        s.key("Return").unwrap();
        s.type_text("Bravo");
        three(&mut s);
        let end = Position::new(s.selection.start().paragraph + 1, 0);
        assert_eq!((s.selection.end(), shown(&s).len()), (end, 2));
        s.set_habits(Habits::Today);
        assert_eq!((s.selection.end(), shown(&s).len()), (end, 1));
        // The line itself to the right edge, as before.
        let all = s.view().highlight[0];
        s.set_habits(Habits::WriteNow);
        assert_eq!(s.view().highlight[0], all);
    }
}

/// The notes have the same numbers in all views and on paper.
#[test]
fn notes_that_begin_with_0() {
    let rtf = b"{\\rtf1\\ansi\\ftnstart0 a{\\super\\chftn{\\footnote\\pard\\plain{\\super\\chftn} b}}\\par}";
    let doc = crate::rtf_read::read(rtf, &[], &Tens).expect("RTF");
    assert_eq!(doc.footnotes.len(), 1);
    let mut s = Session::open(doc, Tens);
    let first = |s: &S| {
        let view = s.view();
        let pieces = view.lines.iter().flat_map(|l| &l.pieces);
        let shown =
            pieces.map(|p| p.text.clone()).find(|t| t.chars().all(|c| c.is_ascii_digit()) && !t.is_empty());
        shown.expect("a number")
    };
    let in_text = first(&s);
    s.show(ViewKind::Footnotes);
    assert_eq!(first(&s), in_text);
}

/// A word that comes at once, dictated or from an input method, over a note's reference: all of it goes in after
/// Delete. WriteNow has the keys after the first one for the alert.
#[test]
fn a_word_typed_over_a_note() {
    for (habits, wanted) in [(Habits::Today, "AlpXYZ bravo"), (Habits::WriteNow, "AlpX bravo")] {
        let mut s = two_notes();
        s.set_habits(habits);
        let end = 5 + special::FOOTNOTE.len_utf8();
        s.select(Selection { anchor: Position::new(0, 3), active: Position::new(0, end), goal_x: None });
        s.type_text("XYZ");
        assert!(s.alert.is_some());
        s.key("Return").unwrap();
        assert_eq!(s.story.text().replace(special::FOOTNOTE, ""), wanted);
        assert_eq!(texts(&s.rest.footnotes), ["Second"]);
    }
}
