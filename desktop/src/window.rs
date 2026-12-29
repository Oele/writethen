//! The program and its windows: each has the web page with a document in it, and answers what that
//! page asks. One more may have the guide.

use std::cell::{Cell, RefCell};
use std::io;
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{Map, Value, json};
use writethen_core::arrangement::Arrangement;

use crate::ask::{Answer, Ask, CHANGED, parse};
use crate::files::{Files, Stamp, beside, is_in, name, replace, why};
use crate::kept::{AT_START, Kept, LOOK};
use crate::page::{self, Response};
use crate::places::Place;
use crate::recover::{About, Copies, Copy, Original};
use crate::system::{self, Frame, Program, clipboard, dialogs};
use crate::words::{CHOSEN, COMPUTERS, code, say, speak};

/// The program: what its windows share.
pub struct App {
    /// What it has of the system.
    pub system: Program,
    windows: RefCell<Vec<Rc<Window>>>,
    /// How many windows there have been.
    made: Cell<usize>,
    files: RefCell<Files>,
    pub kept: Kept,
    /// The languages of the computer, the first one first; English while it is trying itself out.
    languages: Vec<String>,
    copies: Copies,
    /// The number of the window that has the user choose a look.
    asks_look: Cell<Option<usize>>,
    /// The folder the last dialog was left in.
    folder: RefCell<Option<PathBuf>>,
    /// It is trying itself out: the user's browser and list of recent files are left alone.
    pub trial: bool,
    /// The last link that was followed.
    pub visited: RefCell<Option<String>>,
    /// The language that the guide was opened in.
    guide_in: Cell<&'static str>,
    /// The window that Quit is asking about its changes.
    quits: RefCell<Option<Rc<Window>>>,
    /// What was asked for and gets no window, by its name if it has one, until the user has been told.
    unopened: RefCell<Vec<Option<String>>>,
}

/// The document's file, and how it was when it was read or written here.
struct Own {
    path: PathBuf,
    stamp: Option<Stamp>,
    /// It was opened out of a letter: a program for mail has it in a folder of its own, where nobody finds it again.
    is_lent: bool,
}

impl Own {
    /// A file that was opened, as it was when it was read.
    fn opened(path: PathBuf, stamp: Option<Stamp>) -> Self {
        let is_lent = is_in(&system::real(&path), &system::of_programs());
        Self { path, stamp, is_lent }
    }
}

pub struct Window {
    pub app: Rc<App>,
    /// The window as the system has it, with the page in it.
    frame: Frame,
    /// How many windows were made before it.
    pub number: usize,
    /// It has moved a moment ago.
    pub moving: Cell<bool>,
    /// It has the guide, and no document.
    pub guide: bool,
    /// The page is there: from now on nothing else may take a document's place.
    loaded: Cell<bool>,
    /// The page has asked something, first what it was opened for: from now on there may be something in it to lose.
    asked: Cell<bool>,
    /// What it was opened for.
    opened: Cell<Option<usize>>,
    /// The file of that, until it is the document, cannot be read, or somebody has written something else meanwhile.
    coming: RefCell<Option<PathBuf>>,
    /// It was made for a new document, and may take a file in its place.
    new: bool,
    own: RefCell<Option<Own>>,
    /// The copy that is kept of its document while that is not saved.
    copy: RefCell<Option<Arc<Copy>>>,
    /// It was opened for that copy, and nothing has changed since.
    back: Cell<bool>,
    /// A dialog for files is open or on its way: whoever asks once more, as nothing shows yet, gets no other one.
    choosing: Cell<bool>,
    /// Pages are on their way to the printer.
    printing: Cell<bool>,
    /// The print dialog is open, which must not lose its window.
    pub print_dialog: Cell<bool>,
    changed: Cell<bool>,
    gone: Cell<bool>,
}

impl Deref for Window {
    type Target = Frame;

    fn deref(&self) -> &Frame {
        &self.frame
    }
}

/// How long the page may take to hear that its window is to close.
const PATIENCE: Duration = Duration::from_secs(5);
/// The same while the page is still coming: what is asked then can be lost, and is asked again.
const SOON: Duration = Duration::from_secs(1);
const GUIDE: (i32, i32) = (960, 800);
/// Notes what goes wrong in the page, for the self-test. That a size changes twice before it is drawn is no fault: the
/// page hears of the second time in the next frame.
const FAULTS: &str = "window.faults = []; addEventListener('error', (e) =>
         e.message.startsWith('ResizeObserver loop') || faults.push(`${e.message} ${e.filename}:${e.lineno}`));
     addEventListener('unhandledrejection', (e) => faults.push(String(e.reason?.stack ?? e.reason)));";

impl App {
    pub fn new(system: Program, kept: Kept, trial: bool) -> Rc<Self> {
        let languages = if trial { vec!["en".into()] } else { COMPUTERS.clone() };
        speak(kept.get(CHOSEN).as_deref(), &languages);
        let app = Rc::new(Self {
            system,
            windows: RefCell::default(),
            made: Cell::default(),
            files: RefCell::default(),
            copies: Copies::new(kept.unsaved()),
            kept,
            languages,
            asks_look: Cell::default(),
            folder: RefCell::default(),
            trial,
            visited: RefCell::default(),
            guide_in: Cell::default(),
            quits: RefCell::default(),
            unopened: RefCell::default(),
        });
        Program::connect(&app);
        app
    }

    /// Opens what the program was started with, or was given while it ran: what went wrong. What another
    /// run left behind comes first, and without either there is a new document.
    pub fn start(self: &Rc<Self>, files: impl IntoIterator<Item = Result<PathBuf, String>>) -> Vec<String> {
        let mut nothing = !self.bring_back();
        let mut wrong = Vec::new();
        for file in files {
            nothing = false;
            wrong.extend(file.and_then(|path| self.show_path(path)).err());
        }
        if nothing {
            self.show(None);
        }
        wrong
    }

    pub fn windows(&self) -> Vec<Rc<Window>> {
        self.windows.borrow().clone()
    }

    /// A window for a file, the one it is in already or a new one; without a file a new document.
    pub fn show(self: &Rc<Self>, file: Option<usize>) {
        let path = file.and_then(|file| self.files.borrow().path(file).map(Path::to_owned));
        match path.and_then(|path| self.in_use(&path)) {
            Some(window) => window.present(),
            None => Window::open(self, file, None),
        }
    }

    /// The window with the guide, as it was left if it is open and the language is the same.
    fn show_guide(self: &Rc<Self>) {
        let is_same = self.guide_in.replace(code()) == code();
        match self.windows().into_iter().find(|window| window.guide) {
            Some(window) => {
                window.present();
                if !is_same {
                    let script = format!("location.href = {}", json!(window.home()));
                    system::spawn(async move { drop(window.run(&script).await) });
                }
            }
            None if system::is_outdated() => self.cannot_open(None),
            None => {
                let place = Place::of_size(GUIDE, false, self.system.room());
                Window::make(self, &say("WriteThen Guide"), place, true, None, None);
            }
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

    /// What a window is to be opened for, as the user calls it; nothing for a new document.
    fn name_of(&self, opened: Option<usize>, copy: Option<&Copy>) -> Option<String> {
        match copy {
            Some(copy) => copy.about().map(|about| about.name),
            None => self.files.borrow().path(opened?).map(name),
        }
    }

    /// Says that there can be no other window until the program has been started again, in place of one that
    /// stays empty, where all that is typed is lost.
    fn cannot_open(self: &Rc<Self>, name: Option<String>) {
        self.unopened.borrow_mut().push(name);
        if self.unopened.borrow().len() > 1 {
            return;
        }
        // It may have been for the last window that there was.
        let (app, stay) = (self.clone(), system::stay());
        // Files that are asked for together are named together.
        system::spawn(async move {
            let names: Vec<_> = app.unopened.take().into_iter().flatten().collect();
            let what = if names.is_empty() {
                "WriteThen cannot open another window now.".into()
            } else {
                format!("Not opened: “{}”.", names.join("”, “"))
            };
            let windows = app.windows();
            let front = windows.iter().find(|window| window.is_active()).or(windows.last());
            if let Some(window) = front {
                window.present();
            }
            dialogs::tell(
                front.map(|window| &***window),
                &what,
                "Your computer has updated a part that WriteThen needs. The windows that are open still work: save your documents there. Then close all windows, and start WriteThen again.",
            )
            .await;
            drop(stay);
        });
    }

    /// Shows a file from the desktop or the command line; an answer to say that it cannot be read.
    pub fn show_path(self: &Rc<Self>, path: PathBuf) -> Result<(), String> {
        std::fs::read(&path)
            .map_err(|error| format!("“{}” cannot be opened: {}.", name(&path), why(&error)))?;
        let file = self.files.borrow_mut().add(path);
        self.show(Some(file));
        Ok(())
    }

    /// Quit: one window after the other asks about its changes, the `first` one before the rest, and only then do all
    /// close. With one Cancel all stay.
    pub fn quit(self: &Rc<Self>, first: Option<&Window>) {
        if let Some(asking) = &*self.quits.borrow() {
            return asking.present();
        }
        let mut windows = self.windows();
        windows.sort_by_key(|window| !first.is_some_and(|first| std::ptr::eq(&**window, first)));
        let Some(window) = windows.first().cloned() else { return };
        self.quits.replace(Some(window));
        let app = self.clone();
        system::spawn(async move {
            for window in windows {
                app.quits.replace(Some(window.clone()));
                if !window.may_close().await {
                    app.quits.take();
                    return;
                }
            }
            app.quits.take();
            app.windows().iter().for_each(|window| window.closes(true));
        });
    }

    /// Whether Quit still asks.
    #[cfg_attr(not(windows), expect(dead_code))]
    pub fn quits(&self) -> bool {
        self.quits.borrow().is_some()
    }

    /// The window whose document this file is, or will be once its page has come up.
    fn in_use(&self, path: &Path) -> Option<Rc<Window>> {
        let (there, real) = (Stamp::of(path)?, system::real(path));
        let same = |file: PathBuf| there.same_file(&file) || system::real(&file) == real;
        self.windows()
            .into_iter()
            .find(|window| window.file().or_else(|| window.coming.borrow().clone()).is_some_and(same))
    }

    /// Asks the desktop not to log out while a document has changes that are not saved.
    fn hold(&self) {
        let changed = self.windows().into_iter().find(|window| window.changed.get());
        self.system.hold(changed.as_deref());
    }

    /// The folder a dialog starts in.
    fn folder(&self, window: &Window) -> PathBuf {
        let own = window.own.borrow();
        let own = own.as_ref().filter(|own| !own.is_lent).and_then(|own| Some(own.path.parent()?.to_owned()));
        own.or_else(|| self.folder.borrow().clone())
            .or_else(system::documents)
            .filter(|folder| folder.is_dir())
            .unwrap_or_else(system::home)
    }

    /// The next dialog starts where this file is.
    fn remember(&self, path: &Path) {
        *self.folder.borrow_mut() = path.parent().map(Path::to_owned);
    }

    pub fn start_in(&self, folder: &Path) {
        *self.folder.borrow_mut() = Some(folder.to_owned());
    }

    /// Answers what the page of a window asks behind `host/`.
    pub async fn answer(&self, window: Option<Rc<Window>>, address: &str, body: Vec<u8>) -> Response {
        let (Some(window), Ok(ask)) = (window, parse(address)) else {
            return Response::told(400, "The program does not know this.");
        };
        match window.answer(ask, body).await {
            Answer::Nothing => Response::told(204, ""),
            Answer::Json(value) => Response {
                status: 200,
                kind: "application/json",
                bytes: value.to_string().into_bytes().into(),
            },
            Answer::Bytes(bytes) => {
                Response { status: 200, kind: "application/octet-stream", bytes: bytes.into() }
            }
            Answer::Refused(status, why) => Response::told(status, why),
        }
    }
}

impl Window {
    fn open(app: &Rc<App>, opened: Option<usize>, copy: Option<Arc<Copy>>) {
        // The title is there before the page. The file of a copy has a name that says nothing.
        let title = app.name_of(opened, copy.as_deref());
        if system::is_outdated() {
            return app.cannot_open(title);
        }
        let file = match &copy {
            Some(copy) => copy.about().and_then(|about| about.file?.path()),
            None => opened.and_then(|file| app.files.borrow().path(file).map(Path::to_owned)),
        };
        let title = title.unwrap_or_else(|| format!("{} – WriteThen", say(&app.untitled())));
        let place = file.and_then(|file| app.place_of(&file)).unwrap_or_else(|| app.usual_place());
        Self::make(app, &title, place, false, opened, copy);
    }

    fn make(
        app: &Rc<App>,
        title: &str,
        place: Place,
        guide: bool,
        opened: Option<usize>,
        copy: Option<Arc<Copy>>,
    ) {
        let kept: Map<String, Value> =
            AT_START.iter().filter_map(|name| Some(((*name).into(), app.kept.get(name)?.into()))).collect();
        // The self-test measures US Letter, wherever it runs.
        let region = if app.trial { "US".to_owned() } else { system::region() };
        let told = json!({
            "kept": kept,
            "untitled": app.untitled(),
            "languages": app.languages,
            "mute": system::MUTE,
            "read": system::is_read(),
            "region": region,
        });
        let mut start = format!("window.writethenHost = {told};");
        if app.trial {
            start.push_str(FAULTS);
        }
        let file = opened.filter(|_| copy.is_none());
        let coming = file.and_then(|file| app.files.borrow().path(file).map(Path::to_owned));
        let window = Rc::new(Self {
            app: app.clone(),
            frame: Frame::new(app, title, place, &start),
            number: app.made.replace(app.made.get() + 1),
            moving: Cell::new(false),
            guide,
            loaded: Cell::new(false),
            asked: Cell::new(false),
            opened: Cell::new(opened),
            coming: RefCell::new(coming),
            new: opened.is_none(),
            own: RefCell::default(),
            back: Cell::new(copy.is_some()),
            copy: RefCell::new(copy),
            choosing: Cell::new(false),
            printing: Cell::new(false),
            print_dialog: Cell::new(false),
            changed: Cell::new(false),
            gone: Cell::new(false),
        });
        window.find_original();
        app.windows.borrow_mut().push(window.clone());
        Frame::start(&window);
        let this = Rc::downgrade(&window);
        system::spawn(async move {
            loop {
                system::pause(system::COMES).await;
                let Some(window) = this.upgrade() else { break };
                if !window.stays_empty().await {
                    break;
                }
            }
        });
    }

    /// Says so if the page has not come up by now, so that nobody types into nothing: whether to look again later.
    async fn stays_empty(self: Rc<Self>) -> bool {
        // A document's page has asked something by now. The guide's does not.
        let is_guide = async || {
            let there = system::within(SOON, self.run("location.href")).await;
            matches!(there, Some(Ok(Value::String(address))) if address.starts_with(page::GUIDE))
        };
        if self.gone.get() || self.asked.get() || self.guide && is_guide().await {
            return false;
        }
        // An update came just as it opened.
        if system::is_outdated() {
            let name = self.app.name_of(self.opened.get(), self.copy.borrow().as_deref());
            self.close();
            self.app.cannot_open(name);
            return false;
        }
        let close = dialogs::ask(
            &self,
            "This window stays empty. Close it?",
            "There is no document in it yet. If the next one stays empty too, close all windows and start WriteThen again.",
            "_Close",
        )
        .await;
        match close {
            // It came up after all, behind the question.
            true if self.asked.get() => self.ask_to_close(),
            true => self.close(),
            false => {}
        }
        !close
    }

    /// The address it starts at.
    pub fn home(&self) -> String {
        if self.guide { page::first(code()) } else { page::HOME.into() }
    }

    /// Whether its page may go to an address: a document's to where it starts, once, and the guide's to
    /// all of its own pages.
    pub fn may_go(&self, address: &str) -> bool {
        if self.guide {
            address.starts_with(page::GUIDE)
        } else {
            address == page::HOME && !self.loaded.replace(true)
        }
    }

    /// Opens a link in the user's browser.
    pub fn browse(&self, address: &str) {
        *self.app.visited.borrow_mut() = Some(address.to_owned());
        if address.starts_with("https://")
            && !self.app.trial
            && let Err(error) = system::browse(self, address)
        {
            eprintln!("writethen: {address}: {error}");
        }
    }

    /// Whether the page lets it go before Quit closes any, after its question. One that does not answer has its own
    /// question, when it closes.
    async fn may_close(&self) -> bool {
        if self.gone.get() {
            return true;
        }
        if self.changed.get() || self.print_dialog.get() {
            self.present();
        }
        if self.print_dialog.get() {
            return false;
        }
        let answers = system::within(PATIENCE, self.run("!!globalThis.writethenHost?.onquit")).await;
        answers != Some(Ok(json!(true))) || self.run("writethenHost.onquit()").await != Ok(json!(false))
    }

    /// Lets the page ask what is to be done with changes; it answers with `Ask::Close`.
    pub fn ask_to_close(self: &Rc<Self>) {
        self.closes(false);
    }

    /// The same, or for Quit without the question if that was answered.
    fn closes(self: &Rc<Self>, quits: bool) {
        if self.print_dialog.get() {
            return self.present();
        }
        let window = self.clone();
        system::spawn(async move {
            // Until the page is ready there is nothing in it to lose.
            let script = &format!("writethenHost.onclose ? (writethenHost.onclose({quits}), true) : false");
            let mut answer = None;
            if !window.asked.get() {
                answer = system::within(SOON, window.run(script)).await;
            }
            if !matches!(answer, Some(Ok(_))) && !window.gone.get() {
                answer = system::within(PATIENCE, window.run(script)).await;
            }
            match answer {
                Some(Ok(Value::Bool(true))) => {}
                Some(Ok(_)) => window.close(),
                _ if window.gone.get() => {}
                _ if !window.asked.get() => window.close(),
                _ => window.page_is_gone().await,
            }
        });
    }

    /// The page cannot be asked any more: the window closes when the user says so.
    pub async fn page_is_gone(self: Rc<Self>) {
        if self.guide {
            return self.close();
        }
        let made = self.copy.borrow().as_ref().and_then(|copy| copy.made());
        // No other window can take its place.
        let is_last = system::is_outdated();
        let more = match made.and_then(system::clock) {
            // It may be the document itself that the page cannot show.
            Some(made) if self.back.get() || is_last => {
                format!("The document as it was at {made} opens again when WriteThen is started again.")
            }
            Some(made) => format!("The document then opens again as it was at {made}."),
            None => "What was changed since the document was last saved would be lost.".into(),
        };
        if dialogs::ask(
            &self,
            "This window does not answer any more. Close it all the same?",
            &more,
            "_Close",
        )
        .await
        {
            let copy = self.copy.take().filter(|_| !self.back.get() && !is_last);
            self.close();
            if let Some(copy) = copy {
                self.app.show_copy(copy);
            }
        }
    }

    pub fn close(&self) {
        if self.gone.replace(true) {
            return;
        }
        if !self.guide {
            self.app.keep_size(self.place());
            self.keep_place();
        }
        self.app.windows.borrow_mut().retain(|window| !std::ptr::eq(&**window, self));
        self.app.hold();
        // `gone` is set and `windows` lacks it, so nothing goes on with it.
        self.frame.destroy();
    }

    pub fn is_gone(&self) -> bool {
        self.gone.get()
    }

    /// The document's file.
    pub fn file(&self) -> Option<PathBuf> {
        self.own.borrow().as_ref().map(|own| own.path.clone())
    }

    fn given(&self, path: PathBuf) -> Answer {
        let name = name(&path);
        Answer::Json(json!({ "file": self.app.files.borrow_mut().add(path), "name": name }))
    }

    /// The same of one that did not come from a dialog, with its kind, as a browser would tell the page.
    fn handed(&self, path: PathBuf) -> serde_json::Value {
        let (name, kind) = (name(&path), system::kind(&path));
        json!({ "file": self.app.files.borrow_mut().add(path), "name": name, "type": kind })
    }

    async fn choose(&self, title: &str, documents: bool) -> Answer {
        if self.choosing.replace(true) {
            return Answer::Nothing;
        }
        let chosen = dialogs::open(self, title, documents, &self.app.folder(self)).await;
        self.choosing.set(false);
        match chosen {
            Some(path) => {
                self.app.remember(&path);
                // A document has one window.
                if let Some(window) = self.app.in_use(&path).filter(|_| documents) {
                    window.present();
                    return Answer::Nothing;
                }
                self.given(path)
            }
            None => Answer::Nothing,
        }
    }

    /// Makes a file the window's document, as it was when it was read or written.
    fn adopt(self: &Rc<Self>, own: Option<Own>) {
        if let Some(own) = own.as_ref().filter(|_| !self.app.trial) {
            system::was_opened(&own.path);
        }
        *self.own.borrow_mut() = own;
        self.coming.take();
        // The window's place is kept for this file from now on.
        self.moved();
    }

    /// The document of a copy has its file again if nobody has changed that since.
    fn find_original(&self) {
        let about = self.copy.borrow().as_ref().and_then(|copy| copy.about());
        let Some(file) = about.and_then(|about| about.file) else { return };
        let Some(path) = file.path() else { return };
        // Else Save As… starts where it was.
        if !is_in(&system::real(&path), &system::of_programs()) {
            self.app.remember(&path);
        }
        if file.is_the_same() && self.app.in_use(&path).is_none() {
            *self.own.borrow_mut() = Some(Own::opened(path.clone(), Stamp::of(&path)));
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
                system::aside(write).await.unwrap_or_else(|| Err(io::ErrorKind::Other.into()))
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
        let state = |stamp: Option<Stamp>| stamp.map(|stamp| stamp.state());
        let now = state(Stamp::of(&own.path));
        if now.is_some() && now != state(own.stamp) && !anyhow {
            return Answer::Refused(CHANGED, String::new());
        }
        write(&own.path, bytes).map(|()| own.stamp = Stamp::of(&own.path)).into()
    }

    async fn answer(self: Rc<Self>, ask: Ask, body: Vec<u8>) -> Answer {
        let app = &self.app;
        self.asked.set(true);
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
            Ask::Open => self.choose(&say("Open"), true).await,
            Ask::Choose { title } => self.choose(&title, false).await,
            Ask::Find { name } => {
                let found = self.own.borrow().as_ref().and_then(|own| beside(&own.path, &name));
                found.map_or(Answer::Nothing, |path| self.given(path))
            }
            Ask::Dropped => {
                let dragged = app.system.dragged().await;
                let (there, hidden): (Vec<_>, Vec<_>) =
                    dragged.into_iter().filter(|path| !path.is_dir()).partition(|path| path.is_file());
                if let Some(path) = hidden.first() {
                    let what = format!("“{}” cannot be opened from where it was dragged.", name(path));
                    dialogs::tell(Some(&self), &what, "Choose Open… in the File menu instead.").await;
                }
                // A document has one window.
                let (shown, there): (Vec<_>, Vec<_>) =
                    there.into_iter().partition(|path| app.in_use(path).is_some());
                if let Some(window) = shown.last().and_then(|path| app.in_use(path)) {
                    window.present();
                }
                Answer::Json(there.into_iter().map(|path| self.handed(path)).collect())
            }
            Ask::Read { file } => match app.files.borrow_mut().read(file) {
                Ok(bytes) => Answer::Bytes(bytes),
                Err(error) => {
                    self.coming.take();
                    Answer::failed(error)
                }
            },
            Ask::Show { file } => {
                app.show(file);
                Answer::Nothing
            }
            Ask::Letters => {
                let file = app.files.borrow_mut().hold(body);
                app.show(Some(file));
                Answer::Nothing
            }
            Ask::Guide => {
                app.show_guide();
                Answer::Nothing
            }
            Ask::Windows => Answer::Json(self.listed()),
            Ask::Raise { window } => {
                if let Some(window) = app.windows().iter().find(|other| other.number == window) {
                    window.present();
                }
                Answer::Nothing
            }
            Ask::SendBehind => {
                self.send_behind();
                Answer::Nothing
            }
            Ask::CleanUp { arrangement } => {
                if let Some(arrangement) = Arrangement::ALL.get(arrangement) {
                    self.arrange(*arrangement).await;
                }
                Answer::Nothing
            }
            Ask::Adopt { file } => {
                let read = file.and_then(|file| app.files.borrow().read_as(file));
                if let Some(place) =
                    read.as_ref().filter(|_| self.new).and_then(|(path, _)| app.place_of(path))
                {
                    self.go(place);
                }
                self.adopt(read.map(|(path, stamp)| Own::opened(path, stamp)));
                Answer::Nothing
            }
            Ask::Changed { changed } => {
                self.changed.set(changed);
                self.coming.borrow_mut().take_if(|_| changed);
                app.hold();
                Answer::Nothing
            }
            Ask::Lent => Answer::Json(json!(self.own.borrow().as_ref().is_some_and(|own| own.is_lent))),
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
            Ask::SaveAs { name: now, types, chosen } => {
                // Neither another window's document is written over, nor this one's by another type.
                let used = |path: &Path, kind: usize| {
                    app.in_use(path).is_some_and(|window| !types[kind].own || !Rc::ptr_eq(&window, &self))
                };
                if self.choosing.replace(true) {
                    return Answer::Nothing;
                }
                let folder = app.folder(&self);
                let place = dialogs::save(&self, &now, &folder, &types, chosen, used).await;
                self.choosing.set(false);
                let Some(place) = place else { return Answer::Nothing };
                app.remember(&place.path);
                let (name, own) = (name(&place.path), app.in_use(&place.path).is_some());
                let file = app.files.borrow_mut().add(place.path);
                Answer::Json(json!({ "file": file, "name": name, "type": place.kind, "own": own }))
            }
            Ask::Write { file, own } => {
                let Some(path) = app.files.borrow().path(file).map(Path::to_owned) else {
                    return Answer::failed("There is no such file.");
                };
                let done = write(&path, &body);
                if done.is_ok() && own {
                    self.adopt(Some(Own { stamp: Stamp::of(&path), path, is_lent: false }));
                }
                done.into()
            }
            Ask::Kept { name } => {
                app.kept.get(&name).map_or(Answer::Nothing, |text| Answer::Bytes(text.into()))
            }
            Ask::Keep { name } => self.keep(&name, Some(&String::from_utf8_lossy(&body))),
            Ask::Forget { name } => self.keep(&name, None),
            Ask::AsksLook => {
                let asks = |number| app.windows().iter().any(|window| window.number == number);
                let is_first = app.kept.get(LOOK).is_none() && !app.asks_look.get().is_some_and(asks);
                if is_first {
                    app.asks_look.set(Some(self.number));
                }
                Answer::Json(json!(is_first))
            }
            Ask::Fonts => Answer::Json(json!(self.fonts())),
            Ask::IsRead => Answer::Json(json!(system::is_read())),
            Ask::Say => {
                self.say(&String::from_utf8_lossy(&body));
                Answer::Nothing
            }
            Ask::Copy => match serde_json::from_slice(&body) {
                Ok(clip) => {
                    clipboard::put(clip);
                    Answer::Nothing
                }
                Err(error) => Answer::failed(error.to_string()),
            },
            Ask::Clipboard => {
                let mut found = clipboard::get().await;
                let is_picture = |path: &PathBuf| {
                    path.is_file() && system::kind(path).is_some_and(|kind| kind.starts_with("image/"))
                };
                let files = std::mem::take(&mut found.files).into_iter().filter(is_picture);
                let files: Vec<_> = files.map(|path| self.handed(path)).collect();
                let mut found = json!(found);
                found["files"] = files.into();
                Answer::Json(found)
            }
            Ask::Print { width, height, pages } => {
                self.printing.set(true);
                let done = system::print(&self, (width, height), pages).await;
                self.printing.set(false);
                done.into()
            }
            Ask::Close => {
                // After the answer, which needs the page, as does what is still being printed.
                system::spawn(async move {
                    let start = Instant::now();
                    while self.print_dialog.get() || self.printing.get() && start.elapsed() < PATIENCE {
                        system::pause(Duration::from_millis(50)).await;
                    }
                    self.drop_copy();
                    self.close();
                });
                Answer::Nothing
            }
            Ask::Stopped => {
                system::spawn(self.page_is_gone());
                Answer::Nothing
            }
            Ask::Quit => {
                app.quit(Some(&self));
                Answer::Nothing
            }
        }
    }

    /// Keeps a text or forgets it, and tells the other windows.
    fn keep(&self, name: &str, text: Option<&str>) -> Answer {
        if let Err(error) = self.app.kept.set(name, text) {
            return Answer::failed(format!("WriteThen cannot keep this for the next time: {}.", why(&error)));
        }
        if name == CHOSEN {
            speak(text, &self.app.languages);
        }
        if AT_START.contains(&name) {
            let script = format!("writethenHost.onkept({}, {})", json!(name), json!(text));
            for window in self.app.windows() {
                if !std::ptr::eq(&*window, self) && !window.guide {
                    let script = script.clone();
                    system::spawn(async move { drop(window.run(&script).await) });
                }
            }
        }
        Answer::Nothing
    }
}

fn write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    replace(path, bytes).map_err(|error| {
        let folder = system::real(path).parent().map(name).unwrap_or_default();
        format!("“{}” could not be saved in the folder “{folder}”: {}.", name(path), why(&error))
    })
}
