//! The self-test on Linux: xdotool types and clicks. desktop/test.sh starts it.

use std::cell::{Cell, RefCell};
use std::ffi::OsStr;
use std::fs;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::rc::Rc;
use std::time::Instant;

use gtk::prelude::*;
use gtk::{ResponseType, SelectionData, gdk, gdk_pixbuf, gio, glib};
use serde_json::json;
use webkit2gtk::WebViewExt;

use super::{Program, clipboard};
use crate::kept::Kept;
use crate::selftest::{PATIENCE, Sheet, Test, copies, pause};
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
            app: App::new(Program::new(gtk), Kept::within(folder.join("kept")), true),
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

    pub async fn press(&self, keys: &[&str]) {
        // By its name xdotool holds Alt down with it.
        let keys = keys.iter().map(|key| if *key == "F1" { "67" } else { key });
        let words: Vec<_> = ["key", "--delay", "20"].into_iter().chain(keys).collect();
        self.xdotool(&words).await;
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
        types.set_active(Some(kind as u32));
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

    /// Whether a dialog for files opens, or goes.
    pub async fn file_dialog(&self, open: bool) {
        self.becomes("a dialog for files", open, async || open_dialog(FILES).is_some()).await;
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
        self.rich_text(&window).await;
        self.mac_write(&window).await;
        self.printing(&window).await;
        self.appearance(&window).await;
        self.merging(&window).await;
        self.guide(&window).await;
        self.outside(&window, "No such file or directory").await;
        self.closing(window).await;
        self.recovering().await;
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

    /// Files dragged onto a window: a picture, and documents, one of them `file`.
    pub async fn dropping(&self, second: &Window, file: &Path) {
        let picture = self.picture("before-the-drop").await;
        self.drag(second, &[&picture]).await;
        let pictures = "writethen.view.lines.flatMap((l) => l.pieces).filter((p) => p.graphic).length";
        self.page(second, "a picture dropped on the window is in the text", pictures, json!(1)).await;
        self.drag(second, &[file, &self.folder.join("copy.wn")]).await;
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
        self.app.system.printing.unasked.set(Path::new("/.flatpak-info").exists());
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
        self.undone(window).await;
        self.picture_text(window).await;
        self.undone(window).await;
        self.fractional_widths(window).await;
        self.undone(window).await;
        self.preview(window).await;
    }

    /// The same, with the first page as it is seen.
    pub async fn on_paper(&self, window: &Rc<Window>, name: &str) -> Option<Sheet> {
        self.printed(window, name).await;
        let page = gdk_pixbuf::Pixbuf::from_file(self.folder.join(name).with_extension("png")).ok()?;
        let (bytes, row, each) =
            (page.read_pixel_bytes(), page.rowstride() as usize, page.n_channels() as usize);
        let width = page.width() as usize;
        let light = (0..width * page.height() as usize).map(|n| bytes[n / width * row + n % width * each]);
        Some(Sheet { width, light: light.collect() })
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
        let page = self.on_paper(window, "words-printed").await.expect("the page");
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
        self.becomes("a picture on the clipboard", true, async || {
            let targets = clipboard::contents("TARGETS", SelectionData::targets).await.unwrap_or_default();
            targets.iter().any(|target| target.name() == "image/png")
        })
        .await;
        let png = clipboard::contents("image/png", |data| Some(data.data())).await.unwrap_or_default();
        let file = self.folder.join("copied.png");
        fs::write(&file, &png).unwrap();
        let size = gdk_pixbuf::Pixbuf::from_file(&file).map(|image| (image.width(), image.height()));
        self.expect(size == Ok((640, 320)), &format!("copied as a PNG file: {size:?}"));
        // 288 pixels an inch, once: whatever the browser wrote of it itself would be before this.
        let about = |name: &[u8]| png.windows(4).filter(|part| part == &name).count();
        let inch = [11339_u32.to_be_bytes(), 11339_u32.to_be_bytes()].concat();
        self.expect(about(b"pHYs") == 1 && png[41..49] == inch, "that says how large it is");
        let targets = clipboard::contents("TARGETS", SelectionData::targets).await.unwrap_or_default();
        let text = targets.iter().any(|target| target.name() == "UTF8_STRING");
        let rtf = clipboard::contents("text/rtf", |data| String::from_utf8(data.data()).ok()).await;
        let rtf = rtf.unwrap_or_default();
        self.expect(
            !text && rtf.contains("\\pngblip") && rtf.contains("\\macpict"),
            "and in RTF, without text",
        );
        self.press(&["Right", "ctrl+v"]).await;
        let ids = "((ids) => ids.length === 2 && ids[0] === ids[1])(writethen.view.lines.flatMap((l) => l.pieces).filter((p) => p.graphic).map((p) => p.graphic.id))";
        self.page(window, "pasted it is the same picture", ids, json!(true)).await;
    }

    /// Starts the program itself, types in its window until it has a copy, and kills it.
    pub async fn kill(&self, home: &Path, file: &Path) {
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
}
