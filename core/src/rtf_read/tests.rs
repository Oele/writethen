use std::sync::Arc;

use super::*;
use crate::document::{CellRect, Position, Table};
use crate::graphic::Graphic;
use crate::rtf::{clip_to_rtf, clip_to_rtfd, to_rtf, to_rtf_with};
use crate::sections::tests::{bands_differ, with_header, without_bands};
use crate::session::{Habits, Session};
use crate::style::{StyleKind, StyleSheet};

/// Every character is half as wide as it is high, in whole pixels.
pub(crate) struct Even;

impl Metrics for Even {
    fn advance(&self, format: &CharFormat, _: char) -> f64 {
        f64::from(format.size / 2)
    }
}

/// The file without the spaces that the lines of the tests start with.
fn opened(rtf: &str) -> Document {
    let rtf: String = rtf.lines().map(str::trim_start).collect();
    read(rtf.as_bytes(), &[], &Even).expect("RTF")
}

/// A story's paragraphs, one a line.
fn lines(story: &Story) -> String {
    let lines: Vec<&str> = story.paragraphs.iter().map(|p| p.text()).collect();
    lines.join("\n")
}

/// The main text, a line for a paragraph.
fn text(rtf: &str) -> String {
    lines(&opened(rtf).body)
}

/// The first paragraph's stretches of text, each with what `of` says of its format.
fn runs<T>(rtf: &str, of: impl Fn(&CharFormat) -> T) -> Vec<(String, T)> {
    let doc = opened(rtf);
    let p = &doc.body.paragraphs[0];
    let mut at = 0;
    let runs = p.runs().iter().map(|r| {
        at += r.len;
        (p.text()[at - r.len..at].to_owned(), of(&r.format))
    });
    runs.collect()
}

fn run<T>(text: &str, said: T) -> (String, T) {
    (text.to_owned(), said)
}

#[test]
fn what_is_rtf() {
    assert!(is_rtf(b"{\\rtf1 a}") && is_rtf(b"\r\n {\\rtf a}") && is_rtf(b"\xef\xbb\xbf{\\rtf1 a}"));
    assert!(!is_rtf(b"{\\rt") && !is_rtf(b"") && !is_rtf(b"a {\\rtf1}"));
    assert!(read(b"text", &[], &Even).is_none());
    assert_eq!(text("{\\rtf1}"), "");
}

#[test]
fn characters() {
    // Windows' and the Mac's sets, a font's own, and Unicode with what older programs show.
    assert_eq!(text("{\\rtf1\\ansi caf\\'e9 \\'93q\\'94 \\'80}"), "café “q” €");
    assert_eq!(text("{\\rtf1\\mac caf\\'8e \\'d2q\\'d3}"), "café “q”");
    assert_eq!(text("{\\rtf1\\ansi{\\fonttbl{\\f0\\fcharset204 A;}{\\f1 B;}}\\'cf\\f1\\'cf}"), "ПÏ");
    assert_eq!(text("{\\rtf1 \\u8364?\\uc0\\u233 x\\uc3\\u233 {abc}d\\u233\\'41\\'42cd}"), "€éxéabcdéd");
    assert_eq!(text("{\\rtf1 \\u-10179?\\u-8704?.}"), "😀.");
    // Several bytes for a character: in a set of the file or of a font, with some written as letters, and in a font's name.
    assert_eq!(
        text("{\\rtf1\\ansi\\ansicpg932 a\\'82\\'a0b\\uc2\\u12354 \\'82\\'a0c\\'83e\\'b1}"),
        "aあbあcテｱ"
    );
    let rtf =
        "{\\rtf1{\\fonttbl{\\f0 A;}{\\f1\\fcharset134 \\'cb\\'ce\\'cc\\'e5;}}\\'d6\\f1\\'d6\\'d0\\f0\\'d6}";
    assert_eq!(text(rtf), "Ö中Ö");
    assert_eq!(runs(rtf, |f| f.font.to_string())[1].1, "宋体");
    assert_eq!(text("{\\rtf1\\ansicpg65001 \\'c3\\'a9\\'f0\\'9f\\'91\\'8d}"), "é👍");
    // A character without its end.
    assert_eq!(text("{\\rtf1\\ansicpg936 \\'d6 a\\'d6}"), "\u{fffd} a");
    assert_eq!(text("{\\rtf1 a\\~b\\-c\\_d\\{\\}\\\\\\tab e\\emdash\\bullet}"), "a\u{a0}b\u{ad}c-d{}\\\te—•");
    assert_eq!(text("{\\rtf0\\mac c\\_d}"), "c–d");
    assert_eq!(text("{\\rtf1 a\\par b\\\rc\\line d\\par}"), "a\nb\nc\nd");
    assert_eq!(text("{\\rtf1 a\\uc0\\u8232 b\\par}"), "a\nb");
}

#[test]
fn signs() {
    let font = |rtf: &str| {
        let fonts =
            "{\\rtf1\\ansi{\\fonttbl{\\f0 Times;}{\\f1\\fcharset2 Symbol;}{\\f2\\fcharset2 Wingdings;}}";
        runs(&format!("{fonts}{rtf}}}"), |f| f.font.to_string())
    };
    let symbol = |s| vec![run(s, "Symbol".to_owned())];
    // As a code, as Word has it in Unicode, and as the sign itself in a font with letters.
    assert_eq!(font("\\f1 a\\'62\\'a3"), symbol("ab£"));
    assert_eq!(font("\\f1\\u61537?\\u-3998?"), symbol("ab"));
    assert_eq!(font("\\u61537?"), symbol("a"));
    assert_eq!(
        font("\\u945?\\u8800?\\u8594?"),
        [run("a", "Symbol".to_owned()), run("≠", "Times".to_owned()), run("Æ", "Symbol".to_owned())]
    );
    assert_eq!(
        font("{\\field{\\*\\fldinst SYMBOL 97 \\\\f \"Symbol\" \\\\s 12}{\\fldrslt\\f1 a}}"),
        symbol("aa")
    );
    // What stands before the items of a list.
    assert_eq!(
        font("\\f2\\'6e\\u61692?\\'4a\\'ff \\f0 x"),
        [run("n4", "Zapf Dingbats".to_owned()), run("☺• x", "Times".to_owned())]
    );
    // The menus' signs are Chicago's.
    let rtf = "{\\rtf1{\\fonttbl{\\f0 Chicago;}{\\f1 Times;}}\\u8984?Q\\f1\\u8984?\\u10003?}";
    let [chicago, times, dingbats] = ["Chicago", "Times", "Zapf Dingbats"].map(str::to_owned);
    assert_eq!(
        runs(rtf, |f| f.font.to_string()),
        [run("\u{11}Q", chicago.clone()), run("⌘", times), run("3", dingbats)]
    );
    // Other programs get the sign, and a document keeps its codes.
    let doc = opened(rtf);
    let written = to_rtf(&doc, &Even);
    assert!(written.contains("\\u8984\\'11Q"), "{written}");
    let mut doc = Document::from_text("\u{11}\u{14}\u{3}", false);
    let whole = |f: &CharFormat| CharFormat { font: chicago.as_str().into(), ..f.clone() };
    doc.body.paragraphs[0].change_format(0..3, whole);
    assert_eq!(text(&to_rtf(&doc, &Even)), "\u{11}\u{14}\u{3}");
}

/// WordPerfect's own fonts have its quotation marks and signs, and it writes some words in ways of its own.
#[test]
fn word_perfect() {
    let font = |rtf: &str| {
        let fonts =
            "{\\rtf1\\ansi{\\fonttbl{\\f0 Courier;}{\\f1 Times;}{\\f2\\fcharset2 WP TypographicSymbols;}
            {\\f3 WP TypographicSymbols;}{\\f4\\fcharset2 WP MathA;}{\\f5\\fcharset2 Arial Special;}}\\f1 ";
        runs(&format!("{fonts}{rtf}}}"), |f| f.font.to_string())
    };
    let times = |s: &str| vec![run(s, "Times".to_owned())];
    assert_eq!(font("it{\\f2 =}s {\\f2 A}a{\\f2 @}{\\f3\\u-4029?}b"), times("it’s “a”—b"));
    assert_eq!(
        font("it{\\field{\\*\\fldinst SYMBOL 61 \\\\f \"WP TypographicSymbols\"}{\\fldrslt\\f2}}s"),
        times("it’s")
    );
    assert_eq!(font("20{\\f4 E}F, 4 {\\f4 F}g"), times("20°F, 4 µg"));
    // One of letters, whatever it is said to be.
    assert_eq!(font("\\f5 ab"), [run("ab", "Arial Special".to_owned())]);
    assert_eq!(text("{\\rtf1{\\pntext\\pard 1.\tab}a \\*\\cs1 b{\\plain \\*\\cs2\\b c}}"), "1.\ta bc");
}

/// What a reader sees as one character though it is several, some of them signs that have a font of
/// their own by themselves.
#[test]
fn several_that_are_one() {
    let font = |text: &str| {
        let codes: String = text.encode_utf16().map(|u| format!("\\u{}?", u as i16)).collect();
        runs(&format!("{{\\rtf1{{\\fonttbl{{\\f0 Times;}}}}{codes}}}"), |f| f.font.to_string())
    };
    let times = |s: &str| vec![run(s, "Times".to_owned())];
    // Composed, in one run or two, and on a letter that alone is one of Symbol.
    assert_eq!(font("cafe\u{301}"), times("café"));
    assert_eq!(text("{\\rtf1 e{\\b\\u769?}x}"), "e\u{301}x", "in two formats they stay two");
    assert_eq!(font("α\u{301}"), times("ά"));
    for same in [
        "👨\u{200d}👩\u{200d}👧",
        "👩\u{200d}✈\u{fe0f}",
        "❤\u{fe0f}\u{200d}🔥",
        "✌🏽",
        "✈\u{fe0f}",
        "नि",
        "ক\u{200d}",
    ] {
        assert_eq!(font(same), times(same));
    }
    assert_eq!(font("✈"), [run("(", "Zapf Dingbats".to_owned())]);
    assert_eq!(font("a\u{200d}b"), times("ab"));
}

#[test]
fn looks() {
    let look = |rtf: &str| {
        runs(&format!("{{\\rtf1 {rtf}}}"), |f| {
            let on = [f.bold, f.italic, f.outline, f.shadow, f.strike, f.condense, f.extend];
            let on: String = "biosSce".chars().zip(on).filter(|(_, on)| *on).map(|(c, _)| c).collect();
            (on, f.size, f.vertical.shift())
        })
    };
    let said = |s: &str, size, up| (s.to_owned(), size, up);
    assert_eq!(
        look("a{\\b b\\i c}\\b0 d"),
        [
            run("a", said("", 12, 0)),
            run("b", said("b", 12, 0)),
            run("c", said("bi", 12, 0)),
            run("d", said("", 12, 0))
        ]
    );
    assert_eq!(
        look("\\strike\\outl\\shad\\fs25 a\\plain\\expndtw-20 b\\expnd4 c"),
        [run("a", said("osS", 12, 0)), run("b", said("c", 12, 0)), run("c", said("e", 12, 0))]
    );
    // Raised by so much, or as the Style menu does it.
    assert_eq!(
        look("\\up8 a\\up0\\dn5 b\\dn0{\\super c}{\\sub d}{\\super\\nosupersub e}"),
        [
            run("a", said("", 12, 4)),
            run("b", said("", 12, -2)),
            run("c", said("", 12, 4)),
            run("d", said("", 12, -4)),
            run("e", said("", 12, 0))
        ]
    );
    assert_eq!(
        look("{\\caps ab}{\\scaps Cd}\\fs48\\scaps e"),
        [run("ABC", said("", 12, 0)), run("D", said("", 10, 0)), run("E", said("", 18, 0))]
    );
    assert_eq!(
        runs("{\\rtf1\\ul a\\uldb b\\ulth c\\uldash d\\uld e\\ulnone\\v f\\v0 g}", |f| f.underline),
        [
            run("a", Underline::Single),
            run("b", Underline::Double),
            run("c", Underline::Thick),
            run("d", Underline::Dashed),
            run("ef", Underline::Dotted),
            run("g", Underline::None)
        ]
    );
    let red = Rgb { red: 0xffff, green: 0, blue: 0 };
    let colors = "{\\rtf1{\\colortbl;\\red255\\green0\\blue0;}\\cf1 a\\cf0 b\\cf9 c}";
    assert_eq!(runs(colors, |f| f.color), [run("a", red), run("bc", Rgb::BLACK)]);
}

#[test]
fn font_names() {
    let of = |name: &str| {
        let (name, bold, italic) = family(name);
        format!("{name}{}{}", if bold { " B" } else { "" }, if italic { " I" } else { "" })
    };
    assert_eq!(of("Helvetica-BoldOblique"), "Helvetica B I");
    assert_eq!(of("TimesNewRomanPS-ItalicMT"), "Times New Roman I");
    assert_eq!(of("TimesNewRomanPSMT"), "Times New Roman");
    assert_eq!(of("Times-Roman"), "Times");
    assert_eq!(of("Semi-Condensed"), "Semi-Condensed");
    assert_eq!(of("Franklin Gothic-Bold"), "Franklin Gothic-Bold");
    // Word names a font with an alphabet that it is used for.
    let cyrillic = "{\\rtf1{\\fonttbl{\\f0\\fcharset204 Arial Cyr;}{\\f1\\fcharset0 Arial Cyr;}}a\\f1 b}";
    assert_eq!(
        runs(cyrillic, |f| f.font.to_string()).into_iter().map(|r| r.1).collect::<Vec<_>>(),
        ["Arial", "Arial Cyr"]
    );
}

#[test]
fn rulers() {
    let doc = opened(
        "{\\rtf1\\margl1440\\margr1440\\deftab1440\\li720\\fi-360\\ri360\\qc\\sl-300 a\\par
        \\pard\\tqr\\tldot\\tx7200\\sl480\\slmult1 b\\tab c\\par\\pard\\sl259\\slmult1\\fs22 d\\par}",
    );
    let [a, b, c] = [0, 1, 2].map(|i| &doc.body.paragraphs[i]);
    assert_eq!((a.format.left_margin, a.format.first_line), (Twips(2160), Twips(1800)));
    assert_eq!((a.format.right_margin, a.format.alignment), (Twips(1800), Alignment::Center));
    assert_eq!(a.format.line_spacing, LineSpacing::Fixed(Twips(300)));
    // Its own stop, with the leader at the tab, and the others at every inch.
    let tabs: Vec<(i32, TabKind)> = b.format.tabs.iter().map(|t| (t.position.0, t.kind)).collect();
    assert_eq!(tabs, [(8640, TabKind::Right), (10080, TabKind::Left)]);
    assert_eq!(b.leader_at(1), Some('.'));
    // Twice a line of 12 points on 3, and a little more than one of 11.
    assert_eq!(b.format.line_spacing, LineSpacing::Flexible(Twips(600)));
    assert_eq!(c.format.line_spacing, LineSpacing::Flexible(Twips(300)));
}

#[test]
fn breaks_and_kept_paragraphs() {
    let doc = opened(
        "{\\rtf1 a\\par\\page b\\page\\par\\pard\\keepn c\\par\\pard d\\par\\pard\\pagebb\\keep e\\par
        \\pard\\sect\\sectd\\sbkcol f\\sect\\sectd\\sbknone g}",
    );
    let said = doc.body.paragraphs.iter().map(|p| format!("{:?} {} {}", p.break_before, p.keep, p.text()));
    assert_eq!(
        said.collect::<Vec<_>>(),
        [
            "None false a",
            "Page false b",
            "Page false ",
            "None true c",
            "None true d",
            "Page true e",
            "Column false f",
            "None false g"
        ]
    );
}

#[test]
fn styles() {
    let doc = opened(
        "{\\rtf1{\\fonttbl{\\f0 Times;}}{\\stylesheet{\\f0\\fs20 Normal;}
        {\\s3\\qc\\b\\fs36\\sbasedon0\\snext0 heading 1;}{\\s4\\sbasedon3\\qc\\fs36\\i sub;}{\\s5 footer;}
        {\\*\\cs10 Default Paragraph Font;}{\\*\\cs11\\additive\\i\\sbasedon10 Emphasis;}}
        \\s3\\qc\\b\\fs36 a\\par\\pard\\plain\\fs20 b {\\cs11\\i c}\\par}",
    );
    let sheet = &doc.styles;
    assert_eq!(sheet.get(style::BODY).map(|s| (&*s.chars.font, s.chars.size)), Some(("Times", 10)));
    let named = |name: &str| {
        let n = sheet.numbers().find(|&n| sheet.get(n).is_some_and(|s| s.name == name)).expect(name);
        (n, sheet.get(n).unwrap())
    };
    let ((heading, h), (_, sub), (emphasis, e)) = (named("heading 1"), named("sub"), named("Emphasis"));
    assert_eq!((h.based_on, h.next, h.chars.bold, h.para_sets), (style::BODY, 1, true, 0x100));
    assert_eq!((sub.based_on, sub.char_sets), (heading, style::affects::STYLE));
    assert!(e.kind == StyleKind::Character && e.transparent() && e.char_defines == style::affects::STYLE);
    assert!(sheet.0.iter().flatten().all(|s| s.name != "footer" && s.name != "Default Paragraph Font"));
    let [a, b] = [0, 1].map(|i| &doc.body.paragraphs[i]);
    assert_eq!((a.format.style, b.format.style), (heading, 0));
    assert_eq!(b.runs()[1].format.style, emphasis);
}

/// Styles based on each other in a ring keep their looks, one of them based on what a style that names
/// none is based on.
#[test]
fn a_ring_of_styles() {
    let doc = opened(
        "{\\rtf1{\\fonttbl{\\f0 A;}}{\\stylesheet{\\s0\\fs24 Normal;}{\\s1\\sbasedon2\\fs36 one;}
        {\\s2\\sbasedon3\\b two;}{\\s3\\sbasedon1\\i three;}{\\s4\\sbasedon4 four;}
        {\\*\\cs5\\sbasedon6\\b five;}{\\*\\cs6\\sbasedon5\\i six;}}
        \\pard\\plain\\s1 a\\par\\pard\\plain\\s4 b{\\cs5 c}{\\cs6 d}\\par}",
    );
    let sheet = &doc.styles;
    let named = |name: &str| {
        let n = sheet.numbers().find(|&n| sheet.get(n).is_some_and(|s| s.name == name)).expect(name);
        (n, sheet.get(n).unwrap().based_on)
    };
    let [(one, a), (two, b), (three, c), (_, d)] = ["one", "two", "three", "four"].map(named);
    assert_eq!([a, b, c, d], [two, three, style::BODY, style::BODY]);
    let ((_, e), (six, f)) = (named("five"), named("six"));
    assert_eq!([e, f], [six, 0]);
    assert_eq!(sheet.paragraph_menu().len(), 9);
    assert_eq!(one, doc.body.paragraphs[0].format.style);
}

/// LibreOffice leaves out what a style's base says, also in the text.
#[test]
fn styles_of_libre_office() {
    let doc = opened(
        "{\\rtf1{\\fonttbl{\\f0 A;}{\\f1 B;}}{\\stylesheet{\\s0\\f0\\fs24 Normal;}{\\s1\\sbasedon0\\f1 Heading;}
        {\\s2\\sbasedon1\\fs36\\b heading 1;}{\\s3\\sbasedon3 round;}}{\\*\\generator LibreOffice/25;}
        \\pard\\plain \\s2\\fs36\\b a\\par\\pard\\plain\\s3 b\\par}",
    );
    let f = &doc.body.paragraphs[0].runs()[0].format;
    assert_eq!((&*f.font, f.size, f.bold), ("B", 18, true));
    assert_eq!(doc.body.paragraphs[1].text(), "b");
}

#[test]
fn notes_headers_and_fields() {
    let doc = opened(
        "{\\rtf1\\facingp\\headery700{\\headerl L}{\\headerr R \\chpgn}{\\footer F\\par}a{\\up6\\chftn}
        {\\footnote\\pard{\\up6\\chftn} note}{\\field{\\*\\fldinst PAGE}{\\fldrslt 7}}
        {\\field{\\*\\fldinst DATE \\\\@ \"d MMMM\"}{\\fldrslt 1 May}}{\\field{\\*\\fldinst HYPERLINK x}{\\fldrslt b}}}",
    );
    assert_eq!(lines(&doc.body), "\u{e001}\u{e001}\u{e002}a\u{e000}\u{e010}\u{e011}b");
    assert_eq!(lines(&doc.footnotes[0]), "\u{e013} note");
    assert_eq!(doc.header_pages, [Pages::Both, Pages::Even, Pages::Odd]);
    // Empty lines keep the text from the paper's edge (RT2 bands).
    let bands = [&doc.headers[2], &doc.footers[1]].map(lines);
    assert_eq!(bands, ["\n\nR \u{e010}", "F\n\n"]);
    let reference = doc.body.paragraphs[0].runs().iter().find(|r| r.format.vertical.shift() == 3);
    assert_eq!(reference.map(|r| r.len), Some(3));
}

/// The text of a drawn box stands behind the paragraph that it hangs on, once, whichever way it is written.
#[test]
fn text_boxes() {
    let word_6 = |inside: &str| format!("{{\\*\\do\\dobxpage\\dptxbx{{\\dptxbxtext {inside}}}\\dpx1}}");
    let shape = |inside: &str| {
        format!(
            "{{\\shp{{\\*\\shpinst\\shpleft1{{\\sp{{\\sn shapeType}}{{\\sv 202}}}}{{\\shptxt {inside}}}}}
            {{\\shprslt{}}}}}",
            word_6(inside)
        )
    };
    let inside = "\\pard\\qc in {\\b box}\\par\\pard two\\par ";
    let group = |inside: &str| format!("{{\\shpgrp{{\\*\\shpinst{}}}}}", shape(inside));
    for boxed in [shape(inside), word_6(inside), group(inside)] {
        let doc = opened(&format!("{{\\rtf1\\ql a{boxed}b\\par c}}"));
        assert_eq!(lines(&doc.body), "ab\nin box\ntwo\nc");
        let alignments: Vec<_> = doc.body.paragraphs.iter().map(|p| p.format.alignment).collect();
        use Alignment::{Center, Left};
        assert_eq!(alignments, [Left, Center, Left, Left]);
    }
    // Where there is no paragraph after it, before a break, in a cell and in a header; one without text is none.
    let boxed = shape("x");
    assert_eq!(text(&format!("{{\\rtf1 {boxed}}}")), "\nx");
    assert_eq!(text(&format!("{{\\rtf1 {boxed}\\page a}}")), "\nx\na");
    assert_eq!(text(&format!("{{\\rtf1 a{}b}}", shape("\\par"))), "ab");
    let doc =
        opened(&format!("{{\\rtf1{{\\header h{boxed}}}\\trowd\\cellx3000\\intbl a{boxed}\\cell\\row b}}"));
    assert_eq!(lines(&doc.headers[1]).trim(), "h\nx");
    assert_eq!(cells(&doc)[0].1, "\u{e001}a\nx");
}

/// What Word keeps for itself is no text, also when the sign that says so has been lost.
#[test]
fn not_text() {
    for word in ["themedata 504b", "colorschememapping 3c3f", "datastore 0105", "list{\\listname ;}"] {
        assert_eq!(text(&format!("{{\\rtf1 a{{\\*\\{word}}}{{\\{word}}}b}}")), "ab", "{word}");
    }
    let styles = "{\\latentstyles\\lsdstimax376{\\lsdlockedexcept \\lsdqformat1 Normal;}}";
    assert_eq!(text(&format!("{{\\rtf1 a{styles}b}}")), "ab");
}

/// White text that stood on a dark paragraph can be read here, as in a .docx.
#[test]
fn light_text() {
    let doc = opened(
        "{\\rtf1{\\colortbl;\\red255\\green255\\blue255;\\red128\\green0\\blue0;}\\cbpat2\\cf1 a\\par
        \\trowd\\cellx900\\clcbpat2\\cellx1900\\pard\\intbl b\\cell c\\cell\\row}",
    );
    let color = |story: &Story| story.paragraphs[0].format_at(0).color;
    let cells = &doc.body.paragraphs[1].table_before.as_ref().unwrap().cells;
    assert_eq!([color(&doc.body), color(&cells[0].story)], [Rgb::BLACK; 2]);
    assert_eq!(color(&cells[1].story), Rgb::WHITE);
}

/// Tracked changes are read as if they were accepted, as those of a .docx.
#[test]
fn tracked_changes() {
    let rtf =
        "{\\rtf1 one{\\deleted\\revauthdel1  two\\par three\\tab}{\\revised  four}\\par{\\deleted0 five}}";
    assert_eq!(text(rtf), "one four\nfive");
}

/// Without `\\facingp` there are no left and right pages, and what they would have is not text either.
#[test]
fn headers_of_left_pages() {
    let rtf = "{\\rtf1{\\headerl left}{\\footerl left}{\\header all}a}";
    let doc = opened(rtf);
    assert_eq!((lines(&doc.body), doc.headers.len(), doc.footers.len()), ("\u{e001}a".into(), 2, 1));
    assert_eq!(lines(&opened(&rtf.replace("rtf1", "rtf1\\facingp")).headers[1]).trim(), "left");
}

/// A file of Word says nothing about margins that are as usual. One of WriteNow never has them, and there the text of a
/// header says how high it is (RT2 X1-date).
#[test]
fn margins_that_are_not_there() {
    let rooms = |rtf: &str| {
        let paper = opened(rtf).paper;
        (paper.header.0, paper.footer.0, paper.fixed_bands)
    };
    assert_eq!(rooms("{\\rtf1 a}"), rooms("{\\rtf1\\margt1440\\margb1440 a}"));
    assert_eq!(rooms("{\\rtf1\\margt2000 a}"), (1700, 1140, true));
    assert_eq!(rooms("{\\rtf1\\margb2000\\margt0 a}"), (400, 1700, true));
    assert_eq!(rooms("{\\rtf0\\mac a}"), (1220, 1220, false));
}

/// Word draws the boxes of a form itself, so that their field shows nothing.
#[test]
fn boxes_of_a_form() {
    let field = |form: &str| {
        format!(
            "{{\\field{{\\*\\fldinst{{\\b\\fs30 FORMCHECKBOX }}{{{{\\*\\datafield 00}}{form}}}}}{{\\fldrslt }}}}"
        )
    };
    let ticked = field("{\\*\\formfield{\\fftype1\\ffres25{\\*\\ffname A}\\ffdefres1}}");
    let not = field("{\\*\\formfield{\\fftype1\\ffres0\\ffdefres1}}");
    let runs = runs(&format!("{{\\rtf1 {ticked} yes{not} no{}}}", field("")), |f| (f.bold, f.size));
    let (box_of, plain) = ((true, 15), (false, 12));
    let all = [("☒", box_of), (" yes", plain), ("☐", box_of), (" no", plain), ("☐", box_of)];
    assert_eq!(runs, all.map(|(s, f)| (s.to_owned(), f)));
}

/// Word 2007 has a formula in groups, and a picture of it for older programs.
#[test]
fn formulas() {
    let of = |inside: &str| {
        text(&format!(
            "{{\\rtf1 a {{\\mmath{{\\*\\moMath{inside}}}{{\\mmathPict{{\\pict\\pngblip 01}}x}}}} b}}"
        ))
    };
    let run = |text: &str| format!("{{\\mr\\mscr0\\msty2 {{\\f3\\i {text}}}}}");
    let settings = "{\\mctrlPr\\i\\f3 }";
    assert_eq!(of(&(run("E=m") + &run("\\u178?"))), "a E=m² b");
    let (top, low) = (run("a+b"), run("2"));
    assert_eq!(of(&format!("{{\\mf{{\\mfPr{settings}}}{{\\mnum{top}}}{{\\mden{low}}}}}")), "a (a+b)/2 b");
    let sum = format!(
        "{{\\mnary{{\\mnaryPr{{\\mchr \\u8721?}}{{\\mlimLoc undOvr}}{settings}}}{{\\msub{low}}}{{\\msup}}"
    );
    assert_eq!(of(&format!("{sum}{{\\me{top}}}}}")), "a ∑_2 a+b b");
    assert_eq!(
        text(&format!(
            "{{\\rtf1{{\\mmath{{\\*\\moMathPara{{\\moMathParaPr{{\\mjc left}}}}{{\\*\\moMath{low}}}}}}}}}"
        )),
        "2"
    );
}

/// A note's number that was pasted into the text, or a header, stays one, also beside a reference.
#[test]
fn a_note_number_in_the_text() {
    let doc = opened(
        "{\\rtf1{\\header \\chftn h}\\chftn a\\chftn {\\chftn}{\\footnote \\chftn n}\\chftn\\par b\\chftn}",
    );
    assert_eq!(lines(&doc.body), "\u{e001}\u{e013}a\u{e013}\u{e000}\u{e013}\nb\u{e013}");
    assert_eq!(
        (lines(&doc.headers[1]).trim(), lines(&doc.footnotes[0]).as_str()),
        ("\u{e013}h", "\u{e013}n")
    );
}

#[test]
fn a_title_page() {
    let many = "\\par ".repeat(60);
    let doc = opened(&format!("{{\\rtf1\\titlepg{{\\header H}}{{\\headerf T}}a{many}b}}"));
    // The first page's header applies at once, the other from the line the second page starts with.
    let at: Vec<usize> = (0..61).filter(|&i| doc.body.paragraphs[i].text().contains('\u{e001}')).collect();
    assert_eq!((at.len(), at[0], lines(&doc.headers[1]).trim()), (2, 0, "T"));
    let pages = crate::print::print(&doc, &Even);
    assert_eq!(pages[1].lines.iter().find(|l| l.part == crate::print::Part::Body).unwrap().paragraph, at[1]);
    // Of one page only the title's shows.
    assert_eq!(opened("{\\rtf1\\titlepg{\\header H}{\\headerf T}a}").headers.len(), 2);

    // Also where the second page starts in a paragraph, whatever is around its first character.
    let mut starts = std::collections::BTreeSet::new();
    for between in ["\\tab ", " \\tab ", "\\tab  ", " ", "  ", "\\~", "-", ""] {
        for letters in 1..=24 {
            let many = format!("{}{between}", "x".repeat(letters)).repeat(9000 / (letters + 1));
            let doc = opened(&format!("{{\\rtf1\\titlepg{{\\header H}}{{\\headerf T}}{many}}}"));
            let pages = crate::print::bands(&doc, &Even);
            let as_wanted = pages.len() > 1 && pages[0] == [1, 0] && pages[1..].iter().all(|p| *p == [2, 0]);
            assert!(as_wanted, "{letters} letters and {between:?}: {pages:?}");
            let text = doc.body.paragraphs[0].text();
            let marker = text.rfind(special::HEADER).unwrap();
            let around = [text[..marker].chars().last(), text[marker..].chars().nth(1)];
            starts.insert(around.map(|c| c.unwrap().to_string()));
        }
    }
    let after_a_tab = |around: &[String; 2]| around[0] == "\t" || around[1] == "\t";
    assert!(starts.iter().any(after_a_tab) && starts.iter().any(|around| around[0] == " "), "{starts:?}");
}

#[test]
fn the_page() {
    let doc =
        opened("{\\rtf1\\paperw11906\\paperh16838\\margl1440\\margr1440\\margt1440\\margb1300\\pgnstart5 a}");
    let paper = doc.paper;
    assert_eq!((paper.width, paper.height), (Twips(11900), Twips(16840)));
    assert_eq!((paper.header, paper.footer, paper.fixed_bands), (Twips(1140), Twips(1000), true));
    assert_eq!(doc.numbering.first_page, 5);
    // The margins of a page with columns are at its binding, but for half the room between two.
    let doc = opened("{\\rtf1\\sectd\\cols2\\colsx360 a}");
    let paper = doc.paper;
    assert_eq!((paper.columns, paper.width, paper.binding), (2, Twips(9000), [Twips(1620); 2]));
    assert_eq!(doc.body.paragraphs[0].format.left_margin, Twips(180));
}

/// Every cell of the first table: its rectangle and its text.
fn cells(doc: &Document) -> Vec<(CellRect, String)> {
    let table = doc.body.paragraphs.iter().find_map(|p| p.table_before.as_deref()).expect("a table");
    table.cells.iter().map(|c| (c.rect, lines(&c.story))).collect()
}

#[test]
fn tables() {
    let doc = opened(
        "{\\rtf1 a\\par\\trowd\\trleft-100\\clmgf\\cellx900\\clmrg\\cellx1900\\cellx2900
        \\pard\\intbl b\\cell\\cell c\\par d\\cell\\row
        \\trowd\\trleft-100\\trrh400\\clvmgf\\clbrdrb\\brdrdb\\cellx900\\clcbpat1\\cellx1900\\cellx2900
        \\pard\\intbl e\\cell f\\cell g\\cell\\row
        \\trowd\\trleft-100\\clvmrg\\cellx900\\clbrdrl\\brdrs\\brdrw40\\cellx1900\\cellx2900
        \\pard\\intbl\\cell h\\cell i\\cell\\row\\pard j}",
    );
    assert_eq!(lines(&doc.body), "a\nj");
    let rect = |top, left, bottom, right| CellRect { top, left, bottom, right };
    // A line is 15 points high, and 7 round it.
    assert_eq!(
        cells(&doc),
        [
            (rect(0, 0, 36, 101), "b".to_owned()),
            (rect(0, 100, 36, 151), "c\nd".to_owned()),
            (rect(35, 0, 76, 51), "e".to_owned()),
            (rect(35, 50, 56, 101), "f".to_owned()),
            (rect(35, 100, 56, 151), "g".to_owned()),
            (rect(55, 50, 76, 101), "h".to_owned()),
            (rect(55, 100, 76, 151), "i".to_owned())
        ]
    );
    // Tables of a file that says nothing of its cells, or too little.
    assert_eq!(cells(&opened("{\\rtf1\\intbl a\\cell b\\cell\\row}")).len(), 2);
    assert_eq!(cells(&opened("{\\rtf1\\trowd\\cellx900\\intbl a\\cell b\\cell c\\row\\pard x}")).len(), 3);
    // One in a header or a note is text.
    let doc = opened("{\\rtf1{\\header\\trowd\\cellx900\\intbl a\\cell\\row\\pard b}c}");
    assert_eq!(lines(&doc.headers[1]).trim(), "a\nb");
}

/// A marker that comes at the start of a page may take a cell's last word to the next line.
#[test]
fn a_marker_in_the_first_cell_of_a_page() {
    for width in (200..1200).step_by(20) {
        let doc = opened(&format!(
            "{{\\rtf1\\titlepg{{\\header H}}{{\\headerf T}}a\\page
            \\trowd\\cellx{width}\\cellx4000\\pard\\intbl a bc def\\cell g\\cell\\row\\pard h}}"
        ));
        let table = doc.body.paragraphs.iter().find_map(|p| p.table_before.as_deref()).expect("the table");
        assert!(table.cells[0].story.text().contains(special::HEADER), "{width}");
        let mut again = table.clone();
        crate::table::refit(&mut again, &Even, &[]);
        assert_eq!(table.rect, again.rect, "{width}");
    }
}

/// Where a table stands: its left edge in points from the paper's, and its ruler's alignment.
#[test]
fn places_of_tables() {
    let place = |words: &str| {
        let doc =
            opened(&format!("{{\\rtf1\\margl1440\\trowd{words}\\cellx4000\\intbl a\\cell\\row\\pard b}}"));
        let table = doc.body.paragraphs.iter().find_map(|p| p.table_before.as_deref()).expect("a table");
        let column = doc.paper.column_width().as_points();
        (table.left(column), f64::from(table.rect.right), table.ruler.alignment)
    };
    assert_eq!(place(""), (72.0, 201.0, Alignment::Left));
    assert_eq!(place("\\trleft-108"), (72.0, 206.0, Alignment::Left));
    assert_eq!(place("\\trql\\trleft720"), (108.0, 165.0, Alignment::Left));
    let (left, wide, _) = place("\\trleft-9000");
    assert_eq!((left, wide <= 468.0), (72.0, true));
    // The paper is 612 points wide and the text 450.
    let (left, wide, alignment) = place("\\trqc\\trleft300");
    assert_eq!((left, alignment), (72.0 + ((450.0 - wide) / 2.0_f64).floor(), Alignment::Center));
    let (left, wide, alignment) = place("\\trqr");
    assert_eq!((left + wide, alignment), (72.0 + 450.0, Alignment::Right));
}

#[test]
fn long_tables_go_on_in_others() {
    let row = "\\trowd\\cellx900\\cellx1900\\pard\\intbl a\\cell b\\cell\\row ";
    let doc = opened(&format!("{{\\rtf1 {}\\pard end}}", row.repeat(100)));
    let window = crate::paginate::PageFrame::of(&doc.paper).window();
    let tables: Vec<&Table> = doc.body.paragraphs.iter().filter_map(|p| p.table_before.as_deref()).collect();
    assert_eq!(tables.iter().map(|t| t.cells.len()).sum::<usize>(), 200);
    assert!(tables.len() == 4 && tables.iter().all(|t| t.height() <= window), "{}", tables.len());
    // A row that fits on no page is text.
    let doc =
        opened(&format!("{{\\rtf1\\trowd\\cellx900\\intbl {}\\cell\\row\\pard end}}", "a\\par ".repeat(100)));
    assert_eq!(doc.body.paragraphs.len(), 102);
}

#[test]
fn pictures() {
    let pict = "0000000000000a0014";
    let doc =
        opened(&format!("{{\\rtf1 a{{\\pict\\macpict\\picw20\\pich10\\picwgoal800\\piccropl100 {pict}}}b}}"));
    let p = &doc.body.paragraphs[0];
    let graphic = p.graphic_at(1).expect("a picture");
    assert_eq!((p.text().len(), graphic.pict().len()), (5, 9));
    assert_eq!((graphic.picture(), graphic.frame()), ([-10.0, -5.0, 0.0, 35.0], [-10.0, 0.0, 0.0, 35.0]));
    // What a shell has to decode comes back at its place; what it cannot is left out.
    let rtf =
        b"{\\rtf1{\\*\\shppict{\\pict\\pngblip\\picwgoal200\\pichgoal100 0102}}{\\nonshppict{\\pict 03}}
        {\\pict\\wmetafile8 04}{\\pict\\jpegblip\\bin3 }}}}c}";
    assert_eq!(images(rtf), [b"\x01\x02".to_vec(), b"}}}".to_vec()]);
    let image = Image { width: 2, height: 2, rgba: vec![0; 16] };
    let doc = read(rtf, &[None, Some(image)], &Even).unwrap();
    assert_eq!(lines(&doc.body).trim_start(), "\u{e003}c");
    let graphic = doc.body.paragraphs[0].runs().iter().find_map(|r| r.graphic.as_ref()).unwrap();
    assert_eq!(graphic.frame(), [-2.0, 0.0, 0.0, 2.0]);
}

/// The pictures in a header are counted as those in the text, so that each gets its own.
#[test]
fn pictures_in_a_header() {
    let picture = |n: u8| format!("{{\\pict\\pngblip\\picwgoal200\\pichgoal200 0{n}}}");
    let rtf = format!("{{\\rtf1{{\\header {}}}{}\\par}}", picture(1), picture(2));
    let found = images(rtf.as_bytes());
    assert_eq!(found, [vec![1], vec![2]]);
    let image = |width: usize| Image { width, height: 1, rgba: vec![0; 4 * width] };
    let decoded: Vec<_> = found.iter().map(|data| Some(image(data[0].into()))).collect();
    let doc = read(rtf.as_bytes(), &decoded, &Even).unwrap();
    let first = |story: &Story| {
        let mut runs = story.paragraphs.iter().flat_map(|p| p.runs().to_vec());
        runs.find_map(|r| r.graphic).map(|g| g.pict().len())
    };
    let [one, two] =
        [1, 2].map(|n| Graphic::from_rgba(n, 1, &vec![0; 4 * n], (10, 10)).unwrap().pict().len());
    assert_eq!([first(&doc.headers[1]), first(&doc.body)], [Some(one), Some(two)]);
    let clipping = read_clipping(rtf.as_bytes(), &decoded, &Even).unwrap();
    assert_eq!((lines(&clipping.body).as_str(), first(&clipping.body)), ("\u{e003}", Some(two)));
}

/// WriteThen's RTF has a picture twice, for programs of today and as what it is: it reads the second.
#[test]
fn its_own_pictures_come_back_as_they_were() {
    let pixels = [[200, 10, 10, 255]; 6].concat();
    let graphic = Graphic::from_rgba(3, 2, &pixels, (30, 20)).unwrap().cropped([0, 5, 0, 0]);
    let mut doc = Document::from_text("ab", false);
    let format = CharFormat::default();
    doc.body.paragraphs[0].insert_graphic(1, Arc::new(graphic.clone()), &format);
    let png: Arc<[u8]> = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR\0\0\0\x03\0\0\0\x02 and so on"[..].into();
    let rtf = to_rtf_with(&doc, &Even, &|_| Some(png.clone()));
    assert!(rtf.contains("\\pngblip\\picw3\\pich2\\picwgoal600\\pichgoal400\\piccropl100"), "{rtf}");
    assert!(images(rtf.as_bytes()).is_empty());
    let back = read(rtf.as_bytes(), &[], &Even).unwrap();
    assert_eq!(lines(&back.body), "a\u{e003}b");
    assert_eq!(back.pictures()[0].pict(), graphic.pict());
    assert_eq!((back.pictures()[0].frame(), back.pictures().len()), (graphic.frame(), 1));
    // Of another program it reads the first, as that may have more to it.
    let theirs = rtf.replace("WriteThen", "Another");
    assert_eq!(images(theirs.as_bytes()), [png.to_vec()]);
    // Beside the text it is there by name, as large as it shows.
    let rtfd = clip_to_rtfd(&doc, &Even, &|_| Some("Picture 1.png".into()));
    assert!(rtfd.contains("{{\\NeXTGraphic Picture 1.png \\width500 \\height400\n}\\'c2}"), "{rtfd}");
    assert!(!rtfd.contains("\\pict"));
    assert_eq!(clip_to_rtfd(&doc, &Even, &|_| None), clip_to_rtf(&doc, &Even, &|_| None));
}

/// What is copied ends as it does in the text: another program that pastes a word leaves its line whole, and one
/// that pastes a paragraph with its end has that once.
#[test]
fn what_is_copied_ends_as_it_does_in_the_text() {
    let mut s = Session::new(Even);
    s.type_text("Alpha bravo\rcharlie");
    for (from, to, pars, text) in
        [((0, 0), (0, 5), 0, "Alpha"), ((0, 6), (1, 2), 1, "bravo\nch"), ((0, 0), (1, 0), 1, "Alpha bravo\n")]
    {
        let [anchor, active] = [from, to].map(|(paragraph, offset)| Position::new(paragraph, offset));
        s.select(crate::navigate::Selection { anchor, active, goal_x: None });
        s.key("alt+c").unwrap();
        let rtf = s.clipboard_rtf(&|_| None).unwrap();
        let body = &rtf[rtf.find("\\sectd").expect("a section")..];
        assert_eq!(
            (body.matches("\\par\n").count(), body.contains("\\par\n}")),
            (pars, false),
            "{text}: {rtf}"
        );
        let mut other = Session::new(Even);
        other.type_text("[]");
        other.key("Left").unwrap();
        let clipping = read_clipping(rtf.as_bytes(), &[], &Even).unwrap();
        other.set_clipboard_document(clipping, text.ends_with('\n'));
        other.key("alt+v").unwrap();
        assert_eq!(other.document().body.text(), format!("[{text}]").replace('\n', "\r"));
    }
    // A file has the end of each of its paragraphs.
    assert!(to_rtf(&s.document(), &Even).ends_with("charlie\\par\n}"));
}

#[test]
fn a_clipping_has_no_page_and_no_styles() {
    let rtf = b"{\\rtf1\\margl3000{\\stylesheet{\\s1 A;}}{\\header h}\\s1 a\\par\\li720 b}";
    let doc = read_clipping(rtf, &[], &Even).unwrap();
    assert_eq!((lines(&doc.body).as_str(), &doc.styles), ("a\nb", &StyleSheet::default()));
    assert_eq!(doc.body.paragraphs[0].format, ParaFormat::default());
    assert_eq!(doc.body.paragraphs[1].format.left_margin, Twips(2160));
}

#[test]
fn nothing_too_deep_or_too_much() {
    let deep = "{".repeat(100_000);
    assert_eq!(text(&format!("{{\\rtf1 a{deep}b")), "ab");
    assert_eq!(text(&format!("{{\\rtf1 {}c{}d}}", "{".repeat(1000), "}".repeat(1000))), "cd");
    let doc = opened(&format!("{{\\rtf1 {}}}", "\\tx100".repeat(10_000) + "\\par\\tx5"));
    assert_eq!(doc.body.paragraphs[0].format.tabs.len(), 13);
    // Numbers beyond any paper.
    for word in ["li", "fi", "ri", "tx", "sl", "margl", "margr", "margt", "paperw", "paperh", "colsx", "cols"]
        .iter()
        .chain(&["deftab", "headery", "footery", "gutter", "fs", "up", "dn", "expndtw", "trleft", "trrh"])
        .chain(&["cellx", "trgaph", "pgnstart", "ftnstart", "f", "cf", "s", "cs", "u", "uc", "bin"])
    {
        for n in ["-99999999999", "-32768", "-1", "0", "1", "32767", "99999999999"] {
            let rtf = format!(
                "{{\\rtf1\\{word}{n}{{\\header a\\par}}\\sectd\\{word}{n} b\\tab\\par\\trowd\\{word}{n}\\cellx500\\{word}{n}
                \\intbl\\{word}{n} c\\cell\\row\\pard d{{\\footnote\\{word}{n} e}}}}"
            );
            let doc = opened(&rtf);
            crate::print::print(&doc, &Even);
            crate::wn_write::write(&doc, &Even);
        }
    }
}

// Round trips.

/// A document in words without its headers and footers, and but for what RTF has no words for or `to_rtf` does not say:
/// - colours keep eight of their sixteen bits, and gray and charcoal underlines become a single and a
///   thick one;
/// - a semicolon in the name of a font or a style becomes a comma;
/// - text both condensed and extended is extended;
/// - the format that typing in an empty paragraph gets is that of its mark;
/// - of a style: which of its attributes it sets itself although its base has the same, its key and
///   whether a footnote style is transparent;
/// - where on its page the marker of a header or a footer is (see [`bands_differ`]);
/// - the cells' chosen state, and which of two cells draws the line between them;
/// - the Page Wrap Factor, the percentages of Page Setup, Fractional Widths and Auto-Number Footnotes;
/// - whether the heights of headers and footers are fixed: they are if the text needs others;
/// - leaders other than those of today's programs, and one of a tab that ends at the indent or at no stop;
///   the tabs of a paragraph that go to one stop have the same;
/// - a second tab stop at one place;
/// - the room around a table, which its neighbours get;
/// - the header and the footer that apply before any marker.
///
/// Styles that every document has are left out if the document read from the RTF has got them only so:
/// `styles` are the numbers to describe.
pub(crate) fn said(doc: &Document, styles: &[u8], metrics: &dyn Metrics) -> Vec<String> {
    let mut out = Vec::new();
    let paper = &doc.paper;
    out.push(format!(
        "paper {:?} {:?} {:?} {} {:?} {:?} {:?}",
        paper.width,
        paper.height,
        (paper.header, paper.footer),
        paper.columns,
        paper.binding,
        (paper.alternate, paper.fractional),
        (doc.numbering.first_page, doc.numbering.first_note)
    ));
    let width = paper.column_width();
    let numbers: Vec<u8> = doc.styles.numbers().filter(|n| *n > style::TABLE || styles.contains(n)).collect();
    let number = |n: u8| numbers.iter().position(|&k| k == n).map_or(0, |i| i + 1);
    for &n in &numbers {
        let s = doc.styles.get(n).unwrap();
        let sets = |bit| s.char_defines & bit == bit;
        let kept = style::masked_chars(&s.chars, &CharFormat::default(), s.char_defines);
        let transparent = s.transparent() && !s.is_marker();
        out.push(format!(
            "style {} {:?} {:?} on {} next {} {} {:?} {transparent}",
            number(n),
            s.name.replace(';', ","),
            s.kind,
            number(s.based_on),
            if s.next == n { 0 } else { number(s.next) },
            chars(&kept, &number),
            s.para.as_ref().map(|para| ruler(para, para.room)),
        ));
        if s.kind == StyleKind::Character {
            out.push(format!("  sets {:?}", style::affects::CHAR_BOXES.map(sets)));
        }
    }
    story(&doc.body, style::BODY, width, &number, metrics, &mut out);
    for s in doc.footnotes.iter().take(doc.body.marks().notes) {
        out.push("note".to_owned());
        story(s, style::FOOTNOTE, width, &number, metrics, &mut out);
    }
    out
}

fn chars(f: &CharFormat, number: &impl Fn(u8) -> usize) -> String {
    let underline = match f.underline {
        Underline::Gray => Underline::Single,
        Underline::Charcoal => Underline::Thick,
        kind => kind,
    };
    let looks = (f.bold, f.italic, f.outline, f.shadow, f.strike, f.condense && !f.extend, f.extend);
    let color = [f.color.red, f.color.green, f.color.blue].map(|c| c >> 8);
    let font = f.font.replace(';', ",");
    format!("{font} {} {underline:?} {looks:?} {color:?} {:?} {}", f.size, f.vertical, number(f.style))
}

fn ruler(p: &ParaFormat, room: Room) -> String {
    let mut tabs = p.tabs.clone();
    tabs.dedup_by_key(|t| t.position);
    let tabs: Vec<String> = tabs.iter().map(|t| format!("{}{:?}", t.position.0, t.kind)).collect();
    format!(
        "{} {} {} {:?} {:?} {tabs:?} {:?}",
        p.left_margin.0,
        p.first_line.0,
        p.right_margin.0,
        p.alignment,
        p.line_spacing,
        (room.above.0, room.below.0, room.none_between)
    )
}

fn story(
    s: &Story,
    own: u8,
    width: Twips,
    number: &impl Fn(u8) -> usize,
    metrics: &dyn Metrics,
    out: &mut Vec<String>,
) {
    let band = |c: char| matches!(c, special::HEADER | special::FOOTER);
    for (i, p) in s.paragraphs.iter().enumerate() {
        if let Some(t) = &p.table_before {
            let in_cells: String =
                t.cells.iter().flat_map(|c| c.story.markers()).filter(|c| band(*c)).collect();
            let (rect, left) = (t.rect, t.left(width.as_points()));
            out.push(format!("table {rect:?} at {left:.2} {in_cells:?}"));
            for c in &t.cells {
                let lines = c.format.borders.map(|b| line_of(b[0]));
                let fill = [c.format.fill.red, c.format.fill.green, c.format.fill.blue].map(|c| c >> 8);
                out.push(format!(" cell {:?} {lines:?} {fill:?}", c.rect));
                story(&c.story, style::TABLE, crate::table::text_width(c), number, metrics, out);
            }
        }
        let markers: String = p.text().chars().filter(|c| band(*c) && own != style::TABLE).collect();
        let mut runs: Vec<(String, String)> = Vec::new();
        let stops = crate::layout::stops(p, metrics, width);
        let leaders = stops.iter().map(|(_, stop)| {
            let own = |stop: &Twips| p.format.tabs.iter().any(|t| t.position == *stop);
            let mut same = stops.iter().filter(|(_, s)| s.is_some_and(|s| own(&s)) && s == stop);
            // One of the five that RTF has.
            same.find_map(|(at, _)| p.leader_at(*at)).map(|c| match c {
                '-' | '–' | '—' => '-',
                '_' | '=' => c,
                '·' | '•' => '·',
                _ => '.',
            })
        });
        let leaders: Vec<Option<char>> = leaders.collect();
        let ends: Vec<Option<Twips>> = stops.iter().map(|(_, stop)| *stop).collect();
        let mut at = 0;
        for r in p.runs() {
            let text = &p.text()[at..at + r.len];
            at += r.len;
            let text = text.replace(band, "");
            let graphic = r.graphic.as_ref().map(|g| (g.pict().len(), g.picture(), g.frame()));
            let look = format!("{} {graphic:?}", chars(&r.format, number));
            match runs.last_mut() {
                _ if text.is_empty() => {}
                Some(last) if last.1 == look => last.0.push_str(&text),
                _ => runs.push((text, look)),
            }
        }
        let mark = p.mark.as_ref().map(|f| chars(f, number));
        let n = if p.format.style == own { 0 } else { p.format.style };
        // What is kept after a break or a table starts a block of its own.
        let keep = p.keep && p.table_before.is_none();
        out.push(format!(
            "{:?} {keep} {} {} {markers:?} {runs:?} {mark:?} {ends:?} {leaders:?}",
            p.break_before,
            number(n),
            ruler(&p.format, crate::rtf::room_beside_tables(s, i))
        ));
    }
}

/// A line's kind, whether or not it is inside a table or another cell's.
fn line_of(style: u8) -> &'static str {
    match style & 0x7f {
        0 => "none",
        k if line::is_hairline(k) => "hairline",
        line::THICK => "thick",
        line::DOUBLE | 2 => "double",
        k if line::is_dotted(k) => "dotted",
        _ => "single",
    }
}

/// The first line in which two descriptions differ.
pub(crate) fn differ(a: &Document, b: &Document, metrics: &dyn Metrics) -> Option<String> {
    let styles: Vec<u8> = a.styles.numbers().collect();
    let (a, b) = (said(a, &styles, metrics), said(b, &styles, metrics));
    let n = (0..a.len().max(b.len())).find(|&i| a.get(i) != b.get(i))?;
    let line = |of: &[String]| of.get(n).map(|s| s.chars().collect::<Vec<char>>()).unwrap_or_default();
    let (a, b) = (line(&a), line(&b));
    // Only where they differ.
    let from = a.iter().zip(&b).take_while(|(a, b)| a == b).count().saturating_sub(80);
    let part = |of: &[char]| of.iter().skip(from).take(300).collect::<String>();
    Some(format!("{n} at {from}:\n  {}\n  {}", part(&a), part(&b)))
}

/// The same numbers every run (xorshift).
pub(crate) struct Numbers(pub u64);

impl Numbers {
    pub(crate) fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n.max(1) as u64) as usize
    }

    pub(crate) fn of<T: Clone>(&mut self, list: &[T]) -> T {
        list[self.below(list.len())].clone()
    }

    pub(crate) fn one_in(&mut self, n: usize) -> bool {
        self.below(n) == 0
    }

    fn chars(&mut self) -> CharFormat {
        const UNDERLINES: [Underline; 8] = [
            Underline::None,
            Underline::Single,
            Underline::Double,
            Underline::Thick,
            Underline::Dotted,
            Underline::Dashed,
            Underline::Gray,
            Underline::Charcoal,
        ];
        let looks = self.below(18);
        let mut color = Rgb::BLACK;
        if self.one_in(4) {
            [color.red, color.green, color.blue] = [0; 3].map(|_| self.below(256) as u16 * 257);
        }
        CharFormat {
            font: self.of(&["Geneva", "Times", "Symbol", "Zapf Dingbats", "Helvetica-Bold", "A;b{c"]).into(),
            size: 4 + self.below(124) as u16,
            bold: self.one_in(3),
            italic: self.one_in(3),
            underline: if self.one_in(3) { self.of(&UNDERLINES) } else { Underline::None },
            outline: self.one_in(9),
            shadow: self.one_in(9),
            condense: looks == 1,
            extend: looks == 2,
            strike: self.one_in(9),
            color,
            vertical: VerticalPosition::from_shift(if self.one_in(4) {
                self.below(31) as i16 - 15
            } else {
                0
            }),
            style: 0,
            exact: Exact::default(),
        }
    }

    fn ruler(&mut self) -> ParaFormat {
        let mut place = |n: usize| Twips(self.below(n) as i32 * 5);
        let (left_margin, first_line, right_margin) = (place(700), place(700), place(500));
        let mut tabs: Vec<Tab> = Vec::new();
        for _ in 0..self.below(5) {
            let position = Twips(20 + 5 * self.below(2300) as i32);
            let kind = self.of(&[TabKind::Left, TabKind::Center, TabKind::Right, TabKind::Decimal]);
            tabs.push(Tab { position, kind });
        }
        tabs.sort_by_key(|t| t.position);
        tabs.dedup_by_key(|t| t.position);
        ParaFormat {
            style: 0,
            left_margin,
            first_line,
            right_margin,
            alignment: self.of(&[Alignment::Left, Alignment::Center, Alignment::Right, Alignment::Justify]),
            line_spacing: match self.below(3) {
                0 => LineSpacing::Fixed(Twips(20 + 5 * self.below(400) as i32)),
                _ => LineSpacing::Flexible(Twips(20 + 5 * self.below(400) as i32)),
            },
            tabs,
            room: self.room(),
        }
    }

    /// Without a change to what comes after it.
    fn room(&self) -> Room {
        let mut n = Numbers(self.0.rotate_left(17) | 1);
        if !n.one_in(3) {
            return Room::default();
        }
        let mut some = || Twips(n.below(3) as i32 * n.below(500) as i32);
        Room { above: some(), below: some(), none_between: n.one_in(3) }
    }

    /// Some text, with what `also` has beside letters, and a style of each kind now and then.
    fn paragraph(&mut self, also: &[char], para: &[u8], chars: &[u8]) -> Paragraph {
        const LETTERS: [char; 19] = [
            'a', 'b', 'c', ' ', '.', '{', '}', '\\', 'é', '“', '≠', 'Ω', '\u{a0}', '\u{ad}', '–', '1', 'я',
            '漢', '😀',
        ];
        let mut p = Paragraph::new("", self.chars(), self.ruler());
        p.format.style = if self.one_in(3) { self.of(para) } else { 0 };
        // One for all its tabs, as those that go to one stop have the same.
        let leader = self.one_in(2).then(|| self.of(&['.', '-', '_', '=', '·']));
        for _ in 0..self.below(5) {
            let mut format = self.chars();
            format.style = if self.one_in(4) { self.of(chars) } else { 0 };
            let signs = crate::mac_roman::shown_in(&format.font, 'a') != 'a';
            for _ in 0..1 + self.below(12) {
                let at = p.text().len();
                match self.below(12) {
                    0 if !also.is_empty() => p.insert(at, self.of(also).encode_utf8(&mut [0; 4]), &format),
                    1 => match leader {
                        Some(leader) => p.insert_leader(at, leader, &format),
                        None => p.insert(at, "\t", &format),
                    },
                    2 => {
                        let graphic = Graphic::new(1 + self.below(90) as u16, 9, vec![7; 1 + self.below(50)]);
                        let crop = [0, self.below(3) as i32, self.below(2) as i32, 0];
                        p.insert_graphic(at, Arc::new(graphic.cropped(crop)), &format);
                    }
                    _ => {
                        // Only letters that Mac OS Roman has are signs.
                        let c = if signs { self.of(&LETTERS[..16]) } else { self.of(&LETTERS) };
                        p.insert(at, c.encode_utf8(&mut [0; 4]), &format);
                    }
                }
            }
        }
        p.mark = self.one_in(2).then(|| self.chars());
        p
    }

    fn story(&mut self, also: &[char], para: &[u8], chars: &[u8]) -> Story {
        story_of((0..1 + self.below(3)).map(|_| self.paragraph(also, para, chars)).map(marked_end).collect())
    }

    fn table(&mut self, also: &[char], para: &[u8], chars: &[u8]) -> Table {
        let ruler = StyleSheet::default().get(style::TABLE).unwrap().para.clone().unwrap();
        let empty = Paragraph::new("", CharFormat::default(), ParaFormat { style: style::TABLE, ..ruler });
        let format = crate::table::Format(1 + self.below(8) as u8);
        let (columns, rows) = (1 + self.below(5), 1 + self.below(4));
        let mut table = crate::table::new_table(columns, rows, format, 440, &empty, &Even);
        let points = |t: Twips| Twips(t.0 / 20 * 20);
        let ruler = self.ruler();
        let (left_margin, right_margin) = (points(ruler.left_margin), points(ruler.right_margin));
        table.ruler = ParaFormat { left_margin, right_margin, ..ruler };
        for _ in 0..self.below(5) {
            let from = self.below(table.cells.len());
            let span = 1 + self.below(3);
            crate::table::choose(&mut table, from..from + span);
            match self.below(4) {
                0 => {
                    let mut line = || {
                        let style = self.of(&line::STYLES);
                        (!self.one_in(3)).then_some(style)
                    };
                    let lines = [line(), line(), line(), line(), line(), line()];
                    crate::table::set_borders(&mut table, lines);
                }
                1 => crate::table::split_rows(&mut table, &Even),
                2 if table.cells[from].rect.right - table.cells[from].rect.left > 40 => {
                    crate::table::choose(&mut table, from..from + 1);
                    crate::table::split_columns(&mut table);
                }
                _ => {
                    // Cells of one row, which together are a rectangle.
                    let row = table.cells[from].rect;
                    let same =
                        |c: &crate::document::Cell| (c.rect.top, c.rect.bottom) == (row.top, row.bottom);
                    let many = table.cells[from..].iter().take(span).take_while(|c| same(c)).count();
                    crate::table::choose(&mut table, from..from + many);
                    crate::table::join(&mut table, &Even);
                }
            }
        }
        for cell in &mut table.cells {
            if self.one_in(3) {
                cell.format.fill = self.chars().color;
            }
            if !self.one_in(3) {
                cell.story = self.story(also, para, chars);
                for p in &mut cell.story.paragraphs {
                    p.format.left_margin = Twips(p.format.left_margin.0 / 10 / 5 * 5);
                    p.format.right_margin = Twips(p.format.right_margin.0 / 10 / 5 * 5);
                    p.format.style = if p.format.style == 0 { style::TABLE } else { p.format.style };
                }
            }
        }
        crate::table::refit(&mut table, &Even, &[]);
        table.rect.bottom = table.cells.iter().map(|c| c.rect.bottom).max().unwrap();
        table
    }

    fn sheet(&mut self) -> StyleSheet {
        let mut sheet = StyleSheet::default();
        for k in 0..self.below(6) {
            let (chars, para) = (self.chars(), self.ruler());
            let bases: Vec<u8> = sheet.numbers().collect();
            let base = self.of(&bases);
            let on = sheet.get(base).cloned().unwrap();
            let mut made = if self.one_in(2) {
                crate::style::Style::character(&format!("Letters {k}"), &chars)
            } else {
                crate::style::Style::paragraph(&format!("Lines; {k}"), &chars, &para)
            };
            if made.kind == StyleKind::Character {
                // Some of its Affects boxes.
                for bit in style::affects::CHAR_BOXES {
                    if self.one_in(3) {
                        made.char_defines &= !bit;
                    }
                }
                if self.one_in(3) {
                    made.make_transparent();
                }
            }
            if self.one_in(2) && on.kind == made.kind && !on.is_marker() {
                made.based_on = base;
                if made.kind == StyleKind::Character {
                    made.chars = style::masked_chars(&made.chars, &on.chars, made.char_defines);
                    made.char_defines |= on.char_defines;
                }
            }
            if made.kind == StyleKind::Paragraph && self.one_in(3) {
                made.next = style::BODY;
            }
            sheet.add(made);
        }
        sheet
    }

    pub fn document(&mut self) -> Document {
        let mut doc = Document { styles: self.sheet(), ..Document::default() };
        let numbers = |kind| {
            let of = |n: &u8| doc.styles.get(*n).is_some_and(|s| s.kind == kind);
            doc.styles.numbers().filter(of).collect::<Vec<u8>>()
        };
        let (para, chars) = (numbers(StyleKind::Paragraph), numbers(StyleKind::Character));
        let fields = [special::PAGE_NUMBER, special::DATE, special::TIME];
        let mut in_text = fields.to_vec();
        in_text.push(special::FOOTNOTE);
        let mut paragraphs = Vec::new();
        for _ in 0..1 + self.below(9) {
            let mut p = self.paragraph(&in_text, &para, &chars);
            // A style that names the story's own is as none.
            p.format.style = if p.format.style == style::BODY { 0 } else { p.format.style };
            if self.one_in(5) {
                p.table_before = Some(Box::new(self.table(&in_text, &para, &chars)));
            }
            p.keep = self.one_in(3) && p.table_before.is_none();
            p.break_before = self.of(&[Break::None, Break::None, Break::None, Break::Page, Break::Column]);
            if self.one_in(6) {
                let marker = self.of(&[special::HEADER, special::FOOTER]);
                let format = p.format_at(0).clone();
                p.insert(0, marker.encode_utf8(&mut [0; 4]), &format);
            }
            paragraphs.push(marked_end(p));
        }
        doc.body = story_of(paragraphs);
        let marks = doc.body.marks();
        let mut note = fields.to_vec();
        note.push(special::FOOTNOTE_NUMBER);
        doc.footnotes = (0..marks.notes).map(|_| self.story(&note, &para, &chars)).collect();
        let pages = [Pages::Both, Pages::Odd, Pages::Even];
        (doc.headers, doc.footers) = (vec![Story::header_footer()], vec![Story::header_footer()]);
        doc.headers.extend((0..marks.headers).map(|_| self.story(&fields, &para, &chars)));
        doc.footers.extend((0..marks.footers).map(|_| self.story(&fields, &para, &chars)));
        doc.header_pages =
            (0..=marks.headers).map(|i| if i == 0 { Pages::Both } else { self.of(&pages) }).collect();
        doc.footer_pages =
            (0..=marks.footers).map(|i| if i == 0 { Pages::Both } else { self.of(&pages) }).collect();
        let size = self.of(&[(612.0, 792.0), (842.0, 595.0), (300.0, 400.0)]);
        doc.paper = Paper::of_size(size.0, size.1, 100).unwrap();
        doc.paper.columns = self.of(&[1, 1, 1, 2, 3]);
        doc.paper.binding =
            [0, 0].map(|_| Twips(if self.one_in(3) { self.below(100) as i32 * 20 } else { 0 }));
        doc.paper.width = doc.paper.width - doc.paper.binding[0] - doc.paper.binding[1];
        doc.paper.alternate = self.one_in(4);
        (doc.paper.header, doc.paper.footer) =
            (Twips(20 * self.below(100) as i32), Twips(20 * self.below(100) as i32));
        doc.numbering.first_page = self.below(3000) as u16;
        doc.numbering.first_note = 1 + self.below(3000) as u16;
        let width = doc.paper.column_width();
        let others = doc.headers.iter_mut().chain(&mut doc.footers).chain(&mut doc.footnotes);
        for p in others.chain([&mut doc.body]).flat_map(|s| &mut s.paragraphs) {
            led_to_stops(p, width, &Even);
            let Some(table) = p.table_before.as_deref_mut() else { continue };
            for cell in &mut table.cells {
                let width = crate::table::text_width(cell);
                cell.story.paragraphs.iter_mut().for_each(|p| led_to_stops(p, width, &Even));
            }
            crate::table::refit(table, &Even, &[]);
        }
        doc
    }
}

/// Takes the leader off tabs that go to none of the paragraph's own stops.
pub(crate) fn led_to_stops(p: &mut Paragraph, width: Twips, metrics: &dyn Metrics) {
    let own = |p: &Paragraph, stop: Option<Twips>| p.format.tabs.iter().any(|t| Some(t.position) == stop);
    loop {
        let stops = crate::layout::stops(p, metrics, width);
        let astray = stops.iter().find(|(at, stop)| p.leader_at(*at).is_some() && !own(p, *stop));
        let Some(&(at, _)) = astray else { return };
        let format = p.format_after(at).clone();
        p.delete(at..at + 1);
        p.insert(at, "\t", &format);
    }
}

fn marked_end(mut p: Paragraph) -> Paragraph {
    p.end_with_mark();
    p
}

/// Programs of today show on a page the headers and footers of the section at its top.
#[test]
fn headers_that_other_programs_show() {
    // Wherever the marker is on the first page, all of that shows it. The footer ends as far from the paper's end as
    // the document has it.
    let mut doc = with_header(2, Position::new(1, 3), "top");
    let format = CharFormat::default();
    doc.body.paragraphs[1].insert(0, &special::FOOTER.to_string(), &format);
    doc.footers = doc.headers.clone();
    doc.footer_pages = doc.header_pages.clone();
    doc.paper.footer = Twips(1300);
    let rtf = to_rtf(&doc, &Even);
    assert!(rtf.contains("\\sectd\\sbknone\\headery0\\footery20\n{\\header\n"), "{rtf}");
    assert!(rtf.contains("\\par\n}\n{\\footer\n") && !rtf.contains("\\sect\n"), "{rtf}");
    let back = opened(&rtf);
    assert_eq!(back.body.paragraphs[0].markers(), [special::HEADER, special::FOOTER]);

    // On a later one the section starts at the page's top, and the one before ends with a paragraph, also an empty one.
    let plain = Document::from_text(&vec!["alpha bravo"; 200].join("\n"), false);
    let top = crate::print::starts(&plain, &Even).tops[2].unwrap().paragraph;
    let mut doc = with_header(200, Position::new(top + 4, 3), "top");
    let length = doc.body.paragraphs[top - 1].text().len();
    doc.body.paragraphs[top - 1].delete(0..length);
    let rtf = to_rtf(&doc, &Even);
    assert_eq!(rtf[..rtf.find("{\\nonshppict\\par}\\sect\n").unwrap()].matches("\\par\n").count(), top - 1);
    assert!(rtf.contains("\\sect\n\\sectd\\sbknone\\headery0\\footery0\n{\\header\n"), "{rtf}");
    let back = opened(&rtf);
    assert_eq!(
        (back.body.paragraphs.len(), back.body.paragraphs[top].markers()),
        (200, vec![special::HEADER])
    );
    // One that the first page has not got, and one for the left pages.
    let second = crate::print::starts(&plain, &Even).tops[1].unwrap().paragraph;
    let mut doc = with_header(200, Position::new(second, 0), "top");
    assert!(to_rtf(&doc, &Even).contains("\\footery0\\titlepg\n{\\header\n"));
    doc.header_pages[1] = Pages::Even;
    let rtf = to_rtf(&doc, &Even);
    assert!(
        rtf.contains("\\facingp") && rtf.contains("{\\headerl\n") && !rtf.contains("{\\headerr\n"),
        "{rtf}"
    );
    // With left and right pages one for both is there twice, and comes back as one.
    let mut doc = with_header(2, Position::new(0, 0), "top");
    doc.paper.alternate = true;
    let rtf = to_rtf(&doc, &Even);
    assert!(rtf.contains("{\\headerl\n") && rtf.contains("{\\headerr\n"), "{rtf}");
    assert_eq!(opened(&rtf).header_pages, [Pages::Both; 2]);

    // A table and the text of the paragraph after it can be in two sections.
    let rtf = "{\\rtf1{\\*\\generator WriteThen;}\\sectd\\sbknone\\headery0 a\\par\\trowd\\cellx900\\intbl b\\cell\\row
        \\pard\\plain\\sl-20\\slmult0\\fs2\\sect\\sectd\\sbknone\\headery0{\\header h}\\pard\\plain c\\par}";
    let doc = opened(rtf);
    assert_eq!((doc.body.paragraphs.len(), doc.body.paragraphs[1].table_before.is_some()), (2, true));
    // In the files of its first months the section begins where the marker is.
    let old = "{\\rtf1{\\*\\generator WriteThen;}\\sectd\\sbknone\\headery300 a\\par\n\\sect
        \\sectd\\sbknone\\headery300{\\header h\\par}\\pard\\plain b\\par}";
    let doc = opened(old);
    assert_eq!(lines(&doc.body), "a\n\u{e001}b");
}

/// What is written reads back the same.
#[test]
fn made_up_documents_round_trip() {
    let mut numbers = Numbers(0x9e37_79b9_7f4a_7c15);
    let watch = crate::watch::Watch::of_test();
    let mut others = 0;
    for i in 0..600 {
        watch.on(format!("document {i}"));
        let doc = numbers.document();
        let rtf = to_rtf(&doc, &Even);
        let back = read(rtf.as_bytes(), &[], &Even).unwrap();
        if let Some(d) = differ(&without_bands(&doc), &without_bands(&back), &Even) {
            panic!("document {i}, line {d}");
        }
        // Letters larger than the page is wide have their lines end elsewhere for a marker beside them.
        let (bands, other) = bands_differ([&doc, &back], Document::clone, &Even);
        others += usize::from(other || bands.is_some());
        // And the second time nothing changes any more.
        let again = to_rtf(&back, &Even);
        let twice = read(again.as_bytes(), &[], &Even).unwrap();
        assert_eq!(differ(&without_bands(&back), &without_bands(&twice), &Even), None, "document {i} again");
    }
    println!("{others} have other headers on their pages");
    assert!(others < 40);
}

/// Takes away what RTF has no words for: a tab stop at the paper's edge, where no tab ever stops, a header that is
/// further down than any paper is long, and the Page Wrap Factor, by which pages can begin elsewhere.
fn as_rtf_has_it(doc: &mut Document) {
    fn of(story: &mut Story) {
        for p in &mut story.paragraphs {
            p.format.tabs.retain(|tab| tab.position > Twips(0));
            if let Some(table) = &mut p.table_before {
                table.ruler.tabs.retain(|tab| tab.position > Twips(0));
                table.cells.iter_mut().for_each(|cell| of(&mut cell.story));
            }
        }
    }
    let bands = doc.headers.iter_mut().chain(&mut doc.footers).chain(&mut doc.footnotes);
    bands.chain([&mut doc.body]).for_each(of);
    for style in doc.styles.0.iter_mut().flatten() {
        style.para.iter_mut().for_each(|p| p.tabs.retain(|tab| tab.position > Twips(0)));
    }
    let most = Twips(63060);
    (doc.paper.header, doc.paper.footer) = (doc.paper.header.min(most), doc.paper.footer.min(most));
    doc.paper.wrap = crate::document::Paper::default().wrap;
}

/// So does what random edits make of an empty document. RTF_MONKEY="SESSIONS STEPS FIRST" does others, of which a few in
/// a thousand differ: a picture that was made so small that it has no height is as high again as it was made.
#[test]
fn edited_documents_round_trip() {
    let given = std::env::var("RTF_MONKEY").unwrap_or_default();
    let given: Vec<u64> = given.split_whitespace().map(|n| n.parse().unwrap()).collect();
    let of = |at: usize, usual: u64| given.get(at).copied().unwrap_or(usual);
    let (sessions, steps, first) = (of(0, 30), of(1, 80), of(2, 0));
    let metrics = crate::layout::ScreenMetrics::default();
    let watch = crate::watch::Watch::of_test();
    let mut failures = Vec::new();
    for seed in first..first + sessions {
        let mut session = Session::new(&metrics);
        if seed % 2 == 0 {
            session.set_habits(Habits::Today);
        }
        let mut numbers = crate::random::Numbers::new(seed);
        for step in 0..steps {
            watch.on(format!("seed {seed}, step {step}"));
            let done = crate::random::step(&mut session, &mut numbers);
            if step % 20 != 19 {
                continue;
            }
            let mut doc = crate::cluster::tests::composed_in(session.document());
            as_rtf_has_it(&mut doc);
            let back = read(to_rtf(&doc, &metrics).as_bytes(), &[], &metrics).unwrap();
            let bands = |doc: &Document| doc.clone();
            let other = differ(&without_bands(&doc), &without_bands(&back), &metrics)
                .or_else(|| bands_differ([&doc, &back], bands, &metrics).0);
            if let Some(d) = other {
                failures.push(format!("seed {seed}, step {step}, {done}: {d}"));
                break;
            }
        }
    }
    assert!(failures.is_empty(), "{} differ:\n{}", failures.len(), failures.join("\n"));
}

/// Damaged files are read as far as they go: whatever comes of it can be shown, printed and saved.
#[test]
fn damaged_files_are_read() {
    const PIECES: [&str; 24] = [
        "{",
        "}",
        "\\",
        "\\par ",
        "\\cell ",
        "\\row ",
        "\\trowd ",
        "\\cellx-5 ",
        "\\cellx99999 ",
        "\\sect ",
        "\\pard ",
        "\\intbl ",
        "{\\header ",
        "{\\footnote ",
        "{\\pict\\macpict ",
        "\\bin99999999 ",
        "\\u-1 ",
        "\\'",
        "\\cols9999 ",
        "\\li-32000 ",
        "\\page ",
        "{\\field{\\*\\fldinst PAGE}",
        "\\clvmrg ",
        "\\sbasedon8 ",
    ];
    let mut numbers = Numbers(0x2545_f491_4f6c_dd1d);
    let watch = crate::watch::Watch::of_test();
    for i in 0..300 {
        let doc = numbers.document();
        let whole = to_rtf(&doc, &Even).into_bytes();
        for round in 0..3 {
            watch.on(format!("document {i}, round {round}"));
            let mut bad = whole.clone();
            if round == 0 {
                bad.truncate(numbers.below(whole.len()));
            }
            for _ in 0..1 + numbers.below(6) {
                if bad.is_empty() {
                    break;
                }
                let at = numbers.below(bad.len() + 1);
                let end = bad.len().min(at + numbers.below(60));
                match numbers.below(5) {
                    0 if at < bad.len() => bad[at] = numbers.below(256) as u8,
                    1 => drop(bad.drain(at..end)),
                    2 => {
                        let copy = bad[at..end].to_vec();
                        let to = numbers.below(bad.len() + 1);
                        bad.splice(to..to, copy);
                    }
                    3 if at < bad.len() && bad[at].is_ascii_digit() => {
                        bad.splice(at..at, *b"99");
                    }
                    _ => drop(bad.splice(at..at, numbers.of(&PIECES).bytes())),
                }
            }
            images(&bad);
            read_clipping(&bad, &[], &Even);
            let Some(doc) = read(&bad, &[], &Even) else { continue };
            crate::print::print(&doc, &Even);
            let bytes = crate::wn_write::write(&doc, &Even);
            assert!(crate::wn::read(&bytes).is_ok());
        }
    }
}

/// Every document the lab's WriteNow saved, with its name, and the metrics of its fonts; None without a lab.
pub(crate) fn of_the_lab() -> Option<(crate::layout::ScreenMetrics, impl Iterator<Item = (String, Document)>)>
{
    let lab = std::env::var("WRITETHEN_LAB").ok()?;
    let metrics = std::fs::read_to_string(format!("{lab}/metrics.txt")).unwrap();
    let metrics = crate::layout::ScreenMetrics::parse(&metrics);
    let mut files: Vec<_> = std::fs::read_dir(format!("{lab}/docs"))
        .unwrap()
        .flatten()
        .filter(|d| d.path().is_dir())
        .flat_map(|d| std::fs::read_dir(d.path()).unwrap().flatten().map(|f| f.path()))
        .filter(|f| f.extension().is_some_and(|e| e == "wn"))
        .collect();
    files.sort();
    let documents = files.into_iter().filter_map(move |file| {
        let doc = crate::wn2::read_any(&std::fs::read(&file).unwrap()).ok()?;
        Some((file.strip_prefix(&lab).unwrap().display().to_string(), doc))
    });
    Some((metrics, documents))
}

/// Fails if one of the lab's documents differed, and says how some of them did.
pub(crate) fn none_differs(seen: usize, failures: &[String]) {
    eprintln!("{seen} documents, {} differ", failures.len());
    for f in failures.iter().step_by(failures.len() / 25 + 1) {
        eprintln!("{}", f.chars().take(1500).collect::<String>());
    }
    assert!(seen > 500 && failures.is_empty());
}

/// The space between paragraphs: with `\pard` it goes, from a style it stays, and "automatic" is Word's 14 points.
#[test]
fn space_between_paragraphs() {
    let doc = opened(
        r"{\rtf1{\stylesheet{\s0 Normal;}{\s7\sb60\sa120 Text;}}\pard\sb100\sa200 a\par b\par
        \pard c\par\pard\sa160\contextualspace d\par\pard\sbauto1\sa-20 e\par\pard\sa99999 f}",
    );
    let room = |above: i32, below: i32, none_between: bool| Room {
        above: Twips(above),
        below: Twips(below),
        none_between,
    };
    let rooms: Vec<Room> = doc.body.paragraphs.iter().map(|p| p.format.room).collect();
    let expected = [
        room(100, 200, false),
        room(100, 200, false),
        Room::default(),
        room(0, 160, true),
        room(280, 0, false),
        room(0, Room::MOST.0, false),
    ];
    assert_eq!(rooms, expected);
    let styled =
        |s: &crate::style::Style| s.para.as_ref().is_some_and(|para| para.room == room(60, 120, false));
    assert!(doc.styles.0.iter().flatten().any(styled));
    // Written and read it is the same; without any, nothing is said of it.
    let written = to_rtf(&doc, &Even);
    let back = read(written.as_bytes(), &[], &Even).unwrap();
    assert_eq!(back.body.paragraphs.iter().map(|p| p.format.room).collect::<Vec<_>>(), expected);
    let plain = to_rtf(&opened(r"{\rtf1 a\par b}"), &Even);
    assert!(written.contains("\\sa160") && !plain.contains("\\sb0") && !plain.contains("\\sa0"));
}

#[test]
fn lab_round_trips() {
    let Some((metrics, documents)) = of_the_lab() else { return };
    let (mut seen, mut failures, mut others) = (0, Vec::new(), Vec::new());
    for (name, doc) in documents {
        seen += 1;
        let back = read(to_rtf(&doc, &metrics).as_bytes(), &[], &metrics).unwrap();
        let without = differ(&without_bands(&doc), &without_bands(&back), &metrics);
        failures.extend(without.map(|d| format!("{name} {d}")));
        let (bands, other) = bands_differ([&doc, &back], Document::clone, &metrics);
        failures.extend(bands.map(|d| format!("{name} {d}")));
        others.extend(other.then_some(name));
    }
    println!("{} have other headers on their pages: {others:?}", others.len());
    assert!(others.len() < 10);
    none_differs(seen, &failures);
}
