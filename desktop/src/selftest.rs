//! `writethen --selftest FOLDER`: the program tries itself out on a screen nobody sits at. It is typed
//! and clicked in as a user would, the files are real ones, and the folder gets a picture after the main
//! steps. Prints `ok` or `WRONG` for everything it looks at. This is what the systems have in common; the
//! steps, and how keys get to a window there, are in linux/selftest.rs and windows/selftest.rs.

use std::cell::{Cell, RefCell};
use std::fs;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use writethen_core::arrangement::Arrangement;
use writethen_core::view::Rect;

use crate::ask::base64;
use crate::kept::{Kept, LOOK, PLACES};
use crate::places::{Place, SIZE, SMALLEST, Screen};
use crate::system::{self, clipboard};
use crate::window::{App, Window};
use crate::words::CHOSEN;

/// How long something may take to come about: the computer may be busy.
pub const PATIENCE: Duration = Duration::from_secs(20);

pub struct Test {
    pub app: Rc<App>,
    pub folder: PathBuf,
    pub wrong: Cell<usize>,
    pub pictures: Cell<usize>,
}

pub async fn pause(milliseconds: u64) {
    system::pause(Duration::from_millis(milliseconds)).await;
}

/// Text in the window, a line to each paragraph.
pub const TEXT: &str = "writethen.session.text('export', 0)";
const SAVE: &str = "Do you want to save the changes to “letter.wn”?";
const UNTITLED: &str = "Do you want to save the changes to “Untitled”?";
/// What a page of the guide is called.
const HEADING: &str = "document.querySelector('h1')?.textContent";
pub const ASKS: &str = "document.querySelector('#dialog[open] p')?.textContent ?? null";
/// The document as it would be saved, in base 64.
pub const BYTES: &str = "btoa(Array.from(writethen.session.save(), (b) => String.fromCharCode(b)).join(''))";

/// Which pages the self-test chooses in the dialog.
#[derive(Clone, Copy)]
pub enum Pages {
    All,
    From(u32, u32),
    /// The odd ones, the last one first.
    OddBackwards,
}

/// What came out of a printer: how many pages, the size of the first in points, and what it shows.
pub struct Printed {
    pub pages: usize,
    pub size: (f64, f64),
    pub first: Sheet,
}

/// A page on paper: how light each point of it is.
pub struct Sheet {
    pub width: usize,
    pub light: Vec<u8>,
}

impl Sheet {
    pub fn light(&self, across: usize, down: usize) -> u8 {
        self.light.get(down * self.width + across).copied().unwrap_or_default()
    }

    /// The first and the last column and row that have ink, between these rows.
    fn ink(&self, rows: Range<usize>) -> Option<[usize; 4]> {
        let dots = rows.flat_map(|y| (0..self.width).map(move |x| (x, y)));
        dots.filter(|&(x, y)| self.light(x, y) < 160).fold(None, |ink, (x, y)| {
            let [left, right, top, bottom] = ink.unwrap_or([x, x, y, y]);
            Some([left.min(x), right.max(x), top.min(y), bottom.max(y)])
        })
    }
}

/// A script that chooses a value in the pop-up that a dialog has beside a name: what is chosen then.
fn chooses(name: &str, value: &str) -> String {
    let (name, value) = (json!(name), json!(value));
    format!(
        "(() => {{ const field = [...document.querySelectorAll('#dialog label')].find((l) => l.textContent.startsWith({name}));
           const select = field?.querySelector('select'); if (select) select.value = {value}; return select?.value ?? null; }})()"
    )
}

impl Test {
    pub fn expect(&self, right: bool, what: &str) {
        println!("{} {what}", if right { "ok   " } else { "WRONG" });
        if !right {
            self.wrong.set(self.wrong.get() + 1);
        }
    }

    /// Whether nothing was wrong.
    pub fn told(&self) -> bool {
        match self.wrong.get() {
            0 => println!("all right"),
            wrong => println!("{wrong} wrong"),
        }
        self.wrong.get() == 0
    }

    /// Waits until `now` gives what is wanted.
    pub async fn becomes<T: PartialEq + std::fmt::Debug>(
        &self,
        what: &str,
        wanted: T,
        now: impl AsyncFn() -> T,
    ) {
        self.becomes_within(PATIENCE, what, wanted, now).await;
    }

    async fn becomes_within<T: PartialEq + std::fmt::Debug>(
        &self,
        patience: Duration,
        what: &str,
        wanted: T,
        now: impl AsyncFn() -> T,
    ) {
        let start = Instant::now();
        loop {
            let there = now().await;
            if there == wanted {
                let took = start.elapsed().as_secs();
                let slowly = if took < 8 { String::new() } else { format!(" (after {took} seconds)") };
                return self.expect(true, &format!("{what}{slowly}"));
            }
            if start.elapsed() > patience {
                self.picture("wrong").await;
                return self.expect(false, &format!("{what}: {there:?} instead of {wanted:?}"));
            }
            pause(40).await;
        }
    }

    /// The same for a script in a window's page.
    pub async fn page(&self, window: &Window, what: &str, script: &str, wanted: Value) {
        self.becomes(what, wanted, async || Self::told_by(window, script).await).await;
    }

    async fn told_by(window: &Window, script: &str) -> Value {
        match system::within(PATIENCE, window.run(script)).await {
            Some(done) => done.unwrap_or_else(Value::from),
            None => "no answer".into(),
        }
    }

    pub async fn windows(&self, count: usize) -> Vec<Rc<Window>> {
        self.becomes(&format!("windows: {count}"), count, async || self.app.windows().len()).await;
        self.app.windows()
    }

    /// The newest window, once its page is there.
    pub async fn newest(&self, count: usize) -> Rc<Window> {
        let window = self.windows(count).await.pop().expect("a window");
        let script = "!!globalThis.writethen || String(faults)";
        let patience = system::COMES + Duration::from_secs(5);
        self.becomes_within(patience, "its page is there", json!(true), async || {
            Self::told_by(&window, script).await
        })
        .await;
        let there = window.run("!!globalThis.writethen").await == Ok(json!(true));
        assert!(there, "WRONG without its page there is nothing to try");
        self.front(&window).await;
        window
    }

    pub async fn write(&self, text: &str) {
        for (k, line) in text.split('\n').enumerate() {
            if k > 0 {
                self.press(&["Return"]).await;
            }
            self.type_line(line).await;
        }
        // A click may overtake keys that are still on their way to the page, but not all of a dialog of the system.
        let Some(window) = self.app.windows().into_iter().find(|window| window.is_active()) else {
            return;
        };
        let end: String = text.replace('\n', " ");
        let end: String = end.chars().skip(end.chars().count().saturating_sub(8)).collect();
        // The field with the keyboard has a line for each line on the screen.
        let there = "(({ value, selectionStart: at }) => value?.slice(0, at).replace(/\\s+/g, ' ').slice(-LENGTH))(document.activeElement)"
            .replace("LENGTH", &end.chars().count().to_string());
        self.page(&window, "typed to its end", &there, json!(end)).await;
    }

    /// Clicks on what a script finds in a window's page.
    pub async fn click(&self, window: &Window, what: &str, find: &str) {
        // Only when it has been drawn and stays where it is: before that a click on it goes to what was there.
        let script = format!(
            "(async () => {{
                const place = () => {{
                    const e = {find};
                    if (!e) return null;
                    e.scrollIntoView({{ block: 'nearest' }});
                    const r = e.getBoundingClientRect();
                    return [r.x + r.width / 2, r.y + r.height / 2];
                }};
                const before = place();
                await new Promise((drawn) => {{
                    requestAnimationFrame(() => requestAnimationFrame(drawn));
                    setTimeout(drawn, 300);
                }});
                const now = place();
                return before && now && String(before) === String(now) ? now : null;
            }})()"
        );
        let start = Instant::now();
        loop {
            if let Ok(Value::Array(at)) = window.run(&script).await {
                let at: Vec<_> = at.iter().filter_map(Value::as_f64).collect();
                return self.click_at(window, at[0], at[1]).await;
            }
            if start.elapsed() > PATIENCE {
                self.picture("wrong").await;
                return self.expect(false, &format!("there is something to click: {what}"));
            }
            pause(40).await;
        }
    }

    pub async fn menu(&self, window: &Window, title: &str, item: &str) {
        self.open_menu(window, title).await;
        self.item(window, item).await;
    }

    /// Chooses how large the pages show, in the pop-up at the right.
    pub async fn sizes(&self, window: &Window, item: &str) {
        self.click(window, "the sizes", "document.querySelector('#pop-ups .menu > button')").await;
        self.item(window, item).await;
    }

    /// Clicks an item of the menu that is open.
    async fn item(&self, window: &Window, item: &str) {
        let find = format!(
            "[...document.querySelectorAll('#menus .open .items button')].find((b) => b.firstChild.textContent === {})",
            json!(item)
        );
        self.click(window, item, &find).await;
    }

    pub async fn open_menu(&self, window: &Window, title: &str) {
        let find = format!(
            "[...document.querySelectorAll('.menu > button')].find((b) => b.textContent === {})",
            json!(title)
        );
        self.click(window, title, &find).await;
        // On a busy computer the next key can come to the page before the click does.
        let open = "document.querySelector('.menu.open > button')?.textContent ?? null";
        self.becomes("the menu is open", json!(title), async || Self::told_by(window, open).await).await;
    }

    /// Waits for a question of the page and gives an answer.
    pub async fn answer(&self, window: &Window, question: &str, button: &str) {
        self.page(window, &format!("it asks: {question}"), ASKS, json!(question)).await;
        self.button(window, button).await;
        // The window may go with it.
        let open = "document.getElementById('dialog').open";
        self.becomes("the question is gone", true, async || {
            !self.app.windows().iter().any(|shown| std::ptr::eq(&**shown, window))
                || window.run(open).await == Ok(json!(false))
        })
        .await;
    }

    pub async fn button(&self, window: &Window, button: &str) {
        let find = format!(
            "[...document.querySelectorAll('#dialog .buttons button')].find((b) => b.textContent === {})",
            json!(button)
        );
        self.click(window, button, &find).await;
    }

    /// Text is drawn as wide as the core lays it out: a line's last letter ends where its
    /// characters' widths together say, also where bold ones are drawn wider and further apart.
    pub async fn widths(&self, window: &Window) {
        // One font at a time: all of them together take a busy computer too long for one answer.
        let fonts = "Chicago,Courier,Geneva,Helvetica,Monaco,New York,Palatino,Times,No Such Font";
        for font in fonts.split(',') {
            let script = "Promise.all(['./core.js', './draw.js'].map((m) => import(m))).then(([{ widthOf }, { drawPrinted }]) => {
            const canvas = Object.assign(document.createElement('canvas'), { width: 1600, height: 60 });
            const c = canvas.getContext('2d', { willReadFrequently: true });
            const letters = (text) => Array.from(new Intl.Segmenter().segment(text), (s) => s.segment);
            const wrong = [];
            const font = 'FONT';
              for (const size of [9, 12, 24])
                for (const style of [0, 1, 2, 3, 16, 32, 64]) {
                  const text = 'Two of the AWAY fjords, “fifty-five” — WAVE. x\\u0301 👨\\u200d👩\\u200d👧 🇳🇱 👍🏽 To YéH';
                  const [spread, wide] = style & 1 ? [0.5, 1.08] : [0, 1];
                  const ends = letters(text).reduce((x, ch) => x + widthOf(font, size, style, ch) * wide + spread, 10);
                  const words = style & 1 ? [[0, 0, spread, wide]] : undefined;
                  c.clearRect(0, 0, 1600, 60);
                  drawPrinted(c, { boxes: [], rules: [], lines: [{ top: 0, baseline: 40, pieces: [{ text, x: 10, words, font, size, style, color: [0, 0, 0], vertical: 0 }] }] }, () => null);
                  const { data } = c.getImageData(0, 0, 1600, 60);
                  let last = 0;
                  for (let k = 3; k < data.length; k += 4) if (data[k] > 60) last = Math.max(last, (k >> 2) % 1600);
                  if (last > ends + 3 || last < ends - size / 4 - 3) wrong.push(`${font} ${size} ${style}: to ${ends}, drawn to ${last}`);
                }
            return wrong;
          })"
        .replace("FONT", font);
            self.page(window, &format!("{font} is drawn as wide as it is laid out"), &script, json!([]))
                .await;
        }
        // Not in whole dots, so that lines break alike on every screen and on paper.
        let whole = "import('./core.js').then(({ widthOf }) => [...'abcdefgh'].every((ch) => Number.isInteger(widthOf('Times', 13, 0, ch))))";
        self.page(window, "its widths are the font's own", whole, json!(false)).await;
        // What stands in for New York is as large as makes ordinary text as wide as there, half its size a letter.
        let larger = "import('./core.js').then(({ textFont, widthOf }) => {
            const text = 'We have been busy here. John has finished painting the kitchen.';
            const each = [...text].reduce((sum, ch) => sum + widthOf('New York', 12, 0, ch), 0) / text.length / 12;
            return [parseFloat(textFont('New York', 12, 0)) >= 12, parseFloat(textFont('Times', 12, 0)), each > 0.48 && each < 0.56];
          })";
        self.page(window, "New York's letters are as large as there", larger, json!([true, 12, true])).await;
    }

    pub async fn letter(&self, window: &Window) {
        self.page(window, "a new document", "document.title", json!("Untitled – WriteThen")).await;
        self.write("Dear reader,\n\nThis letter was written in ").await;
        self.press(&["ctrl+b"]).await;
        self.write("WriteThen").await;
        self.press(&["ctrl+b"]).await;
        self.write(" on a computer, with “quotes” and an é. It goes on until the line is full, and wraps to the next one.\n").await;
        self.menu(window, "Size", "24 Point").await;
        self.write("Large\n").await;
        self.menu(window, "Size", "12 Point").await;
        self.menu(window, "Font", "Times").await;
        self.write("Times has serifs.").await;
        let text = "Dear reader,\n\nThis letter was written in WriteThen on a computer, with “quotes” and an é. \
                    It goes on until the line is full, and wraps to the next one.\nLarge\nTimes has serifs.";
        self.page(window, "typing", TEXT, json!(text)).await;
        let bold = "writethen.view.lines.flatMap((l) => l.pieces).filter((p) => p.style === 1).map((p) => p.text).join('')";
        self.page(window, "Ctrl+B", bold, json!("WriteThen")).await;
        let fits = "writethen.view.lines.every((l) => l.pieces.every((p) => p.x < 540))";
        self.page(window, "the lines fit the page", fits, json!(true)).await;
        self.picture("letter").await;
        self.open_menu(window, "Font").await;
        let fonts = "document.querySelectorAll('#menus .open .items button').length > 9";
        self.page(window, "the computer's fonts are in the Font menu", fonts, json!(true)).await;
        let own = "[...document.querySelectorAll('#menus .open .font span')].slice(0, 9).every((name) => name.style.fontFamily)";
        self.page(window, "in their own letters", own, json!(true)).await;
        self.picture("fonts").await;
        self.press(&["Escape"]).await;
        self.open_menu(window, "Style").await;
        self.picture("styles").await;
        self.press(&["Escape"]).await;
        // The page has these keys, not the desktop's own menu bar.
        let focused = "document.activeElement.textContent || document.activeElement.title";
        self.press(&["F10"]).await;
        self.page(window, "F10 goes to the menus", focused, json!("File")).await;
        self.press(&["Escape", "F6"]).await;
        self.page(window, "F6 goes to the ruler", focused, json!("Align left")).await;
        // With Alt too, for when a style has the key.
        self.press(&["Escape", "alt+F10"]).await;
        self.page(window, "Alt+F10 goes to the menus", focused, json!("File")).await;
        self.press(&["Escape", "alt+F6"]).await;
        self.page(window, "Alt+F6 goes to the ruler", focused, json!("Align left")).await;
        self.press(&["Escape"]).await;
        let read = "document.activeElement.value.endsWith('Large\\nTimes has serifs.')";
        self.page(window, "a screen reader finds the text", read, json!(true)).await;
        // It keeps the keyboard when what is round it is clicked, also a pop-up that is put away without a choice.
        self.click(window, "the ruler's scale", "document.querySelector('#ruler .scale')").await;
        self.write("+").await;
        self.click(window, "a pop-up of the ruler", "document.querySelector('#ruler select')").await;
        pause(500).await;
        self.press(&["Escape"]).await;
        pause(500).await;
        self.write("+").await;
        self.page(window, "typing after clicks on the ruler", TEXT, json!(format!("{text}++"))).await;
        self.press(&["BackSpace", "BackSpace"]).await;
        self.page(window, "and taking that away", TEXT, json!(text)).await;
    }

    pub async fn saving(&self, window: &Window) {
        let file = self.folder.join("letter.wn");
        self.holds("a logout waits while there are changes", true).await;
        self.press(&["ctrl+s"]).await;
        self.save_as(Some("letter"), 0, None).await;
        self.page(window, "the title is the file's name", "document.title", json!("letter.wn – WriteThen"))
            .await;
        self.becomes("the window's title too", "letter.wn – WriteThen".to_owned(), async || window.title())
            .await;
        self.page(window, "the file has the document", BYTES, json!(encoded(&file))).await;
        self.page(window, "nothing is left to save", "writethen.session.call('changed')", json!(0)).await;
        self.holds("a logout may go on", false).await;

        self.write(" And more.").await;
        self.press(&["ctrl+s"]).await;
        self.page(window, "saved again", "writethen.session.call('changed')", json!(0)).await;
        self.page(window, "the file has what is new", BYTES, json!(encoded(&file))).await;

        // Another file is there with the same in it and the same date, as after a program that keeps folders alike. On a
        // stick that was away, and in a folder of another computer, the same file has another number too.
        let twin = self.folder.join("twin.wn");
        fs::copy(&file, &twin).unwrap();
        let date = fs::metadata(&file).and_then(|about| about.modified()).unwrap();
        fs::OpenOptions::new().write(true).open(&twin).and_then(|file| file.set_modified(date)).unwrap();
        fs::rename(&twin, &file).unwrap();
        self.write(" And that.").await;
        self.press(&["ctrl+s"]).await;
        self.page(window, "saved over the same file", "writethen.session.call('changed')", json!(0)).await;
        self.page(window, "without a question", ASKS, json!(null)).await;

        // Another program has written it in the meantime.
        fs::write(&file, "something else").unwrap();
        self.write(" Then this.").await;
        self.press(&["ctrl+s"]).await;
        let question = "Another program has changed “letter.wn” since it was opened or saved here. Replace it all the same?";
        self.answer(window, question, "Cancel").await;
        self.expect(fs::read(&file).unwrap() == b"something else", "Cancel leaves the file");
        self.page(window, "and the document changed", "writethen.session.call('changed')", json!(1)).await;
        self.press(&["ctrl+s"]).await;
        self.answer(window, question, "Replace").await;
        self.page(window, "Replace saves", "writethen.session.call('changed')", json!(0)).await;
        self.page(window, "the file has the document again", BYTES, json!(encoded(&file))).await;

        // Copies in other formats; the document stays what it is.
        self.menu(window, "File", "Save As…").await;
        self.save_as(None, 3, None).await;
        self.becomes("a copy as text", true, async || {
            fs::read_to_string(self.folder.join("letter.txt"))
                .is_ok_and(|text| text.starts_with("Dear reader,\n"))
        })
        .await;
        self.menu(window, "File", "Save As…").await;
        self.save_as(None, 1, None).await;
        self.becomes("a copy as RTF", true, async || {
            fs::read_to_string(self.folder.join("letter.rtf"))
                .is_ok_and(|text| text.starts_with("{\\rtf1") && text.contains("WriteThen"))
        })
        .await;
        self.menu(window, "File", "Save As…").await;
        self.save_as(None, 5, None).await;
        self.becomes("a copy as MacWrite", true, async || {
            fs::read(self.folder.join("letter.mw")).is_ok_and(|file| {
                file.starts_with(&[0, 6]) && file.windows(12).any(|words| words == b"Dear reader,")
            })
        })
        .await;
        fs::write(self.folder.join("letter.rtf"), "kept").unwrap();
        self.menu(window, "File", "Save As…").await;
        self.save_as(None, 1, Some(false)).await;
        self.expect(fs::read(self.folder.join("letter.rtf")).unwrap() == b"kept", "not replaced");
        self.menu(window, "File", "Save As…").await;
        self.save_as(None, 1, Some(true)).await;
        self.becomes("replaced", true, async || {
            fs::read(self.folder.join("letter.rtf")).unwrap().starts_with(b"{\\rtf1")
        })
        .await;
        self.page(window, "the document keeps its name", "document.title", json!("letter.wn – WriteThen"))
            .await;
        let left = fs::read_dir(&self.folder)
            .unwrap()
            .filter(|entry| entry.as_ref().unwrap().file_name().to_string_lossy().starts_with(".writethen"));
        self.expect(left.count() == 0, "no file is left behind");

        // What Undo took back has no copy for after a crash, and has one again when Redo brings it back.
        let kept = self.folder.join("kept");
        self.write("X").await;
        self.becomes("a copy", 1, async || copies(&kept).len()).await;
        self.press(&["ctrl+z"]).await;
        self.page(window, "undone", "writethen.session.call('changed')", json!(0)).await;
        self.becomes("no copy", 0, async || copies(&kept).len()).await;
        self.press(&["ctrl+y"]).await;
        self.page(window, "and done again", "writethen.session.call('changed')", json!(1)).await;
        self.becomes("a copy again", 1, async || copies(&kept).len()).await;
        self.press(&["ctrl+z"]).await;
        self.becomes("and none", 0, async || copies(&kept).len()).await;

        // A document has one window, also if its file is dropped on an empty one.
        self.press(&["ctrl+n"]).await;
        let second = self.newest(2).await;
        self.drag(&second, &[&file]).await;
        self.becomes("its window comes to the front", true, async || window.is_active()).await;
        self.page(&second, "the empty one stays empty", "document.title", json!("Untitled – WriteThen"))
            .await;
        self.front(&second).await;
        self.press(&["ctrl+w"]).await;
        self.windows(1).await;
        self.front(window).await;
    }

    /// A document whose file may not be written: `forbid` sees to that, or allows it again.
    pub async fn refused(&self, window: &Window, why: &str, forbid: impl Fn(bool)) {
        let file = self.folder.join("letter.wn");
        let before = encoded(&file);
        forbid(true);
        self.write(" Last.").await;
        self.press(&["ctrl+s"]).await;
        let folder = self.folder.file_name().unwrap().to_string_lossy();
        let refused = format!("“letter.wn” could not be saved in the folder “{folder}”: {why}.");
        self.page(window, "it says that it cannot save", ASKS, json!(refused)).await;
        forbid(false);
        self.picture("refused").await;
        self.answer(window, &refused, "OK").await;
        self.expect(encoded(&file) == before, "the file is as it was");
        self.page(window, "the document is still changed", "writethen.session.call('changed')", json!(1))
            .await;
        self.press(&["ctrl+s"]).await;
        self.page(window, "later it can be saved", "writethen.session.call('changed')", json!(0)).await;
    }

    /// There is nothing to lose in a window that is closed while its page still comes, and it asks nothing.
    async fn closed_at_once(&self) {
        let before = self.app.windows().len();
        for wait in [0, 20, 50, 100, 200, 400] {
            self.app.show(None);
            let window = self.app.windows().pop().expect("a window");
            pause(wait).await;
            window.ask_to_close();
            self.becomes(&format!("a window closes after {wait} ms"), before, async || {
                self.app.windows().len()
            })
            .await;
        }
    }

    pub async fn windows_and_clipboard(&self, window: &Window) {
        self.closed_at_once().await;
        // The same bytes come back when the file is opened and saved in another window.
        let copy = self.folder.join("copy.wn");
        fs::copy(self.folder.join("letter.wn"), &copy).unwrap();
        self.front(window).await;
        self.press(&["ctrl+o"]).await;
        self.choose(&copy).await;
        let second = self.newest(2).await;
        self.page(&second, "it shows the file", "document.title", json!("copy.wn – WriteThen")).await;
        let text = window.run(TEXT).await.unwrap_or_default();
        self.page(&second, "with the same text", TEXT, text.clone()).await;
        let before = fs::read(&copy).unwrap();
        let written = || fs::metadata(&copy).and_then(|file| file.modified()).ok();
        let opened = written();
        self.press(&["ctrl+s"]).await;
        self.becomes("it is saved", true, async || written().is_some_and(|now| Some(now) != opened)).await;
        self.page(&second, "and has nothing left to save", "writethen.session.call('changed')", json!(0))
            .await;
        self.expect(fs::read(&copy).unwrap() == before, "opened and saved, the bytes are the same");
        // Asked for twice, as by a key that is held a little too long, there is one dialog.
        let twice = "([0, 1].forEach(() => document.activeElement.dispatchEvent(new KeyboardEvent('keydown', \
            { key: 'o', code: 'KeyO', ctrlKey: true, bubbles: true, cancelable: true }))), 0)";
        self.page(&second, "Open…, and once more", twice, json!(0)).await;
        self.choose(&copy).await;
        self.file_dialog(None).await;
        // A file that is open shows its window.
        self.expect(self.app.show_path(copy.clone()).is_ok(), "opened again from the desktop");
        self.windows(2).await;
        // So does one whose page still comes, for whoever clicks once more as nothing shows yet.
        let impatient = self.folder.join("impatient.wn");
        fs::copy(&copy, &impatient).unwrap();
        for _ in 0..2 {
            self.expect(self.app.show_path(impatient.clone()).is_ok(), "opened twice, one after the other");
        }
        let third = self.newest(3).await;
        self.page(&third, "one window shows it", "document.title", json!("impatient.wn – WriteThen")).await;
        self.press(&["ctrl+w"]).await;
        self.windows(2).await;

        // Everything goes from window to window, and text and RTF to other programs.
        self.front(window).await;
        self.press(&["ctrl+a", "ctrl+c"]).await;
        self.becomes("copied as text", text.as_str().map(str::to_owned), async || {
            clipboard::get().await.text
        })
        .await;
        let rtf = self.rtf().await;
        self.expect(rtf.starts_with("{\\rtf1") && rtf.contains("WriteThen"), "and as RTF");
        self.press(&["ctrl+n"]).await;
        let third = self.newest(3).await;
        self.press(&["ctrl+v"]).await;
        self.page(&third, "pasted in another window", TEXT, text).await;
        let formats =
            "writethen.view.lines.flatMap((l) => l.pieces.map((p) => [p.text, p.font, p.size, p.style]))";
        self.page(&third, "with its formats", formats, window.run(formats).await.unwrap_or_default()).await;
        self.copied_elsewhere("from\nelsewhere");
        self.press(&["ctrl+a", "ctrl+v"]).await;
        self.page(&third, "pasted from another program", TEXT, json!("from\nelsewhere")).await;
        self.menu(&third, "Edit", "Show Clipboard").await;
        let shown = "document.getElementById('clipboard').hidden || writethen.clipboard.view?.lines.map((l) => l.pieces[0]?.text)";
        self.page(&third, "Show Clipboard", shown, json!(["from", "elsewhere"])).await;
        self.picture("clipboard").await;
        self.menu(&third, "Edit", "Hide Clipboard").await;
        // In Classic Undo of Copy and Cut gives other programs back what they could paste before.
        self.menu(&third, "Modern", "Classic").await;
        self.press(&["ctrl+a", "ctrl+c"]).await;
        self.on_clipboard("copied", Some("from\nelsewhere")).await;
        self.press(&["Right", "shift+Left", "ctrl+x"]).await;
        self.on_clipboard("cut", Some("e")).await;
        self.press(&["ctrl+z"]).await;
        self.on_clipboard("Undo Cut", Some("from\nelsewhere")).await;
        self.press(&["ctrl+a", "ctrl+c", "Right", "shift+Left", "ctrl+c"]).await;
        self.on_clipboard("copied again", Some("e")).await;
        self.copied_elsewhere("copied meanwhile");
        self.menu(&third, "Edit", "Undo Copy").await;
        self.page(&third, "Undo Copy", "writethen.session.text('undo_item')", json!("Redo Copy")).await;
        self.on_clipboard("what another program copied meanwhile stays", Some("copied meanwhile")).await;
        self.press(&["ctrl+w"]).await;
        let question = "Save changes to the WriteNow document “Untitled” before closing?";
        self.holds("a logout waits for another window", true).await;
        self.answer(&third, question, "Don’t Save").await;
        self.windows(2).await;
        self.holds("until that has gone", false).await;
        self.front(&second).await;
        self.press(&["ctrl+w"]).await;
        self.windows(1).await;
        // Until the window that is left has the keyboard, a key goes to nobody.
        self.front(window).await;
        self.press(&["ctrl+n"]).await;
        let second = self.newest(2).await;
        self.write("one").await;
        self.press(&["ctrl+a", "ctrl+c"]).await;
        self.on_clipboard("the first Copy of a document", Some("one")).await;
        self.press(&["ctrl+z"]).await;
        self.on_clipboard("undone, there is nothing", None).await;
        self.menu(&second, "Classic", "Modern").await;
        self.press(&["ctrl+w"]).await;
        self.answer(&second, UNTITLED, "Don’t Save").await;
        self.windows(1).await;
        self.front(window).await;
        // Quit closes a window that has a dialog open, and the dialog goes with it.
        self.press(&["ctrl+n"]).await;
        let second = self.newest(2).await;
        self.press(&["ctrl+o"]).await;
        self.file_dialog(Some("Open")).await;
        second.ask_to_close();
        self.windows(1).await;
        self.file_dialog(None).await;
        self.front(window).await;
    }

    pub async fn on_clipboard(&self, what: &str, text: Option<&str>) {
        self.becomes(what, text.map(str::to_owned), async || clipboard::get().await.text).await;
    }

    /// RTF: opened, pasted from another program, and files dragged onto the window.
    pub async fn rich_text(&self, window: &Window) {
        const LOOKS: &str =
            "writethen.view.lines.flatMap((l) => l.pieces.map((p) => [p.text, p.font, p.size, p.style]))";
        let rich = json!([["Café ", "Times", 14, 0], ["bold", "Times", 14, 1]]);
        // An é as one byte of the code page, and a zero at the end, as some programs give it.
        let rtf = b"{\\rtf1\\ansi\\ansicpg1252{\\fonttbl{\\f0 Times;}}\\f0\\fs28 Caf\xe9 {\\b bold}\\par}";
        let file = self.folder.join("rich.rtf");
        fs::write(&file, rtf).unwrap();
        self.expect(self.app.show_path(file.clone()).is_ok(), "an RTF file from the desktop");
        let second = self.newest(2).await;
        self.page(&second, "it is a new document", "document.title", json!("rich – WriteThen")).await;
        self.page(&second, "with its formats", LOOKS, rich.clone()).await;
        self.press(&["ctrl+s"]).await;
        self.save_as(Some("rich"), 0, None).await;
        self.page(&second, "Save asks for a name", "document.title", json!("rich.wn – WriteThen")).await;
        self.expect(fs::read(&file).unwrap() == rtf, "the RTF file is as it was");

        self.rich_elsewhere(rtf, "Café bold");
        self.press(&["ctrl+a", "BackSpace"]).await;
        self.page(&second, "it is empty", TEXT, json!("")).await;
        self.press(&["ctrl+v"]).await;
        self.page(&second, "pasted with its formats", LOOKS, rich.clone()).await;
        self.press(&["ctrl+a", "BackSpace"]).await;
        self.page(&second, "it is empty again", TEXT, json!("")).await;
        self.menu(&second, "Edit", "Paste").await;
        self.page(&second, "from the menu too", LOOKS, rich).await;
        self.menu(&second, "Edit", "Show Clipboard").await;
        let shown = "document.getElementById('clipboard').hidden || writethen.clipboard.view?.lines.flatMap((l) => l.pieces.map((p) => p.style))";
        self.page(&second, "Show Clipboard has them", shown, json!([0, 1])).await;
        self.picture("rich-text").await;
        self.menu(&second, "Edit", "Hide Clipboard").await;

        self.dropping(&second, &file).await;
        self.front(&second).await;
        // As it was saved it would go without a question.
        self.write(" More.").await;
        self.press(&["ctrl+w"]).await;
        self.answer(&second, "Do you want to save the changes to “rich.wn”?", "Don’t Save").await;
        self.windows(1).await;
        self.front(window).await;
    }

    /// A MacWrite document, opened and put in.
    pub async fn mac_write(&self, window: &Window) {
        let file = self.folder.join("old letter");
        fs::write(&file, macwrite(&["Dear Ann,", "hello"])).unwrap();
        self.expect(self.app.show_path(file.clone()).is_ok(), "a MacWrite document from the desktop");
        let second = self.newest(2).await;
        self.page(&second, "it is a new one", "document.title", json!("old letter – WriteThen")).await;
        self.page(&second, "with its text", TEXT, json!("Dear Ann,\nhello")).await;
        self.picture("macwrite").await;
        // What a copy as MacWrite lacks is said once it is there.
        second.run("writethen.session.say('type', '→')").await.unwrap();
        self.menu(&second, "File", "Save As…").await;
        self.save_as(Some("lost"), 5, None).await;
        let said = "1 character that MacWrite does not have became a question mark in the copy. \
            The document itself has not changed.";
        self.page(&second, "it says what is lost", ASKS, json!(said)).await;
        self.expect(self.folder.join("lost.mw").exists(), "of a copy that is there");
        self.picture("macwrite-lost").await;
        self.answer(&second, said, "OK").await;
        self.press(&["ctrl+w"]).await;
        self.answer(&second, "Do you want to save the changes to “old letter”?", "Don’t Save").await;
        self.windows(1).await;
        self.expect(fs::read(&file).unwrap() == macwrite(&["Dear Ann,", "hello"]), "the file is as it was");
        self.front(window).await;
    }

    /// A program for mail opens what came with a letter in a folder of its own, where nobody finds it again: Save
    /// asks where to put it, among the user's documents, and goes on there.
    pub async fn out_of_a_letter(&self, window: &Window) {
        let place = std::env::temp_dir().join(format!("writethen-letter-{}", std::process::id()));
        fs::create_dir_all(&place).unwrap();
        for (from, name, kind) in [("letter.wn", "invited.wn", 0), ("to Word.docx", "invited.docx", 2)] {
            let (file, kept) = (place.join(name), self.folder.join(name));
            fs::copy(self.folder.join(from), &file).unwrap();
            let before = fs::read(&file).unwrap();
            self.expect(self.app.show_path(file.clone()).is_ok(), &format!("{name} of a letter"));
            let second = self.newest(2).await;
            let title = json!(format!("{name} – WriteThen"));
            self.page(&second, "it opens", "document.title", title.clone()).await;
            self.write("Mine. ").await;
            self.press(&["ctrl+s"]).await;
            // The type that it proposes: another one would change the name.
            self.save_as(Some(name), kind, None).await;
            let changed = "writethen.session.call('changed')";
            self.page(&second, "Save asks where to put it", changed, json!(0)).await;
            self.expect(fs::read(&file).unwrap() == before, "the letter's own is as it was");
            let first = fs::read(&kept).unwrap_or_default();
            self.expect(!first.is_empty() && first != before, "and the document is there");
            self.write("More. ").await;
            self.press(&["ctrl+s"]).await;
            self.page(&second, "from then on it is saved there", changed, json!(0)).await;
            self.expect(fs::read(&kept).is_ok_and(|now| now != first), "without a question");
            self.page(&second, "with its name", "document.title", title).await;
            self.press(&["ctrl+w"]).await;
            self.windows(1).await;
            fs::remove_file(&file).unwrap();
        }
        fs::remove_dir(&place).unwrap();
        self.front(window).await;
    }

    /// A document of Word: opened, with what it does not have of the file, and saved in its place or beside it.
    pub async fn word(&self, window: &Window) {
        let docx = include_bytes!("../../core/tests/files/edited.docx");
        let file = self.folder.join("edited.docx");
        fs::write(&file, docx).unwrap();
        self.expect(self.app.show_path(file.clone()).is_ok(), "a document of Word from the desktop");
        let second = self.newest(2).await;
        let said = "WriteThen left out 2 comments, the text that was marked as deleted and 1 picture that it \
            cannot show.";
        self.page(&second, "it says what is left out", ASKS, json!(said)).await;
        self.picture("word").await;
        self.answer(&second, said, "OK").await;
        let title = async |window: &Window, title: &str| {
            let wanted = json!(format!("{title} – WriteThen"));
            self.page(window, &format!("the title is {title}"), "document.title", wanted).await;
        };
        title(&second, "edited.docx").await;
        let words = "The garden\nDear Ann, the new seeds are in.\nBeans\t12\nPeas\t30\n[Picture: The plan]";
        self.page(&second, "with its text", TEXT, json!(words)).await;
        // Word's own file is not written over without a word.
        let lost = "WriteThen cannot save everything that is in “edited.docx”.";
        self.write("X").await;
        self.press(&["ctrl+s"]).await;
        self.page(&second, "it asks before something is lost", ASKS, json!(lost)).await;
        self.picture("word-lost").await;
        self.answer(&second, lost, "Cancel").await;
        self.expect(fs::read(&file).unwrap() == docx, "the file is as it was");
        self.press(&["ctrl+s"]).await;
        self.answer(&second, lost, "Save a Copy").await;
        self.save_as(Some("to Word"), 2, None).await;
        let copy = self.folder.join("to Word.docx");
        title(&second, "to Word.docx").await;
        self.page(&second, "of which nothing is to be told", ASKS, json!(null)).await;
        self.expect(fs::read(&file).unwrap() == docx, "the file is as it was");
        let changed = "writethen.session.call('changed')";
        let first = fs::read(&copy).unwrap_or_default();
        self.expect(first.starts_with(b"PK"), "the copy is there");
        self.write("Y").await;
        self.press(&["ctrl+s"]).await;
        self.page(&second, "saved in the copy", changed, json!(0)).await;
        self.expect(fs::read(&copy).is_ok_and(|now| now.starts_with(b"PK") && now != first), "which has it");
        self.press(&["ctrl+w"]).await;
        self.windows(1).await;
        self.expect(self.app.show_path(copy.clone()).is_ok(), "the copy opens");
        let second = self.newest(2).await;
        title(&second, "to Word.docx").await;
        self.page(&second, "with the same text", TEXT, json!(format!("XY{words}"))).await;
        self.page(&second, "and nothing is told of it", ASKS, json!(null)).await;

        // The first one replaced, after a question; another program changed it meanwhile.
        self.expect(self.app.show_path(file.clone()).is_ok(), "the first one");
        let third = self.newest(3).await;
        self.answer(&third, said, "OK").await;
        self.write("Z").await;
        self.press(&["ctrl+s"]).await;
        self.answer(&third, lost, "Replace").await;
        self.page(&third, "Replace saves", changed, json!(0)).await;
        self.expect(fs::read(&file).is_ok_and(|now| now.starts_with(b"PK") && now != docx), "in the file");
        fs::write(&file, docx).unwrap();
        self.write("Z").await;
        self.press(&["ctrl+s"]).await;
        let question = "Another program has changed “edited.docx” since it was opened or saved here. Replace it all the same?";
        self.answer(&third, question, "Replace").await;
        self.page(&third, "Replace saves that too", changed, json!(0)).await;
        // It goes on in a file of WriteThen's own, and from there in one for Word: neither changes the other.
        self.menu(&third, "File", "Save As…").await;
        self.save_as(Some("both"), 0, None).await;
        title(&third, "both.wn").await;
        let own = fs::read(self.folder.join("both.wn")).unwrap_or_default();
        self.write("Z").await;
        self.menu(&third, "File", "Save As…").await;
        // A name that ends in .docx means a document of Word, whatever type is chosen.
        self.save_as(Some("both.docx"), 0, None).await;
        title(&third, "both.docx").await;
        self.page(&third, "with nothing left to save", changed, json!(0)).await;
        self.expect(fs::read(self.folder.join("both.wn")).ok() == Some(own), "its first file stays");
        // Whoever closes a changed one saves it there.
        let before = fs::read(self.folder.join("both.docx")).unwrap_or_default();
        self.write("Z").await;
        self.press(&["ctrl+w"]).await;
        self.answer(&third, "Do you want to save the changes to “both.docx”?", "Save").await;
        self.windows(2).await;
        let after = fs::read(self.folder.join("both.docx")).unwrap_or_default();
        self.expect(after.starts_with(b"PK") && after != before, "saved before it closed");
        self.front(&second).await;
        self.press(&["ctrl+w"]).await;
        self.windows(1).await;
        // For the next steps.
        fs::write(&file, docx).unwrap();
        self.front(window).await;
    }

    /// Undoes all since the document was saved.
    pub async fn undone(&self, window: &Window) {
        let undo = "writethen.act((s) => { for (let k = 0; k < 9 && s.call('changed'); k++) s.call('revert'); }), writethen.session.call('changed')";
        self.page(window, "Revert to Saved", undo, json!(0)).await;
    }

    /// Files dragged onto a window: a picture, and documents, one of them `file`.
    async fn dropping(&self, second: &Window, file: &Path) {
        let picture = self.picture("before-the-drop").await;
        // It shows its place while it is over the text, and goes there: 425 down in the window, not to the end.
        // All lines are on the first page, however high the font makes them: a page's text does not begin at its top.
        let lines = "writethen.act((s) => s.say('type', '\\r'.repeat(20))), window.shown = null,
            addEventListener('dragover', () => { shown = writethen.landing; }), 1";
        self.page(second, "more lines of text", lines, json!(1)).await;
        // From the start of the document: the window went along with what was typed, as far as its height made it.
        let under = "document.getElementById('desk').scrollTop = 0,
            window.line = writethen.view.lines.findLastIndex((l) => l.top <= writethen.pages.fromScreen(425, 425)[1]),
            line > 3 && line < 20";
        self.page(second, "lines of text under the mouse", under, json!(true)).await;
        self.drag(second, &[&picture]).await;
        let there = "writethen.view.lines.findIndex((l) => l.pieces.some((p) => p.graphic)) === line";
        self.page(
            second,
            "a picture dropped on the window is in the text, where it was let go",
            there,
            json!(true),
        )
        .await;
        let marked = "shown && [shown.width, shown.y === writethen.view.lines[line].top, writethen.landing]";
        self.page(second, "its place showed before", marked, json!([1, true, null])).await;
        // The same picture as a copied file, with one that is none. It is a line more, and another may go out of sight.
        let letters =
            "writethen.session.json('print_json').pages.flatMap((p) => p.lines).flatMap((l) => l.pieces)
            .filter((p) => !p.graphic).map((p) => p.text).join('').length";
        let letters = format!("window.letters ??= {letters}, {letters} - window.letters");
        self.page(second, "the text", &letters, json!(0)).await;
        self.files_elsewhere(&[&picture, file]);
        self.front(second).await;
        self.press(&["ctrl+v"]).await;
        let pictures = "writethen.view.lines.flatMap((l) => l.pieces).filter((p) => p.graphic).length";
        self.page(second, "a copied file with a picture is pasted as the picture", pictures, json!(2)).await;
        self.page(second, "and not as where it is", &letters, json!(0)).await;
        self.drag(second, &[file, &self.folder.join("copy.wn")]).await;
        self.windows(4).await;
        for name in ["rich", "copy.wn"] {
            let title = json!(format!("{name} – WriteThen"));
            let there = RefCell::new(None);
            self.becomes(&format!("a dropped document has a window: {name}"), true, async || {
                for shown in self.app.windows() {
                    if shown.run("document.title").await.unwrap_or_default() == title {
                        there.replace(Some(shown));
                    }
                }
                there.borrow().is_some()
            })
            .await;
            if let Some(shown) = there.into_inner() {
                self.front(&shown).await;
                // Without a question, also what was made of the RTF file: nothing in it was changed.
                shown.ask_to_close();
            }
        }
        self.windows(2).await;
    }

    /// Prints with the system's dialog, and looks at what comes out.
    pub async fn printing(&self, window: &Rc<Window>) {
        let printed = self.printed(window, "letter-printed", Pages::All).await;
        self.came_out(window, &printed, 1, (612., 792.), 0).await;
        // A4 lying down, three pages; the second has its line far down.
        let setup = "writethen.act((s) => { s.setPageSetup({ ...s.pageSetup(), paperWidth: 842, paperHeight: 595 });
            s.say('key', 'alt+Down'); s.call('insert', 2); s.say('type', '\\r'.repeat(25) + 'Two'); s.call('insert', 2); s.say('type', 'Three'); }), 1";
        self.page(window, "A4 lying down", setup, json!(1)).await;
        let printed = self.printed(window, "a4-printed", Pages::All).await;
        self.came_out(window, &printed, 3, (842., 595.), 0).await;
        let printed = self.printed(window, "a4-two-printed", Pages::From(2, 3)).await;
        self.came_out(window, &printed, 2, (842., 595.), 1).await;
        let printed = self.printed(window, "a4-odd-printed", Pages::OddBackwards).await;
        self.came_out(window, &printed, 2, (842., 595.), 2).await;
        // Standing: WebKitGTK counts pages in whole pixels, and a sheet too many comes easily.
        let setup = "writethen.act((s) => s.setPageSetup({ ...s.pageSetup(), paperWidth: 595, paperHeight: 842 })), 1";
        self.page(window, "A4 standing", setup, json!(1)).await;
        let printed = self.printed(window, "a4-standing-printed", Pages::All).await;
        self.came_out(window, &printed, 3, (595., 842.), 0).await;
        self.undone(window).await;
        self.picture_text(window).await;
        self.undone(window).await;
        self.fractional_widths(window).await;
        self.undone(window).await;
    }

    /// Whether so many pages came out, of this size in points, and whether the first of them, which is `page`
    /// of the document, has its first line where the core puts that.
    async fn came_out(
        &self,
        window: &Window,
        printed: &Printed,
        pages: usize,
        size: (f64, f64),
        page: usize,
    ) {
        let near = |one: f64, other: f64| (one - other).abs() < 1.;
        self.expect(
            printed.pages == pages && near(printed.size.0, size.0) && near(printed.size.1, size.1),
            &format!("printed: {} of {} x {} points", printed.pages, printed.size.0, printed.size.1),
        );
        let line = format!(
            "Promise.all([import('./core.js'), import('./draw.js')]).then(([{{ cssFont }}, {{ drawPrinted }}]) => {{
                const line = writethen.session.json('print_json').pages[{page}].lines.find((l) => l.pieces[0]?.text);
                const [p, c] = [line.pieces[0], document.createElement('canvas').getContext('2d')];
                c.font = cssFont(p.font, p.size, p.style);
                const m = c.measureText(p.text);
                // The core tells how wide its words are to be, whatever the font: so as wide as on the screen.
                Object.assign(c.canvas, {{ width: 900, height: 900 }});
                drawPrinted(c, {{ boxes: [], rules: [], lines: [line] }});
                const right = c.getImageData(0, 0, 900, 900).data.reduce((right, dot, n) =>
                    n % 4 === 3 && dot > 95 ? Math.max(right, (n >> 2) % 900 + 1) : right, 0);
                return [p.x - m.actualBoundingBoxLeft, right,
                    line.top + line.baseline - m.actualBoundingBoxAscent, line.top + line.baseline];
            }})"
        );
        let line = window.run(&line).await.unwrap_or_default();
        let wanted = [0, 1, 2, 3].map(|n| line[n].as_f64().unwrap_or_default());
        let rows = (wanted[2] as usize).saturating_sub(40)..wanted[3] as usize + 2;
        let ink = printed.first.ink(rows).unwrap_or_default().map(|dot| dot as f64);
        let ink = [ink[0], ink[1] + 1., ink[2], ink[3] + 1.];
        // Its letters may go below the line.
        let off: Vec<_> = ink.iter().zip(wanted).map(|(ink, wanted)| ink - wanted).collect();
        self.expect(
            off[..3].iter().all(|off| off.abs() < 1.6) && (-1.6..3.).contains(&off[3]),
            &format!("the first line is where it belongs: {ink:?} for {wanted:.1?}"),
        );
    }

    /// The text of a QuickDraw picture is on the paper: a word that a white rectangle goes over but for its
    /// first letter, and one turned to white on black (spec/pictures.md).
    pub async fn picture_text(&self, window: &Rc<Window>) {
        let words = |words: &[i16]| words.iter().flat_map(|n| n.to_be_bytes()).collect::<Vec<u8>>();
        let says = |y, x| [&[0x28][..], &words(&[y, x]), &[6], b"HHHHHH"].concat();
        let pict = [vec![0; 512], words(&[0, 0, 0, 80, 160]), vec![0x11, 1, 0x0d], words(&[24])];
        let first = [says(30, 10), vec![0x32], words(&[8, 30, 34, 160])];
        let second = [says(70, 10), vec![0x33], words(&[48, 0, 76, 160]), vec![0xff]];
        let file = self.folder.join("words.pict");
        fs::write(&file, [pict.concat(), first.concat(), second.concat()].concat()).unwrap();
        window.run("writethen.act((s) => s.say('key', 'alt+Up')), 1").await.unwrap();
        self.put_in(window, &file).await;
        let place = "writethen.session.json('print_json').pages[0].lines.flatMap((l) => l.pieces.filter((p) => p.graphic).map((p) => [p.x, l.top + l.baseline - 80]))";
        self.page(window, "a picture with text", &format!("{place}.length"), json!(1)).await;
        self.picture("picture-text").await;
        let place = window.run(place).await.unwrap_or_default();
        let at = |n: usize| place[0][n].as_f64().unwrap_or_default() as i32;
        let page = self.printed(window, "words-printed", Pages::All).await.first;
        // How much of a rectangle of the picture is dark.
        let dark = |[x, y, width, height]: [i32; 4]| {
            let dots = (0..width * height).map(|n| (at(0) + x + n % width, at(1) + y + n / width));
            let dark = dots.filter(|&(x, y)| page.light(x as usize, y as usize) < 128).count();
            dark as f64 / f64::from(width * height)
        };
        let inks = [[8, 10, 20, 24], [32, 10, 100, 24], [135, 50, 20, 20], [10, 52, 60, 18]].map(dark);
        self.expect(
            (0.1..0.9).contains(&inks[0])
                && inks[1] == 0.0
                && inks[2] == 1.0
                && (0.4..0.95).contains(&inks[3]),
            &format!("a letter, nothing, black, and white letters on black are printed: {inks:?}"),
        );

        // Copied alone it is a picture for other programs too, sharper than the screen as it has text.
        self.press(&["shift+Left", "ctrl+c"]).await;
        self.becomes("a picture on the clipboard", true, async || self.copied_picture().await.is_some())
            .await;
        let png = self.copied_picture().await.unwrap_or_default();
        fs::write(self.folder.join("copied.png"), &png).unwrap();
        let bytes = "Uint8Array.from(atob(DATA), (c) => c.charCodeAt())"
            .replace("DATA", &json!(base64(&png)).to_string());
        let size =
            format!("createImageBitmap(new Blob([{bytes}])).then((image) => [image.width, image.height])");
        self.page(window, "copied as a PNG file", &size, json!([640, 320])).await;
        // 288 pixels an inch, once: whatever the browser wrote of it itself would be before this.
        let about = |name: &[u8]| png.windows(4).filter(|part| part == &name).count();
        let inch = [11339_u32.to_be_bytes(), 11339_u32.to_be_bytes()].concat();
        let known = about(b"pHYs") == 1 && png.get(41..49) == Some(&inch);
        self.expect(known, "that says how large it is");
        self.on_clipboard("without text", None).await;
        let rtf = self.rtf().await;
        self.expect(rtf.contains("\\pngblip") && rtf.contains("\\macpict"), "and in RTF");
        self.press(&["Right", "ctrl+v"]).await;
        let ids = "((ids) => ids.length === 2 && ids[0] === ids[1])(writethen.view.lines.flatMap((l) => l.pieces).filter((p) => p.graphic).map((p) => p.graphic.id))";
        self.page(window, "pasted it is the same picture", ids, json!(true)).await;
    }

    /// Page Setup's Fractional Widths, off and on: rows of bars show in the window and on paper that characters
    /// are drawn as wide as they are laid out.
    pub async fn fractional_widths(&self, window: &Rc<Window>) {
        let bars = "writethen.act((s) => { s.say('key', 'alt+a'); s.say('key', 'Left'); s.say('font', 'Courier'); s.say('type', '|'.repeat(50) + '\\r'); }), 1";
        self.page(window, "a row of bars", bars, json!(1)).await;
        let wide = "import('./core.js').then(({ widthOf }) => widthOf('Courier', writethen.view.lines[0].pieces[0].size, 0, '|'))";
        let wide = window.run(wide).await.ok().and_then(|w| w.as_f64()).unwrap_or_default();
        self.expect(wide > 7.1, &format!("the font's own bar is {wide} points wide, WriteNow's 7"));
        // From the first bar's ink to the last one's.
        let seen = "(() => {
            const [line, canvas, scale] = [writethen.view.lines[0], document.getElementById('view'), devicePixelRatio];
            const [x, y] = [line.pieces[0].x, line.top + line.baseline - 4 - writethen.pages.top];
            const { data } = canvas.getContext('2d').getImageData(x * scale, y * scale, 400 * scale, 1);
            const dark = Array.from({ length: 400 * scale }, (_, k) => k).filter((k) => data[4 * k + 3] > 40 && data[4 * k] < 200);
            return (dark.at(-1) - dark[0]) / scale;
          })()";
        let line = "(({ top, baseline, pieces }) => [pieces[0].x, top + baseline])(writethen.session.json('print_json').pages[0].lines.find((l) => l.pieces[0]?.text.startsWith('||')))";
        for (on, step) in [(0, 7.0), (1, wide)] {
            let set = format!(
                "writethen.act((s) => s.setPageSetup({{ ...s.pageSetup(), fractional: {on} }})), writethen.session.pageSetup().fractional"
            );
            self.page(window, "Fractional Widths", &set, json!(on)).await;
            let window_ink = window.run(seen).await.ok().and_then(|w| w.as_f64()).unwrap_or_default();
            let place = window.run(line).await.unwrap_or_default();
            let at = |n: usize| place[n].as_f64().unwrap_or_default() as usize;
            // GTK would ask before it replaces a file.
            let name = if on == 1 { "bars-fractional" } else { "bars" };
            let sheet = self.printed(window, &format!("{name}-printed"), Pages::All).await.first;
            let mut dark = (at(0)..at(0) + 400).filter(|x| sheet.light(*x, at(1) - 4) < 200);
            let paper_ink =
                dark.next().zip(dark.next_back()).map_or(0., |(first, last)| (last - first) as f64);
            self.expect(
                [window_ink, paper_ink].iter().all(|ink| (ink - 49.0 * step).abs() < 1.6),
                &format!(
                    "the last of 50 bars is {window_ink} from the first, {paper_ink} on paper, for {}",
                    49.0 * step
                ),
            );
            self.picture(name).await;
        }
    }

    pub async fn preview(&self, window: &Window) {
        self.menu(window, "File", "Print Preview").await;
        self.page(window, "Print Preview", "!document.getElementById('preview').hidden", json!(true)).await;
        self.picture("preview").await;
        self.press(&["Return"]).await;
        self.page(window, "and back", "document.getElementById('preview').hidden", json!(true)).await;
    }

    /// What Modern has of today's programs: the menu of the right mouse button, and their keys.
    pub async fn habits(&self, window: &Window) {
        const MENU: &str = "((menu) => menu.hidden ? null : [...menu.querySelectorAll('button:enabled')].map((b) => b.firstChild.textContent))
            (document.getElementById('context'))";
        self.press(&["ctrl+n"]).await;
        let second = self.newest(2).await;
        let screen = second.run("devicePixelRatio").await.unwrap_or_default();
        self.write("The qick").await;
        let first = "writethen.session.json('guesses_json')[0]";
        self.page(&second, "the words come by themselves", first, json!("quick")).await;
        self.write(" fox").await;
        let word = "(({ caret }) => writethen.pages.toScreen(caret.x - 30, caret.y + caret.height / 2))(writethen.view)";
        let at = second.run(word).await.unwrap_or_default();
        let at = [0, 1].map(|n| at[n].as_f64().unwrap_or_default());
        self.right_click_at(&second, at[0], at[1]).await;
        let first = format!("{MENU}?.[0]");
        self.page(&second, "a guess for a wrong word", &first, json!("quick")).await;
        self.picture("right-click").await;
        self.press(&["Down", "Return"]).await;
        self.page(&second, "it takes the word's place", TEXT, json!("The quick fox")).await;
        self.press(&["shift+F10"]).await;
        self.page(&second, "Shift+F10 opens it too", MENU, json!(["Paste", "Select All"])).await;
        self.press(&["Escape"]).await;
        self.page(&second, "and Escape closes it", MENU, json!(null)).await;
        const ZOOM: &str = "Math.round(writethen.pages.zoom * 100)";
        for (keys, size) in [("ctrl+equal", 125), ("ctrl+KP_Add", 150), ("ctrl+minus", 125), ("ctrl+0", 100)]
        {
            self.press(&[keys]).await;
            self.page(&second, &format!("{keys} zooms"), ZOOM, json!(size)).await;
        }
        self.press(&["ctrl+shift+minus"]).await;
        let undo = "writethen.session.text('undo_item')";
        self.page(&second, "a soft hyphen by its key", undo, json!("Undo Soft Hyphen")).await;
        self.page(&second, "and nothing but the pages is larger", "devicePixelRatio", screen).await;
        self.press(&["ctrl+z", "ctrl+Home", "ctrl+Right", "ctrl+shift+Right", "ctrl+x"]).await;
        self.on_clipboard("a word is selected by its keys and cut", Some("quick ")).await;
        self.press(&["ctrl+z"]).await;
        self.page(&second, "Undo brings it back", TEXT, json!("The quick fox")).await;
        self.on_clipboard("and leaves the clipboard", Some("quick ")).await;
        for redo in ["ctrl+y", "ctrl+shift+z"] {
            self.press(&[redo]).await;
            self.page(&second, &format!("{redo} is Redo"), TEXT, json!("The fox")).await;
            self.press(&["ctrl+z"]).await;
            self.page(&second, "and Undo again", TEXT, json!("The quick fox")).await;
        }
        self.press(&["End", "ctrl+BackSpace", "Home", "ctrl+Delete"]).await;
        self.page(&second, "words are deleted by keys", TEXT, json!("quick ")).await;
        self.press(&["ctrl+h"]).await;
        let field = "document.activeElement.labels?.[0]?.textContent.trim()";
        self.page(&second, "Ctrl+H begins at the words to replace with", field, json!("Replace with:")).await;
        self.picture("find-and-replace").await;
        self.press(&["Escape", "ctrl+shift+s"]).await;
        self.file_dialog(Some("Save As")).await;
        self.press(&["Escape"]).await;
        self.file_dialog(None).await;
        self.front(&second).await;
        self.raised(&second).await;
        self.wide_page(&second).await;
        self.paragraph_space(&second).await;
        self.ruler_and_table(&second).await;
        self.press(&["ctrl+w"]).await;
        let question = UNTITLED;
        self.answer(&second, question, "Don’t Save").await;
        self.windows(1).await;
        self.front(window).await;
    }

    /// The keys of Superscript and Subscript, which also put the text back on the line, and those that leave the field
    /// for the line spacing.
    async fn raised(&self, window: &Window) {
        let height =
            "((up) => Math.abs(up) > 1 ? Math.sign(up) : up)(writethen.session.json('format_json').vertical)";
        self.press(&["ctrl+a"]).await;
        for (key, up) in [
            ("ctrl+l", -1),
            ("ctrl+l", 0),
            ("ctrl+period", 1),
            ("ctrl+l", -1),
            ("ctrl+period", 1),
            ("ctrl+period", 0),
        ] {
            self.press(&[key]).await;
            self.page(window, &format!("{key} makes the height"), height, json!(up)).await;
        }
        let spacing = "[writethen.session.json('format_json').ruler.spacing, document.activeElement.id]";
        for (typed, key, wanted) in [("30", "Return", 30), ("40", "Escape", 30), ("16", "Return", 16)] {
            self.click(window, "the line spacing", "document.querySelector('#ruler input')").await;
            self.press(&["ctrl+a"]).await;
            self.write(typed).await;
            self.press(&[key]).await;
            let what = format!("{key} after {typed} goes back to the text");
            self.page(window, &what, spacing, json!([wanted, "keys"])).await;
        }
    }

    /// On a page that is wider than the window a new line begins in sight.
    async fn wide_page(&self, window: &Window) {
        self.press(&["ctrl+0", "ctrl+equal", "ctrl+equal", "ctrl+equal", "ctrl+equal", "ctrl+equal"]).await;
        self.page(window, "four times as large", "writethen.pages.zoom", json!(4)).await;
        // How far the desk is scrolled, or null while the line's start is beside it.
        let start = "((desk, { left }) => writethen.pages.toScreen(left, 0)[0] < desk.getBoundingClientRect().left ? null : desk.scrollLeft)
            (document.getElementById('desk'), writethen.session.json('format_json').ruler)";
        self.press(&["ctrl+a"]).await;
        self.write("The quick brown fox jumps over the lazy dog, and the dog").await;
        self.page(window, "the end of a long line shows, and not its start", start, json!(null)).await;
        self.picture("wide-page").await;
        self.press(&["Return"]).await;
        self.page(window, "the next line's start does", start, json!(0)).await;
        self.write("Two").await;
        self.page(window, "and the page stays there", start, json!(0)).await;
        self.press(&["ctrl+0"]).await;
    }

    /// Format ▸ Space Between Paragraphs…, by the keys once it is there.
    async fn paragraph_space(&self, window: &Window) {
        self.press(&["ctrl+a"]).await;
        self.write("One\nTwo").await;
        self.press(&["ctrl+a"]).await;
        self.menu(window, "Format", "Space Between Paragraphs…").await;
        let field = "document.querySelector('#dialog[open] input:focus')?.value ?? null";
        self.page(window, "a field for the space above has the keyboard", field, json!("0")).await;
        self.press(&["Tab"]).await;
        self.write("1.000,5").await;
        self.press(&["Return"]).await;
        let refused = "(({ value, validationMessage }) => [value, validationMessage])(document.querySelector('#dialog[open] input:focus'))";
        let wanted = json!(["1.000,5", "Type a number from 0 to 1584."]);
        self.page(window, "what is no number is refused, and stays", refused, wanted).await;
        self.picture("number-refused").await;
        self.press(&["ctrl+a"]).await;
        self.write("8,0").await;
        self.picture("paragraph-space").await;
        self.press(&["Return"]).await;
        let tops = "(({ lines }) => lines.map((line) => line.top - lines[0].top))(writethen.view)";
        self.page(window, "eight points between two paragraphs", tops, json!([0, 24])).await;
        let highlight = "writethen.view.highlight.map((r) => r.height)";
        self.page(window, "with the highlight between them", highlight, json!([16, 8, 16])).await;
        self.picture("paragraph-space-selected").await;
    }

    /// The first line's mark and the line between two columns, dragged by the mouse, the ways back from a note, and
    /// what is said before it goes with its text.
    async fn ruler_and_table(&self, window: &Window) {
        let at = async |script: &str| {
            let at = window.run(script).await.unwrap_or_default();
            [0, 1].map(|n| at[n].as_f64().unwrap_or_default())
        };
        self.press(&["ctrl+a"]).await;
        self.write("Above").await;
        let first = "(({ first, left }) => first - left)(writethen.session.json('format_json').ruler)";
        self.page(window, "the first line begins at the margin", first, json!(0)).await;
        let mark = "(({ right, bottom }) => [right - 3, bottom - 3])([...document.querySelectorAll('#ruler .handle')]
            .find((g) => g.querySelector('title').textContent === 'First line').querySelector('rect').getBoundingClientRect())";
        let [x, y] = at(mark).await;
        self.pull(window, [x, y], [x + 36., y]).await;
        self.page(window, "its mark is taken beside it", first, json!(36)).await;
        self.press(&["ctrl+shift+n"]).await;
        self.write("Below").await;
        let view = "[writethen.view.view, document.getElementById('way-back').hidden]";
        self.page(window, "a note stands alone, with a way back", view, json!(["footnotes", false])).await;
        self.picture("way-back").await;
        self.click(window, "Back to the Text", "document.querySelector('#way-back button')").await;
        self.page(window, "it leads to the text, and is gone", view, json!(["document", true])).await;
        self.menu(window, "View", "Footnote View").await;
        self.page(window, "the notes again", view, json!(["footnotes", false])).await;
        self.press(&["Escape"]).await;
        self.page(window, "Escape leads back too", view, json!(["document", true])).await;
        self.press(&["BackSpace"]).await;
        self.answer(window, "This also deletes the footnote that belongs to this text.", "Cancel").await;
        self.press(&["ctrl+shift+t", "Return"]).await;
        let place = "writethen.session.json('reading_json').place";
        self.page(window, "a new table begins in its first cell", place, json!("Table, row 1, column 1"))
            .await;
        let edge = "writethen.view.columns[0].x";
        let before = window.run(edge).await.unwrap_or_default().as_f64().unwrap_or_default();
        let line = "(({ columns: [{ x, y }] }) => writethen.pages.toScreen(x + 2, y + 8))(writethen.view)";
        let [x, y] = at(line).await;
        self.pull(window, [x, y], [x + 40., y + 3.]).await;
        let moved = format!("Math.abs({edge} - {before} - 40) < 2");
        self.page(window, "a column gets wider", &moved, json!(true)).await;
        self.click(window, "Borders", "document.querySelector('#palette button:last-of-type')").await;
        let now = "[...document.querySelectorAll('#dialog[open] select')].map((select) => select.value)";
        self.page(window, "the lines that a cell has", now, json!(["1", "1", "1", "1", "1"])).await;
        self.picture("borders").await;
        self.press(&["Escape"]).await;
    }

    /// The end of the View menu: the documents' windows, and what puts them elsewhere.
    pub async fn arranging(&self, window: &Rc<Window>) {
        self.press(&["ctrl+n"]).await;
        let second = self.newest(2).await;
        self.press(&["ctrl+n"]).await;
        let third = self.newest(3).await;
        self.page(&third, "new documents are counted", "document.title", json!("Untitled 2 – WriteThen"))
            .await;
        let system = &self.app.system;
        let off = !system.places_windows();
        let list = "[...document.querySelectorAll('#menus .open .items button')].slice(-5).map((b) =>
            [b.firstChild.textContent, b.disabled, b.classList.contains('checked')])";
        let listed = json!([
            ["Clean Up Windows…", off, false],
            ["Send Window Behind", off, false],
            ["letter.wn", false, false],
            ["Untitled", false, false],
            ["Untitled 2", false, true],
        ]);
        self.write("a").await;
        self.becomes("a dot for its changes", "• Untitled 2 – WriteThen".to_owned(), async || {
            third.title()
        })
        .await;
        self.open_menu(&third, "View").await;
        self.page(&third, "the View menu lists the windows", list, listed).await;
        self.picture("list-of-windows").await;
        self.press(&["Escape", "ctrl+z"]).await;
        self.becomes("and none without", "Untitled 2 – WriteThen".to_owned(), async || third.title()).await;
        self.menu(&third, "View", "letter.wn").await;
        self.becomes("a window from the list comes to the front", true, async || window.is_active()).await;
        if !off {
            let order = async |what: &str, wanted: [&Rc<Window>; 3]| {
                self.becomes(what, wanted.map(|window| window.title()).to_vec(), async || {
                    system.stacked(self.app.windows()).iter().map(|window| window.title()).collect::<Vec<_>>()
                })
                .await;
                self.becomes("the front one has the keyboard", true, async || wanted[0].is_active()).await;
            };
            order("it is in front of the others", [window, &third, &second]).await;
            self.front(window).await;
            self.menu(window, "View", "Send Window Behind").await;
            order("Send Window Behind", [&third, &second, window]).await;
            self.front(&third).await;
            self.menu(&third, "View", "Send Window Behind").await;
            order("the next one too", [&second, window, &third]).await;
            self.front(&second).await;
            self.menu(&second, "View", "Send Window Behind").await;
            order("once more, and the first is back", [window, &third, &second]).await;
            self.front(window).await;
            // The screen knows what a window that was maximized measures before the program has heard of it.
            let normal = second.place();
            second.go(Place { maximized: true, ..normal });
            self.becomes("it fills the screen", true, async || second.place().maximized).await;
            pause(300).await;
            second.go(normal);
            second.outline();
            std::thread::sleep(Duration::from_millis(500));
            second.put(Rect { x: 40., y: 40., width: 700., height: 600. });
            self.becomes("one that was maximized gets its size", [40., 40., 700., 600.], async || {
                let Rect { x, y, width, height } = second.outline();
                [x, y, width, height]
            })
            .await;
            // One that is maximized gets a place as well.
            second.go(Place { maximized: true, ..second.place() });
            self.becomes("a window is maximized", true, async || second.place().maximized).await;
            // Windows puts such a window in front.
            self.front(window).await;
            self.becomes("three windows, the letter in front", (3, true), async || {
                let all = system.stacked(self.app.windows());
                (all.len(), all.first().is_some_and(|first| Rc::ptr_eq(first, window)))
            })
            .await;
            let all = system.stacked(self.app.windows());
            for (name, arrangement) in [
                ("Each title above the next", Arrangement::Fanned),
                ("Small, in rows", Arrangement::Small),
                ("Beside each other", Arrangement::Beside),
            ] {
                self.menu(window, "View", "Clean Up Windows…").await;
                self.page(
                    window,
                    "a dialog",
                    "document.querySelectorAll('.arrangements button').length",
                    json!(5),
                )
                .await;
                self.picture("clean-up").await;
                self.click(
                    window,
                    name,
                    &format!("document.querySelector('.arrangements [title={}]')", json!(name)),
                )
                .await;
                let Some(Screen { room, scale }) = system.screens().first().copied() else { return };
                let smallest = (SMALLEST.0 * scale, SMALLEST.1 * scale);
                let title = window.title_height();
                let frames =
                    arrangement.frames(&[660. * scale; 3], (room.width, room.height), smallest, title);
                let wanted = frames.iter().map(|at| [room.x + at.x, room.y + at.y, at.width, at.height]);
                let wanted: Vec<_> = wanted.map(|at| at.map(|length| length as i32)).collect();
                self.becomes(name, wanted, async || {
                    let places = all.iter().map(|window| window.outline());
                    places.map(|at| [at.x, at.y, at.width, at.height].map(|length| length as i32)).collect()
                })
                .await;
                let titles =
                    |windows: &[Rc<Window>]| windows.iter().map(|one| one.title()).collect::<Vec<_>>();
                self.becomes("in the same order", titles(&all), async || {
                    titles(&system.stacked(self.app.windows()))
                })
                .await;
                self.picture("cleaned-up").await;
            }
        }
        for shown in [&third, &second] {
            self.front(shown).await;
            self.press(&["ctrl+w"]).await;
        }
        self.windows(1).await;
        let place = Place::of_size((SIZE.0, 9000), false, system.room());
        window.go(place);
        self.becomes("as high as there is room for", place.size, async || window.place().size).await;
        let (all, room) = (window.outline().height, f64::from(system.room().unwrap_or_default().1));
        self.expect(all <= room, &format!("with its title: {all} of {room}"));
        window.go(Place::of_size(SIZE, false, system.room()));
        self.front(window).await;
    }

    /// The window of a file opens where it was, and as large.
    pub async fn places(&self, window: &Rc<Window>) {
        let file = self.folder.join("copy.wn");
        let can = self.app.system.places_windows();
        let place = |x, y| Place { at: can.then_some((x, y)), size: (700, 600), maximized: false };
        let opened = async |what: &str| {
            self.expect(self.app.show_path(file.clone()).is_ok(), what);
            let second = self.newest(2).await;
            // One that is closed before has no place to keep.
            self.becomes("it has its file", true, async || second.file().is_some()).await;
            second
        };
        let reopened = async || {
            self.press(&["ctrl+w"]).await;
            self.windows(1).await;
            opened("opened again").await
        };
        let mut second = opened("a file from the desktop").await;
        let kept = async || self.app.place_of(&file) == Some(second.place());
        self.becomes("a place is kept as soon as there is a file", true, kept).await;
        second.go(place(90, 70));
        self.becomes("its window goes elsewhere", place(90, 70), async || second.place()).await;
        // Not a little further each time.
        for _ in 0..2 {
            second = reopened().await;
            self.becomes("the window is where it was", place(90, 70), async || second.place()).await;
        }
        second.go(place(130, 50));
        let kept = async || self.app.place_of(&file);
        self.becomes("its place is kept before it closes", Some(place(130, 50)), kept).await;
        second.go(Place { maximized: true, ..place(130, 50) });
        self.becomes("maximized", true, async || second.place().maximized).await;
        second = reopened().await;
        self.becomes("it is so again", true, async || second.place().maximized).await;
        second.restore().await;
        self.becomes("and knows where it was", place(130, 50), async || second.place()).await;
        self.press(&["ctrl+w"]).await;
        self.windows(1).await;
        // A window without a document takes the file, and goes there.
        self.front(window).await;
        self.press(&["ctrl+n"]).await;
        second = self.newest(2).await;
        self.press(&["ctrl+o"]).await;
        self.choose(&file).await;
        self.page(&second, "it has the file", "document.title", json!("copy.wn – WriteThen")).await;
        self.becomes("and its place", place(130, 50), async || second.place()).await;
        if can {
            // The screen it was on is not there any more.
            second.go(place(130, 50));
            self.press(&["ctrl+w"]).await;
            self.windows(1).await;
            let kept = self.app.kept.get(PLACES).unwrap_or_default().replace("[130,50]", "[9000,50]");
            self.app.kept.set(PLACES, Some(&kept)).unwrap();
            second = opened("opened on another screen").await;
            let room = self.app.system.screens()[0].room;
            self.becomes("it is on the screen", true, async || {
                let at = second.outline();
                at.x > room.x && at.x + at.width <= room.x + room.width + 20.
            })
            .await;
        }
        self.press(&["ctrl+w"]).await;
        self.windows(1).await;
        // The next new window is as large as the last one, for the steps after this as large as usual.
        self.app.keep_size(Place { at: None, size: SIZE, maximized: false });
        self.front(window).await;
    }

    /// Who has never chosen between Modern and Classic is asked once, in one window; the pop-up at the right of
    /// the menu bar goes from one to the other.
    pub async fn first_look(&self, window: &Window) {
        let dialog = "(() => { const box = document.getElementById('dialog'); return box.open ? box.ariaLabel : null; })()";
        let look = "document.documentElement.dataset.appearance ?? 'modern'";
        self.app.kept.set(LOOK, None).expect("it goes");
        self.press(&["ctrl+n"]).await;
        let second = self.newest(2).await;
        self.page(&second, "it asks for a look", dialog, json!("Look & Feel")).await;
        let pictures = "[...document.querySelectorAll('.looks img')].map((i) => [i.naturalWidth, i.width])";
        self.page(&second, "with its pictures", pictures, json!([[672, 336], [672, 336]])).await;
        self.picture("first-look").await;
        self.app.show(None);
        let third = self.newest(3).await;
        self.write("Not here.").await;
        self.page(&third, "another window does not ask", dialog, json!(null)).await;
        self.page(&third, "its text has the keyboard", TEXT, json!("Not here.")).await;
        self.press(&["ctrl+w"]).await;
        let question = "Do you want to save the changes to “Untitled 2”?";
        self.answer(&third, question, "Don’t Save").await;
        self.windows(2).await;
        self.front(&second).await;
        self.press(&["Right", "Return"]).await;
        self.page(&second, "Classic, by the keyboard", look, json!("classic")).await;
        self.page(window, "in the other window too", look, json!("classic")).await;
        self.becomes("that it was chosen is kept", true, async || self.app.kept.get(LOOK).is_some()).await;
        self.picture("first-look-classic").await;
        let pop_up = "document.querySelector('#pop-ups .menu:last-child > button')";
        self.click(&second, "Look & Feel", pop_up).await;
        self.picture("pop-up-classic").await;
        self.click(&second, "Modern", "document.querySelector('#pop-ups .open .items button')").await;
        self.page(&second, "Modern again", look, json!("modern")).await;
        self.page(
            &second,
            "the pop-up says so",
            &format!("{pop_up}.ariaLabel"),
            json!("Look & Feel: Modern"),
        )
        .await;
        self.click(&second, "Look & Feel", pop_up).await;
        self.picture("pop-up").await;
        self.press(&["Escape", "ctrl+w"]).await;
        self.windows(1).await;
        self.front(window).await;
    }

    pub async fn appearance(&self, window: &Window) {
        self.press(&["ctrl+n"]).await;
        let second = self.newest(2).await;
        self.menu(&second, "File", "WriteThen Preferences…").await;
        self.page(&second, "the preferences", ASKS, json!("WriteThen Preferences")).await;
        self.picture("preferences").await;
        self.button(&second, "Cancel").await;
        self.menu(&second, "File", "About WriteThen…").await;
        let fits = "document.querySelector('.about img').getBoundingClientRect().right
            < document.querySelector('.about h2').getBoundingClientRect().left";
        self.page(&second, "the icon is beside the text", fits, json!(true)).await;
        self.picture("about").await;
        self.button(&second, "OK").await;
        self.menu(&second, "File", "WriteThen Preferences…").await;
        self.page(&second, "the preferences again", ASKS, json!("WriteThen Preferences")).await;
        self.page(&second, "Classic", &chooses("Look & Feel", "1"), json!("1")).await;
        self.button(&second, "OK").await;
        for shown in [&second, window] {
            self.page(
                shown,
                "both windows are Classic",
                "document.documentElement.dataset.appearance",
                json!("classic"),
            )
            .await;
        }
        self.becomes("it is kept", true, async || {
            self.app.kept.get("writethen.preferences").is_some_and(|text| text.contains("\"classic\":true"))
        })
        .await;
        self.press(&["ctrl+w"]).await;
        self.windows(1).await;
        self.front(window).await;
        self.picture("classic").await;
        self.classic_window(window).await;
        self.zoom(window).await;
        self.menu(window, "File", "About WriteThen…").await;
        self.picture("classic-about").await;
        self.click(window, "Source code", "document.querySelector('.about a')").await;
        self.becomes(
            "a link goes to the browser",
            Some("https://github.com/Oele/writethen".to_owned()),
            async || self.app.visited.borrow().clone(),
        )
        .await;
        self.button(window, "OK").await;
        self.page(window, "OK closes it", "document.getElementById('dialog').open", json!(false)).await;
        self.resize(window, 560, 420).await;
        self.open_menu(window, "Style").await;
        self.picture("classic-small").await;
        self.press(&["Escape"]).await;
        // A window that opens now is Classic from the start.
        self.press(&["ctrl+n"]).await;
        let third = self.newest(2).await;
        self.page(
            &third,
            "a new window too",
            "document.documentElement.dataset.appearance",
            json!("classic"),
        )
        .await;
        self.press(&["ctrl+w"]).await;
        self.windows(1).await;
        let modern = "writethenHost.kept['writethen.preferences'] = '{}'";
        self.page(window, "back to Modern", modern, json!("{}")).await;
        let _ = self.app.kept.set("writethen.preferences", None);
        self.page(window, "at once", "(writethenHost.onkept('writethen.preferences', '{\"classic\":false}'), document.documentElement.dataset.appearance ?? null)", json!(null)).await;
        self.front(window).await;
        self.picture("small").await;
    }

    /// In Modern the text stands still until a line is typed that is not whole in the window, and then goes up by as
    /// little as shows it.
    pub async fn typing_down(&self, window: &Window) {
        self.press(&["ctrl+n"]).await;
        let next = self.newest(2).await;
        self.resize(&next, 760, 480).await;
        let desk = "const desk = document.getElementById('desk'); const { view, pages } = writethen;
            const [top, bottom] = [view.caret.y, view.caret.y + view.caret.height].map((y) => (y - pages.start) * pages.zoom - desk.scrollTop);";
        let run = |script: &str| format!("(() => {{ {desk} {script} }})()");
        self.page(&next, "from the top of its page", &run("return desk.scrollTop"), json!(0)).await;
        let fits = run("return Math.floor((desk.clientHeight - top) / (bottom - top))");
        let fits = next.run(&fits).await.ok().and_then(|n| n.as_u64()).unwrap_or_default();
        self.expect(fits > 5, &format!("{fits} lines fit in the window"));
        for line in 1..=fits {
            self.write(&format!("Line {line} of {fits}")).await;
            if line < fits {
                self.press(&["Return"]).await;
            }
        }
        let text = |last: &str| format!("writethen.session.text('export', 0).endsWith({})", json!(last));
        self.page(&next, "typed to the bottom", &text(&format!("of {fits}")), json!(true)).await;
        self.page(&next, "the text stands still", &run("return desk.scrollTop"), json!(0)).await;
        self.picture("typed-to-the-bottom").await;
        // The grey above goes at once, and may leave as much more below.
        let rises = run("const line = bottom - top, rest = desk.clientHeight - bottom;
            return [desk.scrollTop > 0, desk.scrollTop <= 28 + 2 * line, rest >= 0 && rest < 20 + line]");
        for line in ["one further", "and another"] {
            self.press(&["Return"]).await;
            self.write(line).await;
            self.page(&next, line, &text(line), json!(true)).await;
            self.page(&next, "it goes up by no more than shows the line", &rises, json!([true, true, true]))
                .await;
            if line == "one further" {
                self.picture("typed-one-further").await;
            }
        }
        self.press(&["ctrl+w"]).await;
        self.answer(&next, "Do you want to save the changes to “Untitled”?", "Don’t Save").await;
        self.windows(1).await;
        // The windows after this are as large as usual again.
        self.app.keep_size(Place { at: None, size: SIZE, maximized: false });
        self.front(window).await;
    }

    /// Dutch, chosen in the preferences: in the windows there are and in new ones, and in the dialogs that are not the
    /// page's; and the computer's language again. The page's own tests look at all its texts.
    pub async fn in_dutch(&self, window: &Window) {
        let menus =
            "[...document.querySelectorAll('#menus > .menu > button')].slice(0, 2).map((b) => b.textContent)";
        let says = async |window: &Window, words: [&str; 2]| {
            self.page(window, &format!("the menus are {words:?}"), menus, json!(words)).await;
        };
        self.press(&["ctrl+n"]).await;
        let second = self.newest(2).await;
        says(&second, ["File", "Edit"]).await;
        self.menu(&second, "File", "WriteThen Preferences…").await;
        self.page(&second, "Dutch", &chooses("Language", "nl"), json!("nl")).await;
        self.button(&second, "OK").await;
        for shown in [&second, window] {
            says(shown, ["Bestand", "Bewerken"]).await;
        }
        self.becomes("it is kept", Some("nl".to_owned()), async || self.app.kept.get(CHOSEN)).await;
        let title = async |window: &Window, title: &str| {
            let wanted = format!("{title} – WriteThen");
            self.becomes(&format!("the window is called {title}"), wanted, async || window.title()).await;
        };
        title(&second, "Naamloos").await;
        self.press(&["ctrl+n"]).await;
        let third = self.newest(3).await;
        says(&third, ["Bestand", "Bewerken"]).await;
        title(&third, "Naamloos 2").await;
        self.open_menu(&third, "Bestand").await;
        self.picture("dutch").await;
        self.press(&["Escape"]).await;
        self.press(&["ctrl+o"]).await;
        self.file_dialog(Some("Openen")).await;
        self.picture("dutch-open").await;
        self.press(&["Escape"]).await;
        self.file_dialog(None).await;
        // The window that asks for a look has Dutch pictures.
        let pictures = "(window.looks ??= ['look-modern-nl.png', 'look-classic-nl.png'].map((src) => Object.assign(new Image(), { src })))
            .map((image) => image.naturalWidth)";
        self.page(&third, "its pictures", pictures, json!([672, 672])).await;
        // A comma is the decimal sign whatever the computer's language is.
        self.menu(&third, "Bestand", "Pagina-instelling…").await;
        let left = "[...document.querySelectorAll('#dialog label')].find((l) => l.textContent.startsWith('Inbindmarge')).querySelector('input')";
        self.click(&third, "the binding margin", left).await;
        self.press(&["ctrl+a"]).await;
        self.write("2,5").await;
        self.picture("dutch-page-setup").await;
        self.press(&["Return"]).await;
        let margin = "(({ session }) => (session.pageSetup().bindingLeft / session.json('format_json').ruler.number).toFixed(1))(writethen)";
        self.page(&third, "2,5 is two and a half", margin, json!("2.5")).await;
        // What the program asks itself when a page is gone.
        self.end_page(&third);
        self.decide(true, "Wat er is veranderd sinds het document is opgeslagen, gaat dan verloren.").await;
        self.windows(2).await;
        // The guide is in the language that is spoken by then, also if it is open.
        self.front(&second).await;
        self.press(&["F1"]).await;
        let guide = self.windows(3).await.pop().expect("a window");
        self.page(&guide, "the guide in Dutch", HEADING, json!("Handleiding bij WriteThen")).await;
        let commands = "[...document.querySelectorAll('main td b')].slice(0, 2).map((b) => b.textContent)";
        let known = json!(["Bewerken ▸ Ongedaan maken", "Beeld ▸ Inzoomen"]);
        self.page(&guide, "its commands", commands, known).await;
        self.becomes("its title", "Handleiding bij WriteThen".into(), async || guide.title()).await;
        self.picture("dutch-guide").await;
        self.front(&second).await;
        self.write("Dag").await;
        self.press(&["ctrl+w"]).await;
        let question = "Wil je de wijzigingen in “Naamloos” opslaan?";
        self.answer(&second, question, "Annuleren").await;
        self.expect(self.app.show_path(self.folder.join("edited.docx")).is_ok(), "a document of Word");
        let word = self.newest(4).await;
        let left_out = "Weggelaten: 2 opmerkingen, de tekst die als verwijderd was gemarkeerd en 1 afbeelding die \
            WriteThen niet kan tonen.";
        self.answer(&word, left_out, "OK").await;
        self.press(&["ctrl+s"]).await;
        let question = "WriteThen kan niet alles opslaan wat in “edited.docx” staat.";
        self.page(&word, "before something is lost", ASKS, json!(question)).await;
        self.picture("dutch-word-lost").await;
        self.answer(&word, question, "Annuleren").await;
        self.press(&["ctrl+w"]).await;
        self.windows(3).await;
        self.front(&second).await;
        self.menu(&second, "Bestand", "Voorkeuren voor WriteThen…").await;
        self.page(&second, "the computer's language", &chooses("Taal", ""), json!("")).await;
        self.picture("dutch-preferences").await;
        self.button(&second, "OK").await;
        for shown in [&second, window] {
            says(shown, ["File", "Edit"]).await;
        }
        title(&second, "• Untitled").await;
        self.becomes("nothing is kept", None, async || self.app.kept.get(CHOSEN)).await;
        self.press(&["F1"]).await;
        self.page(&guide, "the guide in English again", HEADING, json!("WriteThen Guide")).await;
        // Its keys come with the last of it.
        self.page(&guide, "all of it", "document.readyState", json!("complete")).await;
        self.front(&guide).await;
        self.press(&["ctrl+w"]).await;
        self.windows(2).await;
        self.front(&second).await;
        self.press(&["ctrl+w"]).await;
        self.answer(&second, UNTITLED, "Don’t Save").await;
        self.windows(1).await;
        self.front(window).await;
    }

    /// The window that Classic draws is dragged by its title and sized at its corner, its panels are dragged too,
    /// and the next window has them where they were then.
    async fn classic_window(&self, window: &Window) {
        let place_of = |id: &str| {
            format!(
                "(({{ left, top, right, bottom }}) => [left, top, right, bottom].map(Math.round))
                (document.getElementById('{id}').getBoundingClientRect())"
            )
        };
        let place_now = async |id: &str| {
            let place = window.run(&place_of(id)).await.unwrap_or_default();
            [0, 1, 2, 3].map(|n| place[n].as_f64().unwrap_or_default())
        };
        let place = async || place_now("window").await;
        let [left, top, right, bottom] = place().await;
        self.pull(window, [left + 60., top + 10.], [left + 40., top + 60.]).await;
        let moved = [left - 20., top + 50., right - 20., bottom];
        self.becomes("dragged by its title", moved, place).await;
        let [left, top, right, bottom] = moved;
        self.pull(window, [right - 8., bottom - 8.], [right - 48., bottom - 68.]).await;
        let sized = [left, top, right - 40., bottom - 60.];
        self.becomes("sized at its corner", sized, place).await;
        self.picture("classic-window").await;
        self.click(window, "the zoom box", "document.getElementById('zoom-box')").await;
        let largest = "document.getElementById('window').getBoundingClientRect().left";
        self.page(window, "as large as it can be", largest, json!(12)).await;
        self.click(window, "the zoom box", "document.getElementById('zoom-box')").await;
        self.becomes("and back", sized, place).await;
        self.becomes("it is kept", true, async || self.app.kept.get("writethen.window").is_some()).await;
        self.menu(window, "Edit", "Show Clipboard").await;
        self.page(
            window,
            "the panel is there",
            "document.getElementById('clipboard').offsetWidth > 0",
            json!(true),
        )
        .await;
        let [left, top, right, bottom] = place_now("clipboard").await;
        self.pull(window, [left + 60., top + 10.], [left + 90., top - 50.]).await;
        let dragged = [left + 30., top - 60., right + 30., bottom - 60.];
        self.becomes("a panel is dragged by its title", dragged, async || place_now("clipboard").await).await;
        self.becomes("that is kept", true, async || self.app.kept.get("writethen.panels").is_some()).await;
        self.picture("classic-panel").await;
        self.menu(window, "Edit", "Hide Clipboard").await;
        self.press(&["ctrl+n"]).await;
        let next = self.newest(2).await;
        self.page(&next, "the next one is there too", &place_of("window"), json!(sized.map(|n| n as i64)))
            .await;
        self.menu(&next, "Edit", "Show Clipboard").await;
        self.page(&next, "and its panel", &place_of("clipboard"), json!(dragged.map(|n| n as i64))).await;
        self.press(&["ctrl+w"]).await;
        self.windows(1).await;
        self.front(window).await;
    }

    /// The zoom by the pop-up and the keys, with the page drawn as sharp as the screen is. The next window
    /// shows as large.
    async fn zoom(&self, window: &Window) {
        const ZOOM: &str = "Math.round(writethen.pages.zoom * 100)";
        self.sizes(window, "125%").await;
        self.page(window, "125 %", ZOOM, json!(125)).await;
        self.press(&["ctrl+shift+period"]).await;
        self.page(window, "the next larger one", ZOOM, json!(150)).await;
        let sharp = "((canvas) => Math.abs(canvas.width - canvas.getBoundingClientRect().width * devicePixelRatio) < 0.01)
            (document.getElementById('view'))";
        self.page(window, "a dot for each of the screen's", sharp, json!(true)).await;
        self.picture("zoom").await;
        self.becomes("it is kept", true, async || {
            self.app.kept.get("writethen.zoom").as_deref() == Some("150")
        })
        .await;
        self.press(&["ctrl+n"]).await;
        let next = self.newest(2).await;
        self.page(&next, "the next one is as large", ZOOM, json!(150)).await;
        self.press(&["ctrl+w"]).await;
        self.windows(1).await;
        self.front(window).await;
        self.press(&["ctrl+shift+comma", "ctrl+shift+comma"]).await;
        self.page(window, "and smaller again", ZOOM, json!(100)).await;
        // The wheel with Control is the page's own over the text, and does not zoom all of the page.
        let middle = "(({ left, top, width, height }) => [left + width / 2, top + height / 2])
            (document.getElementById('desk').getBoundingClientRect())";
        let middle = window.run(middle).await.unwrap_or_default();
        let screen = window.run("devicePixelRatio").await.unwrap_or_default();
        self.wheel_with_control(window, [0, 1].map(|n| middle[n].as_f64().unwrap_or_default())).await;
        self.page(window, "larger by the wheel", &format!("{ZOOM} > 105 && {ZOOM} < 125"), json!(true)).await;
        self.page(window, "and nothing but the pages", "devicePixelRatio", screen).await;
        self.sizes(window, "100%").await;
        self.becomes("that is kept too", true, async || {
            self.app.kept.get("writethen.zoom").as_deref() == Some("100")
        })
        .await;
    }

    /// The pop-up in Check Spelling: the words of another language, in every window and the next time.
    async fn spelling_in_dutch(&self, window: &Window) {
        let language = "document.querySelector('#spelling select').value";
        let chooses = |code: &str| {
            format!(
                "(() => {{ const select = document.querySelector('#spelling select'); select.value = '{code}';
                   select.dispatchEvent(new Event('change')); return select.value; }})()"
            )
        };
        let knows = "(writethen.act((s) => { s.say('key', 'alt+a'); s.say('type', 'verkeersveilgheid'); }),
            writethen.session.json('guesses_json')[0] ?? null)";
        self.press(&["ctrl+n"]).await;
        let second = self.newest(2).await;
        self.press(&["ctrl+e"]).await;
        self.page(&second, "the panel is open", "document.getElementById('spelling').hidden", json!(false))
            .await;
        self.page(&second, "in whatever a paragraph is in", language, json!("")).await;
        // The first word calls for the Dutch words, which are read then; and Check goes on to the wrong one.
        let writes = "writethen.act((s) => { s.say('type', 'De kinderen zitten in de treinn naar huis.');
            s.say('key', 'alt+Up'); }), 1";
        let guesses = "writethen.session.json('spelling_json').guesses.includes('trein')";
        self.page(&second, "a Dutch paragraph", writes, json!(1)).await;
        // It is dimmed until the panel has its first words.
        let checks = "(() => { const check = [...document.querySelectorAll('#spelling button')].find((b) => b.textContent === 'Check');
            if (check.disabled) return 0; check.click(); return 1; })()";
        self.page(&second, "Check", checks, json!(1)).await;
        self.page(&second, "guesses in Dutch by themselves", guesses, json!(true)).await;
        self.page(&second, "Dutch", &chooses("nl"), json!("nl")).await;
        self.becomes("it is kept", Some("nl".to_owned()), async || {
            self.app.kept.get("writethen.spelling-language")
        })
        .await;
        self.page(window, "the other window has it too", language, json!("nl")).await;
        self.page(&second, "guesses in Dutch", knows, json!("verkeersveiligheid")).await;
        self.picture("spelling-in-dutch").await;
        self.page(&second, "as it was", &chooses(""), json!("")).await;
        self.page(window, "there too", language, json!("")).await;
        self.press(&["ctrl+w"]).await;
        self.answer(&second, UNTITLED, "Don’t Save").await;
        self.windows(1).await;
        self.front(window).await;
    }

    pub async fn merging(&self, window: &Window) {
        fs::write(self.folder.join("Clients.txt"), "name\tcity\nAnn\tParis\nBob\tRome\n").unwrap();
        fs::write(self.folder.join("words.txt"), "Fiets\nhuis\n").unwrap();
        self.menu(window, "File", "Insert Document/Graphic…").await;
        let picture = self.picture("before-the-picture").await;
        self.choose(&picture).await;
        self.page(
            window,
            "a picture is in the letter",
            "writethen.view.lines.some((l) => l.pieces.some((p) => p.graphic))",
            json!(true),
        )
        .await;
        self.menu(window, "Edit", "Check Spelling…").await;
        self.page(
            window,
            "the word list is there",
            "document.getElementById('spelling').hidden",
            json!(false),
        )
        .await;
        self.click(
            window,
            "Load…",
            "[...document.querySelectorAll('#spelling button')].find((b) => b.textContent === 'Load…')",
        )
        .await;
        self.choose(&self.folder.join("words.txt")).await;
        self.becomes("a list of the user's own is kept", true, async || {
            self.app.kept.get("writethen.own-words").is_some_and(|text| text.contains("Fiets"))
        })
        .await;
        self.spelling_in_dutch(window).await;
        self.press(&["ctrl+s"]).await;
        self.page(window, "saved", "writethen.session.call('changed')", json!(0)).await;
        // The letter names its data document, which is beside it.
        let letter = "writethen.act((s) => { s.say('key', 'alt+a'); s.say('type', 'Dear «name»,'); s.say('key', 'alt+Up');
            s.say('insert_data_command', 'Clients'); }), 1";
        self.page(window, "a letter to merge", letter, json!(1)).await;
        self.menu(window, "File", "Merge…").await;
        self.button(window, "New Document").await;
        let letters = self.newest(2).await;
        self.page(
            &letters,
            "the letters have a window",
            "writethen.session.text('export', 0).includes('Dear Bob,')",
            json!(true),
        )
        .await;
        self.becomes("and a copy, as nobody has saved them", true, async || {
            !copies(&self.folder.join("kept")).is_empty()
        })
        .await;
        self.picture("letters").await;
        self.press(&["ctrl+w"]).await;
        self.answer(&letters, UNTITLED, "Don’t Save").await;
        self.windows(1).await;
    }

    /// The guide has one window of its own, which is no document's.
    pub async fn guide(&self, window: &Window) {
        self.front(window).await;
        self.press(&["F1"]).await;
        let guide = self.windows(2).await.pop().expect("a window");
        self.page(&guide, "F1 opens the guide", HEADING, json!("WriteThen Guide")).await;
        // Or the program asks after a while whether to close a window that stays empty.
        self.becomes("the program knows that it has come up", true, async || guide.has_come()).await;
        self.front(&guide).await;
        self.click(&guide, "Tables", "document.querySelector('nav a[href=\"tables.html\"]')").await;
        self.page(&guide, "its pages", HEADING, json!("Tables")).await;
        self.page(&guide, "its pictures", "document.images[0]?.naturalWidth > 0", json!(true)).await;
        let keys =
            "[...document.querySelectorAll('kbd')].map((k) => k.textContent).filter((k) => /[⌘⌥⇧]/.test(k))";
        self.page(&guide, "this computer's keys", keys, json!([])).await;
        self.becomes("its title", "Tables – WriteThen Guide".into(), async || guide.title()).await;
        self.picture("guide").await;
        // From the menu it is the same window, as it was left.
        self.front(window).await;
        self.menu(window, "Help", "WriteThen Guide").await;
        self.becomes("the menu puts it in front", true, async || guide.is_active()).await;
        self.windows(2).await;
        self.page(&guide, "at the same page", HEADING, json!("Tables")).await;
        self.press(&["alt+Left"]).await;
        self.page(&guide, "and back", HEADING, json!("WriteThen Guide")).await;
        self.click(&guide, "What differs", "document.querySelector('nav a[href=\"writenow.html\"]')").await;
        self.click(&guide, "a link to elsewhere", "document.querySelector('a[href^=\"https:\"]')").await;
        self.becomes("which the browser gets", true, async || {
            self.app
                .visited
                .borrow()
                .as_ref()
                .is_some_and(|address| address.starts_with("https://github.com/"))
        })
        .await;
        let _ = guide.run("location.href = '../index.html'").await;
        pause(300).await;
        let stays = "[location.pathname, globalThis.faults]";
        self.page(&guide, "and it stays the guide", stays, json!(["/guide/writenow.html", []])).await;
        let size = self.app.kept.get("window");
        self.press(&["ctrl+w"]).await;
        self.windows(1).await;
        self.expect(self.app.kept.get("window") == size, "its size is not that of a document's window");
        self.front(window).await;
    }

    /// Nothing comes from outside the program, and nothing goes there.
    pub async fn outside(&self, window: &Window, not_there: &str) {
        self.front(window).await;
        let fetching = "(globalThis.tried = 'waiting', fetch('https://example.org/').then(() => 'reached', () => 'refused')
            .then((r) => globalThis.tried = r), 1)";
        self.page(window, "asking for a page of the network", fetching, json!(1)).await;
        self.page(window, "is refused", "globalThis.tried", json!("refused")).await;
        let _ = window.run("location.href = 'https://example.org/'").await;
        pause(300).await;
        let _ = window.run("location.reload()").await;
        pause(300).await;
        self.page(window, "and the page stays", "globalThis.tried", json!("refused")).await;
        let written = self.app.show_path(self.folder.join("nothing.wn"));
        self.expect(
            written == Err(format!("“nothing.wn” cannot be opened: {not_there}.")),
            "a file that is not there",
        );
        fs::write(
            self.folder.join("notes.txt"),
            "This is the first line of a note, which goes on in\nthe second.\n\nThree",
        )
        .unwrap();
        self.expect(
            self.app.show_path(self.folder.join("notes.txt")).is_ok(),
            "a text file from the desktop",
        );
        let notes = self.newest(2).await;
        self.answer(&notes, "Where does a paragraph of “notes.txt” end?", "OK").await;
        let joined = json!("This is the first line of a note, which goes on in the second.\n\nThree");
        self.page(&notes, "its lines are joined", TEXT, joined.clone()).await;
        self.paper_of_the_region(&notes).await;
        self.menu(&notes, "Format", "Insert Date/Time…").await;
        self.button(&notes, "OK").await;
        let dated = format!("/\\d{{4}}/.test({TEXT})");
        self.page(&notes, "a date is in the text", &dated, json!(true)).await;
        self.press(&["ctrl+z"]).await;
        self.page(&notes, "and it is gone", TEXT, joined).await;
        self.press(&["ctrl+w"]).await;
        self.windows(1).await;
        fs::write(self.folder.join("noise"), [0, 1, 2, 3]).unwrap();
        self.expect(self.app.show_path(self.folder.join("noise")).is_ok(), "a file that is something else");
        let noise = self.newest(2).await;
        self.answer(&noise, "WriteThen does not know what kind of file “noise” is.", "OK").await;
        self.windows(1).await;
    }

    /// A new document is on the paper that people have where the system says the computer is.
    async fn paper_of_the_region(&self, window: &Window) {
        let region = system::region();
        self.expect(
            region.len() == 2 || region.is_empty() || region.len() == 3,
            &format!("region: “{region}”"),
        );
        for (region, paper) in [("NL", [595, 842]), ("US", [612, 792])] {
            let made = format!(
                "writethenHost.region = '{region}', ((s) => {{
                    const {{ paperWidth, paperHeight }} = s.pageSetup();
                    s.close();
                    return [paperWidth, paperHeight];
                }})(writethen.session.constructor.create())"
            );
            self.page(window, &format!("a new document in {region}"), &made, json!(paper)).await;
        }
    }

    /// With several windows Quit asks one after the other, and Cancel leaves all as they are, also those with nothing
    /// to save.
    async fn quitting(&self, window: &Window) {
        self.press(&["ctrl+n"]).await;
        let second = self.newest(2).await;
        self.write("Not saved.").await;
        self.press(&["ctrl+n"]).await;
        self.newest(3).await;
        self.press(&["ctrl+q"]).await;
        self.page(window, "Quit asks in one window", ASKS, json!(SAVE)).await;
        self.page(&second, "and not in the next at once", ASKS, Value::Null).await;
        self.answer(window, SAVE, "Don’t Save").await;
        self.page(&second, "then in the next", ASKS, json!(UNTITLED)).await;
        self.windows(3).await;
        self.picture("quitting").await;
        self.answer(&second, UNTITLED, "Cancel").await;
        pause(500).await;
        self.windows(3).await;
        self.page(
            window,
            "Cancel leaves all as they are",
            "[writethen.session.call('changed'), document.querySelector('#dialog').open]",
            json!([1, false]),
        )
        .await;
        self.expect(!copies(&self.folder.join("kept")).is_empty(), "and what was not saved is still kept");
    }

    pub async fn closing(&self, window: Rc<Window>) {
        self.front(&window).await;
        self.write("Changed.").await;
        self.close(&window);
        self.page(&window, "closing asks", ASKS, json!(SAVE)).await;
        self.picture("closing").await;
        // Asked once more it asks once more, and Cancel keeps the window.
        self.close(&window);
        self.answer(&window, SAVE, "Cancel").await;
        self.windows(1).await;
        self.page(&window, "faults in the page", "globalThis.faults", json!([])).await;
        self.quitting(&window).await;
        // The window in front asks first.
        self.front(&window).await;
        self.press(&["ctrl+q"]).await;
        self.answer(&window, SAVE, "Don’t Save").await;
        // What is done after the answer is asked about again.
        let done = window.run("writethen.act((s) => s.say('type', '!'))").await;
        self.expect(done.is_ok(), "the first window goes on while the second asks");
        let second = &self.windows(3).await[1];
        self.answer(second, UNTITLED, "Don’t Save").await;
        self.windows(1).await;
        self.page(&window, "Quit asks again", ASKS, json!(SAVE)).await;
        let before = fs::read(self.folder.join("letter.wn")).unwrap();
        self.button(&window, "Save").await;
        self.windows(0).await;
        let after = fs::read(self.folder.join("letter.wn")).unwrap();
        self.expect(after != before && after.starts_with(b"WriteNow"), "saved before it closed");
        self.expect(self.app.kept.get("window").is_some(), "the window's size is kept");
    }

    /// The program after one that was killed, with what that one left behind.
    pub async fn after(&self, killed: &Path) -> Test {
        let test = Test {
            app: App::new(self.app.system.again(), Kept::within(killed), true),
            folder: self.folder.clone(),
            wrong: Cell::default(),
            pictures: self.pictures.clone(),
        };
        self.expect(test.app.bring_back(), "it finds what the one before it left");
        test
    }

    pub async fn recovering(&self) {
        self.expect(copies(&self.folder.join("kept")).is_empty(), "no copies of what was saved or given up");
        let (home, file) = (self.folder.join("killed"), self.folder.join("crash.wn"));
        fs::copy(self.folder.join("letter.wn"), &file).unwrap();
        let saved = fs::read(&file).unwrap();
        self.kill(&home, &file).await;
        self.expect(fs::read(&file).unwrap() == saved, "the file is as it was");

        let said = "document.querySelector('#dialog[open] p')?.textContent.replace(/ at \\d.*?,/, ' at TIME,') ?? null";
        let back = "“crash.wn” was brought back as it was at TIME, before it could be saved.";
        let test = self.after(&home).await;
        let window = test.newest(1).await;
        test.page(&window, "it says that it was brought back", said, json!(back)).await;
        test.picture("brought-back").await;
        test.button(&window, "OK").await;
        test.page(&window, "the title", "document.title", json!("• crash.wn – WriteThen")).await;
        let state = "['changed', 'revert_item'].map((n) => writethen.session.call(n))";
        test.page(&window, "changed, with Revert to Saved", state, json!([1, 1])).await;
        test.holds("a logout waits for it", true).await;
        test.page(
            &window,
            "what was typed",
            "writethen.session.text('export', 0).includes('x')",
            json!(true),
        )
        .await;
        // A file from the desktop finds this window.
        test.expect(test.app.show_path(file.clone()).is_ok(), "its file");
        test.windows(1).await;
        test.press(&["ctrl+s"]).await;
        test.page(&window, "saved in its file", state, json!([0, 2])).await;
        test.expect(fs::read(&file).unwrap() != saved, "which has changed");
        test.becomes("the copy is gone", 0, async || copies(&home).len()).await;

        // Only the page dies.
        test.write("More. ").await;
        test.becomes("a new copy", 1, async || copies(&home).len()).await;
        test.end_page(&window);
        test.decide(true, "The document then opens again as it was at ").await;
        test.becomes("another window", true, async || {
            test.app.windows().first().is_some_and(|now| !Rc::ptr_eq(now, &window))
        })
        .await;
        let window = test.newest(1).await;
        test.page(&window, "it was brought back too", said, json!(back)).await;
        test.button(&window, "OK").await;

        // Only the core stops: it is asked for more room than there can be, and panics.
        let before = copies(&home).first().and_then(|copy| fs::read(copy).ok());
        test.write("Still more. ").await;
        test.becomes("a newer copy", true, async || {
            copies(&home).first().and_then(|copy| fs::read(copy).ok()) != before
        })
        .await;
        let fault = "(() => { try { writethen.session.insertPict({ length: -1 }); } catch { return 1; } })()";
        test.page(&window, "the core stops", fault, json!(1)).await;
        test.decide(false, "The document then opens again as it was at ").await;
        test.page(&window, "and nothing more is wrong", "globalThis.faults", json!([])).await;
        test.press(&["ctrl+w"]).await;
        test.decide(true, "The document then opens again as it was at ").await;
        test.becomes("another window", true, async || {
            test.app.windows().first().is_some_and(|now| !Rc::ptr_eq(now, &window))
        })
        .await;
        let window = test.newest(1).await;
        test.page(&window, "it was brought back again", said, json!(back)).await;
        test.button(&window, "OK").await;
        // Who does not want it closes it.
        test.press(&["ctrl+w"]).await;
        test.answer(&window, "Do you want to save the changes to “crash.wn”?", "Don’t Save").await;
        test.windows(0).await;
        test.becomes("the copy is gone", 0, async || copies(&home).len()).await;
        self.wrong.set(self.wrong.get() + test.wrong.get());

        // A document of Word goes on in its file, and what is lost in it is asked about.
        let docx = include_bytes!("../../core/tests/files/edited.docx");
        let of_word = self.folder.join("crash.docx");
        fs::write(&of_word, docx).unwrap();
        self.kill(&home, &of_word).await;
        let test = self.after(&home).await;
        let window = test.newest(1).await;
        let word = "“crash.docx” was brought back as it was at TIME, before it could be saved.";
        test.page(&window, "a document of Word was brought back", said, json!(word)).await;
        test.button(&window, "OK").await;
        test.page(&window, "its title", "document.title", json!("• crash.docx – WriteThen")).await;
        let saved = "writethen.session.call('revert_item')";
        test.page(&window, "it knows the file as it was", saved, json!(1)).await;
        test.press(&["ctrl+s"]).await;
        test.answer(&window, "WriteThen cannot save everything that is in “crash.docx”.", "Replace").await;
        test.page(&window, "saved in its file", state, json!([0, 2])).await;
        let now = fs::read(&of_word).unwrap();
        test.expect(now.starts_with(b"PK") && now != docx, "as a document of Word");
        test.becomes("the copy is gone", 0, async || copies(&home).len()).await;
        test.press(&["ctrl+w"]).await;
        test.windows(0).await;
        self.wrong.set(self.wrong.get() + test.wrong.get());

        // Another program has changed the file meanwhile.
        self.kill(&home, &file).await;
        fs::copy(self.folder.join("letter.wn"), &file).unwrap();
        let test = self.after(&home).await;
        let window = test.newest(1).await;
        let moved = format!("{back} Its file is not what it was: Save asks for a name.");
        test.page(&window, "its file is not what it was", said, json!(moved)).await;
        test.button(&window, "OK").await;
        test.page(&window, "changed, and never saved", state, json!([1, 0])).await;
        test.press(&["ctrl+s"]).await;
        test.save_as(Some("rescued"), 0, None).await;
        test.page(&window, "saved in another file", "document.title", json!("rescued.wn – WriteThen")).await;
        test.expect(fs::read(&file).ok() == fs::read(self.folder.join("letter.wn")).ok(), "not in that one");
        test.becomes("the copy is gone", 0, async || copies(&home).len()).await;
        test.page(&window, "faults in the page", "globalThis.faults", json!([])).await;
        test.press(&["ctrl+w"]).await;
        test.windows(0).await;
        let runs = fs::read_dir(unsaved(&home)).into_iter().flatten().flatten();
        test.expect(!runs.into_iter().any(|entry| entry.path().is_dir()), "nothing is left behind");
        self.wrong.set(self.wrong.get() + test.wrong.get());
    }
}

/// Where a program has the copies of what is not saved, if this is all that its user has.
fn unsaved(home: &Path) -> PathBuf {
    let [.., unsaved] = system::folders_of(home);
    unsaved
}

/// The copies of documents that a program has kept.
pub fn copies(home: &Path) -> Vec<PathBuf> {
    let within =
        |folder: PathBuf| fs::read_dir(folder).into_iter().flatten().flatten().map(|entry| entry.path());
    let runs = within(unsaved(home));
    runs.flat_map(within).filter(|path| path.extension().is_some_and(|end| end == "wn")).collect()
}

/// A file's bytes, as `BYTES` gives those of a document.
pub fn encoded(file: &Path) -> String {
    base64(&fs::read(file).unwrap_or_default())
}

/// A MacWrite document with these paragraphs in Geneva 12, and an empty header and footer (spec/macwrite.md).
fn macwrite(paragraphs: &[&str]) -> Vec<u8> {
    let words = |numbers: &[i16]| numbers.iter().flat_map(|n| n.to_be_bytes()).collect::<Vec<u8>>();
    let text = |s: &str| {
        let mut body = words(&[s.len() as i16 + 1]);
        body.extend([s.as_bytes(), b"\r", if s.len().is_multiple_of(2) { b"\0" } else { b"" }].concat());
        body.extend(words(&[6, 0, 12 << 8, 3]));
        (16, body)
    };
    let ruler = (0, [words(&[10, 480, 0, 0, 10]), vec![0; 24]].concat());
    let empty = vec![ruler.clone(), text("")];
    let main: Vec<_> = [ruler].into_iter().chain(paragraphs.iter().map(|s| text(s))).collect();
    let mut file = words(&[6, main.len() as i16, 2, 2, 0, 255, -256, 0, 1]);
    file.resize(40, 0);
    file.extend(words(&[3, 0, 72, 80, 0, 0, 752, 640, -36, -20, 756, 660]));
    file.resize(40 + 120 + 3 * 46, 0);
    for (window, paragraphs) in [(160, &empty), (206, &empty), (252, &main)] {
        let mut entries = Vec::new();
        for (height, body) in paragraphs {
            entries.extend(words(&[*height, 0, 0, 0, 0, file.len() as i16, body.len() as i16, 0]));
            file.extend(body);
        }
        let at = (file.len() as i16).to_be_bytes();
        file[window + 14..window + 16].copy_from_slice(&at);
        file[window + 24..window + 36].copy_from_slice(&words(&[-14, 0, -14, 0, -14, 0]));
        file.extend(entries);
    }
    file
}
