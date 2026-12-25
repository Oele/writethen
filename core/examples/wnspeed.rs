//! wnspeed PAGES [OUT]: how long the core takes over what people do in a book of that many pages, and how
//! much memory. The book is made up: chapters that start a page, with a header of their own and its page
//! number, headings, quotations, bold and italic words, two notes on a page, tables and pictures. OUT
//! gets it, to open it in the shells. The computer has other work too: of a few runs the least time counts.

use std::alloc::{GlobalAlloc, Layout, System};
use std::fmt::Write as _;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use writethen_core::document::{Break, Document, Paragraph, Story, special};
use writethen_core::format::{Alignment, CharFormat, ParaFormat, VerticalPosition};
use writethen_core::graphic::Graphic;
use writethen_core::layout::Metrics;
use writethen_core::print::Part;
use writethen_core::session::{Habits, Session, StyleCommand, ViewKind};
use writethen_core::spelling::Words;
use writethen_core::style::{self, Style, StyleSheet};
use writethen_core::table::{self, Format};
use writethen_core::units::Twips;
use writethen_core::{wn, wn_write};

/// Counts the bytes that are in use, now and at most.
struct Counting;

static NOW: AtomicUsize = AtomicUsize::new(0);
static MOST: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let now = NOW.fetch_add(layout.size(), Ordering::Relaxed) + layout.size();
        MOST.fetch_max(now, Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, at: *mut u8, layout: Layout) {
        NOW.fetch_sub(layout.size(), Ordering::Relaxed);
        unsafe { System.dealloc(at, layout) }
    }
}

#[global_allocator]
static COUNTING: Counting = Counting;

fn megabytes(of: &AtomicUsize) -> f64 {
    of.load(Ordering::Relaxed) as f64 / f64::from(1 << 20)
}

/// Widths that differ as a font's do, from the character's number.
struct Rough;

impl Metrics for Rough {
    fn advance(&self, f: &CharFormat, c: char) -> f64 {
        let wide = if matches!(c, 'i' | 'l' | 'j' | 't' | 'f' | 'r' | ' ' | '.') { 4 } else { 7 };
        f64::from(wide * i32::from(f.size)) / 12.0 + f64::from(u8::from(f.bold))
    }
}

const WORDS: [&str; 24] = [
    "the", "of", "river", "and", "a", "window", "letter", "in", "over", "machine", "paper", "is", "quiet",
    "to", "yellow", "printer", "it", "garden", "between", "for", "morning", "with", "another", "that",
];

/// The same numbers every run.
struct Numbers(u64);

impl Numbers {
    fn next(&mut self, below: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % below as u64) as usize
    }

    fn words(&mut self, count: usize) -> String {
        let mut text = String::new();
        for k in 0..count {
            let word = WORDS[self.next(WORDS.len())];
            let end = if k + 1 == count { "." } else { " " };
            let _ = write!(text, "{word}{end}");
        }
        text
    }
}

/// The number of the first style that is the book's own.
const CHAPTER: u8 = style::TABLE + 1;
const PAGES_OF_A_CHAPTER: usize = 20;

/// The book's own styles: Chapter, Heading and Quotation.
fn styles() -> StyleSheet {
    let mut sheet = StyleSheet::default();
    let large = |size| CharFormat { size, bold: true, font: "Helvetica".to_owned(), ..CharFormat::default() };
    let centred = ParaFormat { alignment: Alignment::Center, ..ParaFormat::default() };
    let sides = Twips::points(108);
    let inside =
        ParaFormat { left_margin: sides, first_line: sides, right_margin: sides, ..ParaFormat::default() };
    let small = CharFormat { size: 10, ..CharFormat::default() };
    sheet.0.extend([
        Some(Style::paragraph("Chapter", &large(24), &centred)),
        Some(Style::paragraph("Heading", &large(14), &ParaFormat::default())),
        Some(Style::paragraph("Quotation", &small, &inside)),
    ]);
    sheet
}

/// About so many pages.
fn book(pages: usize) -> Document {
    let mut n = Numbers(0x2545_f491_4f6c_dd1d);
    let mut doc = Document { styles: styles(), ..Document::default() };
    let of_style = |number: u8, text: &str| {
        let style = doc.styles.get(number).expect("one of the book's");
        let format = ParaFormat { style: number, ..style.para.clone().expect("a ruler") };
        Paragraph::new(text, style.chars.clone(), format)
    };
    let plain = CharFormat::default();
    let bold = CharFormat { bold: true, ..plain.clone() };
    let italic = CharFormat { italic: true, ..plain.clone() };
    let raised = VerticalPosition::Superscript(4);
    let reference =
        CharFormat { size: 10, vertical: raised, style: style::FOOTNOTE_REFERENCE, ..plain.clone() };
    let number = CharFormat { size: 9, style: style::FOOTNOTE_NUMBER, ..reference.clone() };
    let small = CharFormat { size: 10, ..plain.clone() };
    let none = Twips(0);
    let in_cell =
        ParaFormat { left_margin: none, first_line: none, right_margin: none, ..ParaFormat::default() };
    let empty = Paragraph::new("", plain.clone(), in_cell.clone());
    let (mut paragraphs, mut headers, mut footnotes) = (Vec::new(), vec![Story::default()], Vec::new());
    for page in 0..pages {
        if page % PAGES_OF_A_CHAPTER == 0 {
            let title = n.words(3);
            let mut p = of_style(CHAPTER, &format!("{}{title}", special::HEADER));
            if page > 0 {
                p.break_before = Break::Page;
            }
            paragraphs.push(p);
            let header = Paragraph::new(
                &format!("{title}\t{}", special::PAGE_NUMBER),
                plain.clone(),
                ParaFormat { style: style::HEADER, ..ParaFormat::default() },
            );
            headers.push(Story { paragraphs: vec![header] });
        } else if page % 2 == 0 {
            paragraphs.push(of_style(CHAPTER + 1, &n.words(4)));
        }
        for k in 0..6 {
            let alignment = if page % 40 < 20 { Alignment::Left } else { Alignment::Justify };
            let mut p = Paragraph::new("", plain.clone(), ParaFormat { alignment, ..ParaFormat::default() });
            if k == 3 && page % 4 == 1 {
                p = of_style(CHAPTER + 2, &n.words(60));
            } else {
                for format in [&plain, &bold, &plain, &italic, &plain] {
                    let end = p.text().len();
                    p.insert(end, &(n.words(16) + " "), format);
                }
            }
            if k == 1 || k == 4 || k == 0 && page % 4 == 1 {
                let end = p.text().len();
                p.insert(end, &special::FOOTNOTE.to_string(), &reference);
                let format = ParaFormat { style: style::FOOTNOTE, ..ParaFormat::default() };
                let mut note = Paragraph::new(&n.words(20), small.clone(), format);
                note.insert(0, &special::FOOTNOTE_NUMBER.to_string(), &number);
                footnotes.push(Story { paragraphs: vec![note] });
            }
            if k == 3 && page % 10 == 3 {
                let mut made = table::new_table(3, 5, Format(1), 468, &empty, &Rough);
                let rows = (0..5).map(|_| {
                    (0..3).map(|_| Paragraph::new(&n.words(2), plain.clone(), in_cell.clone())).collect()
                });
                table::fill(&mut made, 3, rows.collect(), &empty);
                table::refit(&mut made, &Rough, &[]);
                p.table_before = Some(Box::new(made));
            }
            if k == 2 && page % 15 == 4 {
                let pixels: Vec<u8> = (0..4 * 200 * 100).map(|_| n.next(256) as u8).collect();
                let picture = Graphic::from_rgba(200, 100, &pixels, (200, 100)).expect("a picture");
                p.insert_graphic(0, Arc::new(picture), &plain);
            }
            paragraphs.push(p);
        }
    }
    doc.body.paragraphs = paragraphs;
    (doc.headers, doc.footnotes) = (headers, footnotes);
    doc
}

/// Says how long something took, in milliseconds: what it usually takes with the view after it, without that,
/// and at most. And what is in use then.
fn say(name: &str, usual: f64, without: f64, longest: f64) {
    println!("{name:<36} {usual:9.2} {without:9.2} {longest:9.2} {:8.1} MB", megabytes(&NOW));
}

fn since(from: Instant) -> f64 {
    1000.0 * from.elapsed().as_secs_f64()
}

/// Does it so many times, the view being made each time.
fn time(name: &str, times: usize, s: &mut Session<Rough>, mut what: impl FnMut(&mut Session<Rough>, usize)) {
    let mut took: Vec<(f64, f64)> = (0..times)
        .map(|k| {
            let from = Instant::now();
            what(s, k);
            let without = since(from);
            std::hint::black_box(s.window_view());
            (since(from), without)
        })
        .collect();
    took.sort_by(|a, b| a.0.total_cmp(&b.0));
    let ((usual, without), longest) = (took[took.len() / 2], took[took.len() - 1].0);
    say(name, usual, without, longest);
}

/// The same, once, and then Undo and Redo of it, each twice.
fn step(name: &str, s: &mut Session<Rough>, what: impl FnOnce(&mut Session<Rough>)) {
    let before = s.steps()[0];
    let mut what = Some(what);
    time(name, 1, s, |s, _| what.take().expect("once")(s));
    assert_eq!(s.steps()[0], before + 1, "{name} is a step");
    let mut taken = Vec::new();
    for again in [false, true, false, true] {
        let from = Instant::now();
        if again {
            s.redo()
        } else {
            s.undo()
        };
        let without = since(from);
        std::hint::black_box(s.window_view());
        taken.push((since(from), without));
    }
    for (k, what) in ["  Undo", "  Redo"].iter().enumerate() {
        let least = if taken[k].0 < taken[k + 2].0 { taken[k] } else { taken[k + 2] };
        say(what, least.0, least.1, taken[k].0.max(taken[k + 2].0));
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let pages = args.first().and_then(|n| n.parse().ok()).unwrap_or(200);
    // As many pages as asked for, by how many the first try comes to.
    let mut per_page = 1.0;
    let mut doc = book(pages);
    for _ in 0..2 {
        let made = Session::open(doc, Rough).page_view().pages.len();
        per_page *= pages as f64 / made as f64;
        doc = book((pages as f64 * per_page).round().max(1.0) as usize);
    }
    let bytes = wn_write::write(&doc, &Rough);
    drop(doc);
    if let Some(out) = args.get(1) {
        std::fs::write(out, &bytes).expect("OUT");
    }

    let from = Instant::now();
    let doc = wn::read(&bytes).expect("a document");
    let read = since(from);
    let (paragraphs, notes) = (doc.body.paragraphs.len(), doc.footnotes.len());
    let text: usize = doc.body.paragraphs.iter().map(|p| p.text().len()).sum();
    let mut session = Session::open(doc, Rough);
    let s = &mut session;
    s.window_height = 700.0;
    s.set_habits(Habits::Today);
    std::hint::black_box(s.window_view());
    let opened = since(from);
    let view = s.view();
    println!(
        "{} pages, {} lines, {paragraphs} paragraphs, {} KB of text, {notes} notes, a file of {} KB\n",
        view.pages.len(),
        view.lines.len(),
        text / 1024,
        bytes.len() / 1024
    );
    drop(view);
    println!("{:<36} {:>9} {:>9} {:>9} {:>11}", "ms", "usual", "no view", "at most", "in use");
    say("open and show", opened, read, opened);

    let go = |s: &mut Session<Rough>, p: usize| {
        let top = s.page_view().pages[p];
        s.scroll_to(top);
        // Not in a table.
        for down in [300.0, 380.0, 460.0] {
            s.click_view(200.0, top + down, 1);
            s.release();
            if s.place().part == Part::Body {
                break;
            }
        }
    };
    let pages = s.page_view().pages.len();
    let places = [("the start", 0), ("the middle", pages / 2), ("the end", pages - 1)];
    for (name, page) in places {
        go(s, page);
        time(&format!("a letter at {name}"), 25, s, |s, _| s.type_text("n"));
    }
    go(s, pages / 2);
    time("a space", 15, s, |s, _| s.type_text(" "));
    time("BackSpace", 15, s, |s, _| s.key("BackSpace").expect("a key"));
    step("Return", s, |s| s.key("Return").expect("a key"));
    time("an arrow", 15, s, |s, _| s.key("Right").expect("a key"));
    time("a click", 15, s, |s, _| go(s, pages / 2));
    time("scrolling", 40, s, |s, k| s.scrolled(100.0 + 60.0 * k as f64));
    time("Go to Page: the last", 4, s, |s, k| s.go_to_page([pages, 1][k % 2]));
    s.show(ViewKind::Footnotes);
    time("a letter in Footnote View", 15, s, |s, _| s.type_text("n"));
    s.show(ViewKind::Document);

    go(s, 1);
    for _ in 0..7 {
        s.key("super+shift+Down").expect("a key");
    }
    s.copy();
    go(s, pages / 2);
    step("Paste of a page", s, |s| s.paste());
    step("Body Style changed", s, |s| {
        s.open_style(style::BODY);
        s.size(13);
        s.key("Return").expect("the dialog's OK");
    });
    s.undo();
    go(s, pages - 1);
    s.type_text("zebra");
    s.key("super+Up").expect("a key");
    s.key("alt+Up").expect("a key");
    go(s, 0);
    s.find.find_text = "zebra".to_owned();
    time("Find, at the end of the text", 3, s, |s, _| {
        s.selection =
            writethen_core::navigate::Selection::caret(writethen_core::document::Position::new(0, 0));
        s.find_next();
        assert!(!s.selection.is_empty(), "it is there");
    });
    (s.find.find_text, s.find.replace_text) = ("machine".to_owned(), "engine".to_owned());
    step("Replace All", s, |s| {
        s.replace_all();
        s.key("Return").expect("the alert's OK");
    });
    s.key("alt+a").expect("a key");
    time("Select All", 3, s, |s, _| s.key("alt+a").expect("a key"));
    step("bold for all", s, |s| s.style(StyleCommand::Bold));
    step("another font for all", s, |s| s.font("Times"));
    step("Cut of all", s, |s| s.cut());
    s.undo();
    step("Page Setup: two columns", s, |s| {
        let mut setup = s.page_setup();
        setup.paper.columns = 2;
        assert!(s.set_page_setup(setup));
    });
    while s.steps()[0] > 0 {
        s.undo();
    }

    let list = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../words/english.txt"));
    let from = Instant::now();
    s.set_words(Arc::new(Words::parse(&list.expect("the list of words"))));
    say("the list of words", since(from), since(from), since(from));
    go(s, 0);
    s.open_spelling();
    time("Check Spelling, nothing wrong", 3, s, |s, _| s.check_spelling());
    s.close_spelling();
    for page in (0..pages).step_by(pages / 50) {
        go(s, page);
        s.type_text(" mispeled ");
    }
    go(s, 0);
    s.open_spelling();
    time("Check, 50 wrong words, for each", 50, s, |s, _| s.check_spelling());
    s.close_spelling();
    while s.steps()[0] > 0 {
        s.undo();
    }

    for (name, what) in [
        (
            "saving, or a copy for recovery",
            (|s| wn_write::write(&s.document(), s.metrics()).len()) as fn(&Session<Rough>) -> usize,
        ),
        ("printing all pages", |s| writethen_core::print::print(&s.document(), s.metrics()).len()),
        ("export as RTF", |s| s.export_rtf(&|_| None).len()),
        ("Count", |s| s.count().words),
    ] {
        let from = Instant::now();
        std::hint::black_box(what(s));
        let took = since(from);
        say(name, took, took, took);
    }

    // What was undone goes with the first word, and what was kept of it with the second.
    for page in [0, pages - 1] {
        go(s, page);
        s.type_text("n ");
        std::hint::black_box(s.window_view());
    }
    let mut before = megabytes(&NOW);
    let mut more = |s: &Session<Rough>, what: &str| {
        let now = megabytes(&NOW);
        println!("{} steps to undo, {what}: {:.1} MB more in use", s.steps()[0], now - before);
        before = now;
    };
    time("a word somewhere", 1000, s, |s, k| {
        go(s, k * 7 % pages);
        s.type_text("n ");
    });
    more(s, "1000 words here and there");
    time("undoing them", 1000, s, |s, _| s.undo());
    time("doing them again", 1000, s, |s, _| s.redo());
    more(s, "undone and done again");
    s.key("alt+a").expect("a key");
    time("bold for all, 20 times", 20, s, |s, _| s.style(StyleCommand::Bold));
    more(s, "20 changes of all the text");
    println!("at most {:.1} MB in use", megabytes(&MOST));
}
