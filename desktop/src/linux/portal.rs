//! Files in a Flatpak. The program gets to see what the user chose in a dialog of the desktop's, opened
//! from there or dropped, each in a folder of its own, and nothing else: not what is beside it, and a
//! name cannot be changed any more.

use std::cell::RefCell;
use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use futures_channel::oneshot;
use gtk::prelude::*;
use gtk::{FileChooserAction, FileChooserNative, FileFilter, ResponseType, gio};

use super::Frame;
use super::dialogs::tell;
use crate::ask::{Place, Type, with_extension};
use crate::files::name;
use crate::words::say;

/// Whether the program is in a Flatpak. The self-test there has GTK's own dialogs, which it can work.
pub fn needed() -> bool {
    Path::new("/.flatpak-info").exists() && std::env::var("GTK_USE_PORTAL").as_deref() != Ok("0")
}

/// How the desktop offers dragged files to a program that cannot see them.
pub const DRAGGED: &str = "application/vnd.portal.filetransfer";

/// Where a file really is. The program sees it under a number, and under another one when it comes
/// another way.
pub fn real(path: &Path) -> PathBuf {
    if !needed() {
        return path.to_owned();
    }
    let told = "xattr::document-portal.host-path";
    let about =
        gio::File::for_path(path).query_info(told, gio::FileQueryInfoFlags::NONE, gio::Cancellable::NONE);
    let real = about.ok().and_then(|about| about.attribute_as_string(told));
    real.map_or_else(|| path.to_owned(), |real| plain(&real))
}

/// GIO writes a byte that is no plain letter as \xNN.
fn plain(text: &str) -> PathBuf {
    let mut bytes = Vec::new();
    let mut parts = text.split("\\x");
    bytes.extend(parts.next().unwrap_or_default().bytes());
    for part in parts {
        let (number, rest) = part.split_at_checked(2).unwrap_or(("", part));
        bytes.extend(u8::from_str_radix(number, 16));
        bytes.extend(rest.bytes());
    }
    OsString::from_vec(bytes).into()
}

/// Asks for a file that one of the filters lets through.
pub async fn open(parent: &Frame, title: &str, filters: Vec<FileFilter>) -> Option<PathBuf> {
    let dialog = FileChooserNative::new(
        Some(title),
        Some(&parent.gtk),
        FileChooserAction::Open,
        Some(&say("_Open")),
        None,
    );
    filters.into_iter().for_each(|filter| dialog.add_filter(filter));
    chosen(&dialog, parent).await
}

/// Asks for a name, a folder and a type, as `dialogs::save` does. The desktop asks itself whether a
/// file that is there may be replaced.
pub async fn save(
    parent: &Frame,
    named: &str,
    types: &[Type],
    first: usize,
    used: impl Fn(&Path, usize) -> bool,
) -> Option<Place> {
    let (mut shown, mut before) = (with_extension(named, first, types), first);
    loop {
        let dialog = FileChooserNative::new(
            Some(&say("Save As")),
            Some(&parent.gtk),
            FileChooserAction::Save,
            Some(&say("_Save")),
            None,
        );
        dialog.set_do_overwrite_confirmation(true);
        dialog.set_current_name(&shown);
        // A dialog of the desktop has no other place for the type.
        for kind in types {
            let filter = FileFilter::new();
            filter.set_name(Some(&kind.label));
            filter.add_pattern(&format!("*{}", kind.extension));
            dialog.add_filter(filter);
        }
        let filters = dialog.list_filters();
        dialog.set_filter(&filters[before]);
        let path = chosen(&dialog, parent).await?;
        let filter = dialog.filter();
        let after = filters.iter().position(|one| Some(one) == filter.as_ref()).unwrap_or(before);
        match type_of(&name(&path), before, after, types) {
            Ok(kind) if used(&path, kind) => {
                let what = "That document is currently in use. Save with a different name.";
                tell(Some(parent), what, "").await;
            }
            Ok(kind) => return Some(Place { path, kind }),
            Err(name) => (shown, before) = (name, after),
        }
    }
}

/// The type that is meant with a name, where the type was `before` and is `after` now. If the type was
/// changed and the name still has another one's extension, it is the name to ask for instead.
fn type_of(name: &str, before: usize, after: usize, types: &[Type]) -> Result<usize, String> {
    let has = |kind: &Type| name.to_lowercase().ends_with(&kind.extension);
    match types.iter().position(has) {
        Some(_) if has(&types[after]) => Ok(after),
        Some(other) if before == after => Ok(other),
        Some(_) => Err(with_extension(name, after, types)),
        None => Ok(after),
    }
}

/// Shows the dialog: what was chosen, or nothing if its window goes first.
async fn chosen(dialog: &FileChooserNative, parent: &Frame) -> Option<PathBuf> {
    dialog.set_modal(true);
    let (sender, receiver) = oneshot::channel();
    let sender = Rc::new(RefCell::new(Some(sender)));
    let tell = move |path: Option<PathBuf>| {
        if let Some(sender) = sender.take() {
            let _ = sender.send(path);
        }
    };
    let gone = tell.clone();
    let watch = parent.gtk.connect_destroy(move |_| gone(None));
    dialog.connect_response(move |dialog, answer| {
        tell(dialog.filename().filter(|_| answer == ResponseType::Accept));
    });
    dialog.show();
    let path = receiver.await.ok().flatten();
    parent.gtk.disconnect(watch);
    dialog.hide();
    path
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_has_its_own_letters() {
        assert_eq!(plain("/home/a b/two \\xc3\\xa9.wn"), Path::new("/home/a b/two é.wn"));
        assert_eq!(plain("/a\\x5cx41"), Path::new("/a\\x41"));
    }

    #[test]
    fn the_type_is_what_was_changed() {
        let types: Vec<_> = [".wn", ".txt", ".txt", ".rtf"]
            .map(|extension| Type { extension: extension.into(), ..Type::default() })
            .into();
        for (name, before, after, meant) in [
            ("letter.wn", 0, 0, Ok(0)),
            ("letter", 0, 3, Ok(3)),
            ("Version 1.5", 0, 0, Ok(0)),
            ("letter.RTF", 0, 0, Ok(3)),
            ("letter.txt", 0, 2, Ok(2)),
            ("letter.txt", 2, 2, Ok(2)),
            ("letter.wn", 0, 3, Err("letter.rtf".to_owned())),
        ] {
            assert_eq!(type_of(name, before, after, &types), meant, "{name}");
        }
    }
}
