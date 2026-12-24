use super::*;
use crate::docx_read::read;
use crate::format::Rgb;
use crate::rtf_read::tests::Even;
use crate::style::Style;

/// A part of the file that a document becomes.
fn part(doc: &Document, name: &str) -> String {
    let file = to_docx(doc, &Even, Some("nl-NL"));
    let part = zip::Zip::open(&file).unwrap().part(name).unwrap();
    String::from_utf8(part.bytes).unwrap()
}

/// The runs of the first paragraph of a document with this text, once `change` has been at its letters from
/// `from` to `to`.
fn runs(text: &str, (from, to): (usize, usize), change: impl Fn(&CharFormat) -> CharFormat) -> String {
    let mut doc = Document::from_text(text, false);
    doc.body.paragraphs[0].change_format(from..to, change);
    let body = part(&doc, "word/document.xml");
    let (_, body) = body.split_once("<w:r>").unwrap();
    format!("<w:r>{}", body.split_once("</w:p>").unwrap().0)
}

#[test]
fn text() {
    let of = |text: &str| runs(text, (0, 0), CharFormat::clone);
    let t = |text: &str| format!("<w:t xml:space=\"preserve\">{text}</w:t>");
    assert_eq!(of("a <b> & c"), format!("<w:r>{}</w:r>", t("a &lt;b&gt; &amp; c")));
    assert_eq!(
        of("a\tb\u{ad}c\u{2011}d\u{a0}e"),
        format!(
            "<w:r>{}<w:tab/>{}<w:softHyphen/>{}<w:noBreakHyphen/>{}</w:r>",
            t("a"),
            t("b"),
            t("c"),
            t("d\u{a0}e")
        )
    );
    // What XML cannot hold is left out.
    assert_eq!(of("a\u{1}b\u{ffff}"), format!("<w:r>{}</w:r>", t("ab")));
    // The page's number is a field, and Word counts it.
    assert!(
        of("\u{e010}").starts_with("<w:fldSimple w:instr=\" PAGE \">") || of("a\u{e010}").contains("PAGE")
    );
}

#[test]
fn looks() {
    let of = |change: fn(&CharFormat) -> CharFormat| {
        let run = runs("ab", (1, 2), change);
        let (_, run) = run.rsplit_once("<w:rPr>").unwrap();
        run.split_once("</w:rPr>").unwrap().0.to_owned()
    };
    assert_eq!(of(|f| CharFormat { bold: true, italic: true, ..f.clone() }), "<w:b/><w:bCs/><w:i/><w:iCs/>");
    assert_eq!(
        of(|f| CharFormat { font: "A&B".into(), size: 14, ..f.clone() }),
        "<w:rFonts w:ascii=\"A&amp;B\" w:hAnsi=\"A&amp;B\" w:cs=\"A&amp;B\"/><w:sz w:val=\"28\"/><w:szCs w:val=\"28\"/>"
    );
    assert_eq!(
        of(|f| CharFormat { color: Rgb { red: 0xffff, green: 0x8080, blue: 0 }, ..f.clone() }),
        "<w:color w:val=\"FF8000\"/>"
    );
    assert_eq!(
        of(|f| CharFormat { underline: Underline::Gray, ..f.clone() }),
        "<w:u w:val=\"single\" w:color=\"808080\"/>"
    );
    // As the Style menu raises letters of 12 points: Word's own superscript.
    let raised = |f: &CharFormat| CharFormat { vertical: VerticalPosition::Superscript(4), ..f.clone() };
    assert_eq!(of(raised), "<w:vertAlign w:val=\"superscript\"/>");
    // By more, and with letters that are smaller already.
    let raised = |f: &CharFormat| CharFormat { vertical: VerticalPosition::Superscript(6), ..f.clone() };
    assert_eq!(of(raised), "<w:position w:val=\"12\"/>");
    let small =
        |f: &CharFormat| CharFormat { vertical: VerticalPosition::Superscript(3), size: 9, ..f.clone() };
    assert_eq!(of(small), "<w:position w:val=\"6\"/><w:sz w:val=\"18\"/><w:szCs w:val=\"18\"/>");
}

/// A heading is Word's own, under whatever name, and comes back with the name it had here.
#[test]
fn headings() {
    let mut doc = Document::from_text("Alpha", false);
    let body = doc.styles.get(style::BODY).unwrap().clone();
    let (chars, para) = (CharFormat { size: 18, ..body.chars }, body.para.unwrap());
    for name in ["Kop 1", "Heading 1", "Verse, long", "title"] {
        doc.styles.add(Style::paragraph(name, &chars, &para));
    }
    let styles = part(&doc, "word/styles.xml");
    for (id, name) in [
        ("Heading1", "<w:name w:val=\"heading 1\"/><w:aliases w:val=\"Kop 1\"/>"),
        ("Heading12", "<w:name w:val=\"Heading 1 2\"/>"),
        ("Verselong", "<w:name w:val=\"Verse long\"/>"),
        ("Title", "<w:name w:val=\"Title\"/><w:aliases w:val=\"title\"/>"),
    ] {
        let (_, style) = styles.split_once(&format!("w:styleId=\"{id}\">")).unwrap_or_else(|| panic!("{id}"));
        assert!(style.starts_with(name), "{id}: {}", &style[..100]);
    }
    assert_eq!(styles.matches("<w:outlineLvl w:val=\"0\"/>").count(), 2);
    assert!(styles.contains("<w:lang w:val=\"nl-NL\"/>"));
    let back = read(&to_docx(&doc, &Even, None), &[], &Even).unwrap().document;
    let names: Vec<_> = back.styles.numbers().map(|n| back.styles.get(n).unwrap().name.clone()).collect();
    assert_eq!(names[7..], ["Kop 1", "Heading 1 2", "Verse long", "title"]);
}

/// Files are the same for the same document, so that one can compare them.
#[test]
fn the_same_twice() {
    let doc = Document::from_text("Alpha\nbravo", false);
    assert_eq!(to_docx(&doc, &Even, None), to_docx(&doc, &Even, None));
}
