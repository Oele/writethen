//! The dialogs of Windows: files to open, a place to save, and questions the page cannot ask. What they are given in
//! English is said here in the language chosen; the titles and types of the page are that already.

use std::path::{Path, PathBuf};

use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree};
use windows::Win32::UI::Controls::{
    TASKDIALOG_BUTTON, TASKDIALOG_COMMON_BUTTON_FLAGS, TASKDIALOGCONFIG, TASKDIALOGCONFIG_0, TD_ERROR_ICON,
    TD_WARNING_ICON, TDCBF_CANCEL_BUTTON, TDCBF_OK_BUTTON, TDF_ALLOW_DIALOG_CANCELLATION,
    TDF_POSITION_RELATIVE_TO_WINDOW, TaskDialogIndirect,
};
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::{
    FOS_FORCEFILESYSTEM, FileOpenDialog, FileSaveDialog, IFileDialog, IFileOpenDialog, IFileSaveDialog,
    IShellItem, SHCreateItemFromParsingName, SIGDN_FILESYSPATH,
};
use windows::Win32::UI::WindowsAndMessaging::IDCANCEL;
use windows::core::{HSTRING, Interface, PCWSTR, Result, w};

use super::{Frame, turns};
use crate::ask::{Place, Type, meant, with_extension};
use crate::files::name;
use crate::words::say;

/// What both dialogs for files have in common: it shows one, and tells the file and the number of the
/// type, which is `kind` at first. An error after Cancel.
fn show(
    dialog: &IFileDialog,
    owner: HWND,
    folder: &Path,
    types: &[(HSTRING, HSTRING)],
    kind: usize,
) -> Result<(PathBuf, u32)> {
    let types: Vec<_> = types
        .iter()
        .map(|(name, spec)| COMDLG_FILTERSPEC {
            pszName: PCWSTR(name.as_ptr()),
            pszSpec: PCWSTR(spec.as_ptr()),
        })
        .collect();
    // SAFETY: the texts are there until the dialog is gone.
    unsafe {
        dialog.SetOptions(dialog.GetOptions()? | FOS_FORCEFILESYSTEM)?;
        dialog.SetFileTypes(&types)?;
        dialog.SetFileTypeIndex(kind as u32 + 1)?;
        if let Ok(folder) = SHCreateItemFromParsingName::<_, _, IShellItem>(&HSTRING::from(folder), None) {
            dialog.SetFolder(&folder)?;
        }
        dialog.Show(Some(owner))?;
        let path = dialog.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?;
        let file = path.to_hstring().to_os_string().into();
        CoTaskMemFree(Some(path.0.cast()));
        Ok((file, dialog.GetFileTypeIndex()?))
    }
}

/// Asks for a file, first looking in `folder`.
pub async fn open(parent: &Frame, title: &str, documents: bool, folder: &Path) -> Option<PathBuf> {
    let (owner, title, folder) = (parent.hwnd, HSTRING::from(title), folder.to_owned());
    let ask = move || -> Result<PathBuf> {
        // Every file shows at first: a document of WriteNow's time has no extension.
        let mut types = vec![(HSTRING::from(say("All files")), HSTRING::from("*.*"))];
        if documents {
            let own = say("WriteThen, WriteNow, MacWrite, Word, RTF and text documents");
            types.push((own.into(), "*.wn;*.mw;*.rtf;*.docx;*.txt".into()));
        }
        // SAFETY: COM is there for the thread with the windows.
        let dialog: IFileOpenDialog =
            unsafe { CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)? };
        unsafe { dialog.SetTitle(&title)? };
        Ok(show(&dialog.cast()?, owner, &folder, &types, 0)?.0)
    };
    turns::apart(ask).await?.ok()
}

/// Asks for a name, a folder and a type, which is `kind` at first; Windows itself asks whether a file is to be
/// replaced. `used` tells whether a file is a document that is open, so that one of that type cannot take its place.
pub async fn save(
    parent: &Frame,
    named: &str,
    folder: &Path,
    types: &[Type],
    mut kind: usize,
    used: impl Fn(&Path, usize) -> bool,
) -> Option<Place> {
    let owner = parent.hwnd;
    let kinds: Vec<(HSTRING, HSTRING)> =
        types.iter().map(|kind| ((&kind.label).into(), format!("*{}", kind.extension).into())).collect();
    let extensions: Vec<HSTRING> =
        types.iter().map(|kind| kind.extension.trim_start_matches('.').into()).collect();
    let (mut folder, mut named) = (folder.to_owned(), with_extension(named, kind, types));
    loop {
        let (place, first) = (folder.clone(), HSTRING::from(&named));
        let (kinds, extension) = (kinds.clone(), extensions[kind].clone());
        let ask = move || -> Result<(PathBuf, u32)> {
            // SAFETY: as above.
            unsafe {
                let dialog: IFileSaveDialog = CoCreateInstance(&FileSaveDialog, None, CLSCTX_INPROC_SERVER)?;
                dialog.SetFileName(&first)?;
                dialog.SetDefaultExtension(&extension)?;
                show(&dialog.cast()?, owner, &place, &kinds, kind)
            }
        };
        let (path, number) = turns::apart(ask).await?.ok()?;
        kind = meant(&name(&path), (number as usize).clamp(1, types.len()) - 1, types);
        if !used(&path, kind) {
            return Some(Place { path, kind });
        }
        tell(Some(parent), "That document is currently in use. Save with a different name.", "").await;
        named = name(&path);
        folder = path.parent().map_or(folder, Path::to_owned);
    }
}

/// A question with Cancel and one other answer: whether it was that.
pub async fn ask(parent: &Frame, question: &str, more: &str, yes: &str) -> bool {
    message(Some(parent), TD_WARNING_ICON, question, more, Some(yes)).await == Some(YES)
}

pub async fn tell(parent: Option<&Frame>, what: &str, more: &str) {
    message(parent, TD_ERROR_ICON, what, more, None).await;
}

const YES: i32 = 100;

/// Shows a message with OK, or with Cancel and one other answer: the button that was pressed.
async fn message(
    parent: Option<&Frame>,
    icon: PCWSTR,
    what: &str,
    more: &str,
    yes: Option<&str>,
) -> Option<i32> {
    let owner = parent.map(|parent| parent.hwnd).unwrap_or_default();
    let (what, more) = (HSTRING::from(say(what)), HSTRING::from(say(more)));
    let yes = yes.map(|yes| HSTRING::from(say(yes).replace('_', "&")));
    let ask = move || {
        let own: Vec<_> = yes
            .iter()
            .map(|yes| TASKDIALOG_BUTTON { nButtonID: YES, pszButtonText: PCWSTR(yes.as_ptr()) })
            .collect();
        let (common, first): (TASKDIALOG_COMMON_BUTTON_FLAGS, _) =
            if own.is_empty() { (TDCBF_OK_BUTTON, 0) } else { (TDCBF_CANCEL_BUTTON, IDCANCEL.0) };
        let about = TASKDIALOGCONFIG {
            cbSize: size_of::<TASKDIALOGCONFIG>() as u32,
            hwndParent: owner,
            dwFlags: TDF_ALLOW_DIALOG_CANCELLATION | TDF_POSITION_RELATIVE_TO_WINDOW,
            dwCommonButtons: common,
            pszWindowTitle: w!("WriteThen"),
            Anonymous1: TASKDIALOGCONFIG_0 { pszMainIcon: icon },
            pszMainInstruction: PCWSTR(what.as_ptr()),
            pszContent: PCWSTR(more.as_ptr()),
            cButtons: own.len() as u32,
            pButtons: own.as_ptr(),
            nDefaultButton: first,
            ..Default::default()
        };
        let mut pressed = 0;
        // SAFETY: the texts and buttons are there until it returns.
        unsafe { TaskDialogIndirect(&about, Some(&mut pressed), None, None) }.map(|()| pressed)
    };
    turns::apart(ask).await?.inspect_err(|error| eprintln!("writethen: a message: {error}")).ok()
}
