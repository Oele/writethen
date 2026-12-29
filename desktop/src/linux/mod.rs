//! What Linux gives the program, by GTK 3 and WebKitGTK. windows/mod.rs has the same names for Windows,
//! and all that is the same in both is outside these two folders.

use std::cell::{Cell, RefCell};
use std::env;
use std::fs;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::rc::Rc;
use std::sync::LazyLock;
use std::time::Duration;

use gtk::gdk::ModifierType;
use gtk::glib::subclass::SignalId;
use gtk::prelude::*;
use gtk::{gdk, gio, glib};
use javascriptcore::ValueExt;
use serde_json::Value;
use soup::{MessageHeaders, MessageHeadersType};
use webkit2gtk::{
    HardwareAccelerationPolicy, HitTestResultExt, NavigationPolicyDecision, NavigationPolicyDecisionExt,
    PolicyDecisionExt, PolicyDecisionType, SecurityManagerExt, SettingsExt, URIRequestExt, URISchemeRequest,
    URISchemeRequestExt, URISchemeResponse, URISchemeResponseExt, UserContentInjectedFrames,
    UserContentManager, UserContentManagerExt, UserScript, UserScriptInjectionTime, WebContext,
    WebContextExt, WebView, WebViewExt,
};
use writethen_core::view::Rect;

use crate::kept::Kept;
use crate::page::{self, Response};
use crate::places::{Place, Screen};
use crate::window::{App, Window};
use crate::words::{CHOSEN, COMPUTERS, say};

pub mod clipboard;
pub mod dialogs;
pub mod disk;
mod portal;
mod print;
mod selftest;

use print::Printing;
pub use print::print;
pub use selftest::run as selftest;

const ID: &str = "org.writethen.WriteThen";
/// WebKitGTK tells a screen reader nothing of what changes in an element with role=status or aria-live, nor what
/// has the keyboard when the window gets it back. The page does that itself (web/page/reader.js).
pub const MUTE: bool = true;
/// How long a page may take to come up, also on a computer that is slow or busy.
pub const COMES: Duration = Duration::from_secs(15);
/// So high is what the desktop puts above a window at most, with its title: a size here is that of the rest.
pub const TITLE: i32 = 40;
/// An option of WebKitGTK's JavaScript engine.
const ENGINE: (&str, &str) = ("JSC_useConcurrentJIT", "0");

/// Whether the system has put another WebKitGTK in the place of the one that this program runs on, as its updates do.
/// The windows that are open go on, but the page of a new one would be shown by a program of the new WebKitGTK,
/// which does not understand the old one: it stays empty.
pub fn is_outdated() -> bool {
    fs::read_to_string("/proc/self/maps").is_ok_and(|parts| lacks_engine(&parts))
}

/// Linux says of a file that is in use when its place is no longer its own.
fn lacks_engine(parts: &str) -> bool {
    let engine = ["/libwebkit2gtk-", "/libjavascriptcoregtk-"];
    let gone = parts.lines().filter_map(|part| part.strip_suffix(" (deleted)"));
    gone.into_iter().any(|part| engine.iter().any(|name| part.contains(name)))
}

#[cfg(test)]
#[test]
fn another_engine() {
    let part = |file: &str| format!("7f0a4e600000-7f0a4e7f2000 r-xp 00000000 08:02 1835 {file}\n");
    let (web, script) =
        ("/usr/lib/libwebkit2gtk-4.1.so.0.19.3", "/usr/lib/libjavascriptcoregtk-4.1.so.0.9.8");
    let other = part("/usr/lib/libgtk-3.so.0.2409.32 (deleted)");
    assert!(!lacks_engine(&[part(web), part(script), other].concat()));
    assert!(lacks_engine(&[part(web), part(&format!("{script} (deleted)"))].concat()));
    assert!(lacks_engine(&[part(&format!("{web} (deleted)")), part(script)].concat()));
}

/// Whether something reads the screen aloud. Not every desktop says so here, and WebKitGTK is slow with much text.
pub fn is_read() -> bool {
    false
}

/// The region that the system has its paper and measures of, by two letters, or nothing.
pub fn region() -> String {
    let set = |name: &&str| env::var(name).ok().filter(|value| !value.is_empty());
    region_of(&["LC_ALL", "LC_PAPER", "LANG"].iter().find_map(set).unwrap_or_default())
}

/// That of a locale, as "NL" of "nl_NL.UTF-8".
fn region_of(locale: &str) -> String {
    let region = locale
        .split(['.', '@'])
        .next()
        .and_then(|name| name.split_once('_'))
        .map_or("", |(_, region)| region);
    region.to_owned()
}

#[cfg(test)]
#[test]
fn regions() {
    let locales = ["nl_NL.UTF-8", "en_US", "de_CH@euro", "C.UTF-8", "en", ""];
    assert_eq!(locales.map(region_of), ["NL", "US", "CH", "", "", ""]);
}

/// What is to be done before anything else.
pub fn prepare() {
    // In WebKitGTK 2.50 compiled WebAssembly keeps values below its stack, where a signal to the thread
    // writes over them, and the engine sends one whenever another thread has compiled something. So in
    // one of 200 pages the core stopped, or gave something else, in the time that somebody types a few
    // lines. With this the page waits for the compiler and there are no such signals; it is not slower.
    // The processes that show the pages read it.
    // SAFETY: there are no other threads yet.
    unsafe { env::set_var(ENGINE.0, ENGINE.1) };
}

/// One program for all documents: started again, it hands the files to the one that runs.
pub fn run(_: Vec<PathBuf>) -> ExitCode {
    speak_with(Kept::new().get(CHOSEN));
    glib::set_application_name("WriteThen");
    glib::set_prgname(Some(ID));
    let gtk = gtk::Application::new(Some(ID), gio::ApplicationFlags::HANDLES_OPEN);
    let app: Rc<std::cell::OnceCell<Rc<App>>> = Rc::default();
    let started = app.clone();
    gtk.connect_startup(move |gtk| {
        gtk::Window::set_default_icon_name(ID);
        let _ = started.set(App::new(Program::new(gtk), Kept::new(), false));
    });
    let activated = app.clone();
    gtk.connect_activate(move |_| {
        activated.get().expect("the program has started").start([]);
    });
    gtk.connect_open(move |_, files, _| {
        let app = app.get().expect("the program has started");
        let files = files
            .iter()
            .map(|file| file.path().ok_or_else(|| format!("“{}” is not on this computer.", file.uri())));
        for message in app.start(files) {
            let stay = stay();
            spawn(async move {
                dialogs::tell(None, &message, "").await;
                drop(stay);
            });
        }
    });
    ExitCode::from(gtk.run().get())
}

/// Until this is dropped the program goes on without a window, which would end it.
pub fn stay() -> impl Sized {
    gio::Application::default().map(|gtk| gtk.hold())
}

pub fn spawn(future: impl Future<Output = ()> + 'static) {
    glib::spawn_future_local(future);
}

pub async fn pause(time: Duration) {
    glib::timeout_future(time).await;
}

/// What comes of it, or nothing if that takes longer.
pub async fn within<T>(time: Duration, future: impl Future<Output = T>) -> Option<T> {
    glib::future_with_timeout(time, future).await.ok()
}

/// Does what waits for the disk where it holds up no window.
pub async fn aside<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    gio::spawn_blocking(work).await.ok()
}

/// The user's languages, the first one first.
pub fn languages() -> Vec<String> {
    glib::language_names().iter().map(|code| code.to_string()).collect()
}

/// Has GTK speak the language chosen as well, in its own dialogs. Once they have been shown in another they go on in
/// that until WriteThen is started again.
fn speak_with(chosen: Option<String>) {
    // They are asked before the change, which would be one to them.
    LazyLock::force(&COMPUTERS);
    if let Some(chosen) = chosen {
        // SAFETY: there are no other threads yet.
        unsafe { env::set_var("LANGUAGE", chosen) };
    }
}

/// The folders for preferences, for data, for what the program notes for itself, as the XDG Base Directory
/// Specification has them, and for the copies of what is not saved.
pub fn folders() -> [PathBuf; 4] {
    let state = env::var_os("XDG_STATE_HOME").map(PathBuf::from).filter(|folder| folder.is_absolute());
    let state = state.unwrap_or_else(|| home().join(".local/state"));
    arranged([glib::user_config_dir(), glib::user_data_dir(), state])
}

/// The same where a folder stands for all that the user has, as in a self-test.
pub fn folders_of(home: &Path) -> [PathBuf; 4] {
    arranged(["config", "data", "state"].map(|kind| home.join(kind)))
}

fn arranged(folders: [PathBuf; 3]) -> [PathBuf; 4] {
    let [config, data, state] = folders.map(|folder| folder.join("writethen"));
    let unsaved = state.join("unsaved");
    [config, data, state, unsaved]
}

pub fn documents() -> Option<PathBuf> {
    glib::user_special_dir(glib::UserDirectory::Documents)
}

pub fn home() -> PathBuf {
    glib::home_dir()
}

/// The folders where programs alone keep files.
pub fn of_programs() -> [PathBuf; 5] {
    let home = home();
    [env::temp_dir(), "/tmp".into(), "/var/tmp".into(), home.join(".cache"), home.join(".var/app")]
}

/// A file as an address, `file://…`, and back.
pub fn address(path: &Path) -> Option<String> {
    Some(glib::filename_to_uri(path, None).ok()?.into())
}

pub fn path(address: &str) -> Option<PathBuf> {
    Some(glib::filename_from_uri(address).ok()?.0)
}

/// Where a file really is, as the program may see it elsewhere.
pub use portal::real;

/// What a file is, as a MIME type.
pub fn kind(path: &Path) -> Option<String> {
    let (kind, _) = gio::content_type_guess(Some(path), None);
    gio::content_type_get_mime_type(&kind).map(Into::into)
}

/// Puts a document in the desktop's list of recent files.
pub fn was_opened(path: &Path) {
    if !portal::needed()
        && let (Some(uri), Some(recent)) = (address(path), gtk::RecentManager::default())
    {
        recent.add_item(&uri);
    }
}

/// The time of the day, of a time since 1970.
pub fn clock(time: Duration) -> Option<String> {
    let time = glib::DateTime::from_unix_local(time.as_secs() as i64).ok()?;
    Some(time.format("%H:%M").ok()?.into())
}

/// What all windows have of the system.
pub struct Program {
    gtk: gtk::Application,
    web: WebContext,
    printing: Printing,
    /// What was last dragged over a window from another program.
    dragged: RefCell<Vec<PathBuf>>,
    /// The desktop knows that it is not to log out just now, by this number.
    held: Cell<Option<u32>>,
}

impl Program {
    fn new(gtk: &gtk::Application) -> Self {
        even_letters();
        Self {
            gtk: gtk.clone(),
            // It keeps nothing on the disk: that is for `Kept`.
            web: WebContext::new_ephemeral(),
            printing: Printing::default(),
            dragged: RefCell::default(),
            held: Cell::default(),
        }
    }

    /// The same for another program that is tried out in this one.
    pub fn again(&self) -> Self {
        Self::new(&self.gtk)
    }

    /// From now on the pages get their answers.
    pub fn connect(app: &Rc<App>) {
        let web = &app.system.web;
        if let Some(security) = web.security_manager() {
            security.register_uri_scheme_as_secure(page::SCHEME);
        }
        let this = Rc::downgrade(app);
        web.register_uri_scheme(page::SCHEME, move |request| {
            if let Some(app) = this.upgrade() {
                serve(&app, request.clone());
            }
        });
    }

    /// The part of the screen that windows have.
    pub fn room(&self) -> Option<(i32, i32)> {
        let display = gdk::Display::default()?;
        let room = display.primary_monitor().or_else(|| display.monitor(0))?.workarea();
        Some((room.width(), room.height()))
    }

    /// The same of every screen.
    pub fn screens(&self) -> Vec<Screen> {
        let Some(display) = gdk::Display::default() else { return Vec::new() };
        let monitors = (0..display.n_monitors()).filter_map(|number| display.monitor(number));
        monitors.map(|monitor| Screen { room: rect(monitor.workarea()), scale: 1. }).collect()
    }

    /// Whether a program may say where its windows are. Under Wayland nobody may but the desktop itself.
    pub fn places_windows(&self) -> bool {
        on_x11()
    }

    /// The windows from front to back, but for those that are minimized or on another workspace.
    pub fn stacked(&self, windows: Vec<Rc<Window>>) -> Vec<Rc<Window>> {
        let stack = gdk::Screen::default().map(|screen| screen.window_stack()).unwrap_or_default();
        let front = stack.last().and_then(workspace);
        let there = |shown: &gdk::Window| {
            !shown.state().contains(gdk::WindowState::ICONIFIED)
                && [front, Some(EVERYWHERE)].contains(&workspace(shown))
        };
        let own = |shown: &gdk::Window| {
            windows.iter().find(|window| window.gtk.window().as_ref() == Some(shown)).cloned()
        };
        stack.iter().rev().filter(|shown| there(shown)).filter_map(own).collect()
    }

    /// Asks the desktop not to log out while there is a window with changes, or no longer. GNOME and its
    /// relatives then say so to the user; Xfce does not look at it.
    pub fn hold(&self, changed: Option<&Window>) {
        match (changed, self.held.get()) {
            (Some(window), None) => {
                let why = say("A document has changes that are not saved.");
                let flag = gtk::ApplicationInhibitFlags::LOGOUT;
                self.held.set(Some(self.gtk.inhibit(Some(&window.gtk), flag, Some(&why))));
            }
            (None, Some(number)) => {
                self.held.set(None);
                // It is 0 where the desktop has nothing to ask.
                if number > 0 {
                    self.gtk.uninhibit(number);
                }
            }
            _ => {}
        }
    }

    pub async fn dragged(&self) -> Vec<PathBuf> {
        self.dragged.take()
    }
}

fn rect(at: gdk::Rectangle) -> Rect {
    let [x, y, width, height] = [at.x(), at.y(), at.width(), at.height()].map(f64::from);
    Rect { x, y, width, height }
}

/// What the workspace of a window is called that is on all of them.
const EVERYWHERE: u32 = !0;
/// The workspace a window is on.
fn workspace(window: &gdk::Window) -> Option<u32> {
    let name = gdk::Atom::intern("_NET_WM_DESKTOP");
    let (_, _, number) = gdk::property_get(window, &name, &gdk::Atom::intern("CARDINAL"), 0, 4, 0)?;
    Some(u32::from_ne_bytes(number.get(..4)?.try_into().ok()?))
}

/// Answers the page: with a file of its own, or with what the program does for it.
fn serve(app: &Rc<App>, request: URISchemeRequest) {
    let uri = request.uri().unwrap_or_default();
    let path = uri.strip_prefix(page::HOME).unwrap_or("?");
    let Some(address) = path.strip_prefix("host/").map(str::to_owned) else {
        return respond(&request, Response::file(path));
    };
    let view = request.web_view();
    let window = app.windows().into_iter().find(|window| Some(&window.web) == view.as_ref());
    let (app, body) = (app.clone(), body(&request));
    spawn(async move { respond(&request, app.answer(window, &address, body).await) });
}

fn body(request: &URISchemeRequest) -> Vec<u8> {
    let mut bytes = Vec::new();
    if let Some(stream) = request.http_body() {
        let mut part = vec![0; 1 << 16];
        while let Ok(count @ 1..) = stream.read(&mut part[..], gio::Cancellable::NONE) {
            bytes.extend_from_slice(&part[..count]);
        }
    }
    bytes
}

fn respond(request: &URISchemeRequest, answer: Response) {
    let stream = gio::MemoryInputStream::from_bytes(&glib::Bytes::from(&*answer.bytes));
    let response = URISchemeResponse::new(&stream, answer.bytes.len() as i64);
    response.set_status(answer.status, None);
    // With headers of its own the page sees these alone, so the type is there twice.
    response.set_content_type(answer.kind);
    let headers = MessageHeaders::new(MessageHeadersType::Response);
    for (name, value) in answer.headers() {
        headers.append(name, value);
    }
    response.set_http_headers(headers);
    request.finish_with_response(&response);
}

/// Fitting letters to the dots of a coarse screen makes each a whole number of dots wide, so that
/// lines would break elsewhere on another screen, and printed letters stand unevenly.
fn even_letters() {
    if let Some(settings) = gtk::Settings::default() {
        settings.set_property("gtk-xft-hinting", 0);
        settings.set_property("gtk-xft-hintstyle", "hintnone");
    }
}

/// A page that draws text needs none of the browser's machinery for media and 3D; without the
/// graphics card it looks the same on every computer, also where the driver is no good.
fn settings() -> webkit2gtk::Settings {
    let settings = webkit2gtk::Settings::new();
    settings.set_hardware_acceleration_policy(HardwareAccelerationPolicy::Never);
    settings.set_enable_developer_extras(false);
    settings.set_enable_media(false);
    settings.set_enable_page_cache(false);
    settings.set_enable_webaudio(false);
    settings.set_enable_webgl(false);
    // What the page has to say to who works on it.
    settings.set_enable_write_console_messages_to_stdout(cfg!(debug_assertions));
    settings
}

/// Only there may a program say, or know, where its windows are.
fn on_x11() -> bool {
    gdk::Display::default().is_some_and(|display| display.backend().is_x11())
}

/// A window with the page in it.
pub struct Frame {
    pub gtk: gtk::ApplicationWindow,
    pub web: WebView,
    /// Its place while it was not maximized, which GTK does not tell afterwards.
    normal: Cell<Place>,
}

impl Frame {
    /// One that does not show yet. `script` runs before the page's own.
    pub fn new(app: &App, title: &str, place: Place, script: &str) -> Self {
        let gtk = gtk::ApplicationWindow::new(&app.system.gtk);
        // Each window waits for its own dialogs only.
        gtk::WindowGroup::new().add_window(&gtk);
        gtk.set_title(title);
        let scripts = UserContentManager::new();
        scripts.add_script(&UserScript::new(
            script,
            UserContentInjectedFrames::TopFrame,
            UserScriptInjectionTime::Start,
            &[],
            &[],
        ));
        let web = WebView::builder()
            .web_context(&app.system.web)
            .user_content_manager(&scripts)
            .settings(&settings())
            .build();
        gtk.add(&web);
        let frame = Self { gtk, web, normal: Cell::new(place) };
        frame.go(place);
        frame
    }

    /// Shows it, with the page.
    pub fn start(window: &Rc<Window>) {
        connect(window);
        window.web.load_uri(&window.home());
        window.gtk.show_all();
        if window.normal.get().maximized {
            window.gtk.maximize();
        }
        window.web.grab_focus();
    }

    /// Whether it has the keyboard.
    pub fn is_active(&self) -> bool {
        self.gtk.is_active()
    }

    /// Puts it in front.
    pub fn present(&self) {
        self.gtk.present();
    }

    pub fn title(&self) -> String {
        self.gtk.title().unwrap_or_default().into()
    }

    /// Puts it somewhere, as far as that is a program's to say.
    pub fn go(&self, place: Place) {
        self.normal.set(place);
        self.gtk.unmaximize();
        if let Some((x, y)) = place.at {
            self.gtk.move_(x, y);
        }
        self.gtk.resize(place.size.0, place.size.1);
        // One that comes up maximized under X11 would not know this place: it is made so when it shows.
        if place.maximized && (self.gtk.is_visible() || !on_x11()) {
            self.gtk.maximize();
        }
    }

    /// Where it is, or goes back to if it is maximized.
    pub fn place(&self) -> Place {
        if self.gtk.is_maximized() {
            return Place { maximized: true, ..self.normal.get() };
        }
        Place { at: on_x11().then(|| self.gtk.position()), size: self.gtk.size(), maximized: false }
    }

    /// It rests where it is. Only then is that a place to go back to: X11 tells where a window is before it
    /// tells that it is maximized.
    pub fn rests(&self) {
        self.normal.set(self.place());
    }

    /// All of it, with its title, in the dots of the screen.
    pub fn outline(&self) -> Rect {
        self.gtk
            .window()
            .map(|window| window.frame_extents())
            .map_or(Rect { x: 0., y: 0., width: 0., height: 0. }, rect)
    }

    pub fn title_height(&self) -> f64 {
        self.gtk.window().map_or(0., |window| f64::from(window.origin().2) - self.outline().y)
    }

    /// Lets it be maximized no more.
    pub async fn restore(&self) {
        self.gtk.unmaximize();
        // The desktop does it, and tells when it is done.
        for _ in 0..100 {
            if !self.gtk.is_maximized() {
                break;
            }
            pause(Duration::from_millis(10)).await;
        }
    }

    /// Gives it a place on the screen, title and all.
    pub fn put(&self, outline: Rect) {
        let Some((_, _, width, height)) = self.gtk.window().map(|window| window.geometry()) else { return };
        // Both are what the screen says now. GTK's own size may still be that of a window that was maximized.
        let frame = self.outline();
        self.gtk.move_(outline.x as i32, outline.y as i32);
        self.gtk.resize(
            (outline.width as i32 - (frame.width as i32 - width)).max(1),
            (outline.height as i32 - (frame.height as i32 - height)).max(1),
        );
    }

    /// Puts it behind another.
    pub fn go_behind(&self, other: &Window) {
        if let (Some(own), Some(other)) = (self.gtk.window(), other.gtk.window()) {
            own.restack(Some(&other), false);
        }
    }

    /// Takes it away. Nothing may go on with it after that.
    pub fn destroy(&self) {
        // SAFETY: as said above.
        unsafe { self.gtk.destroy() };
    }

    /// The names of the computer's fonts.
    pub fn fonts(&self) -> Vec<String> {
        self.gtk.pango_context().list_families().iter().map(|family| family.name().into()).collect()
    }

    /// Has a screen reader say something.
    pub fn say(&self, text: &str) {
        let Some(accessible) = self.web.accessible() else { return };
        // ATK has it since 2.46.
        if SignalId::lookup("announcement", accessible.type_()).is_some() {
            accessible.emit_by_name::<()>("announcement", &[&text]);
        }
    }

    /// Lets the page work out an expression, and waits for it if it is a promise: its value.
    pub async fn run(&self, script: &str) -> Result<Value, String> {
        let script = format!("return ({script});");
        let value = self.web.call_async_javascript_function_future(&script, None, None, None).await;
        let value = value.map_err(|error| error.to_string())?;
        Ok(value.to_json(0).and_then(|json| serde_json::from_str(&json).ok()).unwrap_or_default())
    }
}

/// What happens to a window goes to the document in it.
fn connect(window: &Rc<Window>) {
    let this = Rc::downgrade(window);
    window.gtk.connect_delete_event(move |_, _| {
        if let Some(window) = this.upgrade() {
            window.ask_to_close();
        }
        glib::Propagation::Stop
    });
    // GTK begins the number of a character with ⇧Ctrl+U before the page sees that. A program's own keys go first.
    let this = Rc::downgrade(window);
    window.gtk.connect_key_press_event(move |_, event| {
        let held =
            event.state() & (ModifierType::CONTROL_MASK | ModifierType::SHIFT_MASK | ModifierType::MOD1_MASK);
        let window = this.upgrade().filter(|window| {
            held == ModifierType::CONTROL_MASK | ModifierType::SHIFT_MASK
                && event.keyval().to_lower() == gdk::keys::constants::u
                && !window.guide
        });
        let Some(window) = window else { return glib::Propagation::Proceed };
        spawn(async move {
            let script = "document.activeElement.dispatchEvent(new KeyboardEvent('keydown', \
                { key: 'U', ctrlKey: true, shiftKey: true, bubbles: true, cancelable: true }))";
            drop(window.run(script).await);
        });
        glib::Propagation::Stop
    });
    // WebKitGTK shows all of the page larger by two fingers on a touchpad, and the menus are out of the window then. They
    // are for the document's pages: the page is told of them as Safari does it.
    let this = Rc::downgrade(window);
    window.web.connect_event(move |_, event| {
        let pinch = event.downcast_ref::<gdk::EventTouchpadPinch>();
        let Some((window, pinch)) = this.upgrade().filter(|window| !window.guide).zip(pinch) else {
            return glib::Propagation::Proceed;
        };
        let kind = match i32::from(pinch.as_ref().phase) {
            gdk::ffi::GDK_TOUCHPAD_GESTURE_PHASE_BEGIN => "gesturestart",
            gdk::ffi::GDK_TOUCHPAD_GESTURE_PHASE_UPDATE => "gesturechange",
            // How large it is has no meaning at the end.
            _ => return glib::Propagation::Stop,
        };
        // Where text is to be larger on the desktop, all of the page is.
        let ((x, y), width) = (pinch.position(), window.web.allocated_width());
        let script = format!(
            "(([x, y]) => document.elementFromPoint(x, y)?.dispatchEvent(Object.assign(new MouseEvent('{kind}', \
                {{ clientX: x, clientY: y, bubbles: true, cancelable: true }}), {{ scale: {} }})))\
                ([{x}, {y}].map((n) => n * innerWidth / {width}))",
            pinch.scale()
        );
        spawn(async move { drop(window.run(&script).await) });
        glib::Propagation::Stop
    });
    let this = Rc::downgrade(window);
    window.gtk.connect_configure_event(move |_, _| {
        this.upgrade().inspect(Window::moved);
        false
    });
    let gtk = window.gtk.downgrade();
    window.web.connect_title_notify(move |web| {
        if let (Some(gtk), Some(title)) = (gtk.upgrade(), web.title().filter(|title| !title.is_empty())) {
            gtk.set_title(&title);
        }
    });
    let this = Rc::downgrade(window);
    window.web.connect_web_process_terminated(move |_, _| {
        if let Some(window) = this.upgrade() {
            spawn(window.page_is_gone());
        }
    });
    // The page is told of a drop, but not where the files are.
    let app = Rc::downgrade(&window.app);
    let keep = move |data: &gtk::SelectionData| {
        let files = data.uris().iter().filter_map(|uri| path(uri)).collect();
        app.upgrade().inspect(|app| *app.system.dragged.borrow_mut() = files);
    };
    // Neither the page's widget, which counts what it asked for, nor the window, which would finish
    // the drag: GTK lets it take the tabs of a notebook.
    let hidden = gtk::Invisible::new();
    let real = keep.clone();
    hidden.connect_drag_data_received(move |_, _, _, _, data, _, _| real(data));
    window.web.connect_drag_data_received(move |_, drag, _, _, data, _, time| {
        // It comes once for each form that WebKit asks for.
        if data.target().name() == "text/uri-list" {
            keep(data);
            if portal::needed() && drag.list_targets().iter().any(|one| one.name() == portal::DRAGGED) {
                hidden.drag_get_data(drag, &gdk::Atom::intern(portal::DRAGGED), time);
            }
        }
    });
    // Its own menu would load the page anew and lose the document; in a field it is of use.
    window.web.connect_context_menu(|_, _, _, at| !at.context_is_editable());
    let this = Rc::downgrade(window);
    window.web.connect_decide_policy(move |_, decision, kind| {
        let address = decision
            .downcast_ref::<NavigationPolicyDecision>()
            .and_then(|decision| decision.navigation_action()?.request()?.uri())
            .unwrap_or_default();
        let Some(window) = this.upgrade() else { return false };
        match kind {
            PolicyDecisionType::Response => return false,
            PolicyDecisionType::NavigationAction if window.may_go(&address) => decision.use_(),
            PolicyDecisionType::NewWindowAction => {
                window.browse(&address);
                decision.ignore();
            }
            _ => decision.ignore(),
        }
        true
    });
}

/// Opens an address in the user's browser.
pub fn browse(window: &Window, address: &str) -> Result<(), String> {
    gtk::show_uri_on_window(Some(&window.gtk), address, gtk::current_event_time())
        .map_err(|error| error.to_string())
}
