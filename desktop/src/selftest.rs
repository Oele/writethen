//! `writethen --selftest FOLDER`: the program tries itself out on a screen nobody sits at. xdotool
//! types and clicks as a user would, the files are real ones, and the folder gets a picture after
//! the main steps. Prints `ok` or `WRONG` for everything it looks at; desktop/test.sh starts it.

use std::cell::{Cell, RefCell};
use std::ffi::OsStr;
use std::fs;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};

use gtk::prelude::*;
use gtk::{ResponseType, gdk, gdk_pixbuf, gio, glib};
use serde_json::{Value, json};
use webkit2gtk::WebViewExt;

use crate::clipboard;
use crate::kept::Kept;
use crate::window::{App, Window};

/// How long something may take to come about: the computer may be busy.
const PATIENCE: Duration = Duration::from_secs(20);
const FILES: &str = "GtkFileChooserDialog";
const SAVE: &str = "Save changes to the WriteNow document “letter.wn” before closing?";

pub fn run(folder: PathBuf) -> glib::ExitCode {
    let gtk = gtk::Application::new(None, gio::ApplicationFlags::NON_UNIQUE);
    let wrong = Rc::new(Cell::new(true));
    let result = wrong.clone();
    gtk.connect_activate(move |gtk| {
        // No printer is to be found, so that nothing is ever printed on paper.
        gtk::Settings::default().expect("a screen").set_property("gtk-print-backends", "file");
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("a folder for the self-test");
        let folder = folder.canonicalize().expect("that folder");
        let test = Test {
            gtk: gtk.clone(),
            app: App::new(gtk, Kept::within(folder.join("kept")), true),
            folder,
            wrong: Cell::default(),
            pictures: Cell::default(),
        };
        let (gtk, hold, result) = (gtk.clone(), gtk.hold(), result.clone());
        glib::spawn_future_local(async move {
            test.everything().await;
            println!(
                "{}",
                if test.wrong.get() == 0 {
                    "all right".into()
                } else {
                    format!("{} wrong", test.wrong.get())
                }
            );
            result.set(test.wrong.get() > 0);
            drop(hold);
            gtk.quit();
        });
    });
    gtk.run_with_args::<&str>(&[]);
    if wrong.get() { glib::ExitCode::FAILURE } else { glib::ExitCode::SUCCESS }
}

struct Test {
    gtk: gtk::Application,
    app: Rc<App>,
    folder: PathBuf,
    wrong: Cell<usize>,
    pictures: Cell<usize>,
}

async fn pause(milliseconds: u64) {
    glib::timeout_future(Duration::from_millis(milliseconds)).await;
}

/// Runs a program to its end: what it printed.
async fn command(words: &[&OsStr]) -> Result<String, String> {
    let told = async {
        let running = gio::Subprocess::newv(words, gio::SubprocessFlags::STDOUT_PIPE)?;
        let (printed, _) = running.communicate_utf8_future(None).await?;
        Ok::<_, glib::Error>((running.is_successful(), printed.unwrap_or_default().to_string()))
    };
    match told.await {
        Ok((true, printed)) => Ok(printed),
        Ok((false, _)) => Err(format!("{words:?} failed")),
        Err(error) => Err(format!("{words:?}: {error}")),
    }
}

/// How many threads the busiest of the program's pages has to compile WebAssembly: many, unless the
/// engine waits for them (`ENGINE` in main.rs), and none once they had nothing to do for a while. In a
/// Flatpak the pages belong to another program.
fn compilers() -> usize {
    let own = format!("PPid:\t{}\n", std::process::id());
    let processes = fs::read_dir("/proc").into_iter().flatten().flatten().map(|entry| entry.path());
    let pages = processes.filter(|process| {
        fs::read_to_string(process.join("status")).is_ok_and(|status| {
            status.contains(&own) || Path::new("/.flatpak-info").exists() && status.contains("WebKitWebPro")
        })
    });
    let threads = |process: PathBuf| {
        let threads = fs::read_dir(process.join("task")).into_iter().flatten().flatten();
        threads
            .filter(|thread| {
                // The end of "Wasm Worklist Helper Thread", which is all that Linux keeps.
                fs::read_to_string(thread.path().join("comm")).is_ok_and(|name| name == "t Helper Thread\n")
            })
            .count()
    };
    pages.map(threads).max().unwrap_or(0)
}

/// Where a point of a widget is on the screen, as xdotool wants it.
fn on_screen(widget: &impl IsA<gtk::Widget>, at: &[f64]) -> [String; 2] {
    let (_, x, y) = widget.window().expect("a window on the screen").origin();
    [x + at[0] as i32, y + at[1] as i32].map(|n| (n * widget.scale_factor()).to_string())
}

/// GTK's dialog of a kind, if one is open.
fn open_dialog(kind: &str) -> Option<gtk::Widget> {
    gtk::Window::list_toplevels()
        .into_iter()
        .find(|window| window.is_visible() && window.type_().name() == kind)
}

/// Text in the window, a line to each paragraph.
const TEXT: &str = "writethen.session.text('export', 0)";
const ASKS: &str = "document.querySelector('#dialog[open] p')?.textContent ?? null";
/// The document as it would be saved, in base 64.
const BYTES: &str = "btoa(Array.from(writethen.session.save(), (b) => String.fromCharCode(b)).join(''))";

impl Test {
    fn expect(&self, right: bool, what: &str) {
        println!("{} {what}", if right { "ok   " } else { "WRONG" });
        if !right {
            self.wrong.set(self.wrong.get() + 1);
        }
    }

    /// Waits until `now` gives what is wanted.
    async fn becomes<T: PartialEq + std::fmt::Debug>(&self, what: &str, wanted: T, now: impl AsyncFn() -> T) {
        let start = Instant::now();
        loop {
            let there = now().await;
            if there == wanted {
                return self.expect(true, what);
            }
            if start.elapsed() > PATIENCE {
                self.picture("wrong").await;
                return self.expect(false, &format!("{what}: {there:?} instead of {wanted:?}"));
            }
            pause(40).await;
        }
    }

    /// The same for a script in a window's page.
    async fn page(&self, window: &Window, what: &str, script: &str, wanted: Value) {
        self.becomes(what, wanted, async || {
            window.run(script).await.unwrap_or_else(|error| json!(error.to_string()))
        })
        .await;
    }

    /// Whether the desktop was asked not to log out.
    async fn holds(&self, what: &str, wanted: bool) {
        self.becomes(what, wanted, async || self.app.held.get().is_some()).await;
    }

    async fn windows(&self, count: usize) -> Vec<Rc<Window>> {
        self.becomes(&format!("windows: {count}"), count, async || self.app.windows().len()).await;
        self.app.windows()
    }

    /// The newest window, once its page is there.
    async fn newest(&self, count: usize) -> Rc<Window> {
        let window = self.windows(count).await.pop().expect("a window");
        self.page(&window, "its page is there", "!!globalThis.writethen || String(faults)", json!(true))
            .await;
        self.front(&window).await;
        window
    }

    async fn front(&self, window: &Window) {
        // GTK does not survive a window that has been closed.
        assert!(
            self.app.windows().iter().any(|shown| shown.gtk == window.gtk),
            "WRONG the window is there still"
        );
        self.becomes("the window has the keyboard", true, async || {
            if !window.gtk.is_active() {
                // The X server counts the milliseconds since the computer started, and a window
                // manager passes over who comes with an older time.
                window.gtk.present_with_time((glib::monotonic_time() / 1000) as u32);
            }
            window.gtk.is_active()
        })
        .await;
    }

    /// A picture of the whole screen.
    async fn picture(&self, name: &str) -> PathBuf {
        pause(400).await;
        let number = self.pictures.get() + 1;
        self.pictures.set(number);
        let file = self.folder.join(format!("{number:02}-{name}.png"));
        // Wayland shows a program its own windows only.
        if std::env::var_os("WAYLAND_DISPLAY").is_some() {
            command(&["grim".as_ref(), file.as_os_str()]).await.expect("a picture of the screen");
            return file;
        }
        let root = gdk::Window::default_root_window();
        let picture = root.pixbuf(0, 0, root.width(), root.height()).expect("a picture of the screen");
        picture.savev(&file, "png", &[]).expect("a picture saved");
        file
    }

    async fn xdotool(&self, words: &[&str]) {
        let words: Vec<_> = ["xdotool"].iter().chain(words).map(OsStr::new).collect();
        if let Err(message) = command(&words).await {
            self.expect(false, &message);
        }
    }

    async fn write(&self, text: &str) {
        for (k, line) in text.split('\n').enumerate() {
            if k > 0 {
                self.press(&["Return"]).await;
            }
            for (k, part) in line.split('é').enumerate() {
                if k > 0 {
                    // AltGr and E, by their numbers on every PC's keyboard. For a character without a
                    // key xdotool changes the keyboard for a moment, and that may be over before the
                    // program looks which character it was.
                    self.press(&["108+26"]).await;
                }
                if !part.is_empty() {
                    self.xdotool(&["type", "--delay", "4", "--", part]).await;
                }
            }
        }
        // A click may overtake keys that are still on their way to the page.
        let Some(window) = self.app.windows().into_iter().find(|window| window.gtk.is_active()) else {
            return;
        };
        let mut before = Value::Null;
        loop {
            pause(200).await;
            let now = window.run(TEXT).await.unwrap_or_default();
            if now == before {
                return;
            }
            before = now;
        }
    }

    async fn press(&self, keys: &[&str]) {
        self.xdotool(&[&["key", "--delay", "20"], keys].concat()).await;
    }

    /// Clicks on what a script finds in a window's page.
    async fn click(&self, window: &Window, what: &str, find: &str) {
        let script = format!(
            "(() => {{ const e = {find}; if (!e) return null; e.scrollIntoView({{ block: 'nearest' }});
               const r = e.getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; }})()"
        );
        let start = Instant::now();
        loop {
            if let Ok(Value::Array(at)) = window.run(&script).await {
                let [across, down] =
                    on_screen(&window.web, &at.iter().filter_map(Value::as_f64).collect::<Vec<_>>());
                return self.xdotool(&["mousemove", &across, &down, "click", "1"]).await;
            }
            if start.elapsed() > PATIENCE {
                self.picture("wrong").await;
                return self.expect(false, &format!("there is something to click: {what}"));
            }
            pause(40).await;
        }
    }

    async fn menu(&self, window: &Window, title: &str, item: &str) {
        self.open_menu(window, title).await;
        let find = format!(
            "[...document.querySelectorAll('#menus .open .items button')].find((b) => b.firstChild.textContent === {})",
            json!(item)
        );
        self.click(window, item, &find).await;
    }

    async fn open_menu(&self, window: &Window, title: &str) {
        let find = format!(
            "[...document.querySelectorAll('.menu > button')].find((b) => b.textContent === {})",
            json!(title)
        );
        self.click(window, title, &find).await;
    }

    /// Waits for a question of the page and gives an answer.
    async fn answer(&self, window: &Window, question: &str, button: &str) {
        self.page(window, &format!("it asks: {question}"), ASKS, json!(question)).await;
        self.button(window, button).await;
        // The window may go with it.
        let open = "document.getElementById('dialog').open";
        self.becomes("the question is gone", true, async || {
            !self.app.windows().iter().any(|shown| shown.gtk == window.gtk)
                || window.run(open).await == Ok(json!(false))
        })
        .await;
    }

    async fn button(&self, window: &Window, button: &str) {
        let find = format!(
            "[...document.querySelectorAll('#dialog .buttons button')].find((b) => b.textContent === {})",
            json!(button)
        );
        self.click(window, button, &find).await;
    }

    /// GTK's dialog of a kind that is open, once it is.
    async fn dialog<T: IsA<gtk::Widget> + IsA<gtk::Window>>(&self, kind: &str) -> T {
        let start = Instant::now();
        loop {
            if let Some(dialog) = open_dialog(kind).and_then(|dialog| dialog.downcast::<T>().ok()) {
                // It fills its list of files first.
                pause(300).await;
                return dialog;
            }
            assert!(start.elapsed() < PATIENCE, "WRONG a dialog opens");
            pause(40).await;
        }
    }

    /// Chooses a file in the dialog that opens.
    async fn choose(&self, path: &Path) {
        let dialog: gtk::FileChooserDialog = self.dialog(FILES).await;
        dialog.set_filename(path);
        self.becomes("the dialog has the file", Some(path.to_owned()), async || dialog.filename()).await;
        dialog.response(ResponseType::Accept);
    }

    /// Fills in the Save As… dialog, and answers its question about a file that is there.
    async fn save_as(&self, name: Option<&str>, kind: u32, replace: Option<bool>) {
        let dialog: gtk::FileChooserDialog = self.dialog(FILES).await;
        self.becomes("the dialog is in the folder", Some(self.folder.clone()), async || {
            dialog.current_folder()
        })
        .await;
        if let Some(name) = name {
            // The name without its extension is selected.
            self.write(name).await;
        }
        let row = dialog
            .extra_widget()
            .and_then(|row| row.downcast::<gtk::Box>().ok())
            .expect("a row with the types");
        let types = row
            .children()
            .pop()
            .and_then(|types| types.downcast::<gtk::ComboBoxText>().ok())
            .expect("the types");
        types.set_active(Some(kind));
        if kind == 1 {
            self.picture("save-as").await;
        }
        dialog.response(ResponseType::Accept);
        if let Some(replace) = replace {
            let question: gtk::MessageDialog = self.dialog("GtkMessageDialog").await;
            self.expect(
                question.text().is_some_and(|text| text.contains("already exists")),
                "it asks whether to replace the file",
            );
            question.response(if replace { ResponseType::Accept } else { ResponseType::Cancel });
            if !replace {
                pause(300).await;
                dialog.response(ResponseType::Cancel);
            }
        }
        self.becomes("the dialog is gone", true, async || open_dialog(FILES).is_none()).await;
    }

    async fn everything(&self) {
        self.app.show(None);
        let window = self.newest(1).await;
        self.app.start_in(&self.folder);
        let work = "Array.from({ length: 400 }, () => writethen.session.json('view_json')).length";
        self.page(&window, "work for the engine", work, json!(400)).await;
        pause(1000).await;
        let compilers = compilers();
        self.expect(compilers == 1, &format!("one thread compiles for a page: {compilers}"));
        self.widths(&window).await;
        self.letter(&window).await;
        self.saving(&window).await;
        self.windows_and_clipboard(&window).await;
        self.rich_text(&window).await;
        self.mac_write(&window).await;
        self.printing(&window).await;
        self.appearance(&window).await;
        self.merging(&window).await;
        self.outside(&window).await;
        self.closing(window).await;
        self.recovering().await;
    }

    /// Text is drawn as wide as the core lays it out: a line's last letter ends where its
    /// characters' widths together say.
    async fn widths(&self, window: &Window) {
        let script = "Promise.all(['./core.js', './draw.js'].map((m) => import(m))).then(([{ widthOf }, { drawPrinted }]) => {
            const canvas = Object.assign(document.createElement('canvas'), { width: 1600, height: 60 });
            const c = canvas.getContext('2d', { willReadFrequently: true });
            const letters = (text) => Array.from(new Intl.Segmenter().segment(text), (s) => s.segment);
            const wrong = [];
            for (const font of ['Chicago', 'Courier', 'Geneva', 'Helvetica', 'Monaco', 'New York', 'Palatino', 'Times', 'No Such Font'])
              for (const size of [9, 12, 24])
                for (const style of [0, 1, 2, 3, 16, 32, 64]) {
                  const text = 'Two of the AWAY fjords, “fifty-five” — WAVE. x\\u0301 👨\\u200d👩\\u200d👧 🇳🇱 👍🏽 To YéH';
                  const ends = letters(text).reduce((x, ch) => x + widthOf(font, size, style, ch), 10);
                  c.clearRect(0, 0, 1600, 60);
                  drawPrinted(c, { boxes: [], rules: [], lines: [{ top: 0, baseline: 40, pieces: [{ text, x: 10, font, size, style, color: [0, 0, 0], vertical: 0 }] }] }, () => null);
                  const { data } = c.getImageData(0, 0, 1600, 60);
                  let last = 0;
                  for (let k = 3; k < data.length; k += 4) if (data[k] > 60) last = Math.max(last, (k >> 2) % 1600);
                  if (last > ends + 3 || last < ends - size / 4 - 3) wrong.push(`${font} ${size} ${style}: to ${ends}, drawn to ${last}`);
                }
            return wrong;
          })";
        self.page(window, "text is drawn as wide as it is laid out", script, json!([])).await;
        // Not in whole dots, so that lines break alike on every screen and on paper.
        let whole = "import('./core.js').then(({ widthOf }) => [...'abcdefgh'].every((ch) => Number.isInteger(widthOf('Times', 13, 0, ch))))";
        self.page(window, "its widths are the font's own", whole, json!(false)).await;
    }

    async fn letter(&self, window: &Window) {
        self.page(window, "a new document", "document.title", json!("Untitled – WriteThen")).await;
        self.write("Dear reader,\n\nThis letter was written in ").await;
        self.press(&["ctrl+b"]).await;
        self.write("WriteThen").await;
        self.press(&["ctrl+b"]).await;
        self.write(" on Linux, with “quotes” and an é. It goes on until the line is full, and wraps to the next one.\n").await;
        self.menu(window, "Size", "24 Point").await;
        self.write("Large\n").await;
        self.menu(window, "Size", "12 Point").await;
        self.menu(window, "Font", "Times").await;
        self.write("Times has serifs.").await;
        let text = "Dear reader,\n\nThis letter was written in WriteThen on Linux, with “quotes” and an é. \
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
        self.picture("fonts").await;
        self.press(&["Escape"]).await;
        self.open_menu(window, "Style").await;
        self.picture("styles").await;
        self.press(&["Escape"]).await;
    }

    async fn saving(&self, window: &Window) {
        let file = self.folder.join("letter.wn");
        self.holds("a logout waits while there are changes", true).await;
        self.press(&["ctrl+s"]).await;
        self.save_as(Some("letter"), 0, None).await;
        self.page(window, "the title is the file's name", "document.title", json!("letter.wn – WriteThen"))
            .await;
        self.becomes("the window's title too", Some("letter.wn – WriteThen".into()), async || {
            window.gtk.title()
        })
        .await;
        let read = |file: &Path| glib::base64_encode(&fs::read(file).unwrap_or_default()).to_string();
        self.page(window, "the file has the document", BYTES, json!(read(&file))).await;
        self.page(window, "nothing is left to save", "writethen.session.call('changed')", json!(0)).await;
        self.holds("a logout may go on", false).await;

        // Over the file, whose permissions stay.
        fs::set_permissions(&file, fs::Permissions::from_mode(0o640)).unwrap();
        self.write(" And more.").await;
        self.press(&["ctrl+s"]).await;
        self.page(window, "saved again", "writethen.session.call('changed')", json!(0)).await;
        self.page(window, "the file has what is new", BYTES, json!(read(&file))).await;
        self.expect(fs::metadata(&file).unwrap().mode() & 0o777 == 0o640, "the permissions are the same");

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
        self.page(window, "the file has the document again", BYTES, json!(read(&file))).await;

        // A folder that may not be written in. The superuser may.
        let before = read(&file);
        fs::set_permissions(&self.folder, fs::Permissions::from_mode(0o500)).unwrap();
        if fs::write(self.folder.join("probe"), "").is_err() {
            self.write(" Last.").await;
            self.press(&["ctrl+s"]).await;
            let folder = self.folder.file_name().unwrap().to_string_lossy();
            let refused =
                format!("“letter.wn” could not be saved in the folder “{folder}”: Permission denied.");
            self.page(window, "it says that it cannot save", ASKS, json!(refused)).await;
            fs::set_permissions(&self.folder, fs::Permissions::from_mode(0o700)).unwrap();
            self.picture("refused").await;
            self.answer(window, &refused, "OK").await;
            self.expect(read(&file) == before, "the file is as it was");
            self.page(window, "the document is still changed", "writethen.session.call('changed')", json!(1))
                .await;
            self.press(&["ctrl+s"]).await;
            self.page(window, "later it can be saved", "writethen.session.call('changed')", json!(0)).await;
        }
        fs::set_permissions(&self.folder, fs::Permissions::from_mode(0o700)).unwrap();
        let _ = fs::remove_file(self.folder.join("probe"));

        // Copies in other formats; the document stays what it is.
        self.menu(window, "File", "Save As…").await;
        self.save_as(None, 1, None).await;
        self.becomes("a copy as text", true, async || {
            fs::read_to_string(self.folder.join("letter.txt"))
                .is_ok_and(|text| text.starts_with("Dear reader,\n"))
        })
        .await;
        self.menu(window, "File", "Save As…").await;
        self.save_as(None, 5, None).await;
        self.becomes("a copy as RTF", true, async || {
            fs::read_to_string(self.folder.join("letter.rtf"))
                .is_ok_and(|text| text.starts_with("{\\rtf1") && text.contains("WriteThen"))
        })
        .await;
        self.menu(window, "File", "Save As…").await;
        self.save_as(None, 3, None).await;
        self.becomes("a copy as MacWrite", true, async || {
            fs::read(self.folder.join("letter.mw")).is_ok_and(|file| {
                file.starts_with(&[0, 6]) && file.windows(12).any(|words| words == b"Dear reader,")
            })
        })
        .await;
        fs::write(self.folder.join("letter.rtf"), "kept").unwrap();
        self.menu(window, "File", "Save As…").await;
        self.save_as(None, 5, Some(false)).await;
        self.expect(fs::read(self.folder.join("letter.rtf")).unwrap() == b"kept", "not replaced");
        self.menu(window, "File", "Save As…").await;
        self.save_as(None, 5, Some(true)).await;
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
    }

    async fn windows_and_clipboard(&self, window: &Window) {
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
        self.press(&["ctrl+s"]).await;
        self.becomes("it is saved", true, async || fs::metadata(&copy).unwrap().ino() != 0).await;
        self.page(&second, "and has nothing left to save", "writethen.session.call('changed')", json!(0))
            .await;
        self.expect(fs::read(&copy).unwrap() == before, "opened and saved, the bytes are the same");
        // A file that is open shows its window.
        self.expect(self.app.show_path(copy.clone()).is_ok(), "opened again from the desktop");
        self.windows(2).await;

        // Everything goes from window to window, and text and RTF to other programs.
        self.front(window).await;
        self.press(&["ctrl+a", "ctrl+c"]).await;
        self.becomes("copied as text", text.as_str().map(str::to_owned), async || {
            clipboard::get().await.text
        })
        .await;
        let rtf = clipboard::contents("text/rtf", |data| String::from_utf8(data.data()).ok())
            .await
            .unwrap_or_default();
        self.expect(rtf.starts_with("{\\rtf1") && rtf.contains("WriteThen"), "and as RTF");
        self.press(&["ctrl+n"]).await;
        let third = self.newest(3).await;
        self.press(&["ctrl+v"]).await;
        self.page(&third, "pasted in another window", TEXT, text).await;
        let formats =
            "writethen.view.lines.flatMap((l) => l.pieces.map((p) => [p.text, p.font, p.size, p.style]))";
        self.page(&third, "with its formats", formats, window.run(formats).await.unwrap_or_default()).await;
        gtk::Clipboard::get(&gdk::SELECTION_CLIPBOARD).set_text("from\nelsewhere");
        self.press(&["ctrl+a", "ctrl+v"]).await;
        self.page(&third, "pasted from another program", TEXT, json!("from\nelsewhere")).await;
        self.menu(&third, "Edit", "Show Clipboard").await;
        let shown = "document.getElementById('clipboard').hidden || writethen.clipboard.view?.lines.map((l) => l.pieces[0]?.text)";
        self.page(&third, "Show Clipboard", shown, json!(["from", "elsewhere"])).await;
        self.picture("clipboard").await;
        self.menu(&third, "Edit", "Hide Clipboard").await;
        // Undo of Copy and Cut gives other programs back what they could paste before.
        self.press(&["ctrl+a", "ctrl+c"]).await;
        self.on_clipboard("copied", Some("from\nelsewhere")).await;
        self.press(&["Right", "shift+Left", "ctrl+x"]).await;
        self.on_clipboard("cut", Some("e")).await;
        self.press(&["ctrl+z"]).await;
        self.on_clipboard("Undo Cut", Some("from\nelsewhere")).await;
        self.press(&["ctrl+a", "ctrl+c", "Right", "shift+Left", "ctrl+c"]).await;
        self.on_clipboard("copied again", Some("e")).await;
        gtk::Clipboard::get(&gdk::SELECTION_CLIPBOARD).set_text("copied meanwhile");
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
        self.press(&["ctrl+n"]).await;
        let second = self.newest(2).await;
        self.write("one").await;
        self.press(&["ctrl+a", "ctrl+c"]).await;
        self.on_clipboard("the first Copy of a document", Some("one")).await;
        self.press(&["ctrl+z"]).await;
        self.on_clipboard("undone, there is nothing", None).await;
        self.press(&["ctrl+w"]).await;
        self.answer(&second, question, "Don’t Save").await;
        self.windows(1).await;
        // Quit closes a window that has a dialog open, and the dialog goes with it.
        self.press(&["ctrl+n"]).await;
        let second = self.newest(2).await;
        self.press(&["ctrl+o"]).await;
        let _: gtk::Dialog = self.dialog(FILES).await;
        second.ask_to_close();
        self.windows(1).await;
        self.becomes("no dialog is left", true, async || open_dialog(FILES).is_none()).await;
        self.front(window).await;
    }

    async fn on_clipboard(&self, what: &str, text: Option<&str>) {
        self.becomes(what, text.map(str::to_owned), async || clipboard::get().await.text).await;
    }

    /// RTF: opened, pasted from another program, and files dragged onto the window.
    async fn rich_text(&self, window: &Window) {
        const LOOKS: &str =
            "writethen.view.lines.flatMap((l) => l.pieces.map((p) => [p.text, p.font, p.size, p.style]))";
        let rich = json!([["Café ", "Times", 14, 0], ["bold", "Times", 14, 1]]);
        // An é as one byte of the code page, and a zero at the end, as some programs give it.
        let rtf = b"{\\rtf1\\ansi\\ansicpg1252{\\fonttbl{\\f0 Times;}}\\f0\\fs28 Caf\xe9 {\\b bold}\\par}";
        let file = self.folder.join("rich.rtf");
        fs::write(&file, rtf).unwrap();
        self.expect(self.app.show_path(file.clone()).is_ok(), "an RTF file from the desktop");
        let second = self.newest(2).await;
        self.page(&second, "it is a new document", "document.title", json!("rich (WN4) – WriteThen")).await;
        self.page(&second, "with its formats", LOOKS, rich.clone()).await;
        self.press(&["ctrl+s"]).await;
        self.save_as(Some("rich"), 0, None).await;
        self.page(&second, "Save asks for a name", "document.title", json!("rich.wn – WriteThen")).await;
        self.expect(fs::read(&file).unwrap() == rtf, "the RTF file is as it was");

        let targets = [("text/rtf", 0), ("UTF8_STRING", 1)]
            .map(|(name, n)| gtk::TargetEntry::new(name, gtk::TargetFlags::empty(), n));
        gtk::Clipboard::get(&gdk::SELECTION_CLIPBOARD).set_with_data(&targets, move |_, data, what| {
            if what == 0 {
                data.set(&data.target(), 8, &[rtf.as_slice(), b"\0"].concat());
            } else {
                data.set_text("Café bold");
            }
        });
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

        let picture = self.picture("before-the-drop").await;
        self.drag(&second, &[&picture]).await;
        let pictures = "writethen.view.lines.flatMap((l) => l.pieces).filter((p) => p.graphic).length";
        self.page(&second, "a picture dropped on the window is in the text", pictures, json!(1)).await;
        self.drag(&second, &[&file, &self.folder.join("copy.wn")]).await;
        self.windows(4).await;
        for name in ["rich (WN4)", "copy.wn"] {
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
                shown.ask_to_close();
                if name == "rich (WN4)" {
                    let question = "Save changes to the WriteNow document “rich (WN4)” before closing?";
                    self.answer(&shown, question, "Don’t Save").await;
                }
            }
        }
        self.windows(2).await;
        self.front(&second).await;
        self.press(&["ctrl+w"]).await;
        self.answer(&second, "Save changes to the WriteNow document “rich.wn” before closing?", "Don’t Save")
            .await;
        self.windows(1).await;
        self.front(window).await;
    }

    /// A MacWrite document, opened and put in.
    async fn mac_write(&self, window: &Window) {
        let file = self.folder.join("old letter");
        fs::write(&file, macwrite(&["Dear Ann,", "hello"])).unwrap();
        self.expect(self.app.show_path(file.clone()).is_ok(), "a MacWrite document from the desktop");
        let second = self.newest(2).await;
        self.page(&second, "it is a new one", "document.title", json!("old letter (WN4) – WriteThen")).await;
        self.page(&second, "with its text", TEXT, json!("Dear Ann,\nhello")).await;
        self.picture("macwrite").await;
        // What a copy as MacWrite lacks is said once it is there.
        second.run("writethen.session.say('type', '→')").await.unwrap();
        self.menu(&second, "File", "Save As…").await;
        self.save_as(Some("lost"), 3, None).await;
        let said = "1 character that MacWrite does not have became a question mark in the copy. \
            The document itself has not changed.";
        self.page(&second, "it says what is lost", ASKS, json!(said)).await;
        self.expect(self.folder.join("lost.mw").exists(), "of a copy that is there");
        self.picture("macwrite-lost").await;
        self.answer(&second, said, "OK").await;
        self.press(&["ctrl+w"]).await;
        self.answer(
            &second,
            "Save changes to the WriteNow document “old letter (WN4)” before closing?",
            "Don’t Save",
        )
        .await;
        self.windows(1).await;
        self.expect(fs::read(&file).unwrap() == macwrite(&["Dear Ann,", "hello"]), "the file is as it was");
        self.front(window).await;
    }

    /// Drags files with the mouse from a window of another program, as far as WriteThen can tell.
    async fn drag(&self, onto: &Window, files: &[&Path]) {
        let from = gtk::Window::new(gtk::WindowType::Toplevel);
        let handle = gtk::Button::with_label("Files");
        from.add(&handle);
        from.set_default_size(120, 40);
        let targets = [gtk::TargetEntry::new("text/uri-list", gtk::TargetFlags::empty(), 0)];
        handle.drag_source_set(gdk::ModifierType::BUTTON1_MASK, &targets, gdk::DragAction::COPY);
        let uris: Vec<_> = files.iter().map(|file| glib::filename_to_uri(file, None).unwrap()).collect();
        handle.connect_drag_data_get(move |_, _, data, _, _| {
            data.set_uris(&uris.iter().map(|uri| uri.as_str()).collect::<Vec<_>>());
        });
        from.show_all();
        pause(300).await;
        let [x, y] = on_screen(&handle, &[60., 20.]);
        let [across, down] = on_screen(&onto.web, &[400., 400.]);
        let begin = ["mousemove", &x, &y, "mousedown", "1", "sleep", "0.1", "mousemove_relative", "20", "20"];
        self.xdotool(&begin).await;
        pause(200).await;
        self.xdotool(&["mousemove", &across, &down]).await;
        // The page says whether it takes them each time that the mouse moves.
        for _ in 0..5 {
            pause(200).await;
            self.xdotool(&["mousemove_relative", "5", "5"]).await;
        }
        pause(200).await;
        self.xdotool(&["mouseup", "1"]).await;
        pause(300).await;
        // SAFETY: nothing else has it.
        unsafe { from.destroy() };
    }

    /// Prints to a file: its pages and their size in points, as pdfinfo tells them, and whether there is
    /// something on the first.
    async fn printed(&self, window: &Rc<Window>, name: &str) -> (String, bool) {
        let file = self.folder.join(name).with_extension("pdf");
        let into = gtk::PrintSettings::new();
        into.set_printer("Print to File");
        into.set(gtk::PRINT_SETTINGS_OUTPUT_URI, Some(&glib::filename_to_uri(&file, None).unwrap()));
        *self.app.printing.settings.borrow_mut() = Some(into);
        self.front(window).await;
        self.press(&["ctrl+p"]).await;
        if !self.app.printing.unasked.get() {
            let dialog: gtk::Dialog = self.dialog("GtkPrintUnixDialog").await;
            self.picture(&format!("print-{name}")).await;
            window.ask_to_close();
            pause(300).await;
            self.windows(1).await;
            dialog.response(ResponseType::Ok);
        }
        self.becomes("a PDF file", true, async || {
            fs::read(&file).is_ok_and(|pdf| pdf.trim_ascii_end().ends_with(b"%%EOF"))
        })
        .await;
        let told = command(&["pdfinfo".as_ref(), file.as_ref()]).await.unwrap_or_else(|message| message);
        let of = |what: &str| {
            told.lines().find_map(|line| line.strip_prefix(what)).unwrap_or("?").trim().to_owned()
        };
        let drawn = file.with_extension("");
        let words = [
            "pdftoppm".as_ref(),
            "-singlefile".as_ref(),
            "-r".as_ref(),
            "72".as_ref(),
            "-png".as_ref(),
            file.as_os_str(),
            drawn.as_os_str(),
        ];
        self.expect(command(&words).await.is_ok(), "and drawn");
        let picture = gdk_pixbuf::Pixbuf::from_file(drawn.with_extension("png"));
        let ink = picture.is_ok_and(|page| page.read_pixel_bytes().iter().any(|part| *part < 99));
        (format!("{} of {}", of("Pages:"), of("Page size:")), ink)
    }

    async fn printing(&self, window: &Rc<Window>) {
        // In a Flatpak the dialog is the desktop's, which is not the program's to answer.
        self.app.printing.unasked.set(Path::new("/.flatpak-info").exists());
        let (pages, ink) = self.printed(window, "letter-printed").await;
        self.expect(pages == "1 of 612 x 792 pts (letter)" && ink, &format!("printed: {pages}, ink: {ink}"));
        // A4 lying down, three pages.
        let setup = "writethen.act((s) => { s.setPageSetup({ ...s.pageSetup(), paperWidth: 842, paperHeight: 595 });
            s.say('key', 'alt+Down'); s.call('insert', 2); s.say('type', 'Two'); s.call('insert', 2); s.say('type', 'Three'); }), 1";
        self.page(window, "A4 lying down", setup, json!(1)).await;
        let (pages, ink) = self.printed(window, "a4-printed").await;
        self.expect(
            pages.starts_with("3 of 84") && pages.contains(" x 595") && ink,
            &format!("printed: {pages}, ink: {ink}"),
        );
        let undo = "writethen.act((s) => { for (let k = 0; k < 9 && s.call('changed'); k++) s.call('revert'); }), writethen.session.call('changed')";
        self.page(window, "Revert to Saved", undo, json!(0)).await;
        self.picture_text(window).await;
        self.page(window, "Revert to Saved again", undo, json!(0)).await;
        self.fractional_widths(window).await;
        self.page(window, "and once more", undo, json!(0)).await;
        self.menu(window, "File", "Print Preview").await;
        self.page(window, "Print Preview", "!document.getElementById('preview').hidden", json!(true)).await;
        self.picture("preview").await;
        self.press(&["Return"]).await;
        self.page(window, "and back", "document.getElementById('preview').hidden", json!(true)).await;
    }

    /// The text of a QuickDraw picture is on the paper: a word that a white rectangle goes over but for its
    /// first letter, and one turned to white on black (spec/pictures.md).
    async fn picture_text(&self, window: &Rc<Window>) {
        let words = |words: &[i16]| words.iter().flat_map(|n| n.to_be_bytes()).collect::<Vec<u8>>();
        let says = |y, x| [&[0x28][..], &words(&[y, x]), &[6], b"HHHHHH"].concat();
        let pict = [vec![0; 512], words(&[0, 0, 0, 80, 160]), vec![0x11, 1, 0x0d], words(&[24])];
        let first = [says(30, 10), vec![0x32], words(&[8, 30, 34, 160])];
        let second = [says(70, 10), vec![0x33], words(&[48, 0, 76, 160]), vec![0xff]];
        let file = self.folder.join("words.pict");
        fs::write(&file, [pict.concat(), first.concat(), second.concat()].concat()).unwrap();
        window.run("writethen.act((s) => s.say('key', 'alt+Up')), 1").await.unwrap();
        self.drag(window, &[&file]).await;
        let place = "writethen.session.json('print_json').pages[0].lines.flatMap((l) => l.pieces.filter((p) => p.graphic).map((p) => [p.x, l.top + l.baseline - 80]))";
        self.page(window, "a picture with text", &format!("{place}.length"), json!(1)).await;
        self.picture("picture-text").await;
        let place = window.run(place).await.unwrap_or_default();
        let at = |n: usize| place[0][n].as_f64().unwrap_or_default() as i32;
        self.printed(window, "words-printed").await;
        let page = gdk_pixbuf::Pixbuf::from_file(self.folder.join("words-printed.png")).expect("the page");
        let (bytes, row, each) =
            (page.read_pixel_bytes(), page.rowstride() as usize, page.n_channels() as usize);
        // How much of a rectangle of the picture is dark.
        let dark = |[x, y, width, height]: [i32; 4]| {
            let dots = (0..width * height).map(|n| (at(0) + x + n % width, at(1) + y + n / width));
            let dark = dots.filter(|&(x, y)| bytes[y as usize * row + x as usize * each] < 128).count();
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
    }

    /// Page Setup's Fractional Widths, off and on: rows of bars show in the window and on paper that characters
    /// are drawn as wide as they are laid out.
    async fn fractional_widths(&self, window: &Rc<Window>) {
        let bars = "writethen.act((s) => { s.say('key', 'alt+a'); s.say('key', 'Left'); s.say('font', 'Courier'); s.say('type', '|'.repeat(50) + '\\r'); }), 1";
        self.page(window, "a row of bars", bars, json!(1)).await;
        let wide = "import('./core.js').then(({ widthOf }) => widthOf('Courier', writethen.view.lines[0].pieces[0].size, 0, '|'))";
        let wide = window.run(wide).await.ok().and_then(|w| w.as_f64()).unwrap_or_default();
        self.expect(wide > 7.1, &format!("the font's own bar is {wide} points wide, WriteNow's 7"));
        // From the first bar's ink to the last one's.
        let seen = "(() => {
            const [line, canvas, scale] = [writethen.view.lines[0], document.getElementById('view'), devicePixelRatio];
            const [x, y] = [line.pieces[0].x, line.top + line.baseline - 4 - document.getElementById('desk').scrollTop];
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
            let file = format!("{name}-printed");
            self.printed(window, &file).await;
            let page = gdk_pixbuf::Pixbuf::from_file(self.folder.join(file + ".png")).expect("the page");
            let (bytes, row, each) =
                (page.read_pixel_bytes(), page.rowstride() as usize, page.n_channels() as usize);
            let dark = |x: &usize| bytes[(at(1) - 4) * row + x * each] < 200;
            let (first, last) = ((at(0)..at(0) + 400).find(dark), (at(0)..at(0) + 400).rfind(dark));
            let paper_ink = last.zip(first).map_or(0.0, |(last, first)| (last - first) as f64);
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

    async fn appearance(&self, window: &Window) {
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
        let classic = "(() => { const s = document.querySelectorAll('#dialog select')[2]; s.value = 1; return s.value; })()";
        self.page(&second, "Classic", classic, json!("1")).await;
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
        window.gtk.resize(560, 420);
        self.becomes("a small window", (560, 420), async || window.gtk.size()).await;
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

    async fn merging(&self, window: &Window) {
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
        self.press(&["ctrl+s"]).await;
        self.page(window, "saved", "writethen.session.call('changed')", json!(0)).await;
        // The letter names its data document, which is beside it.
        let letter = "writethen.act((s) => { s.say('key', 'alt+a'); s.say('type', 'Dear «name»,'); s.say('key', 'alt+Up');
            s.say('insert_data_command', 'Clients'); }), 1";
        self.page(window, "a letter to merge", letter, json!(1)).await;
        self.menu(window, "File", "Merge…").await;
        self.button(window, "New Document").await;
        self.answer(window, "Does the text file “Clients.txt” have line breaks inserted?", "No").await;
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
        self.answer(
            &letters,
            "Save changes to the WriteNow document “Untitled” before closing?",
            "Don’t Save",
        )
        .await;
        self.windows(1).await;
    }

    /// Nothing comes from outside the program, and nothing goes there.
    async fn outside(&self, window: &Window) {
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
            written == Err("“nothing.wn” cannot be opened: No such file or directory.".into()),
            "a file that is not there",
        );
        fs::write(self.folder.join("notes.txt"), "One\nTwo\n\nThree").unwrap();
        self.expect(
            self.app.show_path(self.folder.join("notes.txt")).is_ok(),
            "a text file from the desktop",
        );
        let notes = self.newest(2).await;
        self.answer(&notes, "Does the text file “notes.txt” have line breaks inserted?", "Yes").await;
        self.page(&notes, "its lines are joined", TEXT, json!("One Two\n\nThree")).await;
        self.press(&["ctrl+w"]).await;
        self.windows(1).await;
        fs::write(self.folder.join("noise"), [0, 1, 2, 3]).unwrap();
        self.expect(self.app.show_path(self.folder.join("noise")).is_ok(), "a file that is something else");
        let noise = self.newest(2).await;
        self.answer(&noise, "“noise” is not a WriteNow document or a text file.", "OK").await;
        self.windows(1).await;
    }

    async fn closing(&self, window: Rc<Window>) {
        self.front(&window).await;
        self.write("Changed.").await;
        window.gtk.close();
        self.page(&window, "closing asks", ASKS, json!(SAVE)).await;
        self.picture("closing").await;
        // Asked once more it asks once more, and Cancel keeps the window.
        window.gtk.close();
        self.answer(&window, SAVE, "Cancel").await;
        self.windows(1).await;
        self.page(&window, "faults in the page", "globalThis.faults", json!([])).await;
        self.press(&["ctrl+q"]).await;
        self.page(&window, "Quit asks", ASKS, json!(SAVE)).await;
        let before = fs::read(self.folder.join("letter.wn")).unwrap();
        self.button(&window, "Save").await;
        self.windows(0).await;
        let after = fs::read(self.folder.join("letter.wn")).unwrap();
        self.expect(after != before && after.starts_with(b"WriteNow"), "saved before it closed");
        self.expect(self.app.kept.get("window").is_some(), "the window's size is kept");
    }

    /// The program after one that was killed, with what that one left behind.
    async fn after(&self, killed: &Path) -> Test {
        let test = Test {
            gtk: self.gtk.clone(),
            app: App::new(&self.gtk, Kept::within(killed.to_owned()), true),
            folder: self.folder.clone(),
            wrong: Cell::default(),
            pictures: self.pictures.clone(),
        };
        self.expect(test.app.bring_back(), "it finds what the one before it left");
        test
    }

    /// Starts the program itself, types in its window until it has a copy, and kills it.
    async fn kill(&self, home: &Path, file: &Path) {
        let launcher = gio::SubprocessLauncher::new(gio::SubprocessFlags::NONE);
        for kind in ["config", "data", "state"] {
            launcher.setenv(format!("XDG_{}_HOME", kind.to_uppercase()), home.join(kind), true);
        }
        let program = std::env::current_exe().expect("this program");
        let child = launcher.spawn(&[program.as_os_str(), file.as_os_str()]).expect("the program again");
        let start = Instant::now();
        // Its window cannot be asked anything: what is typed before it is there is lost.
        while copies(home).is_empty() && start.elapsed() < PATIENCE {
            self.xdotool(&["type", "x"]).await;
            for _ in 0..50 {
                pause(100).await;
                if !copies(home).is_empty() {
                    break;
                }
            }
        }
        // SIGKILL, of which the program learns nothing.
        child.force_exit();
        let _ = child.wait_future().await;
        let copies = copies(home);
        self.expect(copies.len() == 1, "a killed program leaves its copy");
        let modes = copies.iter().flat_map(|copy| [copy.as_path(), copy.parent().unwrap()]);
        let modes: Vec<_> = modes.map(|path| fs::metadata(path).unwrap().mode() & 0o777).collect();
        self.expect(modes == [0o600, 0o700], "which is the user's alone");
    }

    async fn recovering(&self) {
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
        test.page(&window, "the title", "document.title", json!("crash.wn – WriteThen")).await;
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
        window.web.terminate_web_process();
        let question: gtk::MessageDialog = test.dialog("GtkMessageDialog").await;
        let more = question.secondary_text().unwrap_or_default();
        test.expect(more.starts_with("The document then opens again as it was at "), &more);
        test.picture("no-answer").await;
        question.response(ResponseType::Accept);
        test.becomes("another window", true, async || {
            test.app.windows().first().is_some_and(|now| now.gtk != window.gtk)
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
        let question: gtk::MessageDialog = test.dialog("GtkMessageDialog").await;
        question.response(ResponseType::Cancel);
        test.becomes("the question is gone", true, async || open_dialog("GtkMessageDialog").is_none()).await;
        test.page(&window, "and nothing more is wrong", "globalThis.faults", json!([])).await;
        test.press(&["ctrl+w"]).await;
        let question: gtk::MessageDialog = test.dialog("GtkMessageDialog").await;
        let more = question.secondary_text().unwrap_or_default();
        test.expect(more.starts_with("The document then opens again as it was at "), &more);
        question.response(ResponseType::Accept);
        test.becomes("another window", true, async || {
            test.app.windows().first().is_some_and(|now| now.gtk != window.gtk)
        })
        .await;
        let window = test.newest(1).await;
        test.page(&window, "it was brought back again", said, json!(back)).await;
        test.button(&window, "Discard").await;
        test.page(
            &window,
            "a new document",
            "[document.title, writethen.session.call('changed')]",
            json!(["Untitled – WriteThen", 0]),
        )
        .await;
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
        let runs = fs::read_dir(home.join("state/writethen/unsaved")).into_iter().flatten().flatten();
        test.expect(!runs.into_iter().any(|entry| entry.path().is_dir()), "nothing is left behind");
        self.wrong.set(self.wrong.get() + test.wrong.get());
    }
}

/// The copies of documents that a program has kept.
fn copies(home: &Path) -> Vec<PathBuf> {
    let within =
        |folder: PathBuf| fs::read_dir(folder).into_iter().flatten().flatten().map(|entry| entry.path());
    let runs = within(home.join("state/writethen/unsaved"));
    runs.flat_map(within).filter(|path| path.extension().is_some_and(|end| end == "wn")).collect()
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
