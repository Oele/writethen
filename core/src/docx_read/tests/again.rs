//! A document of Word that is opened and saved in its place: what comes back into the file, what does not, and what is
//! said of that.

use super::*;
use crate::document::{Break, Cell, Document, Paper, Position, Run, Table};
use crate::docx_read::{Loss, Losses};
use crate::format::Tab;
use crate::of_word::Lines;
use crate::session::Session;
use crate::style;

/// The parts of a file by their names.
struct Parts(Vec<(String, String)>);

impl Parts {
    fn of(file: &[u8]) -> Parts {
        let zip = crate::docx::zip::Zip::open(file).unwrap();
        let text = |name: &str| String::from_utf8_lossy(&zip.part(name).unwrap().bytes).into_owned();
        let parts = Parts(zip.names().map(|name| (name.to_owned(), text(name))).collect());
        let all = parts.0.iter().map(|(name, text)| (name.clone(), text.clone().into_bytes()));
        assert_eq!(crate::docx::strict::fault_in_parts(all), None);
        parts
    }

    fn part(&self, name: &str) -> &str {
        self.0.iter().find(|(n, _)| n == name).map_or("", |(_, text)| text)
    }

    /// The paragraphs of the main text, each as it stands there.
    fn paragraphs(&self) -> Vec<&str> {
        let body = self.part("word/document.xml");
        body.split("<w:p>").skip(1).map(|p| p.split("</w:p>").next().unwrap()).collect()
    }

    /// The same as Word shows them: with its own number before an item of a list, of which it is told that it is one.
    fn shown(&self) -> Vec<String> {
        let mut parts: Vec<(&str, &str)> = self.0.iter().map(|(n, t)| (n.as_str(), t.as_str())).collect();
        parts.retain(|(name, _)| name.contains('.'));
        let mut zip = ZipWriter::default();
        parts.iter().for_each(|(name, text)| zip.add(name, text.as_bytes()));
        let back = read(&zip.finish(), &[], &Even).unwrap().document;
        back.body.paragraphs.iter().map(|p| p.text().to_owned()).collect()
    }
}

fn saved(doc: &Document) -> Parts {
    Parts::of(&to_docx(doc, &Even))
}

/// The attribute or the element that a text has from here on.
fn after<'a>(text: &'a str, from: &str) -> &'a str {
    text.split_once(from).map_or("", |(_, rest)| rest)
}

pub(super) const NUMBERS: &str = "<w:abstractNum w:abstractNumId=\"4\"><w:multiLevelType w:val=\"multilevel\"/>\
    <w:lvl w:ilvl=\"0\"><w:start w:val=\"1\"/><w:numFmt w:val=\"decimal\"/><w:lvlText w:val=\"%1.\"/>\
    <w:lvlJc w:val=\"left\"/><w:pPr><w:ind w:left=\"720\" w:hanging=\"360\"/></w:pPr><w:rPr><w:b/></w:rPr></w:lvl>\
    <w:lvl w:ilvl=\"1\"><w:start w:val=\"1\"/><w:numFmt w:val=\"lowerLetter\"/><w:lvlText w:val=\"%2.\"/>\
    <w:lvlJc w:val=\"left\"/><w:pPr><w:ind w:left=\"1440\" w:hanging=\"360\"/></w:pPr></w:lvl></w:abstractNum>\
    <w:abstractNum w:abstractNumId=\"5\"><w:multiLevelType w:val=\"hybridMultilevel\"/>\
    <w:lvl w:ilvl=\"0\"><w:start w:val=\"1\"/><w:numFmt w:val=\"bullet\"/><w:lvlText w:val=\"\u{f0b7}\"/>\
    <w:lvlJc w:val=\"left\"/><w:pPr><w:ind w:left=\"720\" w:hanging=\"360\"/></w:pPr>\
    <w:rPr><w:rFonts w:ascii=\"Symbol\" w:hAnsi=\"Symbol\" w:hint=\"default\"/></w:rPr></w:lvl></w:abstractNum>\
    <w:num w:numId=\"7\"><w:abstractNumId w:val=\"4\"/></w:num>\
    <w:num w:numId=\"8\"><w:abstractNumId w:val=\"5\"/></w:num>";

/// A paragraph that is an item of a list on a level.
pub(super) fn item(list: usize, level: usize, text: &str) -> String {
    format!(
        "<w:p><w:pPr><w:numPr><w:ilvl w:val=\"{level}\"/><w:numId w:val=\"{list}\"/></w:numPr></w:pPr>\
         <w:r><w:t>{text}</w:t></w:r></w:p>"
    )
}

/// One, two, a, b, three and a bullet.
fn list() -> Document {
    let body = [
        item(7, 0, "one"),
        item(7, 0, "two"),
        item(7, 1, "first"),
        item(7, 1, "second"),
        item(7, 0, "three"),
        item(8, 0, "sign"),
    ];
    opened(&body.concat(), &[("numbering", NUMBERS)]).document
}

/// Whether each paragraph in a file is an item of a list by Word's own word for it.
fn items(parts: &Parts) -> String {
    parts.paragraphs().iter().map(|p| if p.contains("<w:numPr>") { '#' } else { '-' }).collect()
}

/// A document once somebody has been at it.
fn edited(doc: Document, edit: impl Fn(&mut Session<Even>)) -> Document {
    let mut session = Session::open(doc, Even);
    edit(&mut session);
    session.document()
}

/// Chooses what is between two places of the main text.
fn choose(s: &mut Session<Even>, from: (usize, usize), to: (usize, usize)) {
    s.select(crate::navigate::Selection {
        anchor: Position::new(from.0, from.1),
        active: Position::new(to.0, to.1),
        goal_x: None,
    });
}

#[test]
fn a_list_is_a_list_again() {
    let doc = list();
    assert_eq!(lines(&doc.body), "1.\tone\n2.\ttwo\na.\tfirst\nb.\tsecond\n3.\tthree\n•\tsign");
    let parts = saved(&doc);
    assert_eq!(items(&parts), "######");
    let paragraphs = parts.paragraphs();
    assert!(!paragraphs.iter().any(|p| p.contains("<w:tab/>") || p.contains("1.")), "{paragraphs:?}");
    assert!(paragraphs[2].contains("<w:ilvl w:val=\"1\"/><w:numId w:val=\"1\"/>"), "{}", paragraphs[2]);
    // The indents are said in full, whatever the list has.
    assert!(paragraphs[2].contains("<w:ind w:left=\"1440\" w:hanging=\"360\"/>"), "{}", paragraphs[2]);
    let numbering = parts.part("word/numbering.xml");
    assert!(
        numbering.contains("<w:lvlText w:val=\"\u{f0b7}\"/>") && numbering.contains("w:hint=\"default\"")
    );
    assert!(numbering.contains("<w:numFmt w:val=\"lowerLetter\"/>"), "{numbering}");
    // It comes back the same, and the same again.
    let back = read(&to_docx(&doc, &Even), &[], &Even).unwrap();
    assert_eq!((lines(&back.document.body), back.lost), (lines(&doc.body), Losses::default()));
    assert_eq!(differs(&doc, &back.document, &Even), None);
    assert_eq!(items(&saved(&back.document)), "######");
}

/// The file has the numbers that stand in the document, each once, whatever somebody did to them.
#[test]
fn a_list_that_was_edited() {
    let shows = |edit: &dyn Fn(&mut Session<Even>)| {
        let doc = edited(list(), edit);
        let parts = saved(&doc);
        assert_eq!(parts.shown().join("\n"), lines(&doc.body));
        (lines(&doc.body).replace('\n', "|"), items(&parts))
    };
    // A paragraph that is split: what comes behind has no number.
    let split = shows(&|s| {
        s.caret(Position::new(1, 4));
        s.key("Return").unwrap();
    });
    assert_eq!(split, ("1.\tone|2.\tt|wo|a.\tfirst|b.\tsecond|3.\tthree|•\tsign".into(), "##-####".into()));
    // The number itself is gone, or a part of it.
    let without = shows(&|s| {
        choose(s, (1, 0), (1, 3));
        s.key("BackSpace").unwrap();
    });
    assert_eq!(without, ("1.\tone|two|a.\tfirst|b.\tsecond|3.\tthree|•\tsign".into(), "#-####".into()));
    let changed = shows(&|s| {
        choose(s, (1, 0), (1, 1));
        s.type_text("5");
    });
    assert_eq!(changed, ("1.\tone|5.\ttwo|a.\tfirst|b.\tsecond|3.\tthree|•\tsign".into(), "#-####".into()));
    let shorter = shows(&|s| {
        choose(s, (1, 1), (1, 2));
        s.key("BackSpace").unwrap();
    });
    assert_eq!(shorter, ("1.\tone|2\ttwo|a.\tfirst|b.\tsecond|3.\tthree|•\tsign".into(), "#-####".into()));
    // Something before the number.
    let before = shows(&|s| {
        s.caret(Position::new(0, 0));
        s.type_text("x");
    });
    assert_eq!(before.1, "-#####");
    // A whole item is gone: the others keep their numbers.
    let fewer = shows(&|s| {
        choose(s, (1, 0), (2, 0));
        s.key("BackSpace").unwrap();
    });
    assert_eq!(fewer, ("1.\tone|a.\tfirst|b.\tsecond|3.\tthree|•\tsign".into(), "#####".into()));
    // Two are one: the second number is text.
    let joined = shows(&|s| {
        s.caret(Position::new(1, 0));
        s.key("BackSpace").unwrap();
    });
    assert_eq!(joined, ("1.\tone2.\ttwo|a.\tfirst|b.\tsecond|3.\tthree|•\tsign".into(), "#####".into()));
    // One is moved, and one is there twice.
    let moved = shows(&|s| {
        choose(s, (4, 0), (5, 0));
        s.cut();
        s.caret(Position::new(0, 0));
        s.paste();
        s.paste();
    });
    assert_eq!(moved.0, "3.\tthree|3.\tthree|1.\tone|2.\ttwo|a.\tfirst|b.\tsecond|•\tsign");
    assert_eq!(moved.1, "#######");
}

/// A number that comes from another document is text there, as its list is not in that file.
#[test]
fn an_item_of_another_file() {
    let mut to = list();
    let own = to.body.paragraphs.len();
    let others = NUMBERS.replace("w:val=\"decimal\"", "w:val=\"upperRoman\"");
    let body = [item(7, 0, "one"), item(7, 0, "two"), item(8, 0, "sign")].concat();
    let from = opened(&body, &[("numbering", &others)]).document;
    to.body.paragraphs.extend(from.body.paragraphs);
    let parts = saved(&to);
    assert_eq!(items(&parts), format!("{}{}", "#".repeat(own), "-".repeat(3)));
    assert_eq!(parts.shown().join("\n"), lines(&to.body));
}

/// What the list says of its numbers and what somebody made of the paragraph go together, or the number is text.
#[test]
fn a_number_looks_as_it_does_here() {
    let numbers = |doc: &Document| {
        let of = |p: &Paragraph| {
            let f = p.format_after(0);
            format!("{}{}{}", if f.bold { "b" } else { "" }, if f.italic { "i" } else { "" }, f.size)
        };
        doc.body.paragraphs.iter().map(of).collect::<Vec<_>>().join(" ")
    };
    let doc = list();
    assert_eq!(numbers(&doc), "b10 b10 10 10 b10 10");
    // All of the second and the third, with their marks.
    let doc = edited(doc, |s| {
        choose(s, (1, 0), (3, 0));
        s.size(14);
        s.style(crate::session::StyleCommand::Italic);
    });
    let file = to_docx(&doc, &Even);
    assert_eq!(items(&Parts::of(&file)), "######");
    let back = read(&file, &[], &Even).unwrap().document;
    assert_eq!(numbers(&back), numbers(&doc));
    assert_eq!(numbers(&back), "b10 bi14 i14 10 b10 10");
    // The list says that they are bold, and here one is not.
    let doc = edited(list(), |s| {
        choose(s, (0, 0), (0, 3));
        s.style(crate::session::StyleCommand::Bold);
    });
    let parts = saved(&doc);
    assert_eq!((items(&parts).as_str(), numbers(&doc).as_str()), ("-#####", "10 b10 10 10 b10 10"));
    assert_eq!(parts.shown().join("\n"), lines(&doc.body));
    // One that is raised is so in the file if it is text.
    let doc = edited(list(), |s| {
        choose(s, (1, 0), (1, 3));
        s.style(crate::session::StyleCommand::Superscript);
    });
    let file = to_docx(&doc, &Even);
    assert_eq!(items(&Parts::of(&file)), "#-####");
    let raise = |doc: &Document| doc.body.paragraphs[1].format_after(0).vertical;
    assert_eq!(raise(&read(&file, &[], &Even).unwrap().document), raise(&doc));
}

/// A heading that is numbered by its style.
#[test]
fn lists_of_styles() {
    let styles = "<w:style w:type=\"paragraph\" w:default=\"1\" w:styleId=\"Normal\"><w:name w:val=\"Normal\"/></w:style>\
        <w:style w:type=\"paragraph\" w:styleId=\"Heading1\"><w:name w:val=\"heading 1\"/><w:basedOn w:val=\"Normal\"/>\
        <w:next w:val=\"Normal\"/><w:qFormat/><w:pPr><w:numPr><w:numId w:val=\"7\"/></w:numPr></w:pPr></w:style>";
    let numbers = NUMBERS.replacen("<w:lvlText", "<w:pStyle w:val=\"Heading1\"/><w:lvlText", 1);
    let heading = |text: &str| {
        format!("<w:p><w:pPr><w:pStyle w:val=\"Heading1\"/></w:pPr><w:r><w:t>{text}</w:t></w:r></w:p>")
    };
    let body = [heading("One"), p("text"), heading("Two")].concat();
    let doc = opened(&body, &[("styles", styles), ("numbering", &numbers)]).document;
    assert_eq!(lines(&doc.body), "1.\tOne\ntext\n2.\tTwo");
    // Its paragraphs need no more words, and one without a number says so.
    let doc = edited(doc, |s| {
        s.caret(Position::new(2, 4));
        s.key("Return").unwrap();
    });
    assert_eq!(doc.body.paragraphs[3].format.style, doc.body.paragraphs[2].format.style);
    let parts = saved(&doc);
    let paragraphs = parts.paragraphs();
    assert!(!paragraphs[0].contains("numPr") && !paragraphs[2].contains("numPr"), "{paragraphs:?}");
    assert!(paragraphs[3].contains("<w:numId w:val=\"0\"/>"), "{}", paragraphs[3]);
    let styles = parts.part("word/styles.xml");
    assert!(
        after(styles, "w:styleId=\"Heading1\"")
            .contains("<w:numPr><w:ilvl w:val=\"0\"/><w:numId w:val=\"1\"/>")
    );
    assert!(parts.part("word/numbering.xml").contains("<w:pStyle w:val=\"Heading1\"/>"));
    assert_eq!(parts.shown().join("\n"), "1.\tOne\ntext\n2.\tT\nwo");
}

/// The numbers that Word 2010 brought, as it writes them for itself and for older programs.
#[test]
fn numbers_with_zeros() {
    let format = "<mc:AlternateContent><mc:Choice Requires=\"w14\"><w:numFmt w:val=\"custom\" \
        w:format=\"001, 002, 003, ...\"/></mc:Choice><mc:Fallback><w:numFmt w:val=\"decimal\"/></mc:Fallback>\
        </mc:AlternateContent>";
    let numbers = NUMBERS.replacen("<w:numFmt w:val=\"decimal\"/>", format, 1);
    let doc = opened(&(item(7, 0, "one") + &item(7, 0, "two")), &[("numbering", &numbers)]).document;
    assert_eq!(lines(&doc.body), "001.\tone\n002.\ttwo");
    let parts = saved(&doc);
    assert!(parts.part("word/numbering.xml").contains(format), "{}", parts.part("word/numbering.xml"));
    assert_eq!((items(&parts).as_str(), parts.shown().join("\n").as_str()), ("##", "001.\tone\n002.\ttwo"));
}

/// Styles that are items of a list whose levels do not name them: programs differ in what they make of that, so their
/// paragraphs say it themselves. One of them has its list from the style that it is based on.
#[test]
fn lists_that_do_not_name_their_styles() {
    let style = |id: &str, base: &str, item: &str| {
        format!(
            "<w:style w:type=\"paragraph\" w:styleId=\"{id}\"><w:name w:val=\"{id}\"/><w:basedOn w:val=\"{base}\"/>\
             <w:pPr><w:numPr>{item}</w:numPr></w:pPr></w:style>"
        )
    };
    let styles = [
        "<w:style w:type=\"paragraph\" w:default=\"1\" w:styleId=\"Normal\"><w:name w:val=\"Normal\"/></w:style>".into(),
        style("Under", "Item", "<w:ilvl w:val=\"1\"/>"),
        style("Item", "Normal", "<w:numId w:val=\"7\"/>"),
    ];
    let of = |style: &str| {
        format!("<w:p><w:pPr><w:pStyle w:val=\"{style}\"/></w:pPr><w:r><w:t>x</w:t></w:r></w:p>")
    };
    let body = [of("Item"), of("Under"), of("Under"), of("Item")].concat();
    let doc = opened(&body, &[("styles", &styles.concat()), ("numbering", NUMBERS)]).document;
    let seen = "1.\tx\na.\tx\nb.\tx\n2.\tx";
    assert_eq!(lines(&doc.body), seen);
    let parts = saved(&doc);
    assert_eq!((items(&parts).as_str(), parts.shown().join("\n").as_str()), ("####", seen));
}

/// Word counts in lines where a document has points. Its own words come back as long as the lines are as high as they
/// were.
#[test]
fn the_room_between_lines() {
    let styles = "<w:docDefaults><w:rPrDefault><w:rPr><w:sz w:val=\"22\"/></w:rPr></w:rPrDefault><w:pPrDefault><w:pPr>\
        <w:spacing w:after=\"160\" w:line=\"259\" w:lineRule=\"auto\"/></w:pPr></w:pPrDefault></w:docDefaults>\
        <w:style w:type=\"paragraph\" w:default=\"1\" w:styleId=\"Normal\"><w:name w:val=\"Normal\"/></w:style>\
        <w:style w:type=\"paragraph\" w:styleId=\"Tight\"><w:name w:val=\"Tight\"/><w:basedOn w:val=\"Normal\"/><w:pPr>\
        <w:spacing w:line=\"228\" w:lineRule=\"auto\"/></w:pPr></w:style>";
    let of = |props: &str, size: usize| {
        format!(
            "<w:p><w:pPr>{props}</w:pPr><w:r><w:rPr><w:sz w:val=\"{size}\"/></w:rPr><w:t>word</w:t></w:r></w:p>"
        )
    };
    let twice = "<w:spacing w:line=\"480\"/>";
    let single = "<w:spacing w:line=\"240\" w:lineRule=\"auto\"/>";
    let least = "<w:spacing w:line=\"400\" w:lineRule=\"atLeast\"/>";
    // In quarters of a point it is another one.
    let exact = "<w:spacing w:line=\"303\" w:lineRule=\"exact\"/>";
    let tight = "<w:pStyle w:val=\"Tight\"/>";
    let body =
        [of("", 22), of("", 48), of(twice, 22), of(single, 22), of(least, 22), of(exact, 22), of(tight, 22)];
    let doc = opened(&body.concat(), &[("styles", styles)]).document;
    let said = |doc: &Document| -> Vec<String> {
        let of = |p: &&str| {
            p.split_once("<w:spacing ").map_or("", |(_, rest)| rest.split("/>").next().unwrap()).into()
        };
        saved(doc).paragraphs().iter().map(of).collect()
    };
    let as_it_was = [
        "",
        "",
        "w:line=\"480\" w:lineRule=\"auto\"",
        "w:line=\"240\" w:lineRule=\"auto\"",
        "w:line=\"400\" w:lineRule=\"atLeast\"",
        "w:line=\"303\" w:lineRule=\"exact\"",
        "",
    ];
    assert_eq!(said(&doc), as_it_was);
    let parts = saved(&doc);
    let styles = parts.part("word/styles.xml");
    let of_style = |id: &str| {
        after(after(styles, &format!("w:styleId=\"{id}\"")), "<w:spacing ").split("/>").next().unwrap()
    };
    assert_eq!(of_style("Normal"), "w:after=\"160\" w:line=\"259\" w:lineRule=\"auto\"");
    assert_eq!(of_style("Tight"), "w:line=\"228\" w:lineRule=\"auto\"");
    // Larger letters do not push the lines apart here, as they would in Word, and what somebody has set counts.
    let mut doc = edited(doc, |s| {
        choose(s, (0, 0), (0, 4));
        s.size(48);
    });
    doc.body.paragraphs[2].format.line_spacing = LineSpacing::Fixed(Twips::points(30));
    let said = said(&doc);
    assert_eq!(
        &said[..3],
        ["w:line=\"300\" w:lineRule=\"atLeast\"", "", "w:line=\"600\" w:lineRule=\"exact\""]
    );
    assert_eq!(&said[3..], &as_it_was[3..]);
}

/// Where the file says nothing of its lines, it says nothing of them when it is saved, once and again: Word in a browser
/// sets lines without a word on them further apart than those of 240.
#[test]
fn lines_without_a_word_on_them() {
    let normal = |says: &str| {
        format!(
            "<w:docDefaults><w:pPrDefault/></w:docDefaults><w:style w:type=\"paragraph\" w:default=\"1\" \
             w:styleId=\"Normal\"><w:name w:val=\"Normal\"/><w:pPr>{says}</w:pPr></w:style>"
        )
    };
    let body = "<w:p><w:r><w:t>word</w:t></w:r></w:p>\
        <w:p><w:pPr><w:spacing w:after=\"120\"/></w:pPr><w:r><w:t>word</w:t></w:r></w:p>";
    for (says, line) in [("", None), ("<w:spacing w:line=\"240\"/>", Some("240\" w:lineRule=\"auto"))] {
        let mut doc = opened(body, &[("styles", &normal(says))]).document;
        for _ in 0..2 {
            let file = saved(&doc);
            let of_normal = after(file.part("word/styles.xml"), "w:styleId=\"Normal\"").split("</w:style>");
            let of_normal =
                of_normal.into_iter().next().unwrap().split_once("w:line=\"").map(|(_, rest)| rest);
            assert_eq!(of_normal.map(|rest| rest.split("\"/>").next().unwrap()), line);
            assert!(!file.part("word/document.xml").contains("w:line="));
            doc = read(&to_docx(&doc, &Even), &[], &Even).unwrap().document;
        }
    }
    // Not so in a document that somebody began here, whose lines are as high as WriteNow makes them.
    let parts = saved(&Document::from_text("word", false));
    assert!(after(parts.part("word/styles.xml"), "w:styleId=\"Normal\"").contains("w:line="));
}

/// A table with a head and rows of two cells, each a word and a number, from this one up to that one.
pub(super) fn table(props: &str, rows: impl Iterator<Item = usize>) -> String {
    let cell = |text: &str, props: &str| {
        format!(
            "<w:tc><w:tcPr><w:tcW w:w=\"3000\" w:type=\"dxa\"/>{props}</w:tcPr><w:p><w:r><w:t xml:space=\"preserve\">{text}\
             </w:t></w:r></w:p></w:tc>"
        )
    };
    let rows = rows.map(|n| {
        let head = if n == 0 { "<w:cantSplit/><w:tblHeader/>" } else { "" };
        format!(
            "<w:tr><w:trPr>{head}</w:trPr>{}{}</w:tr>",
            cell(&format!("a{n}"), CENTRED),
            cell(&format!("b{n}"), "")
        )
    });
    format!(
        "<w:tbl><w:tblPr>{props}<w:tblBorders><w:insideH w:val=\"dashed\" w:sz=\"4\" w:space=\"0\" w:color=\"C00000\"/>\
         </w:tblBorders></w:tblPr><w:tblGrid><w:gridCol w:w=\"3000\"/><w:gridCol w:w=\"3000\"/></w:tblGrid>{}</w:tbl>",
        rows.collect::<String>()
    )
}

const CENTRED: &str = "<w:tcMar><w:left w:w=\"200\" w:type=\"dxa\"/></w:tcMar><w:vAlign w:val=\"center\"/>";

/// The rows of the first table in a file.
fn rows(parts: &Parts) -> Vec<&str> {
    parts.part("word/document.xml").split("<w:tr>").skip(1).collect()
}

/// WriteNow's tables have black lines of a few widths and the same room in every cell. The file's own come back.
#[test]
fn a_table_as_it_was() {
    let about = "<w:tblCaption w:val=\"Prices &amp; sizes\"/><w:tblDescription w:val=\"In three rows\"/>";
    let doc = opened(&(table(about, 0..3) + &p("after")), &[]).document;
    let parts = saved(&doc);
    let body = parts.part("word/document.xml");
    assert!(body.contains(&format!("</w:tblCellMar>{about}</w:tblPr>")), "{body}");
    assert!(body.contains(
        "<w:tblCellMar><w:top w:w=\"0\" w:type=\"dxa\"/><w:left w:w=\"115\" w:type=\"dxa\"/><w:bottom w:w=\"0\" \
         w:type=\"dxa\"/><w:right w:w=\"115\" w:type=\"dxa\"/></w:tblCellMar>"
    ));
    assert!(!body.contains("w:tblLayout"));
    let line =
        |side: &str| format!("<w:{side} w:val=\"dashed\" w:sz=\"4\" w:space=\"0\" w:color=\"C00000\"/>");
    let first = format!(
        "<w:trPr><w:cantSplit/><w:tblHeader/></w:trPr><w:tc><w:tcPr><w:tcW w:w=\"3000\" w:type=\"dxa\"/><w:tcBorders>{}\
         </w:tcBorders>{CENTRED}</w:tcPr><w:p><w:r><w:t xml:space=\"preserve\">a0</w:t></w:r></w:p></w:tc>",
        line("bottom")
    );
    assert!(rows(&parts)[0].starts_with(&first), "{}", rows(&parts)[0]);
    assert!(rows(&parts)[1].starts_with("<w:trPr></w:trPr>"));
    assert!(rows(&parts)[1].contains(&format!(
        "<w:tcBorders>{}{}</w:tcBorders>",
        line("top"),
        line("bottom")
    )));

    // A line that somebody chose here, a row that was made higher, one with more text and one that was added.
    let mut doc = doc;
    let table = doc.body.paragraphs[0].table_before.as_mut().unwrap();
    table.cells[2].format.borders[2] = [crate::table::line::THICK, 0];
    for cell in &mut table.cells {
        let add = if cell.rect.top == 0 { 0 } else { 30 };
        (cell.rect.top, cell.rect.bottom) = (cell.rect.top + add, cell.rect.bottom + 30);
    }
    table.rect.bottom += 30;
    table.cells[2].story.paragraphs[0].insert(0, &"more ".repeat(40), &CharFormat::default());
    crate::table::refit(table, &Even, &[]);
    let (end, last) = (table.rect.bottom - 1, table.cells[4].rect.top);
    for k in [4, 5] {
        let mut cell = table.cells[k].clone();
        (cell.rect.top, cell.rect.bottom) = (cell.rect.top + end - last, cell.rect.bottom + end - last);
        table.cells.push(cell);
    }
    table.rect.bottom += end - last;
    let parts = saved(&doc);
    let rows = rows(&parts);
    let height = twips_of(after(rows[0], "<w:trHeight w:val=\""));
    assert!(rows[0].starts_with("<w:trPr><w:cantSplit/><w:trHeight ") && height > 800, "{}", rows[0]);
    assert!(rows[1].starts_with("<w:trPr></w:trPr>") && rows[3].starts_with("<w:trPr></w:trPr>"));
    assert!(rows[1].contains("<w:bottom w:val=\"single\" w:sz=\"16\" w:space=\"0\" w:color=\"auto\"/>"));
    assert_eq!(rows.len(), 4);
}

/// A tab stop beyond the end of the lines, as in the headers that Word offers once a page has wider margins.
#[test]
fn a_stop_beyond_the_lines() {
    let sect = "<w:sectPr><w:pgSz w:w=\"11900\" w:h=\"16840\"/><w:pgMar w:top=\"1440\" w:right=\"1800\" w:bottom=\"1440\" \
                w:left=\"1800\" w:header=\"708\" w:footer=\"708\" w:gutter=\"0\"/></w:sectPr>";
    let styles = "<w:style w:type=\"paragraph\" w:styleId=\"Far\"><w:name w:val=\"Far\"/><w:pPr><w:tabs>\
        <w:tab w:val=\"center\" w:pos=\"4513\"/><w:tab w:val=\"right\" w:pos=\"9026\"/></w:tabs></w:pPr></w:style>";
    let text = "<w:r><w:t>a</w:t><w:tab/><w:t>b</w:t><w:tab/><w:t>c</w:t></w:r></w:p>";
    let of_style = format!("<w:p><w:pPr><w:pStyle w:val=\"Far\"/></w:pPr>{text}");
    let own = format!(
        "<w:p><w:pPr><w:tabs><w:tab w:val=\"right\" w:leader=\"dot\" w:pos=\"9001\"/></w:tabs></w:pPr>{}",
        text.replacen("<w:tab/>", "", 1)
    );
    let mut doc = opened(&(of_style + &own + sect), &[("styles", styles)]).document;
    let ends = |doc: &Document| -> Vec<Vec<i32>> {
        let of =
            |p: &Paragraph| p.format.tabs.iter().map(|tab| tab.position.0 - p.format.left_margin.0).collect();
        doc.body.paragraphs.iter().map(of).collect()
    };
    // The text is 8300 twips wide.
    assert_eq!(ends(&doc), [vec![4515, 8300], vec![8300]]);
    for _ in 0..2 {
        let parts = saved(&doc);
        let of = |k: usize| parts.paragraphs()[k].split_once("</w:pPr>").unwrap().0.to_owned();
        assert_eq!(of(0), "<w:pPr><w:pStyle w:val=\"Far\"/>");
        assert!(
            of(1).ends_with("<w:tabs><w:tab w:val=\"right\" w:leader=\"dot\" w:pos=\"9001\"/></w:tabs>"),
            "{}",
            of(1)
        );
        assert!(parts.part("word/styles.xml").contains("<w:tab w:val=\"right\" w:pos=\"9026\"/></w:tabs>"));
        let back = read(&to_docx(&doc, &Even), &[], &Even).unwrap().document;
        assert_eq!(ends(&back), ends(&doc));
        doc = back;
    }
    // One of a document that WriteThen made is where it is.
    let mut own = Document::from_text("a\tb", false);
    let format = &mut own.body.paragraphs[0].format;
    format.right_margin = Twips::points(150);
    format.tabs = vec![Tab { position: Twips::points(500), kind: crate::format::TabKind::Right }];
    let back = read(&to_docx(&own, &Even), &[], &Even).unwrap().document;
    assert_eq!(back.body.paragraphs[0].format.tabs, own.body.paragraphs[0].format.tabs);
}

/// A style of tables may say where the text stands in the height of its cells, each of which may say otherwise.
#[test]
fn text_in_the_middle_of_cells_by_a_style() {
    let styles = "<w:style w:type=\"table\" w:styleId=\"Mid\"><w:name w:val=\"Mid\"/><w:tcPr><w:vAlign w:val=\"center\"/>\
        </w:tcPr><w:tblStylePr w:type=\"firstRow\"><w:tcPr><w:vAlign w:val=\"bottom\"/></w:tcPr></w:tblStylePr></w:style>";
    let row = |props: &str| {
        format!(
            "<w:tr><w:tc><w:tcPr><w:tcW w:w=\"3000\" w:type=\"dxa\"/>{props}</w:tcPr>{}</w:tc></w:tr>",
            p("a")
        )
    };
    let props = "<w:tblPr><w:tblStyle w:val=\"Mid\"/><w:tblLook w:val=\"0020\"/></w:tblPr>";
    let own = row("<w:vAlign w:val=\"top\"/><w:hideMark/>");
    let body = format!("<w:tbl>{props}{}{}{own}</w:tbl>{}", row(""), row("<w:hideMark/>"), p("b"));
    let parts = saved(&opened(&body, &[("styles", styles)]).document);
    let ends: Vec<_> = rows(&parts)
        .iter()
        .map(|row| row.split_once("</w:tcPr>").unwrap().0.rsplit_once(" w:type=\"dxa\"/>").unwrap().1)
        .collect();
    let middle = "<w:vAlign w:val=\"center\"/><w:hideMark/>";
    assert_eq!(ends, ["<w:vAlign w:val=\"bottom\"/>", middle, "<w:hideMark/>"]);
}

/// WriteNow keeps the whole paragraph below a heading on its page, and Word only the first lines.
#[test]
fn a_page_may_end_where_it_did() {
    let of =
        |props: &str, text: &str| format!("<w:p><w:pPr>{props}</w:pPr><w:r><w:t>{text}</w:t></w:r></w:p>");
    let body = [
        of("<w:keepNext/>", "Heading"),
        p("Text below it"),
        p("More"),
        of("<w:keepLines/>", "Whole"),
        of("<w:keepNext/><w:keepLines/>", "Both"),
        p("End"),
    ];
    let mut doc = opened(&body.concat(), &[]).document;
    let keeps = |doc: &Document| doc.body.paragraphs.iter().map(|p| u8::from(p.keep)).collect::<Vec<_>>();
    assert_eq!(keeps(&doc), [1, 1, 0, 1, 1, 1]);
    let said = |doc: &Document| {
        let parts = saved(doc);
        let of = |p: &str| ["keepNext", "keepLines"].map(|word| u8::from(p.contains(word)));
        parts.part("word/document.xml").split("<w:p>").skip(1).map(of).collect::<Vec<_>>()
    };
    let as_it_was = [[1, 0], [0, 0], [0, 0], [0, 1], [1, 1], [0, 0]];
    assert_eq!(said(&doc), as_it_was);
    assert_eq!(said(&read(&to_docx(&doc, &Even), &[], &Even).unwrap().document), as_it_was);
    // Whoever chooses that here has all of it on one page, and whoever does the other has it on two.
    doc.body.keep_on_page(0..=1);
    assert_eq!(said(&doc)[..2], [[1, 1], [0, 1]]);
    doc.body.allow_to_cross(5..=5);
    assert_eq!(said(&doc)[4..], [[0, 1], [0, 0]]);

    // Styles do so too, and the next heading has it from there. A paragraph below a table or in one is never kept here.
    let styles = "<w:styles><w:style w:type=\"paragraph\" w:default=\"1\" w:styleId=\"Normal\"><w:name w:val=\"Normal\"/>\
        </w:style><w:style w:type=\"paragraph\" w:styleId=\"Heading1\"><w:name w:val=\"heading 1\"/><w:pPr><w:keepNext/>\
        <w:keepLines/><w:pageBreakBefore/></w:pPr></w:style></w:styles>";
    let heading = |props: &str| of(&format!("<w:pStyle w:val=\"Heading1\"/>{props}"), "Heading");
    let cell = "<w:tbl><w:tblGrid><w:gridCol w:w=\"3000\"/></w:tblGrid><w:tr><w:tc>\
        <w:p><w:pPr><w:keepNext/></w:pPr><w:r><w:t>In it</w:t></w:r></w:p></w:tc></w:tr></w:tbl>";
    let other = "<w:keepNext w:val=\"0\"/><w:pageBreakBefore w:val=\"0\"/>";
    let body =
        [heading(""), p("a"), heading(""), p("b"), heading(other), cell.into(), heading(""), p("c")].concat();
    let doc = opened(&body, &[("styles", styles)]).document;
    // That table stays on its page.
    let breaks: Vec<_> = doc.body.paragraphs.iter().map(|p| p.break_before == Break::Page).collect();
    assert_eq!(breaks, [false, false, true, false, false, false, true, false]);
    assert!(doc.body.paragraphs[5].table_before.is_some());
    let check = |doc: &Document| {
        let parts = saved(doc);
        let keeps = "<w:pPr><w:keepNext/><w:keepLines/><w:pageBreakBefore/>";
        assert!(parts.part("word/styles.xml").contains(keeps));
        let text = parts.part("word/document.xml");
        assert_eq!(text.matches("<w:pStyle w:val=\"Heading1\"/></w:pPr>").count(), 3, "{text}");
        assert!(text.contains(&format!("<w:pStyle w:val=\"Heading1\"/>{other}")), "{text}");
        assert!(
            text.contains("<w:pPr><w:keepNext/></w:pPr><w:r><w:t xml:space=\"preserve\">In it"),
            "{text}"
        );
    };
    check(&doc);
    check(&read(&to_docx(&doc, &Even), &[], &Even).unwrap().document);
}

/// A table that is wider than the text and stands beside it: here it is as wide as the text and between paragraphs.
#[test]
fn a_table_where_it_was() {
    let floats = "<w:tblpPr w:leftFromText=\"180\" w:vertAnchor=\"text\" w:tblpXSpec=\"right\" w:tblpY=\"47\"/>\
                  <w:tblOverlap w:val=\"never\"/>";
    let places = "<w:tblInd w:w=\"-113\" w:type=\"dxa\"/>";
    let grid = |widths: [i32; 2]| widths.map(|w| format!("<w:gridCol w:w=\"{w}\"/>")).concat();
    let usual = table(&format!("{floats}{places}"), 0..2);
    let wide = usual
        .replace(&grid([3000; 2]), &grid([5013, 5507]))
        .replace("<w:tcW w:w=\"3000\" w:type=\"dxa\"/>", "");
    let section = "<w:sectPr><w:pgSz w:w=\"11906\" w:h=\"16838\"/><w:pgMar w:left=\"1417\" w:right=\"1417\"/></w:sectPr>";
    let settings = "<w:compat><w:compatSetting w:name=\"compatibilityMode\" w:val=\"15\"/></w:compat>";
    let opened = opened(&(wide + &p("after") + section), &[("settings", settings)]);
    assert!(opened.lost.is_empty());
    let mut doc = opened.document;
    fn of(doc: &mut Document) -> &mut crate::document::Table {
        doc.body.paragraphs[0].table_before.as_mut().unwrap()
    }
    assert_eq!((of(&mut doc).rect.right, of(&mut doc).ruler.left_margin), (453, Twips(1417)));
    let text = |doc: &Document| saved(doc).part("word/document.xml").to_owned();
    let as_it_was = [floats, "<w:tblInd w:w=\"-113\"", &grid([5013, 5507])];
    let count = |doc: &Document| as_it_was.map(|part| text(doc).matches(part).count());
    for _ in 0..2 {
        assert_eq!(count(&doc), [1; 3], "{}", text(&doc));
        let mut back = read(&to_docx(&doc, &Even), &[], &Even).unwrap().document;
        assert_eq!(of(&mut doc), of(&mut back));
        doc = back;
    }
    // Somebody moved it, or made a column wider.
    let mut moved = doc.clone();
    of(&mut moved).ruler.first_line = Twips::points(9);
    assert_eq!(count(&moved), [0, 0, 1]);
    let mut other = doc.clone();
    let table = of(&mut other);
    table.cells[0].rect.right += 10;
    table.cells[1].rect.left += 10;
    table.cells[2].rect.right += 10;
    table.cells[3].rect.left += 10;
    assert_eq!(count(&other), [1, 1, 0]);
    let here = text(&other);
    let mut back = read(&to_docx(&other, &Even), &[], &Even).unwrap().document;
    let sides =
        |doc: &mut Document| of(doc).cells.iter().map(|c| (c.rect.left, c.rect.right)).collect::<Vec<_>>();
    assert_eq!(sides(&mut other), sides(&mut back), "{here}");
}

fn twips_of(text: &str) -> i32 {
    text.split('"').next().unwrap().parse().unwrap_or(0)
}

/// Here a table stands on one page, so a longer one is several. In the file it is still one.
#[test]
fn a_table_that_is_longer_than_a_page() {
    let tables = |doc: &Document| doc.body.paragraphs.iter().filter(|p| p.table_before.is_some()).count();
    let body = p("before") + &table("", 0..150) + &p("after");
    let doc = opened(&body, &[]).document;
    assert!(tables(&doc) > 2);
    let parts = saved(&doc);
    let one = |parts: &Parts| {
        let body = parts.part("word/document.xml");
        (body.matches("<w:tbl>").count(), rows(parts).len(), body.matches("<w:p>").count())
    };
    assert_eq!(one(&parts), (1, 150, 302));
    let back = read(&to_docx(&doc, &Even), &[], &Even).unwrap().document;
    assert_eq!(tables(&back), tables(&doc));
    assert_eq!(one(&saved(&back)), (1, 150, 302));
    // With something written between two of its parts they are two.
    let mut written = doc.clone();
    let between = &mut written.body.paragraphs[1];
    assert!(between.table_before.is_some() && between.text().is_empty());
    between.insert(0, "here", &CharFormat::default());
    assert_eq!(one(&saved(&written)), (2, 150, 303));

    // A cell that goes on over the end of a page is one.
    let joined = |n: usize| if n == 0 { "<w:vMerge w:val=\"restart\"/>" } else { "<w:vMerge/>" };
    let long = (0..150).map(|n| {
        let first = if n == 0 { p("all") } else { "<w:p/>".to_owned() };
        format!(
            "<w:tr><w:tc><w:tcPr>{}</w:tcPr>{first}</w:tc><w:tc>{}</w:tc></w:tr>",
            joined(n),
            p(&format!("b{n}"))
        )
    });
    let grid = "<w:tblGrid><w:gridCol w:w=\"3000\"/><w:gridCol w:w=\"3000\"/></w:tblGrid>";
    let body = format!("<w:tbl>{grid}{}</w:tbl>{}", long.collect::<String>(), p("after"));
    let doc = opened(&body, &[]).document;
    assert!(tables(&doc) > 2);
    let parts = saved(&doc);
    assert_eq!((parts.part("word/document.xml").matches("<w:tbl>").count(), rows(&parts).len()), (1, 150));
    for (n, row) in rows(&parts).into_iter().enumerate() {
        assert_eq!(row.matches(joined(n)).count(), 1, "{n}: {row}");
    }

    // A row that fits on no page is text here, and the table would not come back.
    let tab = "<w:p><w:pPr><w:tabs><w:tab w:val=\"left\" w:pos=\"1000\"/></w:tabs></w:pPr><w:r><w:t>a</w:t><w:tab/></w:r></w:p>";
    let tall = format!(
        "<w:tbl>{grid}<w:tr><w:tc>{tab}{}</w:tc><w:tc><w:p/></w:tc></w:tr></w:tbl>{}",
        p("line").repeat(120),
        p("after")
    );
    let tall = opened(&tall, &[]);
    let lost = tall.lost.said(Language::ENGLISH);
    assert_eq!(lost.as_deref(), Some("tables with a row that is longer than a page, which become text"));
    // Its tab stops are where they were in the cell, and go on to the end of the line.
    let format = &tall.document.body.paragraphs[0].format;
    assert_eq!(format.tabs[0].position - format.left_margin, Twips(1000));
    let parts = saved(&tall.document);
    assert!(parts.part("word/settings.xml").contains("<w:defaultTabStop w:val=\"720\"/>"));
    assert_eq!(parts.part("word/document.xml").matches("<w:tab w:val").count(), 1);
    assert_eq!(opened(&(table("", 0..150) + &p("after")), &[]).lost.said(Language::ENGLISH), None);
}

pub(super) fn link(id: &str, text: &str) -> String {
    format!("<w:hyperlink r:id=\"{id}\" w:tooltip=\"Go\"><w:r><w:t>{text}</w:t></w:r></w:hyperlink>")
}

pub(super) const LINKS: (&str, &str) = (
    "word/_rels/document.xml.rels",
    "<Relationships><Relationship Id=\"a\" Type=\"/hyperlink\" Target=\"https://example.com/?a=1&amp;b=2\" \
     TargetMode=\"External\"/><Relationship Id=\"b\" Type=\"/hyperlink\" Target=\"mailto:jo@example.com\" \
     TargetMode=\"External\"/></Relationships>",
);

#[test]
fn links_go_where_they_went() {
    let body = format!(
        "<w:p><w:r><w:t xml:space=\"preserve\">See </w:t></w:r>{}<w:r><w:t xml:space=\"preserve\"> or </w:t></w:r>{}\
         </w:p>",
        link("a", "this page"),
        link("b", "jo@example.com")
    );
    let doc = opened(&body, &[LINKS]).document;
    let linked = |doc: &Document| {
        let parts = saved(doc);
        let text = parts.paragraphs()[0].to_owned();
        let links = text.split("<w:hyperlink ").skip(1).map(|link| {
            let id = after(link, "r:id=\"").split('"').next().unwrap().to_owned();
            let rels = parts.part("word/_rels/document.xml.rels").to_owned();
            let target = after(after(&rels, &format!("Id=\"{id}\"")), "Target=\"")
                .split('"')
                .next()
                .unwrap()
                .to_owned();
            let shown = link.split("</w:hyperlink>").next().unwrap();
            let shown: String = shown
                .split("<w:t xml:space=\"preserve\">")
                .skip(1)
                .map(|t| t.split('<').next().unwrap())
                .collect();
            format!("{shown}>{target}")
        });
        links.collect::<Vec<_>>().join(" ")
    };
    assert_eq!(
        linked(&doc),
        "this page>https://example.com/?a=1&amp;b=2 jo@example.com>mailto:jo@example.com"
    );
    assert!(saved(&doc).paragraphs()[0].contains(" w:tooltip=\"Go\""));
    let after_edit = |edit: &dyn Fn(&mut Session<Even>)| linked(&edited(doc.clone(), edit));
    // What is typed within is a part of it, and what is typed beside it is not.
    let typed = after_edit(&|s| {
        s.caret(Position::new(0, 8));
        s.type_text("X");
        s.caret(Position::new(0, 4));
        s.type_text("Y");
        s.caret(Position::new(0, 15));
        s.type_text("Z");
    });
    assert!(typed.starts_with("thisX page>https"), "{typed}");
    // An address that is another one now goes nowhere, as it would go to the old one.
    let changed = after_edit(&|s| {
        choose(s, (0, 17), (0, 19));
        s.type_text("ann");
    });
    assert_eq!(changed, "this page>https://example.com/?a=1&amp;b=2");
    // One that is gone is gone.
    let gone = after_edit(&|s| {
        choose(s, (0, 4), (0, 13));
        s.type_text("that");
    });
    assert_eq!(gone, "jo@example.com>mailto:jo@example.com");
    // Bold is a look, and the link stays one.
    let bold = after_edit(&|s| {
        choose(s, (0, 4), (0, 8));
        s.style(crate::session::StyleCommand::Bold);
    });
    assert_eq!(bold, "this page>https://example.com/?a=1&amp;b=2 jo@example.com>mailto:jo@example.com");
}

#[test]
fn fields_stay_as_long_as_their_text() {
    let field = |instruction: &str, result: &str| {
        format!("<w:fldSimple w:instr=\"{instruction}\"><w:r><w:t>{result}</w:t></w:r></w:fldSimple>")
    };
    let body = format!(
        "<w:p>{}<w:r><w:t xml:space=\"preserve\"> of </w:t></w:r>{}<w:r><w:t>, </w:t></w:r>{}<w:r><w:t>, </w:t></w:r>{}\
         </w:p>",
        field("PAGE \\* roman", "i"),
        field("NUMPAGES", "12"),
        field("REF here", "there"),
        field("DATE \\@ &quot;d MMMM yyyy&quot;", "3 May 2026")
    );
    let opened = opened(&body, &[]);
    assert!(opened.lost.has(Loss::Fields));
    let doc = opened.document;
    let instructions = |doc: &Document| {
        let parts = saved(doc);
        let text = parts.paragraphs()[0].to_owned();
        text.split("w:instr=\"")
            .skip(1)
            .map(|i| i.split('"').next().unwrap().trim().to_owned())
            .collect::<Vec<_>>()
    };
    let date = "DATE \\@ &quot;d MMMM yyyy&quot;";
    assert_eq!(instructions(&doc), ["PAGE \\* roman", "NUMPAGES", date]);
    // Its text was changed: it is that text now.
    let at = doc.body.paragraphs[0].text().find('2').unwrap();
    let doc = edited(doc, |s| {
        choose(s, (0, at), (0, at + 1));
        s.type_text("3");
    });
    assert_eq!(instructions(&doc), ["PAGE \\* roman", date]);
}

/// Half points, narrow spaces between letters, other languages, and what the file says of itself.
#[test]
fn what_nobody_sees_comes_back() {
    let run = |props: &str, text: &str| {
        format!("<w:r><w:rPr>{props}</w:rPr><w:t xml:space=\"preserve\">{text}</w:t></w:r>")
    };
    let body = format!(
        "<w:p>{}{}{}</w:p>",
        run("<w:sz w:val=\"21\"/>", "half "),
        run("<w:spacing w:val=\"-6\"/>", "narrow "),
        run("<w:lang w:val=\"de-DE\"/>", "Grüße")
    );
    let settings = "<w:trackRevisions/><w:defaultTabStop w:val=\"709\"/><w:autoHyphenation/>";
    let rels = "<Relationships><Relationship Id=\"a\" Type=\"/officeDocument\" Target=\"word/document.xml\"/>\
        <Relationship Id=\"b\" Type=\"/metadata/core-properties\" Target=\"docProps/core.xml\"/>\
        <Relationship Id=\"c\" Type=\"/custom-properties\" Target=\"docProps/custom.xml\"/>\
        <Relationship Id=\"d\" Type=\"/classificationlabels\" Target=\"docMetadata/LabelInfo.xml\"/></Relationships>";
    let label =
        "<l:labelList xmlns:l=\"l\"><l:label id=\"{0-1}\" enabled=\"1\" siteId=\"{2}\"/></l:labelList>";
    let core = "<cp:coreProperties xmlns:cp=\"c\" xmlns:dc=\"d\"><dc:title>Plan &amp; more</dc:title>\
        <dc:creator>Jo</dc:creator><cp:lastModifiedBy>Ann</cp:lastModifiedBy></cp:coreProperties>";
    let custom = "<Properties xmlns:vt=\"v\"><property fmtid=\"x\" pid=\"2\" name=\"Number\"><vt:lpwstr>A 12</vt:lpwstr>\
        </property></Properties>";
    let parts = [
        ("_rels/.rels", rels),
        ("docProps/core.xml", core),
        ("docProps/custom.xml", custom),
        ("docMetadata/LabelInfo.xml", label),
    ];
    let opened = opened(&body, &[&[("settings", settings)], &parts[..]].concat());
    assert_eq!(opened.lost.said(Language::ENGLISH), None);
    let doc = opened.document;
    // None of it shows.
    let sizes: Vec<u16> = doc.body.paragraphs[0].runs().iter().map(|r: &Run| r.format.size).collect();
    assert_eq!(sizes, [10, 10, 10]);
    let parts = saved(&doc);
    let p = parts.paragraphs()[0];
    assert!(p.contains("<w:sz w:val=\"21\"/>") && p.contains("<w:spacing w:val=\"-6\"/>"), "{p}");
    assert!(p.contains("<w:lang w:val=\"de-DE\"/>"), "{p}");
    let settings = parts.part("word/settings.xml");
    assert!(settings.contains("<w:trackRevisions/><w:defaultTabStop w:val=\"709\"/><w:autoHyphenation/>"));
    assert!(parts.part("docprops/core.xml").contains("<dc:title>Plan &amp; more</dc:title><dc:creator>Jo"));
    assert!(!parts.part("docprops/core.xml").contains("Ann"));
    assert!(!parts.part("word/styles.xml").contains("widowControl"));
    assert!(parts.part("docprops/custom.xml").contains("name=\"Number\"><vt:lpwstr>A 12<"));
    let label = "<clbl:label id=\"{0-1}\" enabled=\"1\" siteId=\"{2}\"/>";
    assert!(parts.part("docmetadata/labelinfo.xml").contains(label));
    // A size that somebody chose is that.
    let doc = edited(doc, |s| {
        choose(s, (0, 0), (0, 5));
        s.size(10);
    });
    assert!(!saved(&doc).paragraphs()[0].contains("w:sz"));
}

/// Where the printer finds the paper, what another computer needs to know of a font that it has not got, and that Word
/// is to write no names into the file: nothing of it shows here.
#[test]
fn what_the_printer_and_other_computers_go_by() {
    let font = "<w:panose1 w:val=\"020B0604030504040204\"/><w:charset w:val=\"00\"/><w:family w:val=\"swiss\"/>\
                <w:pitch w:val=\"variable\"/>";
    let fonts = format!(
        "<w:font w:name=\"Made Up\">{font}<w:embedRegular r:id=\"a\"/></w:font><w:font w:name=\"Unused\">{font}</w:font>"
    );
    let privacy = "<w:removePersonalInformation/><w:removeDateAndTime/>";
    let settings = format!("<w:zoom w:percent=\"90\"/>{privacy}<w:mirrorMargins/>");
    let margins = "<w:pgMar w:top=\"1440\" w:right=\"1440\" w:bottom=\"1440\" w:left=\"1440\" w:header=\"708\" \
                   w:footer=\"708\" w:gutter=\"0\"";
    let trays = "<w:paperSrc w:first=\"15\" w:other=\"4\"/>";
    let text = "<w:r><w:rPr><w:rFonts w:ascii=\"Made Up\" w:hAnsi=\"Made Up\"/></w:rPr><w:t>a</w:t></w:r>";
    let section = |trays: &str| format!("<w:sectPr>{margins}/>{trays}</w:sectPr>");
    let body = format!("<w:p>{text}</w:p>{}", section(trays));
    let parts = [("settings", settings.as_str()), ("fontTable", &fonts)];
    let mut doc = opened(&body, &parts).document;
    for _ in 0..2 {
        let parts = saved(&doc);
        assert!(parts.part("word/settings.xml").contains(&format!("{privacy}<w:mirrorMargins/>")));
        let table = parts.part("word/fonttable.xml");
        assert!(table.contains(&format!("<w:font w:name=\"Made Up\">{font}</w:font>")), "{table}");
        assert!(!table.contains("Unused"), "{table}");
        let text = parts.part("word/document.xml");
        assert!(text.contains(&format!(" o:word=\"1\"/>{trays}")), "{text}");
        doc = read(&to_docx(&doc, &Even), &[], &Even).unwrap().document;
    }
    // Sections with paper from different trays are asked about.
    let two = format!("<w:p><w:pPr>{}</w:pPr>{text}</w:p>{}", section(trays), section(""));
    assert!(opened(&two, &[]).lost.has(Loss::Pages));
    let one = format!("<w:p><w:pPr>{}</w:pPr>{text}</w:p>{}", section(trays), section(trays));
    assert!(!opened(&one, &[]).lost.has(Loss::Pages));
}

/// How lines are set in a document that an older Word began, and what newer ones do besides.
#[test]
fn what_an_older_word_went_by() {
    let setting = |name: &str, says: &str| crate::docx::compat_setting(name, says);
    let [ours, theirs] = ["15", "12"].map(|mode| setting("compatibilityMode", mode));
    let older = "<w:ulTrailSpace/><w:doNotExpandShiftReturn/><w:doNotUseHTMLParagraphAutoSpacing/>";
    let signs = setting("enableOpenTypeFeatures", "1");
    let unknown = setting("somethingNew", "1");
    let compat =
        format!("{older}<w:growAutofit/><w:splitPgBreakAndParaMark/>{theirs}{signs}{unknown}{signs}");
    let settings = format!("<w:compat>{compat}</w:compat>");
    let mut doc = opened(&p("a"), &[("settings", &settings)]).document;
    for _ in 0..2 {
        let parts = saved(&doc);
        let settings = parts.part("word/settings.xml");
        assert!(settings.contains(&format!("<w:compat>{older}{theirs}{signs}</w:compat>")), "{settings}");
        doc = read(&to_docx(&doc, &Even), &[], &Even).unwrap().document;
    }

    // A document stays one of the Word that it was made for. In an older one the text in a table is as far from the
    // margin as the table is in a newer one.
    let place = "<w:tblInd w:w=\"400\" w:type=\"dxa\"/>";
    let body = format!(
        "<w:tbl><w:tblPr>{place}</w:tblPr><w:tblGrid><w:gridCol w:w=\"2000\"/></w:tblGrid><w:tr><w:tc>{}</w:tc></w:tr>\
         </w:tbl>{}",
        p("a"),
        p("b")
    );
    let places = ["", &theirs, &ours].map(|mode| {
        let settings = format!("<w:compat>{mode}</w:compat>");
        let mut doc = opened(&body, &[("settings", &settings)]).document;
        for _ in 0..2 {
            let parts = saved(&doc);
            assert!(parts.part("word/settings.xml").contains(&settings));
            assert!(parts.part("word/document.xml").contains(place), "{mode}");
            doc = read(&to_docx(&doc, &Even), &[], &Even).unwrap().document;
        }
        let table = doc.body.paragraphs[0].table_before.as_ref().unwrap();
        table.left(doc.paper.column_width().as_points())
    });
    assert_eq!(places, [92.0 - 5.75, 92.0 - 5.75, 92.0]);
    let made_here = Document::default();
    assert!(saved(&made_here).part("word/settings.xml").contains(&ours));
}

/// The page is as long and wide as it was, and its header and its footer are as far from the paper's edge: the empty
/// lines that keep them from it here are not in the file.
#[test]
fn the_page_as_it_was() {
    let size = "<w:pgSz w:w=\"11906\" w:h=\"16838\"/>";
    let margins = "<w:pgMar w:top=\"1417\" w:right=\"1417\" w:bottom=\"1134\" w:left=\"1417\" w:header=\"708\" \
                   w:footer=\"709\" w:gutter=\"0\"";
    let tabs =
        "<w:tabs><w:tab w:val=\"center\" w:pos=\"4513\"/><w:tab w:val=\"right\" w:pos=\"9026\"/></w:tabs>";
    let indents = "<w:ind w:left=\"567\" w:right=\"283\" w:hanging=\"357\"/>";
    let own = "<w:tabs><w:tab w:val=\"left\" w:pos=\"4252\"/></w:tabs>";
    let body = format!("<w:p><w:pPr>{own}{indents}</w:pPr><w:r><w:t>a</w:t></w:r></w:p>")
        + "<w:sectPr><w:headerReference w:type=\"default\" r:id=\"h\"/><w:footerReference w:type=\"default\" r:id=\"f\"/>"
        + size
        + margins
        + "/></w:sectPr>";
    let relations = "<Relationships><Relationship Id=\"h\" Type=\"x/header\" Target=\"head.xml\"/>\
        <Relationship Id=\"f\" Type=\"x/footer\" Target=\"foot.xml\"/></Relationships>";
    let band = |style: &str, text: &str| {
        format!(
            "<w:p><w:pPr><w:pStyle w:val=\"{style}\"/></w:pPr><w:r><w:t>{text}</w:t><w:tab/><w:t>1</w:t></w:r></w:p>"
        )
    };
    let head = format!("<w:hdr {SPACES}>{}</w:hdr>", band("Header", "top"));
    let foot = format!("<w:ftr {SPACES}>{}{}</w:ftr>", band("Footer", "one"), band("Footer", "two"));
    let style = |id: &str, name: &str| {
        format!(
            "<w:style w:type=\"paragraph\" w:styleId=\"{id}\"><w:name w:val=\"{name}\"/><w:pPr>{tabs}</w:pPr></w:style>"
        )
    };
    let styles = style("Header", "header") + &style("Footer", "footer");
    let parts = [
        ("styles", styles.as_str()),
        ("word/_rels/document.xml.rels", relations),
        ("word/head.xml", &head),
        ("word/foot.xml", &foot),
    ];
    let doc = opened(&body, &parts).document;
    assert_eq!([doc.headers[1].paragraphs.len(), doc.footers[1].paragraphs.len()], [3, 4]);
    let count = |parts: &Parts, name: &str| parts.part(name).matches("<w:p>").count();
    let again = |doc: &Document| read(&to_docx(doc, &Even), &[], &Even).unwrap().document;
    let mut doc = doc;
    for _ in 0..2 {
        let parts = saved(&doc);
        let text = parts.part("word/document.xml");
        assert!(text.contains(size) && text.contains(margins), "{text}");
        assert_eq!([count(&parts, "word/header2.xml"), count(&parts, "word/footer2.xml")], [1, 2]);
        // So are its tab stops, which are the styles' and not its own, and its indents, though a document has quarters
        // of a point.
        assert_eq!(
            parts.part("word/styles.xml").matches(tabs).count(),
            2,
            "{}",
            parts.part("word/styles.xml")
        );
        assert!(!parts.part("word/header2.xml").contains("<w:tabs>") && text.contains(indents), "{text}");
        assert!(text.contains(own), "{text}");
        // It looks the same when it is opened again.
        let back = again(&doc);
        assert_eq!(differs(&doc, &back, &Even), None);
        doc = back;
    }
    // Somebody wrote in one of those lines: then they are all text.
    let mut other = doc.clone();
    other.headers[1].insert(Position::new(0, 0), "x", &doc.headers[1].paragraphs[2].runs()[0].format);
    let parts = saved(&other);
    assert!(parts.part("word/document.xml").contains(" w:header=\"0\""));
    assert_eq!([count(&parts, "word/header2.xml"), count(&parts, "word/footer2.xml")], [3, 4]);
    assert_eq!(differs(&other, &again(&other), &Even), None);
    // Somebody took the text of the footer out. Then nothing would tell that there are lines below it too.
    let mut other = doc.clone();
    for p in &mut other.footers[1].paragraphs[..2] {
        let end = p.text().len();
        p.delete(0..end);
    }
    let parts = saved(&other);
    assert!(parts.part("word/document.xml").contains(margins));
    assert_eq!([count(&parts, "word/header2.xml"), count(&parts, "word/footer2.xml")], [1, 4]);
    assert_eq!(differs(&other, &again(&other), &Even), None);
    let back = again(&other);
    assert_eq!((back.paper, back.footers[1].paragraphs.len()), (other.paper, 4));
    // Another paper, and more room above the text.
    let mut other = doc.clone();
    other.paper = Paper { header: doc.paper.header + Twips::points(20), ..Paper::LETTER };
    let parts = saved(&other);
    let text = parts.part("word/document.xml");
    assert!(
        text.contains("<w:pgSz w:w=\"12240\" w:h=\"15840\"/>") && text.contains("<w:pgMar w:top=\"1800\""),
        "{text}"
    );
}

/// Word's own tab stops need no words: there are as many of them as the line is long.
#[test]
fn words_own_tab_stops() {
    let body = "<w:p><w:r><w:t>a</w:t><w:tab/><w:t>b</w:t></w:r></w:p>";
    let settings = [("settings", "<w:defaultTabStop w:val=\"709\"/>")];
    let doc = opened(body, &settings).document;
    assert!(doc.body.paragraphs[0].format.tabs.len() > 5);
    let parts = saved(&doc);
    assert!(!parts.part("word/document.xml").contains("<w:tabs>"), "{}", parts.part("word/document.xml"));
    assert!(!parts.part("word/styles.xml").contains("<w:tabs>"));
    let back = read(&to_docx(&doc, &Even), &[], &Even).unwrap().document;
    assert_eq!(differs(&doc, &back, &Even), None);
    // Somebody took them away: then there are none in Word either.
    let mut doc = doc;
    doc.body.paragraphs[0].format.tabs.clear();
    let parts = saved(&doc);
    assert!(parts.part("word/settings.xml").contains("<w:defaultTabStop w:val=\"31680\"/>"));
    // What was Word's own before is each paragraph's own then, also in a cell.
    let tabbed = "<w:p><w:r><w:t>a</w:t><w:tab/><w:t>b</w:t></w:r></w:p>";
    let cell = "<w:tbl><w:tblGrid><w:gridCol w:w=\"3000\"/></w:tblGrid><w:tr><w:tc>".to_owned() + tabbed;
    let mut doc = opened(&(cell + "</w:tc></w:tr></w:tbl>" + tabbed), &settings).document;
    assert!(!saved(&doc).part("word/document.xml").contains("<w:tabs>"));
    doc.body.paragraphs[0].format.tabs.clear();
    assert!(saved(&doc).part("word/document.xml").contains("<w:tabs>"));
    let back = read(&to_docx(&doc, &Even), &[], &Even).unwrap().document;
    let rulers = |doc: &Document| {
        let p = &doc.body.paragraphs[0];
        let table = p.table_before.as_ref().unwrap();
        [&table.cells[0].story.paragraphs[0], p].map(|p| p.format.tabs.clone())
    };
    assert_eq!(rulers(&doc), rulers(&back));
}

/// A tab that says itself where it goes to does so again, as long as the tab stops are what they were.
#[test]
fn a_tab_to_the_end_of_the_line() {
    let end = "<w:ptab w:relativeTo=\"margin\" w:alignment=\"right\" w:leader=\"none\"/>";
    let body = format!("<w:p><w:r><w:t>a</w:t></w:r><w:r>{end}</w:r><w:r><w:t>b</w:t></w:r></w:p>");
    let opened = opened(&body, &[]);
    assert!(opened.lost.is_empty());
    assert_eq!(opened.document.body.paragraphs[0].text(), "a\tb");
    let of = |doc: &Document| saved(doc).part("word/document.xml").to_owned();
    let doc = edited(opened.document, |s| {
        s.caret(Position::new(0, 1));
        s.type_text("\tc");
    });
    // One that somebody typed beside it is a tab like any.
    let kept = format!("<w:tab/><w:t xml:space=\"preserve\">c</w:t>{end}<w:t xml:space=\"preserve\">b</w:t>");
    let bare = |text: &str| text.replace("</w:r><w:r>", "");
    assert!(bare(&of(&doc)).contains(&kept), "{}", of(&doc));
    let mut doc = doc;
    let stop = Tab { position: Twips::points(100), kind: crate::format::TabKind::Left };
    doc.body.paragraphs[0].format.tabs = vec![stop];
    assert!(!of(&doc).contains("w:ptab"));
}

/// What is asked about: what a file has that does not come back, each kind once.
#[test]
fn what_is_lost_is_known() {
    let said = |body: &str, parts: &[(&str, &str)]| {
        opened(body, parts).lost.said(Language::ENGLISH).unwrap_or_default()
    };
    let run = |props: &str| format!("<w:p><w:r><w:rPr>{props}</w:rPr><w:t>a</w:t></w:r></w:p>");
    let para = |props: &str| format!("<w:p><w:pPr>{props}</w:pPr><w:r><w:t>a</w:t></w:r></w:p>");
    // A text as most are has nothing to lose.
    let usual = format!(
        "{}{}<w:sectPr><w:pgSz w:w=\"11906\" w:h=\"16838\"/><w:pgMar w:left=\"1417\"/><w:cols w:space=\"708\"/>\
         <w:docGrid w:linePitch=\"360\"/></w:sectPr>",
        run(
            "<w:b/><w:bCs/><w:color w:val=\"FF0000\" w:themeColor=\"accent1\"/><w:lang w:val=\"en-US\"/><w:caps w:val=\"0\"/>"
        ),
        para("<w:jc w:val=\"center\"/><w:spacing w:after=\"120\"/><w:widowControl/>")
    );
    assert_eq!(said(&usual, &[]), "");
    let control = |of: &str| {
        format!(
            "<w:sdt><w:sdtPr>{of}</w:sdtPr><w:sdtContent><w:p><w:r><w:t>a</w:t></w:r></w:p></w:sdtContent></w:sdt>"
        )
    };
    // Nobody sees these.
    for body in [
        run("<w:highlight w:val=\"white\"/><w:shd w:val=\"clear\" w:fill=\"FFFFFF\"/>"),
        run("<w:w w:val=\"99\"/>"),
        run("<w:rtl/><w:cs/>"),
        para("<w:textDirection w:val=\"btLr\"/>"),
        para("<w:rPr><w:highlight w:val=\"yellow\"/><w:caps/><w:rtl/><w14:glow/></w:rPr>"),
        control("<w:id w:val=\"1\"/><w:tag w:val=\"goog_rdk_0\"/><w:text/>"),
        run("<mc:AlternateContent><mc:Choice Requires=\"w16se\"/><mc:Fallback><w:rFonts w:ascii=\"Segoe UI Emoji\"/></mc:Fallback>\
             </mc:AlternateContent>"),
        p("a") + "<w:permStart w:id=\"1\" w:edGrp=\"everyone\"/><w:permEnd w:id=\"1\"/>",
        "<w:background w:color=\"FFFFFF\"/>".into(),
        "<w:tbl><w:tblPr><w:tblCellSpacing w:w=\"0\" w:type=\"dxa\"/><w:tblCaption w:val=\"Prices\"/></w:tblPr><w:tblGrid>\
         <w:gridCol w:w=\"3000\"/><w:tblGridChange w:id=\"1\"><w:tblGrid/></w:tblGridChange></w:tblGrid><w:tr><w:tc><w:p/>\
         </w:tc></w:tr></w:tbl><w:p/>"
            .into(),
    ] {
        assert_eq!(said(&body, &[]), "", "{body}");
    }
    const FIELDS: &str = "fields that Word brings up to date, such as a table of contents";
    let signs = |all: &[&str]| {
        let of = |sign: &&str| match *sign {
            "TITLE" => "<w:r><w:instrText>TITLE</w:instrText></w:r>".to_owned(),
            sign => format!("<w:r><w:fldChar w:fldCharType=\"{sign}\"/></w:r><w:r><w:t>a</w:t></w:r>"),
        };
        all.iter().map(of).collect::<String>()
    };
    let hebrew = "<w:p><w:r><w:rPr><w:rtl/></w:rPr><w:t>\u{5e9}\u{5dc}\u{5d5}\u{5dd}</w:t></w:r><w:r><w:t>a</w:t></w:r></w:p>";
    let guarded = "<w:documentProtection w:edit=\"readOnly\" w:enforcement=\"1\"/>";
    let parted = p("a") + "<w:permStart w:id=\"1\"/><w:permEnd w:id=\"1\"/>";
    assert_eq!(said(&parted, &[("settings", guarded)]), "fields to fill in");
    assert_eq!(said(&p("a"), &[("settings", guarded)]), "");
    for (body, expected) in [
        ("<w:p><w:ins w:id=\"1\"><w:r><w:t>a</w:t></w:r></w:ins></w:p>".to_owned(), "the tracked changes"),
        ("<w:p><w:del w:id=\"1\"><w:r><w:delText>a</w:delText></w:r></w:del></w:p>".into(), "the tracked changes"),
        (run("<w:rPrChange w:id=\"1\"><w:rPr/></w:rPrChange>"), "the tracked changes"),
        ("<w:p><w:r><w:commentReference w:id=\"1\"/></w:r></w:p>".into(), "1 comment"),
        (run("<w:highlight w:val=\"yellow\"/>"), "highlighting"),
        (run("<w:smallCaps/>"), "small caps and all caps"),
        (run("<w:vanish/>"), "hidden text, which is hidden no more"),
        (hebrew.into(), "text that runs from right to left or upright"),
        (para("<w:bidi/>"), "text that runs from right to left or upright"),
        (run("<w:w w:val=\"80\"/>"), "text effects"),
        (run("<w:dstrike/>"), "text effects"),
        (run("<w:color w:val=\"0000FF\"/><w:u w:val=\"single\" w:color=\"FF0000\"/>"), "text effects"),
        (run("<w:color w:val=\"0000FF\"/><w:u w:val=\"single\" w:color=\"0000ff\"/>"), ""),
        (run("<w:u w:val=\"single\" w:color=\"000000\"/>"), ""),
        (para("<w:rPr><w:del w:id=\"1\"/></w:rPr>"), "the tracked changes"),
        (para("<w:rPr><w:vanish/></w:rPr>"), "hidden text, which is hidden no more"),
        ("<w:background w:color=\"FFFF00\"/>".into(), "borders and background colours"),
        (control("<w:showingPlcHdr/><w:text/>"), "fields to fill in"),
        (run("<w:something/>"), "something that WriteThen does not know"),
        (para("<w:spacing w:line=\"200\" w:lineRule=\"auto\"/>"), "line spacing of less than single"),
        (para("<w:pBdr><w:top w:val=\"single\"/></w:pBdr>"), "borders and background colours"),
        (para("<w:framePr w:dropCap=\"drop\"/>"), "drop caps"),
        ("<w:p><w:hyperlink w:anchor=\"x\"><w:r><w:t>a</w:t></w:r></w:hyperlink></w:p>".into(), "links within the document"),
        ("<w:something/>".into(), "something that WriteThen does not know"),
        // One without a text is nowhere here, and one with paragraphs in it is what it shows.
        ("<w:p><w:fldSimple w:instr=\"SEQ a \\h\"/></w:p>".into(), FIELDS),
        (format!("<w:p>{}</w:p><w:p>{}</w:p>", signs(&["begin", "TITLE", "separate"]), signs(&["end"])), FIELDS),
        (
            "<w:sdt><w:sdtPr><w:date/></w:sdtPr><w:sdtContent><w:p/></w:sdtContent></w:sdt>".into(),
            "fields to fill in",
        ),
        (
            "<w:tbl><w:tblPr><w:tblCellSpacing w:w=\"15\" w:type=\"dxa\"/></w:tblPr><w:tblGrid><w:gridCol w:w=\"3000\"/>\
             </w:tblGrid><w:tr><w:tc><w:p/></w:tc></w:tr></w:tbl><w:p/>"
                .into(),
            "some of the looks of the tables",
        ),
        (
            "<w:p/><w:sectPr><w:pgSz w:w=\"11906\"/><w:lnNumType w:countBy=\"5\"/></w:sectPr>".into(),
            "some of the page settings",
        ),
        (
            "<w:p><w:pPr><w:sectPr><w:pgSz w:w=\"1000\"/></w:sectPr></w:pPr></w:p><w:p/><w:sectPr><w:pgSz w:w=\"2000\"/>\
             </w:sectPr>"
                .into(),
            "some of the page settings",
        ),
        (
            "<w:tbl><w:tblGrid><w:gridCol w:w=\"3000\"/></w:tblGrid><w:tr><w:tc><w:tbl><w:tr><w:tc><w:p/></w:tc></w:tr>\
             </w:tbl><w:p/></w:tc></w:tr></w:tbl><w:p/>"
                .into(),
            "tables within tables",
        ),
        ("<w:p><w:r><w:endnoteReference w:id=\"2\"/></w:r></w:p>".into(), "the endnotes, which become footnotes"),
        (
            "<w:p/><w:sectPr><w:footnotePr><w:numFmt w:val=\"lowerRoman\"/></w:footnotePr></w:sectPr>".into(),
            "how the notes are numbered or where they stand",
        ),
        (
            "<w:p><w:r><w:pict><v:shape><v:textbox><w:txbxContent><w:p><w:r><w:t>a</w:t></w:r></w:p></w:txbxContent></v:textbox></v:shape></w:pict>\
             </w:r></w:p>"
                .into(),
            "1 text box or drawing",
        ),
        ("<w:p><m:oMath><m:r><m:t>a</m:t></m:r></m:oMath></w:p>".into(), "1 formula"),
    ] {
        assert_eq!(said(&body, &[]), expected, "{body}");
    }
    for part in ["docMetadata/", "docMetadata/docMark.xml"] {
        assert_eq!(said(&p("a"), &[(part, "x")]), "");
    }
    // Things that are parts of their own.
    for (part, expected) in [
        ("word/fonts/font1.odttf", "the fonts within the file"),
        ("_xmlsignatures/sig1.xml", "the digital signature"),
        ("word/vbaProject.bin", "something that WriteThen does not know"),
        ("docMetadata/other.xml", "something that WriteThen does not know"),
    ] {
        assert_eq!(said(&p("a"), &[(part, "x")]), expected);
    }
    // What stands in a table of contents is no more than that.
    let sign = |kind: &str| format!("<w:r><w:fldChar w:fldCharType=\"{kind}\"/></w:r>");
    let contents = format!(
        "<w:p>{}<w:r><w:instrText> TOC \\o </w:instrText></w:r>{}<w:hyperlink w:anchor=\"_Toc1\"><w:r><w:t>One</w:t>\
         </w:r></w:hyperlink></w:p><w:p>{}</w:p>",
        sign("begin"),
        sign("separate"),
        sign("end")
    );
    assert_eq!(said(&contents, &[]), "fields that Word brings up to date, such as a table of contents");
    // A style counts only if there is text in it.
    let styles = "<w:style w:type=\"paragraph\" w:default=\"1\" w:styleId=\"Normal\"><w:name w:val=\"Normal\"/></w:style>\
        <w:style w:type=\"paragraph\" w:styleId=\"Loud\"><w:name w:val=\"Loud\"/><w:qFormat/><w:rPr><w:caps/></w:rPr></w:style>\
        <w:style w:type=\"paragraph\" w:styleId=\"Louder\"><w:name w:val=\"Louder\"/><w:basedOn w:val=\"Loud\"/></w:style>";
    assert_eq!(said(&para(""), &[("styles", styles)]), "");
    let loud = para("<w:pStyle w:val=\"Louder\"/>");
    assert_eq!(said(&loud, &[("styles", styles)]), "small caps and all caps");
    // Several, in the program's words for a list.
    let two = "<w:p><w:r><w:commentReference w:id=\"1\"/><w:commentReference w:id=\"2\"/></w:r></w:p>"
        .to_owned()
        + &run("<w:highlight w:val=\"yellow\"/><w:em w:val=\"dot\"/>");
    let lost = opened(&two, &[]).lost;
    assert_eq!(lost.said(Language::ENGLISH).unwrap(), "2 comments, highlighting and text effects");
    assert_eq!(
        lost.said(Language::find("nl", false)).unwrap(),
        "2 opmerkingen, markeringen en teksteffecten"
    );
    assert!(lost.beside(&lost).is_empty());
    for (loss, n) in Loss::ALL.into_iter().flat_map(|loss| [(loss, 1), (loss, 2)]) {
        let mut lost = Losses::default();
        lost.add(loss, n);
        let said = |code: &str| lost.said(Language::find(code, false)).unwrap();
        assert_ne!(said("nl"), said("en"), "it has its words in Dutch");
    }
}

/// And what the document has by now that Word has no place for.
#[test]
fn what_word_has_no_place_for() {
    let doc = opened(&p("a\u{9}b"), &[]).document;
    let lost = |doc: &Document| {
        let written = crate::docx::to_docx_with(doc, &Even, &|_| None);
        written.lost().said(Language::ENGLISH).unwrap_or_default()
    };
    assert_eq!(lost(&doc), "");
    let with = |change: &dyn Fn(&mut Document)| {
        let mut doc = doc.clone();
        change(&mut doc);
        lost(&doc)
    };
    const OWN: &str = "settings that only WriteThen has";
    assert_eq!(with(&|doc| doc.paper.wrap = Twips::points(30)), OWN);
    assert_eq!(with(&|doc| doc.paper.ruler = 80), OWN);
    assert_eq!(with(&|doc| doc.numbering.auto_notes = false), OWN);
    assert_eq!(with(&|doc| doc.body.paragraphs[0].insert_leader(1, '=', &CharFormat::default())), OWN);
    assert_eq!(with(&|doc| doc.body.paragraphs[0].insert_leader(1, '•', &CharFormat::default())), OWN);
    assert_eq!(with(&|doc| doc.body.paragraphs[0].insert_leader(1, '.', &CharFormat::default())), "");
    // Word has the leader with the tab stop, for both lines: the second one has none here.
    let two_lines = |doc: &mut Document, leaders: &[(usize, char)]| {
        let p = &mut doc.body.paragraphs[0];
        let end = p.text().len();
        p.insert(end, &format!(" {} next\tc", "x".repeat(66)), &CharFormat::default());
        let tabs: Vec<_> = p.text().match_indices('\t').map(|(at, _)| at).collect();
        let leaders: Vec<_> = leaders.iter().map(|&(n, c)| (tabs[n], c)).collect();
        p.set_leaders(&leaders);
    };
    let first =
        |doc: &Document| crate::layout::stops(&doc.body.paragraphs[0], &Even, doc.paper.column_width());
    let mut both = doc.clone();
    two_lines(&mut both, &[]);
    assert!(matches!(first(&both)[..], [(_, Some(a)), (_, Some(b))] if a == b), "{:?}", first(&both));
    assert_eq!(with(&|doc| two_lines(doc, &[(0, '.')])), OWN);
    assert_eq!(with(&|doc| two_lines(doc, &[(0, '.'), (1, '.')])), "");
    assert_eq!(with(&|doc| doc.paper.height = Twips::points(23 * 72)), "the size of the pages");
    // What the binding, the columns and the header are is in the file.
    assert_eq!(
        with(&|doc| {
            doc.paper.binding = [Twips(720), Twips(0)];
            (doc.paper.alternate, doc.paper.columns) = (true, 2);
            doc.numbering.first_page = 5;
        }),
        ""
    );
}

/// The number of an endnote is as large as the text beside it, and stays that.
#[test]
fn numbers_of_endnotes() {
    let styles = "<w:docDefaults><w:rPrDefault><w:rPr><w:sz w:val=\"22\"/></w:rPr></w:rPrDefault></w:docDefaults>\
        <w:style w:type=\"character\" w:styleId=\"E\"><w:name w:val=\"endnote reference\"/><w:rPr>\
        <w:vertAlign w:val=\"superscript\"/></w:rPr></w:style>";
    let body = "<w:p><w:r><w:t>a</w:t></w:r><w:r><w:rPr><w:rStyle w:val=\"E\"/></w:rPr><w:endnoteReference w:id=\"2\"/>\
        </w:r></w:p>";
    let notes = "<w:endnote w:id=\"2\"><w:p><w:r><w:t>note</w:t></w:r></w:p></w:endnote>";
    let doc = opened(body, &[("styles", styles), ("endnotes", notes)]).document;
    let back = read(&to_docx(&doc, &Even), &[], &Even).unwrap().document;
    let sizes =
        |doc: &Document| doc.body.paragraphs[0].runs().iter().map(|r| r.format.size).collect::<Vec<_>>();
    assert_eq!((sizes(&doc), sizes(&back)), (vec![11, 11], vec![11, 11]));
}

/// The copy that is kept for the case of a crash has all of it too, and what is to be asked about.
#[test]
fn a_copy_for_a_crash() {
    use crate::of_word::copy;
    let link = link("a", "this page");
    let words = format!(
        "<w:p><w:pPr><w:spacing w:line=\"360\"/></w:pPr><w:r><w:rPr><w:sz w:val=\"21\"/><w:lang w:val=\"de-DE\"/></w:rPr><w:t xml:space=\"preserve\">Half </w:t>\
         </w:r>{link}<w:r><w:commentReference w:id=\"1\"/></w:r></w:p>"
    );
    let long = table("<w:tblInd w:w=\"1063\" w:type=\"dxa\"/><w:tblCaption w:val=\"Prices\"/>", 0..150);
    let heading = "<w:p><w:pPr><w:keepNext/><w:spacing w:line=\"236\" w:lineRule=\"exact\"/></w:pPr>\
                   <w:r><w:t>Heading</w:t></w:r></w:p>"
        .to_owned();
    let body = [
        item(7, 0, "one"),
        words,
        item(7, 0, "two"),
        item(7, 0, "one"),
        item(8, 0, "sign"),
        long,
        heading,
        p("end").replace("</w:r>", "<w:br/><w:t>of all</w:t></w:r>"),
    ]
    .concat();
    let core =
        "<cp:coreProperties xmlns:cp=\"c\" xmlns:dc=\"d\"><dc:title>Plan</dc:title></cp:coreProperties>";
    let opened = opened(&body, &[("numbering", NUMBERS), LINKS, ("docProps/core.xml", core)]);
    let mut session = Session::open(opened.document, Even);
    session.caret(Position::new(2, 6));
    session.type_text(" and more");
    let mut doc = session.document();
    // It is not in the file now, but may be again.
    doc.body.paragraphs[1].format.line_spacing = LineSpacing::Fixed(Twips::points(30));
    let session = Session::open(doc.clone(), Even);
    let place = crate::place::WindowPlace::start(&doc.paper);
    let told = [opened.lost, Losses::default()];
    assert!(opened.lost.has(Loss::Comments));
    let bytes = session.to_write(&place).copy(&told);
    let mut back = crate::wn::read(&bytes).unwrap();
    // As WriteNow's file it is the text alone.
    assert!(!items(&saved(&back)).contains('#'));
    assert_eq!(copy::take(&bytes, &mut back), Some(told));
    let [before, after] = [&doc, &back].map(saved);
    assert!(items(&after).starts_with("#-###-"));
    for (name, text) in &before.0 {
        let both = [text.as_str(), after.part(name)];
        let at = both[0].bytes().zip(both[1].bytes()).position(|(a, b)| a != b).unwrap_or(0);
        assert!(both[0] == both[1], "{name}: {:?}", both.map(|t| t.get(at..(at + 200).min(t.len()))));
    }
    let lines = |doc: &Document| doc.word.as_ref().unwrap().lines.clone();
    assert_eq!(lines(&back), [(0, Lines::Times(360)), (0, Lines::Twips(-236)), (0, Lines::Times(240))]);
    assert_eq!(lines(&doc), lines(&back));
    // Without anything of Word there is nothing behind it, and what is cut off is nothing.
    let plain = Session::open(Document::from_text("a", false), Even);
    let place = crate::place::WindowPlace::start(&plain.document().paper);
    assert_eq!(plain.to_write(&place).copy(&Default::default()), plain.saved(&place));
    assert_eq!(copy::take(&plain.saved(&place), &mut back), None);
    for cut in [bytes.len() - 1, bytes.len() - 9, bytes.len() - 200] {
        assert_eq!(copy::take(&bytes[..cut], &mut back), None);
    }
    let mut wrong = bytes.clone();
    let at = wrong.len() - 12;
    wrong[at..at + 4].fill(0xff);
    assert_eq!(copy::take(&wrong, &mut back), None);
}

// What random edits have shown (`monkey.rs`).

/// The text of the tables to come is as it was, however often a document with a table is saved and opened again.
#[test]
fn the_room_in_cells_is_not_that_of_the_style() {
    let mut doc = opened(&(table("<w:tblInd w:w=\"63\" w:type=\"dxa\"/>", 0..2) + &p("end")), &[]).document;
    let ruler = |doc: &Document| doc.styles.get(crate::style::TABLE).unwrap().para.clone();
    let first = ruler(&doc);
    for _ in 0..3 {
        doc = read(&to_docx(&doc, &Even), &[], &Even).unwrap().document;
        assert_eq!(ruler(&doc), first);
    }
}

/// An item under a new header, whose number looks as all text does, stays an item.
#[test]
fn an_item_where_a_header_begins() {
    let body = item(7, 1, "first")
        + &item(7, 1, "second")
        + "<w:sectPr><w:headerReference w:type=\"default\" r:id=\"h\"/></w:sectPr>";
    let relations =
        "<Relationships><Relationship Id=\"h\" Type=\"x/header\" Target=\"header1.xml\"/></Relationships>";
    let header = format!("<w:hdr {SPACES}>{}</w:hdr>", p("above"));
    let parts =
        [("numbering", NUMBERS), ("word/_rels/document.xml.rels", relations), ("word/header1.xml", &header)];
    let doc = opened(&body, &parts).document;
    assert_eq!(lines(&doc.body), "\u{e001}a.\tfirst\nb.\tsecond");
    assert_eq!(items(&saved(&doc)), "##");
}

/// What WriteThen notes for itself has a name that each part says it has: without it no program can read the file.
#[test]
fn own_words_are_told_in_each_part() {
    // Here a table is as wide as the text and not to its left, and the file has it otherwise.
    let wide = table("<w:tblInd w:w=\"-300\" w:type=\"dxa\"/>", 0..1).replace("3000", "8000");
    let body =
        wide.clone() + &p("end") + "<w:sectPr><w:headerReference w:type=\"default\" r:id=\"h\"/></w:sectPr>";
    let relations =
        "<Relationships><Relationship Id=\"h\" Type=\"x/header\" Target=\"header1.xml\"/></Relationships>";
    let header = format!("<w:hdr {SPACES}>{wide}{}</w:hdr>", p("above"));
    let mut doc =
        opened(&body, &[("word/_rels/document.xml.rels", relations), ("word/header1.xml", &header)]).document;
    let check = |doc: &Document| {
        let parts = saved(doc);
        for name in ["word/document.xml", "word/header2.xml"] {
            let text = parts.part(name);
            assert!(text.contains(" o:word=\"") && text.contains(" xmlns:o=\""), "{name}: {text}");
        }
        assert!(!parts.part("word/settings.xml").contains("xmlns:o="));
    };
    check(&doc);
    // Also where the room for the header is another one, and the page is no longer like the file's.
    doc.paper.header += Twips::points(20);
    check(&doc);
}

/// A number of which a part looks otherwise is text: Word has one look for it.
#[test]
fn a_number_of_two_looks() {
    let doc = edited(list(), |s| {
        choose(s, (2, 0), (2, 2));
        s.style(crate::session::StyleCommand::Color(crate::format::Rgb { red: 0xffff, green: 0, blue: 0 }));
    });
    let parts = saved(&doc);
    assert_eq!(items(&parts), "##-###");
    assert_eq!(parts.shown().join("\n"), lines(&doc.body));
    let back = read(&to_docx(&doc, &Even), &[], &Even).unwrap().document;
    assert_eq!(differs(&doc, &back, &Even), None);
}

/// A tab after a number that goes to the indent has no tab stop, so what fills it has no place in Word.
#[test]
fn a_leader_to_the_indent() {
    let mut doc = list();
    let own = |doc: &Document| crate::docx::to_docx_with(doc, &Even, &|_| None).lost().has(Loss::Own);
    assert!(!own(&doc));
    let at = doc.body.paragraphs[1].text().find('\t').unwrap();
    doc.body.paragraphs[1].set_leaders(&[(at, '.')]);
    assert!(own(&doc));
}

/// The page has the margins that most of the text has. A table stays where it is when these change, there and here.
#[test]
fn a_table_while_the_margins_change() {
    let left = |doc: &Document| doc.body.paragraphs[0].table_before.as_ref().unwrap().ruler.left_margin;
    let of = |doc: &Document| twips_of(after(saved(doc).part("word/document.xml"), "<w:tblInd w:w=\""));
    for (place, here) in [(203, 1528), (63, 1440)] {
        let props = format!("<w:tblInd w:w=\"{place}\" w:type=\"dxa\"/>");
        let mut doc = opened(&(table(&props, 0..2) + &p("one") + &p("two") + &p("three")), &[]).document;
        assert_eq!((left(&doc), of(&doc)), (Twips(here), place));
        for p in &mut doc.body.paragraphs {
            (p.format.left_margin, p.format.first_line) = (Twips(2880), Twips(2880));
        }
        let back = read(&to_docx(&doc, &Even), &[], &Even).unwrap().document;
        let then = place - 1440;
        assert_eq!((left(&back), of(&doc), of(&back)), (Twips(here), then, then));
    }
}

/// A table of Word's that was too wide for the text is no narrower when the file is opened again than it was, also
/// where the text has got columns.
#[test]
fn a_table_wider_than_a_column() {
    let wide = table("", 0..2).replace("3000", "9000");
    let mut doc = opened(&(wide + &p("end")), &[]).document;
    let width = |doc: &Document| doc.body.paragraphs[0].table_before.as_ref().unwrap().rect.right;
    let here = width(&doc);
    assert!(here < 600);
    doc.paper.columns = 3;
    let bytes = to_docx(&doc, &Even);
    assert_eq!(width(&read(&bytes, &[], &Even).unwrap().document), here);
    assert!(saved(&doc).part("word/document.xml").contains("<w:tblW w:w=\"18000\""));
}

/// A row can be as high as a WriteNow document has a number for, and is one when the file is opened again.
#[test]
fn a_row_of_many_pages() {
    let mut doc = opened(&(table("", 0..1) + &p("end")), &[]).document;
    let table = |doc: &Document| doc.body.paragraphs[0].table_before.as_ref().unwrap().rect;
    let own = doc.body.paragraphs[0].table_before.as_mut().unwrap();
    let line = own.cells[0].story.paragraphs[0].clone();
    own.cells[0].story.paragraphs.push(line.clone());
    let before = own.rect.bottom;
    crate::table::refit(own, &Even, &[]);
    let lines = usize::from((31_000 / (own.rect.bottom - before)).unsigned_abs());
    own.cells[0].story.paragraphs.extend(std::iter::repeat_n(line, lines));
    crate::table::refit(own, &Even, &[]);
    let here = table(&doc);
    assert!(here.bottom > 31_000 && here.bottom < i16::MAX, "{here:?}");
    let back = read(&to_docx(&doc, &Even), &[], &Even).unwrap();
    assert_eq!((back.left_out.tall_rows, table(&back.document)), (0, here));
}

/// One that stands out from its column at the left has a ruler that is centered here, but Word is not to center it,
/// however often it is saved. One that Word centers stays so.
#[test]
fn a_table_beside_its_column() {
    let left = |doc: &Document| {
        let table = doc.body.paragraphs[0].table_before.as_ref().unwrap();
        table.left(doc.paper.column_width().as_points())
    };
    let sect = |space: &str| {
        format!(
            "<w:sectPr><w:pgSz w:w=\"12240\" w:h=\"15840\"/><w:pgMar w:top=\"1440\" w:right=\"540\" w:bottom=\"1440\" \
             w:left=\"540\" w:header=\"708\" w:footer=\"708\" w:gutter=\"0\"/>{space}</w:sectPr>"
        )
    };
    let columns = sect("<w:cols w:num=\"2\" w:space=\"360\"/>");
    let wide = |props: &str| table(props, 0..2).replace("3000", "5000");
    let mut doc = opened(&(wide("<w:jc w:val=\"center\"/>") + &p("end") + &columns), &[]).document;
    let centered = left(&doc);
    assert!(saved(&doc).part("word/document.xml").contains("<w:jc w:val=\"center\"/>"));
    let ruler = &mut doc.body.paragraphs[0].table_before.as_mut().unwrap().ruler;
    ruler.right_margin += Twips::points(30);
    let there = left(&doc);
    assert!(there < 0.0 && centered - there == 15.0, "{there} and {centered}");
    for _ in 0..3 {
        assert!(!saved(&doc).part("word/document.xml").contains("<w:jc "));
        doc = read(&to_docx(&doc, &Even), &[], &Even).unwrap().document;
        assert!((left(&doc) - there).abs() < 1.0, "{} and {there}", left(&doc));
    }
}

/// Also what the copy, which is a file of WriteNow, has otherwise: where a header begins, the numbers of the styles
/// and what is kept on one page. And how far headers and footers are from the paper's edge.
#[test]
fn a_copy_of_an_edited_document() {
    use crate::of_word::copy;
    let style = |id: &str| {
        format!(
            "<w:style w:type=\"paragraph\" w:styleId=\"{id}\"><w:name w:val=\"{id}\"/><w:pPr><w:keepNext/></w:pPr></w:style>"
        )
    };
    let styles = ["One", "Two", "Three"].map(style).concat();
    let styled = |id: &str| {
        format!(
            "<w:p><w:pPr><w:pStyle w:val=\"{id}\"/><w:keepNext w:val=\"0\"/></w:pPr><w:r><w:t>{id}</w:t></w:r></w:p>"
        )
    };
    let section = "<w:sectPr><w:headerReference w:type=\"default\" r:id=\"h\"/><w:pgMar w:top=\"1418\" w:right=\"1134\" w:bottom=\"1134\"\
        w:left=\"1077\" w:header=\"567\" w:footer=\"397\"/></w:sectPr>";
    let relations =
        "<Relationships><Relationship Id=\"h\" Type=\"x/header\" Target=\"header1.xml\"/></Relationships>";
    let header = format!("<w:hdr {SPACES}>{}</w:hdr>", p("above"));
    let body = [
        &item(7, 0, "one"),
        &item(7, 0, "two"),
        &styled("Three"),
        &styled("One"),
        &table("", 0..1),
        &p("end"),
        section,
    ]
    .concat();
    let parts = [
        ("word/_rels/document.xml.rels", relations),
        ("word/header1.xml", &header),
        ("numbering", NUMBERS),
        ("styles", &styles),
    ];
    let mut doc = opened(&body, &parts).document;
    let is_first =
        |style: &Option<crate::style::Style>| style.as_ref().is_some_and(|style| style.name == "One");
    let first = doc.styles.0.iter().position(is_first).unwrap();
    doc.styles.0[first] = None;
    let is_in_it = |p: &&mut Paragraph| usize::from(p.format.style) == first + 1;
    doc.body.paragraphs.iter_mut().filter(is_in_it).for_each(|p| p.format.style = 0);
    let doc = edited(doc, |s| {
        choose(s, (4, 1), (4, 1));
        s.insert_header_footer(true);
    });
    let session = Session::open(doc.clone(), Even);
    let place = crate::place::WindowPlace::start(&doc.paper);
    let bytes = session.to_write(&place).copy(&copy::Told::default());
    let mut back = crate::wn::read(&bytes).unwrap();
    assert!(copy::take(&bytes, &mut back).is_some());
    let [before, after] = [&doc, &back].map(saved);
    for (name, text) in &before.0 {
        assert_eq!(text, after.part(name), "{name}");
    }
}

/// A copy for a crash knows the links in a document of WriteThen's own too, also one within which a header begins.
#[test]
fn links_in_a_copy_of_an_own_document() {
    use crate::of_word::copy;
    let doc = opened(&format!("<w:p>{}</w:p>", link("a", "a link")), &[LINKS]).document;
    let doc = edited(doc, |s| {
        choose(s, (0, 1), (0, 2));
        s.style(crate::session::StyleCommand::Bold);
    });
    let mut doc = edited(doc, |s| {
        s.caret(Position::new(0, 2));
        s.insert_header_footer(true);
    });
    doc.word = None;
    let own = Session::open(doc.clone(), Even);
    let bytes = own.to_write(&crate::place::WindowPlace::start(&doc.paper)).copy(&copy::Told::default());
    let mut back = crate::wn::read(&bytes).unwrap();
    assert!(copy::take(&bytes, &mut back).is_some());
    assert!(back.word.is_none());
    let [before, after] = [&doc, &back].map(|doc| saved(doc).part("word/document.xml").to_owned());
    assert!(before.contains("<w:hyperlink"), "{before}");
    assert_eq!(after, before);
}

/// A table on a page with other margins than the first one stays where it is, however often it is saved.
#[test]
fn a_table_on_another_page() {
    let page = |right: i32| {
        format!(
            "<w:pgSz w:w=\"12240\" w:h=\"15840\"/><w:pgMar w:top=\"1440\" w:right=\"{right}\" w:bottom=\"1440\" w:left=\"{right}\"/>"
        )
    };
    let first = format!("<w:p><w:pPr><w:sectPr>{}</w:sectPr></w:pPr></w:p>", page(1077));
    let body = first + &table("", 0..1) + &p("end") + &format!("<w:sectPr>{}</w:sectPr>", page(1134));
    let mut doc = opened(&body, &[]).document;
    let left = |doc: &Document| {
        let table = doc.body.paragraphs.iter().find_map(|p| p.table_before.as_ref()).unwrap();
        table.ruler.left_margin
    };
    let here = left(&doc);
    for _ in 0..3 {
        doc = read(&to_docx(&doc, &Even), &[], &Even).unwrap().document;
        assert_eq!(left(&doc), here);
    }
}

/// An empty line with the smallest letters between two tables, where a section ends, is not the one that WriteThen puts there.
#[test]
fn a_small_line_between_two_sections() {
    let page =
        |of: &str| format!("<w:sectPr><w:headerReference w:type=\"default\" r:id=\"{of}\"/></w:sectPr>");
    let line = format!(
        "<w:p><w:pPr><w:jc w:val=\"center\"/><w:spacing w:line=\"20\" w:lineRule=\"atLeast\"/><w:rPr><w:sz w:val=\"2\"/></w:rPr>\
         {}</w:pPr></w:p>",
        page("one")
    );
    // The second one is not on the second page, or its header would be that of all pages but the first.
    let new_page = "<w:p><w:r><w:br w:type=\"page\"/></w:r></w:p>";
    let body = p("start") + new_page + &table("", 0..1) + &line + &table("", 0..1) + &p("end") + &page("two");
    let relation = |id: &str| format!("<Relationship Id=\"{id}\" Type=\"x/header\" Target=\"{id}.xml\"/>");
    let relations = format!("<Relationships>{}{}</Relationships>", relation("one"), relation("two"));
    let head = |text: &str| format!("<w:hdr {SPACES}>{}</w:hdr>", p(text));
    let (one, two) = (head("one"), head("two"));
    let parts =
        [("word/_rels/document.xml.rels", &*relations), ("word/one.xml", &one), ("word/two.xml", &two)];
    let mut doc = opened(&body, &parts).document;
    let formats = |doc: &Document| doc.body.paragraphs.iter().map(|p| p.format.clone()).collect::<Vec<_>>();
    let before = formats(&doc);
    for _ in 0..3 {
        assert_eq!(saved(&doc).part("word/document.xml").matches("<w:sectPr>").count(), 2);
        doc = read(&to_docx(&doc, &Even), &[], &Even).unwrap().document;
        assert_eq!(formats(&doc), before);
    }
}

/// An empty line is as high as its end, whatever somebody chose there to type in.
#[test]
fn the_height_of_an_empty_line() {
    let spaced = "<w:p><w:pPr><w:spacing w:line=\"360\" w:lineRule=\"auto\"/><w:rPr><w:sz w:val=\"48\"/></w:rPr></w:pPr>\
                  <w:r><w:t>text</w:t></w:r></w:p>";
    let doc = opened(&(p("above") + spaced + &p("end")), &[]).document;
    // Its mark is higher than what stood there, and is all that Word goes by now.
    let doc = edited(doc, |s| {
        choose(s, (1, 0), (1, 4));
        s.cut();
    });
    let back = read(&to_docx(&doc, &Even), &[], &Even).unwrap().document;
    assert_eq!(back.body.paragraphs[1].text(), "");
    assert_eq!(back.body.paragraphs[1].format.line_spacing, doc.body.paragraphs[1].format.line_spacing);
}

/// A row that somebody has made higher stays so, also beside a cell with more text that goes on in the next one.
#[test]
fn a_higher_row_beside_a_joined_cell() {
    let joined = |word: &str| format!("<w:vMerge{word}/>");
    let more = "line</w:t><w:br/><w:t>".repeat(4);
    let body =
        table("", 0..2).replacen(CENTRED, &joined(" w:val=\"restart\""), 1).replacen(CENTRED, &joined(""), 1);
    let mut doc = opened(&(body.replace("a0", &more) + &p("end")), &[]).document;
    let table = doc.body.paragraphs[0].table_before.as_mut().unwrap();
    assert_eq!(table.cells.len(), 3);
    table.cells[1].rect.bottom += 20;
    table.cells[2].rect.top += 20;
    let table = table.clone();
    let back = read(&to_docx(&doc, &Even), &[], &Even).unwrap().document;
    let rects = |table: &Table| table.cells.iter().map(|cell| cell.rect).collect::<Vec<_>>();
    assert_eq!(rects(back.body.paragraphs[0].table_before.as_ref().unwrap()), rects(&table));
}

/// A table in a note leaves the row alone that has the note.
#[test]
fn a_table_in_the_note_of_a_cell() {
    let sign = "</w:t></w:r><w:r><w:footnoteReference w:id=\"2\"/></w:r><w:r><w:t>";
    let body = table("", 0..2).replace("a0", &format!("a0{sign}")).replace("3000", "1500");
    let notes = format!("<w:footnote w:id=\"2\">{}{}</w:footnote>", table("", 0..1), p("a note"));
    let mut doc = opened(&(body + &p("end")), &[("footnotes", &notes)]).document;
    let look = |doc: &Document| {
        let table = doc.body.paragraphs[0].table_before.clone().unwrap();
        table.cells.iter().map(|cell| (cell.rect.right, cell.of_word.is_some())).collect::<Vec<_>>()
    };
    assert_eq!(look(&doc), [(76, true), (151, true), (76, true), (151, true)]);
    // Also one of WriteThen's own.
    let cells = doc.footnotes[0].paragraphs[0].table_before.iter_mut().flat_map(|table| &mut table.cells);
    cells.for_each(|cell| cell.of_word = None);
    let back = read(&to_docx(&doc, &Even), &[], &Even).unwrap().document;
    assert_eq!(look(&back), look(&doc));
}

/// A row that somebody has filled with more than a page is still one when the file is opened again.
#[test]
fn a_row_longer_than_a_page() {
    let doc = opened(&(table("", 0..3) + &p("end")), &[]).document;
    let doc = edited(doc, |s| {
        let start = crate::place::WindowPlace::start(&s.document().paper);
        let part = crate::print::Part::Cell(crate::print::Home::Body, 0, 2);
        s.go_to(&crate::place::WindowPlace { part, ..start });
        (0..80).for_each(|_| s.type_text("line\n"));
    });
    let back = read(&to_docx(&doc, &Even), &[], &Even).unwrap();
    assert_eq!(back.left_out, LeftOut::default());
    let cells = |doc: &Document| {
        let tables = doc.body.paragraphs.iter().filter_map(|p| p.table_before.as_ref());
        tables.flat_map(|table| &table.cells).map(|cell| lines(&cell.story)).collect::<Vec<_>>()
    };
    assert_eq!(cells(&back.document), cells(&doc));
    // In a file of another program it is text, and that is said.
    let long = table("", 0..3).replace("a1", &"line</w:t><w:br/><w:t>".repeat(80));
    assert_eq!(opened(&(long + &p("end")), &[]).left_out.tall_rows, 1);
}

/// A tab behind the last tab stop goes to none, also in a cell: then a document has none of Word's own in Word either.
#[test]
fn no_tab_stops_of_words_own_in_a_cell() {
    let settings = [("settings", "<w:defaultTabStop w:val=\"709\"/>")];
    let every =
        |doc: &Document| saved(doc).part("word/settings.xml").contains("<w:defaultTabStop w:val=\"709\"/>");
    let of_word =
        opened(&(table("", 0..1).replace("a0", "a</w:t><w:tab/><w:t>") + &p("end")), &settings).document;
    assert!(every(&of_word));
    let mut own = of_word.clone();
    let cells = |doc: &mut Document, change: &dyn Fn(&mut Cell)| {
        let table = doc.body.paragraphs[0].table_before.as_mut().unwrap();
        table.cells.iter_mut().for_each(change);
    };
    cells(&mut own, &|cell| {
        cell.of_word = None;
        let last = Tab { position: Twips::points(144), kind: crate::format::TabKind::Left };
        cell.story.paragraphs[0].format.tabs.push(last);
    });
    for mut doc in [of_word, own] {
        assert!(every(&doc));
        cells(&mut doc, &|cell| cell.story.paragraphs[0].format.tabs.clear());
        assert!(!every(&doc));
    }
}

/// The room that binds the pages is not added to the margins once more each time that the document is saved.
#[test]
fn margins_that_bind_the_pages() {
    for (columns, binding) in [(1, [0, 720]), (1, [360, 720]), (2, [360, 720])] {
        let mut doc = Document::default();
        doc.paper.columns = columns;
        doc.paper.binding = binding.map(Twips);
        doc.body.paragraphs[0].insert(0, "text", &CharFormat::default());
        let mut files = Vec::new();
        for _ in 0..3 {
            let file = to_docx(&doc, &Even);
            let parts = Parts::of(&file);
            let document = parts.part("word/document.xml");
            files.push(after(document, "<w:pgMar").split('>').next().unwrap().to_owned());
            doc = read(&file, &[], &Even).unwrap().document;
            assert_eq!(doc.paper.binding, binding.map(Twips));
        }
        assert_eq!(files, vec![files[0].clone(); 3]);
    }
}

/// A table of Word with the room of WriteThen's own in its cells keeps its rows of headings, also when somebody has
/// divided a cell of it.
#[test]
fn a_row_of_headings_with_the_room_of_an_own_table() {
    let room = "<w:tblCellMar><w:left w:w=\"60\" w:type=\"dxa\"/><w:bottom w:w=\"40\" w:type=\"dxa\"/>\
                <w:right w:w=\"40\" w:type=\"dxa\"/></w:tblCellMar>";
    let mut doc = opened(&(table(room, 0..2) + &p("end")), &[]).document;
    let made = doc.body.paragraphs[0].table_before.as_mut().unwrap();
    made.ruler.left_margin += Twips(200);
    for cell in &mut made.cells {
        [&mut cell.rect.left, &mut cell.rect.right]
            .into_iter()
            .filter(|x| **x > 100 && **x < 200)
            .for_each(|x| *x += 9);
    }
    let back = read(&to_docx(&doc, &Even), &[], &Even).unwrap().document;
    let parts = saved(&back);
    assert!(rows(&parts)[0].starts_with("<w:trPr><w:cantSplit/><w:tblHeader/>"), "{}", rows(&parts)[0]);
}

/// Names with a space or a sign where they are cut, and headers of half a page.
#[test]
fn names_and_heights_come_back() {
    let long = "A name that has thirty letters and more";
    let styles = format!(
        "<w:style w:type=\"paragraph\" w:styleId=\"a\"><w:name w:val=\"{long}\"/><w:qFormat/></w:style>\
         <w:style w:type=\"paragraph\" w:default=\"1\" w:styleId=\"Normal\"><w:name w:val=\"Normal\"/></w:style>"
    );
    let body = "<w:p><w:pPr><w:pStyle w:val=\"a\"/></w:pPr><w:r><w:rPr><w:lang w:val=\"es-ES_tradnl\"/></w:rPr>\
                <w:t>uno</w:t></w:r></w:p>";
    let mut doc = opened(body, &[("styles", &styles)]).document;
    doc.paper.header = doc.paper.height / 2;
    // The one that follows the style of ordinary text is another one.
    let next = doc.body.paragraphs[0].format.style;
    doc.styles.get_mut(crate::style::BODY).unwrap().next = next;
    let again = read(&to_docx(&doc, &Even), &[], &Even).unwrap().document;
    let of = |doc: &Document| {
        let p = &doc.body.paragraphs[0];
        let language = p.runs()[0].format.exact.language.clone();
        let next = doc.styles.get(crate::style::BODY).unwrap().next;
        (
            doc.styles.get(p.format.style).unwrap().name.clone(),
            language,
            doc.paper.header,
            next == p.format.style,
        )
    };
    assert_eq!(of(&again), of(&doc));
    assert_eq!(of(&doc).1.as_deref(), Some("es-ES_tradnl"));
}

/// A line break in a paragraph is one again, and the lines have no room between them that only paragraphs have.
#[test]
fn a_line_break_is_no_new_paragraph() {
    let ruler = "<w:pPr><w:spacing w:before=\"200\" w:after=\"160\"/><w:ind w:left=\"700\" w:hanging=\"300\"/></w:pPr>";
    let body = format!(
        "{}<w:p>{ruler}<w:r><w:t>one</w:t><w:br/><w:t>two</w:t></w:r><w:r><w:rPr><w:b/></w:rPr><w:cr/>\
         <w:t>three</w:t></w:r></w:p>{}",
        p("before"),
        p("after")
    );
    let doc = opened(&body, &[]).document;
    assert_eq!(lines(&doc.body), "before\none\ntwo\nthree\nafter");
    let rooms = doc.body.paragraphs.iter().map(|p| (p.format.room.above.0, p.format.room.below.0));
    assert_eq!(rooms.collect::<Vec<_>>(), [(0, 0), (200, 0), (0, 0), (0, 160), (0, 0)]);
    let parts = saved(&doc);
    let paragraphs = parts.paragraphs();
    assert_eq!(paragraphs.len(), 3, "{paragraphs:?}");
    assert_eq!(paragraphs[1].matches("<w:br/>").count(), 2);
    assert!(paragraphs[1].contains("w:before=\"200\" w:after=\"160\""), "{}", paragraphs[1]);
    assert!(paragraphs[1].contains("w:left=\"700\" w:hanging=\"300\""), "{}", paragraphs[1]);
    let back = read(&to_docx(&doc, &Even), &[], &Even).unwrap().document;
    assert_eq!(differs(&doc, &back, &Even), None);
    assert_eq!(saved(&back).paragraphs(), paragraphs);

    let breaks = |edit: &dyn Fn(&mut Session<Even>)| {
        let doc = edited(doc.clone(), edit);
        let parts = saved(&doc);
        let paragraphs = parts.paragraphs();
        // It shows what the document shows.
        assert_eq!(parts.shown().join("\n"), lines(&doc.body));
        paragraphs.iter().map(|p| p.matches("<w:br/>").count()).collect::<Vec<_>>()
    };
    assert_eq!(breaks(&|s| s.caret(Position::new(2, 1))), [0, 2, 0]);
    // Typed over, and with another paragraph typed between them.
    let typed = |s: &mut Session<Even>| {
        s.caret(Position::new(2, 1));
        s.type_text("w\nx");
    };
    assert_eq!(breaks(&typed), [0, 1, 1, 0]);
    // A line that looks as no line of one paragraph can is one of its own.
    let centred = |s: &mut Session<Even>| {
        s.caret(Position::new(2, 1));
        let centred = crate::ruler::Change::Align(crate::format::Alignment::Center);
        s.change_ruler(centred, crate::ruler::DragKey::None);
    };
    assert_eq!(breaks(&centred), [0, 0, 0, 0, 0]);
    let deleted = |s: &mut Session<Even>| {
        choose(s, (1, 1), (2, 1));
        s.type_text("w");
    };
    assert_eq!(breaks(&deleted), [0, 1, 0]);

    // The same in a cell, also at its end, and within a link.
    let cell = table("", 0..1).replace("<w:p>", &format!("<w:p>{ruler}"));
    let cell = cell.replacen("</w:r>", "<w:br/><w:t>b</w:t><w:br/></w:r>", 1);
    let doc = opened(&(cell + &p("")), &[]).document;
    let story = &doc.body.paragraphs[0].table_before.as_ref().unwrap().cells[0].story;
    assert_eq!(story.paragraphs.len(), 3, "{story:?}");
    assert_eq!(saved(&doc).part("word/document.xml").matches("<w:br/>").count(), 2);
    let links = "<Relationships><Relationship Id=\"a\" Type=\"x/hyperlink\" Target=\"https://example.org\" \
                 TargetMode=\"External\"/></Relationships>";
    let body =
        "<w:p><w:hyperlink r:id=\"a\"><w:r><w:t>one</w:t><w:br/><w:t>two</w:t></w:r></w:hyperlink></w:p>";
    let parts = saved(&opened(body, &[("word/_rels/document.xml.rels", links)]).document);
    assert_eq!(parts.part("word/document.xml").matches("<w:hyperlink").count(), 1);
}

/// What the file says of paragraphs and styles that shows nowhere here goes back into it.
#[test]
fn how_a_paragraph_stands_in_the_outline() {
    let styles = "<w:style w:type=\"paragraph\" w:default=\"1\" w:styleId=\"Normal\"><w:name w:val=\"Normal\"/></w:style>\
        <w:style w:type=\"paragraph\" w:styleId=\"Letter\"><w:name w:val=\"Letter\"/><w:basedOn w:val=\"Normal\"/>\
        <w:pPr><w:widowControl w:val=\"0\"/><w:suppressAutoHyphens/><w:outlineLvl w:val=\"1\"/></w:pPr></w:style>\
        <w:style w:type=\"paragraph\" w:styleId=\"Heading1\"><w:name w:val=\"heading 1\"/>\
        <w:pPr><w:outlineLvl w:val=\"0\"/></w:pPr></w:style>";
    let says = "<w:suppressLineNumbers/><w:adjustRightInd w:val=\"0\"/><w:mirrorIndents/><w:jc w:val=\"center\"/>\
                <w:textAlignment w:val=\"baseline\"/><w:outlineLvl w:val=\"2\"/>";
    let of = |props: &str, text: &str| p(text).replace("<w:p>", &format!("<w:p><w:pPr>{props}</w:pPr>"));
    let body = of("<w:pStyle w:val=\"Letter\"/>", "one") + &of(says, "two") + &p("three");
    let body = body + &of("<w:pStyle w:val=\"Heading1\"/>", "four");
    let opened = opened(&body, &[("styles", styles)]);
    assert_eq!(opened.lost.said(Language::ENGLISH), None);
    let parts = saved(&opened.document);
    let paragraphs = parts.paragraphs();
    assert!(!paragraphs[0].contains("widowControl") && !paragraphs[0].contains("outlineLvl"));
    assert!(paragraphs[1].contains(says), "{}", paragraphs[1]);
    assert!(!paragraphs[2].contains("outlineLvl"), "{}", paragraphs[2]);
    let styles = parts.part("word/styles.xml");
    let of_style = |name: &str| {
        let style = after(styles, &format!("w:styleId=\"{name}\""));
        style.split("</w:style>").next().unwrap().to_owned()
    };
    let letter = of_style("Letter");
    assert!(letter.contains("<w:pPr><w:widowControl w:val=\"0\"/><w:suppressAutoHyphens/>"), "{letter}");
    assert!(letter.contains("<w:outlineLvl w:val=\"1\"/>"), "{letter}");
    assert_eq!(of_style("Heading1").matches("<w:outlineLvl w:val=\"0\"/>").count(), 1);
    assert!(!of_style("Normal").contains("widowControl"));
    // A paragraph that is split has it in both halves.
    let doc = edited(opened.document, |s| {
        s.caret(Position::new(1, 1));
        s.type_text("\n");
    });
    assert_eq!(saved(&doc).part("word/document.xml").matches("<w:outlineLvl w:val=\"2\"/>").count(), 2);
}

/// The styles that every document has are there again too, though the text has none of them and Word does not list them,
/// and the others keep their numbers behind them.
#[test]
fn styles_that_no_text_has() {
    let styles = [
        "<w:style w:type=\"paragraph\" w:default=\"1\" w:styleId=\"Normal\"><w:name w:val=\"Normal\"/><w:qFormat/></w:style>",
        "<w:style w:type=\"paragraph\" w:styleId=\"Heading1\"><w:name w:val=\"heading 1\"/><w:qFormat/><w:rPr><w:b/>\
            <w:sz w:val=\"28\"/></w:rPr></w:style>",
        "<w:style w:type=\"paragraph\" w:styleId=\"Header\"><w:name w:val=\"header\"/><w:uiPriority w:val=\"99\"/><w:pPr>\
            <w:jc w:val=\"right\"/></w:pPr></w:style>",
    ];
    let of = |id: &str| p("a").replace("<w:p>", &format!("<w:p><w:pPr><w:pStyle w:val=\"{id}\"/></w:pPr>"));
    let mut doc = opened(&(of("Heading1") + &of("Header")), &[("styles", &styles.concat())]).document;
    doc.body.paragraphs.pop();
    let looks = |doc: &Document| {
        let heading = doc.styles.get(doc.body.paragraphs[0].format.style).unwrap().clone();
        let header = doc.styles.get(style::HEADER).unwrap().clone();
        assert_eq!((&heading.name[..], heading.chars.size, heading.chars.bold), ("Heading 1", 14, true));
        assert!(doc.body.paragraphs[0].runs()[0].format.bold);
        (heading, header, doc.styles.get(style::TABLE).unwrap().clone())
    };
    let before = looks(&doc);
    for _ in 0..2 {
        doc = read(&to_docx(&doc, &Even), &[], &Even).unwrap().document;
        assert_eq!(looks(&doc), before);
    }
}

/// A style that Word does not list stays with a document that has it, once the last text in it is gone, and so do the
/// numbers of the others.
#[test]
fn a_style_whose_last_text_is_gone() {
    let styles = [
        "<w:style w:type=\"paragraph\" w:default=\"1\" w:styleId=\"Normal\"><w:name w:val=\"Normal\"/><w:qFormat/></w:style>",
        "<w:style w:type=\"character\" w:styleId=\"PageNumber\"><w:name w:val=\"page number\"/><w:rPr><w:b/></w:rPr></w:style>",
        "<w:style w:type=\"paragraph\" w:styleId=\"Lines\"><w:name w:val=\"envelope return\"/><w:pPr><w:jc w:val=\"right\"/>\
            </w:pPr></w:style>",
        "<w:style w:type=\"paragraph\" w:styleId=\"Heading1\"><w:name w:val=\"heading 1\"/><w:qFormat/></w:style>",
    ];
    let body = p("a").replace("<w:r>", "<w:r><w:rPr><w:rStyle w:val=\"PageNumber\"/></w:rPr>")
        + &p("b").replace("<w:p>", "<w:p><w:pPr><w:pStyle w:val=\"Lines\"/></w:pPr>")
        + &p("c");
    let doc = opened(&body, &[("styles", &styles.concat())]).document;
    let doc = edited(doc, |s| {
        choose(s, (0, 0), (2, 0));
        let _ = s.key("Delete");
    });
    assert_eq!(lines(&doc.body), "c");
    let back = read(&to_docx(&doc, &Even), &[], &Even).unwrap().document;
    let names = |doc: &Document| doc.styles.0.iter().flatten().map(|s| s.name.clone()).collect::<Vec<_>>();
    assert_eq!(names(&back)[7..], ["Page number", "Envelope return", "Heading 1"]);
    assert_eq!(names(&back), names(&doc));
    assert_eq!(saved(&back).part("word/styles.xml"), saved(&doc).part("word/styles.xml"));
}

/// Styles have the names that they had in the file, also those that are longer than names are here, and Word lists them
/// as it did. One by the name of a heading that is none does not become one.
#[test]
fn styles_are_called_what_they_were() {
    let style = |kind: &str, id: &str, says: &str| {
        format!("<w:style w:type=\"paragraph\"{kind} w:styleId=\"{id}\">{says}</w:style>")
    };
    let own = " w:customStyle=\"1\"";
    let long = "House style - What stands below the signature";
    let styles = [
        style(own, "Chapter", "<w:name w:val=\"Chapter\"/><w:qFormat/><w:pPr><w:keepNext/></w:pPr>"),
        style(
            own,
            "L1",
            &format!("<w:name w:val=\"{long}\"/><w:uiPriority w:val=\"7\"/><w:rPr><w:b/></w:rPr>"),
        ),
        style(own, "L2", &format!("<w:name w:val=\"{long} 2\"/><w:rPr><w:i/></w:rPr>")),
        style("", "Kop1", "<w:name w:val=\"heading 1\"/><w:pPr><w:outlineLvl w:val=\"0\"/></w:pPr>"),
        style("", "Inhopg1", "<w:name w:val=\"toc 1\"/><w:autoRedefine/><w:semiHidden/><w:unhideWhenUsed/>"),
        style(own, "note", "<w:name w:val=\"Note\"/>"),
        style(own, "Note", "<w:name w:val=\"note\"/>"),
    ];
    let ids = ["Chapter", "L1", "L2", "Kop1", "Inhopg1", "note", "Note"];
    let of = |id: &&str| p("a").replace("<w:p>", &format!("<w:p><w:pPr><w:pStyle w:val=\"{id}\"/></w:pPr>"));
    let body: String = ids.iter().map(of).collect();
    let mut doc = opened(&body, &[("styles", &styles.concat())]).document;
    let named =
        |doc: &Document, i: usize| doc.styles.get(doc.body.paragraphs[i].format.style).unwrap().name.clone();
    assert_eq!([named(&doc, 3), named(&doc, 4)], ["Heading 1", "Toc 1"]);
    assert_eq!(named(&doc, 1).chars().count(), 31);
    for _ in 0..2 {
        let parts = saved(&doc);
        let styles = parts.part("word/styles.xml");
        for (kind, id, name, listed) in [
            (own, "Chapter", "Chapter", "<w:qFormat/>"),
            (own, "L1", long, "<w:uiPriority w:val=\"7\"/>"),
            (own, "L2", &format!("{long} 2"), ""),
            ("", "Kop1", "heading 1", ""),
            ("", "Inhopg1", "toc 1", "<w:autoRedefine/><w:semiHidden/><w:unhideWhenUsed/>"),
            (own, "note", "Note", ""),
        ] {
            let start =
                format!("<w:style w:type=\"paragraph\"{kind} w:styleId=\"{id}\"><w:name w:val=\"{name}\"/>");
            let base = format!("<w:basedOn w:val=\"Normal\"/>{listed}<");
            let rest = after(styles, &start);
            assert!(rest.starts_with(&base), "{start}{base}\n{styles}");
        }
        assert!(styles.contains("<w:name w:val=\"note\"/>") && !styles.contains("aliases"), "{styles}");
        doc = read(&to_docx(&doc, &Even), &[], &Even).unwrap().document;
    }
    // One with another name here has that in the file too.
    let n = doc.body.paragraphs[1].format.style;
    doc.styles.get_mut(n).unwrap().name = "Below".to_owned();
    assert!(saved(&doc).part("word/styles.xml").contains("<w:name w:val=\"Below\"/>"));
}

/// Word may give the part of a joined cell in the rows below its first the room of an empty line: that is as low there as
/// the cell's own lines, and not as those of all text.
#[test]
fn the_lower_parts_of_a_joined_cell() {
    let styles = "<w:docDefaults><w:pPrDefault><w:pPr><w:spacing w:after=\"160\"/></w:pPr></w:pPrDefault></w:docDefaults>";
    let low = "<w:spacing w:after=\"0\"/><w:rPr><w:sz w:val=\"12\"/><w:szCs w:val=\"12\"/></w:rPr>";
    let cell = |props: &str, text: &str| {
        let text = p(text).replace("<w:p>", &format!("<w:p><w:pPr>{low}</w:pPr>"));
        let text = text.replace("<w:r>", "<w:r><w:rPr><w:sz w:val=\"12\"/></w:rPr>");
        format!("<w:tc><w:tcPr><w:tcW w:w=\"2000\" w:type=\"dxa\"/>{props}</w:tcPr>{text}</w:tc>")
    };
    let row = |props: &str, text: &str| format!("<w:tr>{}{}</w:tr>", cell(props, text), cell("", "b"));
    let grid = "<w:tblGrid><w:gridCol w:w=\"2000\"/><w:gridCol w:w=\"2000\"/></w:tblGrid>";
    let rows = row("<w:vMerge w:val=\"restart\"/>", "a") + &row("<w:vMerge/>", "");
    let doc = opened(&format!("<w:tbl>{grid}{rows}</w:tbl>{}", p("")), &[("styles", styles)]).document;
    let parts = saved(&doc);
    let rest = after(after(parts.part("word/document.xml"), "<w:vMerge/>"), "</w:tcPr>");
    assert!(rest.starts_with(&format!("<w:p><w:pPr>{low}</w:pPr></w:p></w:tc>")), "{rest}");
    // A bullet alone in it does not show in Word either.
    let list = "<w:numPr><w:ilvl w:val=\"0\"/><w:numId w:val=\"7\"/></w:numPr>";
    let rows = rows.replacen(low, &format!("{list}{low}"), 3);
    let parts = [("styles", styles), ("numbering", NUMBERS)];
    let doc = opened(&format!("<w:tbl>{grid}{rows}</w:tbl>{}", p("")), &parts).document;
    let cells = &doc.body.paragraphs[0].table_before.as_ref().unwrap().cells;
    let joined: Vec<_> = cells[0].story.paragraphs.iter().map(|p| p.text().len()).collect();
    assert!(joined.len() == 1 && joined[0] > 1, "{joined:?}");
}

/// Letters that stand closer to each other, or are one sign, make lines of another length in Word.
#[test]
fn letters_that_fit_together() {
    let new = "xmlns:w14=\"http://schemas.microsoft.com/office/word/2010/wordml\"";
    let styles = format!(
        "<w:docDefaults><w:rPrDefault><w:rPr><w:kern w:val=\"2\"/><w:sz w:val=\"24\"/><w:lang w:val=\"en-GB\"/>\
         <w14:ligatures {new} w14:val=\"standardContextual\"/></w:rPr></w:rPrDefault></w:docDefaults>\
         <w:style w:type=\"paragraph\" w:default=\"1\" w:styleId=\"Normal\"><w:name w:val=\"Normal\"/></w:style>\
         <w:style w:type=\"paragraph\" w:styleId=\"Big\"><w:name w:val=\"Big\"/><w:basedOn w:val=\"Normal\"/>\
         <w:rPr><w:kern w:val=\"28\"/></w:rPr></w:style>\
         <w:style w:type=\"character\" w:styleId=\"Loose\"><w:name w:val=\"Loose\"/>\
         <w:rPr><w:i/><w:kern w:val=\"0\"/></w:rPr></w:style>"
    );
    let run = |props: &str, text: &str| format!("<w:r><w:rPr>{props}</w:rPr><w:t>{text}</w:t></w:r>");
    let none =
        format!("<w:kern w:val=\"0\"/><w:lang w:val=\"de-DE\"/><w14:ligatures {new} w14:val=\"none\"/>");
    let body = format!(
        "<w:p>{}{}{}</w:p><w:p><w:pPr><w:pStyle w:val=\"Big\"/></w:pPr>{}</w:p>",
        run("", "one"),
        run(&none, "two"),
        run("<w:rStyle w:val=\"Loose\"/>", "three"),
        run("", "four")
    );
    let opened = opened(&body, &[("styles", &styles)]);
    assert_eq!(opened.lost.said(Language::ENGLISH), None);
    let parts = saved(&opened.document);
    let paragraphs = parts.paragraphs();
    let own = "<w:kern w:val=\"0\"/><w:lang w:val=\"de-DE\"/><w14:ligatures w14:val=\"none\"/></w:rPr>";
    assert!(paragraphs[0].contains(own), "{}", paragraphs[0]);
    assert!(!paragraphs[1].contains("<w:kern"), "{}", paragraphs[1]);
    let ignorable = after(parts.part("word/document.xml"), " mc:Ignorable=\"").split('"').next();
    assert!(ignorable.is_some_and(|names| names.split(' ').any(|name| name == "w14")), "{ignorable:?}");
    let styles = parts.part("word/styles.xml");
    let all =
        "<w:lang w:val=\"en-GB\"/><w14:ligatures w14:val=\"standardContextual\"/></w:rPr></w:rPrDefault>";
    assert!(styles.contains(all), "{styles}");
    assert_eq!(styles.matches("<w14:ligatures").count(), 1, "{styles}");
    let kerned = |n: usize| styles.matches(&format!("<w:kern w:val=\"{n}\"/>")).count();
    assert_eq!([2, 28].map(kerned), [1, 1], "{styles}");
    // Text in a style that says there is none of it says so itself.
    assert!(paragraphs[0].contains("<w:rStyle w:val=\"Loose\"/><w:kern w:val=\"0\"/>"), "{}", paragraphs[0]);
    let back = read(&to_docx(&opened.document, &Even), &[], &Even).unwrap().document;
    assert_eq!(saved(&back).part("word/styles.xml"), styles);
    // A document of WriteThen's own says nothing of it.
    let own = saved(&Document::from_text("a", false));
    assert!(!own.part("word/styles.xml").contains("<w:kern") && !own.part("word/styles.xml").contains("w14"));
}

/// An item of a list begins with a page number or a date: its own number stays in front of that, and goes back.
#[test]
fn an_item_that_begins_with_a_field() {
    let field = |says: &str| {
        let result = "<w:r><w:t>12</w:t></w:r><w:r><w:t>3</w:t></w:r></w:fldSimple>";
        let field = format!("</w:pPr><w:fldSimple w:instr=\"{says}\">{result}");
        item(7, 0, ", as was said").replace("</w:pPr>", &field)
    };
    let body = [item(7, 0, "one"), field("PAGE"), field("DATE \\@ &quot;d MMMM&quot;")].concat();
    let doc = opened(&body, &[("numbering", NUMBERS)]).document;
    let texts = |doc: &Document| doc.body.paragraphs.iter().map(|p| p.text().to_owned()).collect::<Vec<_>>();
    let read_as = ["1.\tone", "2.\t\u{e010}, as was said", "3.\t\u{e011}, as was said"];
    assert_eq!(texts(&doc), read_as);
    let parts = saved(&doc);
    assert_eq!(items(&parts), "###");
    assert!(!parts.part("word/document.xml").contains("2."), "the number is the list's");
    assert_eq!(texts(&read(&to_docx(&doc, &Even), &[], &Even).unwrap().document), read_as);
}

/// A line of a table of contents from a wider document has its tab stop beyond the end of the lines. Here the tab takes
/// the rest of the line; in Word it goes to that stop, with its dots, and nothing is asked about it.
#[test]
fn dots_to_a_tab_stop_beyond_the_lines() {
    let mut doc = opened(&p("Chapter one</w:t><w:tab/><w:t>7"), &[]).document;
    let end = doc.paper.column_width() - doc.body.paragraphs[0].format.right_margin;
    let far = end + Twips(180);
    let p = &mut doc.body.paragraphs[0];
    p.format.tabs = vec![Tab { position: far, kind: TabKind::Right }];
    p.set_leaders(&[(11, '.')]);
    assert_eq!(crate::layout::stops(p, &Even, doc.paper.column_width()), [(11, None)]);
    let parts = saved(&doc);
    let text = parts.part("word/document.xml");
    assert_eq!(text.matches("<w:tab w:val=\"right\" w:leader=\"dot\" w:pos=").count(), 1, "{text}");
    let written = crate::docx::to_docx_with(&doc, &Even, &|_| None);
    assert!(!written.own);
    let back = read(&written.bytes, &[], &Even).unwrap().document;
    assert_eq!(back.body.paragraphs[0].leader_at(11), Some('.'));

    // With more room for headers the margins are no longer those of the file, and the stop stays where it is.
    doc.paper.header += Twips(400);
    let written = crate::docx::to_docx_with(&doc, &Even, &|_| None);
    assert!(!written.own);
    let back = read(&written.bytes, &[], &Even).unwrap().document;
    let p = &back.body.paragraphs[0];
    assert_eq!((p.format.tabs[0].position, p.leader_at(11)), (far, Some('.')));

    // One with another stop nearer to the left begins the next line here, and goes to that one.
    let near = Tab { position: Twips(1440 + 960), kind: TabKind::Left };
    let format = doc.body.paragraphs[0].format.clone();
    let mut p = Paragraph::new("1\tChapter one\t7", CharFormat::default(), format);
    p.format.tabs = vec![near, Tab { position: far, kind: TabKind::Right }];
    p.set_leaders(&[(13, '.')]);
    let width = doc.paper.column_width();
    assert_eq!(crate::layout::stops(&p, &Even, width), [(1, Some(near.position)), (13, Some(near.position))]);
    doc.body.paragraphs[0] = p;
    let written = crate::docx::to_docx_with(&doc, &Even, &|_| None);
    assert!(!written.own);
    let back = read(&written.bytes, &[], &Even).unwrap().document;
    let p = &back.body.paragraphs[0];
    assert_eq!([p.leader_at(1), p.leader_at(13)], [None, Some('.')]);
}

/// A paragraph below a table that begins the text gets a style by which Word begins a page, but it begins none here: so
/// it says that it does not.
#[test]
fn a_style_that_begins_a_page_below_the_first_table() {
    let styles = "<w:style w:type=\"paragraph\" w:styleId=\"Part\"><w:name w:val=\"Part\"/><w:qFormat/>\
        <w:pPr><w:pageBreakBefore/></w:pPr></w:style>";
    let text = p("a") + &p("b").replace("<w:p>", "<w:p><w:pPr><w:pStyle w:val=\"Part\"/></w:pPr>");
    let mut doc = opened(&(table("", 0..2) + &text), &[("styles", styles)]).document;
    let [first, second] = [0, 1].map(|i| doc.body.paragraphs[i].clone());
    assert!(first.table_before.is_some() && second.break_before == Break::Page);
    doc.body.paragraphs[0].format.style = second.format.style;
    let back = read(&to_docx(&doc, &Even), &[], &Even).unwrap().document;
    let breaks = |doc: &Document| doc.body.paragraphs.iter().map(|p| p.break_before).collect::<Vec<_>>();
    assert_eq!(breaks(&back), breaks(&doc));
}

/// A paragraph that begins a page does so with its first line, and not with each one after a line break.
#[test]
fn a_new_page_with_lines_on_it() {
    let body = p("a")
        + "<w:p><w:pPr><w:pageBreakBefore/></w:pPr><w:r><w:t>one</w:t><w:br/><w:t>two</w:t></w:r></w:p>"
        + &p("b");
    let mut doc = opened(&body, &[]).document;
    for _ in 0..2 {
        assert_eq!(lines(&doc.body), "a\none\ntwo\nb");
        let breaks: Vec<_> = doc.body.paragraphs.iter().map(|p| p.break_before).collect();
        assert_eq!(breaks, [Break::None, Break::Page, Break::None, Break::None]);
        let parts = saved(&doc);
        assert_eq!(parts.part("word/document.xml").matches("<w:pageBreakBefore/>").count(), 1);
        doc = read(&to_docx(&doc, &Even), &[], &Even).unwrap().document;
    }
}

/// Two tables with nothing between them are two, each with its own room in the cells and its own place on the page.
#[test]
fn two_tables_in_a_row() {
    let place = |x: usize| {
        format!("<w:tblpPr w:vertAnchor=\"text\" w:horzAnchor=\"margin\" w:tblpX=\"{x}\" w:tblpY=\"20\"/>")
    };
    let room = |wide: usize| {
        format!(
            "<w:tblCellMar><w:left w:w=\"{wide}\" w:type=\"dxa\"/><w:right w:w=\"{wide}\" w:type=\"dxa\"/></w:tblCellMar>"
        )
    };
    let of = |x: usize, wide: usize, n: usize| {
        table(&place(x), n..n + 1).replace("</w:tblPr>", &format!("{}</w:tblPr>", room(wide)))
    };
    let mut doc = opened(&(of(100, 70, 1) + &of(300, 200, 2) + &p("after")), &[]).document;
    for _ in 0..2 {
        assert_eq!(doc.body.paragraphs.iter().filter(|p| p.table_before.is_some()).count(), 2);
        let parts = saved(&doc);
        let tables: Vec<_> = parts.part("word/document.xml").split("<w:tbl>").skip(1).collect();
        for (text, (x, wide)) in tables.iter().zip([(100, 70), (300, 200)]) {
            assert!(text.contains(&place(x)), "{text}");
            assert!(text.contains(&format!("<w:left w:w=\"{wide}\" w:type=\"dxa\"/>")), "{text}");
        }
        assert_eq!(tables.len(), 2);
        doc = read(&to_docx(&doc, &Even), &[], &Even).unwrap().document;
    }
}

/// Where somebody has given the page another header, its margins are WriteThen's own. The tab stops are still Word's, and
/// one beyond the end of the lines is at their end.
#[test]
fn a_stop_beyond_the_lines_of_another_page() {
    let sect = "<w:sectPr><w:pgSz w:w=\"11900\" w:h=\"16840\"/><w:pgMar w:top=\"1440\" w:right=\"1800\" w:bottom=\"1440\" \
                w:left=\"1800\" w:header=\"708\" w:footer=\"708\" w:gutter=\"0\"/></w:sectPr>";
    let stop = "<w:tabs><w:tab w:val=\"right\" w:leader=\"dot\" w:pos=\"9001\"/></w:tabs>";
    let line = format!("<w:p><w:pPr>{stop}</w:pPr><w:r><w:t>a</w:t><w:tab/><w:t>7</w:t></w:r></w:p>");
    let mut doc = opened(&(line + sect), &[]).document;
    let end = |doc: &Document| doc.body.paragraphs[0].format.tabs[0].position;
    assert_eq!(end(&doc), Twips(1800 + 8300));
    doc.paper.header += Twips::points(40);
    for _ in 0..2 {
        let parts = saved(&doc);
        assert!(!parts.part("word/document.xml").contains(" o:word="));
        assert!(parts.paragraphs()[0].contains(stop), "{}", parts.paragraphs()[0]);
        doc = read(&to_docx(&doc, &Even), &[], &Even).unwrap().document;
        assert_eq!(end(&doc), Twips(1800 + 8300));
    }

    // With a line that begins farther to the left all of the page's text does so in the file, and the stop stays there.
    let mut wide = doc.body.paragraphs[0].clone();
    (wide.format.left_margin, wide.format.first_line) = (Twips(400), Twips(400));
    (wide.format.tabs, wide.unseen) = (Vec::new(), None);
    doc.body.paragraphs.push(wide);
    let parts = saved(&doc);
    assert!(parts.part("word/document.xml").contains(" w:left=\"400\""));
    assert!(parts.paragraphs()[0].contains("w:pos=\"10401\""), "{}", parts.paragraphs()[0]);
    doc = read(&to_docx(&doc, &Even), &[], &Even).unwrap().document;
    assert_eq!(end(&doc), Twips(1800 + 8300));
}

/// The number of an item is raised or lowered as its paragraph's mark is, which can be otherwise than the text.
#[test]
fn a_raised_number_before_text_that_is_not() {
    let of = |raised: &str, text: &str| {
        item(7, 1, text).replace("</w:pPr>", &format!("<w:rPr>{raised}</w:rPr></w:pPr>"))
    };
    let lowered = "<w:position w:val=\"-2\"/>";
    let by_name = "<w:vertAlign w:val=\"superscript\"/>";
    let body = of(lowered, "text") + &of(by_name, "text") + &of(lowered, "");
    let mut doc = opened(&body, &[("numbering", NUMBERS)]).document;
    let heights = |doc: &Document| -> Vec<Vec<i16>> {
        let of = |p: &Paragraph| p.runs().iter().map(|run| run.format.vertical.shift()).collect();
        doc.body.paragraphs.iter().map(of).collect()
    };
    let first = heights(&doc);
    let up = first[1][0];
    assert!(up > 0 && first == [vec![-1, 0], vec![up, 0], vec![-1]], "{first:?}");
    for _ in 0..2 {
        let parts = saved(&doc);
        for (text, raised) in parts.paragraphs().iter().zip([lowered, by_name, lowered]) {
            assert!(text.contains(raised), "{text}");
        }
        doc = read(&to_docx(&doc, &Even), &[], &Even).unwrap().document;
        assert_eq!(heights(&doc), first);
    }
}

/// What a file says of itself beside its text can be more than a line, also with nothing on the last one.
#[test]
fn words_about_a_file_in_lines() {
    let rels = "<Relationships><Relationship Id=\"a\" Type=\"/officeDocument\" Target=\"word/document.xml\"/>\
        <Relationship Id=\"c\" Type=\"/custom-properties\" Target=\"docProps/custom.xml\"/></Relationships>";
    let custom = |says: &str| {
        format!(
            "<Properties xmlns:vt=\"v\"><property fmtid=\"x\" pid=\"2\" name=\"To\"><vt:lpwstr>{says}</vt:lpwstr></property>\
             </Properties>"
        )
    };
    let own = custom("one\r\n\r\ntwo&#13;\r\n");
    let mut doc = opened(&p("a"), &[("_rels/.rels", rels), ("docProps/custom.xml", &own)]).document;
    for _ in 0..2 {
        let parts = saved(&doc);
        let text = parts.part("docprops/custom.xml");
        assert!(text.contains("<vt:lpwstr>one\n\ntwo&#13;\n</vt:lpwstr>"), "{text}");
        doc = read(&to_docx(&doc, &Even), &[], &Even).unwrap().document;
    }
}

/// A cell that is too narrow for text is wider here, by which its right side can pass one of another row. Then that one
/// moves a little in the file, and all others are where they were.
#[test]
fn sides_that_changed_places() {
    let columns = [0, 3007, 3100, 3130, 6003];
    let row = |sides: &[usize]| {
        let cell = |sides: &[usize]| {
            let (span, wide) = (sides[1] - sides[0], columns[sides[1]] - columns[sides[0]]);
            let props = format!("<w:tcW w:w=\"{wide}\" w:type=\"dxa\"/><w:gridSpan w:val=\"{span}\"/>");
            format!("<w:tc><w:tcPr>{props}</w:tcPr>{}</w:tc>", p("a"))
        };
        format!("<w:tr>{}</w:tr>", sides.windows(2).map(cell).collect::<String>())
    };
    let grid: String =
        columns.windows(2).map(|two| format!("<w:gridCol w:w=\"{}\"/>", two[1] - two[0])).collect();
    let rows = row(&[0, 1, 2, 4]) + &row(&[0, 3, 4]);
    let body = format!("<w:tbl><w:tblGrid>{grid}</w:tblGrid>{rows}</w:tbl>{}", p("b"));
    let doc = opened(&body, &[]).document;
    let parts = saved(&doc);
    let grid: Vec<i32> =
        parts.part("word/document.xml").split("<w:gridCol w:w=\"").skip(1).map(twips_of).collect();
    assert_eq!(grid, [3007, 123, 1, 2872]);
}

/// A paragraph that is all on one page is so with its line breaks too, each line of which is a paragraph here.
#[test]
fn a_paragraph_of_lines_on_one_page() {
    let body = "<w:p><w:pPr><w:keepLines/></w:pPr><w:r><w:t>one</w:t><w:br/><w:t>two</w:t><w:br/><w:t>three</w:t></w:r></w:p>";
    let mut doc = opened(&(body.to_owned() + &p("a")), &[]).document;
    for _ in 0..2 {
        let kept: Vec<_> = doc.body.paragraphs.iter().map(|p| (p.keep, p.keep_anew)).collect();
        assert_eq!(kept, [(true, false), (true, false), (true, false), (false, false)]);
        let parts = saved(&doc);
        assert!(
            parts.paragraphs()[0].starts_with("<w:pPr><w:keepLines/></w:pPr>"),
            "{}",
            parts.paragraphs()[0]
        );
        doc = read(&to_docx(&doc, &Even), &[], &Even).unwrap().document;
    }
    // Somebody lets go of the last line and keeps it again, by itself.
    doc.body.allow_to_cross(2..=2);
    doc.body.keep_on_page(2..=2);
    let kept = |doc: &Document| doc.body.paragraphs.iter().map(|p| (p.keep, p.keep_anew)).collect::<Vec<_>>();
    assert_eq!(kept(&doc), [(true, false), (true, false), (true, true), (false, false)]);
    let back = read(&to_docx(&doc, &Even), &[], &Even).unwrap().document;
    assert_eq!((back.body.text(), kept(&back)), (doc.body.text(), kept(&doc)));
}

/// Cells that were cut into halves again and again are as narrow as they were when a document is opened again.
#[test]
fn cells_of_a_few_points() {
    let doc = edited(Document::from_text("a", false), |s| {
        s.insert_table_with(1, 3, 1);
        for _ in 0..6 {
            s.table_tool(6).unwrap();
        }
    });
    let sides = |doc: &Document| -> Vec<[i16; 2]> {
        let table = doc.body.paragraphs.iter().find_map(|p| p.table_before.as_ref()).unwrap();
        table.cells.iter().map(|c| [c.rect.left, c.rect.right]).collect()
    };
    assert!(sides(&doc).iter().any(|cell| cell[1] - cell[0] < 7), "{:?}", sides(&doc));
    assert_eq!(sides(&read(&to_docx(&doc, &Even), &[], &Even).unwrap().document), sides(&doc));
}

/// Where somebody has moved the end of the lines, a tab stop of Word's that was put there is an ordinary one.
#[test]
fn a_stop_at_an_end_that_moved() {
    let stop =
        "<w:tabs><w:tab w:val=\"right\" w:leader=\"dot\" w:pos=\"9360\"/></w:tabs><w:ind w:right=\"720\"/>";
    let line = format!("<w:p><w:pPr>{stop}</w:pPr><w:r><w:t>a</w:t><w:tab/><w:t>7</w:t></w:r></w:p>");
    let sect = "<w:sectPr><w:pgSz w:w=\"12240\" w:h=\"15840\"/><w:pgMar w:top=\"1440\" w:right=\"1440\" w:bottom=\"1440\" \
                w:left=\"1440\" w:header=\"708\" w:footer=\"708\" w:gutter=\"0\"/></w:sectPr>";
    let mut doc = opened(&(line.clone() + &line + sect), &[]).document;
    doc.body.paragraphs[1].format.right_margin = Twips(1440);
    let ends =
        |doc: &Document| doc.body.paragraphs.iter().map(|p| p.format.tabs[0].position.0).collect::<Vec<_>>();
    for _ in 0..2 {
        assert_eq!(ends(&doc), [10080, 10080]);
        let parts = saved(&doc);
        let of = |k: usize| twips_of(after(parts.paragraphs()[k], " w:pos=\""));
        assert_eq!([of(0), of(1)], [9360, 8640]);
        doc = read(&to_docx(&doc, &Even), &[], &Even).unwrap().document;
    }
}

/// Between the items of a list there is often none of the room that they have. A table that somebody puts there is as
/// one of them, and there is still none when the file is opened again.
#[test]
fn no_room_above_a_table_between_items() {
    let styles = "<w:style w:type=\"paragraph\" w:default=\"1\" w:styleId=\"Normal\"><w:name w:val=\"Normal\"/></w:style>\
        <w:style w:type=\"paragraph\" w:styleId=\"Items\"><w:name w:val=\"Items\"/><w:pPr><w:spacing w:before=\"60\" \
        w:after=\"200\"/><w:contextualSpacing/></w:pPr></w:style>";
    let item = p("a").replace("<w:p>", "<w:p><w:pPr><w:pStyle w:val=\"Items\"/></w:pPr>");
    let doc = opened(&(item.repeat(3) + &p("b")), &[("styles", styles)]).document;
    let mut doc = edited(doc, |s| {
        s.caret(Position::new(1, 1));
        s.insert_table_with(1, 2, 2);
    });
    let gaps = |doc: &Document| (0..doc.body.paragraphs.len()).map(|i| doc.body.gaps(i)).collect::<Vec<_>>();
    let first = gaps(&doc);
    assert!(doc.body.paragraphs.iter().any(|p| p.table_before.is_some()));
    for _ in 0..2 {
        doc = read(&to_docx(&doc, &Even), &[], &Even).unwrap().document;
        assert_eq!(gaps(&doc), first);
    }
}

/// Letters that somebody puts in a font of signs are signs in the file. A copy for a crash finds what it has of Word
/// of such a paragraph all the same.
#[test]
fn a_copy_of_letters_that_are_signs() {
    use crate::of_word::copy;
    let doc = opened(&format!("<w:p>{}</w:p>", link("a", "a link")), &[LINKS]).document;
    let doc = edited(doc, |s| {
        s.caret(Position::new(0, 0));
        s.type_text("J ");
        choose(s, (0, 0), (0, 1));
        s.font("Wingdings");
    });
    let session = Session::open(doc.clone(), Even);
    let bytes = session.to_write(&crate::place::WindowPlace::start(&doc.paper)).copy(&copy::Told::default());
    let mut back = crate::wn::read(&bytes).unwrap();
    assert!(copy::take(&bytes, &mut back).is_some());
    let [before, after] = [&doc, &back].map(|doc| saved(doc).part("word/document.xml").to_owned());
    assert!(before.contains("<w:hyperlink"), "{before}");
    assert_eq!(after, before);
}

/// A copy for a crash is not measured, but a table that is on one page is on one there too. In parts, with an empty
/// cell in each for one that goes on, an empty cell below took what belongs to these.
#[test]
fn a_copy_of_a_table_as_high_as_a_page() {
    use crate::of_word::copy;
    struct Narrow;
    impl Metrics for Narrow {
        fn advance(&self, _: &CharFormat, _: char) -> f64 {
            2.0
        }
    }
    let row = |merge: &str| {
        let beside = format!("<w:tc><w:tcPr>{merge}</w:tcPr><w:p/></w:tc>");
        format!("<w:tr>{beside}<w:tc>{}</w:tc></w:tr>", p(&"many words ".repeat(100)))
    };
    let last = format!(
        "<w:tr><w:tc><w:p><w:pPr><w:keepNext/></w:pPr></w:p></w:tc><w:tc>{}</w:tc></w:tr>",
        p("last")
    );
    let rows = row("<w:vMerge w:val=\"restart\"/>") + &row("<w:vMerge/>").repeat(2) + &last;
    let grid = "<w:tblGrid><w:gridCol w:w=\"4000\"/><w:gridCol w:w=\"4000\"/></w:tblGrid>";
    let body = format!("<w:tbl>{grid}{rows}</w:tbl>{}", p("end"));
    let doc = read(&file(&body, &[]), &[], &Narrow).unwrap().document;
    let session = Session::open(doc.clone(), Narrow);
    let bytes = session.to_write(&crate::place::WindowPlace::start(&doc.paper)).copy(&copy::Told::default());
    let mut back = crate::wn::read(&bytes).unwrap();
    assert!(copy::take(&bytes, &mut back).is_some());
    let keeps = |doc: &Document| {
        let table = doc.body.paragraphs[0].table_before.as_ref().unwrap();
        table.cells.iter().map(|cell| cell.story.paragraphs[0].keeps_in_word).collect::<Vec<_>>()
    };
    assert_eq!(keeps(&doc), [None, None, None, None, Some([true, false]), None]);
    assert_eq!(keeps(&back), keeps(&doc));
}

/// A table that is wider than the text in Word is as wide as that here. Without its last column it fits, and is as wide
/// as it was here all the same when it is opened again.
#[test]
fn a_wide_table_without_its_last_column() {
    let widths = [3000, 1600, 5400];
    let grid = widths.map(|w| format!("<w:gridCol w:w=\"{w}\"/>")).concat();
    let cells =
        widths.map(|w| format!("<w:tc><w:tcPr><w:tcW w:w=\"{w}\"/></w:tcPr>{}</w:tc>", p("a"))).concat();
    let body = format!("<w:tbl><w:tblGrid>{grid}</w:tblGrid><w:tr>{cells}</w:tr></w:tbl>{}", p("end"));
    let mut doc = opened(&body, &[]).document;
    let places = |doc: &Document| {
        let table = doc.body.paragraphs[0].table_before.as_ref().unwrap();
        table.cells.iter().map(|cell| [cell.rect.left, cell.rect.right]).collect::<Vec<_>>()
    };
    let table = doc.body.paragraphs[0].table_before.as_mut().unwrap();
    table.cells.pop();
    table.rect.right = table.cells[1].rect.right;
    let before = places(&doc);
    assert_eq!(before, [[0, 141], [140, 216]]);
    for _ in 0..2 {
        doc = read(&to_docx(&doc, &Even), &[], &Even).unwrap().document;
        assert_eq!(places(&doc), before);
    }
}

/// The empty lines that keep a footer from the paper's edge are in the file as how far that is. One that somebody gave
/// room is there itself, and keeps it.
#[test]
fn room_above_the_line_below_a_footer() {
    let body = p("a")
        + "<w:sectPr><w:footerReference w:type=\"default\" r:id=\"f\"/><w:pgSz w:w=\"11906\" w:h=\"16838\"/>\
           <w:pgMar w:top=\"1440\" w:right=\"1440\" w:bottom=\"1440\" w:left=\"1440\" w:header=\"708\" w:footer=\"708\" \
           w:gutter=\"0\"/></w:sectPr>";
    let relations =
        "<Relationships><Relationship Id=\"f\" Type=\"x/footer\" Target=\"foot.xml\"/></Relationships>";
    let foot = format!("<w:ftr {SPACES}>{}</w:ftr>", p("foot"));
    let parts = [("word/_rels/document.xml.rels", relations), ("word/foot.xml", &foot)];
    let mut doc = opened(&body, &parts).document;
    let shown = |doc: &Document| {
        let footer = doc.footers.iter().find(|story| story.shows()).unwrap();
        let lines = footer.paragraphs.iter().map(|p| (p.text().to_owned(), p.format.room.above.0));
        lines.collect::<Vec<_>>()
    };
    let line = |text: &str, above: i32| (text.to_owned(), above);
    assert_eq!(shown(&doc), [line("foot", 0), line("", 0), line("", 0)]);
    let footer = doc.footers.iter_mut().find(|story| story.shows()).unwrap();
    footer.paragraphs[1].format.room.above = Twips(120);
    for _ in 0..2 {
        doc = read(&to_docx(&doc, &Even), &[], &Even).unwrap().document;
        assert_eq!(shown(&doc), [line("foot", 0), line("", 120), line("", 0)]);
    }
}

/// The style of a note's number is based on the one that somebody based it on, and gives text its font too.
#[test]
fn a_style_under_that_of_the_numbers_of_notes() {
    let strong = "<w:style w:type=\"character\" w:styleId=\"Strong\"><w:name w:val=\"Strong\"/><w:qFormat/>\
                  <w:rPr><w:rFonts w:ascii=\"Courier\" w:hAnsi=\"Courier\"/><w:b/></w:rPr></w:style>";
    let mut doc = opened(&p("a"), &[("styles", strong)]).document;
    let named = |doc: &Document, name: &str| {
        doc.styles.numbers().find(|&n| doc.styles.get(n).is_some_and(|s| s.name == name))
    };
    let base = named(&doc, "Strong").unwrap();
    for n in [style::FOOTNOTE_NUMBER, style::FOOTNOTE_REFERENCE] {
        let under = doc.styles.get(base).unwrap().clone();
        let own = doc.styles.get_mut(n).unwrap();
        own.based_on = base;
        own.char_defines |= under.char_defines;
        own.chars.font.clone_from(&under.chars.font);
    }
    for _ in 0..2 {
        doc = read(&to_docx(&doc, &Even), &[], &Even).unwrap().document;
        for n in [style::FOOTNOTE_NUMBER, style::FOOTNOTE_REFERENCE] {
            let own = doc.styles.get(n).unwrap();
            assert_eq!(Some(own.based_on), named(&doc, "Strong"));
            let font = style::affects::FONT;
            assert_eq!((own.char_defines & font, &own.chars.font[..]), (font, "Courier"));
        }
    }
}
