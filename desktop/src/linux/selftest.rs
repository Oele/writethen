//! The self-test on Linux: xdotool types and clicks. desktop/test.sh starts it.

use std::cell::{Cell, RefCell};
use std::ffi::OsStr;
use std::fs;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::rc::Rc;
use std::time::Instant;

use gtk::glib::subclass::SignalId;
use gtk::glib::translate::ToGlibPtr;
use gtk::prelude::*;
use gtk::{ResponseType, gdk, gdk_pixbuf, gio, glib};
use serde_json::json;
use webkit2gtk::WebViewExt;

use super::{Program, clipboard};
use crate::kept::Kept;
use crate::selftest::{PATIENCE, Pages, Printed, Sheet, Test, copies, pause};
use crate::window::{App, Window};

const FILES: &str = "GtkFileChooserDialog";

pub fn run(folder: PathBuf) -> ExitCode {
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
            app: App::new(Program::new(gtk), Kept::within(&folder.join("kept")), true),
            folder,
            wrong: Cell::default(),
            pictures: Cell::default(),
        };
        let (gtk, hold, result) = (gtk.clone(), gtk.hold(), result.clone());
        glib::spawn_future_local(async move {
            test.everything().await;
            result.set(!test.told());
            drop(hold);
            gtk.quit();
        });
    });
    gtk.run_with_args::<&str>(&[]);
    if wrong.get() { ExitCode::FAILURE } else { ExitCode::SUCCESS }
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

/// Where /proc has the program's helpers of a name, of which it keeps 15 letters. In a Flatpak they belong to
/// another program.
fn helpers(name: &str) -> impl Iterator<Item = PathBuf> {
    let (name, own) = (format!("Name:\t{name}\n"), format!("PPid:\t{}\n", std::process::id()));
    let processes = fs::read_dir("/proc").into_iter().flatten().flatten().map(|entry| entry.path());
    processes.filter(move |process| {
        fs::read_to_string(process.join("status")).is_ok_and(|status| {
            status.starts_with(&name) && (status.contains(&own) || Path::new("/.flatpak-info").exists())
        })
    })
}

/// A process that stands still until this is dropped, whatever happens.
struct Still<'a>(&'a OsStr);

impl<'a> Still<'a> {
    fn new(process: &'a Path) -> Self {
        let still = Self(process.file_name().expect("its number"));
        still.signal("-STOP");
        still
    }

    fn signal(&self, name: &str) {
        let _ = std::process::Command::new("kill").arg(name).arg(self.0).status();
    }
}

impl Drop for Still<'_> {
    fn drop(&mut self) {
        self.signal("-CONT");
    }
}

/// How many threads the busiest of the program's pages has to compile WebAssembly: many, unless the
/// engine waits for them (`ENGINE` in main.rs), and none once they had nothing to do for a while.
fn compilers() -> usize {
    let threads = |process: PathBuf| {
        let threads = fs::read_dir(process.join("task")).into_iter().flatten().flatten();
        threads
            .filter(|thread| {
                // The end of "Wasm Worklist Helper Thread", which is all that Linux keeps.
                fs::read_to_string(thread.path().join("comm")).is_ok_and(|name| name == "t Helper Thread\n")
            })
            .count()
    };
    helpers("WebKitWebProces").map(threads).max().unwrap_or(0)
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

impl Test {
    /// Whether the desktop was asked not to log out.
    pub async fn holds(&self, what: &str, wanted: bool) {
        self.becomes(what, wanted, async || self.app.system.held.get().is_some()).await;
    }

    pub async fn front(&self, window: &Window) {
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
    pub async fn picture(&self, name: &str) -> PathBuf {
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

    pub async fn type_line(&self, line: &str) {
        for (k, part) in line.split('é').enumerate() {
            if k > 0 {
                // AltGr and E, by their numbers on every PC's keyboard. For a character without a key
                // xdotool changes the keyboard for a moment, and that may be over before the program
                // looks which character it was.
                self.press(&["108+26"]).await;
            }
            if !part.is_empty() {
                self.xdotool(&["type", "--delay", "4", "--", part]).await;
            }
        }
    }

    /// Clicks on a point of a window's page.
    pub async fn click_at(&self, window: &Window, across: f64, down: f64) {
        let [across, down] = on_screen(&window.web, &[across, down]);
        self.xdotool(&["mousemove", &across, &down, "click", "1"]).await;
    }

    pub async fn right_click_at(&self, window: &Window, across: f64, down: f64) {
        let [across, down] = on_screen(&window.web, &[across, down]);
        self.xdotool(&["mousemove", &across, &down, "click", "3"]).await;
    }

    /// Drags with the mouse from one point of a window's page to another.
    pub async fn pull(&self, window: &Window, from: [f64; 2], to: [f64; 2]) {
        let [across, down] = on_screen(&window.web, &from);
        self.xdotool(&["mousemove", &across, &down, "mousedown", "1"]).await;
        for part in [0.5, 1.] {
            let [across, down] = on_screen(&window.web, &[0, 1].map(|n| from[n] + (to[n] - from[n]) * part));
            self.xdotool(&["mousemove", &across, &down, "sleep", "0.1"]).await;
        }
        self.xdotool(&["mouseup", "1"]).await;
    }

    /// Turns the wheel a notch away from the hand over a point of a window's page, with Control held.
    pub async fn wheel_with_control(&self, window: &Window, at: [f64; 2]) {
        let [across, down] = on_screen(&window.web, &at);
        self.xdotool(&["mousemove", &across, &down, "keydown", "ctrl", "click", "4", "keyup", "ctrl"]).await;
    }

    pub async fn press(&self, keys: &[&str]) {
        // By their names xdotool holds Alt down with these.
        let known = |name| match name {
            "F1" => "67",
            "F10" => "76",
            "KP_Add" => "86",
            _ => name,
        };
        let keys: Vec<_> =
            keys.iter().map(|key| key.split('+').map(known).collect::<Vec<_>>().join("+")).collect();
        let words = ["key", "--delay", "20"].into_iter().chain(keys.iter().map(String::as_str));
        self.xdotool(&words.collect::<Vec<_>>()).await;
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
    pub async fn choose(&self, path: &Path) {
        let dialog: gtk::FileChooserDialog = self.dialog(FILES).await;
        dialog.set_filename(path);
        self.becomes("the dialog has the file", Some(path.to_owned()), async || dialog.filename()).await;
        dialog.response(ResponseType::Accept);
    }

    /// Fills in the Save As… dialog, and answers its question about a file that is there.
    pub async fn save_as(&self, name: Option<&str>, kind: usize, replace: Option<bool>) {
        let dialog: gtk::FileChooserDialog = self.dialog(FILES).await;
        self.becomes("the dialog is in the folder", Some(self.folder.clone()), async || {
            dialog.current_folder()
        })
        .await;
        if let Some(name) = name {
            // The name without its extension is selected.
            if name.contains('.') {
                self.press(&["ctrl+a"]).await;
            }
            self.write(name).await;
            // On a busy computer GTK goes back to its start between two letters, when it has read the folder, and
            // the last letters may still be on their way: the name has to stay for a while.
            let (mut stays, wanted) = (0, Path::new(name));
            for _ in 0..100 {
                pause(40).await;
                let typed = PathBuf::from(dialog.current_name().unwrap_or_default());
                if typed == wanted || !name.contains('.') && typed.file_stem() == Some(wanted.as_os_str()) {
                    stays += 1;
                } else {
                    stays = 0;
                    let end = wanted.extension().or(typed.extension()).unwrap_or("wn".as_ref());
                    let whole = wanted.with_extension(end);
                    dialog.set_current_name(&whole.to_string_lossy());
                }
                if stays == 10 {
                    break;
                }
            }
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
        types.set_active_id(Some(&kind.to_string()));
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

    /// A dialog for files opens, with that title, or goes.
    pub async fn file_dialog(&self, title: Option<&str>) {
        self.becomes("a dialog for files", title.map(str::to_owned), async || {
            let dialog = open_dialog(FILES)?.downcast::<gtk::Window>().ok()?;
            dialog.title().map(String::from)
        })
        .await;
    }

    /// Answers the question that the program asks without its page, once it is there, and looks at how the
    /// text below it begins.
    pub async fn decide(&self, yes: bool, more: &str) {
        let question: gtk::MessageDialog = self.dialog("GtkMessageDialog").await;
        let text = question.secondary_text().unwrap_or_default();
        self.expect(text.starts_with(more), &text);
        self.picture("no-answer").await;
        question.response(if yes { ResponseType::Accept } else { ResponseType::Cancel });
        self.becomes("the question is gone", true, async || open_dialog("GtkMessageDialog").is_none()).await;
    }

    /// Closes a window as its title bar does.
    pub fn close(&self, window: &Window) {
        window.gtk.close();
    }

    pub async fn resize(&self, window: &Window, width: i32, height: i32) {
        window.gtk.resize(width, height);
        self.becomes("a small window", (width, height), async || window.gtk.size()).await;
    }

    /// Ends the page of a window as a fault in it would.
    pub fn end_page(&self, window: &Window) {
        window.web.terminate_web_process();
    }

    /// Another program copies a text.
    pub fn copied_elsewhere(&self, text: &str) {
        gtk::Clipboard::get(&gdk::SELECTION_CLIPBOARD).set_text(text);
    }

    /// The same with RTF, which has a zero behind it.
    pub fn rich_elsewhere(&self, rtf: &'static [u8], text: &'static str) {
        let targets = [("text/rtf", 0), ("UTF8_STRING", 1)]
            .map(|(name, n)| gtk::TargetEntry::new(name, gtk::TargetFlags::empty(), n));
        gtk::Clipboard::get(&gdk::SELECTION_CLIPBOARD).set_with_data(&targets, move |_, data, what| {
            if what == 0 {
                data.set(&data.target(), 8, &[rtf, b"\0"].concat());
            } else {
                data.set_text(text);
            }
        });
    }

    /// Files, as a program that shows the computer's files does it: with a text that says where they are.
    pub fn files_elsewhere(&self, files: &[&Path]) {
        let uris: Vec<_> = files.iter().map(|file| glib::filename_to_uri(file, None).unwrap()).collect();
        let names: Vec<_> = files.iter().map(|file| file.display().to_string()).collect();
        let targets = [("text/uri-list", 0), ("UTF8_STRING", 1)]
            .map(|(name, n)| gtk::TargetEntry::new(name, gtk::TargetFlags::empty(), n));
        gtk::Clipboard::get(&gdk::SELECTION_CLIPBOARD).set_with_data(&targets, move |_, data, what| {
            if what == 0 {
                data.set_uris(&uris.iter().map(|uri| uri.as_str()).collect::<Vec<_>>());
            } else {
                data.set_text(&names.join("\n"));
            }
        });
    }

    /// The picture that other programs find there, as a PNG file.
    pub async fn copied_picture(&self) -> Option<Vec<u8>> {
        clipboard::contents("image/png", |data| Some(data.data())).await
    }

    /// The RTF that other programs find on the clipboard.
    pub async fn rtf(&self) -> String {
        let rtf = clipboard::contents("text/rtf", |data| String::from_utf8(data.data()).ok());
        rtf.await.unwrap_or_default()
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
        self.permissions(&window).await;
        self.windows_and_clipboard(&window).await;
        self.keys(&window).await;
        self.touchpad(&window).await;
        self.read_aloud(&window).await;
        self.rich_text(&window).await;
        self.mac_write(&window).await;
        self.word(&window).await;
        self.out_of_a_letter(&window).await;
        // In a Flatpak the dialog is the desktop's, which is not the program's to answer.
        self.app.system.printing.unasked.set(Path::new("/.flatpak-info").exists());
        self.printing(&window).await;
        self.real_text().await;
        self.preview(&window).await;
        self.habits(&window).await;
        self.arranging(&window).await;
        self.places(&window).await;
        self.first_look(&window).await;
        self.appearance(&window).await;
        self.typing_down(&window).await;
        self.in_dutch(&window).await;
        self.merging(&window).await;
        self.guide(&window).await;
        self.outside(&window, "No such file or directory").await;
        self.closing(window).await;
        self.recovering().await;
        self.held_up().await;
        self.updated().await;
    }

    /// A page that does not come up, as the program that shows it stands still.
    async fn held_up(&self) {
        let letter = self.folder.join("letter.wn");
        self.expect(self.app.show_path(letter).is_ok(), "the letter once more");
        let first = self.newest(1).await;
        // In a Flatpak they are not the program's own.
        if !Path::new("/.flatpak-info").exists() {
            let before: Vec<_> = helpers("WebKitWebProces").collect();
            self.app.show(None);
            let start = Instant::now();
            let new = loop {
                if let Some(new) = helpers("WebKitWebProces").find(|helper| !before.contains(helper)) {
                    break new;
                }
                assert!(start.elapsed() < PATIENCE, "WRONG something shows the page");
                pause(1).await;
            };
            let _still = Still::new(&new);
            self.decide(false, "There is no document in it yet.").await;
            // Who waits is asked once more.
            self.decide(true, "There is no document in it yet.").await;
        }
        self.windows(1).await;
        self.front(&first).await;
    }

    /// The computer has put another WebKitGTK in the place of the one that runs. No window opens after this.
    async fn updated(&self) {
        let parts = fs::read_to_string("/proc/self/maps").unwrap_or_default();
        let engine = parts
            .lines()
            .find_map(|part| Some(&part[part.find('/')?..]).filter(|file| file.contains("/libwebkit2gtk-")));
        let engine = PathBuf::from(engine.expect("WebKitGTK"));
        self.expect(!super::is_outdated(), &format!("WebKitGTK is what it was: {}", engine.display()));
        // Where desktop/test.sh has made a copy of it.
        let another = engine.with_extension("new");
        if fs::copy(&engine, &another).is_err() {
            return;
        }
        fs::rename(&another, &engine).unwrap();
        let first = self.windows(1).await.remove(0);
        self.press(&["ctrl+n"]).await;
        self.message("WriteThen cannot open another window now.").await;
        self.windows(1).await;
        let files = ["one", "two"].map(|name| self.folder.join(name).with_extension("wn"));
        for file in &files {
            fs::copy(self.folder.join("letter.wn"), file).unwrap();
        }
        let [one, two] = files;
        self.app.start([Ok(one), Ok(self.folder.join("letter.wn")), Ok(two)]);
        self.message("Not opened: “one.wn”, “two.wn”.").await;
        self.windows(1).await;
        // The window that is open goes on.
        self.front(&first).await;
        self.write("Still here. ").await;
        self.press(&["ctrl+s"]).await;
        self.page(&first, "saved", "writethen.session.call('changed')", json!(0)).await;
        self.write("Not saved. ").await;
        let home = self.folder.join("kept");
        self.becomes("a copy", 1, async || copies(&home).len()).await;
        self.end_page(&first);
        let question: gtk::MessageDialog = self.dialog("GtkMessageDialog").await;
        let text = question.secondary_text().unwrap_or_default();
        self.expect(text.ends_with(" opens again when WriteThen is started again."), &text);
        question.response(ResponseType::Accept);
        self.windows(0).await;
        self.expect(copies(&home).len() == 1, "the copy is there for the next start");
    }

    /// The program tells something without its page. OK takes that away.
    async fn message(&self, what: &str) {
        let message: gtk::MessageDialog = self.dialog("GtkMessageDialog").await;
        let text = message.text().unwrap_or_default();
        self.expect(text == what, &text);
        self.picture("told").await;
        self.press(&["Return"]).await;
        self.becomes("the message is gone", true, async || open_dialog("GtkMessageDialog").is_none()).await;
    }

    /// Permissions stay, and are respected.
    async fn permissions(&self, window: &Window) {
        let file = self.folder.join("letter.wn");
        let mode = |path: &Path, mode| fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
        mode(&file, 0o640);
        self.write(" More.").await;
        self.press(&["ctrl+s"]).await;
        self.page(window, "saved once more", "writethen.session.call('changed')", json!(0)).await;
        self.expect(fs::metadata(&file).unwrap().mode() & 0o777 == 0o640, "the permissions are the same");
        // The superuser may write everywhere.
        mode(&self.folder, 0o500);
        let probe = self.folder.join("probe");
        let refuses = fs::write(&probe, "").is_err();
        mode(&self.folder, 0o700);
        let _ = fs::remove_file(probe);
        if refuses {
            let forbid = |now| mode(&self.folder, if now { 0o500 } else { 0o700 });
            self.refused(window, "Permission denied", forbid).await;
        }
    }

    /// The keys that WebKitGTK and GTK have in their own way.
    async fn keys(&self, first: &Window) {
        self.press(&["ctrl+n"]).await;
        let window = self.newest(2).await;
        let dialog = "document.querySelector('#dialog[open]')?.ariaLabel ?? null";
        self.press(&["ctrl+shift+u"]).await;
        self.page(&window, "Shift+Ctrl+U is Page Setup, not GTK's", dialog, json!("Page Setup")).await;
        self.press(&["Escape", "ctrl+shift+t"]).await;
        self.page(&window, "a table", dialog, json!("Insert Table")).await;
        self.button(&window, "OK").await;
        self.page(&window, "is there", dialog, json!(null)).await;
        let place = "writethen.session.json('reading_json').place";
        self.write("a").await;
        self.page(&window, "its first cell", place, json!("Table, row 1, column 1")).await;
        self.press(&["Tab"]).await;
        self.page(&window, "Tab goes on", place, json!("Table, row 1, column 2")).await;
        self.press(&["shift+Tab"]).await;
        self.page(&window, "Shift+Tab goes back", place, json!("Table, row 1, column 1")).await;
        // What sets the keyboard is not in a Flatpak.
        if std::env::var_os("WAYLAND_DISPLAY").is_none() && !Path::new("/.flatpak-info").exists() {
            let keyboard = async |words: &[&str]| {
                let told = command(&words.iter().map(OsStr::new).collect::<Vec<_>>()).await;
                self.expect(told.is_ok(), &format!("another keyboard: {told:?}"));
            };
            keyboard(&["setxkbmap", "ru"]).await;
            // The key of the B, which has another letter there.
            self.press(&["ctrl+56"]).await;
            let style = "writethen.session.json('format_json').style";
            self.page(&window, "Ctrl+B on a Russian keyboard", style, json!(1)).await;
            keyboard(&["setxkbmap", "us", "-variant", "altgr-intl"]).await;
        }
        self.press(&["ctrl+w"]).await;
        self.answer(&window, "Do you want to save the changes to “Untitled”?", "Don’t Save").await;
        self.windows(1).await;
        self.front(first).await;
    }

    /// Two fingers on a touchpad, which go `apart` as many times as far from each other. No tool plays them.
    fn pinch(&self, window: &Window, apart: f64) {
        let inside = window.web.window().expect("a window on the screen");
        let pointer = inside.display().default_seat().and_then(|seat| seat.pointer()).expect("a pointer");
        let begins = (gdk::ffi::GDK_TOUCHPAD_GESTURE_PHASE_BEGIN, 1.);
        let goes = (gdk::ffi::GDK_TOUCHPAD_GESTURE_PHASE_UPDATE, apart.sqrt());
        let gone = (gdk::ffi::GDK_TOUCHPAD_GESTURE_PHASE_UPDATE, apart);
        // As a Wayland desktop ends it.
        let ends = (gdk::ffi::GDK_TOUCHPAD_GESTURE_PHASE_END, 1.);
        for (phase, scale) in [begins, goes, gone, ends] {
            // SAFETY: an event of this kind has these fields, and the window that goes with it.
            unsafe {
                let event = gdk::ffi::gdk_event_new(gdk::ffi::GDK_TOUCHPAD_PINCH);
                let pinch = &mut *event.cast::<gdk::ffi::GdkEventTouchpadPinch>();
                pinch.window = inside.to_glib_full();
                (pinch.phase, pinch.n_fingers, pinch.scale) = (phase as i8, 2, scale);
                (pinch.x, pinch.y) = (400., 400.);
                gdk::ffi::gdk_event_set_device(event, pointer.to_glib_none().0);
                gtk::ffi::gtk_main_do_event(event);
                gdk::ffi::gdk_event_free(event);
            }
        }
    }

    /// They zoom the pages, and the menus stay as they are.
    async fn touchpad(&self, window: &Window) {
        let sizes = "[Math.round(writethen.pages.zoom * 100), visualViewport.scale]";
        self.pinch(window, 2.);
        self.page(window, "two fingers show the pages larger", sizes, json!([200, 1])).await;
        self.pinch(window, 0.5);
        self.page(window, "and smaller", sizes, json!([100, 1])).await;
    }

    /// What a screen reader is told beside what WebKitGTK tells it.
    async fn read_aloud(&self, first: &Window) {
        self.press(&["ctrl+n"]).await;
        let window = self.newest(2).await;
        let accessible = window.web.accessible().expect("something for a screen reader");
        // Where ATK has it.
        let tells = SignalId::lookup("announcement", accessible.type_()).is_some();
        let said = Rc::new(RefCell::new(String::new()));
        let heard = said.clone();
        let listening = tells.then(|| {
            accessible.connect_local("announcement", false, move |values| {
                *heard.borrow_mut() = values[1].get().expect("words");
                None
            })
        });
        let told = async |what: &str, words: &str| {
            if tells {
                self.becomes(what, words.to_owned(), async || said.borrow().clone()).await;
            }
        };
        self.write("One\ntwo").await;
        self.press(&["ctrl+b"]).await;
        told("how letters look is said", "Bold on").await;
        self.press(&["ctrl+shift+b"]).await;
        told("the page is said", "Page 2").await;
        let field = "document.activeElement.value";
        self.page(&window, "the field has that page", field, json!("")).await;
        self.press(&["Up"]).await;
        told("and the one before", "Page 1").await;
        let there = "document.activeElement.value.startsWith('One\\ntwo')";
        self.page(&window, "with its text", there, json!(true)).await;
        self.press(&["ctrl+shift+t"]).await;
        let dialog = "document.querySelector('#dialog[open]')?.ariaLabel ?? null";
        self.page(&window, "a table", dialog, json!("Insert Table")).await;
        self.press(&["Return"]).await;
        self.page(&window, "Return takes the format that has the keyboard", dialog, json!(null)).await;
        told("its first cell", "Table, row 1, column 1").await;
        self.write("a").await;
        self.press(&["Tab"]).await;
        told("the next one", "Table, row 1, column 2").await;
        self.press(&["ctrl+e"]).await;
        told("a panel that opens", "Check Spelling").await;
        if let Some(listening) = listening {
            accessible.disconnect(listening);
        }
        self.press(&["ctrl+w"]).await;
        self.answer(&window, "Do you want to save the changes to “Untitled”?", "Don’t Save").await;
        self.windows(1).await;
        self.front(first).await;
    }

    /// Drags files with the mouse from a window of another program, as far as WriteThen can tell.
    pub async fn drag(&self, onto: &Window, files: &[&Path]) {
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

    /// Prints to a file, all pages or some of them.
    pub async fn printed(&self, window: &Rc<Window>, name: &str, pages: Pages) -> Printed {
        let file = self.folder.join(name).with_extension("pdf");
        let into = gtk::PrintSettings::new();
        into.set_printer("Print to File");
        into.set(gtk::PRINT_SETTINGS_OUTPUT_URI, Some(&glib::filename_to_uri(&file, None).unwrap()));
        match pages {
            Pages::All => {}
            Pages::From(first, last) => {
                into.set_print_pages(gtk::PrintPages::Ranges);
                into.set_page_ranges(&[gtk::PageRange::new(first as i32 - 1, last as i32 - 1)]);
            }
            Pages::OddBackwards => {
                into.set_page_set(gtk::PageSet::Odd);
                into.set_reverse(true);
            }
        }
        *self.app.system.printing.settings.borrow_mut() = Some(into);
        self.front(window).await;
        self.press(&["ctrl+p"]).await;
        if !self.app.system.printing.unasked.get() {
            let dialog: gtk::Dialog = self.dialog("GtkPrintUnixDialog").await;
            self.picture(&format!("print-{name}")).await;
            window.ask_to_close();
            pause(300).await;
            self.windows(1).await;
            dialog.response(ResponseType::Ok);
            self.becomes("the printer alone is known for the next document", true, async || {
                let known = self.app.system.printing.settings.borrow().clone();
                known.is_some_and(|known| {
                    known.printer().is_some_and(|name| name == "Print to File")
                        && [gtk::PRINT_SETTINGS_OUTPUT_URI, gtk::PRINT_SETTINGS_PAGE_RANGES]
                            .iter()
                            .chain(&[gtk::PRINT_SETTINGS_PAGE_SET, gtk::PRINT_SETTINGS_REVERSE])
                            .all(|key| !known.has_key(key))
                })
            })
            .await;
        }
        self.becomes("a PDF file", true, async || {
            fs::read(&file).is_ok_and(|pdf| pdf.trim_ascii_end().ends_with(b"%%EOF"))
        })
        .await;
        let told = command(&["pdfinfo".as_ref(), file.as_ref()]).await.unwrap_or_else(|message| message);
        let of = |what: &str| told.lines().find_map(|line| line.strip_prefix(what)).unwrap_or_default();
        let mut numbers = of("Page size:").split(' ').filter_map(|part| part.parse::<f64>().ok());
        let mut number = || numbers.next().unwrap_or_default();
        let (size, drawn) = ((number(), number()), file.with_extension(""));
        // Four dots for each that is wanted: letters of some fonts begin at whole dots.
        let words = [
            "pdftoppm".as_ref(),
            "-singlefile".as_ref(),
            "-r".as_ref(),
            "288".as_ref(),
            "-png".as_ref(),
            file.as_os_str(),
            drawn.as_os_str(),
        ];
        command(&words).await.expect("a picture of the page");
        let page = gdk_pixbuf::Pixbuf::from_file(drawn.with_extension("png")).expect("the page");
        let (bytes, row, each) =
            (page.read_pixel_bytes(), page.rowstride() as usize, page.n_channels() as usize);
        let (width, height) = (page.width() as usize / 4, page.height() as usize / 4);
        let light = (0..width * height).map(|n| {
            let dot = |k: usize| (n / width * 4 + k / 4) * row + (n % width * 4 + k % 4) * each;
            ((0..16).map(|k| u32::from(bytes[dot(k)])).sum::<u32>() / 16) as u8
        });
        let first = Sheet { width, light: light.collect() };
        Printed { pages: of("Pages:").trim().parse().unwrap_or_default(), size, first }
    }

    /// The files that `printing` left have text and no picture of it, but for the page with a picture that
    /// SVG might show otherwise (web/page/paper.js).
    async fn real_text(&self) {
        use webkit2gtk::ffi::{webkit_get_major_version, webkit_get_minor_version};
        // SAFETY: they only tell the version.
        let (major, minor) = unsafe { (webkit_get_major_version(), webkit_get_minor_version()) };
        for (name, wanted) in [("letter", "Dear reader,"), ("a4", "Three"), ("bars", "||||"), ("words", "")] {
            let file = self.folder.join(format!("{name}-printed.pdf"));
            let text = command(&["pdftotext".as_ref(), file.as_ref(), "-".as_ref()]).await;
            let text = text.unwrap_or_else(|message| message);
            let right = if wanted.is_empty() { text.trim().is_empty() } else { text.contains(wanted) };
            let begins: String = text.chars().take(40).collect();
            self.expect(
                right,
                &format!("WebKitGTK {major}.{minor} prints {name} with {wanted:?}: {begins:?}"),
            );
        }
    }

    /// Puts a file into the document, where its insertion point is.
    pub async fn put_in(&self, window: &Rc<Window>, file: &Path) {
        self.drag(window, &[file]).await;
    }

    /// Starts the program itself, types in its window until it has a copy, and kills it.
    pub async fn kill(&self, home: &Path, file: &Path) {
        let launcher = gio::SubprocessLauncher::new(gio::SubprocessFlags::NONE);
        for kind in ["config", "data", "state"] {
            launcher.setenv(format!("XDG_{}_HOME", kind.to_uppercase()), home.join(kind), true);
        }
        Kept::within(home);
        let program = std::env::current_exe().expect("this program");
        let child = launcher.spawn(&[program.as_os_str(), file.as_os_str()]).expect("the program again");
        let is_wayland = std::env::var_os("WAYLAND_DISPLAY").is_some();
        let start = Instant::now();
        // Its window cannot be asked anything: what is typed before it is there is lost.
        while copies(home).is_empty() && start.elapsed() < PATIENCE {
            // On a busy computer its window can be there before the document, and then an x is typed in none. Under
            // Wayland nobody can be asked for the names of windows.
            let its = ["xdotool".as_ref(), "search".as_ref(), "--name".as_ref(), file.file_name().unwrap()];
            if !is_wayland && command(&its).await.is_err() {
                pause(200).await;
                continue;
            }
            // What it says of a document of Word goes first.
            if file.extension().is_some_and(|end| end == "docx") {
                self.press(&["Return"]).await;
            }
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
}
