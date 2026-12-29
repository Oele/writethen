//! The self-test on Windows: keys and the mouse come as Windows gives them, and the dialogs are its own.
//! .github/workflows/check.yml starts it.

use std::cell::Cell;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitCode};
use std::rc::Rc;
use std::time::Instant;

use serde_json::json;
use windows::Data::Pdf::PdfPageRenderOptions;
use windows::Storage::Streams::InMemoryRandomAccessStream;
use windows::Win32::Devices::Display::{
    DISPLAYCONFIG_DEVICE_INFO_HEADER, DISPLAYCONFIG_DEVICE_INFO_TYPE, DISPLAYCONFIG_PATH_INFO,
    DisplayConfigGetDeviceInfo, DisplayConfigSetDeviceInfo, QDC_ONLY_ACTIVE_PATHS, QueryDisplayConfig,
};
use windows::Win32::Foundation::{HWND, LPARAM, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BitBlt, CAPTUREBLT, CDS_FULLSCREEN, ChangeDisplaySettingsW, ClientToScreen, CreateCompatibleBitmap,
    CreateCompatibleDC, DEVMODEW, DISP_CHANGE_SUCCESSFUL, DM_PELSHEIGHT, DM_PELSWIDTH, DeleteDC,
    DeleteObject, GetDC, ReleaseDC, SRCCOPY, SelectObject,
};
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_WICPixelFormat8bppGray, IWICImagingFactory, WICConvertBitmapSource,
    WICDecodeMetadataCacheOnDemand,
};
use windows::Win32::Graphics::Printing::GetDefaultPrinterW;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, IDataObject, IStream};
use windows::Win32::System::Ole::{DROPEFFECT_COPY, DROPEFFECT_LINK, OleInitialize};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::System::WinRT::CreateStreamOverRandomAccessStream;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::{
    BHID_DataObject, ILCreateFromPathW, ILFree, SHCreateShellItemArrayFromIDLists, SHDoDragDrop,
};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PWSTR, w};

use super::print::{self, Chosen};
use super::{Program, clipboard, listed, spawn, title, turns};
use crate::kept::Kept;
use crate::places::Place;
use crate::selftest::{PATIENCE, Pages, Printed, Sheet, Test, copies, pause};
use crate::window::{App, Window};
use crate::words::say;

pub fn run(folder: PathBuf) -> ExitCode {
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("a folder for the self-test");
    let folder = std::path::absolute(folder).expect("that folder");
    let test = Test {
        app: App::new(Program::new(folder.join("web")), Kept::within(&folder.join("kept")), true),
        folder,
        wrong: Cell::default(),
        pictures: Cell::default(),
    };
    let right = Rc::new(Cell::new(None));
    let result = right.clone();
    spawn(async move {
        test.everything().await;
        result.set(Some(test.told()));
    });
    turns::until(|| right.get().is_some());
    if right.get() == Some(true) { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

/// The windows on the screen that `list` goes through, with the names of their classes; the one in front
/// first.
fn shown(list: impl FnOnce(WNDENUMPROC, LPARAM)) -> Vec<(HWND, String)> {
    let class = |window| {
        let mut class = [0; 40];
        // SAFETY: with room for the name; so below.
        let length = unsafe { GetClassNameW(window, &mut class) } as usize;
        (window, String::from_utf16_lossy(&class[..length]))
    };
    let there = listed(list).into_iter().filter(|window| unsafe { IsWindowVisible(*window) }.as_bool());
    there.map(class).collect()
}

/// The dialogs of Windows that are open.
fn open_dialogs() -> Vec<HWND> {
    // SAFETY: it is done with the list when it returns; so below.
    let own = shown(|found, list| unsafe {
        let _ = EnumThreadWindows(GetCurrentThreadId(), found, list);
    });
    // What Windows calls the class of all dialogs.
    own.into_iter().filter(|(_, class)| class == "#32770").map(|(window, _)| window).collect()
}

/// The windows of another process of this program.
fn windows_of(process: u32) -> Vec<HWND> {
    let all = shown(|found, list| unsafe {
        let _ = EnumWindows(found, list);
    });
    let its = |window: &HWND| {
        let mut its = 0;
        unsafe { GetWindowThreadProcessId(*window, Some(&mut its)) };
        its == process
    };
    all.into_iter().filter(|(_, class)| class == "WriteThen").map(|(window, _)| window).filter(its).collect()
}

/// Drags files from a window of its own once the mouse is pressed on it, until that is let go. It has a loop
/// for messages, so not on the thread with the windows.
fn dragged(files: &[HSTRING]) -> windows::core::Result<()> {
    // SAFETY: all is this thread's own, and there until it is done.
    unsafe {
        OleInitialize(None)?;
        // So that a click in it is its own.
        const HEARS_THE_MOUSE: WINDOW_STYLE = WINDOW_STYLE(0x100);
        let how = WS_POPUP | WS_VISIBLE | WS_BORDER | HEARS_THE_MOUSE;
        let (class, title) = (w!("STATIC"), w!("Files"));
        let from = CreateWindowExW(WS_EX_TOPMOST, class, title, how, 0, 0, 120, 40, None, None, None, None)?;
        let mut message = MSG::default();
        while GetMessageW(&mut message, None, 0, 0).0 > 0 && message.message != WM_LBUTTONDOWN {
            DispatchMessageW(&message);
        }
        let items: Vec<_> = files.iter().map(|file| ILCreateFromPathW(file).cast_const()).collect();
        let data = SHCreateShellItemArrayFromIDLists(&items)
            .and_then(|all| all.BindToHandler::<_, IDataObject>(None, &BHID_DataObject));
        items.into_iter().for_each(|item| ILFree(Some(item)));
        let done = SHDoDragDrop(Some(from), &data?, None, DROPEFFECT_COPY | DROPEFFECT_LINK);
        DestroyWindow(from)?;
        done.map(|_| ())
    }
}

/// By how many steps of 25 % the screen shows everything larger, once it does so by `new` steps. Nothing
/// documented tells or sets this; the Settings of Windows do it so.
fn enlarged(new: Option<i32>) -> Option<i32> {
    #[repr(C)]
    struct Steps {
        about: DISPLAYCONFIG_DEVICE_INFO_HEADER,
        /// From what Windows recommends: the fewest, those now, and the most; or the new ones.
        values: [i32; 3],
    }
    const GET: i32 = -3;
    const SET: i32 = -4;
    let (mut paths, mut modes) = ([DISPLAYCONFIG_PATH_INFO::default(); 8], [Default::default(); 16]);
    let (mut count, mut others) = (paths.len() as u32, modes.len() as u32);
    // SAFETY: each has the room that is told.
    unsafe {
        let (path, mode) = (paths.as_mut_ptr(), modes.as_mut_ptr());
        QueryDisplayConfig(QDC_ONLY_ACTIVE_PATHS, &mut count, path, &mut others, mode, None).ok().ok()?;
        let screen = paths[..count as usize].first()?.sourceInfo;
        let steps = |what, size, values| Steps {
            about: DISPLAYCONFIG_DEVICE_INFO_HEADER {
                r#type: DISPLAYCONFIG_DEVICE_INFO_TYPE(what),
                size,
                adapterId: screen.adapterId,
                id: screen.id,
            },
            values,
        };
        let mut now = steps(GET, 32, [0; 3]);
        let known = DisplayConfigGetDeviceInfo((&raw mut now).cast()) == 0;
        let [fewest, before, _] = now.values;
        let set = |new| {
            let new = steps(SET, 24, [new + fewest, 0, 0]);
            DisplayConfigSetDeviceInfo((&raw const new).cast()) == 0
        };
        (known && new.is_none_or(set)).then_some(new.unwrap_or(before - fewest))
    }
}

/// Gives the screen this many dots for as long as the self-test wants, or its own again.
fn screen(size: Option<(u32, u32)>) -> bool {
    let mode = size.map(|(width, height)| DEVMODEW {
        dmSize: size_of::<DEVMODEW>() as u16,
        dmFields: DM_PELSWIDTH | DM_PELSHEIGHT,
        dmPelsWidth: width,
        dmPelsHeight: height,
        ..Default::default()
    });
    let how = if mode.is_some() { CDS_FULLSCREEN } else { Default::default() };
    // SAFETY: with a mode that is there until it returns.
    unsafe {
        ChangeDisplaySettingsW(mode.as_ref().map(|mode| mode as *const _), how) == DISP_CHANGE_SUCCESSFUL
    }
}

/// Clicks on a point of a window.
fn click(window: HWND, at: impl FnOnce(RECT) -> (i32, i32)) {
    let mut place = RECT::default();
    // SAFETY: with a rectangle.
    unsafe {
        let _ = GetWindowRect(window, &mut place);
        let (x, y) = at(place);
        let _ = SetCursorPos(x, y);
    }
    send(&[mouse(MOUSEEVENTF_LEFTDOWN), mouse(MOUSEEVENTF_LEFTUP)]);
}

/// What Windows shows of a PDF file, a dot for each point. It waits.
fn looked_at(pdf: &[u8]) -> windows::core::Result<Printed> {
    let (page, pages) = print::first_page(pdf)?;
    let size = page.Size()?;
    let size = [size.Width, size.Height].map(|length| f64::from(length) * 0.75);
    let [width, height] = size.map(|length| length.round() as u32);
    let how = PdfPageRenderOptions::new()?;
    how.SetDestinationWidth(width)?;
    how.SetDestinationHeight(height)?;
    let picture = InMemoryRandomAccessStream::new()?;
    page.RenderWithOptionsToStreamAsync(&picture, &how)?.join()?;
    // SAFETY: with as much room as is told.
    unsafe {
        let factory: IWICImagingFactory =
            CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let picture: IStream = CreateStreamOverRandomAccessStream(&picture)?;
        let picture =
            factory.CreateDecoderFromStream(&picture, std::ptr::null(), WICDecodeMetadataCacheOnDemand)?;
        let picture = WICConvertBitmapSource(&GUID_WICPixelFormat8bppGray, &picture.GetFrame(0)?)?;
        let mut light = vec![0; (width * height) as usize];
        picture.CopyPixels(std::ptr::null(), width, &mut light)?;
        let first = Sheet { width: width as usize, light };
        Ok(Printed { pages: pages as usize, size: size.into(), first })
    }
}

fn send(inputs: &[INPUT]) {
    // SAFETY: a list with its length.
    unsafe { SendInput(inputs, size_of::<INPUT>() as i32) };
}

fn key(code: VIRTUAL_KEY, up: bool) -> INPUT {
    let mut flags = KEYBD_EVENT_FLAGS::default();
    if [VK_LEFT, VK_RIGHT, VK_UP, VK_DOWN, VK_HOME, VK_END, VK_DELETE].contains(&code) {
        flags |= KEYEVENTF_EXTENDEDKEY;
    }
    if up {
        flags |= KEYEVENTF_KEYUP;
    }
    // SAFETY: it only asks.
    let scan = unsafe { MapVirtualKeyW(code.0.into(), MAPVK_VK_TO_VSC) } as u16;
    let ki = KEYBDINPUT { wVk: code, wScan: scan, dwFlags: flags, ..Default::default() };
    INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki } }
}

/// A character without a key.
fn unit(unit: u16, up: bool) -> INPUT {
    let flags = if up { KEYEVENTF_UNICODE | KEYEVENTF_KEYUP } else { KEYEVENTF_UNICODE };
    let ki = KEYBDINPUT { wScan: unit, dwFlags: flags, ..Default::default() };
    INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki } }
}

fn mouse(flags: MOUSE_EVENT_FLAGS) -> INPUT {
    INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 { mi: MOUSEINPUT { dwFlags: flags, ..Default::default() } },
    }
}

/// The names that the steps have for keys.
fn named(name: &str) -> VIRTUAL_KEY {
    match name {
        "ctrl" => VK_CONTROL,
        "shift" => VK_SHIFT,
        "alt" => VK_MENU,
        "Return" => VK_RETURN,
        "Tab" => VK_TAB,
        "Escape" => VK_ESCAPE,
        "BackSpace" => VK_BACK,
        "Home" => VK_HOME,
        "End" => VK_END,
        "Delete" => VK_DELETE,
        "Right" => VK_RIGHT,
        "Left" => VK_LEFT,
        "Down" => VK_DOWN,
        "period" => VK_OEM_PERIOD,
        "comma" => VK_OEM_COMMA,
        "equal" => VK_OEM_PLUS,
        "minus" => VK_OEM_MINUS,
        "KP_Add" => VK_ADD,
        _ if name.len() > 1 => {
            let number: Option<u16> = name.strip_prefix('F').and_then(|number| number.parse().ok());
            VIRTUAL_KEY(VK_F1.0 - 1 + number.expect("a key with a name that is known here"))
        }
        _ => VIRTUAL_KEY(name.to_uppercase().as_bytes()[0].into()),
    }
}

impl Test {
    /// Whether Windows is told not to log out.
    pub async fn holds(&self, what: &str, wanted: bool) {
        self.becomes(what, wanted, async || {
            self.app.windows().iter().any(|window| {
                // SAFETY: the question that Windows asks, and nothing more.
                unsafe { SendMessageW(window.hwnd, WM_QUERYENDSESSION, None, None) }.0 == 0
            })
        })
        .await;
    }

    pub async fn front(&self, window: &Window) {
        self.becomes("the window has the keyboard", true, async || {
            if !window.is_active() {
                window.present();
                pause(100).await;
            }
            // Windows does not let a program come forward by itself that the user was not in.
            if !window.is_active() {
                click(window.hwnd, |place| (place.left + 200, place.top + 15));
            }
            window.is_active() && window.run("document.hasFocus()").await == Ok(json!(true))
        })
        .await;
    }

    /// A picture of the whole screen.
    pub async fn picture(&self, name: &str) -> PathBuf {
        pause(400).await;
        let number = self.pictures.get() + 1;
        self.pictures.set(number);
        let file = self.folder.join(format!("{number:02}-{name}.png"));
        // SAFETY: what is made here goes here.
        let png = unsafe {
            let (width, height) = (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
            let screen = GetDC(None);
            let (memory, bitmap) =
                (CreateCompatibleDC(Some(screen)), CreateCompatibleBitmap(screen, width, height));
            let before = SelectObject(memory, bitmap.into());
            let done = BitBlt(memory, 0, 0, width, height, Some(screen), 0, 0, SRCCOPY | CAPTUREBLT);
            SelectObject(memory, before);
            let png = done.and_then(|()| clipboard::png(bitmap));
            let _ = DeleteObject(bitmap.into());
            let _ = DeleteDC(memory);
            ReleaseDC(None, screen);
            png
        };
        fs::write(&file, png.expect("a picture of the screen")).expect("a picture saved");
        file
    }

    pub async fn type_line(&self, line: &str) {
        for letter in line.encode_utf16() {
            // SAFETY: it only asks.
            let [code, shifts] = unsafe { VkKeyScanW(letter) }.to_le_bytes();
            if shifts > 1 {
                send(&[unit(letter, false), unit(letter, true)]);
            } else {
                let code = VIRTUAL_KEY(code.into());
                let shift = |up| (shifts == 1).then(|| key(VK_SHIFT, up));
                let keys = [shift(false), Some(key(code, false)), Some(key(code, true)), shift(true)];
                send(&keys.into_iter().flatten().collect::<Vec<_>>());
            }
            pause(4).await;
        }
    }

    pub async fn press(&self, keys: &[&str]) {
        for held in keys {
            let codes: Vec<_> = held.split('+').map(named).collect();
            let down = codes.iter().map(|code| key(*code, false));
            send(&down.chain(codes.iter().rev().map(|code| key(*code, true))).collect::<Vec<_>>());
            pause(20).await;
        }
    }

    /// Brings the mouse to a point of a window's page.
    async fn point_at(&self, window: &Window, across: f64, down: f64) {
        let mut at = POINT { x: (across * window.scale()) as i32, y: (down * window.scale()) as i32 };
        // SAFETY: with a point.
        unsafe {
            let _ = ClientToScreen(window.hwnd, &mut at);
            let _ = SetCursorPos(at.x, at.y);
        }
        pause(20).await;
    }

    /// Clicks on a point of a window's page.
    pub async fn click_at(&self, window: &Window, across: f64, down: f64) {
        self.point_at(window, across, down).await;
        send(&[mouse(MOUSEEVENTF_LEFTDOWN), mouse(MOUSEEVENTF_LEFTUP)]);
    }

    pub async fn right_click_at(&self, window: &Window, across: f64, down: f64) {
        self.point_at(window, across, down).await;
        send(&[mouse(MOUSEEVENTF_RIGHTDOWN), mouse(MOUSEEVENTF_RIGHTUP)]);
    }

    /// Drags with the mouse from one point of a window's page to another.
    pub async fn pull(&self, window: &Window, from: [f64; 2], to: [f64; 2]) {
        self.point_at(window, from[0], from[1]).await;
        send(&[mouse(MOUSEEVENTF_LEFTDOWN)]);
        for part in [0.5, 1.] {
            pause(100).await;
            let [across, down] = [0, 1].map(|n| from[n] + (to[n] - from[n]) * part);
            self.point_at(window, across, down).await;
        }
        pause(100).await;
        send(&[mouse(MOUSEEVENTF_LEFTUP)]);
    }

    /// Turns the wheel a notch away from the hand over a point of a window's page, with Control held.
    pub async fn wheel_with_control(&self, window: &Window, at: [f64; 2]) {
        self.point_at(window, at[0], at[1]).await;
        let mut notch = mouse(MOUSEEVENTF_WHEEL);
        notch.Anonymous.mi.mouseData = WHEEL_DELTA;
        send(&[key(VK_CONTROL, false), notch]);
        pause(100).await;
        send(&[key(VK_CONTROL, true)]);
    }

    /// Waits for a dialog with one of these titles, or with any, and until it has the keyboard.
    async fn dialog(&self, titles: &[&str]) {
        let start = Instant::now();
        loop {
            // SAFETY: it only asks.
            let front = unsafe { GetForegroundWindow() };
            // The one that asks for a file to print to may be another process's.
            let right = if titles.is_empty() {
                open_dialogs().contains(&front)
            } else {
                titles.contains(&title(front).as_str()) && front != HWND::default()
            };
            if right {
                // It fills its list of files first.
                return pause(700).await;
            }
            if start.elapsed() > PATIENCE {
                self.picture("no-dialog").await;
                let there: Vec<_> = open_dialogs().into_iter().chain([front]).map(title).collect();
                panic!("WRONG a dialog opens: {there:?} instead of {titles:?}");
            }
            pause(40).await;
        }
    }

    async fn no_dialog(&self) {
        self.becomes("the dialog is gone", 0, async || open_dialogs().len()).await;
    }

    /// Chooses a file in the dialog that opens.
    pub async fn choose(&self, path: &Path) {
        self.dialog(&[]).await;
        self.type_line(path.to_str().expect("a name to type")).await;
        self.press(&["Return"]).await;
        self.no_dialog().await;
    }

    /// Fills in the Save As… dialog, and answers its question about a file that is there.
    pub async fn save_as(&self, name: Option<&str>, kind: usize, replace: Option<bool>) {
        self.dialog(&["Save As"]).await;
        if let Some(name) = name {
            // The name is selected. In quotes it stays as it is, also where nothing opens such files.
            let quote = if name.contains('.') { "\"" } else { "" };
            self.type_line(&format!("{quote}{name}{quote}")).await;
        }
        // With an extension of its own it says the type itself.
        if !name.is_some_and(|name| name.contains('.')) {
            // The list of types opens, and Return closes it. That of the document's own file is chosen in it.
            self.press(&["alt+t", "alt+Down"]).await;
            pause(400).await;
            self.press(&["Home"]).await;
            self.press(&vec!["Down"; kind]).await;
            if kind == 1 {
                self.picture("save-as").await;
            }
            self.press(&["Return"]).await;
            pause(200).await;
        }
        self.press(&["Return"]).await;
        if let Some(replace) = replace {
            self.dialog(&["Confirm Save As"]).await;
            self.expect(true, "it asks whether to replace the file");
            self.press(&[if replace { "alt+y" } else { "alt+n" }]).await;
            if !replace {
                self.dialog(&["Save As"]).await;
                self.press(&["Escape"]).await;
            }
        }
        self.no_dialog().await;
    }

    /// A dialog for files opens, with that title, or goes.
    pub async fn file_dialog(&self, named: Option<&str>) {
        match named {
            Some(named) => self.dialog(&[named]).await,
            None => self.no_dialog().await,
        }
    }

    /// Answers the question that the program asks without its page, once it is there. Windows does not tell
    /// what is in it.
    pub async fn decide(&self, yes: bool, _: &str) {
        self.dialog(&["WriteThen"]).await;
        self.picture("no-answer").await;
        if yes {
            // The letter that is underlined on the button.
            let close = say("_Close").to_lowercase();
            let letter = close.split('_').nth(1).and_then(|rest| rest.chars().next());
            self.press(&[&format!("alt+{}", letter.expect("a letter for the button"))]).await;
        } else {
            self.press(&["Escape"]).await;
        }
        self.no_dialog().await;
    }

    /// Closes a window as its title bar does.
    pub fn close(&self, window: &Window) {
        // SAFETY: at worst the window is gone.
        let _ =
            unsafe { PostMessageW(Some(window.hwnd), WM_SYSCOMMAND, WPARAM(SC_CLOSE as usize), LPARAM(0)) };
    }

    pub async fn resize(&self, window: &Window, width: i32, height: i32) {
        window.go(Place { at: None, size: (width, height), maximized: false });
        self.becomes("a small window", (width, height), async || window.place().size).await;
    }

    /// Ends the page of a window as a fault in it would.
    pub fn end_page(&self, window: &Window) {
        let view = window.view.borrow().clone().expect("a page");
        spawn(async move { drop(view.call(w!("Page.crash"), &json!({})).await) });
    }

    /// Another program copies a text.
    pub fn copied_elsewhere(&self, text: &str) {
        clipboard::elsewhere::put(None, text).expect("the clipboard");
    }

    /// The same with RTF, which has a zero behind it.
    pub fn rich_elsewhere(&self, rtf: &'static [u8], text: &'static str) {
        clipboard::elsewhere::put(Some(rtf), text).expect("the clipboard");
    }

    /// Files, as the Explorer does it.
    pub fn files_elsewhere(&self, files: &[&Path]) {
        clipboard::elsewhere::put_files(files).expect("the clipboard");
    }

    /// The picture that other programs find there, as a PNG file.
    pub async fn copied_picture(&self) -> Option<Vec<u8>> {
        clipboard::elsewhere::png()
    }

    /// The RTF that other programs find on the clipboard.
    pub async fn rtf(&self) -> String {
        clipboard::elsewhere::rtf().unwrap_or_default()
    }

    /// Prints with the dialog of Windows, all pages or some of them, to a file that is asked for in its turn.
    pub async fn printed(&self, window: &Rc<Window>, name: &str, pages: Pages) -> Printed {
        let file = self.folder.join(name).with_extension("pdf");
        let printer =
            Chosen::named("Microsoft Print to PDF", "PORTPROMPT:").expect("a printer for PDF files");
        *self.app.system.printing.chosen.borrow_mut() = printer;
        self.front(window).await;
        self.press(&["ctrl+p"]).await;
        self.dialog(&["Print"]).await;
        match pages {
            Pages::All => {}
            Pages::From(first, last) => {
                self.press(&["alt+g"]).await;
                self.type_line(&format!("{first}-{last}")).await;
            }
            Pages::OddBackwards => self.press(&["ctrl+Tab", "alt+o", "alt+r"]).await,
        }
        self.picture(&format!("print-{name}")).await;
        window.ask_to_close();
        pause(300).await;
        self.windows(1).await;
        self.press(&["Return"]).await;
        self.dialog(&["Save Print Output As"]).await;
        self.type_line(file.to_str().expect("a name to type")).await;
        self.press(&["Return"]).await;
        self.becomes("a PDF file", true, async || {
            fs::read(&file).is_ok_and(|pdf| pdf.trim_ascii_end().ends_with(b"%%EOF"))
        })
        .await;
        turns::aside(move || looked_at(&fs::read(file)?))
            .await
            .expect("a look")
            .expect("a PDF file with a page")
    }

    /// The first time it asks Windows for a printer, to choose the document's paper for that one.
    fn usual_printer(&self, window: &Window) {
        let mut name = [0u16; 256];
        let mut room = name.len() as u32;
        // SAFETY: it has as much room as it is told.
        let is_there = unsafe { GetDefaultPrinterW(Some(PWSTR(name.as_mut_ptr())), &mut room) }.as_bool();
        let name = is_there.then(|| HSTRING::from_wide(&name[..room as usize - 1]));
        let usual = Chosen::usual(window.hwnd).printer().map(|[printer, _]| printer);
        self.expect(usual == name, &format!("prints with {usual:?}, and Windows with {name:?}"));
    }

    /// The dialog's own tab can leave no page at all.
    async fn no_even_page(&self, window: &Rc<Window>) {
        self.front(window).await;
        self.press(&["ctrl+p"]).await;
        self.dialog(&["Print"]).await;
        self.press(&["ctrl+Tab", "alt+e"]).await;
        self.picture("print-even").await;
        self.press(&["Return"]).await;
        self.answer(window, "Nothing was printed: there is no such page.", "OK").await;
        // What asked for it hears of that, and nothing else is wrong.
        self.page(window, "which the page was told", "faults.length === 1 || faults", json!(true)).await;
        self.page(window, "and that is all", "faults.splice(0).length < 2", json!(true)).await;
    }

    /// Puts a file into the document, where its insertion point is.
    pub async fn put_in(&self, window: &Rc<Window>, file: &Path) {
        self.menu(window, "File", "Insert Document/Graphic…").await;
        self.choose(file).await;
    }

    /// Drags files with the mouse from a window of another program, as far as WriteThen can tell.
    pub async fn drag(&self, onto: &Window, files: &[&Path]) {
        let files: Vec<_> = files.iter().map(|file| HSTRING::from(*file)).collect();
        let done = Rc::new(Cell::new(None));
        let told = done.clone();
        spawn(async move { told.set(turns::aside(move || dragged(&files)).await) });
        self.becomes("a window with files", true, async || {
            // SAFETY: it only asks.
            unsafe { FindWindowW(w!("STATIC"), w!("Files")) }.is_ok()
        })
        .await;
        let go = |x, y| unsafe { SetCursorPos(x, y) }.expect("the mouse");
        go(60, 20);
        send(&[mouse(MOUSEEVENTF_LEFTDOWN)]);
        pause(500).await;
        let mut to = POINT { x: 400, y: 400 };
        let _ = unsafe { ClientToScreen(onto.hwnd, &mut to) };
        // The page says whether it takes them each time that the mouse moves.
        for n in 0..6 {
            go(to.x + 5 * n, to.y + 5 * n);
            pause(200).await;
        }
        send(&[mouse(MOUSEEVENTF_LEFTUP)]);
        self.becomes("the files are let go", true, async || done.take().is_some_and(|done| done.is_ok()))
            .await;
    }

    /// On a screen with finer dots everything is as large as before, and sharper.
    async fn finer_screen(&self, window: &Rc<Window>) {
        let (size, before) = (window.place().size, enlarged(None));
        self.expect(
            screen(Some((1920, 1080))) && enlarged(Some(2)).is_some(),
            "a screen that shows all at 150 %",
        );
        self.page(window, "the page has its dots", "devicePixelRatio", json!(1.5)).await;
        self.becomes("the window is as large as before", size, async || window.place().size).await;
        self.front(window).await;
        self.widths(window).await;
        self.press(&["ctrl+n"]).await;
        let second = self.newest(2).await;
        let (_, height) = self.app.system.room().unwrap_or_default();
        self.becomes("and a new one has the room there is", (860, height), async || second.place().size)
            .await;
        let (all, room) = (second.outline(), self.app.system.screens()[0].room);
        let (last, bottom) = (all.y + all.height, room.y + room.height);
        self.expect(last <= bottom, &format!("above the taskbar: {last} of {bottom}"));
        self.write("Finer").await;
        self.menu(&second, "File", "About WriteThen…").await;
        self.picture("finer-screen").await;
        self.button(&second, "OK").await;
        self.press(&["ctrl+w"]).await;
        let question = "Do you want to save the changes to “Untitled”?";
        self.answer(&second, question, "Don’t Save").await;
        self.windows(1).await;
        self.expect(enlarged(before).is_some() && screen(None), "the screen as it was");
        self.page(window, "the page has its dots again", "devicePixelRatio", json!(1)).await;
        self.becomes("the window is as large as before", size, async || window.place().size).await;
        self.front(window).await;
    }

    /// A minimized window has no size, and shows the same place when it is back.
    async fn minimized(&self, first: &Window) {
        self.press(&["ctrl+n"]).await;
        let window = self.newest(2).await;
        let some = "(writethen.act((s) => s.say('type', 'Alpha\\r'.repeat(200))), 0)";
        self.page(&window, "some pages", some, json!(0)).await;
        self.sizes(&window, "Fit Width").await;
        let at = "Math.round(document.getElementById('desk').scrollTop)";
        let last = format!("(document.getElementById('desk').scrollTo(0, 1e6), {at})");
        let last = window.run(&last).await.unwrap_or_default();
        self.expect(last.as_f64() > Some(1000.), &format!("the last of them, at {last}"));
        // SAFETY: a wish and a question.
        let _ = unsafe { ShowWindow(window.hwnd, SW_MINIMIZE) };
        self.becomes("minimized", true, async || unsafe { IsIconic(window.hwnd) }.as_bool()).await;
        pause(500).await;
        self.front(&window).await;
        pause(500).await;
        self.page(&window, "and back at the same place", at, last).await;
        self.sizes(&window, "100%").await;
        self.press(&["ctrl+w"]).await;
        self.answer(&window, "Do you want to save the changes to “Untitled”?", "Don’t Save").await;
        self.windows(1).await;
        self.front(first).await;
    }

    /// With a screen reader the page is given the keyboard anew once it is there, and Alt goes to the menus.
    async fn read_aloud(&self, window: &Rc<Window>) {
        let read = |by: bool| {
            // SAFETY: it sets what a screen reader sets, and nothing more.
            unsafe { SystemParametersInfoW(SPI_SETSCREENREADER, by.into(), None, Default::default()) }.is_ok()
        };
        self.front(window).await;
        let counts = "document.activeElement.addEventListener('blur', () => (window.left = (window.left ?? 0) + 1)), 0";
        self.page(window, "the text has the keyboard", counts, json!(0)).await;
        let left = "[window.left ?? 0, document.activeElement.id, document.hasFocus()]";
        window.focus_anew();
        pause(200).await;
        self.page(window, "without a screen reader it stays there", left, json!([0, "keys", true])).await;
        self.expect(read(true), "a screen reader");
        window.focus_anew();
        self.page(window, "with one it is given anew", left, json!([1, "keys", true])).await;
        self.expect(read(false), "and none");
        self.press(&["alt"]).await;
        let at = "[!!document.activeElement.closest('#menus'), !!document.querySelector('#menus .open')]";
        self.page(window, "Alt goes to the menus", at, json!([true, false])).await;
        self.press(&["alt"]).await;
        self.page(window, "and back", "document.activeElement.id", json!("keys")).await;
        self.press(&["alt+f"]).await;
        self.page(window, "with a letter it opens one", at, json!([true, true])).await;
        self.press(&["Escape", "Escape"]).await;
        self.page(window, "Escape goes back", "document.activeElement.id", json!("keys")).await;
    }

    /// The program itself, with folders of its own.
    fn again(&self, home: &Path) -> Command {
        let mut program = Command::new(std::env::current_exe().expect("this program"));
        program.current_dir(&self.folder);
        Kept::within(home);
        program.env("APPDATA", home.join("config")).env("LOCALAPPDATA", home.join("state"));
        program.env("USERPROFILE", home);
        program
    }

    fn start(&self, home: &Path, file: Option<&Path>) -> Child {
        self.again(home).args(file).spawn().expect("the program again")
    }

    async fn ends(&self, process: &mut Child) {
        let mut left = 200;
        while left > 0 && process.try_wait().is_ok_and(|ended| ended.is_none()) {
            pause(50).await;
            left -= 1;
        }
        let ended = process.try_wait().ok().flatten().and_then(|ended| ended.code());
        self.expect(ended == Some(0), &format!("it ends well: {ended:?}"));
    }

    /// Starts the program itself where WebView2 seems not to be there: it says so once, and leaves the copy
    /// of a document that was not saved alone.
    async fn without_webview2(&self) {
        let (home, file) = (self.folder.join("killed"), self.folder.join("letter.wn"));
        self.kill(&home, &file).await;
        // Where WebView2 looks for one that comes with a program.
        let hidden = ("WEBVIEW2_BROWSER_EXECUTABLE_FOLDER", self.folder.join("nothing"));
        let mut program = self.again(&home).arg("copy.wn").envs([hidden]).spawn().expect("the program again");
        self.dialog(&["WriteThen"]).await;
        let named = windows_of(program.id()).into_iter().any(|window| title(window) == "letter.wn");
        self.expect(named, "the copy has its document's name");
        self.picture("without-webview2").await;
        self.press(&["Escape"]).await;
        self.ends(&mut program).await;
        self.expect(copies(&home).len() == 1, "the copy is still there");
    }

    /// Starts the program itself some times: the first has all the windows.
    async fn one_program(&self) {
        let home = self.folder.join("killed");
        let there = async |process: &Child, titles: &[&str]| {
            self.becomes(&format!("one program has {titles:?}"), true, async || {
                let mut there: Vec<_> = windows_of(process.id()).into_iter().map(title).collect();
                there.sort();
                there
                    .iter()
                    .map(|title| title.strip_suffix(" – WriteThen").unwrap_or(title))
                    .eq(titles.iter().copied())
            })
            .await;
        };
        // Two at once, as Explorer does it: either may be the first.
        let mut both = ["letter.wn", "copy.wn"]
            .map(|file| self.start(&home, Some(Path::new(file))))
            .into_iter()
            .collect::<Vec<_>>();
        self.becomes("one of them has a window", true, async || {
            both.iter().any(|one| !windows_of(one.id()).is_empty())
        })
        .await;
        let first = both.iter().position(|one| !windows_of(one.id()).is_empty()).unwrap_or_default();
        let mut first = both.remove(first);
        there(&first, &["copy.wn", "letter.wn"]).await;
        self.ends(&mut both[0]).await;
        self.ends(&mut self.start(&home, None)).await;
        there(&first, &["Untitled", "copy.wn", "letter.wn"]).await;
        self.becomes("the new window is in front", "Untitled – WriteThen".to_owned(), async || {
            // SAFETY: it only asks.
            title(unsafe { GetForegroundWindow() })
        })
        .await;
        self.picture("one-program").await;
        for window in windows_of(first.id()) {
            // SAFETY: a message without anything in it.
            let _ = unsafe { PostMessageW(Some(window), WM_CLOSE, WPARAM(0), LPARAM(0)) };
        }
        self.ends(&mut first).await;
    }

    /// Starts the program itself behind this window, as when one goes on elsewhere until it is there: whoever
    /// turns to it can type at once.
    async fn started_behind(&self, window: &Window) {
        self.front(window).await;
        // SAFETY: a question or a wish, and nothing more; so below.
        let _ = unsafe { LockSetForegroundWindow(LSFW_LOCK) };
        let home = self.folder.join("behind");
        let mut child = self.start(&home, Some(Path::new("letter.wn")));
        let its = || windows_of(child.id()).first().copied();
        self.becomes("a program that is started has its page", true, async || {
            its().is_some_and(|its| title(its) == "letter.wn – WriteThen")
        })
        .await;
        self.expect(window.is_active(), "behind the window that one is in");
        let _ = unsafe { LockSetForegroundWindow(LSFW_UNLOCK) };
        if let Some(its) = its() {
            click(its, |place| (place.left + 200, place.top + 15));
            self.becomes("a click on its title brings it to the front", true, async || unsafe {
                GetForegroundWindow() == its
            })
            .await;
        }
        pause(500).await;
        self.type_line("x").await;
        self.becomes("what is typed then is in its document", 1, async || copies(&home).len()).await;
        let _ = child.kill();
        let _ = child.wait();
    }

    /// Starts the program itself, types in its window until it has a copy, and kills it.
    pub async fn kill(&self, home: &Path, file: &Path) {
        let mut child = self.start(home, Some(file));
        let start = Instant::now();
        // Its window cannot be asked anything: what is typed before it is there is lost.
        while copies(home).is_empty() && start.elapsed() < PATIENCE {
            if let Some(&window) = windows_of(child.id()).first() {
                click(window, |place| ((place.left + place.right) / 2, (place.top + place.bottom) / 2));
                pause(100).await;
                // What it says of a document of Word goes first.
                if file.extension().is_some_and(|end| end == "docx") {
                    self.press(&["Return"]).await;
                }
                self.type_line("x").await;
            }
            for _ in 0..50 {
                pause(100).await;
                if !copies(home).is_empty() {
                    break;
                }
            }
        }
        // It learns nothing of that.
        let _ = child.kill();
        let _ = child.wait();
        self.expect(copies(home).len() == 1, "a killed program leaves its copy");
    }

    async fn everything(&self) {
        self.app.show(None);
        let window = self.newest(1).await;
        self.app.start_in(&self.folder);
        self.widths(&window).await;
        self.letter(&window).await;
        self.saving(&window).await;
        let file = self.folder.join("letter.wn");
        let forbid = |now| {
            let mut permissions = fs::metadata(&file).unwrap().permissions();
            permissions.set_readonly(now);
            fs::set_permissions(&file, permissions).unwrap();
        };
        self.refused(&window, "Access is denied", forbid).await;
        self.windows_and_clipboard(&window).await;
        self.rich_text(&window).await;
        self.mac_write(&window).await;
        self.word(&window).await;
        self.out_of_a_letter(&window).await;
        self.usual_printer(&window);
        self.printing(&window).await;
        self.no_even_page(&window).await;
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
        self.outside(&window, "The system cannot find the file specified").await;
        self.finer_screen(&window).await;
        self.minimized(&window).await;
        self.read_aloud(&window).await;
        self.started_behind(&window).await;
        self.closing(window).await;
        self.recovering().await;
        self.one_program().await;
        self.without_webview2().await;
    }
}
