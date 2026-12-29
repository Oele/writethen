//! What went from a file without a question, or did not come in, until somebody looked for just that.

use super::*;
use crate::session::Session;

/// What a file says once this one was opened and saved, all its parts together, and what Save asks about.
fn again(file: &Opened) -> (String, Option<String>) {
    let written = to_docx(&file.document, &Even);
    let zip = crate::docx::zip::Zip::open(&written).unwrap();
    let parts = zip.names().map(|name| String::from_utf8_lossy(&zip.part(name).unwrap().bytes).into_owned());
    (parts.collect(), file.lost.said(Language::ENGLISH))
}

/// Those of these documents that lose what they are about without a question: what a document is called, its body,
/// and what the file has to say afterwards if nothing is asked.
fn silently<'a>(cases: &[(&'a str, String, &str)], parts: &[(&str, &str)]) -> Vec<&'a str> {
    let is_lost = |(_, body, wanted): &&(&str, String, &str)| {
        let (file, asked) = again(&opened(body, parts));
        asked.is_none() && !file.contains(wanted)
    };
    cases.iter().filter(is_lost).map(|(name, ..)| *name).collect()
}

fn run(looks: &str) -> String {
    format!("<w:p><w:r><w:rPr>{looks}</w:rPr><w:t>some text</w:t></w:r></w:p>")
}

fn paragraph(format: &str) -> String {
    format!("<w:p><w:pPr>{format}</w:pPr><w:r><w:t>some text</w:t></w:r></w:p>")
}

/// A field with `separate` and nothing behind it, as Word writes the box of a form.
fn shows_nothing(begin: &str, instruction: &str) -> String {
    let sign = |kind: &str, inside: &str| {
        format!("<w:r><w:fldChar w:fldCharType=\"{kind}\">{inside}</w:fldChar></w:r>")
    };
    let instruction = format!("<w:r><w:instrText xml:space=\"preserve\"> {instruction} </w:instrText></w:r>");
    sign("begin", begin) + &instruction + "<w:r/>" + &sign("separate", "") + &sign("end", "")
}

#[test]
fn boxes_of_a_form_whose_field_has_an_empty_result() {
    let tick = |on: u8| {
        let form = format!(
            "<w:ffData><w:name w:val=\"C\"/><w:enabled/><w:checkBox><w:sizeAuto/><w:default w:val=\"{on}\"/>
             </w:checkBox></w:ffData>"
        );
        shows_nothing(&form, "FORMCHECKBOX")
    };
    let t = |text: &str| format!("<w:r><w:t xml:space=\"preserve\">{text}</w:t></w:r>");
    let body = format!("<w:p>{}{}{}{}</w:p>", tick(1), t(" Yes "), tick(0), t(" No"));
    assert_eq!(text(&body), "☒ Yes ☐ No");
}

#[test]
fn signs_and_formulas_whose_field_has_an_empty_result() {
    let sign = |inside: &str| format!("<w:p><w:r><w:t>a</w:t></w:r>{inside}</w:p>");
    let cases = [
        ("a formula", sign(&shows_nothing("", "EQ \\f(1;2)")), "\\f(1;2)"),
        ("a simple formula", sign("<w:fldSimple w:instr=\" EQ \\f(1;2) \"/>"), "\\f(1;2)"),
        ("a sign", sign(&shows_nothing("", "SYMBOL 252 \\f \"Wingdings\"")), "✔"),
        ("a sign by its number in Unicode", sign(&field("SYMBOL 8364 \\u", "")), "€"),
    ];
    assert_eq!(silently(&cases, &[]), [""; 0]);
}

/// WriteNow makes none over 127 points, and shows and keeps those that a file has (BS1).
#[test]
fn letters_of_a_poster() {
    let size =
        |half_points: u32| run(&format!("<w:sz w:val=\"{half_points}\"/><w:szCs w:val=\"{half_points}\"/>"));
    let of = |half_points: u32| opened(&size(half_points), &[]);
    let read = |half_points: u32| of(half_points).document.body.paragraphs[0].format_at(0).size;
    assert_eq!([4, 5, 24, 288, 400].map(read), [2, 2, 12, 144, 200]);
    for half_points in [4, 5, 288, 289, 400] {
        let (file, asked) = again(&of(half_points));
        assert!(asked.is_none() && file.contains(&size(half_points)[10..40]), "{half_points}: {file}");
    }
    // As high as many pages: it is one that a page can hold, and that is asked about.
    let (file, asked) = again(&of(3276));
    assert!(asked.is_some() && file.contains("<w:sz w:val=\"254\"/>"), "{file}");
}

/// "Different first page" goes on in the sections behind a section break. Their first pages have no header in Word, and
/// get that of the other pages.
#[test]
fn first_pages_of_later_sections_without_a_header() {
    let header = |inside: &str| format!("<w:hdr {SPACES}>{inside}</w:hdr>");
    let relation = |i: u8| format!("<Relationship Id=\"h{i}\" Type=\"x/header\" Target=\"h{i}.xml\"/>");
    let relations = format!("<Relationships>{}{}</Relationships>", relation(1), relation(2));
    let (text, empty) = (header(&p("On every other page")), header("<w:p/>"));
    let parts = [
        ("word/_rels/document.xml.rels", relations.as_str()),
        ("word/h1.xml", text.as_str()),
        ("word/h2.xml", empty.as_str()),
    ];
    let of = |kind: &str, id: &str| format!("<w:headerReference w:type=\"{kind}\" r:id=\"{id}\"/>");
    let sheet =
        "<w:pgSz w:w=\"11906\" w:h=\"16838\"/><w:pgMar w:top=\"1440\" w:right=\"1440\" w:bottom=\"1440\"
        w:left=\"1440\" w:header=\"708\" w:footer=\"708\" w:gutter=\"0\"/>";
    let section = |bands: &str| format!("<w:sectPr>{bands}{sheet}<w:titlePg/></w:sectPr>");
    let file = |first: &str| {
        let one =
            section(first).replace("<w:titlePg/>", if first.contains("first") { "<w:titlePg/>" } else { "" });
        p("one") + &paragraph(&one) + &p("two") + &section(if first.contains("first") { "" } else { first })
    };
    let cases = [
        ("an empty one that goes on", of("default", "h1") + &of("first", "h2")),
        ("none at all", of("default", "h1")),
    ];
    let silent = cases.iter().filter(|(_, bands)| again(&opened(&file(bands), &parts)).1.is_none());
    assert_eq!(silent.map(|(name, _)| *name).collect::<Vec<_>>(), [""; 0]);
}

/// `*` for a note becomes 1, and each number behind it another.
#[test]
fn notes_with_a_mark_of_the_writers_own() {
    let notes = "<w:footnote w:id=\"2\"><w:p><w:r><w:t>* Of the University.</w:t></w:r></w:p></w:footnote>
        <w:footnote w:id=\"3\"><w:p><w:r><w:footnoteRef/></w:r><w:r><w:t>One.</w:t></w:r></w:p></w:footnote>";
    let body = "<w:p><w:r><w:t>By A. Writer</w:t></w:r>
        <w:r><w:footnoteReference w:customMarkFollows=\"1\" w:id=\"2\"/><w:t>*</w:t></w:r></w:p>
        <w:p><w:r><w:t>Text</w:t></w:r><w:r><w:footnoteReference w:id=\"3\"/></w:r></w:p>";
    let cases = [("a star", body.to_owned(), "customMarkFollows")];
    assert_eq!(silently(&cases, &[("footnotes", notes)]), [""; 0]);
}

/// docs/docx.md: "fonts for East Asian text where there is none" go without a word. Here there is some.
#[test]
fn fonts_of_chinese_text() {
    let said = "<w:r><w:rPr><w:rFonts w:hint=\"eastAsia\" w:ascii=\"Arial\" w:hAnsi=\"Arial\" w:eastAsia=\"KaiTi\"/></w:rPr>";
    let cases = [("the font of a run", format!("<w:p>{said}<w:t>中文</w:t></w:r></w:p>"), "KaiTi")];
    assert_eq!(silently(&cases, &[]), [""; 0]);
}

/// A photograph in the text: one with this in its `a:xfrm`, or one as before 2010 with this style and more beside it.
fn with_photograph(runs: &str) -> Opened {
    let names = "xmlns:wp=\"http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing\"
        xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\"
        xmlns:pic=\"http://schemas.openxmlformats.org/drawingml/2006/picture\"
        xmlns:o=\"urn:schemas-microsoft-com:office:office\"";
    let body = format!("<w:document {SPACES} {names}><w:body><w:p>{runs}</w:p></w:body></w:document>");
    let relations = "<Relationships><Relationship Id=\"r0\" Type=\"x/image\" Target=\"media/image1.jpeg\"/>
        <Relationship Id=\"r1\" Type=\"x/package\" Target=\"embeddings/Sheet1.xlsx\"/></Relationships>";
    let mut zip = ZipWriter::default();
    zip.add("word/document.xml", body.as_bytes());
    zip.add("word/_rels/document.xml.rels", relations.as_bytes());
    zip.add("word/media/image1.jpeg", &crate::pict::tests::a_jpeg());
    zip.add("word/embeddings/Sheet1.xlsx", b"a workbook");
    read(&zip.finish(), &[], &Even).unwrap()
}

fn old_picture(style: &str, more: &str) -> String {
    format!("<v:shape style=\"width:40pt;height:20pt{style}\" {more}><v:imagedata r:id=\"r0\"/></v:shape>")
}

#[test]
fn a_workbook_behind_a_picture() {
    let sheet = "<o:OLEObject Type=\"Embed\" ProgID=\"Excel.Sheet.12\" ShapeID=\"s\" DrawAspect=\"Content\" r:id=\"r1\"/>";
    let read = with_photograph(&format!("<w:r><w:object>{}{sheet}</w:object></w:r>", old_picture("", "")));
    assert_eq!(read.document.pictures().len(), 1);
    let (file, asked) = again(&read);
    assert!(asked.is_some() || file.contains("OLEObject"), "the workbook is gone without a question");
}

#[test]
fn pictures_that_stand_askew() {
    let new = |form: &str| {
        format!(
            "<w:r><w:drawing><wp:inline><wp:extent cx=\"508000\" cy=\"254000\"/><wp:docPr id=\"1\" name=\"P\"/>
             <a:graphic><a:graphicData><pic:pic><pic:blipFill><a:blip r:embed=\"r0\"/></pic:blipFill><pic:spPr>
             <a:xfrm {form}><a:ext cx=\"508000\" cy=\"254000\"/></a:xfrm></pic:spPr></pic:pic></a:graphicData>
             </a:graphic></wp:inline></w:drawing></w:r>"
        )
    };
    let old = |style: &str, more: &str| format!("<w:r><w:pict>{}</w:pict></w:r>", old_picture(style, more));
    let cases = [
        ("turned by 10 degrees", new("rot=\"600000\"")),
        ("turned by 45 degrees", new("rot=\"2700000\"")),
        ("of before 2010, turned", old(";rotation:30", "")),
        ("of before 2010, mirrored", old(";flip:x", "")),
        ("of before 2010, with a frame", old("", "stroked=\"t\" strokecolor=\"red\" strokeweight=\"3pt\"")),
    ];
    assert!(with_photograph(&new("")).lost.is_empty() && with_photograph(&old("", "")).lost.is_empty());
    let is_lost = |(_, runs): &&(&str, String)| with_photograph(runs).lost.is_empty();
    let silent: Vec<_> = cases.iter().filter(is_lost).map(|(name, _)| *name).collect();
    assert_eq!(silent, [""; 0]);
}

/// Things that Word shows, that do not come back, and that neither Save nor docs/docx.md says a word of.
#[test]
fn smaller_looks() {
    let line = |kind: &str| run(&format!("<w:u w:val=\"{kind}\"/>"));
    let table = |row: &str, cell: &str| {
        let grid = "<w:tblGrid><w:gridCol w:w=\"3000\"/></w:tblGrid>";
        let cells = format!("<w:tc><w:tcPr>{cell}</w:tcPr>{}</w:tc>", p("x"));
        format!("<w:tbl><w:tblPr/>{grid}<w:tr>{row}{cells}</w:tr></w:tbl><w:p/>")
    };
    let sheet = |of_header: u16| {
        format!(
            "<w:sectPr><w:headerReference w:type=\"default\" r:id=\"h\"/><w:pgSz w:w=\"11906\" w:h=\"16838\"/><w:pgMar w:top=\"1440\" w:right=\"1440\"
             w:bottom=\"1440\" w:left=\"1440\" w:header=\"{of_header}\" w:footer=\"708\" w:gutter=\"0\"/></w:sectPr>"
        )
    };
    let cases = [
        ("a wave below the text", line("wave"), "w:val=\"wave\""),
        ("a line below words only", line("words"), "w:val=\"words\""),
        ("dots and dashes", line("dotDash"), "w:val=\"dotDash\""),
        ("letters 0.15 points closer", run("<w:spacing w:val=\"-3\"/>"), "<w:spacing w:val=\"-3\"/>"),
        ("letters spread over the line", paragraph("<w:jc w:val=\"distribute\"/>"), "\"distribute\""),
        (
            "a line at a tab stop",
            paragraph("<w:tabs><w:tab w:val=\"bar\" w:pos=\"2000\"/></w:tabs>"),
            "w:val=\"bar\"",
        ),
        ("a row that is hidden", table("<w:trPr><w:hidden/></w:trPr>", ""), "<w:hidden/>"),
        (
            "a row with a shade of its own",
            table("<w:tblPrEx><w:shd w:val=\"clear\" w:fill=\"FF0000\"/></w:tblPrEx>", ""),
            "FF0000",
        ),
        ("stripes in a cell", table("", "<w:shd w:val=\"diagStripe\" w:color=\"FF0000\"/>"), "diagStripe"),
        ("headers at another height", p("one") + &paragraph(&sheet(300)) + &p("two") + &sheet(1000), "1000"),
        (
            "the grid of lines of Chinese pages",
            p("中文") + "<w:sectPr><w:docGrid w:type=\"lines\" w:linePitch=\"312\"/></w:sectPr>",
            "linePitch",
        ),
    ];
    assert_eq!(silently(&cases, &[]), [""; 0]);
}

/// The marks of a link or a field are looked for from the paragraph's end, and no further than they go: 16,000 fields in
/// one took a minute.
#[test]
fn many_fields_in_a_paragraph() {
    let one =
        "<w:fldSimple w:instr=\" SEQ a \"><w:r><w:t>1</w:t></w:r></w:fldSimple><w:r><w:t> x </w:t></w:r>";
    let read = opened(&format!("<w:p>{}</w:p>", one.repeat(6000)), &[]);
    assert_eq!(read.document.body.paragraphs[0].text().len(), 2 * 6000);
    let (file, asked) = again(&read);
    assert_eq!((file.matches("SEQ a").count(), asked), (6000, None));
}

/// Chinese, Japanese and Korean letters have a font of their own beside the one of the others.
#[test]
fn a_font_beside_the_other() {
    let of = |look: &str, text: &str| {
        format!("<w:p><w:r><w:rPr><w:rFonts {look}/></w:rPr><w:t>{text}</w:t></w:r></w:p>")
    };
    let both = "w:hint=\"eastAsia\" w:ascii=\"Arial\" w:hAnsi=\"Arial\" w:eastAsia=\"KaiTi\"";
    let read = opened(&of(both, "“中文”"), &[]);
    let format = read.document.body.paragraphs[0].format_at(0).clone();
    assert_eq!((&*format.font, format.exact.east_asian.as_deref()), ("Arial", Some("KaiTi")));
    let fonts = "<w:rFonts w:hint=\"eastAsia\" w:ascii=\"Arial\" w:hAnsi=\"Arial\" w:cs=\"Arial\" w:eastAsia=\"KaiTi\"/>";
    assert!(again(&read).0.contains(fonts));
    // Every document of Word names one, and without such a letter it is nothing to keep.
    let read = opened(&of(both, "“text”"), &[]);
    assert_eq!(read.document.body.paragraphs[0].format_at(0).exact, crate::format::Exact::default());
    // The one that somebody chooses is that of all letters.
    let mut read = opened(&of(both, "中文"), &[]);
    let mut session = Session::open(read.document, Even);
    session.key("alt+a").unwrap();
    session.font("Songti SC");
    read.document = session.document();
    assert!(again(&read).0.contains("w:eastAsia=\"Songti SC\""));
}

/// The fonts of the theme for these letters: one for all of them, or the one of the language that the settings name.
#[test]
fn east_asian_fonts_of_a_theme() {
    let theme = |ea: &str| {
        format!(
            "<a:theme xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\"><a:minorFont><a:latin typeface=\"Calibri\"/>
             <a:ea typeface=\"{ea}\"/><a:font script=\"Jpan\" typeface=\"Mincho\"/><a:font script=\"Hans\" typeface=\"SimSun\"/>
             </a:minorFont></a:theme>"
        )
    };
    let settings = "<w:themeFontLang w:val=\"en-US\" w:eastAsia=\"zh-CN\"/>";
    let body = "<w:p><w:r><w:rPr><w:rFonts w:asciiTheme=\"minorHAnsi\" w:eastAsiaTheme=\"minorEastAsia\"/></w:rPr><w:t>中</w:t></w:r></w:p>";
    for (ea, wanted) in [("", "SimSun"), ("DengXian", "DengXian")] {
        let read = opened(body, &[("theme", &theme(ea)), ("settings", settings)]);
        let format = read.document.body.paragraphs[0].format_at(0).clone();
        assert_eq!((&*format.font, format.exact.east_asian.as_deref()), ("Calibri", Some(wanted)));
    }
}
