//! A document of Word that is opened and saved in its place: what comes back into the file, what does not, and what is
//! said of that.

use super::*;
use crate::document::{Document, Position, Run};
use crate::docx_read::{Loss, Losses};
use crate::session::Session;

/// The parts of a file by their names.
struct Parts(Vec<(String, String)>);

impl Parts {
    fn of(file: &[u8]) -> Parts {
        let zip = crate::docx::zip::Zip::open(file).unwrap();
        let text = |name: &str| String::from_utf8_lossy(&zip.part(name).unwrap().bytes).into_owned();
        Parts(zip.names().map(|name| (name.to_owned(), text(name))).collect())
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

const NUMBERS: &str = "<w:abstractNum w:abstractNumId=\"4\"><w:multiLevelType w:val=\"multilevel\"/>\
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
fn item(list: usize, level: usize, text: &str) -> String {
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

fn link(id: &str, text: &str) -> String {
    format!("<w:hyperlink r:id=\"{id}\" w:tooltip=\"Go\"><w:r><w:t>{text}</w:t></w:r></w:hyperlink>")
}

const LINKS: (&str, &str) = (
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
        <Relationship Id=\"c\" Type=\"/custom-properties\" Target=\"docProps/custom.xml\"/></Relationships>";
    let core = "<cp:coreProperties xmlns:cp=\"c\" xmlns:dc=\"d\"><dc:title>Plan &amp; more</dc:title>\
        <dc:creator>Jo</dc:creator><cp:lastModifiedBy>Ann</cp:lastModifiedBy></cp:coreProperties>";
    let custom = "<Properties xmlns:vt=\"v\"><property fmtid=\"x\" pid=\"2\" name=\"Number\"><vt:lpwstr>A 12</vt:lpwstr>\
        </property></Properties>";
    let parts = [("_rels/.rels", rels), ("docProps/core.xml", core), ("docProps/custom.xml", custom)];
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
    // A size that somebody chose is that.
    let doc = edited(doc, |s| {
        choose(s, (0, 0), (0, 5));
        s.size(10);
    });
    assert!(!saved(&doc).paragraphs()[0].contains("w:sz"));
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
    for (body, expected) in [
        ("<w:p><w:ins w:id=\"1\"><w:r><w:t>a</w:t></w:r></w:ins></w:p>".to_owned(), "the tracked changes"),
        ("<w:p><w:del w:id=\"1\"><w:r><w:delText>a</w:delText></w:r></w:del></w:p>".into(), "the tracked changes"),
        (run("<w:rPrChange w:id=\"1\"><w:rPr/></w:rPrChange>"), "the tracked changes"),
        ("<w:p><w:r><w:commentReference w:id=\"1\"/></w:r></w:p>".into(), "1 comment"),
        (run("<w:highlight w:val=\"yellow\"/>"), "highlighting"),
        (run("<w:smallCaps/>"), "small caps and all caps"),
        (run("<w:vanish/>"), "hidden text, which is hidden no more"),
        (run("<w:rtl/>"), "text that runs from right to left or upright"),
        (run("<w:something/>"), "something that WriteThen does not know"),
        (para("<w:pBdr><w:top w:val=\"single\"/></w:pBdr>"), "borders and background colours"),
        (para("<w:framePr w:dropCap=\"drop\"/>"), "drop caps"),
        ("<w:p><w:hyperlink w:anchor=\"x\"><w:r><w:t>a</w:t></w:r></w:hyperlink></w:p>".into(), "links within the document"),
        ("<w:something/>".into(), "something that WriteThen does not know"),
        (
            "<w:sdt><w:sdtPr><w:date/></w:sdtPr><w:sdtContent><w:p/></w:sdtContent></w:sdt>".into(),
            "fields to fill in",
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
        (
            "<w:tbl><w:tblGrid><w:gridCol w:w=\"3000\"/></w:tblGrid><w:tr><w:trPr><w:tblHeader/></w:trPr><w:tc><w:p/>\
             </w:tc></w:tr></w:tbl><w:p/>"
                .into(),
            "some of the looks of the tables",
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
    // Things that are parts of their own.
    for (part, expected) in [
        ("word/fonts/font1.odttf", "the fonts within the file"),
        ("_xmlsignatures/sig1.xml", "the digital signature"),
        ("word/vbaProject.bin", "something that WriteThen does not know"),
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
        "<w:p><w:r><w:rPr><w:sz w:val=\"21\"/><w:lang w:val=\"de-DE\"/></w:rPr><w:t xml:space=\"preserve\">Half </w:t>\
         </w:r>{link}<w:r><w:commentReference w:id=\"1\"/></w:r></w:p>"
    );
    let body = [item(7, 0, "one"), words, item(7, 0, "two"), item(7, 0, "one"), item(8, 0, "sign")].concat();
    let core =
        "<cp:coreProperties xmlns:cp=\"c\" xmlns:dc=\"d\"><dc:title>Plan</dc:title></cp:coreProperties>";
    let opened = opened(&body, &[("numbering", NUMBERS), LINKS, ("docProps/core.xml", core)]);
    let mut session = Session::open(opened.document, Even);
    session.caret(Position::new(2, 6));
    session.type_text(" and more");
    let doc = session.document();
    let place = crate::place::WindowPlace::start(&doc.paper);
    let told = [opened.lost, Losses::default()];
    assert!(opened.lost.has(Loss::Comments));
    let bytes = session.to_write(&place).copy(&told);
    let mut back = crate::wn::read(&bytes).unwrap();
    // As WriteNow's file it is the text alone.
    assert_eq!(items(&saved(&back)), "-----");
    assert_eq!(copy::take(&bytes, &mut back), Some(told));
    let [before, after] = [&doc, &back].map(saved);
    assert_eq!(items(&after), "#-###");
    for (name, text) in &before.0 {
        assert_eq!(text, after.part(name), "{name}");
    }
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
