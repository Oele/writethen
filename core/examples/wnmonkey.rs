//! wnmonkey SEEDS STEPS [FIRST]: does random things in sessions, as a shell would: typing,
//! keys, clicks, drags, styles, breaks, notes, headers, tables, pictures and horizontal lines. After
//! every step the view is made, and what the session keeps for it must be what it would be anew; every few
//! steps no line may be elsewhere with the icons and signs of Show Markers and Show Invisibles; every few
//! steps all of the document must be on its printed pages, and it must be the same after being written and
//! read, and after Undo and Redo; every second session is in today's habits, and is undone and done again from
//! one end to the other. Says what went wrong with which seed and the steps before it, and then ends
//! with an error; a step that takes more than ten seconds is told and ends it at once. Run that seed again
//! with `wnmonkey 1 STEPS SEED`; with WNMONKEY_TRACE=1 it says each step.

use std::panic;
use std::sync::{Arc, Mutex};

use writethen_core::cluster::is_edge;
use writethen_core::document::{Break, Document, Story};
use writethen_core::format::CharFormat;
use writethen_core::layout::ScreenMetrics;
use writethen_core::navigate::Selection;
use writethen_core::session::{Habits, Session, ViewKind};
use writethen_core::spelling::Words;
use writethen_core::style::{Style, StyleKind};
use writethen_core::view::{Guide, GuideKind, ViewLine};
use writethen_core::{
    document, docx, docx_read, find, format, graphic, layout, navigate, paginate, print, ruler, session,
    table, units, wn2,
};

use random::{Numbers, Trail, parted, step};

#[path = "../src/random.rs"]
mod random;
#[path = "../src/watch.rs"]
mod watch;

static PLACE: Mutex<String> = Mutex::new(String::new());

/// What a screen reader is given goes round the selection, and the text it is told is selected is that.
fn check_reading(s: &Session<&ScreenMetrics>) {
    let reading = s.reading();
    let units: Vec<u16> = reading.text.encode_utf16().collect();
    let selected = &units[reading.selected.clone()];
    let selected = String::from_utf16(selected).expect("whole characters");
    // A word may go on to the next page.
    let (from, to) = (s.selection.start(), s.selection.end());
    if from.paragraph != to.paragraph {
        return;
    }
    let text = &s.story.paragraphs[from.paragraph].text()[from.offset..to.offset];
    if text.chars().count() < 20 && text.chars().all(char::is_alphanumeric) {
        let read = selected.replace('\n', "");
        assert!(text.starts_with(&read) || text.ends_with(&read), "{read:?} is read for {text:?}");
    }
}

/// Whether a line is elsewhere or of another height with what Show Markers and Show Invisibles show, which takes no
/// room (MK3, MK8, G5).
fn signs_take_no_room(s: &mut Session<&ScreenMetrics>) -> Result<(), String> {
    let seen = |s: &mut Session<&ScreenMetrics>, markers: bool, signs: bool| {
        (s.show_markers, s.show_invisibles) = (markers, signs);
        let (all, window) = (s.view(), s.window_view());
        let places = |lines: &[ViewLine]| -> Vec<[f64; 3]> {
            lines.iter().map(|l| [l.top, l.height, l.baseline]).collect()
        };
        let places = [&all.lines, &window.lines, &window.decorations].map(|lines| places(lines));
        let caret = window.caret.map(|caret| (caret.y, caret.height));
        let right = window.pages.iter().map(|page| page.x + page.width).fold(0.0, f64::max);
        // Along a cell they are where that is, which may be beside the page.
        let is_on_page = |g: &Guide| {
            let to = g.rect.x + g.rect.width;
            g.kind == GuideKind::KeptFrom || g.rect.x >= 0.0 && g.rect.width > 0.0 && to <= right
        };
        let off = window.guides.iter().find(|g| !is_on_page(g)).copied();
        let shows_page =
            window.pages.iter().any(|p| p.y < s.scroll + s.window_height && p.y + p.height > s.scroll);
        (places, caret, window.guides.len(), off, shows_page)
    };
    let before = (s.show_markers, s.show_invisibles);
    let plain = seen(s, false, false);
    let mut wrong = None;
    for (markers, signs) in [(true, false), (false, true), (true, true)] {
        let shown = seen(s, markers, signs);
        let what = format!("with markers {markers} and signs {signs}");
        for (here, there) in plain.0.iter().zip(&shown.0) {
            if here != there {
                let at = here.iter().zip(there).position(|(a, b)| a != b);
                let first = at.map(|i| (i, here[i], there[i]));
                let lines = (here.len(), there.len());
                wrong = wrong.or(Some(format!("{what} the lines are elsewhere: {lines:?} {first:?}")));
            }
        }
        if shown.1 != plain.1 {
            wrong = wrong.or(Some(format!("{what} the caret goes from {:?} to {:?}", plain.1, shown.1)));
        }
        let has_some = signs && s.view_kind == ViewKind::Document;
        if shown.3.is_some() || shown.2 > 0 && !has_some || shown.2 == 0 && has_some && shown.4 {
            wrong = wrong.or(Some(format!(
                "{what} {} guides, {:?} on {:?}",
                shown.2,
                shown.3,
                s.document().paper
            )));
        }
    }
    (s.show_markers, s.show_invisibles) = before;
    wrong.map_or(Ok(()), Err)
}

/// What a document has become after being written and read, if it is not the same.
fn round_trip(doc: &Document, metrics: &ScreenMetrics) -> Result<(), String> {
    let bytes = writethen_core::wn_write::write(doc, metrics);
    if let Some(path) = std::env::var_os("WNMONKEY_SAVE") {
        std::fs::write(path, &bytes).map_err(|e| e.to_string())?;
    }
    let back = writethen_core::wn::read(&bytes).map_err(|e| format!("not read back: {e:?}"))?;
    if back.paper != doc.paper || back.numbering != doc.numbering {
        return Err(format!("written and read: {:?} {:?}", back.paper, back.numbering));
    }
    if back.styles != doc.styles {
        let differs = |i: &usize| back.styles.0.get(*i) != doc.styles.0.get(*i);
        let at = (0..256).find(differs).unwrap_or(0);
        return Err(format!("written and read: {:?} {:?}", doc.styles.0.get(at), back.styles.0.get(at)));
    }
    let mut said = doc.clone();
    forget_word(&mut said);
    let window = paginate::PageFrame::of(&doc.paper).window();
    let blocks = writethen_core::wn::main_text_blocks(&bytes).map_err(|e| format!("blocks: {e:?}"))?;
    if blocks.iter().any(|(_, height, _)| f64::from(*height) > window) {
        unkeep_with_table(&mut said, &back);
    }
    if let Some(d) = differ(&said, &back) {
        return Err(format!("written and read: {d}"));
    }
    // WriteNow 2.2 keeps less, but of what is left it loses nothing.
    let older = |doc: &Document| {
        let bytes = wn2::write(doc);
        let read = bytes.map(|bytes| wn2::read(&bytes)).transpose();
        read.map_err(|e| format!("not read back as WriteNow 2.2: {e:?}"))
    };
    // None if a paragraph, with the pictures in it, is too large.
    let Some(first) = older(doc)? else { return Ok(()) };
    let texts = |doc: &Document| -> Vec<String> {
        let of = |story: &Story| {
            let mut story = story.clone();
            story.flatten_tables(false);
            story.text()
        };
        std::iter::once(&doc.body).chain(&doc.footnotes).map(of).collect()
    };
    if texts(&first) != texts(doc) {
        return Err(format!("as WriteNow 2.2: {:?} for {:?}", texts(&first), texts(doc)));
    }
    let second = older(&first)?.ok_or("too large for WriteNow 2.2 the second time")?;
    differ(&first, &second).map_or(Ok(()), |d| Err(format!("as WriteNow 2.2 again: {d}")))
}

/// Takes away what a document of Word says of keeping paragraphs: a file of WriteNow has no place for it.
fn forget_word(doc: &mut Document) {
    fn of(story: &mut Story) {
        for p in &mut story.paragraphs {
            p.keeps_in_word = None;
            p.table_before.iter_mut().flat_map(|t| &mut t.cells).for_each(|cell| of(&mut cell.story));
        }
    }
    let bands = doc.headers.iter_mut().chain(&mut doc.footers).chain(&mut doc.footnotes);
    bands.chain([&mut doc.body]).for_each(of);
}

/// Takes Keep on Same Page off the runs that start with a table where the read document has none: files of
/// the first WriteThen have such runs that nobody asked for, so one that is higher than a page is read as not
/// kept (`wn::read`). On the pages it goes on as if it were not kept anyway.
fn unkeep_with_table(doc: &mut Document, back: &Document) {
    let paragraphs = &mut doc.body.paragraphs;
    let mut from = 0;
    while from < paragraphs.len() {
        let starts = |&i: &usize| paragraphs[i].starts_block(&paragraphs[i - 1]);
        let to = (from + 1..paragraphs.len()).find(starts).unwrap_or(paragraphs.len());
        let gone = back.body.paragraphs.get(from..to).is_some_and(|run| run.iter().all(|p| !p.keep));
        if gone && paragraphs[from].table_before.is_some() {
            paragraphs[from..to].iter_mut().for_each(|p| p.keep = false);
        }
        from = to;
    }
}

/// Whether the window's place is found again in the file the document is saved in, and is the same when
/// that is opened (WP1).
fn place_comes_back(s: &Session<&ScreenMetrics>) -> Result<(), String> {
    let (doc, mut at) = (s.document(), s.place());
    (at.selection, at.scroll, at.main_scroll) = (
        Selection { anchor: at.selection.start(), active: at.selection.end(), goal_x: None },
        at.scroll.round(),
        at.main_scroll.round(),
    );
    // With dates and times as wide as they are in the session.
    let mut fitted = doc.clone();
    writethen_core::wn_write::fit_rows(&mut fitted, s.metrics());
    let bytes = writethen_core::wn_write::write_at(&fitted, s.metrics(), &at);
    if s.saved(&at) != bytes {
        let ours = s.saved(&at);
        let first = ours.iter().zip(&bytes).position(|(a, b)| a != b);
        let count = ours.iter().zip(&bytes).filter(|(a, b)| a != b).count();
        return Err(format!(
            "a session saves it otherwise: {} and {} bytes, {count} differ from {first:?}",
            ours.len(),
            bytes.len()
        ));
    }
    let read = writethen_core::wn::place(&bytes).ok_or("no place in the file")?;
    if read != at {
        return Err(format!("the place read is {read:?} for {at:?}"));
    }
    let back = writethen_core::wn::read(&bytes).map_err(|e| format!("not read back: {e:?}"))?;
    let opened = Session::open_at(back, s.metrics().metrics, &at).place();
    if (opened.view, opened.part, opened.selection) != (at.view, at.part, at.selection) {
        return Err(format!("opened at {opened:?} for {at:?}"));
    }
    Ok(())
}

/// Whether each style is based on none or on one that can be its base: no rings. And whether those of paragraphs
/// have a ruler, by which a file tells them from the others.
fn styles_are_whole(s: &Session<&ScreenMetrics>) -> Result<(), String> {
    let sheet = s.styles();
    let odd = |s: &Style| (s.kind == StyleKind::Paragraph) != s.para.is_some();
    if let Some(style) = sheet.numbers().filter_map(|n| sheet.get(n)).find(|s| odd(s)) {
        return Err(format!(
            "{:?} is of {:?} and has a ruler: {}",
            style.name,
            style.kind,
            style.para.is_some()
        ));
    }
    match sheet.numbers().find(|&n| sheet.get(n).is_some_and(|s| !sheet.can_base(n, s.based_on))) {
        Some(n) => Err(format!("style {n} is based on {:?}", sheet.get(n).map(|s| s.based_on))),
        None => Ok(()),
    }
}

/// Whether all text, and what would be typed now, names a style of characters or none.
fn text_names_styles(s: &Session<&ScreenMetrics>) -> Result<(), String> {
    let (doc, sheet) = (s.document(), s.styles());
    let is_there = |f: &CharFormat| {
        f.style == 0 || sheet.get(f.style).is_some_and(|style| style.kind == StyleKind::Character)
    };
    let mut stories: Vec<&Story> = doc.headers.iter().chain(&doc.footers).chain(&doc.footnotes).collect();
    stories.push(&doc.body);
    while let Some(story) = stories.pop() {
        for p in &story.paragraphs {
            stories.extend(p.table_before.iter().flat_map(|t| &t.cells).map(|c| &c.story));
            if let Some(f) = p.runs().iter().map(|r| &r.format).chain(&p.mark).find(|f| !is_there(f)) {
                return Err(format!("text or mark in style {} of characters: {:?}", f.style, p.text()));
            }
        }
    }
    Ok(())
}

/// Whether the paragraphs of the tables' cells all name their style, as the file has it.
fn cells_name_styles(s: &Session<&ScreenMetrics>) -> Result<(), String> {
    let doc = s.document();
    let stories = doc.headers.iter().chain(&doc.footers).chain(&doc.footnotes).chain([&doc.body]);
    let tables = stories.flat_map(|s| &s.paragraphs).filter_map(|p| p.table_before.as_ref());
    let mut paragraphs = tables.flat_map(|t| &t.cells).flat_map(|c| &c.story.paragraphs);
    match paragraphs.find(|p| p.format.style == 0 || p.keep || p.keep_anew) {
        Some(p) => Err(format!("a cell's paragraph without a style, or kept: {:?}", p.text())),
        None => Ok(()),
    }
}

/// Whether the selection's ends lie in the text being edited, and nothing begins or ends inside of what
/// is one character for a reader.
fn selection_in_text(s: &Session<&ScreenMetrics>) -> Result<(), String> {
    for at in [s.selection.anchor, s.selection.active] {
        let text = s.story.paragraphs.get(at.paragraph).map(|p| p.text());
        if text.is_none_or(|t| !t.is_char_boundary(at.offset)) {
            return Err(format!("the selection ends outside the text, at {at:?}: {text:?}"));
        }
        if !is_edge(text.unwrap_or_default(), at.offset) {
            return Err(format!("the selection ends inside a character, at {at:?}: {text:?}"));
        }
    }
    let layout = s.layout();
    for (p, lines) in s.story.paragraphs.iter().zip(&layout.paragraphs) {
        let mut runs = p.runs().iter().scan(0, |at, run| {
            *at += run.len;
            Some(*at)
        });
        let mut edges = lines.iter().flat_map(|l| l.edges.iter().map(|e| e.0));
        let inside = |at: usize| !is_edge(p.text(), at);
        if let Some(at) = runs.find(|&at| inside(at)).or_else(|| edges.find(|&at| inside(at))) {
            return Err(format!("a run or a place in a line at {at}, inside a character: {:?}", p.text()));
        }
    }
    Ok(())
}

/// The first place where two documents' descriptions differ.
fn differ(a: &Document, b: &Document) -> Option<String> {
    // The first header and footer are those of a document without any, which a file always has.
    let own = |bands: &[Story]| format!("{:?}", bands.iter().skip(1).collect::<Vec<_>>());
    let all = |d: &Document| {
        let mut body = d.body.clone();
        // A table and the paragraph after it are kept together, whether that says so or not, and a run
        // starts anew only where one is before it.
        let edges: Vec<bool> = std::iter::once(true)
            .chain(body.paragraphs.windows(2).map(|p| p[1].starts_block(&p[0])))
            .chain([true])
            .collect();
        for i in 0..body.paragraphs.len() {
            let p = &mut body.paragraphs[i];
            p.keep &= p.table_before.is_none() || !edges[i] || !edges[i + 1];
        }
        for i in 0..body.paragraphs.len() {
            let after_kept = i > 0 && body.paragraphs[i - 1].keep;
            let p = &mut body.paragraphs[i];
            p.keep_anew &= p.keep && after_kept && p.break_before == Break::None;
        }
        format!("{body:?} {:?} {} {}", d.footnotes, own(&d.headers), own(&d.footers))
    };
    parted(&all(a), &all(b))
}

fn main() {
    let mut args = std::env::args().skip(1).filter_map(|n| n.parse::<usize>().ok());
    let (seeds, steps, first) =
        (args.next().unwrap_or(100), args.next().unwrap_or(200), args.next().unwrap_or(1));
    let lab = std::env::var("WRITETHEN_LAB").expect("WRITETHEN_LAB");
    let metrics =
        std::fs::read_to_string(std::path::Path::new(&lab).join("metrics.txt")).expect("metrics.txt");
    let metrics = ScreenMetrics::parse(&metrics);
    // Few enough that most of the text is wrong, and near enough to it for guesses.
    let words = Arc::new(Words::parse("the\nquick\nbrow\nfix\njump\nx\ny\nxa\ncafe\n"));
    // What each step did and where a panic came from, for a session that went wrong.
    let trace = std::env::var_os("WNMONKEY_TRACE").is_some();
    panic::set_hook(Box::new(move |info| {
        *PLACE.lock().unwrap() = info.to_string().replace('\n', " ");
        if trace {
            eprintln!("{}", std::backtrace::Backtrace::force_capture());
        }
    }));
    let watch = watch::Watch::new(std::time::Duration::from_secs(10));
    let mut wrong = 0;
    for seed in first..first + seeds {
        let mut numbers = Numbers::new(seed as u64);
        let mut log: Vec<String> = Vec::new();
        let mut session = Session::new(&metrics);
        session.set_words(words.clone());
        // Every second one in today's habits, where each step is one of many to undo.
        let today = seed % 2 == 0;
        if today {
            session.set_habits(Habits::Today);
        }
        let mut trail = Trail::default();
        let outcome = panic::catch_unwind(panic::AssertUnwindSafe(|| {
            for k in 0..steps {
                watch.on(format!("seed {seed}, step {k}, after {:?}", log.last()));
                log.push("?".to_owned());
                let done = if today {
                    trail.follow(&mut session, |s| step(s, &mut numbers))?
                } else {
                    step(&mut session, &mut numbers)
                };
                *log.last_mut().unwrap() = done;
                if trace {
                    let (a, b) = (session.selection.anchor, session.selection.active);
                    let ends = format!("{}:{} to {}:{}", a.paragraph, a.offset, b.paragraph, b.offset);
                    let last = log.last().unwrap();
                    println!("{k:4} {last}  [{ends}, {}, {:?}]", session.undo_item(), session.alert);
                }
                selection_in_text(&session)?;
                // The minutes go by, and what is kept of the last step is what it would be anew.
                if k % 7 == 6 {
                    let clock = session.clock();
                    session
                        .set_clock(writethen_core::clock::Clock { minute: (clock.minute + 1) % 60, ..clock });
                }
                session.check_kept();
                check_reading(&session);
                if k % 5 == 4 {
                    signs_take_no_room(&mut session)?;
                }
                let _ = session.window_view();
                cells_name_styles(&session)?;
                styles_are_whole(&session)?;
                text_names_styles(&session)?;
                if k % 10 == 9 {
                    let doc = session.document();
                    if doc.body.notes() != doc.footnotes.len() {
                        let (refs, notes) = (doc.body.notes(), doc.footnotes.len());
                        return Err(format!("references and notes: {refs} and {notes}"));
                    }
                    if let Some(first) = writethen_core::whole::missing(&doc, &metrics).first() {
                        return Err(format!("not all of it is printed: {first}"));
                    }
                    round_trip(&doc, &metrics)?;
                    place_comes_back(&session)?;
                    if today {
                        continue;
                    }
                    log.push("undo, redo".to_owned());
                    session.undo();
                    selection_in_text(&session)?;
                    session.undo();
                    selection_in_text(&session)?;
                    if let Some(d) = differ(&doc.unchosen(), &session.document().unchosen()) {
                        return Err(format!("Undo and Redo: {d}"));
                    }
                }
            }
            if today { trail.back_and_on(&mut session) } else { Ok(()) }
        }));
        let what = match outcome {
            Ok(Ok(())) => continue,
            Ok(Err(e)) => e,
            Err(_) => PLACE.lock().unwrap().clone(),
        };
        wrong += 1;
        println!(
            "seed {seed}, step {}: {what}\n    after: {}",
            log.len(),
            log[log.len().saturating_sub(60)..].join(" | ")
        );
    }
    println!("{seeds} sessions of {steps} steps, {wrong} went wrong");
    if wrong > 0 {
        std::process::exit(1);
    }
}
