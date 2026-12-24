//! What Windows gives the program: windows of its own, with WebView2 for the page. linux/mod.rs has the
//! same names for Linux.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::env;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::rc::{Rc, Weak};
use std::time::Duration;

use serde_json::Value;
use windows::Win32::Foundation::{
    FILETIME, HWND, LPARAM, LRESULT, MAX_PATH, POINT, RECT, SYSTEMTIME, WPARAM,
};
use windows::Win32::Globalization::{GetTimeFormatEx, TIME_NOSECONDS};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FACTORY_TYPE_SHARED, DWriteCreateFactory, IDWriteFactory,
};
use windows::Win32::Graphics::Gdi::{
    GetStockObject, HBRUSH, MONITOR_DEFAULTTOPRIMARY, MonitorFromPoint, WHITE_BRUSH,
};
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Ole::OleInitialize;
use windows::Win32::System::Shutdown::{ShutdownBlockReasonCreate, ShutdownBlockReasonDestroy};
use windows::Win32::System::Time::{FileTimeToSystemTime, SystemTimeToTzSpecificLocalTime};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, GetDpiForWindow, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Shell::{
    ASSOCF_NONE, ASSOCSTR_CONTENTTYPE, AssocQueryStringW, FOLDERID_Documents, KF_FLAG_DEFAULT,
    PathCreateFromUrlW, SHARD_PATHW, SHAddToRecentDocs, SHGetKnownFolderPath, ShellExecuteW,
    UrlCreateFromPathW,
};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCWSTR, PWSTR, Result as Done, w};

use crate::kept::Kept;
use crate::window::{App, Window};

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
    let [_, _, state] = folders();
    let Some(first) = First::new(&state, &files) else { return ExitCode::SUCCESS };
    let app = App::new(Program::new(state.join("web")), Kept::new(), false);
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
    turns::until(|| app.windows().is_empty() && Rc::strong_count(&busy) == 1);
    ExitCode::SUCCESS
}

/// The folders for preferences, for data and for what the program notes for itself.
pub fn folders() -> [PathBuf; 3] {
    let own = |name: &str, usual: &str| {
        let folder = env::var_os(name).map(PathBuf::from).filter(|folder| folder.is_absolute());
        folder.unwrap_or_else(|| home().join(usual)).join("WriteThen")
    };
    let roaming = own("APPDATA", r"AppData\Roaming");
    [roaming.clone(), roaming, own("LOCALAPPDATA", r"AppData\Local")]
}

pub fn documents() -> Option<PathBuf> {
    // SAFETY: the text is this program's to free.
    unsafe {
        let path = SHGetKnownFolderPath(&FOLDERID_Documents, KF_FLAG_DEFAULT, None).ok()?;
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

    /// The part of the screen that windows have, in the page's dots.
    pub fn room(&self) -> Option<(i32, i32)> {
        let room = room();
        // The scale of the screen now: that of the whole program is from when it started.
        let (mut across, mut down) = (0, 0);
        // SAFETY: with places for the answers.
        unsafe {
            let screen = MonitorFromPoint(POINT::default(), MONITOR_DEFAULTTOPRIMARY);
            GetDpiForMonitor(screen, MDT_EFFECTIVE_DPI, &mut across, &mut down).ok()?;
        }
        let dots = |length: i32| (length * 96) / across.max(96) as i32;
        Some((dots(room.right - room.left), dots(room.bottom - room.top)))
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
                let _ = ShutdownBlockReasonCreate(now, w!("A document has changes that are not saved."));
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

/// The part of the screen that no taskbar has.
fn room() -> RECT {
    let mut room = RECT::default();
    // SAFETY: a rectangle is what it gives.
    let _ = unsafe {
        SystemParametersInfoW(SPI_GETWORKAREA, 0, Some((&raw mut room).cast()), Default::default())
    };
    room
}

/// A window with the page in it.
pub struct Frame {
    hwnd: HWND,
    /// The page, once WebView2 has made it.
    view: RefCell<Option<web::View>>,
    maximized: bool,
    script: String,
}

thread_local! {
    static WINDOWS: RefCell<HashMap<isize, Weak<Window>>> = RefCell::default();
}

impl Frame {
    /// One that does not show yet. `script` runs before the page's own.
    pub fn new(_: &App, title: &str, (width, height, maximized): (i32, i32, bool), script: &str) -> Self {
        // SAFETY: `heard` is there as long as the program.
        let hwnd = unsafe {
            let program = GetModuleHandleW(None).expect("this program").into();
            const ICON: PCWSTR = PCWSTR(std::ptr::without_provenance(1));
            let class = WNDCLASSW {
                lpfnWndProc: Some(heard),
                hInstance: program,
                hIcon: LoadIconW(Some(program), ICON).unwrap_or_default(),
                hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                hbrBackground: HBRUSH(GetStockObject(WHITE_BRUSH).0),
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
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                None,
                None,
                Some(class.hInstance),
                None,
            )
        };
        let frame = Self {
            hwnd: hwnd.expect("a window"),
            view: RefCell::default(),
            maximized,
            // It prints one sheet at a time.
            script: format!("{script}window.writethenHost.sheet = {{}};"),
        };
        frame.resize(width, height);
        frame
    }

    /// Shows it, with the page.
    pub fn start(window: &Rc<Window>) {
        WINDOWS.with_borrow_mut(|all| all.insert(window.hwnd.0 as isize, Rc::downgrade(window)));
        let how = if window.maximized { SW_SHOWMAXIMIZED } else { SW_SHOWNORMAL };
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

    /// How many dots of the screen each of the page's has.
    fn scale(&self) -> f64 {
        // SAFETY: it only asks; so below.
        f64::from(unsafe { GetDpiForWindow(self.hwnd) }.max(96)) / 96.
    }

    /// Gives it a size in the page's dots, on the screen as a whole.
    fn resize(&self, width: i32, height: i32) {
        let [width, height] = [width, height].map(|length| (f64::from(length) * self.scale()).round() as i32);
        let (mut at, screen) = (RECT::default(), room());
        // SAFETY: it is this window's own.
        unsafe {
            let _ = GetWindowRect(self.hwnd, &mut at);
            let left = at.left.min(screen.right - width).max(screen.left);
            let top = at.top.min(screen.bottom - height).max(screen.top);
            let _ = SetWindowPos(self.hwnd, None, left, top, width, height, SWP_NOZORDER | SWP_NOACTIVATE);
        }
    }

    /// The size it has, or goes back to if it is maximized.
    pub fn size(&self) -> (i32, i32, bool) {
        let mut place = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
        let _ = unsafe { GetWindowPlacement(self.hwnd, &mut place) };
        let at = place.rcNormalPosition;
        let [width, height] = [at.right - at.left, at.bottom - at.top]
            .map(|length| (f64::from(length) / self.scale()).round() as i32);
        // One that is minimized may go back to that too.
        let maximized = unsafe { IsZoomed(self.hwnd) }.as_bool()
            || place.showCmd == SW_SHOWMINIMIZED.0 as u32 && place.flags.contains(WPF_RESTORETOMAXIMIZED);
        (width, height, maximized)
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
    fn hears(window: &Rc<Window>, message: u32, second: LPARAM) -> Option<LRESULT> {
        match message {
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
                return None;
            }
            WM_MOVE => {
                if let Some(view) = &*window.view.borrow() {
                    let _ = unsafe { view.controller.NotifyParentWindowPositionChanged() };
                }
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
        .and_then(|window| Frame::hears(&window, message, second))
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
    fn times_and_fonts() {
        let time = clock(Duration::from_secs(1_000_000_000)).unwrap();
        // It was 40 seconds past a minute.
        assert!(time.contains(char::is_numeric) && !time.contains("40"), "{time}");
        assert!(fonts().unwrap().iter().any(|name| name == "Arial"));
    }
}
