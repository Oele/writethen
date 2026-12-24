use super::*;

/// Every character is half as wide as it is high, in whole pixels.
struct Even;

impl Metrics for Even {
    fn advance(&self, format: &CharFormat, _: char) -> f64 {
        f64::from(format.size / 2)
    }
}

/// A paragraph for a file: its height's sign, its status byte and its data.
type Part = (i16, u8, Vec<u8>);

/// Left and right margin, alignment, spacing, first line and tabs, in dots.
fn ruler(left: i16, right: i16, alignment: u8, spacing: u16, first: i16, tabs: &[i16]) -> Part {
    let mut data = [left.to_be_bytes(), right.to_be_bytes()].concat();
    data.extend([alignment, tabs.len() as u8]);
    data.extend(spacing.to_be_bytes());
    data.extend(first.to_be_bytes());
    data.extend((0..10).flat_map(|k| tabs.get(k).copied().unwrap_or(0).to_be_bytes()));
    data.extend([0; 4]);
    (0, 0, data)
}

fn plain() -> Part {
    ruler(10, 480, 0, 0, 10, &[])
}

/// A text in runs of a size, a style and a font.
fn styled(pieces: &[(&[u8], u8, u8, u16)]) -> Part {
    let text = pieces.iter().map(|p| p.0).collect::<Vec<_>>().concat();
    let mut data = (text.len() as u16).to_be_bytes().to_vec();
    data.extend(&text);
    data.resize(data.len().next_multiple_of(2), 0);
    data.extend((6 * pieces.len() as u16).to_be_bytes());
    let mut at = 0u16;
    for (text, size, style, font) in pieces {
        data.extend(at.to_be_bytes());
        data.extend([*size, *style]);
        data.extend(font.to_be_bytes());
        at += text.len() as u16;
    }
    (16, 0, data)
}

fn text(s: &[u8]) -> Part {
    styled(&[(s, 12, 0, 3)])
}

/// The same with half a byte for the common letters.
fn packed(s: &[u8]) -> Part {
    let mut halves = Vec::new();
    for &b in s {
        match file::LETTERS.iter().position(|&l| l == b) {
            Some(n) => halves.push(n as u8),
            None => halves.extend([15, b >> 4, b & 15]),
        }
    }
    halves.resize(halves.len().next_multiple_of(2), 0);
    let mut data = (s.len() as u16).to_be_bytes().to_vec();
    data.extend(halves.chunks(2).map(|h| h[0] << 4 | h[1]));
    data.resize(data.len().next_multiple_of(2), 0);
    data.extend([0, 6, 0, 0, 12, 0, 0, 3]);
    (16, 8, data)
}

/// Top, left, bottom, right.
fn picture(rect: [i16; 4]) -> Part {
    let mut data: Vec<u8> = rect.iter().flat_map(|n| n.to_be_bytes()).collect();
    data.extend([0, 13, 0, 0, 0, 0, 0, 10, 0, 10, 0x11, 1, 0xff, 0]);
    (rect[0] - rect[2], 0, data)
}

fn page_break() -> Part {
    let mut data = vec![0; 8];
    data.extend(b"\0\x0dMAGICPIC\x11\x01\xff");
    (-100, 0, data)
}

/// What a test file says beside its paragraphs.
struct Made {
    main: Vec<Part>,
    header: Vec<Part>,
    footer: Vec<Part>,
    shown: bool,
    title_page: bool,
    first_page: i16,
    /// The page number's, the date's and the time's icons in the header, and whether the ruler counts in
    /// how far down they are.
    icons: [[i16; 2]; 3],
    with_ruler: bool,
    /// The printer's dots per inch across, and the paper around what it reaches.
    across: i16,
    paper: [i16; 4],
}

impl Default for Made {
    fn default() -> Self {
        Made {
            main: vec![plain(), text(b"")],
            header: vec![plain(), text(b"")],
            footer: vec![plain(), text(b"")],
            shown: true,
            title_page: false,
            first_page: 1,
            icons: [[-14, 30], [-14, 236], [-14, 442]],
            with_ruler: false,
            across: 80,
            paper: [-36, -20, 756, 660],
        }
    }
}

impl Made {
    fn record(&self) -> Vec<u8> {
        let [top, left, bottom, right] = self.paper;
        let words = [3, 0, 72, self.across, 0, 0, bottom.min(752), right + left, top, left, bottom, right];
        let mut record: Vec<u8> = words.iter().flat_map(|n: &i16| n.to_be_bytes()).collect();
        record.resize(120, 0);
        record
    }

    fn icon_words(&self, of_header: bool) -> Vec<u8> {
        let none = Made::default().icons;
        let icons = if of_header { self.icons } else { none };
        icons.iter().flatten().flat_map(|n| n.to_be_bytes()).collect()
    }

    /// The file as version 6 has it.
    fn file(&self) -> Vec<u8> {
        let mut data: Vec<u8> = [6, self.main.len(), self.header.len(), self.footer.len()]
            .iter()
            .flat_map(|&n| (n as u16).to_be_bytes())
            .collect();
        let shown = if self.shown { 255 } else { 0 };
        data.extend([u8::from(self.title_page), 0, 0, shown, shown, 0, 0, 0]);
        data.extend(self.first_page.to_be_bytes());
        data.resize(40, 0);
        data.extend(self.record());
        data.resize(298, 0);
        for (at, parts) in [(160, &self.footer), (206, &self.header), (252, &self.main)] {
            let (mut entries, mut top) = (Vec::new(), 0i16);
            for (height, status, body) in parts {
                entries.extend([height.to_be_bytes(), top.to_be_bytes(), [0; 2], [0; 2]].concat());
                entries.extend((u32::from(*status) << 24 | data.len() as u32).to_be_bytes());
                entries.extend((body.len() as u16).to_be_bytes());
                entries.extend([0; 2]);
                data.extend(body);
                data.resize(data.len().next_multiple_of(2), 0);
                top += height.abs();
            }
            let info = (data.len() as u32).to_be_bytes();
            data[at + 12..at + 16].copy_from_slice(&info);
            data[at + 24..at + 36].copy_from_slice(&self.icon_words(at == 206));
            data[at + 41] = if self.with_ruler { 0 } else { 255 };
            data.extend(entries);
        }
        data
    }

    /// The same as version 3, whose text is never packed.
    fn old_file(&self) -> Vec<u8> {
        let windows = [&self.main, &self.header, &self.footer];
        let entries = windows.iter().map(|w| 8 * w.len()).sum::<usize>();
        let mut data: Vec<u8> = [3, 242 + entries, self.main.len(), self.header.len(), self.footer.len()]
            .iter()
            .flat_map(|&n| (n as u16).to_be_bytes())
            .collect();
        let shown = if self.shown { 255 } else { 0 };
        data.extend([u8::from(self.title_page), 0, 0, shown, shown, 0, 0, 0]);
        data.extend(self.first_page.to_be_bytes());
        data.extend(self.record());
        for of_header in [false, true, false] {
            data.extend([0; 12]);
            data.extend(self.icon_words(of_header));
            data.extend([0; 10]);
        }
        let mut paragraphs = Vec::new();
        for parts in windows {
            let mut top = 0i16;
            for (height, _, body) in parts {
                data.extend([height.to_be_bytes(), top.to_be_bytes(), [0; 2], [0; 2]].concat());
                top += height.abs();
                let kind = if *height == 0 { 0u16 } else { u16::from(*height < 0) + 1 };
                paragraphs.extend(kind.to_be_bytes());
                paragraphs.extend((body.len().next_multiple_of(2) as u16).to_be_bytes());
                paragraphs.extend(body);
                paragraphs.resize(paragraphs.len().next_multiple_of(2), 0);
            }
        }
        data.extend(paragraphs);
        data
    }

    fn opened(&self) -> Document {
        let doc = read(&self.file(), &Even).expect("MacWrite");
        // The older version says the same.
        if self.windows().all(|p| p.1 == 0) && !self.with_ruler {
            assert_eq!(read(&self.old_file(), &Even).as_ref(), Some(&doc));
        }
        doc
    }

    fn windows(&self) -> impl Iterator<Item = &Part> {
        self.main.iter().chain(&self.header).chain(&self.footer)
    }
}

/// The document of a file with this main text.
fn main_text(main: Vec<Part>) -> Document {
    Made { main, ..Made::default() }.opened()
}

/// Its text without the markers for the header and the footer.
fn words(story: &Story) -> String {
    story.text().replace([special::HEADER, special::FOOTER], "").replace('\r', "\n")
}

#[test]
fn what_is_macwrite() {
    let file = Made::default().file();
    assert!(is_macwrite(&file) && is_macwrite(&Made::default().old_file()));
    assert!(!is_macwrite(b"") && !is_macwrite(&[0, 6]) && !is_macwrite(&[0; 400]));
    assert!(!is_macwrite(b"\0\x06 and then a text, which is longer than a MacWrite document's start"));
    assert!(read(b"text", &Even).is_none());
    // MacWrite II's number.
    let mut other = file.clone();
    other[1] = 0x2e;
    assert!(!is_macwrite(&other));
    assert_eq!(words(&read(&file, &Even).unwrap().body), "");
}

#[test]
fn characters() {
    let doc = main_text(vec![plain(), text(b"caf\x8e \xd2q\xd3\tx\r"), text(b"a\0b\n\r"), text(b"end")]);
    assert_eq!(words(&doc.body), "café “q”\tx\nab\nend");
    let doc = main_text(vec![plain(), packed(b"The caf\x8e, and the rest: odd\r"), packed(b"even")]);
    assert_eq!(words(&doc.body), "The café, and the rest: odd\neven");
    // Carriage returns within a text part it, and one at the very end does not begin another.
    let doc = main_text(vec![plain(), text(b"a\r\rb\r"), text(b"c\r")]);
    assert_eq!(words(&doc.body), "a\n\nb\nc");
}

#[test]
fn looks() {
    type Has = fn(&CharFormat) -> bool;
    let styles: [(u8, Has); 8] = [
        (0, |f| *f == CharFormat::default()),
        (1, |f| f.bold),
        (2, |f| f.italic),
        (4, |f| f.underline == Underline::Single),
        (8, |f| f.outline),
        (16, |f| f.shadow),
        (32, |f| f.vertical == VerticalPosition::Superscript(3)),
        (64, |f| f.vertical == VerticalPosition::Subscript(3)),
    ];
    for (style, has) in styles {
        let doc = main_text(vec![plain(), styled(&[(b"a", 12, style, 3), (b"b", 12, 0, 3)])]);
        let p = &doc.body.paragraphs[0];
        let at = p.text().find('a').unwrap();
        assert!(has(p.format_after(at)), "{style}");
        assert_eq!(p.format_at(p.text().len()), &CharFormat::default(), "{style}");
        for (other, has) in &styles[1..] {
            assert_eq!(has(p.format_after(at)), *other == style, "{style} {other}");
        }
    }
    let look = |size, font| {
        let doc = main_text(vec![plain(), styled(&[(b"a", size, 0, font)])]);
        let f = doc.body.paragraphs[0].format_at(9);
        (f.font.clone(), f.size)
    };
    for (font, name) in [(0, "Chicago"), (2, "New York"), (20, "Times"), (22, "Courier"), (4711, "Geneva")] {
        assert_eq!(look(14, font), (name.to_owned(), 14));
    }
    // Sizes no text can have.
    assert_eq!([0, 1, 127, 128, 255].map(|size| look(size, 3).1), [12, 4, 127, 12, 12]);
}

#[test]
fn an_empty_line_keeps_its_look() {
    let doc = main_text(vec![
        plain(),
        styled(&[(b"\r", 24, 1, 20)]),
        styled(&[(b"a\r", 12, 0, 3), (b"", 18, 0, 3)]),
    ]);
    let first = &doc.body.paragraphs[0];
    assert_eq!(first.mark.as_ref().map(|f| (f.size, f.bold)), Some((24, true)));
}

#[test]
fn rulers() {
    let format = |r: Part, across| {
        let doc = Made { main: vec![r, text(b"a")], across, ..Made::default() }.opened();
        doc.body.paragraphs[0].format.clone()
    };
    // An inch from the paper's edge, and 80 or 72 dots to an inch.
    let f = format(ruler(80, 400, 0, 0, 40, &[160, -240]), 80);
    let twips = |f: &ParaFormat| [f.left_margin.0, f.first_line.0, f.right_margin.0];
    assert_eq!(twips(&f), [2880, 2160, 12240 - 1440 - 7200]);
    let tab = |position, kind| Tab { position: Twips(position), kind };
    assert_eq!(f.tabs, [tab(4320, TabKind::Left), tab(5760, TabKind::Decimal)]);
    assert_eq!(f.line_spacing, LineSpacing::Flexible(Twips::points(12)));
    let f = format(ruler(-36, 504, 0, 0, 0, &[72, 72, 36]), 72);
    // 680 dots of 72 to the inch are wider than Letter.
    assert_eq!(twips(&f), [720, 1440, 680 * 20 - 1440 - 504 * 20]);
    assert_eq!(f.tabs, [tab(2160, TabKind::Left), tab(2880, TabKind::Left)]);
    for (code, alignment) in [
        (0, Alignment::Left),
        (1, Alignment::Center),
        (2, Alignment::Right),
        (3, Alignment::Justify),
        (9, Alignment::Left),
    ] {
        assert_eq!(format(ruler(0, 480, code, 0, 0, &[]), 80).alignment, alignment);
    }
    // One line is as high as its letters, and one and a half and two as many times that: 15 points for
    // these. Six lines to an inch are that whatever the letters.
    let flexible = |n| LineSpacing::Flexible(Twips::points(n));
    let fixed = |n| LineSpacing::Fixed(Twips::points(n));
    for (code, spacing) in [
        (1, flexible(23)),
        (2, flexible(30)),
        (3, flexible(1)),
        (0x8000, fixed(12)),
        (0x8001, fixed(18)),
        (0x8002, fixed(24)),
        (0x8010, flexible(1)),
    ] {
        assert_eq!(format(ruler(0, 480, 0, code, 0, &[]), 80).line_spacing, spacing, "{code:#x}");
    }
}

#[test]
fn a_paragraphs_own_alignment() {
    let own = |code: u8| (16, code, text(b"a\r").2);
    let doc = main_text(vec![ruler(0, 480, 1, 0, 0, &[]), own(0x42), own(2), own(0x40), own(0x43)]);
    let alignments: Vec<_> = doc.body.paragraphs.iter().map(|p| p.format.alignment).collect();
    assert_eq!(alignments, [Alignment::Right, Alignment::Center, Alignment::Left, Alignment::Justify]);
}

#[test]
fn page_breaks() {
    let doc = main_text(vec![
        plain(),
        text(b"one\r"),
        page_break(),
        ruler(80, 480, 0, 0, 80, &[]),
        text(b"two\r"),
        page_break(),
        page_break(),
        text(b"four"),
        page_break(),
    ]);
    assert_eq!(words(&doc.body), "one\ntwo\n\nfour\n");
    let breaks: Vec<_> = doc.body.paragraphs.iter().map(|p| p.break_before == Break::Page).collect();
    assert_eq!(breaks, [false, true, true, true, true]);
    assert_eq!(doc.body.paragraphs[1].format.left_margin, Twips(2880));
    let doc = main_text(vec![plain(), page_break(), text(b"two")]);
    assert_eq!(words(&doc.body), "\ntwo");
    // An empty page's line is as high as another of its ruler.
    let doc = main_text(vec![ruler(18, 450, 0, 1, 18, &[]), page_break(), text(b"two")]);
    assert_eq!(doc.body.paragraphs[0].format, doc.body.paragraphs[1].format);
}

#[test]
fn pictures() {
    let mut nothing = picture([136, 40, 156, 240]);
    nothing.2.truncate(8);
    let doc = main_text(vec![
        ruler(10, 470, 1, 0, 10, &[]),
        text(b"a\r"),
        // In the middle, as the ruler has it, and elsewhere.
        picture([16, 190, 76, 290]),
        picture([76, 40, 136, 240]),
        // Nothing to see.
        nothing,
        text(b"b"),
    ]);
    assert_eq!(doc.body.paragraphs.len(), 5);
    let of = |n: usize| {
        let p = &doc.body.paragraphs[n];
        let size = p.graphic_at(0).map(|g| (g.width(), g.ascent(), g.pict().len()));
        (size, p.keep, p.format.alignment, p.format.first_line)
    };
    let inches = |n: i32| Twips(1440 + n * 18);
    assert_eq!(of(1), (Some((100.0, 60.0, 14)), true, Alignment::Center, inches(10)));
    assert_eq!(of(2), (Some((200.0, 60.0, 14)), true, Alignment::Left, inches(40)));
    assert_eq!(of(3), (None, false, Alignment::Center, inches(10)));
}

#[test]
fn headers_and_footers() {
    let head = vec![ruler(0, 480, 1, 0, 0, &[]), text(b"Head\r"), text(b"two")];
    let made =
        |shown| Made { header: head.clone(), footer: vec![plain(), text(b"Foot")], shown, ..Made::default() };
    let doc = made(true).opened();
    assert_eq!(doc.body.text(), "\u{e001}\u{e002}");
    // An ImageWriter leaves half an inch above the page and next to nothing below it.
    assert_eq!((doc.headers.len(), doc.footers.len()), (2, 2));
    assert_eq!((words(&doc.headers[1]), words(&doc.footers[1])), ("\n\nHead\ntwo".into(), "Foot".into()));
    assert_eq!(doc.headers[1].paragraphs[0].format.line_spacing, LineSpacing::Fixed(Twips::points(16)));
    assert_eq!((doc.paper.header, doc.paper.footer), (Twips::points(2 * 16 + 2 * 15 + 1), Twips::points(16)));
    // Taken out, their text stays in the file and is nowhere in the document.
    let doc = made(false).opened();
    assert_eq!((doc.body.text(), doc.headers.len(), doc.footers.len()), (String::new(), 1, 1));
    // Empty ones, which every document has.
    let doc = Made::default().opened();
    assert_eq!((words(&doc.headers[1]), words(&doc.footers[1])), ("\n".into(), String::new()));
    // A LaserWriter leaves as much on both sides.
    let paper = [-31, -30, 761 + 22, 582];
    let doc = Made { footer: vec![plain(), text(b"Foot")], across: 72, paper, ..Made::default() }.opened();
    assert_eq!(words(&doc.footers[1]), "Foot\n\n");
}

#[test]
fn title_pages() {
    let made = |main| {
        let (header, footer) = (vec![plain(), text(b"Head")], vec![plain(), text(b"Foot")]);
        Made { main, header, footer, title_page: true, ..Made::default() }.opened()
    };
    let doc =
        made(vec![plain(), text(b"title\r"), page_break(), text(b"two\r"), page_break(), text(b"three")]);
    assert_eq!(doc.body.text(), "title\r\u{e001}\u{e002}two\rthree");
    assert_eq!((words(&doc.headers[0]).trim(), words(&doc.headers[1]).trim()), ("", "Head"));
    // With no second page to begin on they are not lost.
    let doc = made(vec![plain(), text(b"title")]);
    assert_eq!(doc.body.text(), "\u{e001}\u{e002}title");
    assert_eq!(words(&doc.headers[1]).trim(), "Head");
}

#[test]
fn icons() {
    let header = |header: Vec<Part>, icons| {
        let doc = Made { header, icons, ..Made::default() }.opened();
        let last = doc.headers[1].paragraphs.last().unwrap();
        let text = last.text().replace(special::PAGE_NUMBER, "#").replace(special::DATE, "D");
        (text.replace(special::TIME, "T"), last.format.tabs.clone())
    };
    let nowhere = [-14, 0];
    let only = |at| [at, nowhere, nowhere];
    // Letters of 12 points are 6 wide: between the words, after the last, and not within one.
    let line = || vec![plain(), text(b"Page     of 9")];
    assert_eq!(header(line(), only([0, 10 + 6 * 7])).0, "Page   # of 9");
    assert_eq!(header(line(), only([0, 10 + 6 * 13])).0, "Page     of 9 #");
    assert_eq!(header(line(), only([0, 10 + 6 * 2])).0, "Page #   of 9");
    // Alone in the middle, and all three; a tab stop keeps each in its place.
    let tab = |inches: f64, kind| Tab { position: Twips((inches * 1440.0) as i32), kind };
    let alone = || vec![plain(), text(b"")];
    assert_eq!(header(alone(), only([2, 240])), ("\t#".into(), vec![tab(4.0, TabKind::Left)]));
    let (text_of, tabs) = header(alone(), [[2, 470], [2, 12], [2, 240]]);
    assert_eq!(text_of, "D\tT\t#");
    assert_eq!(tabs, [tab(4.0, TabKind::Left), tab(7.0, TabKind::Right)]);
    // Past a tab stop that is there already.
    let stops = vec![ruler(10, 480, 0, 0, 10, &[80, 160]), text(b"a")];
    assert_eq!(header(stops, only([0, 240])).0, "a\t\t\t#");
    // In the room that a tab leaves it has a stop of its own, and at the tab's end none.
    let page = || vec![ruler(10, 480, 0, 0, 10, &[360]), text(b"a\tpage")];
    assert_eq!(header(page(), only([0, 240])).0, "a\t#\tpage");
    assert_eq!(header(page(), only([0, 360 + 6 * 5])).0, "a\tpage #");
    // A centred line stays one.
    let centred = vec![ruler(0, 480, 1, 0, 0, &[]), text(b"- -")];
    assert_eq!(header(centred, only([0, 240])).0, "- # -");
    // In the second of three lines, also where the ruler's height counts.
    let three = || vec![plain(), text(b"one\r"), text(b"two\r"), text(b"three")];
    for with_ruler in [false, true] {
        let icons = only([17 + if with_ruler { 48 } else { 0 }, 60]);
        let doc = Made { header: three(), icons, with_ruler, ..Made::default() }.opened();
        assert_eq!(words(&doc.headers[1]).trim_start(), format!("one\ntwo\t{}\nthree", special::PAGE_NUMBER));
    }
}

#[test]
fn the_page() {
    let doc = Made { first_page: 5, ..Made::default() }.opened();
    assert_eq!(
        (doc.numbering.first_page, doc.paper.width, doc.paper.height),
        (5, Twips(12240), Twips(15840))
    );
    // Turned, and A4.
    let doc = Made { across: 72, paper: [-18, -20, 594, 772], ..Made::default() }.opened();
    assert_eq!((doc.paper.width, doc.paper.height), (Twips(15840), Twips(12240)));
    let doc = Made { paper: [-18, -20, 824, 641], ..Made::default() }.opened();
    assert_eq!((doc.paper.width, doc.paper.height), (Twips::points(595), Twips::points(842)));
    // Without a record, as some programs leave it.
    let doc = Made { across: 0, paper: [0; 4], ..Made::default() }.opened();
    assert_eq!((doc.paper.width, doc.paper.height), (Paper::LETTER.width, Paper::LETTER.height));
}

/// MW3 insert: the text keeps its looks and rulers, also where they are what the file's text starts with.
#[test]
fn put_in_another_document() {
    let main = vec![ruler(18, 450, 1, 0, 36, &[72]), styled(&[(b"One\r", 18, 1, 20)]), text(b"Two")];
    let file = Made { main, shown: false, ..Made::default() }.file();
    let here = read(&file, &Even).unwrap();
    let mut session = crate::session::Session::new(&Even);
    session.type_text("Alpha\rbravo");
    session.insert_document(read_to_insert(&file, &Even).unwrap());
    let there = session.document();
    let texts: Vec<&str> = there.body.paragraphs.iter().map(|p| p.text()).collect();
    assert_eq!(texts, ["Alpha", "bravoOne", "Two"]);
    assert_eq!(there.body.paragraphs[1].format_at(6), here.body.paragraphs[0].format_at(0));
    assert_eq!(there.body.paragraphs[1].format, ParaFormat::default());
    assert_eq!(there.body.paragraphs[2].format, here.body.paragraphs[1].format);
}

#[test]
fn styles() {
    let doc = main_text(vec![ruler(80, 480, 0, 0, 40, &[160]), styled(&[(b"a", 14, 1, 20)])]);
    let body = doc.styles.get(style::BODY).unwrap();
    assert_eq!((body.chars.font.as_str(), body.chars.size, body.chars.bold), ("Times", 14, false));
    assert_eq!(body.para.as_ref().unwrap().left_margin, Twips(2880));
    let header = doc.styles.get(style::HEADER).unwrap();
    assert_eq!((header.chars.size, header.para.as_ref().unwrap().alignment), (14, Alignment::Center));
}

fn whole() -> Made {
    Made {
        main: vec![
            plain(),
            styled(&[(b"One ", 12, 0, 3), (b"two", 24, 1, 20), (b" three\r", 9, 32, 2)]),
            picture([0, 100, 60, 300]),
            packed(b"The rest of it: x\r"),
            page_break(),
            ruler(80, 400, 1, 1, 40, &[160, -240]),
            text(b"a\tb\t1.5\r\rc"),
        ],
        header: vec![plain(), text(b"Page  of 9\r"), text(b"two")],
        icons: [[0, 40], [16, 200], [-14, 0]],
        title_page: true,
        ..Made::default()
    }
}

/// A document comes back from the WriteNow document it is saved as.
fn can_be_kept(doc: &Document, metrics: &dyn Metrics, name: &str) {
    let back = crate::wn::read(&crate::wn_write::write(doc, metrics)).expect("a document");
    for (ours, theirs) in doc.body.paragraphs.iter().zip(&back.body.paragraphs) {
        assert_eq!(ours, theirs, "{name}");
    }
    let bands = |doc: &Document| {
        // Those that a document does not name are for both pages.
        let both = [&doc.header_pages, &doc.footer_pages].iter().all(|p| p.iter().all(|p| *p == Pages::Both));
        (doc.headers.clone(), doc.footers.clone(), both)
    };
    assert_eq!(doc.body.paragraphs.len(), back.body.paragraphs.len(), "{name}");
    assert_eq!(bands(doc), bands(&back), "{name}");
    assert_eq!((&doc.paper, &doc.numbering), (&back.paper, &back.numbering), "{name}");
    assert_eq!(doc.styles, back.styles, "{name}");
}

#[test]
fn damaged_files() {
    let watch = crate::watch::Watch::of_test();
    for file in [
        whole().file(),
        Made { main: whole().main.into_iter().filter(|p| p.1 == 0).collect(), ..whole() }.old_file(),
    ] {
        for cut in 0..file.len() {
            watch.on(format!("cut at {cut}"));
            let _ = read(&file[..cut], &Even);
        }
        // Every byte changed in a few ways: some document that can be kept or none, never a panic.
        for i in 0..file.len() {
            for value in [0, 0xff, 0x7f, 0x80, file[i] ^ 0x80, file[i] ^ 1] {
                let mut bad = file.clone();
                bad[i] = value;
                watch.on(format!("byte {i} made {value:#x}"));
                if let Some(doc) = read(&bad, &Even) {
                    can_be_kept(&doc, &Even, &format!("byte {i} made {value:#x}"));
                }
            }
        }
    }
    watch.on("entries that all lead to one text".to_owned());
    // Entries that all lead to one long text do not fill the memory.
    let mut bomb = Made { main: vec![text(&[b'\r'; 60_000]); 2], ..Made::default() }.file();
    let info = u32::from_be_bytes(bomb[264..268].try_into().unwrap()) as usize;
    let entry: [u8; 16] = bomb[info..info + 16].try_into().unwrap();
    let at = (bomb.len() as u32).to_be_bytes();
    bomb[264..268].copy_from_slice(&at);
    bomb[2..4].copy_from_slice(&60_000u16.to_be_bytes());
    bomb.extend(entry.repeat(60_000));
    let doc = read(&bomb, &Even).unwrap();
    assert!(doc.body.paragraphs.len() <= bomb.len());
}

/// The first line in which these differ, from there on.
fn differ(ours: &[String], theirs: &[String]) -> Option<String> {
    let line = |lines: &[String], k: usize| lines.get(k).cloned().unwrap_or_default();
    let k = (0..ours.len().max(theirs.len())).find(|&k| ours.get(k) != theirs.get(k))?;
    let (a, b) = (line(ours, k), line(theirs, k));
    let same = a.chars().zip(b.chars()).take_while(|(a, b)| a == b).count().saturating_sub(30);
    let from = |s: &str| s.chars().skip(same).take(300).collect::<String>();
    Some(format!("line {k} of {} and {}\n  {}\n  {}", ours.len(), theirs.len(), from(&a), from(&b)))
}

/// A text without a carriage return goes on in the next one (MW2 nocr), and so WriteThen parts a long one.
#[test]
fn texts_without_a_carriage_return() {
    let long = format!("{}end", "long words ".repeat(6000));
    let mut doc = Document::from_text(&format!("{long}\nnext"), false);
    let bold = CharFormat { bold: true, ..CharFormat::default() };
    doc.body.insert(Position::new(0, 40_000), "BOLD", &bold);
    let back = written_and_read(&doc);
    assert_eq!(back.body.paragraphs.len(), 2);
    assert_eq!(words(&back.body), words(&doc.body));
    let looks = |doc: &Document| {
        doc.body.paragraphs[0].runs().iter().map(|r| (r.len, r.format.bold)).collect::<Vec<_>>()
    };
    assert_eq!(looks(&back), looks(&doc));
}

/// What WriteNow made of the files of MW2, and of those that WriteThen wrote (MW4), less what it loses: see
/// `said`.
#[test]
fn lab_documents() {
    let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
    let metrics = std::fs::read_to_string(format!("{lab}/metrics.txt")).unwrap();
    let metrics = crate::layout::ScreenMetrics::parse(&metrics);
    for (folder, least) in [("MW2", 30), ("MW4", 60)] {
        let Ok(entries) = std::fs::read_dir(format!("{lab}/docs/{folder}")) else { continue };
        let (mut seen, mut failures) = (0, Vec::new());
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            // Where the next text is empty or on another ruler, WriteThen has a line more, as MacWrite does.
            let Some(name) = name.strip_suffix(".mw").filter(|name| !name.starts_with("nocr")) else {
                continue;
            };
            let ours = read(&std::fs::read(entry.path()).unwrap(), &metrics).expect(name);
            let Ok(theirs) = std::fs::read(entry.path().with_extension("wn")) else { continue };
            let theirs = crate::wn::read(&theirs).expect(name);
            failures.extend(differ_in_file(&ours, &theirs).map(|d| format!("{name}, {d}")));
            seen += 1;
        }
        assert!(
            failures.is_empty(),
            "{folder}: {} of {seen} differ:\n{}",
            failures.len(),
            failures.join("\n")
        );
        assert!(seen == 0 || seen > least, "{folder}: {seen} documents");
    }
}

/// MacWrite documents of the 1980s, and those of MW2: what is read of them can be kept as a WriteNow
/// document, and comes back from one.
#[test]
fn lab_documents_as_writenow() {
    let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
    let metrics = std::fs::read_to_string(format!("{lab}/metrics.txt")).unwrap();
    let metrics = crate::layout::ScreenMetrics::parse(&metrics);
    for (folder, least) in [("docs/MW2", 30), ("samples/macwrite", 200)] {
        let Ok(entries) = std::fs::read_dir(format!("{lab}/{folder}")) else { continue };
        let files = entries.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "mw"));
        let mut seen = 0;
        for path in files {
            let name = path.display();
            let doc = read(&std::fs::read(&path).unwrap(), &metrics).unwrap_or_else(|| panic!("{name}"));
            can_be_kept(&doc, &metrics, &name.to_string());
            seen += 1;
        }
        assert!(seen == 0 || seen > least, "{seen} documents in {folder}");
    }
}

/// Everything the user wrote in a document's main text and footnotes, in no order.
fn written(doc: &Document, notes: bool) -> Vec<char> {
    let mut stories: Vec<Story> = vec![doc.body.clone()];
    if notes {
        stories.extend(doc.footnotes.iter().cloned());
    }
    let mut all = Vec::new();
    while let Some(story) = stories.pop() {
        for p in story.paragraphs {
            if let Some(table) = p.table_before.as_deref() {
                stories.extend(table.cells.iter().map(|cell| cell.story.clone()));
            }
            let kept =
                |c: &char| !c.is_whitespace() && !special::is_private(*c) && *c != special::SOFT_HYPHEN;
            let formats = p.text().char_indices().map(|(at, c)| (c, p.format_after(at).font.clone()));
            all.extend(
                formats
                    .filter(|(c, _)| kept(c))
                    .map(|(c, font)| mac_roman::code_in(&font, c).map_or('?', mac_roman::decode_byte)),
            );
        }
    }
    all.sort_unstable();
    all
}

/// The first difference between two documents, but for the spaces in a header, some of which are the room
/// for an icon.
fn differ_in_file(a: &Document, b: &Document) -> Option<String> {
    let body = |doc: &Document| {
        let mut doc = doc.clone();
        doc.headers.truncate(1);
        doc.footers.truncate(1);
        said(&doc)
    };
    let but_room = |doc: &Document| -> Vec<String> {
        let but = |s: &String| ["\\u{a0}", "\\t", " "].iter().fold(s.clone(), |s, but| s.replace(but, ""));
        said(doc).iter().map(but).collect()
    };
    differ(&body(a), &body(b)).or_else(|| differ(&but_room(a), &but_room(b)))
}

#[test]
fn made_up_documents_are_written() {
    let mut numbers = crate::rtf_read::tests::Numbers(0x9e37_79b9_7f4a_7c15);
    let watch = crate::watch::Watch::of_test();
    for i in 0..600 {
        watch.on(format!("document {i}"));
        let mut doc = numbers.document();
        let first = read(&write(&doc, &Even).unwrap().bytes, &Even).unwrap();
        let second = read(&write(&first, &Even).unwrap().bytes, &Even).unwrap();
        assert_eq!(differ_in_file(&first, &second), None, "document {i}");
        // Nothing of the text is lost, notes and tables included; their numbers come twice.
        doc.numbering.auto_notes = false;
        let first = read(&write(&doc, &Even).unwrap().bytes, &Even).unwrap();
        assert_eq!(written(&doc, true), written(&first, false), "document {i}");
    }
}

/// MacWrite documents put in another document (MW3 insert), as WriteNow does it.
#[test]
fn lab_documents_put_in() {
    let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
    let metrics = std::fs::read_to_string(format!("{lab}/metrics.txt")).unwrap();
    let metrics = crate::layout::ScreenMetrics::parse(&metrics);
    for (name, source) in [
        ("insert", "align"),
        ("insertbands", "bands"),
        ("insertpicture", "picture"),
        ("insertbreaks", "breaks"),
    ] {
        let Ok(saved) = std::fs::read(format!("{lab}/docs/MW3/{name}.wn")) else { continue };
        let mut session = crate::session::Session::new(&metrics);
        session.type_text("Alpha bravo");
        (0..6).for_each(|_| session.key("Left").unwrap());
        let file = std::fs::read(format!("{lab}/docs/MW2/{source}.mw")).unwrap();
        session.insert_document(read_to_insert(&file, &metrics).unwrap());
        session.type_text("#");
        assert_eq!(said(&session.document()), said(&crate::wn::read(&saved).unwrap()), "{name}");
    }
}

/// A document written as MacWrite and read again.
fn written_and_read(doc: &Document) -> Document {
    read(&write(doc, &Even).expect("a file").bytes, &Even).expect("MacWrite")
}

fn paragraphs(text: &str) -> Vec<Paragraph> {
    let line = |s| Paragraph::new(s, CharFormat::default(), ParaFormat::default());
    text.split('\n').map(line).collect()
}

/// A document whose header, from the first page on, is these paragraphs.
fn with_header(mut header: Vec<Paragraph>) -> Document {
    let mut doc = Document::from_text("body", false);
    doc.body.paragraphs[0].insert(0, &special::HEADER.to_string(), &CharFormat::default());
    header.last_mut().unwrap().mark = None;
    doc.headers = vec![Story::header_footer(), Story { paragraphs: header }];
    doc.header_pages = vec![Pages::Both; 2];
    doc
}

#[test]
fn fields_become_icons() {
    let fields = |s: &str| {
        s.replace('#', &special::PAGE_NUMBER.to_string())
            .replace('D', &special::DATE.to_string())
            .replace('T', &special::TIME.to_string())
    };
    let lines = ["Page # of 9", "- # -", "D", "D at T, page #.", "Left\tD\t#", "p#q", "#"];
    for alignment in [Alignment::Left, Alignment::Center, Alignment::Right] {
        for line in lines {
            let mut header = paragraphs(&fields(&format!("two lines\n{line}")));
            header[1].format.alignment = alignment;
            let back = written_and_read(&with_header(header));
            let text = back.headers[1].paragraphs.last().unwrap().text();
            assert_eq!(text, fields(line), "{alignment:?}");
        }
    }
    // A second one of a kind has no icon left, and one in the main text none at all, as in WriteNow.
    let back = written_and_read(&with_header(paragraphs(&fields("# and #"))));
    assert_eq!(back.headers[1].paragraphs.last().unwrap().text().trim_end_matches(ROOM), fields("# and "));
    let mut doc = Document::from_text("Page  of the text", false);
    doc.body.insert(Position::new(0, 5), &fields("#"), &CharFormat::default());
    assert_eq!(words(&written_and_read(&doc).body), "Page  of the text");
}

#[test]
fn notes_and_tables_are_text() {
    let mut doc = Document::from_text("One two\nthree", false);
    let raised = CharFormat { vertical: VerticalPosition::Superscript(4), size: 10, ..CharFormat::default() };
    doc.body.insert(Position::new(0, 3), &special::FOOTNOTE.to_string(), &raised);
    let note = format!("{}The note", special::FOOTNOTE_NUMBER);
    doc.footnotes = vec![Story { paragraphs: paragraphs(&note) }];
    doc.numbering.first_note = 7;
    let back = written_and_read(&doc);
    assert_eq!(words(&back.body), "One7 two\n7The note\nthree");
    assert_eq!(back.body.paragraphs[0].format_at(4).vertical, VerticalPosition::Superscript(3));
    doc.numbering.auto_notes = false;
    assert_eq!(words(&written_and_read(&doc).body), "One two\nThe note\nthree");

    let mut session = crate::session::Session::new(&Even);
    session.type_text("before ");
    session.insert_table_with(2, 2, 2);
    for cell in ["A1\tB1", "", "A2\tB2"] {
        session.type_text(cell);
    }
    let back = written_and_read(&session.document());
    assert!(words(&back.body).starts_with("before \n"), "{:?}", words(&back.body));
}

#[test]
fn what_macwrite_has_not() {
    let odd = CharFormat {
        strike: true,
        condense: true,
        underline: Underline::Double,
        font: "Optima".to_owned(),
        size: 300,
        ..CharFormat::default()
    };
    let mut doc = Document::from_text("a\u{ad}b", false);
    doc.body.insert(Position::new(0, 0), "ł→x", &odd);
    doc.body.paragraphs[0].keep = true;
    doc.paper.columns = 2;
    let back = written_and_read(&doc);
    assert_eq!(words(&back.body), "??xab");
    let kept = CharFormat { underline: Underline::Single, size: 127, ..CharFormat::default() };
    assert_eq!(*back.body.paragraphs[0].format_at(1), kept);
}

/// What the user is told after a copy was saved.
fn told(doc: &Document) -> Option<String> {
    write(doc, &Even).unwrap().said(crate::words::Language::ENGLISH)
}

#[test]
fn question_marks_are_told() {
    assert_eq!(told(&Document::from_text("café a\u{ad}b €", false)), None);
    let one = "1 character that MacWrite does not have became a question mark in the copy. \
        The document itself has not changed.";
    // Each of these is one, however many code points it has.
    for sign in ["ł", "👍🏽", "❤️", "👨‍👩‍👧", "🇳🇱"] {
        let doc = Document::from_text(&format!("a{sign}b"), false);
        assert_eq!(told(&doc).as_deref(), Some(one), "{sign}");
        assert_eq!(words(&written_and_read(&doc).body), "a?b");
    }
    // The letter below an accent stays.
    assert_eq!(words(&written_and_read(&Document::from_text("x\u{304}y", false)).body), "x?y");
    // Those of notes, tables, headers and footers count, and Symbol has signs of its own.
    let mut doc = with_header(paragraphs("→"));
    doc.footnotes = vec![Story { paragraphs: paragraphs("łł") }];
    doc.body.paragraphs[0].insert(0, &special::FOOTNOTE.to_string(), &CharFormat::default());
    let symbol = CharFormat { font: "Symbol".to_owned(), ..CharFormat::default() };
    doc.body.paragraphs[0].insert(0, "α→", &symbol);
    let three = "3 characters that MacWrite does not have became question marks in the copy. ";
    assert!(told(&doc).unwrap().starts_with(three));
    // WriteNow 2.2 has a record of what they are, which only WriteThen reads.
    let older = crate::wn2::said(&doc, crate::words::Language::ENGLISH).unwrap();
    assert_eq!(
        older,
        "WriteNow shows question marks for 3 characters that it does not have. \
         WriteThen still shows them in the copy."
    );
    assert_eq!(
        crate::wn2::said(&Document::from_text("café a\u{ad}b €", false), crate::words::Language::ENGLISH),
        None
    );
}

#[test]
fn headers_that_are_left_out_are_told() {
    let said = |doc: &Document| {
        let said = told(doc);
        said.map(|said| said.replace(" The document itself has not changed.", ""))
    };
    // Three pages, with a header from the page on that has the marker.
    let pages = |headers: &[(usize, &str, Pages)], footers: &[(usize, &str, Pages)]| {
        let mut doc = Document::from_text("one\ntwo\nthree", false);
        for p in &mut doc.body.paragraphs[1..] {
            p.break_before = Break::Page;
        }
        (doc.headers, doc.footers) = (vec![Story::header_footer()], vec![Story::header_footer()]);
        (doc.header_pages, doc.footer_pages) = (vec![Pages::Both], vec![Pages::Both]);
        for (list, marker) in [(headers, special::HEADER), (footers, special::FOOTER)] {
            for &(page, text, on) in list {
                doc.body.paragraphs[page].insert(0, &marker.to_string(), &CharFormat::default());
                let (stories, pages) = match marker {
                    special::HEADER => (&mut doc.headers, &mut doc.header_pages),
                    _ => (&mut doc.footers, &mut doc.footer_pages),
                };
                let mut paragraphs = paragraphs(text);
                paragraphs[0].mark = None;
                stories.push(Story { paragraphs });
                pages.push(on);
            }
        }
        doc
    };
    let both = Pages::Both;
    for (headers, footers) in [
        (vec![], vec![]),
        (vec![(0, "same", both)], vec![(0, "foot", both)]),
        // A first page without them, and a marker for more of the same.
        (vec![(1, "same", both), (2, "same", both)], vec![(1, "foot", both)]),
        (vec![(0, "", both), (1, "same", both)], vec![]),
    ] {
        assert_eq!(said(&pages(&headers, &footers)), None, "{headers:?} {footers:?}");
    }
    let one = |what| Some(format!("MacWrite has {what}."));
    let header = one("one header for all pages, so the copy has only the first");
    for headers in [
        vec![(0, "a", both), (2, "b", both)],
        vec![(0, "a", both), (2, "", both)],
        vec![(0, "a", Pages::Odd)],
        // The footer has the first page, and the header not.
        vec![(1, "a", both)],
    ] {
        let doc = pages(&headers, &[(0, "foot", both)]);
        assert_eq!(said(&doc), header, "{headers:?}");
    }
    let two = [(0, "a", both), (1, "b", both)];
    assert_eq!(said(&pages(&[], &two)), one("one footer for all pages, so the copy has only the first"));
    let mut doc = pages(&two, &two);
    let ones = "MacWrite has one header and one footer for all pages, so the copy has only the first ones.";
    assert_eq!(said(&doc).as_deref(), Some(ones));
    doc.body.insert(Position::new(0, 0), "ł", &CharFormat::default());
    let marks = "1 character that MacWrite does not have became a question mark in the copy.";
    assert_eq!(said(&doc), Some(format!("{marks} {ones}")));
}

#[test]
fn a_document_that_is_refused() {
    let refused = |doc: &Document| write(doc, &Even).unwrap_err();
    // Its paragraphs are too many, or the changes of the ruler between them.
    let mut doc = Document::from_text(&"a\n".repeat(4090), false);
    assert!(write(&doc, &Even).is_ok());
    for p in doc.body.paragraphs.iter_mut().step_by(2) {
        p.format.left_margin = Twips::points(36);
    }
    assert_eq!(refused(&doc), Refused::Paragraphs);
    // A picture of 70 000 bytes.
    let mut session = crate::session::Session::new(&Even);
    session.insert_graphic(Graphic::new(40, 40, vec![0; 70_000]));
    assert_eq!(refused(&session.document()), Refused::Paragraph);
}

/// The words of tables in a header and in a footnote come as in the main text.
#[test]
fn tables_in_headers_and_notes() {
    let mut session = crate::session::Session::new(&Even);
    session.insert_table_with(2, 2, 2);
    session.type_text("A1\tB1");
    let with_table = session.document().body;
    let mut doc = with_header(paragraphs("x"));
    doc.headers[1] = with_table.clone();
    doc.footnotes = vec![with_table];
    doc.body.paragraphs[0].insert(0, &special::FOOTNOTE.to_string(), &CharFormat::default());
    let back = written_and_read(&doc);
    assert!(words(&back.headers[1]).contains("A1\tB1"), "{:?}", words(&back.headers[1]));
    assert!(words(&back.body).contains("A1\tB1"), "{:?}", words(&back.body));
}

/// A row is aligned left, whatever the table's ruler says, as tabs are only spaces in a centred line (MW4
/// insert-head); it begins where the table does.
#[test]
fn rows_of_a_centred_table() {
    let mut session = crate::session::Session::new(&Even);
    session.insert_table_with(2, 2, 2);
    session.type_text("A1\tB1");
    let mut doc = session.document();
    let rows = |doc: &Document| {
        let back = written_and_read(doc);
        let row = back.body.paragraphs.iter().find(|p| p.text().starts_with("A1\tB1"));
        let row = row.unwrap_or_else(|| panic!("{:?}", words(&back.body))).format.clone();
        (row.alignment, row.left_margin, row.first_line, row.tabs[0].position)
    };
    let (left, first, _, tab) = rows(&doc);
    assert_eq!((left, first), (Alignment::Left, Twips::points(72)));
    let with_table = doc.body.paragraphs.iter_mut().find_map(|p| p.table_before.as_mut()).expect("a table");
    with_table.ruler.alignment = Alignment::Center;
    with_table.ruler.right_margin += Twips::points(-40);
    // Half of the 40 points, and of the one that the table is narrower than the text.
    let on = Twips::points(21);
    assert_eq!(rows(&doc), (Alignment::Left, first + on, first + on, tab + on));
}

/// The text lies as far from the paper's edge as with the binding margin.
#[test]
fn a_binding_margin() {
    let mut doc = Document::from_text("text", false);
    doc.paper.binding = [Twips::points(36), Twips::points(18)];
    doc.paper.width -= Twips::points(54);
    let back = written_and_read(&doc);
    let format = &back.body.paragraphs[0].format;
    assert_eq!((back.paper.width, back.paper.height), (Paper::LETTER.width, Paper::LETTER.height));
    assert_eq!([format.left_margin, format.right_margin], [Twips::points(108), Twips::points(90)]);
}

/// The documents of MW1 of which WriteThen writes something else than WriteNow, which
/// - has a first line's indent twice where the left margin was moved;
/// - parts a paragraph at each footnote, and puts an empty text before a picture that starts one;
/// - keeps the empty lines above a header, which it adds again when it opens the file;
/// - makes a space of a soft hyphen, puts one after some characters, and leaves typed quotation marks out;
/// - has US Letter for every paper, and counts a binding margin twice at the right;
/// - makes a left tab of a right one, one and a half lines of 17 points, whatever the text's height, and six
///   lines to an inch of every fixed spacing;
/// - has a paragraph for each of a table's cells, and markers for headers as empty ones;
/// - has a header from the first page on, and its icons in the same place in every document.
#[rustfmt::skip]
const OTHERWISE: [&str; 34] = [
    "F2-left150", "F3-inherit", "F3-returnafter", "F3-footnote", "F3-twonotes", "X1-notes", "G1-resize",
    "G2-header", "G2-two", "H1-center", "H1-inline", "X1-line", "F3-header", "MK1-headfoot", "V6-both",
    "V6-evenonly", "X1-header", "F3-highchars", "F3-softhyphen", "X1-hyphen", "X1-quotes", "F5-a4", "F5-a4land",
    "F5-binding", "F5-reduce75", "F2-tabright300", "T1-cells", "F2-spacing2", "F2-fixed", "X1-table", "V6-pair",
    "X1-view", "MWS-title", "MW2-icons",
];

/// What WriteNow writes as MacWrite (MW1), and what WriteThen writes of the same documents.
#[test]
fn lab_documents_as_writenow_writes() {
    let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
    let metrics = std::fs::read_to_string(format!("{lab}/metrics.txt")).unwrap();
    let metrics = crate::layout::ScreenMetrics::parse(&metrics);
    let Ok(entries) = std::fs::read_dir(format!("{lab}/docs/MW1")) else { return };
    let (mut seen, mut failures) = (0, Vec::new());
    let mut names: Vec<_> = entries.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    for name in names.iter().filter_map(|n| n.strip_suffix(".mw")).filter(|n| !OTHERWISE.contains(n)) {
        let (folder, file) = name.split_once('-').unwrap();
        let doc = std::fs::read(format!("{lab}/docs/{folder}/{file}.wn")).unwrap();
        let doc = crate::wn2::read_any(&doc).expect(name);
        let theirs = std::fs::read(format!("{lab}/docs/MW1/{name}.mw")).unwrap();
        // What WriteNow cannot save it leaves empty.
        if theirs.is_empty() {
            continue;
        }
        let theirs = read(&theirs, &metrics).expect(name);
        let ours = read(&write(&doc, &metrics).unwrap().bytes, &metrics).expect(name);
        let said = |doc| said(doc).iter().map(|s| s.replace("New York", "Geneva")).collect::<Vec<_>>();
        failures.extend(differ(&said(&ours), &said(&theirs)).map(|d| format!("{name}, {d}")));
        seen += 1;
    }
    assert!(failures.is_empty(), "{} of {seen} differ:\n{}", failures.len(), failures.join("\n"));
}

/// MacWrite documents of the 1980s, and those of MW2, read, written and read again.
#[test]
fn lab_documents_as_macwrite() {
    let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
    let metrics = std::fs::read_to_string(format!("{lab}/metrics.txt")).unwrap();
    let metrics = crate::layout::ScreenMetrics::parse(&metrics);
    let mut failures = Vec::new();
    for folder in ["docs/MW2", "samples/macwrite"] {
        let Ok(entries) = std::fs::read_dir(format!("{lab}/{folder}")) else { continue };
        for path in entries.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "mw")) {
            // Of a spacing that MacWrite has not, WriteNow and WriteThen make one point (MW2 spacing).
            if path.ends_with("spacing.mw") {
                continue;
            }
            let doc = read(&std::fs::read(&path).unwrap(), &metrics).unwrap();
            let bytes = write(&doc, &metrics).expect("a file").bytes;
            let back = read(&bytes, &metrics).unwrap_or_else(|| panic!("{}", path.display()));
            let d = differ_in_file(&doc, &back);
            failures.extend(d.map(|d| format!("{}, {d}", path.display())));
        }
    }
    assert!(failures.is_empty(), "{} differ:\n{}", failures.len(), failures.join("\n"));
}

/// A document in lines that say what WriteNow keeps of a MacWrite document.
fn said(doc: &Document) -> Vec<String> {
    let mut lines =
        vec![format!("{:?} {:?} {}", doc.paper.width, doc.paper.height, doc.numbering.first_page)];
    let bands = [&doc.headers, &doc.footers].map(|stories| stories.last().filter(|_| stories.len() > 1));
    for (body, story) in [(true, Some(&doc.body)), (false, bands[0]), (false, bands[1])] {
        let Some(story) = story else { continue };
        let mut paragraphs: Vec<&Paragraph> = story.paragraphs.iter().collect();
        // Where an icon goes in its line is WriteThen's own, and so are the tabs that lead there.
        let but_icons = |s: &str| match body {
            true => s.to_owned(),
            false => s.split('\t').map(str::trim).filter(|s| !s.is_empty()).collect::<Vec<_>>().join("\t"),
        };
        let text = |p: &Paragraph| -> String {
            let icons =
                [special::HEADER, special::FOOTER, special::PAGE_NUMBER, special::DATE, special::TIME];
            but_icons(&p.text().replace(icons, ""))
        };
        let icons = !body && story.paragraphs.iter().any(|p| p.text().contains(special::is_private));
        // An empty paragraph before each page break, and none at the end.
        for i in (1..paragraphs.len()).rev() {
            let (p, before) = (paragraphs[i], paragraphs[i - 1]);
            if p.break_before == Break::Page
                && i > 1
                && before.break_before == Break::None
                && text(before).is_empty()
            {
                paragraphs.remove(i - 1);
            }
        }
        while paragraphs.last().is_some_and(|p| text(p).is_empty() && p.break_before == Break::None) {
            paragraphs.pop();
        }
        for p in paragraphs {
            let f = &p.format;
            let ruler = [f.left_margin.0, f.first_line.0, f.right_margin.0];
            let tabs: Vec<_> = f.tabs.iter().map(|t| (t.position.0, t.kind)).collect();
            let spacing = match f.line_spacing {
                // One and a half and two lines are of the text's height here.
                LineSpacing::Flexible(n) if n > Twips::points(12) => LineSpacing::Flexible(Twips::points(18)),
                spacing => spacing,
            };
            let picture = p.text().contains(special::GRAPHIC);
            // A picture's line is as high as the picture.
            let spacing = if picture { LineSpacing::Flexible(Twips::points(12)) } else { spacing };
            let blank = f.line_spacing == LineSpacing::Fixed(BLANK);
            let place = (ruler, f.alignment, if icons { Vec::new() } else { tabs });
            let place = if picture || blank { Default::default() } else { place };
            lines.push(format!("{:?} {place:?} {spacing:?} {:?}", text(p), p.break_before));
            let mut at = 0;
            for r in p.runs() {
                at += r.len;
                let CharFormat { font, size, vertical, .. } = &r.format;
                // The fonts that are not on the lab's Mac are Geneva there.
                let there =
                    ["Chicago", "New York", "Monaco", "Palatino", "Times", "Helvetica", "Courier", "Symbol"];
                let font = if there.contains(&font.as_str()) { font } else { "Geneva" };
                let look = (font, size, style::style_bits(&r.format), vertical);
                let said = but_icons(&p.text()[at - r.len..at].replace(special::is_private, ""));
                if !said.trim().is_empty() {
                    lines.push(format!("  {said:?} {look:?}"));
                }
            }
        }
    }
    lines
}

#[test]
fn space_between_paragraphs_is_told() {
    let mut doc = with_header(paragraphs("ł"));
    doc.body.paragraphs[0].format.room.below = Twips::points(8);
    let said = "1 character that MacWrite does not have became a question mark in the copy. MacWrite has no space \
        between paragraphs, so the copy has none. The document itself has not changed.";
    assert_eq!(told(&doc).as_deref(), Some(said));
}
