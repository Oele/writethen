//! Random things done in a session, as a shell would do them: for the tests, and for the example `wnmonkey`,
//! which has this file too.

use super::document::{Break, Document, Paper, Position, special};
use super::find::FindOptions;
use super::format::{Alignment, Rgb, SomeRoom, TabKind, Underline};
use super::graphic::{Graphic, HorizontalLine};
use super::layout::ScreenMetrics;
use super::navigate::Selection;
use super::ruler::{Change, DragKey, Marker};
use super::session::{Case, DateTimeChoice, Habits, Reads, Session, StyleCommand, TableItem, ViewKind};
use super::table::line;
use super::units::Twips;
use super::{docx, docx_read};

/// A small generator of the same numbers every run (xorshift).
pub struct Numbers {
    state: u64,
    /// A document to put in the text later.
    kept: Document,
    /// What Revert goes back to.
    saved: Option<(Document, Selection)>,
}

impl Numbers {
    pub fn new(seed: u64) -> Numbers {
        Numbers {
            state: seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1,
            kept: Document::from_text("Kept\rtext", false),
            saved: None,
        }
    }

    pub fn next(&mut self, below: usize) -> usize {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 7;
        self.state ^= self.state << 17;
        (self.state % below.max(1) as u64) as usize
    }

    pub fn of<T: Copy>(&mut self, list: &[T]) -> T {
        list[self.next(list.len())]
    }
}

const KEYS: [&str; 60] = [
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
    "word-left",
    "word-right",
    "word-next",
    "paragraph-start",
    "paragraph-end",
    "paragraph-next",
    "document-start",
    "document-end",
    "shift+word-left",
    "shift+word-next",
    "shift+paragraph-end",
    "shift+document-start",
    "shift+document-end",
    "delete-word-left",
    "delete-word-right",
    "delete-word-next",
    "delete-line-start",
    "delete-paragraph-end",
    "this-paragraph-start",
    "shift+this-paragraph-end",
    "page-up",
    "page-down",
    "shift+page-up",
    "shift+page-down",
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

/// Does one of them, and says which.
pub fn step(s: &mut Session<&ScreenMetrics>, n: &mut Numbers) -> String {
    let (x, y) = (n.next(620) as f64, n.next(900) as f64);
    match n.next(84) {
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
            s.reads = Reads { on: x < y, joined: y < 300.0 };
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
            if up && let_go(s) {
                return "release".to_owned();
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
            s.find.find_text =
                n.of(&["a", "alpha", "the", "E", "x-y", " ", "", "^R", "a^R", "^T"]).to_owned();
            s.find.replace_text = n.of(&["", "b", "alpha beta", "caf\u{e9}", "^R", "x^Ry", "^T"]).to_owned();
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
            let _ = super::print::print(&s.document(), s.metrics());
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
        65 | 66 => {
            let change = room(n);
            s.change_ruler(change, n.of(&[DragKey::None, DragKey::Command, DragKey::Shift]));
            format!("{change:?}")
        }
        67 => {
            // A line between two columns of a table.
            if let_go(s) {
                return "release".to_owned();
            }
            let lines = s.window_view().columns;
            let Some(line) = lines.get(n.next(lines.len())) else {
                s.insert_table_with(1, 3, 2);
                return "table for its columns".to_owned();
            };
            let (x, y, by) =
                (line.x + 2.0, line.y + line.height / 2.0, n.of(&[-200.0, -30.0, -3.0, 0.0, 9.0, 80.0]));
            s.click_view(x, y, 1);
            s.extend_view(x + by / 2.0, y);
            s.window_view();
            s.extend_view(x + by, y + 3.0);
            s.release();
            format!("drag a column's line by {by}")
        }
        68 => {
            // An accent for the letter before the insertion point, or another word for one that is there.
            let reading = s.reading();
            let count = reading.text.encode_utf16().count();
            let end = if n.next(3) > 0 { reading.selected.end } else { n.next(count + 2) };
            let part = end.saturating_sub(n.of(&[1, 1, 1, 2, 9]))..end;
            let text = n.of(&["\u{e9}", "\u{f6}", "x\u{301}", "quick", ""]);
            s.type_over(part.clone(), text);
            format!("type {text:?} over {part:?}")
        }
        69 => {
            let file = docx::to_docx(&s.document(), s.metrics());
            // Word's format does not have Fractional Widths.
            let mut read = docx_read::read(&file, &[], &s.metrics().metrics).expect("our own .docx").document;
            if n.next(2) == 0 {
                s.revert(read, Selection::caret(Position::new(0, 0)));
                return "become what a .docx keeps".to_owned();
            }
            read.body.paragraphs.truncate(12);
            n.kept = read;
            "keep what a .docx keeps".to_owned()
        }
        70 | 71 => {
            let command = n.of(&[
                StyleCommand::Italic,
                StyleCommand::UnderlineAs(Underline::Double),
                StyleCommand::UnderlineAs(Underline::Dotted),
                StyleCommand::Outline,
                StyleCommand::Shadow,
                StyleCommand::Condense,
                StyleCommand::Extend,
                StyleCommand::Strike,
                StyleCommand::Shift(3),
                StyleCommand::Shift(-2),
            ]);
            s.style(command);
            format!("style {command:?}")
        }
        72 => {
            let (font, by) = (n.of(&["Times", "Geneva", "Symbol", "Helvetica"]), n.of(&[0, 1, -1, 10, -10]));
            if by == 0 {
                s.font(font);
                return format!("font {font}");
            }
            s.grow(by);
            format!("grow by {by}")
        }
        73 => {
            let which = n.next(4);
            match which {
                0 => s.copy_chars(),
                1 => s.paste_chars(),
                2 => s.copy_ruler(),
                _ => s.paste_ruler(),
            }
            format!("copy or paste a look {which}")
        }
        74 | 75 => {
            let sign = n.of(&[special::PAGE_NUMBER, special::PAGE_NUMBER, special::SOFT_HYPHEN]);
            s.insert_special(sign);
            format!("insert {sign:?}")
        }
        76 => {
            if n.next(3) == 0 {
                s.insert_dated("1 May 2027");
                return "insert a date in another form".to_owned();
            }
            s.date_time = DateTimeChoice { time: n.next(2) == 0, marker: n.next(4) > 0 };
            s.insert_date_time();
            format!("insert {:?}", s.date_time)
        }
        77 => {
            s.drop_at(x, y);
            format!("drop what is selected at {x} {y}")
        }
        78 => {
            s.put_guess("guess");
            "put a guess".to_owned()
        }
        79..=81 => {
            let to = Twips::points(n.of(&[0, 18, 36, 72, 100, 144, 200, 300, 460]));
            let kind = n.of(&[TabKind::Left, TabKind::Center, TabKind::Right, TabKind::Decimal]);
            let first = s.shown_ruler().tabs.first().map(|tab| tab.position);
            let change = match n.next(9) {
                0 => Change::Margin(Marker::LeftMargin, to),
                1 => Change::Margin(Marker::FirstLine, to),
                2 => Change::Margin(Marker::RightMargin, to),
                3 => Change::Tab { from: None, to: Some(to), kind },
                4 => Change::Tab { from: first, to: Some(to), kind },
                5 => Change::Tab { from: first, to: None, kind },
                6 => Change::Align(n.of(&[Alignment::Left, Alignment::Center, Alignment::Justify])),
                7 => Change::Space(Twips::points(n.of(&[10, 24, 40]))),
                _ => Change::Fixed(n.next(2) == 0),
            };
            s.change_ruler(change, n.of(&[DragKey::None, DragKey::Command, DragKey::Shift]));
            format!("{change:?}")
        }
        82 => {
            let case = n.of(&[Case::Capitalize, Case::Lower]);
            s.change_case(case);
            format!("case {}", matches!(case, Case::Lower))
        }
        83 => {
            let mut setup = s.page_setup();
            match n.next(4) {
                0 => setup.paper.ruler = n.of(&[100, 50, 80, 200]),
                1 => setup.numbering.first_note = n.of(&[1, 5, 98]),
                2 => setup.numbering.auto_notes = n.next(2) == 0,
                _ => setup.paper.fractional = !setup.paper.fractional,
            }
            let said = format!("page setup {} {:?}", setup.paper.ruler, setup.numbering);
            s.set_page_setup(setup);
            said
        }
        _ if s.habits() == Habits::Today && n.next(2) == 0 => {
            s.redo();
            "redo".to_owned()
        }
        _ => {
            s.undo();
            "undo".to_owned()
        }
    }
}

/// Another room above and below, or one of them.
fn room(n: &mut Numbers) -> Change {
    // With more than that headers and tables become higher than any file can say.
    let points = [0, 0, 1, 7, 160, 200, 240, 480, 3000, 6000].map(Twips);
    let mut some = || (n.next(3) > 0).then(|| n.of(&points));
    let (above, below) = (some(), some());
    Change::Room(SomeRoom { above, below, none_between: (n.next(3) == 0).then(|| n.next(2) == 0) })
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
                s.change_ruler(Change::Align(to), DragKey::None);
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
            6 if n.next(3) == 0 => s.change_ruler(room(n), DragKey::None),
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

/// Lets go of the button. Whether that was a step, the end of a drag: what is selected after it is not where
/// that step ended.
fn let_go(s: &mut Session<&ScreenMetrics>) -> bool {
    let before = s.steps();
    s.release();
    s.steps() != before
}

/// Where two texts part, with some of what is around it.
pub fn parted(a: &str, b: &str) -> Option<String> {
    let differ = a.bytes().zip(b.bytes()).position(|(a, b)| a != b);
    let at = differ.or((a.len() != b.len()).then_some(a.len().min(b.len())))?;
    let cut = |s: &str| {
        let bytes = &s.as_bytes()[at.saturating_sub(300).min(s.len())..(at + 100).min(s.len())];
        String::from_utf8_lossy(bytes).into_owned()
    };
    Some(format!("\n    {}\n    {}", cut(a), cut(b)))
}

/// What the document was at every step that Undo and Redo go through, in today's habits.
#[derive(Default)]
pub struct Trail {
    past: Vec<Taken>,
    future: Vec<Taken>,
    /// What could be redone before the last step. It can again once typing has taken that step's text out.
    given_up: Vec<Taken>,
}

/// A step in a [`Trail`].
#[derive(Default)]
struct Taken {
    what: String,
    /// The document before the step, or, once undone, the one it was undone in; none where two steps came at
    /// one go.
    doc: Option<Document>,
    /// The view and the selection after the step, if they are known.
    place: Option<(ViewKind, Selection)>,
}

impl Trail {
    /// Does something in the session, as [`step`] does and says it, and tells what is wrong when Undo or Redo
    /// gave another document than there was at that place.
    pub fn follow(
        &mut self,
        s: &mut Session<&ScreenMetrics>,
        what: impl FnOnce(&mut Session<&ScreenMetrics>) -> String,
    ) -> Result<String, String> {
        let (was, [undone, redone]) = (s.document(), s.steps());
        // Any Return says yes to what is asked, also one that was meant for a dialog.
        let asked = s.alert.is_some();
        let done = what(s);
        let [undo, redo] = s.steps();
        // Tab and a leader may be two steps, and the Tab go on with what was typed before it.
        let known = !done.ends_with("while Tab is held");
        // After a word corrected the next wrong one is found.
        let there = known && !done.starts_with("check spelling");
        let place = there.then_some((s.view_kind, s.selection));
        // A change after one Undo leaves as many steps as Redo does.
        let (again, back) = (done == "redo" && redo < redone, undo + 1 == undone && redo == redone + 1);
        let mut wrong = None;
        let undoes = matches!(done.as_str(), "undo" | "key alt+z");
        if !undoes && undo + 1 == undone && !self.given_up.is_empty() && redo == self.given_up.len() {
            self.past.pop();
            self.future = std::mem::take(&mut self.given_up);
        } else if (again || back)
            && let Some(taken) = if again { self.future.pop() } else { self.past.pop() }
        {
            let doc = taken.doc.map(|doc| [doc, s.document()].map(|doc| format!("{:?}", doc.unchosen())));
            wrong = doc.and_then(|[then, now]| parted(&then, &now));
            if again && taken.place.is_some() && taken.place != place {
                wrong = Some(format!("at {place:?}, not {:?}", taken.place));
            }
            wrong = wrong.map(|wrong| format!("{done} of {}: {wrong}", taken.what));
            let taken = Taken { doc: Some(was), ..taken };
            if again { &mut self.past } else { &mut self.future }.push(taken);
        } else {
            let same = known && (undo > undone || s.document().unchosen() == was.unchosen());
            // Only typing and deleting go on in the step before.
            let typing = [
                "type",
                "key Return",
                "key Tab",
                "key shift+Tab",
                "key BackSpace",
                "key Delete",
                "key super+BackSpace",
            ];
            let typed = asked || typing.iter().any(|key| done.starts_with(key));
            if !same && known && undo == undone && !typed {
                wrong = Some(format!("{done} changes the document without a step"));
            }
            if let Some(step) = self.past.last_mut().filter(|_| !same) {
                step.place = place;
            }
            if undo > undone {
                self.past.push(Taken { what: done.clone(), doc: known.then_some(was), place });
                self.given_up = std::mem::take(&mut self.future);
            }
            self.past.resize_with(undo, Taken::default);
            if redo == 0 {
                self.future.clear();
            }
        }
        if (self.past.len(), self.future.len()) != (undo, redo) {
            let (past, future) = (self.past.len(), self.future.len());
            return Err(format!("{undo} and {redo} steps after {done}, not {past} and {future}"));
        }
        wrong.map_or(Ok(done), Err)
    }

    /// Undoes everything, does all of it again, and undoes it once more.
    pub fn back_and_on(&mut self, s: &mut Session<&ScreenMetrics>) -> Result<(), String> {
        s.style_dialog = None;
        s.style_list = None;
        for again in [false, true, false] {
            while s.steps()[usize::from(again)] > 0 {
                let before = s.steps();
                self.follow(s, |s| {
                    if again {
                        s.redo()
                    } else {
                        s.undo()
                    };
                    if again { "redo" } else { "undo" }.to_owned()
                })?;
                if s.steps() == before {
                    return Err("a step that is not taken".to_owned());
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::watch::Watch;

    /// Many things of all kinds in today's habits, now and then something undone or done again; then all the
    /// way back and all the way on, with the same document at every step.
    #[test]
    fn undo_and_redo_of_everything() {
        let watch = Watch::of_test();
        let metrics = ScreenMetrics::default();
        for seed in 1..=60 {
            let mut numbers = Numbers::new(seed);
            let mut session = Session::new(&metrics);
            session.set_habits(Habits::Today);
            let (mut trail, mut log) = (Trail::default(), Vec::new());
            for k in 0..120 {
                watch.on(format!("seed {seed}, step {k}, after {:?}", log.last()));
                match trail.follow(&mut session, |s| step(s, &mut numbers)) {
                    Ok(done) => log.push(done),
                    Err(wrong) => panic!("seed {seed}, step {k}: {wrong}, after {}", log.join(" | ")),
                }
            }
            if let Err(wrong) = trail.back_and_on(&mut session) {
                panic!("seed {seed}: {wrong}, after {}", log.join(" | "));
            }
        }
    }
}
