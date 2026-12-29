use super::*;
use crate::document::{Document, Paragraph, Story};
use crate::mac_roman;

/// A family, a flag, a skin tone, a sign made an emoji, a keycap, letters with accents of their own,
/// an old Hangul syllable, Devanagari, Thai.
const SEVERAL: [&str; 10] = [
    "👨\u{200d}👩\u{200d}👧",
    "🇳🇱",
    "👍🏽",
    "❤\u{fe0f}",
    "1\u{fe0f}\u{20e3}",
    "x\u{301}",
    "q\u{323}\u{307}",
    "\u{1112}\u{119e}\u{11ab}",
    "नि",
    "กำ",
];

/// The edges found by going forward, by going back and by asking are the same.
fn edges(text: &str) -> Vec<usize> {
    let mut forward = vec![0];
    while *forward.last().unwrap() < text.len() {
        forward.push(end(text, *forward.last().unwrap()));
    }
    let mut back = vec![text.len()];
    while *back.last().unwrap() > 0 {
        back.push(start(text, *back.last().unwrap()));
    }
    back.reverse();
    assert_eq!(forward, back, "{text:?}");
    let asked: Vec<usize> =
        (0..=text.len()).filter(|&i| text.is_char_boundary(i) && is_edge(text, i)).collect();
    assert_eq!(forward, asked, "{text:?}");
    let walked: Vec<usize> = std::iter::once(0).chain(clusters(text).map(|c| c.end)).collect();
    assert_eq!(forward, walked, "{text:?}");
    forward
}

#[test]
fn several_code_points_are_one() {
    for one in SEVERAL {
        assert_eq!(edges(one), [0, one.len()], "{one:?}");
        let text = format!("a{one}{one} b");
        assert_eq!(
            clusters(&text).map(|c| c.text()).collect::<Vec<_>>(),
            ["a", one, one, " ", "b"],
            "{one:?}"
        );
        for i in (0..one.len()).filter(|&i| one.is_char_boundary(i)) {
            assert_eq!(next_edge(one, i), if i == 0 { 0 } else { one.len() });
        }
    }
    // Three regional letters are a flag and a letter, whichever way one goes.
    assert_eq!(edges("🇳🇱🇧"), [0, 8, 12]);
    assert_eq!(edges(""), [0]);
}

/// Any two characters of Mac OS Roman, and anything beside a marker or behind a space, are apart.
#[test]
fn what_writenow_has_is_one_each() {
    let roman: Vec<char> =
        (0..=255u8).map(mac_roman::decode_byte).filter(|&c| c != '\r' && c != '\n').collect();
    for &a in &roman {
        for &b in &roman {
            assert!(is_edge(&format!("{a}{b}"), a.len_utf8()), "{a:?} {b:?}");
        }
    }
    for own in [special::FOOTNOTE, special::GRAPHIC, special::PAGE_NUMBER, special::field(3)] {
        for other in ["\u{301}", "\u{200d}", "👩", "\u{600}", "e", "🇳"] {
            assert_eq!(edges(&format!("{other}{own}{other}")).len(), 4, "{other:?}");
        }
    }
    assert_eq!(edges("a \u{301}b").len(), 5);
    assert_eq!(edges("\u{600} b").len(), 4);
}

/// Every text of up to four of these has the same edges both ways.
#[test]
fn both_ways() {
    let parts =
        ["a", " ", "\u{301}", "\u{200d}", "👩", "🇳", "\u{1112}", "\u{1161}", "\u{600}", "\u{e000}", "\t"];
    let n = parts.len();
    for k in 0..n.pow(4) {
        edges(&(0..4).map(|i| parts[k / n.pow(i) % n]).collect::<String>());
    }
}

#[test]
fn composing() {
    let cases = [
        ("cafe\u{301}", "café"),
        ("A\u{30a} n\u{303} c\u{327}", "Å ñ ç"),
        ("e\u{323}\u{302}", "ệ"),
        ("\u{1112}\u{1161}\u{11ab}", "한"),
        ("か\u{3099}", "が"),
        ("\u{2126}\u{212b}\u{212a}", "ΩÅK"),
        ("x\u{301}", "x\u{301}"),
        ("👨\u{200d}👩", "👨\u{200d}👩"),
    ];
    for (from, to) in cases {
        assert_eq!(compose(from), to);
        assert_eq!(compose(to), to, "once is enough");
    }
    let roman: String = (0..=255u8).map(mac_roman::decode_byte).collect();
    assert_eq!(compose(&roman), roman);
}

/// What is told at a look is what Unicode says.
#[test]
fn plain_characters_are_apart() {
    for c in ('\0'..=char::MAX).filter(|&c| plain(c)) {
        for text in [format!("{c}a"), format!("a{c}"), format!("{c}{c}")] {
            let edges = text.graphemes(true).count();
            assert!(edges == 2, "{text:?}");
        }
    }
}

mod editing {
    use super::SEVERAL;
    use crate::document::{Document, Position};
    use crate::format::CharFormat;
    use crate::layout::Metrics;
    use crate::navigate::{Layout, Selection};
    use crate::session::{Case, Session, StyleCommand};
    use crate::units::Twips;

    /// Every character ten points wide, however many it is for Unicode.
    struct Tens;

    impl Metrics for Tens {
        fn advance(&self, _: &CharFormat, _: char) -> f64 {
            10.0
        }
        fn cluster_advance(&self, _: &CharFormat, _: &str) -> f64 {
            10.0
        }
    }

    fn typed(text: &str) -> Session<Tens> {
        let mut s = Session::new(Tens);
        text.split('\r').enumerate().for_each(|(i, part)| {
            if i > 0 {
                s.key("Return").unwrap();
            }
            s.type_text(part);
        });
        s
    }

    fn text(s: &Session<Tens>) -> String {
        s.story.paragraphs.iter().map(|p| p.text()).collect::<Vec<_>>().join("\r")
    }

    fn select(s: &mut Session<Tens>, from: usize, to: usize) {
        s.selection =
            Selection { anchor: Position::new(0, from), active: Position::new(0, to), goal_x: None };
    }

    #[test]
    fn arrows_and_deleting_take_it_whole() {
        for one in SEVERAL {
            let whole = format!("a{one}b");
            let (before, after) = (1, 1 + one.len());
            let mut s = typed(&whole);
            for (key, at) in [("Left", after), ("Left", before), ("Right", after), ("Left", before)] {
                s.key(key).unwrap();
                assert_eq!((s.selection.anchor.offset, s.selection.active.offset), (at, at), "{one:?} {key}");
            }
            s.key("shift+Right").unwrap();
            assert_eq!((s.selection.anchor.offset, s.selection.active.offset), (before, after), "{one:?}");
            s.key("Left").unwrap();
            s.key("Delete").unwrap();
            assert_eq!(text(&s), "ab", "{one:?}");
            s.undo();
            assert_eq!(text(&s), whole);
            s.key("Right").unwrap();
            s.key("BackSpace").unwrap();
            assert_eq!(text(&s), "ab", "{one:?}");
            // Typing over it, and what goes before and behind it.
            s.undo();
            select(&mut s, before, after);
            s.type_text("c");
            assert_eq!(text(&s), "acb");
            s.undo();
            select(&mut s, after, after);
            s.type_text("d");
            assert_eq!(text(&s), format!("a{one}db"));
        }
    }

    #[test]
    fn clicks_and_lines() {
        for one in SEVERAL {
            let s = typed(&format!("a{one}b"));
            let layout = s.layout();
            let line = &layout.paragraphs[0][0];
            let places: Vec<usize> = line.edges.iter().map(|e| e.0).collect();
            assert_eq!(places, [0, 1, 1 + one.len(), 2 + one.len()], "{one:?}");
            assert_eq!(line.edges.get(2).1 - line.edges.get(1).1, 10.0, "{one:?}");
            // A line of them with no space in it is broken between them.
            let long = Document::from_text(&one.repeat(200), false);
            let layout = Layout::new(&long.body, &Tens, Twips(6000));
            assert!(layout.paragraphs[0].len() > 5);
            for line in layout.paragraphs[0].iter() {
                assert_eq!(line.edges.last().unwrap().0 % one.len(), 0, "{one:?}");
            }
        }
    }

    /// The format of a character is that of its beginning, whatever is done to a part of it.
    #[test]
    fn one_format() {
        let one = SEVERAL[0];
        let mut s = typed(&format!("a{one}b"));
        select(&mut s, 1, 1 + one.len());
        s.style(StyleCommand::Bold);
        let lengths =
            |s: &Session<Tens>| s.story.paragraphs[0].runs().iter().map(|r| r.len).collect::<Vec<_>>();
        assert_eq!(lengths(&s), [1, one.len(), 1]);
        // An accent before a letter goes on the bold one before it when what was between is deleted.
        let mut p = s.story.paragraphs[0].clone();
        p.insert(1 + one.len(), "-\u{301}\u{302}", &CharFormat::default());
        p.delete(1 + one.len()..2 + one.len());
        assert_eq!(p.runs().iter().map(|r| r.len).collect::<Vec<_>>(), [1, one.len() + 4, 1]);
        // Two halves of a flag that come together are one, in the first one's format.
        let mut s = typed("🇳-");
        s.style(StyleCommand::Bold);
        s.type_text("🇱x");
        select(&mut s, 4, 5);
        s.key("BackSpace").unwrap();
        assert_eq!((text(&s).as_str(), lengths(&s)), ("🇳🇱x", vec![8, 1]));
        assert_eq!(s.selection.active.offset, 8);
    }

    #[test]
    fn typed_accents() {
        let mut s = typed("cafe");
        s.style(StyleCommand::Bold);
        s.type_text("\u{301}");
        assert_eq!(text(&s), "café");
        assert_eq!(s.story.paragraphs[0].runs().len(), 1);
        s.type_text("s");
        assert!(s.story.paragraphs[0].format_after(5).bold);
        assert_eq!(text(&typed("Ame\u{301}lie, \u{1112}\u{1161}\u{11ab}")), "Amélie, 한");
    }

    #[test]
    fn words_case_and_count() {
        let mut s = typed("ne\u{308}e x\u{301}y👨\u{200d}👩\u{200d}👧 🇳🇱🇧🇪");
        assert_eq!(s.count(), typed("nëe xy! !!").count());
        s.key("alt+a").unwrap();
        s.change_case(Case::Upper);
        assert_eq!(text(&s), "NËE X\u{301}Y👨\u{200d}👩\u{200d}👧 🇳🇱🇧🇪");
        s.change_case(Case::Capitalize);
        select(&mut s, 5, 5);
        s.key("super+Right").unwrap();
        assert_eq!(s.selection.active.offset, 9, "a word goes on behind an accent");
    }

    #[test]
    fn finding() {
        let mut s = typed("x x\u{301} 👩 👨\u{200d}👩\u{200d}👧 👨\u{200d}👩 ❤\u{fe0f}");
        let mut found = |what: &str, exactly: bool| {
            (s.find.find_text, s.find.options.match_case) = (what.to_owned(), exactly);
            s.find.options.wrap_around = false;
            select(&mut s, 0, 0);
            let mut out = Vec::new();
            loop {
                s.find_next();
                if s.alert.take().is_some() {
                    return out;
                }
                let (from, to) = (s.selection.start().offset, s.selection.end().offset);
                out.push(s.story.paragraphs[0].text()[from..to].to_owned());
            }
        };
        assert_eq!(found("x", true), ["x"], "not a letter without its accent");
        assert_eq!(found("x\u{301}", true), ["x\u{301}"]);
        assert_eq!(found("x", false), ["x", "x\u{301}"]);
        assert_eq!(found("👩", false), ["👩"], "not one of a family");
        assert_eq!(found("👨\u{200d}👩", false), ["👨\u{200d}👩"], "nor the start of one");
        assert_eq!(found("❤", false), ["❤\u{fe0f}"]);
        assert!(found("\u{301}", false).is_empty());
    }

    /// Text from outside gets é for e and an accent, which Mac OS Roman has and WriteNow shows.
    #[test]
    fn text_from_outside() {
        assert_eq!(Document::from_text("cafe\u{301}", false).body.paragraphs[0].text(), "café");
        let mut s = Session::new(Tens);
        s.set_clipboard_text("re\u{301}sume\u{301}");
        s.key("alt+v").unwrap();
        assert_eq!(text(&s), "résumé");
    }
}

/// A document in which each accent that somebody typed apart is one with its letter, as in what is read from a file.
pub(crate) fn composed_in(mut doc: Document) -> Document {
    fn is_apart(story: &Story) -> bool {
        let is_in = |p: &Paragraph| {
            let mut cells = p.table_before.iter().flat_map(|table| &table.cells);
            compose(p.text()) != p.text() || cells.any(|cell| is_apart(&cell.story))
        };
        story.paragraphs.iter().any(is_in)
    }
    fn of(story: &mut Story) {
        if !is_apart(story) {
            return;
        }
        for p in &mut story.paragraphs {
            if let Some(table) = &mut p.table_before {
                table.cells.iter_mut().for_each(|cell| of(&mut cell.story));
            }
            let mut at = 0;
            while let Some(c) = p.text()[at..].chars().next() {
                let before = p.text()[..at].chars().next_back();
                let format = p.format_after(at).clone();
                match joined(before, c).zip(before).filter(|_| *p.format_at(at) == format) {
                    Some((both, before)) => {
                        at -= before.len_utf8();
                        p.delete(at..at + before.len_utf8() + c.len_utf8());
                        p.insert(at, &both.to_string(), &format);
                        at += both.len_utf8();
                    }
                    None => at += c.len_utf8(),
                }
            }
        }
    }
    let bands = doc.headers.iter_mut().chain(&mut doc.footers).chain(&mut doc.footnotes);
    bands.chain([&mut doc.body]).for_each(of);
    doc
}
