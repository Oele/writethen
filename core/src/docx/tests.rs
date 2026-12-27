use super::*;
use crate::document::{Pages, Position};
use crate::docx_read::read;
use crate::format::Rgb;
use crate::rtf_read::tests::Even;
use crate::sections::tests::with_header;
use crate::style::Style;
use crate::words::Language;

/// A part of the file that a document becomes.
fn part(doc: &Document, name: &str) -> String {
    let file = to_docx(doc, &Even);
    let zip = zip::Zip::open(&file).unwrap();
    let bytes = |name: &str| zip.part(name).unwrap().bytes;
    assert_eq!(strict::fault_in_parts(zip.names().map(|name| (name.to_owned(), bytes(name)))), None);
    String::from_utf8(bytes(name)).unwrap()
}

/// A document that Word has saved since, after `change` was at its styles.
fn saved_by_word(doc: &Document, change: impl Fn(&str) -> String) -> Document {
    let file = to_docx(doc, &Even);
    let zip = zip::Zip::open(&file).unwrap();
    let mut again = ZipWriter::default();
    for name in zip.names() {
        let part = zip.part(name).unwrap().bytes;
        let text = std::str::from_utf8(&part);
        match name {
            "docprops/app.xml" => {
                again.add(name, text.unwrap().replace(PROGRAM, "Microsoft Word for the web").as_bytes());
            }
            "word/styles.xml" => again.add(name, change(text.unwrap()).as_bytes()),
            _ => again.add(name, &part),
        }
    }
    read(&again.finish(), &[], &Even).unwrap().document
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

/// The end of a paragraph is raised as its last text by name: LibreOffice raises all of the paragraph if it says
/// by how much. It comes back as it was.
#[test]
fn raised_ends() {
    let mut doc = Document::from_text("ab\nc", false);
    let raised =
        |f: &CharFormat| CharFormat { vertical: VerticalPosition::Superscript(6), size: 9, ..f.clone() };
    doc.body.paragraphs[0].change_format(1..2, raised);
    doc.body.paragraphs[0].mark = None;
    let mark = |doc: &Document| {
        let body = part(doc, "word/document.xml");
        between(&body, "<w:pPr><w:rPr>", "</w:rPr></w:pPr>").to_owned()
    };
    assert_eq!(mark(&doc), "<w:sz w:val=\"18\"/><w:szCs w:val=\"18\"/><w:vertAlign w:val=\"superscript\"/>");
    assert!(!part(&doc, "word/document.xml").contains("<w:position w:val=\"0\"/>"));
    let back = read(&to_docx(&doc, &Even), &[], &Even).unwrap().document;
    let [back, own] = [&back, &doc].map(|doc| &doc.body.paragraphs[0]);
    assert_eq!((back.runs(), back.format_after(2)), (own.runs(), own.format_after(2)));
    // If it is raised otherwise than the text, it is not raised.
    let format = raised(doc.body.paragraphs[0].format_at(0));
    doc.body.paragraphs[0]
        .change_format(1..2, |f| CharFormat { vertical: VerticalPosition::Normal, ..f.clone() });
    doc.body.paragraphs[0].mark = Some(format);
    assert_eq!(mark(&doc), "<w:sz w:val=\"18\"/><w:szCs w:val=\"18\"/>");
}

/// Headers start at the top of the paper, and footers at the top of their room, though Word has these end so
/// far above the paper's end.
#[test]
fn places_of_bands() {
    let mut doc = with_header(2, Position::new(0, 0), "top");
    (doc.footers, doc.footer_pages) = (vec![doc.headers[1].clone()], vec![Pages::Both]);
    let footer = |doc: &Document| {
        let body = part(doc, "word/document.xml");
        assert_eq!(between(&body, "w:header=\"", "\""), "0");
        between(&body, "w:footer=\"", "\"").parse::<i32>().unwrap()
    };
    let lines = doc.footers[0].paragraphs.len() as i32;
    let left = doc.paper.footer.0 - lines * 320;
    assert_eq!(footer(&doc), left);
    doc.footers[0].paragraphs.pop();
    assert_eq!(footer(&doc), left + 320);
    // A footer that is higher than its room ends with the paper.
    let line = doc.footers[0].paragraphs[0].clone();
    doc.footers[0].paragraphs.extend(vec![line; 9]);
    assert_eq!(footer(&doc), 0);
}

/// The room around a paragraph is said where it is another than its style's, and nowhere if there is none.
#[test]
fn rooms() {
    let mut doc = Document::from_text("a\nb\nc", false);
    assert!(!part(&doc, "word/document.xml").contains("w:spacing"));
    assert!(!part(&doc, "word/styles.xml").contains("w:after"));
    let room = |above, below, none_between| Room { above: Twips(above), below: Twips(below), none_between };
    let body = doc.styles.get_mut(style::BODY).unwrap();
    body.para.as_mut().unwrap().room = room(0, 160, true);
    for (p, room) in
        doc.body.paragraphs.iter_mut().zip([room(0, 160, true), room(120, 160, true), room(0, 0, false)])
    {
        p.format.room = room;
    }
    let styles = part(&doc, "word/styles.xml");
    assert!(styles.contains(" w:after=\"160\"") && styles.contains("<w:contextualSpacing/>"), "{styles}");
    let body = part(&doc, "word/document.xml");
    let says = [
        "<w:p><w:r>",
        "<w:spacing w:before=\"120\"/>",
        "<w:spacing w:after=\"0\"/><w:contextualSpacing w:val=\"0\"/>",
    ];
    let at = says.map(|says| body.find(says).unwrap_or_else(|| panic!("{says} in {body}")));
    assert!(at.is_sorted());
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
    // Beside the document's defaults, for Quick Look.
    assert!(between(&styles, "w:styleId=\"Normal\"", "</w:style>").contains("<w:rFonts w:ascii=\"Geneva\""));
    let back = read(&to_docx(&doc, &Even), &[], &Even).unwrap().document;
    let names: Vec<_> = back.styles.numbers().map(|n| back.styles.get(n).unwrap().name.clone()).collect();
    assert_eq!(names[7..], ["Kop 1", "Heading 1 2", "Verse long", "title"]);
}

/// Files are the same for the same document, so that one can compare them.
#[test]
fn the_same_twice() {
    let doc = Document::from_text("Alpha\nbravo", false);
    assert_eq!(to_docx(&doc, &Even), to_docx(&doc, &Even));
}

fn between<'a>(text: &'a str, from: &str, to: &str) -> &'a str {
    text.split_once(from).unwrap().1.split_once(to).unwrap().0
}

#[test]
fn headers_and_sections() {
    // From the start: one section, which names it.
    let doc = with_header(2, Position::new(0, 0), "top");
    let body = part(&doc, "word/document.xml");
    assert_eq!(body.matches("<w:sectPr>").count(), 1);
    assert_eq!(
        between(&body, "<w:sectPr>", "<w:pgSz"),
        "<w:headerReference w:type=\"default\" r:id=\"rId1\"/>"
    );
    assert!(part(&doc, "word/_rels/document.xml.rels").contains("/header\" Target=\"header2.xml\"/>"));
    assert!(part(&doc, "word/header2.xml").contains("<w:pStyle w:val=\"Header\"/>"));
    assert!(part(&doc, "[Content_Types].xml").contains("PartName=\"/word/header2.xml\""));
    // Wherever the marker is on the first page, all of that shows it.
    assert_eq!(part(&with_header(2, Position::new(1, 3), "top"), "word/document.xml"), body);
    // On a later one the section starts with the paragraph at the page's top, after the one before has ended.
    let plain = Document::from_text(&vec!["alpha bravo"; 200].join("\n"), false);
    let top = crate::print::starts(&plain, &Even).tops[2].unwrap().paragraph;
    let mut doc = with_header(200, Position::new(top + 4, 3), "top");
    let body = part(&doc, "word/document.xml");
    let sections: Vec<&str> = body.split("<w:sectPr>").collect();
    assert_eq!((sections.len(), sections[0].matches("<w:p>").count()), (3, top));
    assert!(sections[1].starts_with("<w:pgSz") && sections[1].contains("</w:sectPr></w:pPr>"), "{body}");
    assert!(
        sections[2].contains("w:headerReference") && sections[2].contains("<w:type w:val=\"continuous\"/>")
    );
    doc.body.paragraphs[top].break_before = Break::Page;
    assert!(part(&doc, "word/document.xml").contains("<w:type w:val=\"nextPage\"/>"));
    // For the even pages only.
    let mut doc = with_header(2, Position::new(0, 0), "top");
    doc.header_pages[1] = Pages::Even;
    assert!(part(&doc, "word/document.xml").contains("<w:headerReference w:type=\"even\""));
    assert!(part(&doc, "word/settings.xml").contains("<w:evenAndOddHeaders/>"));
}

/// A header that starts with the second page is one that the first page has not got.
#[test]
fn a_title_page() {
    let plain = Document::from_text(&vec!["alpha bravo"; 150].join("\n"), false);
    let top = crate::rtf_read::second_page(&plain, &Even).unwrap();
    let at = Position::new(top.paragraph, top.offset);
    let doc = with_header(150, at, "top");
    let body = part(&doc, "word/document.xml");
    assert_eq!((body.matches("<w:sectPr>").count(), body.matches("<w:titlePg/>").count()), (1, 1));
    let back = read(&to_docx(&doc, &Even), &[], &Even).unwrap().document;
    assert_eq!((back.body.markers(), back.headers.len()), (vec![special::HEADER], 2));
    assert_eq!(back.body.paragraphs[at.paragraph].markers(), [special::HEADER]);
    // The first page's own is one too, also where only the footer changes.
    let mut doc = with_header(150, Position::new(0, 0), "one");
    let format = doc.body.paragraphs[0].format_at(0).clone();
    doc.body.insert(at, special::FOOTER.encode_utf8(&mut [0; 4]), &format);
    doc.footers = doc.headers.clone();
    doc.footer_pages = vec![Pages::Both; 2];
    let body = part(&doc, "word/document.xml");
    let refers = between(&body, "<w:sectPr>", "<w:pgSz");
    assert_eq!(refers.matches("w:type=\"first\"").count(), 1, "{refers}");
    assert_eq!(refers.matches("w:type=\"default\"").count(), 2, "{refers}");
    let back = read(&to_docx(&doc, &Even), &[], &Even).unwrap().document;
    assert_eq!(back.body.paragraphs[0].markers(), [special::HEADER]);
    assert_eq!(back.body.paragraphs[at.paragraph].markers(), [special::FOOTER]);
    // From the page on that the marker is on, so also one a line further down.
    let doc = with_header(150, Position::new(at.paragraph + 1, 0), "top");
    assert!(part(&doc, "word/document.xml").contains("titlePg"));
}

#[test]
fn notes_and_fields() {
    let mut doc = Document::from_text("ab", false);
    let format = doc.body.paragraphs[0].format_at(0).clone();
    doc.body.paragraphs[0].insert(1, "\u{e000}", &format);
    let mut note = Story::header_footer();
    note.paragraphs[0].insert(0, "\u{e013}see\u{e010}", &format);
    doc.footnotes = vec![note];
    doc.numbering.first_note = 4;
    assert!(part(&doc, "word/document.xml").contains("<w:footnoteReference w:id=\"1\"/>"));
    let notes = part(&doc, "word/footnotes.xml");
    let note = between(&notes, "<w:footnote w:id=\"1\">", "</w:footnote>");
    assert!(note.contains("<w:footnoteRef/>") && note.contains("<w:fldSimple w:instr=\" PAGE"), "{note}");
    assert!(notes.contains("<w:separator/>") && notes.contains("<w:continuationSeparator/>"));
    assert!(part(&doc, "word/settings.xml").contains("<w:numStart w:val=\"4\"/><w:footnote w:id=\"-1\"/>"));
}

/// A cell over two rows, and beside it one over two columns.
#[test]
fn tables() {
    let mut doc = Document::from_text("below", false);
    let ruler = doc.styles.get(style::TABLE).unwrap().para.clone().unwrap();
    let empty = Paragraph::new("", CharFormat::default(), ParaFormat { style: style::TABLE, ..ruler });
    let mut table = crate::table::new_table(3, 2, crate::table::Format(1), 440, &empty, &Even);
    crate::table::choose(&mut table, 1..3);
    crate::table::join(&mut table, &Even);
    crate::table::choose(&mut table, 1..2);
    crate::table::split_rows(&mut table, &Even);
    table.cells[0].format.fill = Rgb { red: 0xffff, green: 0x8080, blue: 0 };
    doc.body.paragraphs[0].table_before = Some(Box::new(table));
    let body = part(&doc, "word/document.xml");
    let table = between(&body, "<w:tbl>", "</w:tbl>");
    let rows: Vec<&str> = table.split("<w:tr>").skip(1).collect();
    assert_eq!((table.matches("<w:gridCol ").count(), rows.len()), (3, 3));
    assert!(
        rows[0].contains("<w:vMerge w:val=\"restart\"/>") && rows[0].contains("<w:gridSpan w:val=\"2\"/>")
    );
    assert!(rows[0].contains("<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"FF8000\"/>"));
    assert!(rows[1].contains("<w:vMerge/>") && rows[1].contains("<w:p/>") && !rows[2].contains("vMerge"));
}

/// What Word is to show, and beside it what the picture is.
#[test]
fn pictures() {
    let pixels = [[200, 10, 10, 255]; 6].concat();
    let graphic = Graphic::from_rgba(3, 2, &pixels, (30, 20)).unwrap().cropped([0, 6, 0, 0]);
    let mut doc = Document::from_text("ab", false);
    let format = CharFormat::default();
    for _ in 0..2 {
        doc.body.paragraphs[0].insert_graphic(0, graphic.clone().into(), &format);
    }
    let png: std::sync::Arc<[u8]> = b"\x89PNG and so on"[..].into();
    let written = to_docx_with(&doc, &Even, &|_| Some(png.clone()));
    assert_eq!(written.said(Language::ENGLISH), None);
    let file = written.bytes;
    let zip = zip::Zip::open(&file).unwrap();
    let text = |name: &str| String::from_utf8(zip.part(name).unwrap().bytes).unwrap();
    assert_eq!(zip.names().filter(|name| name.starts_with("word/media/")).count(), 2);
    assert!(zip.part("word/media/image1.png").unwrap().bytes == png[..]);
    assert!(zip.part("word/media/image2.pict").unwrap().bytes == graphic.pict());
    let body = text("word/document.xml");
    assert_eq!(body.matches("<wp:extent cx=\"304800\" cy=\"254000\"/>").count(), 2);
    assert_eq!(body.matches("<a:srcRect l=\"20000\"/>").count(), 2);
    assert!(body.contains("<wp:docPr id=\"1\"") && body.contains("<wp:docPr id=\"2\""));
    let types = text("[Content_Types].xml");
    assert!(types.contains("Extension=\"png\" ContentType=\"image/png\""));
    // Its own files it reads as they were; of others it takes what Word shows.
    assert!(crate::docx_read::images(&file).unwrap().is_empty());
    let back = read(&file, &[], &Even).unwrap().document;
    assert_eq!(back.pictures()[0].pict(), graphic.pict());
    let p = &back.body.paragraphs[0];
    assert_eq!(
        (p.text(), p.runs()[0].graphic.as_ref().unwrap().frame()),
        ("\u{e003}\u{e003}ab", graphic.frame())
    );
}

/// What is said of a copy in which somebody would miss something.
#[test]
fn told_of_a_copy() {
    let mut doc = Document::from_text("ab", false);
    let said = |doc: &Document| {
        let written = to_docx_with(doc, &Even, &|_| None);
        [Language::ENGLISH, Language::find("nl", false)].map(|l| written.said(l).unwrap_or_default())
    };
    assert_eq!(said(&doc), ["", ""]);
    let graphic = Graphic::from_rgba(1, 1, &[9; 4], (30, 20)).unwrap();
    for (count, told) in
        [(1, "1 picture in the copy. WriteThen still shows it."), (2, "2 pictures in the copy.")]
    {
        doc.body.paragraphs[0].insert_graphic(0, graphic.clone().into(), &CharFormat::default());
        let [english, dutch] = said(&doc);
        assert!(english.starts_with(&format!("Word cannot show {told}")), "{count}: {english}");
        assert!(dutch.contains("kopie") && !dutch.contains("copy"), "{dutch}");
    }
    // As with Reduce or enlarge in Page Setup, by which more goes on the paper.
    doc.paper.height = Twips::points(23 * 72);
    let [english, dutch] = said(&doc);
    assert!(english.ends_with(
        "still shows them. Word has no pages larger than 22 inches (56 cm), so those of the copy are smaller."
    ));
    assert!(dutch.contains("56 cm") && !dutch.contains("pages"), "{dutch}");
}

/// The style shows other programs the tab stops that all its paragraphs have, and a paragraph never takes one away:
/// Word in a browser then gives its tabs no width. WriteThen finds the styles and the paragraphs as they were.
#[test]
fn tab_stops() {
    let mut doc = Document::from_text("alpha\nbravo\tcharlie\ndelta", false);
    doc.styles.add(Style::paragraph("Quotation", &CharFormat::default(), &ParaFormat::default()));
    let (n, quotation) = (doc.styles.numbers().last().unwrap(), "w:styleId=\"Quotation\"");
    doc.styles.get_mut(n).unwrap().based_on = style::BODY;
    let whole = |doc: &Document| {
        let back = read(&to_docx(doc, &Even), &[], &Even).unwrap().document;
        for (back, own) in back.body.paragraphs.iter().zip(&doc.body.paragraphs) {
            assert_eq!(back.format.tabs, own.format.tabs, "{}", own.text());
        }
        for n in doc.styles.numbers() {
            let tabs = |doc: &Document| doc.styles.get(n).unwrap().para.as_ref().map(|p| p.tabs.clone());
            assert_eq!(tabs(&back), tabs(doc), "style {n}");
        }
        part(doc, "word/styles.xml")
    };
    let of = |styles: &str, id: &str| between(styles, id, "</w:style>").to_owned();
    let usual = "<w:tabs><w:tab w:val=\"left\" w:pos=\"720\"/><w:tab w:val=\"left\" w:pos=\"1440\"/>\
                 <w:tab w:val=\"left\" w:pos=\"7200\"/></w:tabs>";
    let normal = "w:styleId=\"Normal\"";
    let styles = whole(&doc);
    assert!(of(&styles, normal).contains(usual) && !styles.contains("o:tabs"));
    assert!(!part(&doc, "word/document.xml").contains("w:tab "));

    // One paragraph has others: all say theirs, and the style only to WriteThen.
    let tab = |inches, kind| crate::format::Tab { position: Twips::inches(inches), kind };
    doc.body.paragraphs[1].format.tabs = vec![tab(3, TabKind::Decimal), tab(5, TabKind::Right)];
    let styles = whole(&doc);
    assert!(!of(&styles, normal).contains("<w:tabs>"));
    assert!(of(&styles, normal).starts_with(" o:tabs=\"left 720 left 1440 left 7200|\">"));
    assert!(styles.contains(" mc:Ignorable=\"o\""));
    let body = part(&doc, "word/document.xml");
    let own =
        "<w:tabs><w:tab w:val=\"decimal\" w:pos=\"2880\"/><w:tab w:val=\"right\" w:pos=\"5760\"/></w:tabs>";
    assert_eq!((body.matches(usual).count(), body.matches(own).count()), (2, 1), "{body}");
    assert!(!body.contains("clear"));

    // Word saves it, with these words of ours, and the styles are the same. But if somebody has changed one there,
    // Word's own words count.
    let tabs = |from: &str, to: &str| {
        let doc = saved_by_word(&doc, |styles| styles.replacen(from, to, 1));
        let of_text = doc.body.paragraphs[1].format.tabs.len();
        (of_text, doc.styles.get(style::BODY).unwrap().para.clone().unwrap().tabs)
    };
    assert_eq!(tabs("", ""), (2, doc.styles.get(style::BODY).unwrap().para.as_ref().unwrap().tabs.clone()));
    let changed = "<w:pPr><w:tabs><w:tab w:val=\"right\" w:pos=\"900\"/></w:tabs>";
    let right = crate::format::Tab { position: Twips(2340), kind: TabKind::Right };
    assert_eq!(tabs("<w:pPr><w:spacing", &format!("{changed}<w:spacing")), (3, vec![right]));

    // With a style of its own only that one is as it is there.
    doc.body.paragraphs[1].format.style = n;
    doc.styles.get_mut(n).unwrap().para.as_mut().unwrap().tabs = doc.body.paragraphs[1].format.tabs.clone();
    let styles = whole(&doc);
    assert!(of(&styles, quotation).contains(own), "{styles}");
    assert!(!of(&styles, normal).contains("<w:tabs>") && !styles.contains("w:val=\"clear\""));
    let body = part(&doc, "word/document.xml");
    assert_eq!((body.matches(usual).count(), body.matches(own).count()), (2, 0));

    // A table's text has none of them.
    doc.body.paragraphs[1].format = doc.body.paragraphs[0].format.clone();
    let of_table = doc.styles.get(style::TABLE).unwrap().clone();
    let empty = Paragraph::new("", of_table.chars, of_table.para.unwrap());
    let table = crate::table::new_table(1, 1, crate::table::Format(1), 440, &empty, &Even);
    doc.body.paragraphs[1].table_before = Some(Box::new(table));
    let styles = whole(&doc);
    assert!(!of(&styles, normal).contains("<w:tabs>"));
    assert!(!part(&doc, "word/document.xml").contains("clear"));
}

/// The page's margins are those of most of the text, whose paragraphs then need no indents. Whatever they are, they
/// come back, with the binding margins.
#[test]
fn margins_of_the_page() {
    let mut doc = Document::from_text("alpha\nbravo\ncharlie", false);
    let measures = [[1415, 1415, 1700], [1415, 1415, 1700], [1775, 1415, 900]];
    for (p, [left, first, right]) in doc.body.paragraphs.iter_mut().zip(measures) {
        p.format.left_margin = Twips(left);
        p.format.first_line = Twips(first);
        p.format.right_margin = Twips(right);
    }
    let whole = |doc: &Document| {
        let back = read(&to_docx(doc, &Even), &[], &Even).unwrap().document;
        assert_eq!((back.paper.binding, back.paper.width), (doc.paper.binding, doc.paper.width));
        for (back, own) in back.body.paragraphs.iter().zip(&doc.body.paragraphs) {
            let of = |p: &Paragraph| [p.format.left_margin, p.format.first_line, p.format.right_margin];
            assert_eq!(of(back), of(own));
        }
        part(doc, "word/document.xml")
    };
    let body = whole(&doc);
    assert!(body.contains(" w:right=\"1700\"") && body.contains(" w:left=\"1415\" w:header"), "{body}");
    assert_eq!(body.matches("<w:ind ").count(), 3, "{body}");
    assert!(!body.contains("Ignorable"));
    doc.paper.binding = [Twips(360), Twips(720)];
    let body = whole(&doc);
    assert!(body.contains(" w:right=\"2420\"") && body.contains(" o:outer=\"720\""), "{body}");
    assert!(body.contains(" mc:Ignorable=\"o\""));
}

/// Text that is not in the language of the rest says so, and what cannot be told says nothing.
#[test]
fn languages() {
    let doc = |text: &str| Document { paper: Paper::LETTER, ..Document::from_text(text, false) };
    let (dutch, english) = ("Dank je voor je brief van 3 mei.", "That is what he said to them.");
    let mixed = doc(&format!("{dutch}\n{english}\nHoofdstuk 1"));
    assert!(part(&mixed, "word/styles.xml").contains("<w:lang w:val=\"nl-NL\"/></w:rPr></w:rPrDefault>"));
    let body = part(&mixed, "word/document.xml");
    let says = "<w:r><w:rPr><w:lang w:val=\"en-US\"/></w:rPr><w:t";
    assert_eq!((body.matches(says).count(), body.matches("w:lang").count()), (1, 1), "{body}");
    for (text, language) in [(english, Some("en-US")), ("Hoofdstuk 1", None)] {
        let styles = part(&doc(text), "word/styles.xml");
        assert_eq!(styles.split_once("<w:lang w:val=\"").map(|(_, more)| &more[..5]), language);
        assert!(!part(&doc(text), "word/document.xml").contains("w:lang"));
    }
}

/// The number of a note is Word's usual one, raised by its style: Word in a browser knows only that. It comes back as
/// it was, also if somebody has changed its size, its height or its style.
#[test]
fn numbers_of_notes() {
    let mut doc = Document::from_text("alpha\nbravo", false);
    let number = CharFormat { style: style::FOOTNOTE_REFERENCE, ..number(style::FOOTNOTE_REFERENCE) };
    let shown = |doc: &Document| {
        let body = part(doc, "word/document.xml");
        let (before, _) = body.split_once("<w:footnoteReference").unwrap();
        before.rsplit_once("<w:rPr>").unwrap().1.trim_end_matches("</w:rPr>").to_owned()
    };
    let of_style = |doc: &Document| {
        let styles = part(doc, "word/styles.xml");
        between(between(&styles, "w:styleId=\"FootnoteReference\"", "</w:style>"), "<w:rPr>", "</w:rPr>")
            .to_owned()
    };
    let whole = |doc: &Document| {
        let back = read(&to_docx(doc, &Even), &[], &Even).unwrap().document;
        assert_eq!(back.body.paragraphs[0].runs(), doc.body.paragraphs[0].runs());
        let of = |doc: &Document| doc.styles.get(style::FOOTNOTE_REFERENCE).unwrap().chars.clone();
        assert_eq!(of(&back), of(doc));
    };
    doc.body.paragraphs[0].insert(5, &special::FOOTNOTE.to_string(), &number);
    doc.footnotes.push(Document::from_text("a note", false).body);
    whole(&doc);
    // Also when Word has saved it.
    let again = saved_by_word(&doc, |styles| styles.replace("<w:position w:val=\"0\"/>", ""));
    let look = |f: &CharFormat| (f.size, f.vertical);
    assert_eq!(look(&again.body.paragraphs[0].runs()[1].format), look(&number));
    assert_eq!(shown(&doc), "<w:rStyle w:val=\"FootnoteReference\"/>");
    assert_eq!(of_style(&doc), "<w:position w:val=\"0\"/><w:vertAlign w:val=\"superscript\"/>");

    // As Insert New Footnote makes it, without the style.
    let mut plain = doc.clone();
    plain.body.paragraphs[0].change_format(5..8, |f| CharFormat { style: 0, ..f.clone() });
    whole(&plain);
    assert_eq!(shown(&plain), "<w:position w:val=\"0\"/><w:vertAlign w:val=\"superscript\"/>");
    let again = saved_by_word(&plain, str::to_owned);
    assert_eq!(look(&again.body.paragraphs[0].runs()[1].format), look(&number));

    // Another size and another height by hand.
    let name = "<w:rStyle w:val=\"FootnoteReference\"/>";
    let raised = VerticalPosition::Superscript(7);
    let by_hand = "<w:position w:val=\"14\"/><w:vertAlign w:val=\"baseline\"/>";
    let size = "<w:sz w:val=\"28\"/><w:szCs w:val=\"28\"/>";
    for (look, says) in [
        (CharFormat { size: 14, ..number.clone() }, format!("{name}{size}")),
        (CharFormat { vertical: raised, ..number.clone() }, format!("{name}{by_hand}")),
        (
            CharFormat { vertical: VerticalPosition::Normal, ..number.clone() },
            format!("{name}<w:position w:val=\"0\"/><w:vertAlign w:val=\"baseline\"/>"),
        ),
    ] {
        let mut doc = doc.clone();
        doc.body.paragraphs[0].change_format(5..8, |_| look.clone());
        whole(&doc);
        assert_eq!(shown(&doc), says);
    }

    // The style itself: as the Style menu raises text of 12 points, and by more.
    let twelve = "<w:sz w:val=\"24\"/><w:szCs w:val=\"24\"/>";
    for (size, vertical, says) in [
        (12, VerticalPosition::Superscript(4), format!("{twelve}<w:vertAlign w:val=\"superscript\"/>")),
        (12, raised, format!("<w:position w:val=\"14\"/>{twelve}")),
    ] {
        let mut doc = doc.clone();
        let look = CharFormat { size, vertical, ..number.clone() };
        doc.styles.get_mut(style::FOOTNOTE_REFERENCE).unwrap().chars =
            CharFormat { style: 0, ..look.clone() };
        doc.body.paragraphs[0].change_format(5..8, |_| look.clone());
        whole(&doc);
        assert_eq!((shown(&doc).as_str(), of_style(&doc)), (name, says));
        doc.body.paragraphs[0].change_format(5..8, |_| CharFormat { size: 24, ..look.clone() });
        whole(&doc);
    }
}
