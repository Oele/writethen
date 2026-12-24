//! WriteThen for Linux: the web page in windows of its own, with what a page in a browser cannot do
//! well.

mod ask;
mod clipboard;
mod dialogs;
mod files;
mod kept;
mod page;
mod portal;
mod print;
mod recover;
mod selftest;
mod window;

use std::cell::OnceCell;
use std::path::PathBuf;
use std::rc::Rc;

use gtk::prelude::*;
use gtk::{gio, glib};

use kept::Kept;
use window::App;

const ID: &str = "org.writethen.WriteThen";
/// An option of WebKitGTK's JavaScript engine.
const ENGINE: (&str, &str) = ("JSC_useConcurrentJIT", "0");
const HELP: &str = "Usage: writethen [FILE]...
A word processor that aims to behave like WriteNow, for its documents, RTF and text files.

  --selftest FOLDER   tries the program out, with pictures and files in the folder
  --version           tells the version";

fn main() -> glib::ExitCode {
    // In WebKitGTK 2.50 compiled WebAssembly keeps values below its stack, where a signal to the thread
    // writes over them, and the engine sends one whenever another thread has compiled something. So in
    // one of 200 pages the core stopped, or gave something else, in the time that somebody types a few
    // lines. With this the page waits for the compiler and there are no such signals; it is not slower.
    // The processes that show the pages read it.
    // SAFETY: there are no other threads yet.
    unsafe { std::env::set_var(ENGINE.0, ENGINE.1) };
    let arguments: Vec<_> = std::env::args_os().skip(1).collect();
    match arguments.first().and_then(|first| first.to_str()) {
        Some("--help" | "-h") => println!("{HELP}"),
        Some("--version") => println!("WriteThen {}", version()),
        Some("--selftest") => {
            let Some(folder) = arguments.get(1) else {
                eprintln!("{HELP}");
                return glib::ExitCode::from(2);
            };
            return selftest::run(PathBuf::from(folder));
        }
        _ => return run(),
    }
    glib::ExitCode::SUCCESS
}

/// The number a build was given, and what the page says of itself.
fn version() -> String {
    let (page, _) = page::file("version.js").unwrap_or_default();
    let page = String::from_utf8_lossy(page);
    let told: Vec<_> = page.split('"').skip(1).step_by(2).collect();
    format!("{} ({})", option_env!("WRITETHEN_VERSION").unwrap_or(env!("CARGO_PKG_VERSION")), told.join(", "))
}

/// One program for all documents: started again, it hands the files to the one that runs.
fn run() -> glib::ExitCode {
    glib::set_application_name("WriteThen");
    glib::set_prgname(Some(ID));
    let gtk = gtk::Application::new(Some(ID), gio::ApplicationFlags::HANDLES_OPEN);
    let app: Rc<OnceCell<Rc<App>>> = Rc::default();
    let started = app.clone();
    gtk.connect_startup(move |gtk| {
        gtk::Window::set_default_icon_name(ID);
        let _ = started.set(App::new(gtk, Kept::new(), false));
    });
    let activated = app.clone();
    gtk.connect_activate(move |_| {
        let app = activated.get().expect("the program has started");
        if !app.bring_back() {
            app.show(None);
        }
    });
    gtk.connect_open(move |gtk, files, _| {
        let app = app.get().expect("the program has started");
        app.bring_back();
        for file in files {
            let shown = match file.path() {
                Some(path) => app.show_path(path),
                None => Err(format!("“{}” is not on this computer.", file.uri())),
            };
            if let Err(message) = shown {
                // Without a window the program would end before it is read.
                let hold = gtk.hold();
                glib::spawn_future_local(async move {
                    dialogs::tell(None, &message, "").await;
                    drop(hold);
                });
            }
        }
    });
    gtk.run()
}
