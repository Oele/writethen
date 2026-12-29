//! What Windows gives the program: windows of its own, with WebView2 for the page. linux/mod.rs has the
//! same names for Linux.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::env;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::rc::{Rc, Weak};
use std::sync::LazyLock;
use std::time::Duration;
use std::{fs, io};

use serde_json::Value;
use windows::Win32::Foundation::{
    APPMODEL_ERROR_NO_PACKAGE, COLORREF, FILETIME, HWND, LPARAM, LRESULT, MAX_PATH, POINT, RECT, SYSTEMTIME,
    WPARAM,
};
use windows::Win32::Globalization::{
    GetTimeFormatEx, GetUserDefaultGeoName, GetUserPreferredUILanguages, MUI_LANGUAGE_NAME,
    SetProcessPreferredUILanguages, TIME_NOSECONDS,
};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FACTORY_TYPE_SHARED, DWriteCreateFactory, IDWriteFactory,
};
use windows::Win32::Graphics::Dwm::{
    DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DWMWINDOWATTRIBUTE, DwmGetWindowAttribute,
};
use windows::Win32::Graphics::Gdi::{
    ClientToScreen, CreateSolidBrush, EnumDisplayMonitors, FillRect, GetMonitorInfoW, GetStockObject, HBRUSH,
    HDC, HMONITOR, MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromPoint,
    MonitorFromWindow, WHITE_BRUSH,
};
use windows::Win32::Storage::Packaging::Appx::GetCurrentPackageFullName;
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Ole::OleInitialize;
use windows::Win32::System::Shutdown::{ShutdownBlockReasonCreate, ShutdownBlockReasonDestroy};
use windows::Win32::System::Time::{FileTimeToSystemTime, SystemTimeToTzSpecificLocalTime};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, GetDpiForWindow, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Shell::{
    ASSOCF_NONE, ASSOCSTR_CONTENTTYPE, AssocQueryStringW, FOLDERID_Documents, FOLDERID_LocalAppData,
    KF_FLAG_DEFAULT, PathCreateFromUrlW, SHARD_PATHW, SHAddToRecentDocs, SHGetKnownFolderPath, ShellExecuteW,
    UrlCreateFromPathW,
};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, GUID, HSTRING, PCWSTR, PWSTR, Result as Done, w};
use writethen_core::view::Rect;

use crate::kept::Kept;
use crate::places::{Place, Screen};
use crate::window::{App, Window};
use crate::words::{CHOSEN, say};

pub mod clipboard;
pub mod dialogs;
pub mod disk;
mod first;
mod print;
mod selftest;
mod turns;
mod web;

use first::First;
pub use print::print;
pub use selftest::run as selftest;
pub use turns::{aside, pause, spawn, within};

/// Whether the page is to tell a screen reader itself what its view does not. WebView2 leaves nothing out.
pub const MUTE: bool = false;
/// How long a page may take to come up, also on a computer that is slow or busy. The first since the computer was
/// started waits for all of WebView2, which has taken more than 20 seconds.
pub const COMES: Duration = Duration::from_secs(60);
/// Whether new windows no longer work, as another WebView2 has come. It goes on as it was until the program ends.
pub fn is_outdated() -> bool {
    false
}
/// Until this is dropped the program goes on without a window. Nothing asks for that here.
pub fn stay() -> impl Sized {}
/// What a window's title adds to its size: here that is all of it.
pub const TITLE: i32 = 0;
/// What is round the paper on the page (web/page/style.css), red, green and blue: a window has it until its page is
/// there, which takes a moment the first time.
const DESK: [u8; 3] = [0x8b, 0x8b, 0x87];
/// How far a new window is to the right of the last one and below it, in the page's dots: as Windows has it.
const BESIDE: f64 = 26.;

/// Whether something reads the screen aloud, or shows it in another way. What does so tells Windows.
pub fn is_read() -> bool {
    let mut read = BOOL(0);
    let about = Some((&raw mut read).cast());
    // SAFETY: it writes that one value.
    unsafe { SystemParametersInfoW(SPI_GETSCREENREADER, 0, about, Default::default()) }.is_ok()
        && read.as_bool()
}

/// The country or region of the system's settings, by two letters; a number stands for more than one.
pub fn region() -> String {
    let mut name = [0; 8];
    // SAFETY: it writes no more than there is room for, and says how much with the 0 at its end.
    let len = unsafe { GetUserDefaultGeoName(&mut name) }.max(1) as usize;
    String::from_utf16_lossy(&name[..len - 1])
}

/// What is to be done before anything else.
pub fn prepare() {
    // Dialogs, the clipboard and WebView2 need it. It fails for a thread that has it in another way, and
    // this one is new.
    // SAFETY: on the thread with the windows.
    unsafe { OleInitialize(None) }.expect("COM");
}

/// Opens the files, each in a window, until the last one is closed. If WriteThen runs already, that has the
/// windows.
pub fn run(files: Vec<PathBuf>) -> ExitCode {
    let files: Vec<_> = files.into_iter().map(|file| std::path::absolute(&file).unwrap_or(file)).collect();
    let folders = folders();
    let [_, _, state, _] = &folders;
    let Some(first) = First::new(state, &files) else { return ExitCode::SUCCESS };
    if let Err(error) = move_in(&folders) {
        eprintln!("writethen: what was kept before: {error}");
    }
    let kept = Kept::new();
    speak_with(kept.get(CHOSEN));
    let app = App::new(Program::new(state.join("web")), kept, false);
    // The program does not end while this has another owner.
    let busy = Rc::new(());
    let (this, owned) = (app.clone(), Rc::downgrade(&busy));
    let open = move |files: Vec<PathBuf>| {
        let (app, busy) = (this.clone(), owned.upgrade());
        spawn(async move {
            for message in app.start(files.into_iter().map(Ok)) {
                dialogs::tell(None, &message, "").await;
            }
            drop(busy);
        });
    };
    open(files);
    first.hears(open);
    let this = app.clone();
    first.quits(move |now| {
        if now {
            this.quit(None);
        }
        this.quits()
    });
    turns::until(|| app.windows().is_empty() && Rc::strong_count(&busy) == 1);
    ExitCode::SUCCESS
}

/// The user's languages, the first one first.
pub fn languages() -> Vec<String> {
    let (mut count, mut length) = (0, 0);
    let mut text = Vec::new();
    // The first time it tells the length.
    for _ in 0..2 {
        text.resize(length as usize, 0);
        let to = (!text.is_empty()).then_some(PWSTR(text.as_mut_ptr()));
        // SAFETY: with the room that is told.
        if unsafe { GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, to, &mut length) }.is_err() {
            return Vec::new();
        }
    }
    let codes = text.split(|letter| *letter == 0).filter(|code| !code.is_empty());
    codes.map(String::from_utf16_lossy).collect()
}

/// Has Windows speak the language chosen as well in the dialogs of its own that WriteThen shows, if Windows has it.
fn speak_with(chosen: Option<String>) {
    if let Some(chosen) = chosen {
        let list = HSTRING::from(format!("{chosen}\0"));
        // SAFETY: a list that ends with two zeros, of which the text has one itself.
        if let Err(error) = unsafe { SetProcessPreferredUILanguages(MUI_LANGUAGE_NAME, &list, None) } {
            eprintln!("writethen: the language {chosen}: {error}");
        }
    }
}

/// The program is in a package, as Microsoft's Store has it.
static PACKAGED: LazyLock<bool> = LazyLock::new(|| {
    // SAFETY: without room for the name it only says how long that is, or that there is none.
    unsafe { GetCurrentPackageFullName(&mut 0, None) != APPMODEL_ERROR_NO_PACKAGE }
});

/// The folders for preferences, for data, for what the program notes for itself, and for the copies of what is
/// not saved.
pub fn folders() -> [PathBuf; 4] {
    let own = |name: &str, usual: &str| {
        let folder = env::var_os(name).map(PathBuf::from).filter(|folder| folder.is_absolute());
        folder.unwrap_or_else(|| home().join(usual))
    };
    arranged(*PACKAGED, own("APPDATA", r"AppData\Roaming"), own("LOCALAPPDATA", r"AppData\Local"), &home())
}

/// The same where a folder stands for all that the user has, as in a self-test.
pub fn folders_of(home: &Path) -> [PathBuf; 4] {
    arranged(*PACKAGED, home.join("config"), home.join("state"), home)
}

/// What a program in a package puts in AppData, Windows keeps apart for it, and throws away with the package, or
/// when its user chooses Reset. That is no place for what the user wrote: copies of what is not saved, the
/// default document, words. They have a folder beside AppData, and once that is there it serves a program that
/// came in another way too, so that nobody has to look in two places.
fn arranged(packaged: bool, roaming: PathBuf, local: PathBuf, home: &Path) -> [PathBuf; 4] {
    let [roaming, local, apart] =
        [roaming.join("WriteThen"), local.join("WriteThen"), home.join(".writethen")];
    if packaged || apart.is_dir() {
        let unsaved = apart.join("unsaved");
        return [roaming, apart, local, unsaved];
    }
    let unsaved = local.join("unsaved");
    [roaming.clone(), roaming, local, unsaved]
}

/// Brings what the user wrote along from AppData, where a program that is in no package has kept it.
fn move_in([roaming, data, local, unsaved]: &[PathBuf; 4]) -> io::Result<()> {
    if data == roaming {
        return Ok(());
    }
    if !data.is_dir() {
        // All of it comes or nothing does: it is looked for only once.
        let begun = data.with_extension("new");
        fs::create_dir_all(&begun)?;
        for name in ["default-document", "learned-words", "own-words.json"] {
            match fs::copy(roaming.join(name), begun.join(name)) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
                _ => {}
            }
        }
        fs::rename(begun, data)?;
    }
    // One whose program still runs stays where it is.
    for run in
        fs::read_dir(local.join("unsaved")).into_iter().flatten().flatten().filter(|run| run.path().is_dir())
    {
        fs::create_dir_all(unsaved)?;
        let _ = fs::rename(run.path(), unsaved.join(run.file_name()));
    }
    Ok(())
}

pub fn documents() -> Option<PathBuf> {
    known(&FOLDERID_Documents)
}

/// The folders where programs alone keep files. Outlook has one for what came with a letter in the second.
pub fn of_programs() -> Vec<PathBuf> {
    [env::temp_dir()].into_iter().chain(known(&FOLDERID_LocalAppData)).collect()
}

/// Where Windows has a folder of the user's.
fn known(folder: &GUID) -> Option<PathBuf> {
    // SAFETY: the text is this program's to free.
    unsafe {
        let path = SHGetKnownFolderPath(folder, KF_FLAG_DEFAULT, None).ok()?;
        let folder = path.to_hstring().to_os_string().into();
        CoTaskMemFree(Some(path.0.cast()));
        Some(folder)
    }
}

pub fn home() -> PathBuf {
    env::home_dir().unwrap_or_else(|| PathBuf::from(r"C:\"))
}

/// Lets Windows write a text of at most so many letters.
fn text(room: u32, write: impl FnOnce(PWSTR, &mut u32) -> Done<()>) -> Option<HSTRING> {
    let (mut text, mut length) = (vec![0u16; room as usize], room);
    write(PWSTR(text.as_mut_ptr()), &mut length).ok()?;
    let end = text.iter().position(|unit| *unit == 0)?;
    Some(HSTRING::from_wide(&text[..end]))
}

/// A file as an address, `file:///…`, and back.
pub fn address(path: &Path) -> Option<String> {
    let path = HSTRING::from(path);
    // SAFETY: with as much room as is told; so below.
    let address = text(4 * MAX_PATH, |to, room| unsafe { UrlCreateFromPathW(&path, to, room, 0) })?;
    Some(address.to_string_lossy())
}

pub fn path(address: &str) -> Option<PathBuf> {
    let address = HSTRING::from(address);
    let path = text(4 * MAX_PATH, |to, room| unsafe { PathCreateFromUrlW(&address, to, room, 0) })?;
    Some(path.to_os_string().into())
}

/// Where a file really is, as the program may see it elsewhere: never on Windows.
pub fn real(path: &Path) -> PathBuf {
    path.to_owned()
}

/// What a file is, as a MIME type.
pub fn kind(path: &Path) -> Option<String> {
    let end = HSTRING::from(format!(".{}", path.extension()?.to_str()?));
    let kind = text(200, |to, room| unsafe {
        AssocQueryStringW(ASSOCF_NONE, ASSOCSTR_CONTENTTYPE, &end, None, Some(to), room).ok()
    })?;
    Some(kind.to_string_lossy())
}

/// Puts a document in the list of recent files.
pub fn was_opened(path: &Path) {
    let path = HSTRING::from(path);
    // SAFETY: a path is what goes with this flag.
    unsafe { SHAddToRecentDocs(SHARD_PATHW.0 as u32, Some(path.as_ptr().cast())) };
}

/// The time of the day as the user has it written, of a time since 1970.
pub fn clock(time: Duration) -> Option<String> {
    let steps = (time.as_secs() + disk::UNTIL_1970) * disk::SECOND;
    let steps = FILETIME { dwLowDateTime: steps as u32, dwHighDateTime: (steps >> 32) as u32 };
    let (mut world, mut here) = (SYSTEMTIME::default(), SYSTEMTIME::default());
    let mut text = [0; 80];
    // SAFETY: with places for the answers.
    let length = unsafe {
        FileTimeToSystemTime(&steps, &mut world).ok()?;
        SystemTimeToTzSpecificLocalTime(None, &world, &mut here).ok()?;
        GetTimeFormatEx(None, TIME_NOSECONDS, Some(&here), None, Some(&mut text))
    };
    // The zero at the end counts too.
    (length > 0).then(|| String::from_utf16_lossy(&text[..length as usize - 1]))
}

/// Opens an address in the user's browser.
pub fn browse(window: &Window, address: &str) -> Result<(), String> {
    // SAFETY: the window has looked at the address.
    let done = unsafe {
        ShellExecuteW(Some(window.hwnd), w!("open"), &HSTRING::from(address), None, None, SW_SHOWNORMAL)
    };
    // It is no handle, but a number as Windows 3 had them.
    if done.0 as isize > 32 { Ok(()) } else { Err(windows::core::Error::from_thread().message()) }
}

/// What all windows have of the system.
pub struct Program {
    /// The folder where WebView2 has its files.
    web: PathBuf,
    /// The window for which Windows is not to log out just now.
    held: Cell<Option<HWND>>,
    printing: print::Printing,
    /// The files that were just dropped on a window, once the page has passed them on.
    dragged: RefCell<Option<Vec<PathBuf>>>,
    /// The user was told that there is no WebView2.
    missing: Cell<bool>,
}

impl Program {
    fn new(web: PathBuf) -> Self {
        Self {
            web,
            held: Cell::default(),
            printing: Default::default(),
            dragged: RefCell::default(),
            missing: Cell::default(),
        }
    }

    /// The same for another program that is tried out in this one.
    pub fn again(&self) -> Self {
        Self::new(self.web.clone())
    }

    /// From now on the pages get their answers: each window sees to that itself.
    pub fn connect(_: &Rc<App>) {}

    /// The part of the first screen that windows have, in the page's dots.
    pub fn room(&self) -> Option<(i32, i32)> {
        // SAFETY: it only asks.
        let first = unsafe { MonitorFromPoint(POINT::default(), MONITOR_DEFAULTTOPRIMARY) };
        let Screen { room, scale } = screen(first)?;
        Some(((room.width / scale) as i32, (room.height / scale) as i32))
    }

    /// The same of every screen.
    pub fn screens(&self) -> Vec<Screen> {
        unsafe extern "system" fn found(one: HMONITOR, _: HDC, _: *mut RECT, list: LPARAM) -> BOOL {
            // SAFETY: the list is the one below.
            unsafe { (*(list.0 as *mut Vec<HMONITOR>)).push(one) };
            true.into()
        }
        let mut there: Vec<HMONITOR> = Vec::new();
        // SAFETY: it is done with the list when it returns.
        unsafe {
            let _ = EnumDisplayMonitors(None, None, Some(found), LPARAM((&raw mut there) as isize));
        }
        there.into_iter().filter_map(screen).collect()
    }

    /// Whether a program may say where its windows are.
    pub fn places_windows(&self) -> bool {
        true
    }

    /// The windows from front to back, but for those that are minimized or on another desktop.
    pub fn stacked(&self, windows: Vec<Rc<Window>>) -> Vec<Rc<Window>> {
        let there = |window: &Rc<Window>| {
            let away: u32 = attribute(window.hwnd, DWMWA_CLOAKED).unwrap_or_default();
            // SAFETY: it only asks; so below.
            away == 0 && !unsafe { IsIconic(window.hwnd) }.as_bool()
        };
        let all = listed(|found, list| unsafe {
            let _ = EnumWindows(found, list);
        });
        let own = |hwnd: HWND| windows.iter().find(|window| window.hwnd == hwnd).cloned();
        all.into_iter().filter_map(own).filter(there).collect()
    }

    /// Asks Windows not to log out while there is a window with changes, or no longer: it says so to the
    /// user, with the reason. Each window then answers accordingly.
    pub fn hold(&self, changed: Option<&Window>) {
        let now = changed.map(|window| window.hwnd);
        let before = self.held.replace(now);
        // SAFETY: at worst the window is gone.
        unsafe {
            if let Some(before) = before.filter(|before| Some(*before) != now) {
                let _ = ShutdownBlockReasonDestroy(before);
            }
            if let Some(now) = now {
                let _ = ShutdownBlockReasonCreate(
                    now,
                    &HSTRING::from(say("A document has changes that are not saved.")),
                );
            }
        }
    }

    /// The files that were dropped on a window. The page passes them on before it asks for them, but the two
    /// come by ways of their own.
    pub async fn dragged(&self) -> Vec<PathBuf> {
        for _ in 0..300 {
            if let Some(files) = self.dragged.take() {
                return files;
            }
            pause(Duration::from_millis(10)).await;
        }
        Vec::new()
    }
}

/// The part of a screen that no taskbar has.
fn screen(screen: HMONITOR) -> Option<Screen> {
    let (mut across, mut down) = (0, 0);
    // The scale of the screen now: that of the whole program is from when it started.
    // SAFETY: with places for the answers.
    unsafe { GetDpiForMonitor(screen, MDT_EFFECTIVE_DPI, &mut across, &mut down).ok()? };
    Some(Screen { room: rect(about(screen)?.rcWork), scale: f64::from(across.max(96)) / 96. })
}

fn about(screen: HMONITOR) -> Option<MONITORINFO> {
    let mut about = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    // SAFETY: with a place for the answer, and its size.
    unsafe { GetMonitorInfoW(screen, &mut about) }.as_bool().then_some(about)
}

fn rect(at: RECT) -> Rect {
    let [x, y, width, height] = [at.left, at.top, at.right - at.left, at.bottom - at.top].map(f64::from);
    Rect { x, y, width, height }
}

/// What is drawn of a window can be told by this only.
fn attribute<T: Default>(window: HWND, which: DWMWINDOWATTRIBUTE) -> Option<T> {
    let mut value = T::default();
    // SAFETY: with a place for the answer, and its size.
    unsafe { DwmGetWindowAttribute(window, which, (&raw mut value).cast(), size_of::<T>() as u32).ok()? };
    Some(value)
}

/// The windows that `list` goes through, the one in front first.
fn listed(list: impl FnOnce(WNDENUMPROC, LPARAM)) -> Vec<HWND> {
    unsafe extern "system" fn found(window: HWND, list: LPARAM) -> BOOL {
        // SAFETY: the list is the one below.
        unsafe { (*(list.0 as *mut Vec<HWND>)).push(window) };
        true.into()
    }
    let mut there: Vec<HWND> = Vec::new();
    list(Some(found), LPARAM((&raw mut there) as isize));
    there
}

/// Where a window of this size comes after the last one, which is at `last`, on a screen with this room: beside it,
/// and at the screen's edge again where there is no room for that. Windows itself goes by the scale that the screen
/// had when the user signed in.
fn beside(last: (i32, i32), size: (i32, i32), Screen { room, scale }: Screen) -> (i32, i32) {
    let next = |last: i32, length: i32, from: f64, room: f64| {
        let next = f64::from(last) + BESIDE * scale;
        let fits = next + f64::from(length) * scale <= from + room;
        (if fits { next } else { from }).round() as i32
    };
    (next(last.0, size.0, room.x, room.width), next(last.1, size.1, room.y, room.height))
}

/// A window with the page in it.
pub struct Frame {
    hwnd: HWND,
    /// The page, once WebView2 has made it.
    view: RefCell<Option<web::View>>,
    /// It is to be so when it shows.
    maximized: Cell<bool>,
    script: String,
}

thread_local! {
    static WINDOWS: RefCell<HashMap<isize, Weak<Window>>> = RefCell::default();
}

impl Frame {
    /// One that does not show yet. `script` runs before the page's own.
    pub fn new(app: &App, title: &str, mut place: Place, script: &str) -> Self {
        place.at = place.at.or_else(|| {
            let last = app.windows().pop()?;
            let room = rect(last.screen()?.rcWork);
            Some(beside(last.place().at?, place.size, Screen { room, scale: last.scale() }))
        });
        // It has the scale of the screen where it comes to be.
        let ((left, top), size) = (place.at.unwrap_or((CW_USEDEFAULT, CW_USEDEFAULT)), CW_USEDEFAULT);
        // SAFETY: `heard` is there as long as the program.
        let hwnd = unsafe {
            let program = GetModuleHandleW(None).expect("this program").into();
            const ICON: PCWSTR = PCWSTR(std::ptr::without_provenance(1));
            let class = WNDCLASSW {
                lpfnWndProc: Some(heard),
                hInstance: program,
                hIcon: LoadIconW(Some(program), ICON).unwrap_or_default(),
                hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                hbrBackground: CreateSolidBrush(COLORREF(u32::from_le_bytes([DESK[0], DESK[1], DESK[2], 0]))),
                lpszClassName: w!("WriteThen"),
                ..Default::default()
            };
            // It is there already after the first window.
            RegisterClassW(&class);
            CreateWindowExW(
                Default::default(),
                class.lpszClassName,
                &HSTRING::from(title),
                WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
                left,
                top,
                size,
                size,
                None,
                None,
                Some(class.hInstance),
                None,
            )
        };
        let frame = Self {
            hwnd: hwnd.expect("a window"),
            view: RefCell::default(),
            maximized: Cell::default(),
            // It prints one sheet at a time.
            script: format!("{script}window.writethenHost.sheet = {{}};"),
        };
        frame.go(place);
        frame
    }

    /// Shows it, with the page.
    pub fn start(window: &Rc<Window>) {
        WINDOWS.with_borrow_mut(|all| all.insert(window.hwnd.0 as isize, Rc::downgrade(window)));
        let how = if window.maximized.get() { SW_SHOWMAXIMIZED } else { SW_SHOWNORMAL };
        // SAFETY: it is this window's own.
        let _ = unsafe { ShowWindow(window.hwnd, how) };
        window.present();
        let window = window.clone();
        spawn(async move {
            if let Err(error) = web::begin(&window, &window.script).await
                && unsafe { IsWindow(Some(window.hwnd)) }.as_bool()
            {
                web::tell(&window, &error).await;
                window.close();
            }
        });
    }

    /// Whether it has the keyboard.
    pub fn is_active(&self) -> bool {
        // SAFETY: it only asks.
        unsafe { GetForegroundWindow() == self.hwnd }
    }

    /// Puts it in front, or a dialog of its own if that is open.
    pub fn present(&self) {
        // SAFETY: it is this window's own.
        unsafe {
            if IsIconic(self.hwnd).as_bool() {
                let _ = ShowWindow(self.hwnd, SW_RESTORE);
            }
            let _ = SetForegroundWindow(GetLastActivePopup(self.hwnd));
        }
    }

    pub fn title(&self) -> String {
        title(self.hwnd)
    }

    /// Has a screen reader say something, which the page never asks for here.
    pub fn say(&self, _: &str) {}

    /// How many dots of the screen each of the page's has.
    fn scale(&self) -> f64 {
        // SAFETY: it only asks; so below.
        f64::from(unsafe { GetDpiForWindow(self.hwnd) }.max(96)) / 96.
    }

    /// Puts it somewhere, or where Windows has put it, but on the screen as a whole.
    pub fn go(&self, place: Place) {
        // SAFETY: it is this window's own; so below.
        unsafe {
            if IsZoomed(self.hwnd).as_bool() {
                let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
            }
            // Once it is there it has the scale of that screen.
            for _ in 0..2 {
                let size = [place.size.0, place.size.1].map(|length| f64::from(length) * self.scale());
                let [width, height] = size.map(|length| length.round() as i32);
                let (left, top) = place.at.unwrap_or_else(|| {
                    let (at, screen) =
                        (self.outside(), self.screen().map(|info| info.rcWork).unwrap_or_default());
                    let left = at.left.min(screen.right - width).max(screen.left);
                    (left, at.top.min(screen.bottom - height).max(screen.top))
                });
                let how = SWP_NOZORDER | SWP_NOACTIVATE;
                let _ = SetWindowPos(self.hwnd, None, left, top, width, height, how);
            }
            self.maximized.set(place.maximized);
            if place.maximized && IsWindowVisible(self.hwnd).as_bool() {
                let _ = ShowWindow(self.hwnd, SW_SHOWMAXIMIZED);
            }
        }
    }

    /// Where it is, or goes back to if it is maximized.
    pub fn place(&self) -> Place {
        let mut place = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
        let _ = unsafe { GetWindowPlacement(self.hwnd, &mut place) };
        let [maximized, minimized] = unsafe { [IsZoomed(self.hwnd), IsIconic(self.hwnd)] }.map(BOOL::as_bool);
        let mut at = if maximized || minimized { place.rcNormalPosition } else { self.outside() };
        if let Some(screen) = self.screen().filter(|_| maximized || minimized) {
            // This counts from the corner of the part without a taskbar.
            at.left += screen.rcWork.left - screen.rcMonitor.left;
            at.right += screen.rcWork.left - screen.rcMonitor.left;
            at.top += screen.rcWork.top - screen.rcMonitor.top;
            at.bottom += screen.rcWork.top - screen.rcMonitor.top;
        }
        let [width, height] = [at.right - at.left, at.bottom - at.top]
            .map(|length| (f64::from(length) / self.scale()).round() as i32);
        // One that is minimized may go back to that too.
        let maximized = maximized || minimized && place.flags.contains(WPF_RESTORETOMAXIMIZED);
        Place { at: Some((at.left, at.top)), size: (width, height), maximized }
    }

    /// It rests where it is, which Windows remembers itself.
    pub fn rests(&self) {}

    fn screen(&self) -> Option<MONITORINFO> {
        // SAFETY: it only asks.
        about(unsafe { MonitorFromWindow(self.hwnd, MONITOR_DEFAULTTONEAREST) })
    }

    /// All of it, also the edges that nobody sees, by which the mouse gets hold of it.
    fn outside(&self) -> RECT {
        let mut at = RECT::default();
        // SAFETY: with a rectangle.
        let _ = unsafe { GetWindowRect(self.hwnd, &mut at) };
        at
    }

    /// What is seen of it, with its title, in the dots of the screen.
    pub fn outline(&self) -> Rect {
        rect(attribute(self.hwnd, DWMWA_EXTENDED_FRAME_BOUNDS).unwrap_or_else(|| self.outside()))
    }

    pub fn title_height(&self) -> f64 {
        let mut inside = POINT::default();
        // SAFETY: with a point.
        let _ = unsafe { ClientToScreen(self.hwnd, &mut inside) };
        f64::from(inside.y) - self.outline().y
    }

    /// Lets it be maximized no more.
    pub async fn restore(&self) {
        // SAFETY: it is this window's own.
        unsafe {
            if IsZoomed(self.hwnd).as_bool() {
                let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
            }
        }
    }

    /// Gives it a place on the screen, title and all.
    pub fn put(&self, outline: Rect) {
        // On a screen with another scale the edges are others.
        for _ in 0..2 {
            let (all, seen) = (rect(self.outside()), self.outline());
            let (left, top) = (outline.x - (seen.x - all.x), outline.y - (seen.y - all.y));
            let width = outline.width + all.width - seen.width;
            let height = outline.height + all.height - seen.height;
            let [left, top, width, height] = [left, top, width, height].map(|length| length as i32);
            let how = SWP_NOZORDER | SWP_NOACTIVATE;
            // SAFETY: it is this window's own.
            let _ = unsafe { SetWindowPos(self.hwnd, None, left, top, width, height, how) };
        }
    }

    /// Puts it behind another.
    pub fn go_behind(&self, other: &Window) {
        let how = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
        // SAFETY: both are this program's own.
        let _ = unsafe { SetWindowPos(self.hwnd, Some(other.hwnd), 0, 0, 0, 0, how) };
    }

    /// The room for the page.
    fn inside(&self) -> RECT {
        let mut room = RECT::default();
        let _ = unsafe { GetClientRect(self.hwnd, &mut room) };
        room
    }

    /// Takes it away.
    pub fn destroy(&self) {
        WINDOWS.with_borrow_mut(|all| all.remove(&(self.hwnd.0 as isize)));
        let view = self.view.take();
        // SAFETY: they are this window's own, and gone from `self` or not used any more.
        unsafe {
            if let Some(view) = view {
                view.close();
            }
            let _ = DestroyWindow(self.hwnd);
        }
    }

    /// The names of the computer's fonts.
    pub fn fonts(&self) -> Vec<String> {
        fonts().unwrap_or_default()
    }

    /// Lets the page work out an expression, and waits for it if it is a promise: its value. Null while
    /// there is no page.
    pub async fn run(&self, script: &str) -> Result<Value, String> {
        let view = self.view.borrow().clone();
        match view {
            Some(view) => view.run(script).await,
            None => Ok(Value::Null),
        }
    }

    /// What a message of Windows is to it; nothing if it leaves that to Windows.
    fn hears(window: &Rc<Window>, message: u32, first: WPARAM, second: LPARAM) -> Option<LRESULT> {
        match message {
            // The guide is all paper.
            WM_ERASEBKGND if window.guide => unsafe {
                let white = HBRUSH(GetStockObject(WHITE_BRUSH).0);
                FillRect(HDC(std::ptr::with_exposed_provenance_mut(first.0)), &window.inside(), white);
                return Some(LRESULT(1));
            },
            WM_CLOSE => window.ask_to_close(),
            WM_SETFOCUS => window.focus(),
            WM_QUERYENDSESSION => return Some(LRESULT(window.app.system.held.get().is_none().into())),
            WM_DPICHANGED => {
                // SAFETY: it comes with the place where Windows wants the window now.
                unsafe {
                    let at = *(second.0 as *const RECT);
                    let (width, height) = (at.right - at.left, at.bottom - at.top);
                    let flags = SWP_NOZORDER | SWP_NOACTIVATE;
                    let _ = SetWindowPos(window.hwnd, None, at.left, at.top, width, height, flags);
                }
            }
            WM_SIZE => {
                window.fill();
                window.moved();
                return None;
            }
            WM_MOVE => {
                if let Some(view) = &*window.view.borrow() {
                    let _ = unsafe { view.controller.NotifyParentWindowPositionChanged() };
                }
                window.moved();
                return None;
            }
            _ => return None,
        }
        Some(LRESULT(0))
    }
}

unsafe extern "system" fn heard(hwnd: HWND, message: u32, first: WPARAM, second: LPARAM) -> LRESULT {
    let window = WINDOWS.with_borrow(|all| all.get(&(hwnd.0 as isize))?.upgrade());
    window
        .and_then(|window| Frame::hears(&window, message, first, second))
        // SAFETY: with what Windows has given.
        .unwrap_or_else(|| unsafe { DefWindowProcW(hwnd, message, first, second) })
}

fn title(window: HWND) -> String {
    let mut text = [0; 500];
    // SAFETY: with room for the text.
    let length = unsafe { GetWindowTextW(window, &mut text) };
    String::from_utf16_lossy(&text[..length as usize])
}

fn fonts() -> Done<Vec<String>> {
    let mut names = Vec::new();
    // SAFETY: each text has the room that is told.
    unsafe {
        let factory: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
        let mut fonts = None;
        factory.GetSystemFontCollection(&mut fonts, false)?;
        let fonts = fonts.expect("the fonts");
        for number in 0..fonts.GetFontFamilyCount() {
            let family = fonts.GetFontFamily(number)?.GetFamilyNames()?;
            let (mut at, mut english) = (0, false.into());
            family.FindLocaleName(w!("en-us"), &mut at, &mut english)?;
            let at = if english.as_bool() { at } else { 0 };
            let mut name = vec![0; family.GetStringLength(at)? as usize + 1];
            family.GetString(at, &mut name)?;
            names.push(String::from_utf16_lossy(&name[..name.len() - 1]));
        }
    }
    Ok(names)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_and_paths() {
        let file = Path::new(r"C:\Letters and more\Résumé 100%.wn");
        let there = address(file).unwrap();
        assert!(there.starts_with("file:///C:/Letters%20and%20more/"), "{there}");
        assert_eq!(path(&there).as_deref(), Some(file));
        let shared = Path::new(r"\\server\letters\a.wn");
        assert_eq!(path(&address(shared).unwrap()).as_deref(), Some(shared));
    }

    #[test]
    fn a_new_window_is_beside_the_last() {
        let room = Rect { x: 0., y: 0., width: 1920., height: 1008. };
        let beside = |last, scale| super::beside(last, (860, 600), Screen { room, scale });
        assert_eq!(beside((38, 10), 1.), (64, 36));
        // As far for the eye where everything is larger.
        assert_eq!(beside((38, 10), 1.5), (77, 49));
        // To the right there is room for another, below there is none; and then not there either.
        assert_eq!(beside((530, 100), 1.5), (569, 0));
        assert_eq!(beside((600, 0), 1.5), (0, 39));
    }

    #[test]
    fn a_window_has_the_colour_of_its_page() {
        let [red, green, blue] = DESK;
        let colour = format!("background: #{red:02x}{green:02x}{blue:02x};");
        let mut lines = include_str!("../../../web/page/style.css").lines();
        assert!(lines.any(|line| line.starts_with("#desk {") && line.contains(&colour)), "no {colour}");
    }

    #[test]
    fn what_was_written_outlives_a_package() {
        let folder = crate::files::tests::Folder::new("package");
        let there =
            |packaged| arranged(packaged, folder.0.join("roaming"), folder.0.join("local"), &folder.0);
        let write = |path: PathBuf, text: &str| {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        };
        let read = |path: PathBuf| fs::read_to_string(path).unwrap_or_default();
        let before @ [_, data, _, unsaved] = &there(false);
        write(data.join("preferences.json"), "preferences");
        write(data.join("learned-words"), "words");
        write(unsaved.join("lock"), "");
        write(unsaved.join("7-0/1.wn"), "a letter");
        move_in(before).unwrap();
        assert_eq!(read(unsaved.join("7-0/1.wn")), "a letter", "without a package all stays");

        let packaged @ [config, data, state, unsaved] = &there(true);
        assert_eq!([config, state], [&before[0], &before[2]]);
        assert!([data, unsaved].iter().all(|kept| kept.starts_with(folder.0.join(".writethen"))));
        move_in(packaged).unwrap();
        assert_eq!(read(data.join("learned-words")), "words");
        assert!(before[1].join("learned-words").is_file() && !data.join("preferences.json").exists());
        assert_eq!(read(unsaved.join("7-0/1.wn")), "a letter");
        assert!(!before[3].join("7-0").exists(), "it is brought back once");

        // The other program goes on with the same words, and its copies are found too.
        assert_eq!(there(false), there(true));
        write(data.join("learned-words"), "more words");
        write(before[3].join("8-0/1.wn"), "another");
        let busy = fs::File::create(before[3].join("8-0/lock")).unwrap();
        move_in(packaged).unwrap();
        assert_eq!(read(before[3].join("8-0/1.wn")), "another", "its program still runs");
        drop(busy);
        move_in(packaged).unwrap();
        assert_eq!(read(unsaved.join("8-0/1.wn")), "another");
        assert_eq!(read(data.join("learned-words")), "more words");
    }

    #[test]
    fn times_and_fonts() {
        let time = clock(Duration::from_secs(1_000_000_000)).unwrap();
        // It was 40 seconds past a minute.
        assert!(time.contains(char::is_numeric) && !time.contains("40"), "{time}");
        assert!(fonts().unwrap().iter().any(|name| name == "Arial"));
    }
}
