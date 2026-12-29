use super::*;
use crate::document::{Break, Document, Paragraph, Position, Story};
use crate::format::{CharFormat, ParaFormat};
use crate::layout::Metrics;
use crate::place::WindowPlace;
use crate::session::Session;
use crate::style::{Style, StyleKind, StyleSheet};
use crate::table::{Format, new_table};
use crate::{wn, wn_write, wn2};

struct Mono;
impl Metrics for Mono {
    fn advance(&self, _: &CharFormat, _: char) -> f64 {
        7.0
    }
}

/// The same numbers every run (xorshift).
struct Numbers(u64);

impl Numbers {
    fn next(&mut self, below: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % below as u64) as usize
    }

    /// Some characters: of Mac OS Roman, of others, and what a file has a byte of its own for.
    fn text(&mut self, most: usize) -> String {
        const SOME: [&str; 26] = [
            "a",
            "Word ",
            " ",
            "?",
            "??",
            "é",
            "\u{f8ff}",
            "˙",
            "¤",
            "€",
            "→",
            "ł",
            "Şş",
            "Ελληνικά ",
            "Привет",
            "日本",
            "😀",
            "👨\u{200d}👩\u{200d}👧",
            "🇳🇱",
            "e\u{301}",
            "\u{ad}",
            "\t",
            "\u{e010}",
            "ﬁ",
            "\u{10ffff}",
            "α",
        ];
        (0..self.next(most + 1)).map(|_| SOME[self.next(SOME.len())]).collect()
    }

    fn story(&mut self, paragraphs: usize) -> Story {
        let paragraph = |n: &mut Numbers| {
            let mut p = Paragraph::new("", CharFormat::default(), ParaFormat::default());
            for _ in 0..n.next(4) {
                let font = ["Geneva", "Symbol", "Zapf Dingbats", "Times"][n.next(4)].into();
                let format = CharFormat { font, bold: n.next(2) == 0, ..CharFormat::default() };
                let at = p.text().len();
                if n.next(4) == 0 {
                    let leader = ['.', 'é', '→', '€', '😀', 'Ò', 'α'][n.next(7)];
                    p.insert_leader(at, leader, &format);
                } else {
                    let text = n.text(6);
                    if !text.is_empty() {
                        p.insert(at, &text, &format);
                    }
                }
            }
            p
        };
        Story::new((0..paragraphs).map(|_| paragraph(self)).collect())
    }

    fn document(&mut self) -> Document {
        let paragraphs = 1 + self.next(8);
        let mut doc = Document { body: self.story(paragraphs), ..Document::default() };
        for p in &mut doc.body.paragraphs {
            p.keep = self.next(4) == 0;
            p.break_before = [Break::None, Break::Page][self.next(5) / 4];
        }
        (doc.headers, doc.footers) = (vec![self.story(2)], vec![self.story(3)]);
        for (marker, n) in [
            (special::HEADER, self.next(3)),
            (special::FOOTER, self.next(3)),
            (special::FOOTNOTE, self.next(4)),
        ] {
            for _ in 0..n {
                let at = Position::new(self.next(paragraphs), 0);
                doc.body.insert(at, &marker.to_string(), &CharFormat::default());
                let story = self.story(1);
                match marker {
                    special::HEADER => doc.headers.push(story),
                    special::FOOTER => doc.footers.push(story),
                    _ => doc.footnotes.push(story),
                }
            }
        }
        if self.next(3) == 0 {
            let like = Paragraph::new("", CharFormat::default(), ParaFormat::default());
            let mut table = new_table(2, 2, Format(1), 200, &like, &Mono);
            for cell in &mut table.cells {
                cell.story = self.story(2);
            }
            doc.body.paragraphs[0].table_before = Some(Box::new(table));
        }
        for _ in 0..self.next(4) {
            let body = StyleSheet::default().get(1).unwrap().clone();
            let name = format!("{}ş", self.text(3).replace(['\u{ad}', '\t', '\u{e010}'], ""));
            doc.styles.0.push(Some(Style { kind: StyleKind::Paragraph, stored_name: true, name, ..body }));
        }
        if self.next(3) == 0 {
            let font = ["Ελληνικά", "????????", "ヒラギノ"][self.next(3)].into();
            doc.body.paragraphs.push(Paragraph::new(
                "x",
                CharFormat { font, ..CharFormat::default() },
                ParaFormat::default(),
            ));
        }
        doc
    }
}

/// Every character of a document with its font, the leaders, and the names of the styles.
fn told(doc: &Document) -> Vec<String> {
    let mut out = Vec::new();
    let stories = [&doc.body].into_iter().chain(&doc.headers).chain(&doc.footers).chain(&doc.footnotes);
    for story in stories {
        tell(story, &mut out);
    }
    out.extend(doc.styles.0.iter().flatten().map(|s| s.name.clone()));
    out
}

fn tell(story: &Story, out: &mut Vec<String>) {
    for p in &story.paragraphs {
        for cell in p.table_before.iter().flat_map(|t| &t.cells) {
            tell(&cell.story, out);
        }
        let mut at = 0;
        let runs = p.runs().iter().map(|r| {
            at += r.len;
            format!("{} {:?} {:?};", r.format.font, &p.text()[at - r.len..at], r.leader)
        });
        out.push(runs.collect());
    }
}

fn written(doc: &Document) -> Vec<u8> {
    wn_write::write(doc, &Mono)
}

fn of(text: &str) -> Document {
    let band = || vec![Story::header_footer()];
    Document { headers: band(), footers: band(), ..Document::from_text(text, false) }
}

/// Where the record is in a file, and its content.
fn record_in(data: &[u8]) -> std::ops::Range<usize> {
    let at = data.windows(MARK.len()).position(|w| w == MARK).expect("a record");
    // A block of WriteNow 4 has its length in 4 of 16 bytes, one of WriteNow 2.2 in 2.
    if data.starts_with(b"WriteNow") {
        at..at + u32_at(data, at - 16).unwrap() as usize - 16
    } else {
        at..at + usize::from(u16::from_be_bytes([data[at - 2], data[at - 1]]))
    }
}

#[test]
fn every_character_comes_back() {
    let mut numbers = Numbers(0x2545_f491_4f6c_dd1d);
    for round in 0..3000 {
        let doc = numbers.document();
        let data = written(&doc);
        let back = wn::read(&data).unwrap();
        assert_eq!(told(&back), told(&doc), "round {round}");
        assert_eq!(wn::read(&written(&back)).unwrap(), back, "round {round}");
        // WriteNow 2.2 has no tables, styles or fonts of other names.
        let mut plain = doc.clone();
        plain.body.flatten_tables(false);
        plain.styles = StyleSheet::default();
        plain.body.paragraphs.retain(|p| p.text() != "x");
        let old = wn2::write(&plain).unwrap();
        assert_eq!(told(&wn2::read(&old).unwrap()), told(&plain), "round {round}, as WriteNow 2.2");
    }
}

/// WriteNow gets a question mark for each, and in Symbol the letter that shows the sign.
#[test]
fn what_writenow_reads() {
    let mut doc = of("Łódź → 12 €? 😀");
    let symbol = CharFormat { font: "Symbol".into(), ..CharFormat::default() };
    doc.body.insert(Position::new(0, 0), "α→Ł", &symbol);
    let data = written(&doc);
    let has = |text: &[u8]| data.windows(text.len()).any(|w| w == text);
    assert!(has(b"a\xae?\xff") && has(b"?\x97d? ? 12 \xdb? ?\r"));
    // A text that Mac OS Roman has is written as before.
    let plain = written(&of("L\u{f3}d\u{17a}".replace('\u{17a}', "z").as_str()));
    assert!(!plain.windows(MARK.len()).any(|w| w == MARK));
    assert!(!wn2::write(&of("Alpha")).unwrap().windows(MARK.len()).any(|w| w == MARK));
}

/// More characters than fit in one record of a WriteNow 2.2 document, and in one run.
#[test]
fn long_texts() {
    let line = "Ελληνικά ".repeat(700);
    let doc = of(&vec![line; 40].join("\r"));
    let same = |back: Result<Document, wn::ReadError>, doc: &Document| told(&back.unwrap()) == told(doc);
    assert!(same(wn::read(&written(&doc)), &doc));
    let old = wn2::write(&doc).unwrap();
    assert!(same(wn2::read(&old), &doc));
    assert!(old.windows(MARK.len()).filter(|w| *w == MARK).count() > 1);
    let doc = of(&"😀".repeat(60_000));
    assert!(same(wn2::read(&wn2::write(&doc).unwrap()), &doc));
}

/// Two styles whose names WriteNow cannot tell apart.
#[test]
fn names_alike_in_mac_roman() {
    let mut doc = of("");
    for name in ["ł", "ş", "?", "ł"] {
        let body = StyleSheet::default().get(1).unwrap().clone();
        doc.styles.0.push(Some(Style { stored_name: true, name: name.into(), ..body }));
    }
    assert_eq!(told(&wn::read(&written(&doc)).unwrap()), told(&doc));
}

/// Change Case, for letters that a file of WriteNow's cannot have; a unit stays.
#[test]
fn changes_case() {
    use crate::session::Case;
    let changed = |text: &str, case| {
        let mut session = Session::new(Mono);
        session.type_text(text);
        session.key("alt+a").unwrap();
        session.change_case(case);
        session.document().body.text()
    };
    assert_eq!(changed("Łódź, привет, επτά 5 µm ÿ", Case::Upper), "ŁÓDŹ, ПРИВЕТ, ΕΠΤΆ 5 µM Ÿ");
    assert_eq!(changed("ŁÓDŹ, ПРИВЕТ, ΩΡΑ 5 Ω", Case::Lower), "łódź, привет, ωρα 5 Ω");
    // Greek has another small sigma for a word's end.
    assert_eq!(changed("Ο ΣΟΦΟΣ, Σ. ΣΑΣ", Case::Lower), "ο σοφος, σ. σας");
    assert_eq!(changed("łódź żółw", Case::Capitalize), "Łódź Żółw");
}

/// The clipboard for another document goes through the same file.
#[test]
fn clipboard_and_place() {
    let mut session = Session::new(Mono);
    session.type_text("Naar Łódź → 😀");
    let place = session.place();
    let data = wn_write::write_at(&session.document(), &Mono, &place);
    assert_eq!(wn::place(&data), Some(place));
    session.key("alt+a").unwrap();
    session.key("alt+c").unwrap();
    let bytes = session.clipboard().unwrap();
    let mut other = Session::new(Mono);
    assert!(other.set_clipboard(&bytes));
    other.key("alt+v").unwrap();
    assert_eq!(other.document().body.text(), "Naar Łódź → 😀");
    // The place between any two of them.
    let doc = of("a→b😀é€ł\rŞ");
    for (paragraph, p) in doc.body.paragraphs.iter().enumerate() {
        for at in p.text().char_indices().map(|(at, _)| at).chain([p.text().len()]) {
            let selection = crate::navigate::Selection::caret(Position::new(paragraph, at));
            let place = WindowPlace { selection, ..WindowPlace::start(&doc.paper) };
            assert_eq!(wn::place(&wn_write::write_at(&doc, &Mono, &place)), Some(place));
        }
    }
}

/// Whether `got` has the characters of `want`, or what its bytes say.
fn right_or_unknown(got: &Document, want: &Document) -> bool {
    let (got, want) = (told(got), told(want));
    got.len() == want.len()
        && got.iter().zip(&want).all(|(got, want)| {
            got.chars().count() == want.chars().count()
                && got.chars().zip(want.chars()).all(|(g, w)| {
                    g == w || g == mac_roman::decode_byte(mac_roman::encode_char(w).unwrap_or(b'?'))
                })
        })
}

#[test]
fn a_damaged_record_says_nothing_wrong() {
    let mut doc = of("Naar Łódź → Kraków 😀\r12 € \u{2260} ş");
    doc.footnotes = vec![of("ł").body];
    doc.body.insert(Position::new(0, 4), &special::FOOTNOTE.to_string(), &CharFormat::default());
    for data in [written(&doc), wn2::write(&doc).unwrap()] {
        let whole = wn2::read_any(&data).unwrap();
        assert_eq!(told(&whole), told(&wn::read(&written(&doc)).unwrap()));
        let record = record_in(&data);
        for i in record.clone() {
            for value in [0, 0xff, b'?', data[i] ^ 1, data[i] ^ 0x80] {
                let mut bad = data.clone();
                bad[i] = value;
                let read = wn2::read_any(&bad).unwrap();
                assert!(right_or_unknown(&read, &whole), "byte {i}: {read:?}");
                assert!(value == data[i] || told(&read) != told(&whole), "byte {i} did not count");
            }
        }
        // A byte of the text: the characters of that block are not known any more.
        let at = data.windows(4).position(|w| w == b"Naar").unwrap();
        for i in at..at + 20 {
            let mut bad = data.clone();
            bad[i] = b'x';
            let text = wn2::read_any(&bad).unwrap().body.text();
            assert!(
                text.chars().all(|c| mac_roman::encode_char(c).is_some() || special::is_private(c)),
                "{text}"
            );
        }
        for cut in record.clone() {
            let _ = wn2::read_any(&data[..cut]);
        }
    }
}

/// Records with bytes changed, whose checksum was made to fit.
#[test]
fn a_changed_record_that_looks_whole() {
    let mut numbers = Numbers(0x1234_5678_9abc_def1);
    for _ in 0..300 {
        let doc = numbers.document();
        let mut plain = doc.clone();
        plain.body.flatten_tables(false);
        for data in [Some(written(&doc)), wn2::write(&plain)].into_iter().flatten() {
            if !data.windows(MARK.len()).any(|w| w == MARK) {
                continue;
            }
            let record = record_in(&data);
            // The same file without its record: what the bytes say.
            let mut without = data.clone();
            without[record.start] = b'w';
            let without = told(&wn2::read_any(&without).unwrap());
            for _ in 0..20 {
                let mut bad = data.clone();
                for _ in 0..=numbers.next(3) {
                    let at = record.start + HEAD + numbers.next(record.len() - HEAD);
                    bad[at] = match numbers.next(3) {
                        0 => 0,
                        1 => bad[at] ^ 1 << numbers.next(8),
                        _ => numbers.next(256) as u8,
                    };
                }
                let crc = checksum(&bad[record.start + HEAD..record.end]);
                bad[record.start + HEAD - 4..record.start + HEAD].copy_from_slice(&crc.to_be_bytes());
                let read = told(&wn2::read_any(&bad).unwrap());
                assert_eq!(read.len(), without.len());
                for (got, byte) in read.iter().zip(&without) {
                    // Not compared where a leader's character is written out in another way.
                    if got.chars().count() != byte.chars().count() {
                        continue;
                    }
                    let ok = |(g, b): (char, char)| {
                        g == b
                            || !g.is_ascii() && (b == '?' || b == '¤' || mac_roman::encode_char(g).is_none())
                    };
                    assert!(got.chars().zip(byte.chars()).all(ok), "{got} for {byte}");
                }
            }
        }
    }
}

/// Records that are whole and say what no writer would.
#[test]
fn a_hostile_record_does_no_harm() {
    let doc = of("?a?\r????????");
    let sound = written(&of("→a→\r????????"));
    let at = record_in(&sound);
    let read = |parts: &[&[u8]]| {
        let mut content = [&MARK[..], &VERSION.to_be_bytes(), &[0; 4], &parts.concat()].concat();
        let crc = checksum(&content[HEAD..]);
        content[20..24].copy_from_slice(&crc.to_be_bytes());
        let mut data = sound[..at.start].to_vec();
        data[at.start - 16..at.start - 12].copy_from_slice(&(content.len() as u32 + 16).to_be_bytes());
        data.extend(content);
        let root = data.len();
        data.extend(&sound[at.end..]);
        data[0x14..0x18].copy_from_slice(&(root as u32).to_be_bytes());
        wn::read(&data).unwrap().body.text()
    };
    let block = &sound[at.start + HEAD..at.start + HEAD + 12];
    let runs = |n: u32| n.to_be_bytes();
    let run =
        |at: u32, text: &[u8]| [&at.to_be_bytes()[..], &(text.len() as u16).to_be_bytes(), text].concat();
    let bytes = |n: u32| n.to_be_bytes();
    assert_eq!(read(&[block, &runs(1), &run(0, "Ж".as_bytes())]), "Жa?\r????????");
    let nothing = doc.body.text();
    // At a letter; past the end; far past it; not in order; one after another over a letter.
    assert_eq!(read(&[block, &runs(1), &run(1, "Ж".as_bytes())]), nothing);
    assert_eq!(read(&[block, &runs(1), &run(12, "ЖЖ".as_bytes())]), nothing);
    assert_eq!(read(&[block, &runs(1), &run(u32::MAX, "ЖЖ".as_bytes())]), nothing);
    assert_eq!(read(&[block, &runs(2), &run(2, "Ж".as_bytes()), &run(0, "Ж".as_bytes())]), nothing);
    assert_eq!(read(&[block, &runs(2), &run(0, "Ж".as_bytes()), &run(0, "Ш".as_bytes())]), nothing);
    assert_eq!(read(&[block, &runs(1), &run(0, "ЖЖЖ".as_bytes())]), "ЖaЖ\r????????");
    // A marker, a field, a paragraph's end, a letter that has a byte, no UTF-8.
    for text in ["\u{e000}", "\u{e003}", "\u{e010}", "\r", "\n", "x", "é"] {
        assert_eq!(read(&[block, &runs(1), &run(0, text.as_bytes())]), nothing, "{text:?}");
    }
    assert_eq!(read(&[block, &runs(1), &run(0, &[0xff, 0xfe])]), nothing);
    // Counts that are not true.
    assert_eq!(read(&[block, &runs(u32::MAX), &run(0, "Ж".as_bytes())]), nothing);
    assert_eq!(read(&[block]), nothing);
    assert_eq!(read(&[&bytes(0x30), &bytes(u32::MAX), &bytes(0), &runs(0)]), nothing);
    // The same block twice, the second time with others.
    let twice = read(&[block, &runs(1), &run(0, "Ж".as_bytes()), block, &runs(1), &run(0, "Ш".as_bytes())]);
    assert_eq!(twice, "Жa?\r????????");
    // A great many.
    let many = [block, &runs(0)].concat().repeat(100_000);
    assert_eq!(read(&[&many]), nothing);
}

/// A file as WriteNow leaves it that has saved another main text in it: blocks after the old root, and a
/// new root that names the old one (spec/file-format.md, "Container").
fn saved_later(data: &[u8], change: impl Fn(&[u8]) -> Vec<u8>) -> Vec<u8> {
    let long = |at: usize| u32_at(data, at).unwrap() as usize;
    let old = long(0x14);
    let mut out = data[..old + long(old)].to_vec();
    let mut root = data[old..old + long(old)].to_vec();
    let mut add = |kind: u16, content: &[u8]| {
        let at = out.len() as u32;
        out.extend((content.len() as u32 + 16).to_be_bytes());
        out.extend([0; 8]);
        out.extend(kind.to_be_bytes());
        out.extend([0; 2]);
        out.extend(content);
        at.to_be_bytes()
    };
    // The main text's index, the styles and the fonts have blocks anew.
    let index = long(old + 16 + 0x14 + 4);
    let mut entries = data[index + 16..index + long(index)].to_vec();
    let text = u32_at(&entries, 4).unwrap() as usize;
    let text = change(&data[text + 16..text + long(text)]);
    entries[4..8].copy_from_slice(&add(kind::TEXT, &text));
    root[16 + 0x18..16 + 0x1c].copy_from_slice(&add(kind::INDEX, &entries));
    for (slot, kind) in [(6, kind::STYLES), (7, kind::FONTS)] {
        let entry = 16 + 0x14 + 12 * slot + 4;
        let at = u32_at(&root, entry).unwrap() as usize;
        root[entry..entry + 4].copy_from_slice(&add(kind, &data[at + 16..at + long(at)]));
    }
    root[16 + 4..16 + 8].copy_from_slice(&(old as u32).to_be_bytes());
    let now = add(kind::ROOT, &root[16..]);
    out[0x14..0x18].copy_from_slice(&now);
    out
}

#[test]
fn a_file_changed_later() {
    let mut doc =
        of("A line about Łódź.\rTo → here, and on\r→ ł\rTo ← here, and on\rIs this so?\rIt costs 12 € now");
    doc.styles.0.push(Some(Style {
        stored_name: true,
        name: "Kop → 1".into(),
        ..doc.styles.get(1).unwrap().clone()
    }));
    doc.footers = vec![of("→").body];
    doc.headers = vec![of("Ş").body];
    let data = written(&doc);
    let text = |data: &[u8]| wn::read(data).unwrap().body.text();
    // Saved again without a change to what is in it: what is short, or like another, is not known.
    let same = saved_later(&data, <[u8]>::to_vec);
    let known =
        "A line about Łódź.\rTo ? here, and on\r? ?\rTo ? here, and on\rIs this so?\rIt costs 12 € now";
    assert_eq!(text(&same), known);
    // Another line before it, one gone, a word more in a third.
    let other = saved_later(&data, |t| {
        let t = [b"Is this so?\rNew?\r", t].concat();
        let t: Vec<&[u8]> = t.split_inclusive(|&b| b == b'\r').collect();
        [t[0], t[1], t[2], t[5], b"It really costs 12 \xdb now\r", t[7]].concat()
    });
    assert_eq!(
        text(&other),
        "Is this so?\rNew?\rA line about Łódź.\rTo ? here, and on\rIt really costs 12 ¤ now\rIt costs 12 € now"
    );
    for data in [&same, &other] {
        let now = wn::read(data).unwrap();
        // What it did not write again is as it was, and so are the names.
        assert_eq!((now.headers[0].text(), now.footers[0].text()), ("Ş".into(), "→".into()));
        assert_eq!(now.styles.0.last().unwrap().as_ref().unwrap().name, "Kop → 1");
        // The document as it was before is all there (Revert to Backup).
        assert_eq!(told(&wn::backup(data).unwrap().0), told(&wn::read(&written(&doc)).unwrap()));
        assert_eq!(text(&written(&now)), now.body.text());
    }
}

/// UC1: what is left of a document with such characters after WriteNow has had it. `run` is "" or "2".
#[test]
fn lab_after_writenow() {
    let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
    let file = |name: &str| std::fs::read(format!("{lab}/docs/UC1/{name}")).unwrap();
    // The main text with its cells, the last header, the footnote and the last style's name.
    let all = |name: &str| {
        let doc = wn2::read_any(&file(name)).unwrap();
        let mut lines: Vec<String> = Vec::new();
        for p in &doc.body.paragraphs {
            let cells = p.table_before.iter().flat_map(|t| &t.cells).map(|c| c.story.text());
            lines.extend(cells.filter(|text| !text.is_empty()));
            lines.push(p.text().replace(special::is_private, ""));
        }
        let others =
            [doc.headers.last().unwrap().text(), doc.footnotes[0].text().replace(special::is_private, "")];
        lines.extend(others.map(|text| text.trim_start().to_owned()));
        lines.push(doc.styles.0.last().unwrap().as_ref().unwrap().name.clone());
        lines
    };
    let whole = [
        "Naar Łódź → Kraków, 12 € 😀",
        "Second line Ω≠ω, a note",
        "Third ? line",
        "Styled",
        "Cell → one",
        "Ş",
        "The end, → and a full line of text",
        "Kop ← ş",
        "łapka 👨\u{200d}👩\u{200d}👧 żółw",
        "Kop → Ж",
    ];
    // Changed there: a paragraph typed in, and a short one in the same block of the file.
    let with = |changes: &[(usize, &str)]| {
        let mut lines = whole.map(str::to_owned);
        changes.iter().for_each(|&(i, text)| lines[i] = text.to_owned());
        lines
    };
    let end = [(5, "?"), (6, "The end, ? and a full line of text Tail")];
    let start = (0, "Head Naar ?ód? ? Kraków, 12 ¤ ?");
    for run in ["", "2"] {
        for (name, changes) in [
            ("look", &[][..]),
            ("insert", &[]),
            ("merge", &[]),
            ("edit", &end),
            ("compact", &end),
            ("start", &[start]),
            ("again", &[(0, "Naar ?ód? ? Kraków, 12 ¤ ?Head "), end[0], end[1]]),
            ("saveas", &end),
            ("revert", &[]),
            // All of the text written anew, with another font.
            ("font", &end[..1]),
            ("header", &[(7, "Kop ? ?Band ")]),
        ] {
            assert_eq!(all(&format!("{name}{run}.closed")), with(changes), "{name}{run}");
        }
    }
}
