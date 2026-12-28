//! Reads a WriteNow file and writes what WriteThen read from it as a new WriteNow file:
//! `cargo run --example wnrewrite IN OUT`. An input that is not a WriteNow file is taken as
//! UTF-8 text, one paragraph per line, in Geneva 12 with the default ruler, or in the font and
//! size given with `--font NAME` and `--size N` before IN and OUT. In text, a line may start
//! with a size and a bar ("24|Line 002") to set that paragraph's size, or a font, a size and
//! styles ("New York 17 bold italic|Line 002"), or an alignment (right, center, justify), indents, tab stops and line spacing (see `ruler_word`), with a form feed to
//! put a page break before it (a vertical tab: a column break), and with a tilde, after those, to keep it on the same page. A `^` in a line is a footnote reference; the text
//! after it is the note, `|` starting another of its paragraphs, and `{left=2 end=5}` before it their ruler;
//! after a `^^` the line goes on. `--header TEXT` and `--footer TEXT` give the document a
//! header and a footer from the first page, of four centred paragraphs as WriteNow makes them:
//! the header's text in the last, the footer's in the first; each `|` in TEXT starts another
//! paragraph in its place, and `#` stands for the page number. These are the default header
//! and footer, which no marker brings in, so WriteNow prints them but its Header/Footer View
//! stays disabled (V2). `--odd-header TEXT` adds a header for odd pages only, brought in by a
//! marker at the start of the text, as Insert New Header there with Even unchecked makes it
//! (V6). `--marks` gives text in `<bold italic 18|...>` that format, and the tabs in `<fill=.|...>` a
//! leader of full stops. `--table "2|TEXT|Times 12:TEXT"` puts a table of two columns after the text, with
//! a cell for each TEXT, in a font and size of its own if one is given. `--fractional` turns Page Setup's Fractional Widths on, `--columns N` sets Page
//! Setup's Number of Columns, `--wrap N` its Page Wrap Factor in points, `--start N` its Starting Page Number. With
//! $WRITETHEN_LAB set, the heights the index blocks record come from the lab's screen font
//! metrics; otherwise from a rough guess. `--older` writes WriteNow 2.2 instead of 4, and `--macwrite`
//! MacWrite. IN may be an RTF or a MacWrite document too. The window's place is that of the document read, or with
//! `--at P,N` at character N of paragraph P, both from 0, and with `--scroll N` that many points down (WP1), `--markers`, `--invisibles`
//! and `--no-graphics` with Show Markers, Show Invisibles and Hide Graphics on (MK9).

use writethen_core::document::{Break, Document, Pages, Paragraph, Position, Story, special};
use writethen_core::format::{Alignment, LineSpacing, Tab, TabKind, Underline, VerticalPosition};
use writethen_core::layout::{Metrics, ScreenMetrics};
use writethen_core::navigate::Selection;
use writethen_core::place::WindowPlace;
use writethen_core::session::Session;
use writethen_core::units::Twips;
use writethen_core::{format::CharFormat, macwrite, rtf_read, wn, wn_write, wn2};

/// Every character 7 pixels wide; heights from the size.
struct Rough;

impl Metrics for Rough {
    fn advance(&self, _: &CharFormat, _: char) -> f64 {
        7.0
    }
}

/// "24", "Times 17 bold italic", "italic": `base` with that font, size and styles.
fn format_named(name: &str, base: &CharFormat) -> Option<CharFormat> {
    let mut f = base.clone();
    let mut font = Vec::new();
    for word in name.split(' ').filter(|w| !ruler_word(w)) {
        match word {
            "bold" => f.bold = true,
            "italic" => f.italic = true,
            "outline" => f.outline = true,
            "shadow" => f.shadow = true,
            "condense" => f.condense = true,
            "extend" => f.extend = true,
            "underline" => f.underline = Underline::Single,
            "raised" => f.vertical = VerticalPosition::Superscript(4),
            _ => match word.parse() {
                Ok(size) => f.size = size,
                Err(_) => font.push(word),
            },
        }
    }
    if !font.is_empty() {
        f.font = font.join(" ").into();
    }
    let fonts =
        ["Chicago", "Courier", "Geneva", "Helvetica", "Monaco", "New York", "Palatino", "Symbol", "Times"];
    (!name.is_empty() && (font.is_empty() || fonts.contains(&&*f.font))).then_some(f)
}

/// Words of a line's format that are its paragraph's: an alignment; `rtab` for a ruler with
/// one tab stop, a right one at 4 inches from the paper's edge; `tabs=l1.5,c3,r4,d5` for left,
/// centre, right and decimal stops at those places in inches, none without any; and `left=2`,
/// `first=2.5` and `end=6` for the indents, all from the paper's left edge; `mark=New-York-14` for the
/// font and size of the Return at its end.
fn ruler_word(word: &str) -> bool {
    matches!(word, "right" | "center" | "justify" | "rtab")
        || word.split_once('=').is_some_and(|(name, _)| {
            matches!(name, "tabs" | "left" | "first" | "end" | "fixed" | "flexible" | "mark")
        })
}

fn set_ruler(p: &mut Paragraph, name: &str) {
    for word in name.split(' ') {
        match word {
            "right" => p.format.alignment = Alignment::Right,
            "center" => p.format.alignment = Alignment::Center,
            "justify" => p.format.alignment = Alignment::Justify,
            "rtab" => {
                let position = Twips::points(288);
                p.format.tabs = vec![Tab { position, kind: TabKind::Right }];
            }
            _ => set_place(p, word),
        }
    }
    // `mark=Times-12`: the Return at the paragraph's end has that font and size.
    if let Some(mark) = name.split(' ').find_map(|w| w.strip_prefix("mark=")) {
        p.mark = format_named(&mark.replace('-', " "), &CharFormat::default());
    }
}

fn set_place(p: &mut Paragraph, word: &str) {
    let inches = |s: &str| s.parse::<f64>().ok().map(|n| Twips((n * 1440.0).round() as i32));
    match word.split_once('=') {
        Some(("tabs", stops)) => {
            let stop = |s: &str| {
                let kind = match s.chars().next()? {
                    'l' => TabKind::Left,
                    'c' => TabKind::Center,
                    'r' => TabKind::Right,
                    'd' => TabKind::Decimal,
                    _ => return None,
                };
                Some(Tab { position: inches(&s[1..])?, kind })
            };
            p.format.tabs = stops.split(',').filter_map(stop).collect();
        }
        Some(("left", at)) => p.format.left_margin = inches(at).unwrap_or(p.format.left_margin),
        Some(("first", at)) => p.format.first_line = inches(at).unwrap_or(p.format.first_line),
        // In points.
        Some((kind @ ("fixed" | "flexible"), points)) => {
            let height = Twips(points.parse::<f64>().map_or(320, |n| (n * 20.0).round() as i32));
            p.format.line_spacing =
                if kind == "fixed" { LineSpacing::Fixed(height) } else { LineSpacing::Flexible(height) };
        }
        // The format counts it from the paper's right edge, on Letter.
        Some(("end", at)) => {
            p.format.right_margin = inches(at).map_or(p.format.right_margin, |at| Twips(12240 - at.0));
        }
        _ => {}
    }
}

/// Text in `<bold italic 18|...>` gets that font, size and styles, the marks go; the tabs in
/// `<fill=.|...>` get that leader, or a space with `fill=space`.
fn format_marks(p: &mut Paragraph) {
    while let Some(from) = p.text().find('<') {
        let Some((name, rest)) = p.text()[from + 1..].split_once('|') else { return };
        let Some(len) = rest.find('>') else { return };
        let words = || name.split(' ');
        let look = words().filter(|w| !w.starts_with("fill=")).collect::<Vec<_>>().join(" ");
        let fill = words().find_map(|w| w.strip_prefix("fill="));
        let fill = fill.and_then(|f| if f == "space" { Some(' ') } else { f.chars().next() });
        let before = p.format_at(from + 1).clone();
        let format = if look.is_empty() { Some(before) } else { format_named(&look, &before) };
        let Some(format) = format else { return };
        let start = from + 1 + name.len() + 1;
        p.delete(start + len..start + len + 1);
        p.change_format(start..start + len, |_| format.clone());
        if let Some(fill) = fill {
            let tabs: Vec<usize> =
                p.text()[start..start + len].match_indices('\t').map(|t| start + t.0).collect();
            for at in tabs {
                p.delete(at..at + 1);
                p.insert_leader(at, fill, &format);
            }
        }
        p.delete(from..start);
    }
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut format = CharFormat::default();
    let (mut header, mut footer) = (None, None);
    let (mut columns, mut wrap, mut start) = (None, None, None);
    let (mut odd_header, mut table) = (None, None);
    let mut at: Option<(usize, usize)> = None;
    let mut scroll = None;
    let mut flag = |name: &str| args.iter().position(|a| a == name).map(|at| args.remove(at)).is_some();
    let (fractional, marks, older) = (flag("--fractional"), flag("--marks"), flag("--older"));
    let to_macwrite = flag("--macwrite");
    let [invisibles, markers, no_graphics] = ["--invisibles", "--markers", "--no-graphics"].map(&mut flag);
    while args.len() > 2 && args[0].starts_with("--") {
        let value = args.remove(1);
        match args.remove(0).as_str() {
            "--font" => format.font = value.into(),
            "--size" => format.size = value.parse().unwrap_or(format.size),
            "--header" => header = Some(value),
            "--footer" => footer = Some(value),
            "--odd-header" => odd_header = Some(value),
            "--table" => table = Some(value),
            "--columns" => columns = value.parse::<u8>().ok(),
            "--start" => start = value.parse::<u16>().ok(),
            "--wrap" => wrap = value.parse::<i32>().ok(),
            "--at" => at = value.split_once(',').and_then(|(p, n)| Some((p.parse().ok()?, n.parse().ok()?))),
            "--scroll" => scroll = value.parse::<f64>().ok(),
            other => {
                eprintln!("unknown option {other}");
                std::process::exit(2);
            }
        }
    }
    let [input, output] = args.as_slice() else {
        eprintln!(
            "usage: wnrewrite [--font NAME] [--size N] [--header TEXT] [--footer TEXT] [--odd-header TEXT] \
             [--table TEXT] [--columns N] [--wrap N] [--start N] [--at P,N] [--scroll N] IN OUT"
        );
        std::process::exit(2);
    };
    let data = std::fs::read(input).unwrap_or_else(|e| {
        eprintln!("cannot read {input}: {e}");
        std::process::exit(1);
    });
    let lab = std::env::var("WRITETHEN_LAB").ok();
    let screen = lab
        .and_then(|lab| std::fs::read_to_string(std::path::Path::new(&lab).join("metrics.txt")).ok())
        .map(|text| ScreenMetrics::parse(&text));
    let metrics: &dyn Metrics = match &screen {
        Some(m) => m,
        None => &Rough,
    };
    let foreign = rtf_read::read(&data, &[], metrics).or_else(|| macwrite::read(&data, metrics));
    let doc = match foreign.ok_or(()).or_else(|()| wn2::read_any(&data)) {
        Ok(doc) => doc,
        Err(wn::ReadError::NotWriteNow) => {
            let text = String::from_utf8_lossy(&data);
            let mut doc = Document::default();
            let text = text.strip_suffix('\n').unwrap_or(&text).replace("\r\n", "\n");
            let mut formats = Vec::new();
            let mut breaks = Vec::new();
            let mut kept = Vec::new();
            let mut notes: Vec<(usize, usize, String)> = Vec::new();
            let lines: Vec<String> = text
                .split('\n')
                .map(|line| {
                    let kind = match line.chars().next() {
                        Some('\x0c') => Some(Break::Page),
                        Some('\x0b') => Some(Break::Column),
                        _ => None,
                    };
                    let line = kind.map_or(line, |kind| {
                        breaks.push((formats.len(), kind));
                        &line[1..]
                    });
                    let (own, line) = match line.split_once('|') {
                        Some((f, rest)) if !f.contains('<') && format_named(f, &format).is_some() => {
                            (format_named(f, &format).map(|own| (own, f.to_owned())), rest)
                        }
                        _ => (None, line),
                    };
                    let line = match line.strip_prefix('~') {
                        Some(rest) => {
                            kept.push(formats.len());
                            rest
                        }
                        None => line,
                    };
                    let mut line = line.to_owned();
                    if let Some((before, note)) = line.clone().split_once('^') {
                        let (note, tail) = note.split_once("^^").unwrap_or((note, ""));
                        notes.push((formats.len(), before.len(), note.to_owned()));
                        line = format!("{before}{tail}");
                    }
                    formats.push(own);
                    line
                })
                .collect();
            doc.body.insert(Position::new(0, 0), &lines.join("\n"), &format);
            for (p, own) in doc.body.paragraphs.iter_mut().zip(formats) {
                if let Some((own, name)) = own {
                    set_ruler(p, &name);
                    let len = p.text().len();
                    p.change_format(0..len, |_| own.clone());
                }
            }
            if marks {
                doc.body.paragraphs.iter_mut().for_each(format_marks);
            }
            for (p, kind) in breaks {
                doc.body.paragraphs[p].break_before = kind;
            }
            for p in kept {
                doc.body.paragraphs[p].keep = true;
            }
            // As WriteNow makes them (F3): the reference in Geneva 10 superscript, the note
            // starting with its number field in Geneva 9 superscript, its text in Geneva 10.
            for (p, end, note) in notes {
                let reference =
                    CharFormat { size: 10, vertical: VerticalPosition::Superscript(4), ..format.clone() };
                doc.body.paragraphs[p].insert(end, &special::FOOTNOTE.to_string(), &reference);
                let mut story = Story::default();
                let text = CharFormat { size: 10, ..CharFormat::default() };
                let ruled = note.strip_prefix('{').and_then(|rest| rest.split_once('}'));
                let (ruler, note) = ruled.unwrap_or(("", &note));
                story.insert(Position::new(0, 0), &note.replace('|', "\n"), &text);
                story.paragraphs.iter_mut().for_each(|p| set_ruler(p, ruler));
                let number = CharFormat {
                    size: 9,
                    vertical: VerticalPosition::Superscript(4),
                    ..CharFormat::default()
                };
                story.paragraphs[0].insert(0, &special::FOOTNOTE_NUMBER.to_string(), &number);
                doc.footnotes.push(story);
            }
            doc
        }
        Err(e) => {
            eprintln!("{input}: {e}");
            std::process::exit(1);
        }
    };
    let mut doc = doc;
    doc.paper.fractional |= fractional;
    if let Some((columns, cells)) = table.as_deref().and_then(|t| t.split_once('|')) {
        let cells: Vec<&str> = cells.split('|').collect();
        let columns = columns.parse::<usize>().unwrap_or(2).max(1);
        let mut session = Session::open(doc, metrics);
        session.key("alt+Down").expect("a key");
        session.insert_table_with(2, columns, cells.len().div_ceil(columns));
        for (n, cell) in cells.iter().enumerate() {
            let named = cell.split_once(':').and_then(|(f, text)| Some((format_named(f, &format)?, text)));
            let (look, text) = named.unwrap_or((format.clone(), cell));
            session.font(&look.font);
            session.size(look.size);
            session.type_text(text);
            if n + 1 < cells.len() {
                session.key("Tab").expect("a key");
            }
        }
        doc = session.document();
    }
    let band = |text: &str, at_end: bool| -> Story {
        let mut lines: Vec<String> =
            text.split('|').map(|l| l.replace('#', &special::PAGE_NUMBER.to_string())).collect();
        while lines.len() < 4 {
            if at_end {
                lines.insert(0, String::new());
            } else {
                lines.push(String::new());
            }
        }
        let mut story = Story::default();
        story.insert(Position::new(0, 0), &lines.join("\n"), &CharFormat::default());
        for p in &mut story.paragraphs {
            p.format.alignment = Alignment::Center;
        }
        story
    };
    if let Some(text) = header {
        doc.headers = vec![band(&text, true)];
        doc.footers.resize_with(1, || band("", false));
    }
    if let Some(text) = footer {
        doc.footers = vec![band(&text, false)];
        doc.headers.resize_with(1, || band("", true));
    }
    if let Some(text) = odd_header {
        // As Insert New Header at the start of the text makes one, with Even unchecked (V6).
        doc.headers.resize_with(1, || band("", true));
        doc.footers.resize_with(1, || band("", false));
        doc.body.paragraphs[0].insert(0, &special::HEADER.to_string(), &format);
        doc.headers.push(band(&text, true));
        *doc.pages_mut(false) = vec![Pages::Both, Pages::Odd];
    }
    if let Some(start) = start {
        doc.numbering.first_page = start;
    }
    if let Some(columns) = columns {
        doc.paper.columns = columns;
    }
    if let Some(wrap) = wrap {
        doc.paper.wrap = writethen_core::units::Twips::points(wrap);
    }
    let old = wn2::is_old(&data).then(|| wn2::place(&data, &doc));
    let mut place = old.or_else(|| wn::place(&data)).unwrap_or(WindowPlace::start(&doc.paper));
    if let Some((paragraph, nth)) = at {
        let text = doc.body.paragraphs[paragraph].text();
        let offset = text.char_indices().nth(nth).map_or(text.len(), |(at, _)| at);
        let selection = Selection::caret(Position::new(paragraph, offset));
        place = WindowPlace { selection, ..WindowPlace::start(&doc.paper) };
    }
    if let Some(scroll) = scroll {
        (place.scroll, place.main_scroll) = (scroll, scroll);
    }
    place.switches.invisibles |= invisibles;
    place.switches.markers |= markers;
    place.switches.no_graphics |= no_graphics;
    let bytes = match (older, to_macwrite) {
        (true, _) => wn2::write_at(&doc, &place).expect("short enough for WriteNow 2.2"),
        (_, true) => macwrite::write(&doc, metrics).expect("short enough for MacWrite").bytes,
        _ => wn_write::write_at(&doc, metrics, &place),
    };
    if let Err(e) = std::fs::write(output, bytes) {
        eprintln!("cannot write {output}: {e}");
        std::process::exit(1);
    }
}
