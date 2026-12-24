//! wnmonkey SEEDS STEPS [FIRST]: does random things in sessions, as a shell would: typing,
//! keys, clicks, drags, styles, breaks, notes, headers, tables, pictures and horizontal lines. After
//! every step the view is made, and what the session keeps for it must be what it would be anew; every few
//! steps all of the document must be on its printed pages, and it must be the same after being written and
//! read, and after Undo and Redo. Says what went wrong with which seed and the steps before it, and then ends
//! with an error; a step that takes more than ten seconds is told and ends it at once. Run that seed again
//! with `wnmonkey 1 STEPS SEED`; with WNMONKEY_TRACE=1 it says each step.

use std::panic;
use std::sync::{Arc, Mutex};

use writethen_core::cluster::is_edge;
use writethen_core::document::{Break, Document, Paper, Story};
use writethen_core::find::FindOptions;
use writethen_core::format::{Alignment, Rgb};
use writethen_core::graphic::{Graphic, HorizontalLine};
use writethen_core::layout::ScreenMetrics;
use writethen_core::navigate::Selection;
use writethen_core::paginate;
use writethen_core::session::{Case, Session, StyleCommand, TableItem, ViewKind};
use writethen_core::spelling::Words;
use writethen_core::table::line;
use writethen_core::units::Twips;
use writethen_core::wn2;

#[path = "../src/watch.rs"]
mod watch;

static PLACE: Mutex<String> = Mutex::new(String::new());

/// A small generator of the same numbers every run (xorshift).
struct Numbers {
    state: u64,
    /// A document to put in the text later.
    kept: Document,
    /// What Revert goes back to.
    saved: Option<(Document, Selection)>,
}

impl Numbers {
    fn next(&mut self, below: usize) -> usize {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 7;
        self.state ^= self.state << 17;
        (self.state % below.max(1) as u64) as usize
    }

    fn of<T: Copy>(&mut self, list: &[T]) -> T {
        list[self.next(list.len())]
    }
}

const KEYS: [&str; 36] = [
    "Return",
    "BackSpace",
    "Delete",
    "Tab",
    "shift+Tab",
    "Left",
    "Right",
    "Up",
    "Down",
    "alt+Left",
    "alt+Right",
    "alt+Up",
    "alt+Down",
    "super+Left",
    "super+Right",
    "super+Up",
    "super+Down",
    "shift+Left",
    "shift+Right",
    "shift+Up",
    "shift+Down",
    "shift+alt+Left",
    "shift+alt+Right",
    "shift+super+Left",
    "shift+super+Right",
    "super+BackSpace",
    "alt+a",
    "alt+b",
    "alt+i",
    "alt+h",
    "alt+l",
    "alt+x",
    "alt+c",
    "alt+v",
    "alt+z",
    "alt+period",
];
const WORDS: [&str; 20] = [
    "a",
    "→",
    "Łódź ? ",
    "Привет 😀",
    " ",
    "Alpha bravo ",
    "\"quoted\"",
    "x-y",
    "caf\u{e9}",
    "supercalifragilistic ",
    "1.5",
    "the quick brown fox jumps ",
    // What is one character for a reader and several for Unicode, and parts of such.
    "👨\u{200d}👩\u{200d}👧",
    "🇳🇱🇧🇪",
    "👍🏽 x\u{301}y",
    "\u{1112}\u{1161}\u{11ab}",
    "\u{301}",
    "\u{200d}",
    "👩",
    "🇳",
];

fn step(s: &mut Session<&ScreenMetrics>, n: &mut Numbers) -> String {
    let (x, y) = (n.next(620) as f64, n.next(900) as f64);
    match n.next(65) {
        0..=9 => {
            let word = n.of(&WORDS);
            // Now and then as a leader: before Tab is let go.
            if n.next(8) == 0 {
                let _ = s.key("Tab");
                s.tab_held = true;
            }
            s.type_text(word);
            let held = std::mem::take(&mut s.tab_held);
            format!("type {word:?}{}", if held { " while Tab is held" } else { "" })
        }
        10..=19 => {
            let key = n.of(&KEYS);
            let _ = s.key(key);
            format!("key {key}")
        }
        63 | 64 => {
            // A screen reader puts the insertion point somewhere, or selects.
            let count = s.reading().text.encode_utf16().count();
            let (start, end) = (n.next(count + 2), n.next(count + 2));
            let end = if n.next(2) == 0 { start } else { end.max(start) };
            s.read_at(start..end, n.next(2) == 0);
            format!("read at {start} to {end}")
        }
        20..=22 => {
            let count = 1 + n.next(3) as u8;
            s.click_view(x, y, count);
            format!("click {x} {y} {count}")
        }
        23..=24 => {
            // A drag, or with the button up a Shift-click.
            let up = n.next(2) == 0;
            if up {
                s.release();
            }
            s.extend_view(x, y);
            format!("extend {x} {y} {up}")
        }
        25 => {
            let command = n.of(&[
                StyleCommand::Plain,
                StyleCommand::Bold,
                StyleCommand::Superscript,
                StyleCommand::Subscript,
                StyleCommand::NoScript,
            ]);
            s.style(command);
            format!("style {command:?}")
        }
        26 => {
            let size = n.of(&[9, 12, 24, 72]);
            s.size(size);
            format!("size {size}")
        }
        27 => {
            let kind = n.of(&[Break::Page, Break::Column]);
            s.insert_break(kind);
            format!("break {kind:?}")
        }
        28 => {
            let keep = n.next(2) == 0;
            s.keep_on_page(keep);
            format!("keep {keep}")
        }
        29 => {
            s.insert_footnote();
            "footnote".to_owned()
        }
        30 => {
            let footer = n.next(2) == 0;
            s.insert_header_footer(footer);
            format!("header/footer {footer}")
        }
        31 => {
            let kind = n.of(&[
                ViewKind::Document,
                ViewKind::HeaderFooter,
                ViewKind::HeaderFooter,
                ViewKind::Footnotes,
            ]);
            s.show(kind);
            format!("show {kind:?}")
        }
        32 | 33 => {
            let (format, columns, rows) = (1 + n.next(8) as u8, 1 + n.next(4), 1 + n.next(4));
            s.insert_table_with(format, columns, rows);
            format!("table {format} {columns} {rows}")
        }
        34 | 35 => {
            let tool = 1 + n.next(7) as i32;
            format!("tool {tool} {:?}", s.table_tool(tool))
        }
        36 => {
            s.fill_cells(Rgb { red: 0x4444, green: 0, blue: 0 });
            "fill".to_owned()
        }
        37 => {
            let styles = std::array::from_fn(|_| (n.next(2) == 0).then(|| n.of(&line::STYLES)));
            s.set_borders(styles);
            format!("borders {styles:?}")
        }
        38 => {
            s.change_case(Case::Upper);
            "case".to_owned()
        }
        39 => match s.table_item() {
            TableItem::FromText => {
                let format = 1 + n.next(8) as u8;
                s.text_to_table(format);
                format!("text to table {format}")
            }
            item => {
                s.table_to_text();
                format!("table to text {item:?}")
            }
        },
        40 => {
            s.clear();
            "clear".to_owned()
        }
        41 => {
            let (width, height) = (1 + n.next(700), 1 + n.next(120));
            let rgba = vec![90; 4 * width * height];
            let points = (width as u16, height as u16);
            s.insert_graphic(Graphic::from_rgba(width, height, &rgba, points).expect("a picture"));
            format!("picture {width} {height}")
        }
        42 => {
            s.line = HorizontalLine {
                line: n.next(usize::from(HorizontalLine::LINES)) as u8,
                fill: n.next(usize::from(HorizontalLine::FILLS)) as u8,
            };
            s.insert_horizontal_line();
            format!("line {:?}", s.line)
        }
        43 | 44 => {
            // A double click on a picture, and a drag of one of its handles.
            let view = s.view();
            let pictures: Vec<(f64, f64)> = view
                .lines
                .iter()
                .flat_map(|l| l.pieces.iter().map(move |p| (l, p)))
                .filter(|(_, p)| p.graphic.is_some())
                .map(|(l, p)| (p.x + 1.0, l.top + l.baseline - 2.0))
                .collect();
            if pictures.is_empty() {
                return "no picture".to_owned();
            }
            let (x, y) = n.of(&pictures);
            s.click_view(x, y, 2);
            s.release();
            let Some(chosen) = s.view().chosen else { return format!("double click {x} {y}") };
            let (handle, at) = chosen.handles[n.next(chosen.handles.len())];
            let (x, y) = if n.next(4) == 0 { (x, y) } else { (at.x + 4.0, at.y + 4.0) };
            let (dx, dy) = (n.next(300) as f64 - 150.0, n.next(300) as f64 - 150.0);
            s.click_view(x, y, 1);
            s.extend_view(x + dx, y + dy);
            s.release();
            format!("scale {handle:?} from {x} {y} by {dx} {dy}")
        }
        45 | 46 => {
            let o = FindOptions {
                backward: n.next(3) == 0,
                wrap_around: n.next(2) == 0,
                whole_word: n.next(3) == 0,
                match_case: n.next(3) == 0,
            };
            s.find.options = o;
            s.find.find_text = n.of(&["a", "alpha", "the", "E", "x-y", " ", ""]).to_owned();
            s.find.replace_text = n.of(&["", "b", "alpha beta", "caf\u{e9}"]).to_owned();
            let action = n.next(4);
            match action {
                0 | 1 => s.find_next(),
                2 => s.replace(),
                _ => s.replace_all(),
            }
            format!("find {action} {:?} for {:?} {o:?}", s.find.replace_text, s.find.find_text)
        }
        47 => {
            let (across, down) = n.of(&[(612.0, 792.0), (595.0, 842.0), (842.0, 595.0), (499.0, 708.0)]);
            let mut setup = s.page_setup();
            let paper = &mut setup.paper;
            *paper = Paper { columns: paper.columns, ..Paper::of_size(across, down, 100).expect("a size") };
            paper.binding = [Twips::points(n.of(&[0, 18, 72])), Twips::points(n.of(&[0, 36]))];
            paper.width = Twips(paper.width.0 - paper.binding[0].0 - paper.binding[1].0);
            paper.alternate = n.next(2) == 0;
            paper.fixed_bands = n.next(3) == 0;
            paper.fractional = n.next(2) == 0;
            if paper.fixed_bands {
                (paper.header, paper.footer) =
                    (Twips::points(n.of(&[20, 108])), Twips::points(n.of(&[0, 36])));
            }
            paper.columns = n.of(&[1, 1, 2, 3]);
            paper.wrap = Twips::points(n.of(&[6, 24, 64]));
            setup.numbering.first_page = n.next(9) as u16;
            let taken = s.set_page_setup(setup);
            let _ = writethen_core::print::print(&s.document(), s.metrics());
            format!("page setup {setup:?} {taken}")
        }
        48..=50 => define_style(s, n),
        51 => {
            let numbers: Vec<u8> = s.styles().numbers().collect();
            let number = n.of(&numbers);
            s.apply_paragraph_style(number);
            format!("paragraph style {number}")
        }
        52 => {
            let menu = s.character_styles_menu();
            let number = menu[n.next(menu.len())].0;
            s.apply_character_style(number);
            format!("character style {number}")
        }
        53 => {
            let which = n.next(3);
            match which {
                0 => s.add_to_style(),
                1 => s.remove_paragraph_changes(),
                _ => s.remove_character_changes(),
            }
            format!("add to style or remove {which}")
        }
        56 => {
            s.open_spelling();
            s.check_spelling();
            let guess = n.next(3);
            s.use_guess(guess);
            format!("check spelling, guess {guess}")
        }
        57 => {
            match n.next(3) {
                0 => s.ignore_word(),
                1 => s.learn_word(),
                _ => s.forget_word(),
            }
            "ignore, learn or forget".to_owned()
        }
        54 if n.next(3) == 0 => {
            s.import_styles(&n.kept.styles);
            format!("import {} styles", n.kept.styles.numbers().count())
        }
        54 => {
            s.insert_document(n.kept.clone());
            format!("insert document of {} paragraphs", n.kept.body.paragraphs.len())
        }
        55 => {
            n.kept = s.document();
            n.kept.body.paragraphs.truncate(12);
            // Now and then with styles that the document it goes into does not have.
            for number in n.kept.styles.numbers().skip(7).collect::<Vec<_>>() {
                if n.next(2) == 0
                    && let Some(style) = n.kept.styles.get_mut(number)
                {
                    style.name.push('x');
                }
            }
            "keep document".to_owned()
        }
        58 => {
            s.set_clipboard_text("One\r\ntwo\t\u{e000}three\n\n");
            s.paste();
            "paste another program's text".to_owned()
        }
        // Copied and pasted as if from another document: from the kept one, or from this one.
        59 => {
            let mut other = Session::open(n.kept.clone(), s.metrics());
            other.key("alt+a").unwrap();
            other.copy();
            let done = other.clipboard().is_some_and(|c| s.set_clipboard(&c));
            s.paste();
            format!("paste the kept document {done}")
        }
        60 => {
            s.copy();
            let done = s.clipboard().is_some_and(|c| s.set_clipboard(&c));
            let _ = (s.clipboard_rtf(&|_| None), s.clipboard_picture(), s.clipboard_text());
            let _ = s.clipboard_rtfd(&|_| Some("Picture 1.png".into()));
            s.paste();
            format!("copy and paste as another document {done}")
        }
        61 => match (n.next(3), n.saved.clone()) {
            (0, Some((saved, at))) => {
                s.revert(saved, at);
                "revert".to_owned()
            }
            _ => {
                n.saved = Some((s.document(), s.main_place()));
                "save".to_owned()
            }
        },
        _ => {
            s.undo();
            "undo".to_owned()
        }
    }
}

/// A new style or an edited one, defined in its dialog, or a style deleted.
fn define_style(s: &mut Session<&ScreenMetrics>, n: &mut Numbers) -> String {
    let mut done = Vec::new();
    let kind = n.next(4);
    match kind {
        0 => s.new_paragraph_style(),
        1 => s.new_character_style(),
        _ => {
            s.edit_delete_style();
            let rows: Vec<u8> = s.style_list_rows().into_iter().flatten().collect();
            let number = n.of(&rows);
            s.select_listed_style(number);
            done.push(format!("style {number}"));
            if kind == 2 && s.listed_style_deletable() {
                s.delete_listed_style();
                return format!("delete {}", done[0]);
            }
            s.edit_listed_style();
        }
    }
    for k in 0..n.next(6) {
        let what = n.next(8);
        match what {
            0 => s.size(n.of(&[9, 24])),
            1 => s.style(n.of(&[StyleCommand::Bold, StyleCommand::Italic, StyleCommand::Strike])),
            2 => s.toggle_affects(n.next(11)),
            3 => s.set_transparent(n.next(2) == 0),
            4 => {
                let to = n.of(&[Alignment::Center, Alignment::Right]);
                s.change_ruler(
                    writethen_core::ruler::Change::Align(to),
                    writethen_core::ruler::DragKey::None,
                );
            }
            5 => {
                let kind = s.style_dialog.as_ref().map(|d| d.kind);
                let own = |s: &Session<&ScreenMetrics>, k: u8| s.styles().get(k).map(|s| s.kind) == kind;
                let bases: Vec<u8> = std::iter::once(0)
                    .chain(s.style_list_rows().into_iter().flatten().filter(|&k| own(s, k)))
                    .filter(|&k| !matches!(k, 5 | 6))
                    .collect();
                s.choose_base(n.of(&bases));
            }
            6 => {
                let numbers: Vec<u8> = s.styles().numbers().chain([0]).collect();
                s.choose_next(n.of(&numbers));
            }
            // Now and then with a name that another has.
            _ => s.name_style(&format!("Style {}", n.next(if k > 3 { 2 } else { 1000 }))),
        }
        done.push(what.to_string());
    }
    let lines = s.style_definition().len();
    let key = n.of(&["Return", "Return", "Return", "alt+period"]);
    let _ = s.key(key);
    format!("define {kind} {} {lines} {key}", done.join(" "))
}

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
        let mut body = doc.body.clone();
        body.flatten_tables(false);
        std::iter::once(&body).chain(&doc.footnotes).map(|s| s.text()).collect()
    };
    if texts(&first) != texts(doc) {
        return Err(format!("as WriteNow 2.2: {:?} for {:?}", texts(&first), texts(doc)));
    }
    let second = older(&first)?.ok_or("too large for WriteNow 2.2 the second time")?;
    differ(&first, &second).map_or(Ok(()), |d| Err(format!("as WriteNow 2.2 again: {d}")))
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
fn place_comes_back(s: &Session<&ScreenMetrics>, metrics: &ScreenMetrics) -> Result<(), String> {
    let (doc, mut at) = (s.document(), s.place());
    (at.selection, at.scroll, at.main_scroll) = (
        Selection { anchor: at.selection.start(), active: at.selection.end(), goal_x: None },
        at.scroll.round(),
        at.main_scroll.round(),
    );
    let bytes = writethen_core::wn_write::write_at(&doc, metrics, &at);
    let read = writethen_core::wn::place(&bytes).ok_or("no place in the file")?;
    if read != at {
        return Err(format!("the place read is {read:?} for {at:?}"));
    }
    let back = writethen_core::wn::read(&bytes).map_err(|e| format!("not read back: {e:?}"))?;
    let opened = Session::open_at(back, metrics, &at).place();
    if (opened.view, opened.part, opened.selection) != (at.view, at.part, at.selection) {
        return Err(format!("opened at {opened:?} for {at:?}"));
    }
    Ok(())
}

/// Whether each style is based on none or on one that can be its base: no rings.
fn bases_are_there(s: &Session<&ScreenMetrics>) -> Result<(), String> {
    let sheet = s.styles();
    match sheet.numbers().find(|&n| sheet.get(n).is_some_and(|s| !sheet.can_base(n, s.based_on))) {
        Some(n) => Err(format!("style {n} is based on {:?}", sheet.get(n).map(|s| s.based_on))),
        None => Ok(()),
    }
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

/// The document without which cells are chosen, which Undo need not put back.
fn unchosen(mut doc: Document) -> Document {
    let bands = doc.headers.iter_mut().chain(&mut doc.footers);
    let stories = bands.chain(&mut doc.footnotes).chain([&mut doc.body]);
    for table in stories.flat_map(|s| &mut s.paragraphs).filter_map(|p| p.table_before.as_deref_mut()) {
        table.cells.iter_mut().for_each(|c| c.format.state = 0);
    }
    doc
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
    let (a, b) = (all(a), all(b));
    let at = a.bytes().zip(b.bytes()).position(|(a, b)| a != b).or((a.len() != b.len()).then_some(0))?;
    let cut = |s: &str| {
        let bytes = &s.as_bytes()[at.saturating_sub(300).min(s.len())..(at + 100).min(s.len())];
        String::from_utf8_lossy(bytes).into_owned()
    };
    Some(format!("\n    {}\n    {}", cut(&a), cut(&b)))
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
        let mut numbers = Numbers {
            state: (seed as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1,
            kept: Document::from_text("Kept\rtext", false),
            saved: None,
        };
        let mut log: Vec<String> = Vec::new();
        let mut session = Session::new(&metrics);
        session.set_words(words.clone());
        let outcome = panic::catch_unwind(panic::AssertUnwindSafe(|| {
            for k in 0..steps {
                watch.on(format!("seed {seed}, step {k}, after {:?}", log.last()));
                log.push("?".to_owned());
                let done = step(&mut session, &mut numbers);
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
                    session.clock.minute = (session.clock.minute + 1) % 60;
                }
                session.check_kept();
                check_reading(&session);
                let _ = session.window_view();
                cells_name_styles(&session)?;
                bases_are_there(&session)?;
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
                    place_comes_back(&session, &metrics)?;
                    log.push("undo, redo".to_owned());
                    session.undo();
                    selection_in_text(&session)?;
                    session.undo();
                    selection_in_text(&session)?;
                    if let Some(d) = differ(&unchosen(doc), &unchosen(session.document())) {
                        return Err(format!("Undo and Redo: {d}"));
                    }
                }
            }
            Ok(())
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
