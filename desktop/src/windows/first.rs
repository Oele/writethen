//! One running program has all the windows: another that is started gives it the files, and ends. The installer
//! and the uninstaller find it here too, and have it quit.

use std::cell::RefCell;
use std::ffi::OsString;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};

use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::Threading::{CreateMutexW, INFINITE, ReleaseMutex, WaitForSingleObject};
use windows::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, CreateWindowExW, DefWindowProcW, DestroyWindow, FindWindowExW,
    GetWindowThreadProcessId, HWND_MESSAGE, RegisterClassW, SMTO_ABORTIFHUNG, SendMessageTimeoutW, WM_APP,
    WM_COPYDATA, WNDCLASSW,
};
use windows::core::{HSTRING, PCWSTR, w};

const CLASS: PCWSTR = w!("WriteThen.First");
/// So that nothing else is taken for files.
const FILES: usize = 0x5754_4631;

/// The program is to quit, as by its own command, if the first number is 1. It answers whether it still asks what
/// is to be done with changes. The number and the name of the class are in writethen.iss as well.
const QUIT: u32 = WM_APP + 1;

type Given = Box<dyn Fn(Vec<PathBuf>)>;
type Quits = Box<dyn Fn(bool) -> bool>;

thread_local! {
    static GIVEN: RefCell<Option<Given>> = RefCell::default();
    static QUITS: RefCell<Option<Quits>> = RefCell::default();
}

/// The first program: a window that nobody sees, where others find it.
pub struct First(HWND);

impl First {
    /// Makes this the first program with this folder as its own. None if there is one already, which then has
    /// the files.
    pub fn new(folder: &Path, files: &[PathBuf]) -> Option<Self> {
        let name = folder.to_string_lossy().to_lowercase();
        // No name of a lock has a `\`.
        let lock = HSTRING::from(format!("WriteThen {}", name.replace('\\', "/")));
        let name = HSTRING::from(name);
        // SAFETY: all handles and texts are this function's own.
        unsafe {
            // Explorer starts one for each file that is chosen, all at once: here they go one by one.
            let lock = CreateMutexW(None, false, &lock).ok();
            if let Some(lock) = lock {
                WaitForSingleObject(lock, INFINITE);
            }
            let other = FindWindowExW(Some(HWND_MESSAGE), None, CLASS, &name).ok();
            let first = !other.is_some_and(|other| pass_on(other, files));
            let first = first.then(|| Self(place(&name)));
            if let Some(lock) = lock {
                let _ = ReleaseMutex(lock);
                let _ = CloseHandle(lock);
            }
            first
        }
    }

    /// From now on `given` gets what later ones are to open.
    pub fn hears(&self, given: impl Fn(Vec<PathBuf>) + 'static) {
        GIVEN.set(Some(Box::new(given)));
    }

    /// `quits` is called when the program is to quit, with true, and to tell whether it still asks.
    pub fn quits(&self, quits: impl Fn(bool) -> bool + 'static) {
        QUITS.set(Some(Box::new(quits)));
    }
}

impl Drop for First {
    fn drop(&mut self) {
        // SAFETY: it is this one's own.
        let _ = unsafe { DestroyWindow(self.0) };
        GIVEN.set(None);
        QUITS.set(None);
    }
}

/// A window that nobody sees, with this name.
fn place(name: &HSTRING) -> HWND {
    let class = WNDCLASSW { lpfnWndProc: Some(heard), lpszClassName: CLASS, ..Default::default() };
    // SAFETY: `heard` is there as long as the program.
    let window = unsafe {
        RegisterClassW(&class);
        let (none, parent) = (Default::default(), Some(HWND_MESSAGE));
        CreateWindowExW(none, CLASS, name, Default::default(), 0, 0, 0, 0, parent, None, None, None)
    };
    window.expect("a window for messages")
}

/// The names of files one after the other, each with a zero behind it; and back.
fn packed(files: &[PathBuf]) -> Vec<u16> {
    files.iter().flat_map(|file| file.as_os_str().encode_wide().chain([0])).collect()
}

fn unpacked(names: &[u16]) -> Vec<PathBuf> {
    let names = names.strip_suffix(&[0]).map(|names| names.split(|unit| *unit == 0));
    names.into_iter().flatten().map(|name| OsString::from_wide(name).into()).collect()
}

/// Whether the program with this window takes the files. One that hangs or ends does not.
fn pass_on(window: HWND, files: &[PathBuf]) -> bool {
    let mut names = packed(files);
    let about = COPYDATASTRUCT {
        dwData: FILES,
        cbData: size_of_val(&names[..]) as u32,
        lpData: names.as_mut_ptr().cast(),
    };
    let (mut process, mut taken) = (0, 0);
    // SAFETY: the names are there until the other has them.
    unsafe {
        GetWindowThreadProcessId(window, Some(&mut process));
        // The user has started this one, so the windows of the other may come forward.
        let _ = AllowSetForegroundWindow(process);
        let about = LPARAM(&raw const about as isize);
        SendMessageTimeoutW(window, WM_COPYDATA, WPARAM(0), about, SMTO_ABORTIFHUNG, 9000, Some(&mut taken));
    }
    taken == 1
}

unsafe extern "system" fn heard(window: HWND, message: u32, first: WPARAM, second: LPARAM) -> LRESULT {
    if message == QUIT {
        let asks = QUITS.with_borrow(|quits| quits.as_ref().is_some_and(|quits| quits(first.0 == 1)));
        return LRESULT(asks.into());
    }
    if message != WM_COPYDATA {
        // SAFETY: with what Windows has given.
        return unsafe { DefWindowProcW(window, message, first, second) };
    }
    // SAFETY: Windows has it here until this returns, wherever it begins.
    let names: Vec<u16> = unsafe {
        let about = &*(second.0 as *const COPYDATASTRUCT);
        if about.dwData != FILES {
            return LRESULT(0);
        }
        let count = about.cbData as usize / 2;
        (0..count).map(|n| about.lpData.cast::<u16>().add(n).read_unaligned()).collect()
    };
    let taken = GIVEN.with_borrow(|given| given.as_ref().map(|given| given(unpacked(&names))));
    LRESULT(taken.is_some().into())
}

#[cfg(test)]
mod tests {
    use windows::Win32::UI::WindowsAndMessaging::SendMessageW;

    use super::*;

    #[test]
    fn names_go_over_as_they_are() {
        let odd = OsString::from_wide(&[0x43, 0x3a, 0x5c, 0xd800, 0x2e, 0x77, 0x6e]);
        let files = [PathBuf::from(r"C:\Résumé and more.wn"), odd.into()];
        assert_eq!(unpacked(&packed(&files)), files);
        assert_eq!(unpacked(&packed(&[])), Vec::<PathBuf>::new());
    }

    #[test]
    fn a_later_program_gives_its_files() {
        let folder = std::env::temp_dir().join("WriteThen first");
        let first = First::new(&folder, &[]).expect("the first");
        let given: std::rc::Rc<RefCell<Vec<_>>> = std::rc::Rc::default();
        let list = given.clone();
        first.hears(move |files| list.borrow_mut().push(files));
        let files = [folder.join("a.wn"), folder.join("b.wn")];
        assert!(First::new(&folder, &files).is_none());
        assert!(First::new(&folder, &[]).is_none());
        assert_eq!(*given.borrow(), [files.to_vec(), Vec::new()]);
        // As the installer asks it.
        let asks = |now| unsafe { SendMessageW(first.0, QUIT, Some(WPARAM(now)), None) }.0;
        assert_eq!(asks(1), 0, "there is nothing to quit yet");
        let quits = std::rc::Rc::new(std::cell::Cell::new(false));
        let told = quits.clone();
        first.quits(move |now| told.replace(now || told.get()) || now);
        assert_eq!([asks(0), asks(1), asks(0)], [0, 1, 1]);
        assert!(quits.get());
        drop(first);
        assert!(First::new(&folder, &files).is_some());
    }
}
