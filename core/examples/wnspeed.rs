//! wnspeed PAGES [OUT]: how long the core takes over what people do in a document of that many pages,
//! made up of paragraphs with styles, notes, tables and pictures, and how much memory. OUT gets the
//! document, to open it in the shells. With WNSPEED_TODAY=1 in today's habits, with many steps to undo.

use std::fmt::Write as _;
use std::sync::Arc;
use std::time::Instant;

use writethen_core::document::{Document, Paragraph, Story, special};
use writethen_core::format::{Alignment, CharFormat, ParaFormat, VerticalPosition};
use writethen_core::graphic::Graphic;
use writethen_core::layout::Metrics;
use writethen_core::session::{Habits, Session, StyleCommand, ViewKind};
use writethen_core::table::{self, Format};
use writethen_core::{wn, wn_write};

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

/// About so many pages: a heading on every second one, a note on each, a table on every tenth and a
/// picture on every fifteenth.
fn made_up(pages: usize) -> Document {
    let mut n = Numbers(0x2545_f491_4f6c_dd1d);
    let plain = CharFormat::default();
    let bold = CharFormat { bold: true, ..plain.clone() };
    let italic = CharFormat { italic: true, ..plain.clone() };
    let heading = CharFormat { size: 18, bold: true, font: "Helvetica".to_owned(), ..plain.clone() };
    let number = CharFormat { size: 9, vertical: VerticalPosition::Superscript(4), ..plain.clone() };
    let small = CharFormat { size: 10, ..plain.clone() };
    let mut doc = Document::default();
    let mut paragraphs = Vec::new();
    for page in 0..pages {
        if page % 2 == 0 {
            let format = ParaFormat { alignment: Alignment::Center, ..ParaFormat::default() };
            paragraphs.push(Paragraph::new(&n.words(4), heading.clone(), format));
        }
        for k in 0..6 {
            let alignment = if k % 2 == 0 { Alignment::Left } else { Alignment::Justify };
            let mut p = Paragraph::new("", plain.clone(), ParaFormat { alignment, ..ParaFormat::default() });
            for format in [&plain, &bold, &plain, &italic, &plain] {
                let end = p.text().len();
                p.insert(end, &(n.words(16) + " "), format);
            }
            if k == 2 {
                let end = p.text().len();
                p.insert(end, &special::FOOTNOTE.to_string(), &number);
                let mut note = Paragraph::new(&n.words(20), small.clone(), ParaFormat::default());
                note.insert(0, &special::FOOTNOTE_NUMBER.to_string(), &number);
                doc.footnotes.push(Story { paragraphs: vec![note] });
            }
            if k == 3 && page % 10 == 3 {
                let empty = Paragraph::new("", plain.clone(), ParaFormat::default());
                let mut made = table::new_table(3, 5, Format(1), 468, &empty, &Rough);
                let rows = (0..5).map(|_| {
                    (0..3)
                        .map(|_| Paragraph::new(&n.words(2), plain.clone(), ParaFormat::default()))
                        .collect()
                });
                table::fill(&mut made, 3, rows.collect(), &empty);
                table::refit(&mut made, &Rough, &[]);
                p.table_before = Some(Box::new(made));
            }
            if k == 4 && page % 15 == 4 {
                let pixels: Vec<u8> = (0..4 * 200 * 100).map(|_| n.next(256) as u8).collect();
                let picture = Graphic::from_rgba(200, 100, &pixels, (200, 100)).expect("a picture");
                p.insert_graphic(0, Arc::new(picture), &plain);
            }
            paragraphs.push(p);
        }
    }
    doc.body.paragraphs = paragraphs;
    doc
}

fn memory(what: &str) -> usize {
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let line = status.lines().find(|line| line.starts_with(what));
    line.and_then(|line| line.split_whitespace().nth(1)).and_then(|n| n.parse::<usize>().ok()).unwrap_or(0)
        / 1024
}

/// Does it so many times, the view being made each time, and says how long the usual and the longest took.
fn time(name: &str, times: usize, s: &mut Session<Rough>, mut what: impl FnMut(&mut Session<Rough>, usize)) {
    let mut took: Vec<(f64, f64)> = (0..times)
        .map(|k| {
            let from = Instant::now();
            what(s, k);
            let done = from.elapsed().as_secs_f64();
            std::hint::black_box(s.window_view());
            (1000.0 * from.elapsed().as_secs_f64(), 1000.0 * done)
        })
        .collect();
    took.sort_by(|a, b| a.0.total_cmp(&b.0));
    let ((usual, of_it), (longest, _)) = (took[took.len() / 2], took[took.len() - 1]);
    println!(
        "{name:<34} {usual:8.1} ms, of it {of_it:7.1} without the view; {longest:8.1} at most; {} MB",
        memory("VmRSS")
    );
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let pages = args.first().and_then(|n| n.parse().ok()).unwrap_or(300);
    // As many pages as asked for, by how many the first try comes to.
    let mut per_page = 1.0;
    let mut doc = made_up(pages);
    for _ in 0..2 {
        let made = Session::open(doc, Rough).page_view().pages.len();
        per_page *= pages as f64 / made as f64;
        doc = made_up((pages as f64 * per_page).round().max(1.0) as usize);
    }
    let bytes = wn_write::write(&doc, &Rough);
    drop(doc);
    if let Some(out) = args.get(1) {
        std::fs::write(out, &bytes).expect("OUT");
    }
    println!("{} KB; {} MB", bytes.len() / 1024, memory("VmRSS"));

    let from = Instant::now();
    let doc = wn::read(&bytes).expect("a document");
    let read = from.elapsed();
    let mut session = Session::open(doc, Rough);
    let opened = from.elapsed();
    let view = session.view();
    println!(
        "read {read:.0?}, opened {opened:.0?}, first view {:.0?}: {} lines on {} pages; {} MB",
        from.elapsed(),
        view.lines.len(),
        view.pages.len(),
        memory("VmRSS")
    );
    drop(view);
    let s = &mut session;
    s.window_height = 700.0;
    let today = std::env::var_os("WNSPEED_TODAY").is_some();
    if today {
        s.set_habits(Habits::Today);
    }

    let go = |s: &mut Session<Rough>, p: usize| {
        let top = s.page_view().pages[p];
        s.scroll_to(top);
        s.click_view(200.0, top + 300.0, 1);
        s.release();
    };
    go(s, pages / 2);
    time("a letter in the middle", 40, s, |s, _| s.type_text("n"));
    time("a space in the middle", 10, s, |s, _| s.type_text(" "));
    time("Return in the middle", 10, s, |s, _| s.key("Return").expect("a key"));
    time("BackSpace in the middle", 10, s, |s, _| s.key("BackSpace").expect("a key"));
    time("an arrow", 10, s, |s, _| s.key("Right").expect("a key"));
    time("a click", 10, s, |s, _| go(s, pages / 2));
    time("Undo of typing", 10, s, |s, _| s.key("alt+z").expect("a key"));
    time("scrolling", 40, s, |s, k| s.scrolled(100.0 + 60.0 * k as f64));
    go(s, 0);
    time("a letter at the start", 20, s, |s, _| s.type_text("n"));
    time("Return at the start", 10, s, |s, _| s.key("Return").expect("a key"));
    s.show(ViewKind::Footnotes);
    time("a letter in a note", 20, s, |s, _| s.type_text("n"));
    s.show(ViewKind::Document);
    (s.find.find_text, s.find.replace_text) = ("machine".to_owned(), "engine".to_owned());
    time("Find Again", 10, s, |s, _| s.find_next());
    time("Replace All", 2, s, |s, _| {
        s.replace_all();
        s.key("Return").expect("the alert's OK");
        std::mem::swap(&mut s.find.find_text, &mut s.find.replace_text);
    });
    time("Select All", 2, s, |s, _| s.key("alt+a").expect("a key"));
    time("another font for all", 4, s, |s, k| s.font(["Times", "Geneva"][k % 2]));
    time("bold for all", 4, s, |s, _| s.style(StyleCommand::Bold));
    time("Undo of that", 4, s, |s, _| s.undo());
    time("Copy of all", 2, s, |s, _| s.copy());
    time("Cut of all and Undo", 2, s, |s, k| if k == 0 { s.cut() } else { s.undo() });
    time("Page Setup", 2, s, |s, k| {
        let mut setup = s.page_setup();
        setup.paper.columns = [2, 1][k % 2];
        assert!(s.set_page_setup(setup));
    });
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
        let much = what(s);
        println!(
            "{name:<34} {:8.1} ms ({much}); {} MB",
            1000.0 * from.elapsed().as_secs_f64(),
            memory("VmRSS")
        );
    }
    if today {
        let steps = |s: &Session<Rough>| {
            let [undo, redo] = s.steps();
            println!("{undo} steps to undo, {redo} to redo; {} MB", memory("VmRSS"));
        };
        steps(s);
        time("a word somewhere", 600, s, |s, k| {
            if k % 5 == 0 {
                go(s, k * 7 % pages);
            }
            s.type_text("n ");
        });
        steps(s);
        time("undoing them", 600, s, |s, _| s.undo());
        time("doing them again", 600, s, |s, _| s.redo());
        s.key("alt+a").expect("a key");
        time("bold for all, 20 times", 20, s, |s, _| s.style(StyleCommand::Bold));
        steps(s);
    }
    println!("at most {} MB", memory("VmHWM"));
}
