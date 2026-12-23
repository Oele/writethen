//! Reads a WriteNow file and writes what WriteThen read from it as a new WriteNow file:
//! `cargo run --example wnrewrite IN OUT`. An input that is not a WriteNow file is taken as
//! UTF-8 text, one paragraph per line, in Geneva 12 with the default ruler, or in the font and
//! size given with `--font NAME` and `--size N` before IN and OUT. In text, a line may start
//! with a size and a bar ("24|Line 002") to set that paragraph's size, with a form feed to
//! put a page break before it, and with a tilde, after those, to keep it on the same page. A `^` in a line ends it with a footnote reference; the text
//! after it is the note, `|` starting another of its paragraphs. `--header TEXT` and `--footer TEXT` give the document a
//! header and a footer from the first page, of four centred paragraphs as WriteNow makes them:
//! the header's text in the last, the footer's in the first; each `|` in TEXT starts another
//! paragraph in its place, and `#` stands for the page number. These are the default header
//! and footer, which no marker brings in, so WriteNow prints them but its Header/Footer View
//! stays disabled (V2). `--odd-header TEXT` adds a header for odd pages only, brought in by a
//! marker at the start of the text, as Insert New Header there with Even unchecked makes it
//! (V6). `--columns N` sets Page
//! Setup's Number of Columns, `--wrap N` its Page Wrap Factor in points. With
//! $WRITETHEN_LAB set, the heights the index blocks record come from the lab's screen font
//! metrics; otherwise from a rough guess.

use writethen_core::document::{Break, Document, Pages, Position, Story, special};
use writethen_core::format::{Alignment, VerticalPosition};
use writethen_core::layout::{Metrics, ScreenMetrics};
use writethen_core::{format::CharFormat, wn, wn_write};

/// Every character 7 pixels wide; heights from the size.
struct Rough;

impl Metrics for Rough {
    fn advance(&self, _: &CharFormat, _: char) -> f64 {
        7.0
    }
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut format = CharFormat::default();
    let (mut header, mut footer) = (None, None);
    let (mut columns, mut wrap) = (None, None);
    let mut odd_header = None;
    while args.len() > 2 && args[0].starts_with("--") {
        let value = args.remove(1);
        match args.remove(0).as_str() {
            "--font" => format.font = value,
            "--size" => format.size = value.parse().unwrap_or(format.size),
            "--header" => header = Some(value),
            "--footer" => footer = Some(value),
            "--odd-header" => odd_header = Some(value),
            "--columns" => columns = value.parse::<u8>().ok(),
            "--wrap" => wrap = value.parse::<i32>().ok(),
            other => {
                eprintln!("unknown option {other}");
                std::process::exit(2);
            }
        }
    }
    let [input, output] = args.as_slice() else {
        eprintln!(
            "usage: wnrewrite [--font NAME] [--size N] [--header TEXT] [--footer TEXT] [--odd-header TEXT] \
             [--columns N] [--wrap N] IN OUT"
        );
        std::process::exit(2);
    };
    let data = std::fs::read(input).unwrap_or_else(|e| {
        eprintln!("cannot read {input}: {e}");
        std::process::exit(1);
    });
    let doc = match wn::read(&data) {
        Ok(doc) => doc,
        Err(wn::ReadError::NotWriteNow) => {
            let text = String::from_utf8_lossy(&data);
            let mut doc = Document::default();
            let text = text.strip_suffix('\n').unwrap_or(&text).replace("\r\n", "\n");
            let mut sizes = Vec::new();
            let mut breaks = Vec::new();
            let mut kept = Vec::new();
            let mut notes: Vec<(usize, String)> = Vec::new();
            let lines: Vec<String> = text
                .split('\n')
                .map(|line| {
                    let line = match line.strip_prefix('\x0c') {
                        Some(rest) => {
                            breaks.push(sizes.len());
                            rest
                        }
                        None => line,
                    };
                    let (size, line) = match line.split_once('|') {
                        Some((n, rest)) if n.parse::<u16>().is_ok() => (n.parse().ok(), rest),
                        _ => (None, line),
                    };
                    let line = match line.strip_prefix('~') {
                        Some(rest) => {
                            kept.push(sizes.len());
                            rest
                        }
                        None => line,
                    };
                    let line = match line.split_once('^') {
                        Some((line, note)) => {
                            notes.push((sizes.len(), note.to_owned()));
                            line
                        }
                        None => line,
                    };
                    sizes.push(size);
                    line.to_owned()
                })
                .collect();
            doc.body.insert(Position::new(0, 0), &lines.join("\n"), &format);
            for (p, size) in doc.body.paragraphs.iter_mut().zip(sizes) {
                if let Some(size) = size {
                    let len = p.text().len();
                    p.change_format(0..len, |f| CharFormat { size, ..f.clone() });
                }
            }
            for p in breaks {
                doc.body.paragraphs[p].break_before = Break::Page;
            }
            for p in kept {
                doc.body.paragraphs[p].keep = true;
            }
            // As WriteNow makes them (F3): the reference in Geneva 10 superscript, the note
            // starting with its number field in Geneva 9 superscript, its text in Geneva 10.
            for (p, note) in notes {
                let end = doc.body.paragraphs[p].text().len();
                let reference =
                    CharFormat { size: 10, vertical: VerticalPosition::Superscript(4), ..format.clone() };
                doc.body.paragraphs[p].insert(end, &special::FOOTNOTE.to_string(), &reference);
                let mut story = Story::default();
                let text = CharFormat { size: 10, ..CharFormat::default() };
                story.insert(Position::new(0, 0), &note.replace('|', "\n"), &text);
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
    if let Some(columns) = columns {
        doc.paper.columns = columns;
    }
    if let Some(wrap) = wrap {
        doc.paper.wrap = writethen_core::units::Twips::points(wrap);
    }
    let lab = std::env::var("WRITETHEN_LAB").ok();
    let screen = lab
        .and_then(|lab| std::fs::read_to_string(std::path::Path::new(&lab).join("metrics.txt")).ok())
        .map(|text| ScreenMetrics::parse(&text));
    let metrics: &dyn Metrics = match &screen {
        Some(m) => m,
        None => &Rough,
    };
    if let Err(e) = std::fs::write(output, wn_write::write(&doc, metrics)) {
        eprintln!("cannot write {output}: {e}");
        std::process::exit(1);
    }
}
