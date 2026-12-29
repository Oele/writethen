mod again;
mod damage;
mod monkey;
mod pictures;
mod review;
mod tables;

use std::sync::Arc;

use super::*;
use crate::document::Story;
use crate::docx::zip::ZipWriter;
use crate::docx::{OWN_STYLES, to_docx};
use crate::format::{Alignment, CharFormat, LineSpacing, TabKind, VerticalPosition};
use crate::rtf_read::tests::{Even, Numbers, differ, none_differs, of_the_lab};
use crate::sections::tests::{bands_differ, without_bands};
use crate::style::{StyleKind, affects};
use crate::units::Twips;
use crate::words::Language;

const SPACES: &str = "xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\" \
    xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" \
    xmlns:m=\"http://schemas.openxmlformats.org/officeDocument/2006/math\" \
    xmlns:mc=\"http://schemas.openxmlformats.org/markup-compatibility/2006\" \
    xmlns:wps=\"http://schemas.microsoft.com/office/word/2010/wordprocessingShape\" \
    xmlns:v=\"urn:schemas-microsoft-com:vml\"";

/// A file with this in its body, and with other parts: `styles`, `numbering`, `settings`, `footnotes`, …, each
/// with what stands in it, or whole if its name has an ending.
fn file(body: &str, parts: &[(&str, &str)]) -> Vec<u8> {
    let mut zip = ZipWriter::default();
    zip.add("[Content_Types].xml", b"<Types/>");
    zip.add(
        "word/document.xml",
        format!("<w:document {SPACES}><w:body>{body}</w:body></w:document>").as_bytes(),
    );
    for (name, text) in parts {
        match name.contains('.') {
            true => zip.add(name, text.as_bytes()),
            false => {
                let text = format!("<w:{name} {SPACES}>{text}</w:{name}>");
                zip.add(&format!("word/{name}.xml"), text.as_bytes());
            }
        }
    }
    zip.finish()
}

fn opened(body: &str, parts: &[(&str, &str)]) -> Opened {
    read(&file(body, parts), &[], &Even).unwrap_or_else(|e| panic!("{e:?}"))
}

/// A story's paragraphs, one a line.
fn lines(story: &Story) -> String {
    story.paragraphs.iter().map(|p| p.text()).collect::<Vec<&str>>().join("\n")
}

/// The text of a body with these paragraphs.
fn text(body: &str) -> String {
    lines(&opened(body, &[]).document.body)
}

/// A paragraph with this text.
fn p(text: &str) -> String {
    format!("<w:p><w:r><w:t>{text}</w:t></w:r></w:p>")
}

#[test]
fn what_is_opened() {
    let refused = |data: &[u8]| read(data, &[], &Even).err();
    assert_eq!(refused(b""), Some(Refusal::Damaged));
    assert_eq!(refused(b"PK\x03\x04 and no more"), Some(Refusal::Damaged));
    let mut sheet = ZipWriter::default();
    sheet.add("[Content_Types].xml", b"<Types/>");
    sheet.add("xl/workbook.xml", b"<workbook/>");
    assert_eq!(refused(&sheet.finish()), Some(Refusal::Damaged));
    assert_eq!(text(""), "");
    assert_eq!(text(&p("a")), "a");
}

#[test]
fn characters() {
    let of = |inside: &str| text(&format!("<w:p><w:r>{inside}</w:r></w:p>"));
    // Spaces at the ends are text only if the file says so.
    assert_eq!(of("<w:t> a </w:t><w:t xml:space=\"preserve\"> b </w:t>"), "a b ");
    assert_eq!(of("<w:t>a&amp;b&#8364;&#x1F600;</w:t>"), "a&b€😀");
    assert_eq!(of("<w:t>a\nb</w:t>"), "a b");
    assert_eq!(of("<w:t>a</w:t><w:tab/><w:t>b</w:t><w:noBreakHyphen/><w:softHyphen/>"), "a\tb\u{2011}\u{ad}");
    // What Word keeps as it is stays, also what Mac OS Roman lacks.
    assert_eq!(of("<w:t>\u{2009}\u{202f}\u{a0}\u{200d}αя漢</w:t>"), "\u{2009}\u{202f}\u{a0}\u{200d}αя漢");
    // The document's own signs for notes and fields cannot come in from outside.
    assert_eq!(of("<w:t>a\u{e000}\u{e010}b</w:t>"), "a\u{fffd}\u{fffd}b");
    // Unknown things around text do not take it along.
    assert_eq!(text("<w:p><w:smartTag><w:new><w:r><w:t>a</w:t></w:r></w:new></w:smartTag></w:p>"), "a");
}

#[test]
fn signs_of_fonts() {
    let sign = |font: &str, code: &str| {
        let body = format!("<w:p><w:r><w:sym w:font=\"{font}\" w:char=\"{code}\"/></w:r></w:p>");
        let doc = opened(&body, &[]).document;
        let p = &doc.body.paragraphs[0];
        let c = p.text().chars().next().unwrap();
        crate::mac_roman::shown_in(&p.runs()[0].format.font, c)
    };
    assert_eq!(sign("Symbol", "F061"), 'α');
    assert_eq!(sign("Wingdings", "F04A"), '☺');
    assert_eq!(sign("Wingdings", "F0E0"), '→');
    // One that only its font can show.
    assert_eq!(sign("Webdings", "F045"), '\u{f045}');
    assert_eq!(sign("Arial", "00E9"), 'é');
}

#[test]
fn looks() {
    let of = |props: &str| {
        let body = format!("<w:p><w:r><w:rPr>{props}</w:rPr><w:t>a</w:t></w:r></w:p>");
        let doc = opened(&body, &[]).document;
        doc.body.paragraphs[0].runs()[0].format.clone()
    };
    // What a text is in without a word on it.
    let plain = of("");
    assert_eq!((&*plain.font, plain.size), ("Times New Roman", 10));
    let f = of(
        "<w:rFonts w:ascii=\"Arial\" w:hAnsi=\"Arial\"/><w:b/><w:i w:val=\"true\"/><w:strike/><w:sz w:val=\"25\"/>",
    );
    assert_eq!((&*f.font, f.size, f.bold, f.italic, f.strike), ("Arial", 12, true, true, true));
    let f = of("<w:b w:val=\"0\"/><w:i w:val=\"off\"/><w:outline/><w:shadow/><w:color w:val=\"FF8000\"/>");
    assert_eq!((f.bold, f.italic, f.outline, f.shadow), (false, false, true, true));
    assert_eq!(f.color, Rgb { red: 0xffff, green: 0x8080, blue: 0 });
    for (kind, is) in [
        ("single", Underline::Single),
        ("words", Underline::Single),
        ("wave", Underline::Single),
        ("double", Underline::Double),
        ("dottedHeavy", Underline::Dotted),
        ("dashLong", Underline::Dashed),
        ("thick", Underline::Thick),
        ("none", Underline::None),
    ] {
        assert_eq!(of(&format!("<w:u w:val=\"{kind}\"/>")).underline, is, "{kind}");
    }
    assert_eq!(of("<w:position w:val=\"6\"/>").vertical, VerticalPosition::Superscript(3));
    assert!(matches!(of("<w:vertAlign w:val=\"subscript\"/>").vertical, VerticalPosition::Subscript(_)));
    assert!(of("<w:spacing w:val=\"-10\"/>").condense && of("<w:spacing w:val=\"30\"/>").extend);
    // Capitals by format stay the letters that were typed.
    assert_eq!(text("<w:p><w:r><w:rPr><w:caps/></w:rPr><w:t>Nato</w:t></w:r></w:p>"), "Nato");
}

const SHEET: &str = "<w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:ascii=\"Calibri\"/><w:sz w:val=\"22\"/></w:rPr>
    </w:rPrDefault><w:pPrDefault><w:pPr><w:spacing w:line=\"360\" w:lineRule=\"exact\"/></w:pPr></w:pPrDefault>
    </w:docDefaults>
    <w:style w:type=\"paragraph\" w:default=\"1\" w:styleId=\"a\"><w:name w:val=\"Normal\"/></w:style>
    <w:style w:type=\"paragraph\" w:styleId=\"1\"><w:name w:val=\"heading 1\"/><w:basedOn w:val=\"a\"/>
    <w:next w:val=\"a\"/><w:qFormat/><w:pPr><w:keepNext/><w:jc w:val=\"center\"/></w:pPr>
    <w:rPr><w:b/><w:sz w:val=\"32\"/></w:rPr></w:style>
    <w:style w:type=\"paragraph\" w:customStyle=\"1\" w:styleId=\"Vers\"><w:name w:val=\"vers\"/>
    <w:basedOn w:val=\"1\"/><w:rPr><w:i/></w:rPr></w:style>
    <w:style w:type=\"paragraph\" w:styleId=\"9\"><w:name w:val=\"heading 9\"/><w:semiHidden/><w:qFormat/></w:style>
    <w:style w:type=\"character\" w:customStyle=\"1\" w:styleId=\"1Char\"><w:name w:val=\"heading 1 Char\"/>
    <w:link w:val=\"1\"/><w:rPr><w:b/></w:rPr></w:style>
    <w:style w:type=\"character\" w:styleId=\"Strong\"><w:name w:val=\"Strong\"/><w:qFormat/>
    <w:rPr><w:b/><w:bCs/></w:rPr></w:style>
    <w:style w:type=\"table\" w:styleId=\"T\"><w:name w:val=\"Table Grid\"/><w:qFormat/></w:style>";

fn styled(style: &str, runs: &str) -> String {
    format!("<w:p><w:pPr><w:pStyle w:val=\"{style}\"/></w:pPr>{runs}</w:p>")
}

#[test]
fn styles() {
    let body =
        styled("Vers", "<w:r><w:t>a</w:t></w:r>") + &p("b") + &styled("gone", "<w:r><w:t>c</w:t></w:r>");
    let doc = opened(&body, &[("styles", SHEET)]).document;
    let names: Vec<&str> =
        doc.styles.numbers().filter(|n| *n > 7).map(|n| doc.styles.get(n).unwrap().name.as_str()).collect();
    // Those that Word shows, or that the text has, and what they are based on.
    assert_eq!(names, ["Heading 1", "vers", "Strong"]);
    let [vers, normal, gone] = &doc.body.paragraphs[..] else { panic!("three") };
    let style = doc.styles.get(vers.format.style).unwrap();
    assert_eq!(
        (style.name.as_str(), doc.styles.get(style.based_on).unwrap().name.as_str()),
        ("vers", "Heading 1")
    );
    let f = &vers.runs()[0].format;
    assert_eq!((&*f.font, f.size, f.bold, f.italic), ("Calibri", 16, true, true));
    assert_eq!(vers.format.alignment, Alignment::Center);
    assert_eq!(vers.format.line_spacing, LineSpacing::Fixed(Twips(360)));
    for p in [normal, gone] {
        assert_eq!((p.format.style, p.runs()[0].format.size, p.runs()[0].format.bold), (0, 11, false));
    }
    let heading = doc.styles.numbers().find(|n| doc.styles.get(*n).unwrap().name == "Heading 1").unwrap();
    assert_eq!(doc.styles.get(heading).unwrap().next, 1);
}

/// Bold in bold is plain, whether the paragraph's style or a direct format says it last (17.7.3).
#[test]
fn looks_that_turn_each_other_off() {
    let of = |style: &str, props: &str| {
        let body = styled(style, &format!("<w:r><w:rPr>{props}</w:rPr><w:t>a</w:t></w:r>"));
        opened(&body, &[("styles", SHEET)]).document.body.paragraphs[0].runs()[0].format.bold
    };
    let strong = "<w:rStyle w:val=\"Strong\"/>";
    assert!(of("1", "") && of("a", strong) && !of("1", strong) && !of("a", ""));
    assert!(of("1", &format!("{strong}<w:b/>")) && !of("a", &format!("{strong}<w:b w:val=\"0\"/>")));
    assert!(!of("1", "<w:b w:val=\"0\"/>"));
}

#[test]
fn rulers() {
    let of = |props: &str| {
        let body = format!("<w:p><w:pPr>{props}</w:pPr><w:r><w:t>a</w:t></w:r></w:p>");
        opened(&body, &[]).document.body.paragraphs[0].format.clone()
    };
    let plain = of("");
    assert_eq!((plain.left_margin.0, plain.first_line.0, plain.right_margin.0), (1440, 1440, 1440));
    let f = of("<w:tabs><w:tab w:val=\"right\" w:leader=\"dot\" w:pos=\"4000\"/><w:tab w:val=\"left\" w:pos=\"2000\"/>
        <w:tab w:val=\"bar\" w:pos=\"3000\"/></w:tabs><w:spacing w:before=\"99\" w:line=\"300\" w:lineRule=\"atLeast\"/>
        <w:ind w:left=\"720\" w:right=\"360\" w:hanging=\"360\"/><w:jc w:val=\"both\"/>");
    assert_eq!((f.left_margin.0, f.first_line.0, f.right_margin.0), (2160, 1800, 1800));
    assert_eq!((f.alignment, f.line_spacing), (Alignment::Justify, LineSpacing::Flexible(Twips(300))));
    let tabs: Vec<_> = f.tabs.iter().map(|t| (t.position.0, t.kind)).collect();
    assert_eq!(tabs[..2], [(3440, TabKind::Left), (5440, TabKind::Right)]);
    // As the Strict form has it, with its other names and with units.
    let f = of("<w:ind w:start=\"0.5in\" w:end=\"18pt\" w:firstLine=\"1cm\"/><w:jc w:val=\"end\"/>");
    assert_eq!((f.left_margin.0, f.first_line.0, f.right_margin.0), (2160, 2725, 1800));
    assert_eq!(f.alignment, Alignment::Right);
    assert_eq!(of("<w:bidi/>").alignment, Alignment::Right);
    assert_eq!(of("<w:bidi/><w:jc w:val=\"right\"/>").alignment, Alignment::Left);
}

#[test]
fn breaks() {
    let br = |kind: &str| format!("<w:r><w:br w:type=\"{kind}\"/></w:r>");
    let of = |body: &str| {
        let doc = opened(body, &[]).document;
        doc.body.paragraphs.iter().map(|p| (p.text().to_owned(), p.break_before)).collect::<Vec<_>>()
    };
    let is = |text: &str, kind: Break| (text.to_owned(), kind);
    // A break alone in a paragraph, at the end of one, and in the midst of one.
    assert_eq!(
        of(&format!("{}<w:p>{}</w:p>{}", p("a"), br("page"), p("b"))),
        [is("a", Break::None), is("b", Break::Page)]
    );
    assert_eq!(
        of(&format!("<w:p><w:r><w:t>a</w:t></w:r>{}</w:p>{}", br("page"), p("b"))),
        [is("a", Break::None), is("b", Break::Page)]
    );
    assert_eq!(
        of(&format!("<w:p><w:r><w:t>a</w:t></w:r>{}<w:r><w:t>b</w:t></w:r></w:p>", br("column"))),
        [is("a", Break::None), is("b", Break::Column)]
    );
    assert_eq!(
        of(&(p("a") + "<w:p><w:pPr><w:pageBreakBefore/></w:pPr><w:r><w:t>b</w:t></w:r></w:p>")),
        [is("a", Break::None), is("b", Break::Page)]
    );
    // Word has one page for these, and two where there is as much as an empty paragraph behind it.
    let last = |end: &str| of(&format!("<w:p><w:r><w:t>a</w:t></w:r>{end}</w:p>"));
    assert_eq!(last(&br("page")), [is("a", Break::None)]);
    assert_eq!(last(&format!("</w:p><w:p>{}", br("page"))), [is("a", Break::None)]);
    assert_eq!(
        last(&format!("</w:p><w:p>{}</w:p><w:p>", br("page"))),
        [is("a", Break::None), is("", Break::Page)]
    );
    assert_eq!(
        last("</w:p><w:p><w:pPr><w:pageBreakBefore/></w:pPr>"),
        [is("a", Break::None), is("", Break::Page)]
    );
    assert_eq!(of(&format!("<w:p>{}</w:p>", br("page"))), [is("", Break::None)]);
    // A line that ends within a paragraph, as RTF's.
    assert_eq!(text("<w:p><w:r><w:t>a</w:t><w:br/><w:t>b\u{2028}c</w:t></w:r></w:p>"), "a\nb\nc");
}

#[test]
fn numbered_lists() {
    let numbering = "<w:abstractNum w:abstractNumId=\"4\">
        <w:lvl w:ilvl=\"0\"><w:start w:val=\"1\"/><w:numFmt w:val=\"decimal\"/><w:lvlText w:val=\"%1.\"/>
        <w:pPr><w:ind w:left=\"720\" w:hanging=\"360\"/></w:pPr></w:lvl>
        <w:lvl w:ilvl=\"1\"><w:start w:val=\"1\"/><w:numFmt w:val=\"lowerLetter\"/><w:lvlText w:val=\"%1%2)\"/>
        <w:suff w:val=\"space\"/></w:lvl></w:abstractNum>
        <w:abstractNum w:abstractNumId=\"5\"><w:lvl w:ilvl=\"0\"><w:numFmt w:val=\"bullet\"/>
        <w:lvlText w:val=\"\u{f0b7}\"/><w:rPr><w:rFonts w:ascii=\"Symbol\" w:hAnsi=\"Symbol\"/></w:rPr></w:lvl>
        </w:abstractNum>
        <w:num w:numId=\"1\"><w:abstractNumId w:val=\"4\"/></w:num>
        <w:num w:numId=\"2\"><w:abstractNumId w:val=\"5\"/></w:num>
        <w:num w:numId=\"3\"><w:abstractNumId w:val=\"4\"/><w:lvlOverride w:ilvl=\"0\"><w:startOverride w:val=\"7\"/>
        </w:lvlOverride></w:num>";
    let item = |list: u8, level: u8, text: &str| {
        let list = format!("<w:numPr><w:ilvl w:val=\"{level}\"/><w:numId w:val=\"{list}\"/></w:numPr>");
        format!("<w:p><w:pPr>{list}</w:pPr><w:r><w:t>{text}</w:t></w:r></w:p>")
    };
    let items = [(1, 0), (1, 1), (1, 1), (1, 0), (1, 1), (2, 0), (3, 0), (0, 0), (9, 0)];
    let body: String = items.iter().map(|&(list, level)| item(list, level, "x")).collect();
    let doc = opened(&body, &[("numbering", numbering)]).document;
    assert_eq!(lines(&doc.body), "1.\tx\n1a) x\n1b) x\n2.\tx\n2a) x\n•\tx\n7.\tx\nx\nx");
    let f = &doc.body.paragraphs[0].format;
    assert_eq!((f.left_margin.0, f.first_line.0), (2160, 1800));
    // An item without text has its number too.
    let doc = opened(
        "<w:p><w:pPr><w:numPr><w:numId w:val=\"1\"/></w:numPr></w:pPr></w:p>",
        &[("numbering", numbering)],
    );
    assert_eq!(lines(&doc.document.body), "1.\t");
}

/// A field in pieces, as Word writes it.
fn field(instruction: &str, result: &str) -> String {
    let char = |kind: &str| format!("<w:r><w:fldChar w:fldCharType=\"{kind}\"/></w:r>");
    let end = char("end");
    let separate = if result.is_empty() { String::new() } else { char("separate") + result };
    format!("{}<w:r><w:instrText>{instruction}</w:instrText></w:r>{separate}{end}", char("begin"))
}

#[test]
fn fields() {
    let t = |text: &str| format!("<w:r><w:t>{text}</w:t></w:r>");
    let of = |inside: &str| text(&format!("<w:p>{inside}</w:p>"));
    assert_eq!(of(&field(" PAGE \\* MERGEFORMAT ", &t("7"))), "\u{e010}");
    assert_eq!(of(&field("PAGE", "")), "\u{e010}");
    assert_eq!(of(&format!("<w:fldSimple w:instr=\" DATE \">{}</w:fldSimple>", t("1-1"))), "\u{e011}");
    assert_eq!(of(&field("TIME", &t("12:00"))), "\u{e012}");
    // Others are what they showed last.
    assert_eq!(of(&(field("REF a", &(t("b") + &t("c"))) + &t("d"))), "bcd");
    assert_eq!(
        of(&field(
            &format!("IF </w:instrText></w:r>{}<w:r><w:instrText> = 1", field("PAGE", &t("3"))),
            &t("x")
        )),
        "x"
    );
    assert_eq!(of(&field("FORMCHECKBOX", "")), "☐");
    assert_eq!(of(&field("SYMBOL 74 \\f \"Wingdings\"", "")), "☺");
    // One without its end does not take the rest of the text along.
    let begin = "<w:r><w:fldChar w:fldCharType=\"begin\"/></w:r><w:r><w:instrText>PAGE</w:instrText></w:r>";
    assert_eq!(text(&format!("<w:p>{begin}</w:p>{}", p("b"))).lines().last(), Some("\u{e010}b"));
}

#[test]
fn links() {
    let link = |to: &str, shown: &str| {
        let relations = format!(
            "<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">
             <Relationship Id=\"r1\" Type=\"x/hyperlink\" Target=\"{to}\" TargetMode=\"External\"/></Relationships>"
        );
        let body =
            format!("<w:p><w:hyperlink r:id=\"r1\">{}</w:hyperlink></w:p>", &p(shown)[5..p(shown).len() - 6]);
        let opened = opened(&body, &[("word/_rels/document.xml.rels", &relations)]);
        assert_eq!(lines(&opened.document.body), shown);
        opened.left_out.links
    };
    assert_eq!(link("https://example.org/", "example.org"), 0);
    assert_eq!(link("mailto:a@example.org", "a@example.org"), 0);
    assert_eq!(link("https://example.org/a", "here"), 1);
}

#[test]
fn tracked_changes() {
    let r = |text: &str| format!("<w:r><w:t xml:space=\"preserve\">{text}</w:t></w:r>");
    let gone = "<w:r><w:delText>gone</w:delText></w:r>";
    let body = format!(
        "<w:p>{}<w:ins>{}</w:ins><w:del>{gone}</w:del><w:moveFrom>{}</w:moveFrom><w:moveTo>{}</w:moveTo></w:p>",
        r("a "),
        r("new "),
        r("elsewhere"),
        r("moved")
    );
    let read = opened(&body, &[]);
    assert_eq!((lines(&read.document.body).as_str(), read.left_out.deletions), ("a new moved", 1));
    // The end of a paragraph that was taken out.
    let body = format!("<w:p><w:pPr><w:rPr><w:del/></w:rPr></w:pPr>{}</w:p>{}", r("a "), p("b"));
    assert_eq!(text(&body), "a b");
}

#[test]
fn text_boxes_and_others() {
    let inside = format!("<w:txbxContent>{}{}</w:txbxContent>", p("in"), p("box"));
    let body = format!(
        "<w:p><w:r><w:t>a</w:t></w:r><w:r><mc:AlternateContent><mc:Choice Requires=\"wps\"><w:drawing>{inside}</w:drawing>
         </mc:Choice><mc:Fallback><w:pict>{inside}</w:pict></mc:Fallback></mc:AlternateContent></w:r>
         <w:r><w:t>b</w:t></w:r></w:p>{}",
        p("c")
    );
    let read = opened(&body, &[]);
    assert_eq!(lines(&read.document.body), "ab\nin\nbox\nc");
    assert_eq!(read.left_out, LeftOut::default());
    // In a cell they are as wide as that.
    let cell = format!("<w:tc><w:p><w:r><w:t>a</w:t></w:r><w:r><w:pict>{inside}</w:pict></w:r></w:p></w:tc>");
    let doc = opened(&format!("<w:tbl><w:tr>{cell}</w:tr></w:tbl>{}", p("c")), &[]).document;
    let table = doc.body.paragraphs[0].table_before.as_ref().unwrap();
    let rulers: Vec<_> = table.cells[0].story.paragraphs.iter().map(|p| &p.format).collect();
    assert_eq!((rulers[0].left_margin, rulers[0].style), (Twips(55), crate::style::BODY));
    assert_eq!(rulers[1..], [rulers[0]; 2]);
    // Only for programs that know what this one does not.
    let body =
        body.replace("Requires=\"wps\"", "Requires=\"new\"").replacen("<w:t>in</w:t>", "<w:t>new</w:t>", 1);
    assert_eq!(text(&body), "ab\nin\nbox\nc");
    // A drawing without text, and a picture.
    let shape = "<w:p><w:r><w:pict><v:rect/></w:pict></w:r><w:r><w:pict><v:imagedata/></w:pict></w:r></w:p>";
    let left_out = opened(shape, &[]).left_out;
    assert_eq!((left_out.drawings, left_out.pictures), (1, 1));
    let ruby = "<w:p><w:r><w:ruby><w:rt><w:r><w:t>kan</w:t></w:r></w:rt><w:rubyBase><w:r><w:t>漢</w:t></w:r></w:rubyBase></w:ruby></w:r></w:p>";
    assert_eq!(text(ruby), "漢(kan)");
    // What Word makes of :-) as somebody types it.
    let smile = "<w:p><w:r><mc:AlternateContent><mc:Choice Requires=\"w16se\"><w16se:symEx w16se:char=\"1F60A\"/></mc:Choice>\
        <mc:Fallback><w:t>\u{1f60a}</w:t></mc:Fallback></mc:AlternateContent></w:r></w:p>";
    let read = opened(smile, &[]);
    assert_eq!(lines(&read.document.body), "\u{1f60a}");
    assert!(read.lost.is_empty());
    let alone = "<w:p><w:r><w16se:symEx w16se:font=\"Cambria Math\" w16se:char=\"0001D7D8\"/><w:t>1</w:t></w:r></w:p>";
    assert_eq!(text(alone), "\u{1d7d8}1");
}

#[test]
fn a_letter_higher_than_its_line() {
    let body = format!(
        "<w:p><w:pPr><w:framePr w:dropCap=\"drop\" w:lines=\"3\"/></w:pPr><w:r><w:t>O</w:t></w:r></w:p>{}",
        p("nce upon a time")
    );
    assert_eq!(text(&body), "Once upon a time");
}

#[test]
fn formulas() {
    let r = |text: &str| format!("<m:r><m:t>{text}</m:t></m:r>");
    let of = |inside: &str| text(&format!("<w:p><m:oMath>{inside}</m:oMath></w:p>"));
    assert_eq!(of(&format!("<m:f><m:num>{}</m:num><m:den>{}</m:den></m:f>", r("a+b"), r("2"))), "(a+b)/2");
    assert_eq!(of(&format!("<m:sSup><m:e>{}</m:e><m:sup>{}</m:sup></m:sSup>", r("x"), r("2"))), "x^2");
    assert_eq!(of(&format!("<m:rad><m:deg/><m:e>{}</m:e></m:rad>", r("xy"))), "√(xy)");
    let sum =
        "<m:nary><m:naryPr><m:chr m:val=\"∑\"/></m:naryPr><m:sub>".to_owned() + &r("i=1") + "</m:sub><m:sup>";
    assert_eq!(of(&(sum + &r("n") + "</m:sup><m:e>" + &r("i") + "</m:e></m:nary>")), "∑_(i=1)^n i");
    assert_eq!(opened(&format!("<w:p><m:oMath>{}</m:oMath></w:p>", r("x")), &[]).left_out.formulas, 1);
}

#[test]
fn the_page() {
    let sect = "<w:sectPr><w:pgSz w:w=\"16838\" w:h=\"11906\" w:orient=\"landscape\"/>
        <w:pgMar w:top=\"1000\" w:right=\"2000\" w:bottom=\"1200\" w:left=\"1440\" w:header=\"300\" w:footer=\"300\"
        w:gutter=\"0\"/><w:pgNumType w:start=\"5\"/><w:cols w:num=\"2\" w:space=\"400\"/></w:sectPr>";
    let doc = opened(
        &(p("a") + sect),
        &[("settings", "<w:printFractionalCharacterWidth/><w:mirrorMargins/><w:footnotePr><w:numStart w:val=\"3\"/></w:footnotePr>")],
    )
    .document;
    assert_eq!((doc.paper.full_width().0, doc.paper.height.0, doc.paper.columns), (16840, 11900, 2));
    assert_eq!((doc.numbering.first_page, doc.numbering.first_note, doc.paper.alternate), (5, 3, true));
    // Lines would end elsewhere without that.
    assert!(
        doc.paper.fractional && read(&to_docx(&doc, &Even), &[], &Even).unwrap().document.paper.fractional
    );
}

/// With Fractional Widths a header and the rows of a table are as high as their text is with them.
#[test]
fn as_high_as_with_its_widths() {
    struct Wide([f64; 2]);
    impl Metrics for Wide {
        fn advance(&self, _: &CharFormat, _: char) -> f64 {
            self.0[0]
        }
        fn fractional_advance(&self, _: &CharFormat, _: char) -> f64 {
            self.0[1]
        }
    }
    let text = p(&"word ".repeat(60));
    let body = format!(
        "<w:tbl><w:tblGrid><w:gridCol w:w=\"9000\"/></w:tblGrid><w:tr><w:tc>{text}</w:tc></w:tr></w:tbl>"
    ) + &p("a")
        + "<w:sectPr><w:headerReference w:type=\"default\" r:id=\"h\"/><w:footerReference w:type=\"default\" r:id=\"h\"/>\
           </w:sectPr>";
    let relations =
        "<Relationships><Relationship Id=\"h\" Type=\"x/header\" Target=\"head.xml\"/></Relationships>";
    let head = format!("<w:hdr {SPACES}>{text}{text}{text}</w:hdr>");
    let read = |settings: &str, widths: [f64; 2]| {
        let parts =
            [("settings", settings), ("word/_rels/document.xml.rels", relations), ("word/head.xml", &head)];
        let doc = read(&file(&body, &parts), &[], &Wide(widths)).unwrap().document;
        let table = doc.body.paragraphs.iter().find_map(|p| p.table_before.as_ref()).unwrap();
        (doc.paper.header.0, doc.paper.footer.0, table.rect.bottom)
    };
    let on = "<w:printFractionalCharacterWidth/>";
    let (narrow, wide) = (read("", [3.0, 9.0]), read("", [9.0, 3.0]));
    assert!(narrow.0 < wide.0 && narrow.2 < wide.2, "{narrow:?} {wide:?}");
    assert_eq!((read(on, [3.0, 9.0]), read(on, [9.0, 3.0])), (wide, narrow));
}

#[test]
fn notes_and_bands() {
    let r = |text: &str| format!("<w:r><w:t>{text}</w:t></w:r>");
    let body = format!(
        "<w:p>{}<w:r><w:footnoteReference w:id=\"2\"/></w:r>{}<w:r><w:endnoteReference w:id=\"1\"/></w:r></w:p>
         <w:sectPr><w:headerReference w:type=\"default\" r:id=\"h1\"/></w:sectPr>",
        r("a"),
        r("b")
    );
    let note = |kind: &str, id: u8, text: &str| {
        format!("<w:{kind} w:id=\"{id}\"><w:p><w:r><w:{kind}Ref/></w:r>{}</w:p></w:{kind}>", r(text))
    };
    let separator =
        "<w:footnote w:type=\"separator\" w:id=\"0\"><w:p><w:r><w:t>line</w:t></w:r></w:p></w:footnote>";
    let footnotes = separator.to_owned() + &note("footnote", 2, "foot");
    let relations =
        "<Relationships><Relationship Id=\"h1\" Type=\"x/header\" Target=\"head.xml\"/></Relationships>";
    let head = format!("<w:hdr {SPACES}>{}</w:hdr>", p("top"));
    let doc = opened(
        &body,
        &[
            ("footnotes", &footnotes),
            ("endnotes", &note("endnote", 1, "end")),
            ("word/_rels/document.xml.rels", relations),
            ("word/head.xml", &head),
        ],
    )
    .document;
    assert_eq!(doc.body.paragraphs[0].text().replace(special::HEADER, ""), "a\u{e000}b\u{e000}");
    let notes: Vec<String> = doc.footnotes.iter().map(lines).collect();
    assert_eq!(notes, ["\u{e013}foot", "\u{e013}end"]);
    assert!(doc.headers.iter().any(|h| lines(h).contains("top")));
}

/// Headers and footers where sections begin: those of the first page of a later one have no place.
#[test]
fn bands_of_sections() {
    let refers = |kind: &str, id: &str| format!("<w:headerReference w:type=\"{kind}\" r:id=\"{id}\"/>");
    let sect = |inside: &str| format!("<w:sectPr>{inside}</w:sectPr>");
    let ends =
        |text: &str, inside: &str| p(text).replace("<w:p>", &format!("<w:p><w:pPr>{}</w:pPr>", sect(inside)));
    let relation = |id: &str| format!("<Relationship Id=\"{id}\" Type=\"x/header\" Target=\"{id}.xml\"/>");
    let relations = format!(
        "<Relationships>{}{}{}</Relationships>",
        relation("a"),
        relation("b"),
        relation("c") + &relation("none")
    );
    let head = |text: &str| format!("<w:hdr {SPACES}>{}</w:hdr>", p(text));
    let (a, b, c) = (head("one"), head("two"), head("three"));
    let none =
        "<w:hdr xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"><w:p/></w:hdr>";
    let of = |body: &str, settings: &str| {
        let parts = [
            ("word/_rels/document.xml.rels", relations.as_str()),
            ("word/a.xml", &a),
            ("word/b.xml", &b),
            ("word/c.xml", &c),
            ("word/none.xml", none),
            ("settings", settings),
        ];
        let read = opened(body, &parts);
        let headers = read.document.headers.iter().zip(&read.document.header_pages);
        let texts = headers.map(|(h, pages)| (lines(h).trim().to_owned(), *pages)).skip(1);
        (texts.collect::<Vec<_>>(), read.left_out.bands)
    };
    let is = |text: &str, pages: Pages| (text.to_owned(), pages);
    // A section goes on with those of the one before.
    let body = ends("x", &refers("default", "a")) + &ends("y", "") + &p("z") + &sect(&refers("default", "b"));
    assert_eq!(of(&body, ""), (vec![is("one", Pages::Both), is("two", Pages::Both)], 0));
    // One part for the left and the right pages is one header.
    let facing = "<w:evenAndOddHeaders/>";
    let body = |even: &str| p("x") + &sect(&(refers("default", "a") + &refers("even", even)));
    assert_eq!(of(&body("a"), facing), (vec![is("one", Pages::Both)], 0));
    assert_eq!(of(&body("b"), facing), (vec![is("one", Pages::Odd), is("two", Pages::Even)], 0));
    assert_eq!(of(&body("b"), ""), (vec![is("one", Pages::Both)], 0));
    // The first page of the first section is one of the document's; of others it is not.
    let titled = refers("first", "c") + "<w:titlePg/>";
    let body = p("x") + &sect(&titled);
    assert_eq!(of(&body, ""), (vec![is("three", Pages::Both)], 0));
    let body = ends("x", &refers("default", "a")) + &p("y") + &sect(&titled);
    assert_eq!(of(&body, ""), (vec![is("one", Pages::Both)], 1));
    // With one page only there is none for the header of the others.
    let body = p("x") + &sect(&(refers("default", "a") + "<w:titlePg/>"));
    assert_eq!(of(&body, "").1, 1);
    // One of the first page only ends with it, whether the others have an empty one or none.
    let long = p("x") + "<w:p><w:r><w:br w:type=\"page\"/><w:t>y</w:t></w:r></w:p>";
    let body = |more: &str| long.clone() + &sect(&(more.to_owned() + &titled));
    let first = is("three", Pages::Both);
    let ends = |pages: Pages| (vec![first.clone(), is("", pages)], 0);
    assert_eq!(of(&body(""), ""), ends(Pages::Both));
    assert_eq!(of(&body(&refers("default", "none")), ""), ends(Pages::Both));
    assert_eq!(of(&body(""), facing), ends(Pages::Both));
    let with_even = (vec![first.clone(), is("two", Pages::Even), is("", Pages::Odd)], 0);
    assert_eq!(of(&body(&refers("even", "b")), facing), with_even);
    let with_odd = (vec![first.clone(), is("one", Pages::Odd), is("", Pages::Even)], 0);
    assert_eq!(of(&body(&refers("default", "a")), facing), with_odd);
    // The same when it is saved and opened again.
    let read = |data: &[u8]| read(data, &[], &Even).unwrap().document;
    let parts = [("word/_rels/document.xml.rels", relations.as_str()), ("word/c.xml", &c)];
    let doc = read(&file(&body(""), &parts));
    let back = read(&to_docx(&doc, &Even));
    assert_eq!(bands_differ([&doc, &back], Document::clone, &Even), (None, false));
}

/// A page has the headers of the section at its top. Those of one that starts further down are for the pages after it.
#[test]
fn bands_of_sections_in_the_midst() {
    let (a, b) =
        (format!("<w:hdr {SPACES}>{}</w:hdr>", p("one")), format!("<w:hdr {SPACES}>{}</w:hdr>", p("two")));
    let relations = "<Relationships><Relationship Id=\"a\" Type=\"x/header\" Target=\"a.xml\"/>\
                     <Relationship Id=\"b\" Type=\"x/header\" Target=\"b.xml\"/></Relationships>";
    // The header of each page, and what was left out, when the second section starts after so many paragraphs and has so
    // many.
    let of = |before: usize, more: usize, inside: &str| {
        let sect = |id: &str, inside: &str| {
            format!("<w:sectPr><w:headerReference w:type=\"default\" r:id=\"{id}\"/>{inside}</w:sectPr>")
        };
        let ends = format!("<w:p><w:pPr>{}</w:pPr></w:p>", sect("a", ""));
        let body = p("x").repeat(before) + &ends + &p("y").repeat(more) + &sect("b", inside);
        let parts = [("word/_rels/document.xml.rels", relations), ("word/a.xml", &a), ("word/b.xml", &b)];
        let read = opened(&body, &parts);
        let doc = &read.document;
        let pages = crate::print::bands(doc, &Even);
        let headers = pages.iter().map(|[h, _]| lines(&doc.headers[*h]).trim().to_owned());
        (headers.collect::<Vec<_>>().join(" "), read.left_out.bands)
    };
    let flows = "<w:type w:val=\"continuous\"/>";
    assert_eq!(of(10, 120, flows), ("one two two".to_owned(), 0));
    assert_eq!(of(10, 90, ""), ("one two two".to_owned(), 0));
    // Word shows it nowhere.
    assert_eq!(of(10, 5, flows), ("one".to_owned(), 1));
    // Another sheet is another page.
    let sheet = "<w:type w:val=\"continuous\"/><w:pgSz w:w=\"15840\" w:h=\"12240\"/>";
    assert_eq!(of(10, 5, sheet), ("one two".to_owned(), 0));
}

/// White text that stood on a dark paragraph can be read here.
#[test]
fn light_text() {
    let run = "<w:r><w:rPr><w:color w:val=\"FFFFFF\"/></w:rPr><w:t>a</w:t></w:r>";
    let cell = |fill: &str| {
        format!("<w:tc><w:tcPr><w:shd w:val=\"clear\" w:fill=\"{fill}\"/></w:tcPr><w:p>{run}</w:p></w:tc>")
    };
    let body =
        format!("<w:p>{run}</w:p><w:tbl><w:tr>{}{}</w:tr></w:tbl>{}", cell("FFFFFF"), cell("800000"), p("b"));
    let doc = opened(&body, &[]).document;
    let color = |story: &Story| story.paragraphs[0].format_at(0).color;
    let cells = &doc.body.paragraphs[1].table_before.as_ref().unwrap().cells;
    assert_eq!([color(&doc.body), color(&cells[0].story)], [Rgb::BLACK; 2]);
    assert_eq!(color(&cells[1].story), Rgb::WHITE);
}

/// The Strict form of the standard has other names for the same vocabularies.
#[test]
fn the_strict_form() {
    let body = p("a");
    let strict = format!("<w:document {SPACES}><w:body>{body}</w:body></w:document>").replace(
        "http://schemas.openxmlformats.org/wordprocessingml/2006/main",
        "http://purl.oclc.org/ooxml/wordprocessingml/main",
    );
    let mut zip = ZipWriter::default();
    zip.add("word/document.xml", strict.as_bytes());
    assert_eq!(lines(&read(&zip.finish(), &[], &Even).unwrap().document.body), "a");
}

#[test]
fn nothing_too_deep_or_too_much() {
    let within = |name: &str, times: usize| {
        format!("<w:{name}>").repeat(times) + "%" + &format!("</w:{name}>").repeat(times)
    };
    for (name, times) in
        [("smartTag", 5000), ("sdt", 5000), ("ins", 100_000), ("txbxContent", 2000), ("tbl", 3000)]
    {
        let body = within(name, times).replace('%', &p("a"));
        assert!(opened(&(body + &p("b")), &[]).document.body.paragraphs.len() < 3000, "{name}");
    }
    let deep = "<w:tbl><w:tr><w:tc>".repeat(1000) + &p("a") + &"</w:tc></w:tr></w:tbl>".repeat(1000);
    opened(&deep, &[]);
    let formula = "<m:f><m:num>".repeat(3000) + &"</m:num></m:f>".repeat(3000);
    opened(&format!("<w:p><m:oMath>{formula}</m:oMath></w:p>"), &[]);
    // Numbers beyond any paper.
    for n in ["-99999999999", "-32768", "-1", "0", "1", "32767", "99999999999", "1e300", "nan", "x"] {
        let body = format!(
            "<w:p><w:pPr><w:tabs><w:tab w:val=\"left\" w:pos=\"{n}\"/></w:tabs><w:spacing w:line=\"{n}\"/>
             <w:ind w:left=\"{n}\" w:right=\"{n}\" w:hanging=\"{n}\"/><w:numPr><w:ilvl w:val=\"{n}\"/>
             <w:numId w:val=\"{n}\"/></w:numPr></w:pPr><w:r><w:rPr><w:sz w:val=\"{n}\"/><w:position w:val=\"{n}\"/>
             <w:spacing w:val=\"{n}\"/></w:rPr><w:t>a</w:t><w:sym w:font=\"a\" w:char=\"{n}\"/></w:r></w:p>
             <w:sectPr><w:pgSz w:w=\"{n}\" w:h=\"{n}\"/><w:pgMar w:top=\"{n}\" w:left=\"{n}\" w:right=\"{n}\"
             w:bottom=\"{n}\" w:header=\"{n}\" w:footer=\"{n}\" w:gutter=\"{n}\"/><w:pgNumType w:start=\"{n}\"/>
             <w:cols w:num=\"{n}\" w:space=\"{n}\"/></w:sectPr>"
        );
        let settings = format!(
            "<w:defaultTabStop w:val=\"{n}\"/><w:footnotePr><w:numStart w:val=\"{n}\"/></w:footnotePr>"
        );
        let doc = opened(&body, &[("settings", &settings)]).document;
        crate::print::print(&doc, &Even);
        crate::wn_write::write(&doc, &Even);
        to_docx(&doc, &Even);
    }
}

/// The room above and below paragraphs, from styles and from what they say themselves.
#[test]
fn rooms() {
    let of = |props: &str| {
        let body = format!("<w:p><w:pPr>{props}</w:pPr><w:r><w:t>a</w:t></w:r></w:p>{}", p("b"));
        let room = opened(&body, &[("styles", SHEET)]).document.body.paragraphs[0].format.room;
        (room.above.0, room.below.0, room.none_between)
    };
    assert_eq!(of(""), (0, 0, false));
    assert_eq!(of("<w:spacing w:before=\"120\" w:after=\"200\"/><w:contextualSpacing/>"), (120, 200, true));
    assert_eq!(
        of("<w:spacing w:beforeLines=\"50\" w:before=\"9\" w:afterAutospacing=\"1\"/>"),
        (120, 280, false)
    );
    let styles = "<w:docDefaults><w:pPrDefault><w:pPr><w:spacing w:after=\"160\"/></w:pPr></w:pPrDefault></w:docDefaults>";
    let doc = opened(&p("a"), &[("styles", styles)]).document;
    let style = doc.styles.get(crate::style::BODY).unwrap().para.as_ref().unwrap();
    assert_eq!([style.room.below, doc.body.paragraphs[0].format.room.below], [Twips(160); 2]);
}

/// What the user is told of what is not there.
#[test]
fn told_of_what_is_left_out() {
    let said = |left_out: LeftOut| {
        [Language::ENGLISH, Language::find("nl", false)].map(|l| left_out.said(l).unwrap_or_default())
    };
    let none = LeftOut { links: 3, formulas: 2, ..LeftOut::default() };
    assert_eq!(said(none), ["", ""]);
    let comments = LeftOut { comments: 1, ..LeftOut::default() };
    assert_eq!(said(comments), ["WriteThen left out 1 comment.", "Weggelaten: 1 opmerking."]);
    let two = LeftOut { comments: 3, deletions: 7, ..none };
    assert_eq!(
        said(two),
        [
            "WriteThen left out 3 comments and the text that was marked as deleted.",
            "Weggelaten: 3 opmerkingen en de tekst die als verwijderd was gemarkeerd."
        ]
    );
    let all = LeftOut { pictures: 1, drawings: 1, bands: 1, documents: 2, damaged: true, ..two };
    assert_eq!(
        said(all),
        [
            "The file is damaged. What could be read of it is here. WriteThen left out 3 comments, the text that was \
             marked as deleted, 2 pictures that it cannot show, 1 header or footer and 2 documents within it.",
            "Het bestand is beschadigd. Dit is wat ervan te lezen was. Weggelaten: 3 opmerkingen, de tekst die als \
             verwijderd was gemarkeerd, 2 afbeeldingen die WriteThen niet kan tonen, 1 kop- of voettekst en 2 \
             documenten die erin zaten."
        ]
    );
}

// Round trips.

/// Raises the end of a paragraph that is not raised by so much as its last text as `to` says of that.
fn raise_end(p: &mut Paragraph, to: impl Fn(VerticalPosition) -> VerticalPosition) {
    let Some(last) = crate::docx::end_of_text(p).map(|f| f.vertical) else { return };
    let mark = p.mark.as_ref().or(p.runs().last().map(|r| &r.format)).expect("there is text");
    if mark.vertical != last {
        let mark = CharFormat { vertical: to(last), ..mark.clone() };
        p.mark = (p.runs().last().is_none_or(|r| r.format != mark)).then_some(mark);
    }
}

/// A document without what Word has no place for, beside what the test of RTF names (`said`):
/// - whether a character style is transparent that says nothing of bold and the like;
/// - a leader of `=`, which becomes dots;
/// - control characters, but for tabs and the ends of lines; the Apple that Chicago has under one of them is the
///   one that every font of the Mac has;
/// - what is farther than 22 inches from the page's margin;
/// - a name that two styles have, whatever their capitals, or one of Word's own: the second gets a number;
/// - how much the end of a paragraph is raised, if its last text is not raised by so much;
/// - where on its page the marker of a header or a footer is (see [`bands_differ`]).
fn as_word_holds_it(doc: &Document) -> Document {
    let mut doc = doc.clone();
    for style in doc.styles.0.iter_mut().flatten() {
        if style.kind == StyleKind::Character && style.char_defines & affects::STYLE == 0 {
            style.make_transparent();
        }
    }
    let farthest = Twips(1440 + 22 * 1440);
    for ruler in doc.styles.0.iter_mut().flatten().filter_map(|s| s.para.as_mut()) {
        ruler.tabs.retain(|t| t.position <= farthest);
    }
    let mut taken: HashSet<String> = OWN_STYLES.iter().map(|own| own.word_name.to_lowercase()).collect();
    for style in doc.styles.0.iter_mut().skip(OWN_STYLES.len()).flatten() {
        if !taken.insert(style.name.to_lowercase()) {
            style.name.push_str(" 2");
        }
    }
    let others = doc.headers.iter_mut().chain(&mut doc.footers).chain(&mut doc.footnotes);
    let stories = others.chain([&mut doc.body]).flat_map(|s| &mut s.paragraphs);
    let hold = |p: &mut Paragraph| {
        p.format.tabs.retain(|t| t.position <= farthest);
        raise_end(p, |_| VerticalPosition::Normal);
        let is_lost = |&(at, c): &(usize, char)| {
            let chicago = p.format_after(at).font == "Chicago" && ('\u{11}'..'\u{14}').contains(&c);
            c.is_control() && !matches!(c, '\t' | '\n') && !chicago
        };
        let lost: Vec<_> = p.text().char_indices().filter(is_lost).collect();
        for (at, c) in lost.into_iter().rev() {
            let format = p.format_after(at).clone();
            p.delete(at..at + 1);
            if c == '\u{14}' && format.font == "Chicago" {
                p.insert(at, "\u{f8ff}", &format);
            }
        }
        let equals =
            |(at, c): (usize, char)| (c == '\t' && p.leader_at(at) == Some('=')).then_some((at, '.'));
        let tabs: Vec<_> = p.text().char_indices().filter_map(equals).collect();
        p.set_leaders(&tabs);
    };
    for p in stories {
        let cells = p.table_before.iter_mut().flat_map(|t| &mut t.cells);
        cells.flat_map(|c| &mut c.story.paragraphs).for_each(hold);
        hold(p);
    }
    doc
}

/// Where two documents differ but for what Word has no place for.
fn differs(a: &Document, b: &Document, metrics: &dyn Metrics) -> Option<String> {
    let [a, b] = [a, b].map(as_word_holds_it);
    differ(&without_bands(&a), &without_bands(&b), metrics)
}

/// What is written reads back the same. They are put in the folder `$WRITETHEN_MADE` for a check against the
/// schemas of the standard.
#[test]
fn made_up_documents_round_trip() {
    let mut numbers = Numbers(0x9e37_79b9_7f4a_7c15);
    let watch = crate::watch::Watch::of_test();
    let folder = std::env::var("WRITETHEN_MADE").ok();
    let mut others = 0;
    for i in 0..600 {
        watch.on(format!("document {i}"));
        let mut doc = numbers.document();
        // Word has no rows higher than 22 inches.
        let is_low = |t: &crate::document::Table| {
            let mut tops: Vec<i16> = t.cells.iter().map(|c| c.rect.top).chain([t.rect.bottom]).collect();
            tops.sort_unstable();
            tops.windows(2).all(|pair| pair[1] - pair[0] < 22 * 72)
        };
        for p in &mut doc.body.paragraphs {
            p.table_before = p.table_before.take().filter(|t| is_low(t));
            // A line, and so a row or a page, can be as high as the end of the paragraph makes it.
            raise_end(p, |last| last);
            let Some(table) = p.table_before.as_deref_mut() else { continue };
            for p in table.cells.iter_mut().flat_map(|c| &mut c.story.paragraphs) {
                raise_end(p, |last| last);
            }
            crate::table::refit(table, &Even, &[]);
            table.rect.bottom = table.cells.iter().map(|c| c.rect.bottom).max().unwrap();
            if !is_low(table) {
                p.table_before = None;
            }
        }
        let file = to_docx(&doc, &Even);
        if let Some(folder) = &folder {
            std::fs::write(format!("{folder}/{i}.docx"), &file).unwrap();
        }
        let back = read(&file, &[], &Even).unwrap_or_else(|e| panic!("document {i}: {e:?}"));
        assert_eq!(back.left_out, LeftOut::default(), "document {i}");
        if let Some(d) = differs(&doc, &back.document, &Even) {
            panic!("document {i}, line {d}");
        }
        // Letters larger than the page is wide have their lines end elsewhere for a marker beside them.
        let (bands, other) = bands_differ([&doc, &back.document], as_word_holds_it, &Even);
        others += usize::from(other || bands.is_some());
        // And the second time nothing changes any more.
        let again = to_docx(&back.document, &Even);
        let twice = read(&again, &[], &Even).unwrap();
        assert_eq!(differs(&back.document, &twice.document, &Even), None, "document {i} again");
    }
    println!("{others} have other headers on their pages");
    assert!(others < 40);
}

/// Every document the lab's WriteNow saved.
#[test]
fn lab_round_trips() {
    let Some((metrics, documents)) = of_the_lab() else { return };
    let (mut seen, mut failures, mut others) = (0, Vec::new(), Vec::new());
    for (name, doc) in documents {
        seen += 1;
        let back = read(&to_docx(&doc, &metrics), &[], &metrics).unwrap();
        failures.extend(differs(&doc, &back.document, &metrics).map(|d| format!("{name} {d}")));
        let (bands, other) = bands_differ([&doc, &back.document], as_word_holds_it, &metrics);
        failures.extend(bands.map(|d| format!("{name} {d}")));
        others.extend(other.then_some(name));
    }
    println!("{} have other headers on their pages: {others:?}", others.len());
    assert!(others.len() < 10);
    none_differs(seen, &failures);
}

/// A paragraph of millions of characters, and one with a new format for every letter, take no time.
#[test]
fn long_paragraphs() {
    let watch = crate::watch::Watch::of_test();
    watch.on("a long paragraph".to_owned());
    let doc = opened(&p(&"alpha bravo ".repeat(200_000)), &[]).document;
    assert_eq!(doc.body.paragraphs[0].text().len(), 12 * 200_000 - 1);
    let run = |i: usize| {
        format!(
            "<w:r><w:rPr><w:vertAlign w:val=\"superscript\"/><w:sz w:val=\"{}\"/></w:rPr><w:t>a</w:t></w:r>",
            20 + i % 9 * 2
        )
    };
    let body = format!("<w:p>{}</w:p>", (0..100_000).map(run).collect::<String>());
    let doc = opened(&body, &[]).document;
    assert_eq!(doc.body.paragraphs[0].runs().len(), 100_000);
    to_docx(&doc, &Even);
}

/// Damaged files are read as far as they go: whatever comes of it can be shown, printed and saved.
#[test]
fn damaged_files_are_read() {
    const PIECES: [&str; 16] = [
        "<w:p>",
        "</w:p>",
        "<w:r><w:t>",
        "</w:body>",
        "<!--",
        "<![CDATA[",
        "&#xFFFF;",
        "&none;",
        "<w:tbl>",
        "<w:br w:type=\"page\"/>",
        "<w:fldChar w:fldCharType=\"begin\"/>",
        "<w:pPr><w:pStyle w:val=\"Heading1\"/><w:rPr><w:del/></w:rPr></w:pPr>",
        "<w:basedOn w:val=\"Normal\"/>",
        "<w:txbxContent>",
        "w:val=\"-99999\"",
        "\"",
    ];
    let mut numbers = Numbers(0x2545_f491_4f6c_dd1d);
    let watch = crate::watch::Watch::of_test();
    for i in 0..200 {
        let doc = numbers.document();
        let whole = to_docx(&doc, &Even);
        for round in 0..4 {
            watch.on(format!("document {i}, round {round}"));
            let mut bad = whole.clone();
            if round == 0 {
                // The package itself.
                bad.truncate(numbers.below(whole.len()));
                for _ in 0..1 + numbers.below(6) {
                    let at = numbers.below(bad.len().max(1));
                    bad.get_mut(at).into_iter().for_each(|b| *b = numbers.below(256) as u8);
                }
            } else {
                // What stands in its parts.
                let zip = crate::docx::zip::Zip::open(&whole).unwrap();
                let mut again = ZipWriter::default();
                for name in zip.names() {
                    let mut part = zip.part(name).unwrap().bytes;
                    for _ in 0..numbers.below(6) {
                        let at = numbers.below(part.len() + 1);
                        let end = part.len().min(at + numbers.below(60));
                        match numbers.below(4) {
                            0 if at < part.len() => part[at] = numbers.below(256) as u8,
                            1 => drop(part.drain(at..end)),
                            2 => {
                                let copy = part[at..end].to_vec();
                                let to = numbers.below(part.len() + 1);
                                part.splice(to..to, copy);
                            }
                            _ => drop(part.splice(at..at, numbers.of(&PIECES).bytes())),
                        }
                    }
                    again.add(name, &part);
                }
                bad = again.finish();
            }
            let Ok(read) = read(&bad, &[], &Even) else { continue };
            images(&bad).unwrap();
            crate::print::print(&read.document, &Even);
            let bytes = crate::wn_write::write(&read.document, &Even);
            assert!(crate::wn::read(&bytes).is_ok());
            to_docx(&read.document, &Even);
        }
    }
}

/// Of more styles than a document can have those are there that the text has.
#[test]
fn more_styles_than_there_are_numbers() {
    let style = |n: usize| {
        format!(
            "<w:style w:type=\"paragraph\" w:customStyle=\"1\" w:styleId=\"s{n}\"><w:name w:val=\"Style {n}\"/></w:style>"
        )
    };
    let styles: String = (0..400).map(style).collect();
    let body = p("a").replace("<w:p>", "<w:p><w:pPr><w:pStyle w:val=\"s399\"/></w:pPr>");
    let doc = opened(&body, &[("styles", &styles)]).document;
    let of_text = doc.styles.get(doc.body.paragraphs[0].format.style).unwrap();
    assert_eq!(of_text.name, "Style 399");
}

/// A short name that somebody gave a style of Word beside its own is not its name.
#[test]
fn another_name_for_a_style() {
    let styles = "<w:style w:type=\"paragraph\" w:styleId=\"BodyText\"><w:name w:val=\"Body Text\"/>\
        <w:aliases w:val=\"bt\"/><w:rPr><w:b/></w:rPr></w:style>";
    let body = p("a").replace("<w:p>", "<w:p><w:pPr><w:pStyle w:val=\"BodyText\"/></w:pPr>");
    let doc = opened(&body, &[("styles", styles)]).document;
    let style = doc.styles.get(doc.body.paragraphs[0].format.style).unwrap();
    assert_eq!(style.name, "Body Text");
}

/// As in a web page there is no room between the items of a list, above the first paragraph of a page or a cell, and
/// below the last one of a cell.
#[test]
fn room_as_in_a_web_page() {
    let web =
        "<w:spacing w:before=\"100\" w:beforeAutospacing=\"1\" w:after=\"100\" w:afterAutospacing=\"1\"/>";
    let of = |props: &str| p("a").replace("<w:p>", &format!("<w:p><w:pPr>{props}{web}</w:pPr>"));
    let item = "<w:numPr><w:ilvl w:val=\"0\"/><w:numId w:val=\"7\"/></w:numPr>";
    let body = [of(""), of(""), of(item), of(item), of(""), p("b")].concat();
    let rooms = |story: &Story| -> Vec<_> {
        let rooms = story.paragraphs.iter().map(|p| p.format.room);
        rooms.map(|room| (room.above.0 / 20, room.below.0 / 20)).collect()
    };
    let doc = opened(&body, &[("numbering", again::NUMBERS)]).document;
    assert_eq!(rooms(&doc.body), [(0, 14), (14, 14), (14, 0), (0, 14), (14, 14), (0, 0)]);
    let cell = again::table("", 0..1).replace("<w:p>", &format!("<w:p><w:pPr>{web}</w:pPr>"));
    let cell = cell.replacen("</w:tc>", &(of("") + "</w:tc>"), 1);
    let doc = opened(&(cell + &p("")), &[]).document;
    let story = &doc.body.paragraphs[0].table_before.as_ref().unwrap().cells[0].story;
    assert_eq!(rooms(story), [(0, 14), (14, 0)]);
    // What a paragraph says of the room in points does not count, unless it says that it is no web page's.
    let styles = format!(
        "<w:style w:type=\"paragraph\" w:styleId=\"Web\"><w:name w:val=\"Web\"/><w:pPr>{web}</w:pPr></w:style>"
    );
    let of = |says: &str| {
        let props = format!("<w:pStyle w:val=\"Web\"/><w:spacing w:before=\"40\"{says}/>");
        p("b").replace("<w:p>", &format!("<w:p><w:pPr>{props}</w:pPr>"))
    };
    let body = p("a") + &of("") + &of(" w:beforeAutospacing=\"0\"");
    let doc = opened(&body, &[("styles", &styles)]).document;
    assert_eq!(rooms(&doc.body), [(0, 0), (14, 14), (2, 14)]);
    // Before Word 2000 it was 5 points, everywhere.
    let settings = "<w:compat><w:doNotUseHTMLParagraphAutoSpacing/></w:compat>";
    let body = [of(""), of(" w:beforeAutospacing=\"0\""), p("b")].concat();
    let doc = opened(&body, &[("styles", &styles), ("settings", settings)]).document;
    assert_eq!(rooms(&doc.body), [(5, 5), (2, 5), (0, 0)]);
}

/// The end of a paragraph after a page break stands before it, but on the new page in documents that began before
/// Word 2007, which say so.
#[test]
fn the_end_of_a_paragraph_after_a_page_break() {
    let page = "<w:r><w:br w:type=\"page\"/></w:r>";
    let body = p("a").replace("</w:p>", &format!("{page}</w:p>"))
        + &p("b")
        + &format!("<w:p>{page}</w:p>")
        + &p("c");
    let shown = |settings: &str| -> Vec<_> {
        let doc = opened(&body, &[("settings", settings)]).document;
        let paragraphs = doc.body.paragraphs.iter();
        paragraphs.map(|p| (p.break_before == Break::Page, p.text().to_owned())).collect()
    };
    let of = |breaks: bool, text: &str| (breaks, text.to_owned());
    assert_eq!(shown(""), [of(false, "a"), of(true, "b"), of(true, "c")]);
    let split = "<w:compat><w:splitPgBreakAndParaMark/></w:compat>";
    assert_eq!(shown(split), [of(false, "a"), of(true, ""), of(false, "b"), of(true, ""), of(false, "c")]);
}

/// The text of a drawing that came from another program, in that program's words.
#[test]
fn text_in_a_locked_drawing() {
    let drawing = "http://schemas.openxmlformats.org/drawingml/2006/";
    let shape = |text: &str| {
        let text = text.replace('|', "</a:t></a:r></a:p><a:p><a:r><a:t>");
        format!("<a:sp><a:txSp><a:txBody><a:p><a:r><a:t>{text}</a:t></a:r></a:p></a:txBody></a:txSp></a:sp>")
    };
    let body = format!(
        "<w:p><w:r><w:t>before</w:t></w:r><w:r><w:drawing><wp:inline xmlns:wp=\"{drawing}wordprocessingDrawing\">\
         <a:graphic xmlns:a=\"{drawing}main\"><a:graphicData><lc:lockedCanvas xmlns:lc=\"{drawing}lockedCanvas\">\
         {}<a:grpSp>{}</a:grpSp></lc:lockedCanvas></a:graphicData></a:graphic></wp:inline></w:drawing></w:r>\
         <w:r><w:t xml:space=\"preserve\"> it</w:t></w:r></w:p>{}",
        shape("one|two"),
        shape("three"),
        p("after")
    );
    let read = opened(&body, &[]);
    assert_eq!(lines(&read.document.body), "before it\none\ntwo\nthree\nafter");
    assert!(read.lost.has(Loss::Boxes));
    assert_eq!(read.left_out.said(Language::ENGLISH), None);
}
