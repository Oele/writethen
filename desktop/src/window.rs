//! The program and its windows: each has the web page with a document in it, and answers what that
//! page asks.

use std::cell::{Cell, RefCell};
use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use gtk::prelude::*;
use gtk::{gdk, gio, glib};
use javascriptcore::ValueExt;
use serde_json::{Value, json};
use soup::{MessageHeaders, MessageHeadersType};
use webkit2gtk::{
    HardwareAccelerationPolicy, HitTestResultExt, NavigationPolicyDecision, NavigationPolicyDecisionExt,
    PolicyDecisionExt, PolicyDecisionType, SecurityManagerExt, SettingsExt, URIRequestExt, URISchemeRequest,
    URISchemeRequestExt, URISchemeResponse, URISchemeResponseExt, UserContentInjectedFrames,
    UserContentManager, UserContentManagerExt, UserScript, UserScriptInjectionTime, WebContext,
    WebContextExt, WebView, WebViewExt,
};

use crate::ask::{Answer, Ask, CHANGED, parse};
use crate::files::{Files, Stamp, beside, name, replace, why};
use crate::kept::{AT_START, Kept, WINDOW};
use crate::print::Printing;
use crate::recover::{About, Copies, Copy, Original};
use crate::{clipboard, dialogs, page, portal};

/// The program: what its windows share.
pub struct App {
    gtk: gtk::Application,
    web: WebContext,
    windows: RefCell<Vec<Rc<Window>>>,
    files: RefCell<Files>,
    pub kept: Kept,
    copies: Copies,
    /// The folder the last dialog was left in.
    folder: RefCell<Option<PathBuf>>,
    pub printing: Printing,
    /// What was last dragged over a window from another program.
    dragged: RefCell<Vec<PathBuf>>,
    /// It is trying itself out: the user's browser and list of recent files are left alone.
    trial: bool,
    /// The last link that was followed.
    pub visited: RefCell<Option<String>>,
    /// The desktop knows that it is not to log out just now, by this number.
    pub held: Cell<Option<u32>>,
}

/// The document's file, and how it was when it was read or written here.
struct Own {
    path: PathBuf,
    stamp: Option<Stamp>,
}

pub struct Window {
    app: Rc<App>,
    pub gtk: gtk::ApplicationWindow,
    pub web: WebView,
    /// What it was opened for.
    opened: Cell<Option<usize>>,
    own: RefCell<Option<Own>>,
    /// The copy that is kept of its document while that is not saved.
    copy: RefCell<Option<Arc<Copy>>>,
    /// It was opened for that copy, and nothing has changed since.
    back: Cell<bool>,
    /// The page is there: from now on nothing else may take its place.
    loaded: Cell<bool>,
    /// Pages are on their way to the printer.
    printing: Cell<bool>,
    /// The print dialog is open, which must not lose its window.
    pub print_dialog: Cell<bool>,
    changed: Cell<bool>,
    gone: Cell<bool>,
}

/// How long the page may take to hear that its window is to close.
const PATIENCE: Duration = Duration::from_secs(5);
const SIZE: (i32, i32) = (860, 1000);
/// Notes what goes wrong in the page, for the self-test.
const FAULTS: &str = "window.faults = []; addEventListener('error', (e) => faults.push(`${e.message} ${e.filename}:${e.lineno}`));
     addEventListener('unhandledrejection', (e) => faults.push(String(e.reason?.stack ?? e.reason)));";

impl App {
    pub fn new(gtk: &gtk::Application, kept: Kept, trial: bool) -> Rc<Self> {
        let app = Rc::new(Self {
            gtk: gtk.clone(),
            // It keeps nothing on the disk: that is for `Kept`.
            web: WebContext::new_ephemeral(),
            windows: RefCell::default(),
            files: RefCell::default(),
            copies: Copies::new(kept.unsaved()),
            kept,
            folder: RefCell::default(),
            printing: Printing::default(),
            dragged: RefCell::default(),
            trial,
            visited: RefCell::default(),
            held: Cell::default(),
        });
        even_letters();
        if let Some(security) = app.web.security_manager() {
            security.register_uri_scheme_as_secure(page::SCHEME);
        }
        let this = Rc::downgrade(&app);
        app.web.register_uri_scheme(page::SCHEME, move |request| {
            if let Some(app) = this.upgrade() {
                app.serve(request.clone());
            }
        });
        app
    }

    pub fn windows(&self) -> Vec<Rc<Window>> {
        self.windows.borrow().clone()
    }

    /// A window for a file, the one it is in already or a new one; without a file a new document.
    pub fn show(self: &Rc<Self>, file: Option<usize>) {
        let path = file.and_then(|file| self.files.borrow().path(file).map(Path::to_owned));
        match path.and_then(|path| self.in_use(&path)) {
            Some(window) => window.gtk.present(),
            None => Window::open(self, file, None),
        }
    }

    /// Opens what was not saved when the program or the computer stopped: whether there was any.
    pub fn bring_back(self: &Rc<Self>) -> bool {
        let left = self.copies.left();
        left.iter().for_each(|copy| self.show_copy(copy.clone()));
        !left.is_empty()
    }

    fn show_copy(self: &Rc<Self>, copy: Arc<Copy>) {
        let file = self.files.borrow_mut().add(copy.path());
        Window::open(self, Some(file), Some(copy));
    }

    /// Shows a file from the desktop or the command line; an answer to say that it cannot be read.
    pub fn show_path(self: &Rc<Self>, path: PathBuf) -> Result<(), String> {
        std::fs::read(&path)
            .map_err(|error| format!("“{}” cannot be opened: {}.", name(&path), why(&error)))?;
        let file = self.files.borrow_mut().add(path);
        self.show(Some(file));
        Ok(())
    }

    /// The window whose document this file is.
    fn in_use(&self, path: &Path) -> Option<Rc<Window>> {
        let (there, real) = (Stamp::of(path)?, portal::real(path));
        let same = |own: &Own| there.same_file(&own.path) || portal::real(&own.path) == real;
        self.windows().into_iter().find(|window| window.own.borrow().as_ref().is_some_and(same))
    }

    /// Asks the desktop not to log out while a document has changes that are not saved. GNOME and its
    /// relatives then say so to the user; Xfce does not look at it.
    fn hold(&self) {
        let changed = self.windows().into_iter().find(|window| window.changed.get());
        match (changed, self.held.get()) {
            (Some(window), None) => {
                let why = Some("A document has changes that are not saved.");
                let flag = gtk::ApplicationInhibitFlags::LOGOUT;
                self.held.set(Some(self.gtk.inhibit(Some(&window.gtk), flag, why)));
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

    /// The folder a dialog starts in.
    fn folder(&self, window: &Window) -> PathBuf {
        let own = window.own.borrow().as_ref().and_then(|own| Some(own.path.parent()?.to_owned()));
        own.or_else(|| self.folder.borrow().clone())
            .or_else(|| glib::user_special_dir(glib::UserDirectory::Documents))
            .filter(|folder| folder.is_dir())
            .unwrap_or_else(glib::home_dir)
    }

    /// The next dialog starts where this file is.
    fn remember(&self, path: &Path) {
        *self.folder.borrow_mut() = path.parent().map(Path::to_owned);
    }

    pub fn start_in(&self, folder: &Path) {
        *self.folder.borrow_mut() = Some(folder.to_owned());
    }

    /// Answers the page: with a file of its own, or with what the program does for it.
    fn serve(self: &Rc<Self>, request: URISchemeRequest) {
        let uri = request.uri().unwrap_or_default();
        let path = uri.strip_prefix(page::HOME).unwrap_or("?");
        let Some(address) = path.strip_prefix("host/") else {
            return match page::file(path) {
                Some((bytes, kind)) => respond(&request, 200, kind, bytes),
                None => respond(&request, 404, "text/plain", b"There is no such file."),
            };
        };
        let view = request.web_view();
        let window = self.windows().into_iter().find(|window| Some(&window.web) == view.as_ref());
        let (Some(window), Ok(ask)) = (window, parse(address)) else {
            return respond(&request, 400, "text/plain", b"The program does not know this.");
        };
        let body = body(&request);
        glib::spawn_future_local(async move {
            match window.answer(ask, body).await {
                Answer::Nothing => respond(&request, 204, "text/plain", b""),
                Answer::Json(value) => {
                    respond(&request, 200, "application/json", value.to_string().as_bytes())
                }
                Answer::Bytes(bytes) => respond(&request, 200, "application/octet-stream", &bytes),
                Answer::Refused(status, why) => {
                    respond(&request, status, "text/plain; charset=utf-8", why.as_bytes())
                }
            }
        });
    }

    /// The size of a new window: as the last one was left, but no larger than the screen.
    fn size(&self, window: &gtk::ApplicationWindow) -> (i32, i32, bool) {
        let kept: Option<(i32, i32, bool)> =
            self.kept.get(WINDOW).and_then(|text| serde_json::from_str(&text).ok());
        let (width, height, maximized) = kept.unwrap_or((SIZE.0, SIZE.1, false));
        let display = WidgetExt::display(window);
        let room = display.primary_monitor().or_else(|| display.monitor(0)).map(|monitor| monitor.workarea());
        let (across, down) = room.map_or((width, height), |room| (room.width(), room.height()));
        (width.clamp(400, across.max(400)), height.clamp(300, down.max(300)), maximized)
    }

    fn keep_size(&self, (width, height): (i32, i32), maximized: bool) {
        // GTK does not tell the size a maximized window goes back to.
        let size = if maximized { (SIZE.0, SIZE.1, true) } else { (width, height, false) };
        if let Err(error) = self.kept.set(WINDOW, Some(&json!(size).to_string())) {
            eprintln!("writethen: the window's size is not kept: {}", why(&error));
        }
    }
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

fn respond(request: &URISchemeRequest, status: u32, kind: &str, bytes: &[u8]) {
    let stream = gio::MemoryInputStream::from_bytes(&glib::Bytes::from(bytes));
    let response = URISchemeResponse::new(&stream, bytes.len() as i64);
    response.set_status(status, None);
    response.set_content_type(kind);
    let headers = MessageHeaders::new(MessageHeadersType::Response);
    // Once more: with headers of its own the page sees these alone.
    headers.append("Content-Type", kind);
    headers.append("Content-Security-Policy", page::POLICY);
    headers.append("Cache-Control", "no-store");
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

impl Window {
    fn open(app: &Rc<App>, opened: Option<usize>, copy: Option<Arc<Copy>>) {
        let gtk = gtk::ApplicationWindow::new(&app.gtk);
        // Each window waits for its own dialogs only.
        gtk::WindowGroup::new().add_window(&gtk);
        let title = opened.and_then(|file| app.files.borrow().path(file).map(name));
        gtk.set_title(title.as_deref().unwrap_or("WriteThen"));
        let (width, height, maximized) = app.size(&gtk);
        gtk.set_default_size(width, height);
        if maximized {
            gtk.maximize();
        }
        let kept: serde_json::Map<String, Value> =
            AT_START.iter().filter_map(|name| Some(((*name).into(), app.kept.get(name)?.into()))).collect();
        let mut start = format!("window.writethenHost = {};", json!({ "kept": kept }));
        if app.trial {
            start.push_str(FAULTS);
        }
        let scripts = UserContentManager::new();
        scripts.add_script(&UserScript::new(
            &start,
            UserContentInjectedFrames::TopFrame,
            UserScriptInjectionTime::Start,
            &[],
            &[],
        ));
        let web = WebView::builder()
            .web_context(&app.web)
            .user_content_manager(&scripts)
            .settings(&settings())
            .build();
        gtk.add(&web);
        let window = Rc::new(Self {
            app: app.clone(),
            gtk,
            web,
            opened: Cell::new(opened),
            own: RefCell::default(),
            back: Cell::new(copy.is_some()),
            copy: RefCell::new(copy),
            loaded: Cell::new(false),
            printing: Cell::new(false),
            print_dialog: Cell::new(false),
            changed: Cell::new(false),
            gone: Cell::new(false),
        });
        window.connect();
        window.find_original();
        app.windows.borrow_mut().push(window.clone());
        window.web.load_uri(page::HOME);
        window.gtk.show_all();
        window.web.grab_focus();
    }

    fn connect(self: &Rc<Self>) {
        let this = Rc::downgrade(self);
        self.gtk.connect_delete_event(move |_, _| {
            if let Some(window) = this.upgrade() {
                window.ask_to_close();
            }
            glib::Propagation::Stop
        });
        let gtk = self.gtk.downgrade();
        self.web.connect_title_notify(move |web| {
            if let (Some(gtk), Some(title)) = (gtk.upgrade(), web.title().filter(|title| !title.is_empty())) {
                gtk.set_title(&title);
            }
        });
        let this = Rc::downgrade(self);
        self.web.connect_web_process_terminated(move |_, _| {
            if let Some(window) = this.upgrade() {
                glib::spawn_future_local(window.page_is_gone());
            }
        });
        // The page is told of a drop, but not where the files are.
        let app = Rc::downgrade(&self.app);
        let keep = move |data: &gtk::SelectionData| {
            let files =
                data.uris().iter().filter_map(|uri| Some(glib::filename_from_uri(uri).ok()?.0)).collect();
            app.upgrade().inspect(|app| *app.dragged.borrow_mut() = files);
        };
        // Neither the page's widget, which counts what it asked for, nor the window, which would finish
        // the drag: GTK lets it take the tabs of a notebook.
        let hidden = gtk::Invisible::new();
        let real = keep.clone();
        hidden.connect_drag_data_received(move |_, _, _, _, data, _, _| real(data));
        self.web.connect_drag_data_received(move |_, drag, _, _, data, _, time| {
            // It comes once for each form that WebKit asks for.
            if data.target().name() == "text/uri-list" {
                keep(data);
                if portal::needed() && drag.list_targets().iter().any(|one| one.name() == portal::DRAGGED) {
                    hidden.drag_get_data(drag, &gdk::Atom::intern(portal::DRAGGED), time);
                }
            }
        });
        // Its own menu would load the page anew and lose the document; in a field it is of use.
        self.web.connect_context_menu(|_, _, _, at| !at.context_is_editable());
        let this = Rc::downgrade(self);
        self.web.connect_decide_policy(move |_, decision, kind| {
            let address = decision
                .downcast_ref::<NavigationPolicyDecision>()
                .and_then(|decision| decision.navigation_action()?.request()?.uri())
                .unwrap_or_default();
            let Some(window) = this.upgrade() else { return false };
            match kind {
                PolicyDecisionType::Response => return false,
                PolicyDecisionType::NavigationAction
                    if address == page::HOME && !window.loaded.replace(true) =>
                {
                    decision.use_();
                }
                PolicyDecisionType::NewWindowAction => {
                    window.browse(&address);
                    decision.ignore();
                }
                _ => decision.ignore(),
            }
            true
        });
    }

    /// Opens a link in the user's browser.
    fn browse(&self, address: &str) {
        *self.app.visited.borrow_mut() = Some(address.to_owned());
        if address.starts_with("https://")
            && !self.app.trial
            && let Err(error) = gtk::show_uri_on_window(Some(&self.gtk), address, gtk::current_event_time())
        {
            eprintln!("writethen: {address}: {error}");
        }
    }

    /// Lets the page work out an expression, and waits for it if it is a promise: its value.
    pub async fn run(&self, script: &str) -> Result<Value, glib::Error> {
        let script = format!("return ({script});");
        let value = self.web.call_async_javascript_function_future(&script, None, None, None).await?;
        Ok(value.to_json(0).and_then(|json| serde_json::from_str(&json).ok()).unwrap_or_default())
    }

    /// Lets the page ask what is to be done with changes; it answers with `Ask::Close`.
    pub fn ask_to_close(self: &Rc<Self>) {
        if self.print_dialog.get() {
            return self.gtk.present();
        }
        let window = self.clone();
        glib::spawn_future_local(async move {
            // Until the page is ready there is nothing in it to lose.
            let script = "writethenHost.onclose ? (writethenHost.onclose(), true) : false";
            match glib::future_with_timeout(PATIENCE, window.run(script)).await {
                Ok(Ok(Value::Bool(true))) => {}
                Ok(Ok(_)) => window.close(),
                _ if window.gone.get() => {}
                _ => window.page_is_gone().await,
            }
        });
    }

    /// The page cannot be asked any more: the window closes when the user says so.
    async fn page_is_gone(self: Rc<Self>) {
        let made = self.copy.borrow().as_ref().and_then(|copy| copy.made());
        let made = made.and_then(|made| glib::DateTime::from_unix_local(made.as_secs() as i64).ok());
        let more = match made.and_then(|made| made.format("%H:%M").ok()) {
            // It may be the document itself that the page cannot show.
            Some(made) if self.back.get() => {
                format!("The document as it was at {made} opens again when WriteThen is started again.")
            }
            Some(made) => format!("The document then opens again as it was at {made}."),
            None => "What was changed since the document was last saved would be lost.".into(),
        };
        if dialogs::ask(
            &self.gtk,
            "This window does not answer any more. Close it all the same?",
            &more,
            "_Close",
        )
        .await
        {
            let copy = self.copy.take().filter(|_| !self.back.get());
            self.close();
            if let Some(copy) = copy {
                self.app.show_copy(copy);
            }
        }
    }

    fn close(&self) {
        if self.gone.replace(true) {
            return;
        }
        self.app.keep_size(self.gtk.size(), self.gtk.is_maximized());
        self.app.windows.borrow_mut().retain(|window| !std::ptr::eq(&**window, self));
        self.app.hold();
        // SAFETY: `gone` is set and `windows` lacks it, so nothing goes on with its widgets.
        unsafe { self.gtk.destroy() };
    }

    fn given(&self, path: PathBuf) -> Answer {
        let name = name(&path);
        Answer::Json(json!({ "file": self.app.files.borrow_mut().add(path), "name": name }))
    }

    async fn choose(&self, title: &str, documents: bool) -> Answer {
        match dialogs::open(&self.gtk, title, documents, &self.app.folder(self)).await {
            Some(path) => {
                self.app.remember(&path);
                // A document has one window.
                if let Some(window) = self.app.in_use(&path).filter(|_| documents) {
                    window.gtk.present();
                    return Answer::Nothing;
                }
                self.given(path)
            }
            None => Answer::Nothing,
        }
    }

    /// Makes a file the window's document, as it was when it was read or written.
    fn adopt(&self, own: Option<Own>) {
        if let Some(own) = own.as_ref().filter(|_| !self.app.trial && !portal::needed())
            && let (Ok(uri), Some(recent)) =
                (glib::filename_to_uri(&own.path, None), gtk::RecentManager::default())
        {
            recent.add_item(&uri);
        }
        *self.own.borrow_mut() = own;
    }

    /// The document of a copy has its file again if nobody has changed that since.
    fn find_original(&self) {
        let about = self.copy.borrow().as_ref().and_then(|copy| copy.about());
        let Some(file) = about.and_then(|about| about.file) else { return };
        let Some(path) = file.path() else { return };
        // Else Save As… starts where it was.
        self.app.remember(&path);
        if file.is_the_same() && self.app.in_use(&path).is_none() {
            *self.own.borrow_mut() = Some(Own { stamp: Stamp::of(&path), path });
        }
    }

    /// What the page has to know of the copy the window was opened for.
    fn told_of(&self, copy: &Copy) -> Value {
        let about = copy.about();
        let made = copy.made().unwrap_or_default();
        let own = self.own.borrow().as_ref().map(|own| self.app.files.borrow_mut().add(own.path.clone()));
        json!({
            "format": about.as_ref().map(|about| about.format),
            "when": made.as_millis() as u64,
            "own": own,
            "tried": copy.tried(),
            "moved": own.is_none() && about.is_some_and(|about| about.file.is_some()),
        })
    }

    async fn keep_copy(&self, name: String, format: u32, bytes: Vec<u8>) {
        self.back.set(false);
        let file = self.own.borrow().as_ref().and_then(|own| Original::new(&own.path, own.stamp));
        let copies = &self.app.copies;
        let place = self.copy.borrow().clone().map_or_else(|| copies.place(), Ok);
        let done = match place {
            Ok(copy) => {
                *self.copy.borrow_mut() = Some(copy.clone());
                let write = move || copy.write(About { format, name, file }, &bytes);
                gio::spawn_blocking(write).await.unwrap_or_else(|_| Err(io::ErrorKind::Other.into()))
            }
            Err(error) => Err(error),
        };
        if let Err(error) = done {
            copies.tell(&error);
        }
    }

    fn drop_copy(&self) {
        if let Some(copy) = self.copy.take() {
            copy.forget();
        }
    }

    fn save(&self, bytes: &[u8], anyhow: bool) -> Answer {
        let mut own = self.own.borrow_mut();
        let Some(own) = &mut *own else { return Answer::failed("The document has no file yet.") };
        let now = Stamp::of(&own.path);
        if now.is_some() && now != own.stamp && !anyhow {
            return Answer::Refused(CHANGED, String::new());
        }
        write(&own.path, bytes).map(|()| own.stamp = Stamp::of(&own.path)).into()
    }

    async fn answer(self: Rc<Self>, ask: Ask, body: Vec<u8>) -> Answer {
        let app = &self.app;
        match ask {
            Ask::Opened => match self.opened.take() {
                Some(file) => {
                    if let Some(copy) = &*self.copy.borrow() {
                        let name = copy.about().map(|about| about.name);
                        return Answer::Json(
                            json!({ "file": file, "name": name, "back": self.told_of(copy) }),
                        );
                    }
                    let name = app.files.borrow().path(file).map(name);
                    Answer::Json(json!({ "file": file, "name": name }))
                }
                None => Answer::Nothing,
            },
            Ask::Open => self.choose("Open", true).await,
            Ask::Choose { title } => self.choose(&title, false).await,
            Ask::Find { name } => {
                let found = self.own.borrow().as_ref().and_then(|own| beside(&own.path, &name));
                found.map_or(Answer::Nothing, |path| self.given(path))
            }
            Ask::Dropped => {
                let (there, hidden): (Vec<_>, Vec<_>) = app
                    .dragged
                    .take()
                    .into_iter()
                    .filter(|path| !path.is_dir())
                    .partition(|path| path.is_file());
                if let Some(path) = hidden.first() {
                    let what = format!("“{}” cannot be opened from where it was dragged.", name(path));
                    dialogs::tell(
                        Some(self.gtk.upcast_ref()),
                        &what,
                        "Choose Open… in the File menu instead.",
                    )
                    .await;
                }
                let given = there.into_iter().map(|path| {
                    let (kind, _) = gio::content_type_guess(Some(&path), None);
                    let name = name(&path);
                    let kind = gio::content_type_get_mime_type(&kind);
                    json!({ "file": app.files.borrow_mut().add(path), "name": name, "type": kind.as_deref() })
                });
                Answer::Json(given.collect())
            }
            Ask::Read { file } => {
                app.files.borrow_mut().read(file).map_or_else(Answer::failed, Answer::Bytes)
            }
            Ask::Show { file } => {
                app.show(file);
                Answer::Nothing
            }
            Ask::Letters => {
                let file = app.files.borrow_mut().hold(body);
                app.show(Some(file));
                Answer::Nothing
            }
            Ask::Adopt { file } => {
                let read = file.and_then(|file| app.files.borrow().read_as(file));
                self.adopt(read.map(|(path, stamp)| Own { path, stamp }));
                Answer::Nothing
            }
            Ask::Changed { changed } => {
                self.changed.set(changed);
                app.hold();
                Answer::Nothing
            }
            Ask::Save { replace } => self.save(&body, replace),
            Ask::KeepCopy { name, format } => {
                self.keep_copy(name, format, body).await;
                Answer::Nothing
            }
            Ask::DropCopy => {
                self.drop_copy();
                Answer::Nothing
            }
            Ask::TryCopy { now } => {
                if let Some(copy) = &*self.copy.borrow() {
                    copy.trying(now);
                }
                Answer::Nothing
            }
            Ask::LeaveCopy => {
                self.copy.take();
                Answer::Nothing
            }
            Ask::SaveAs { name: now, types } => {
                // Neither another window's document is written over, nor this one's by another type.
                let used = |path: &Path, kind: usize| {
                    app.in_use(path).is_some_and(|window| kind != 0 || !Rc::ptr_eq(&window, &self))
                };
                let Some(place) = dialogs::save(&self.gtk, &now, &app.folder(&self), &types, used).await
                else {
                    return Answer::Nothing;
                };
                app.remember(&place.path);
                let name = name(&place.path);
                let file = app.files.borrow_mut().add(place.path);
                Answer::Json(json!({ "file": file, "name": name, "type": place.kind }))
            }
            Ask::Write { file, own } => {
                let Some(path) = app.files.borrow().path(file).map(Path::to_owned) else {
                    return Answer::failed("There is no such file.");
                };
                let done = write(&path, &body);
                if done.is_ok() && own {
                    self.adopt(Some(Own { stamp: Stamp::of(&path), path }));
                }
                done.into()
            }
            Ask::Kept { name } => {
                app.kept.get(&name).map_or(Answer::Nothing, |text| Answer::Bytes(text.into()))
            }
            Ask::Keep { name } => self.keep(&name, Some(&String::from_utf8_lossy(&body))),
            Ask::Forget { name } => self.keep(&name, None),
            Ask::Fonts => {
                let families = self.gtk.pango_context().list_families();
                Answer::Json(families.iter().map(|family| Value::from(family.name().as_str())).collect())
            }
            Ask::Copy => match serde_json::from_slice(&body) {
                Ok(clip) => {
                    clipboard::put(clip);
                    Answer::Nothing
                }
                Err(error) => Answer::failed(error.to_string()),
            },
            Ask::Clipboard => Answer::Json(json!(clipboard::get().await)),
            Ask::Print { width, height } => {
                self.printing.set(true);
                let done = app.printing.print(&self, width, height).await;
                self.printing.set(false);
                done.into()
            }
            Ask::Close => {
                // After the answer, which needs the page, as does what is still being printed.
                glib::spawn_future_local(async move {
                    let start = Instant::now();
                    while self.print_dialog.get() || self.printing.get() && start.elapsed() < PATIENCE {
                        glib::timeout_future(Duration::from_millis(50)).await;
                    }
                    self.drop_copy();
                    self.close();
                });
                Answer::Nothing
            }
            Ask::Stopped => {
                glib::spawn_future_local(self.page_is_gone());
                Answer::Nothing
            }
            Ask::Quit => {
                app.windows().iter().for_each(Window::ask_to_close);
                Answer::Nothing
            }
        }
    }

    /// Keeps a text or forgets it, and tells the other windows.
    fn keep(&self, name: &str, text: Option<&str>) -> Answer {
        if let Err(error) = self.app.kept.set(name, text) {
            return Answer::failed(format!("WriteThen cannot keep this for the next time: {}.", why(&error)));
        }
        if AT_START.contains(&name) {
            let script = format!("writethenHost.onkept({}, {})", json!(name), json!(text));
            for window in self.app.windows() {
                if !std::ptr::eq(&*window, self) {
                    let script = script.clone();
                    glib::spawn_future_local(async move { window.run(&script).await.is_ok() });
                }
            }
        }
        Answer::Nothing
    }
}

fn write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    replace(path, bytes).map_err(|error| {
        let folder = portal::real(path).parent().map(name).unwrap_or_default();
        format!("“{}” could not be saved in the folder “{folder}”: {}.", name(path), why(&error))
    })
}
