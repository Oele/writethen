use super::*;
use crate::document::Table;
use crate::table::line;

/// A cell with this among its properties and with this text.
fn tc(properties: &str, text: &str) -> String {
    format!("<w:tc><w:tcPr>{properties}</w:tcPr>{}</w:tc>", p(text))
}

/// A table with these properties, columns this many points wide, and these rows.
fn tbl(properties: &str, columns: &[i32], rows: &[String]) -> String {
    let grid: String = columns.iter().map(|w| format!("<w:gridCol w:w=\"{}\"/>", w * 20)).collect();
    let rows: String = rows.iter().map(|row| format!("<w:tr>{row}</w:tr>")).collect();
    format!("<w:tbl><w:tblPr>{properties}</w:tblPr><w:tblGrid>{grid}</w:tblGrid>{rows}</w:tbl>")
}

fn table_of(body: &str, parts: &[(&str, &str)]) -> Table {
    let doc = opened(body, parts).document;
    let table = doc.body.paragraphs.iter().find_map(|p| p.table_before.clone());
    *table.expect("a table")
}

/// The texts of the cells, each with the points its cell starts and ends at.
fn cells(table: &Table) -> Vec<(String, i16, i16)> {
    table.cells.iter().map(|c| (lines(&c.story), c.rect.left, c.rect.right - 1)).collect()
}

fn is(text: &str, left: i16, right: i16) -> (String, i16, i16) {
    (text.to_owned(), left, right)
}

#[test]
fn cells_and_columns() {
    let body = tbl("", &[100, 50, 70], &[tc("", "a") + &tc("", "b") + &tc("", "c"), tc("", "d")]);
    let table = table_of(&(p("before") + &body + &p("after")), &[]);
    assert_eq!(cells(&table)[..3], [is("a", 0, 100), is("b", 100, 150), is("c", 150, 220)]);
    // Text around it, and an empty paragraph where the body ends with one.
    let doc = opened(&(p("before") + &body), &[]).document;
    assert_eq!(lines(&doc.body), "before\n");
    assert!(doc.body.paragraphs[1].table_before.is_some());
    // One that starts two columns in, a cell over two of them, and the height of a row.
    let row = "<w:trPr><w:gridBefore w:val=\"1\"/><w:trHeight w:val=\"1000\"/></w:trPr>".to_owned();
    let body = tbl("", &[40, 60, 70], &[row + &tc("<w:gridSpan w:val=\"2\"/>", "a"), tc("", "b")]);
    let table = table_of(&body, &[]);
    assert!(cells(&table).contains(&is("a", 40, 170)), "{:?}", cells(&table));
    let of_a = table.cells.iter().find(|c| lines(&c.story) == "a").unwrap().rect;
    assert_eq!(of_a.bottom - 1 - of_a.top, 50);
    // The least height is without the room above and below the text; an exact one is the row's.
    let height = |rule: &str| {
        let margins =
            "<w:tblCellMar><w:top w:w=\"100\" w:type=\"dxa\"/><w:bottom w:w=\"60\"/></w:tblCellMar>";
        let row = format!("<w:trPr><w:trHeight w:val=\"1000\"{rule}/></w:trPr>");
        let rect = table_of(&tbl(margins, &[40], &[row + &tc("", "a")]), &[]).cells[0].rect;
        rect.bottom - 1 - rect.top
    };
    assert_eq!([height(""), height(" w:hRule=\"atLeast\""), height(" w:hRule=\"exact\"")], [58, 58, 50]);
    // Without a grid the cells say how wide they are, in twips or in parts of the table.
    let own = |w: &str, kind: &str| format!("<w:tcW w:w=\"{w}\" w:type=\"{kind}\"/>");
    let body = tbl("", &[], &[tc(&own("1000", "dxa"), "a") + &tc(&own("600", "dxa"), "b")]);
    assert_eq!(cells(&table_of(&body, &[])), [is("a", 0, 50), is("b", 50, 80)]);
    let body = tbl(&own("2000", "dxa").replace("tcW", "tblW"), &[], &[tc("", "a") + &tc("", "b")]);
    assert_eq!(cells(&table_of(&body, &[])), [is("a", 0, 50), is("b", 50, 100)]);
}

#[test]
fn joined_cells() {
    let merge = |more: &str| format!("<w:vMerge{more}/>");
    let first = tc(&merge(" w:val=\"restart\""), "a") + &tc("", "b");
    let body = tbl("", &[50, 50], &[first, tc(&merge(""), "") + &tc("", "c")]);
    let table = table_of(&body, &[]);
    assert_eq!(cells(&table), [is("a", 0, 50), is("b", 50, 100), is("c", 50, 100)]);
    assert_eq!(table.cells[0].rect.bottom, table.cells[2].rect.bottom);
    // The older way across, where the cells that the first one takes in are still there.
    let across = |kind: &str| format!("<w:hMerge w:val=\"{kind}\"/>");
    let row = tc(&across("restart"), "a") + &tc(&across("continue"), "") + &tc("", "b");
    let table = table_of(&tbl("", &[50, 50, 50], &[row]), &[]);
    assert_eq!(cells(&table), [is("a", 0, 100), is("b", 100, 150)]);
}

#[test]
fn lines_and_shades() {
    let side = |name: &str, kind: &str, size: u8| {
        format!("<w:{name} w:val=\"{kind}\" w:sz=\"{size}\" w:space=\"0\" w:color=\"auto\"/>")
    };
    let of = |table: &str, cell: &str| {
        let borders = format!("<w:tblBorders>{table}</w:tblBorders>");
        let cell = format!("<w:tcBorders>{cell}</w:tcBorders>");
        let table = table_of(&tbl(&borders, &[50, 50], &[tc(&cell, "a") + &tc("", "b")]), &[]);
        // Left of the first, between them and right of the second. Either of two may have the line between them.
        let [a, b] = [0, 1].map(|c| table.cells[c].format.borders.map(|b| b[0]));
        [a[3], a[1] | b[3], b[1]]
    };
    assert_eq!(of("", ""), [line::NONE; 3]);
    assert_eq!(of(&side("left", "single", 4), ""), [line::SINGLE, 0, 0]);
    assert_eq!(of(&side("insideV", "single", 4), "")[..1], [0]);
    assert_ne!(of(&side("insideV", "single", 4), "")[1], 0);
    assert_eq!(of(&side("left", "single", 2), "")[0], line::HAIRLINE);
    assert_eq!(of(&side("left", "single", 12), "")[0], line::THICK);
    assert_eq!(of(&side("left", "double", 4), "")[0], line::DOUBLE);
    assert_eq!(of(&side("left", "dotted", 4), "")[0], line::DOTTED);
    // The cell's own goes before the table's, also one that is none.
    assert_eq!(of(&side("left", "single", 4), &side("left", "nil", 0))[0], 0);

    let shade = |attributes: &str| {
        let table = table_of(&tbl("", &[50], &[tc(&format!("<w:shd {attributes}/>"), "a")]), &[]);
        let fill = table.cells[0].format.fill;
        [fill.red, fill.green, fill.blue].map(|c| c >> 8)
    };
    assert_eq!(shade("w:val=\"clear\" w:color=\"auto\" w:fill=\"FF8000\""), [255, 128, 0]);
    assert_eq!(shade("w:val=\"clear\" w:color=\"auto\" w:fill=\"auto\""), [255; 3]);
    assert_eq!(shade("w:val=\"solid\" w:color=\"0000FF\" w:fill=\"FF0000\""), [0, 0, 255]);
    let [grey, ..] = shade("w:val=\"pct50\" w:color=\"000000\" w:fill=\"FFFFFF\"");
    assert!((125..=136).contains(&grey), "{grey}");
}

#[test]
fn looks_of_a_table_style() {
    let styles = "<w:style w:type=\"paragraph\" w:default=\"1\" w:styleId=\"Normal\"><w:name w:val=\"Normal\"/></w:style>
        <w:style w:type=\"paragraph\" w:styleId=\"Own\"><w:name w:val=\"Own\"/><w:rPr><w:color w:val=\"0000FF\"/></w:rPr></w:style>
        <w:style w:type=\"table\" w:styleId=\"Base\"><w:name w:val=\"Base\"/><w:rPr><w:i/><w:color w:val=\"FF0000\"/></w:rPr>
        <w:pPr><w:jc w:val=\"right\"/></w:pPr>
        <w:tblPr><w:tblBorders><w:top w:val=\"single\" w:sz=\"4\"/></w:tblBorders></w:tblPr></w:style>
        <w:style w:type=\"table\" w:styleId=\"T\"><w:name w:val=\"T\"/><w:basedOn w:val=\"Base\"/>
        <w:tblStylePr w:type=\"firstRow\"><w:rPr><w:b/></w:rPr>
        <w:tcPr><w:shd w:val=\"clear\" w:fill=\"00FF00\"/></w:tcPr></w:tblStylePr>
        <w:tblStylePr w:type=\"band1Horz\"><w:tcPr><w:shd w:val=\"clear\" w:fill=\"0000FF\"/></w:tcPr></w:tblStylePr>
        </w:style>";
    let of = |look: &str| {
        let rows = ["a", "b", "c"].map(|text| tc("", text));
        let table = tbl(&format!("<w:tblStyle w:val=\"T\"/><w:tblLook {look}/>"), &[50], &rows);
        let table = table_of(&table, &[("styles", styles)]);
        let looks = table.cells.iter().map(|c| {
            let p = &c.story.paragraphs[0];
            let fill = c.format.fill;
            let (format, side) = (p.format_at(0), p.format.alignment);
            (format.bold, format.italic, side, fill.red > 0, fill.green > 0)
        });
        looks.collect::<Vec<_>>()
    };
    let right = Alignment::Right;
    assert_eq!(
        of("w:firstRow=\"1\" w:noHBand=\"0\" w:noVBand=\"1\""),
        [
            (true, true, right, false, true),
            (false, true, right, false, false),
            (false, true, right, true, true)
        ]
    );
    // As a number, as before 2010: the first row, no bands.
    assert_eq!(of("w:val=\"0620\"")[1], (false, true, right, true, true));
    // What the paragraph's own style says goes before the table's.
    let row = tc("", "a").replace("<w:p>", "<w:p><w:pPr><w:pStyle w:val=\"Own\"/></w:pPr>");
    let table = table_of(&tbl("<w:tblStyle w:val=\"Base\"/>", &[50], &[row]), &[("styles", styles)]);
    assert_eq!(table.cells[0].story.paragraphs[0].format_at(0).color, Rgb { red: 0, green: 0, blue: 0xffff });
}

#[test]
fn where_a_table_stands() {
    let left = |properties: &str, mode: u8| {
        let settings = format!(
            "<w:compat><w:compatSetting w:name=\"compatibilityMode\" w:uri=\"x\" w:val=\"{mode}\"/></w:compat>"
        );
        let body = tbl(properties, &[100], &[tc("", "a")]);
        let doc = opened(&body, &[("settings", &settings)]).document;
        let table = doc.body.paragraphs[0].table_before.clone().unwrap();
        table.left(doc.paper.column_width().as_points()) - 72.0
    };
    assert_eq!(left("", 15), 0.0);
    assert_eq!(left("<w:tblInd w:w=\"400\" w:type=\"dxa\"/>", 15), 20.0);
    assert_eq!(left("<w:tblInd w:w=\"100.0\" w:type=\"pct\"/>", 15), left("", 15));
    // In documents of before Word 2013 it is the cells' text that stands there.
    let margin = "<w:tblCellMar><w:left w:w=\"100\" w:type=\"dxa\"/></w:tblCellMar>";
    assert_eq!(left(&format!("<w:tblInd w:w=\"400\" w:type=\"dxa\"/>{margin}"), 14), 15.0);
    assert_eq!(left("<w:jc w:val=\"right\"/>", 15), 6.5 * 72.0 - 100.0 - 1.0);
    assert_eq!(left("<w:jc w:val=\"center\"/>", 15), ((6.5 * 72.0 - 101.0) / 2.0f64).floor());
}

/// Rows that were taken out, a table in a cell, one in a note, and two that follow each other.
#[test]
fn what_no_table_has_a_place_for() {
    let gone = "<w:trPr><w:del w:id=\"1\"/></w:trPr>".to_owned() + &tc("", "gone");
    let read = opened(&tbl("", &[50], &[tc("", "a"), gone]), &[]);
    let table = read.document.body.paragraphs[0].table_before.as_ref().unwrap();
    assert_eq!((table.cells.len(), read.left_out.deletions), (1, 1));

    let inner = tbl("", &[50, 50], &[tc("", "b") + &tc("", "c")]);
    let outer = tbl("", &[200], &[format!("<w:tc>{}{inner}{}</w:tc>", p("a"), p("d"))]);
    assert_eq!(lines(&table_of(&outer, &[]).cells[0].story), "a\nb\nc\nd");

    let one = tbl("", &[50], &[tc("", "a")]);
    let doc = opened(&(one.clone() + "<w:p/>" + &one + &p("after")), &[]).document;
    let tables = doc.body.paragraphs.iter().filter(|p| p.table_before.is_some()).count();
    assert_eq!((tables, lines(&doc.body).as_str()), (2, "\nafter"));

    let note = format!("<w:footnote w:id=\"1\">{one}{}</w:footnote>", p("note"));
    let body = "<w:p><w:r><w:footnoteReference w:id=\"1\"/></w:r></w:p>";
    let doc = opened(body, &[("footnotes", &note)]).document;
    let note = &doc.footnotes[0].paragraphs[0];
    let table = note.table_before.as_ref().expect("a table in the note");
    assert_eq!((lines(&table.cells[0].story).as_str(), note.text()), ("a", "note"));

    // One in a header is a table, also where that has nothing else, and it is written as one.
    let header = format!("<w:hdr {SPACES}>{one}<w:p/></w:hdr>");
    let relations =
        "<Relationships><Relationship Id=\"a\" Type=\"x/header\" Target=\"a.xml\"/></Relationships>";
    let parts = [("word/_rels/document.xml.rels", relations), ("word/a.xml", header.as_str())];
    let sect = "<w:sectPr><w:headerReference w:type=\"default\" r:id=\"a\"/></w:sectPr>";
    let doc = opened(&(p("x") + sect), &parts).document;
    let again = super::read(&crate::docx::to_docx(&doc, &Even), &[], &Even).unwrap().document;
    for doc in [doc, again] {
        let tables = doc.headers.iter().flat_map(|s| &s.paragraphs).filter_map(|p| p.table_before.as_ref());
        assert_eq!(tables.map(|t| lines(&t.cells[0].story)).collect::<Vec<_>>(), ["a"]);
    }
    // One in a text box is text.
    let shape = format!("<w:pict><v:textbox><w:txbxContent>{one}<w:p/></w:txbxContent></v:textbox></w:pict>");
    let read = opened(&format!("<w:p><w:r><w:t>x</w:t>{shape}</w:r></w:p>"), &[]);
    assert_eq!((lines(&read.document.body).trim(), read.left_out.drawings), ("x\na", 0));

    // A new page is said in the first cell.
    let page = "<w:pPr><w:pageBreakBefore/></w:pPr>";
    let body = p("x") + &one.replacen("<w:p>", &format!("<w:p>{page}"), 1) + &p("after");
    let doc = opened(&body, &[]).document;
    assert_eq!(doc.body.paragraphs[1].break_before, Break::Page);
    assert!(doc.body.paragraphs[1].table_before.is_some());
}

/// The notes to what is in a part of a table stand on its page, not on one of their own.
#[test]
fn a_long_table_with_notes() {
    use crate::paginate::{PageFrame, paginate};
    let note = |i: usize| format!("<w:footnote w:id=\"{i}\">{}</w:footnote>", p("note"));
    let notes = format!("<w:footnotes>{}</w:footnotes>", (1..=9).map(note).collect::<String>());
    let row = |i: usize| {
        let height = "<w:trPr><w:trHeight w:val=\"600\" w:hRule=\"exact\"/></w:trPr>";
        // Three on the first page and six on the next.
        let of = [2, 3, 4, 25, 26, 27, 28, 29, 30].iter().position(|at| *at == i);
        let sign = of.map(|k| format!("<w:r><w:footnoteReference w:id=\"{}\"/></w:r></w:p>", k + 1));
        height.to_owned() + &tc("", "a").replace("</w:p>", &sign.unwrap_or_else(|| "</w:p>".to_owned()))
    };
    let body = tbl("", &[100], &(0..70).map(row).collect::<Vec<_>>());
    let doc = opened(&body, &[("footnotes", &notes)]).document;
    let column = crate::print::column(&doc, &Even);
    let pages = paginate(&column.lines, &column.notes, &PageFrame::of(&doc.paper));
    assert!(pages[0].notes.len() == 3 && pages[1].notes.len() == 6, "{pages:?}");
    assert!(pages.iter().all(|page| !page.lines.is_empty()), "{pages:?}");
    let tables = doc.body.paragraphs.iter().filter_map(|p| p.table_before.as_ref());
    assert_eq!(tables.map(|table| table.cells.len()).sum::<usize>(), 70);
}
