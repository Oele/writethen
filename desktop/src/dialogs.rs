//! GTK's dialogs: files to open, a place to save, and questions the page cannot ask.

use std::path::{Path, PathBuf};

use gtk::prelude::*;
use gtk::{
    ButtonsType, DialogFlags, FileChooserAction, FileChooserDialog, FileFilter, MessageDialog, MessageType,
    ResponseType,
};

use crate::ask::Type;
use crate::portal;

/// Takes a dialog away that has its answer. Its `close` would only ask for that, in vain while
/// something else is in front, such as the list of names under a field.
fn done(dialog: &impl IsA<gtk::Widget>) {
    // SAFETY: the functions below end with this, and nothing else has their dialogs.
    unsafe { dialog.destroy() };
}

/// Every file shows at first: a document of WriteNow's time has no extension.
fn filters(documents: bool) -> Vec<FileFilter> {
    let all = FileFilter::new();
    all.set_name(Some("All files"));
    all.add_pattern("*");
    let own = FileFilter::new();
    own.set_name(Some("WriteNow, MacWrite, RTF and text documents"));
    for pattern in ["*.wn", "*.WN", "*.mw", "*.MW", "*.rtf", "*.RTF"] {
        own.add_pattern(pattern);
    }
    for kind in
        ["application/x-writenow", "application/x-macwrite", "application/rtf", "text/rtf", "text/plain"]
    {
        own.add_mime_type(kind);
    }
    if documents { vec![all, own] } else { vec![all] }
}

/// Asks for a file, first looking in `folder`.
pub async fn open(
    parent: &impl IsA<gtk::Window>,
    title: &str,
    documents: bool,
    folder: &Path,
) -> Option<PathBuf> {
    let filters = filters(documents);
    if portal::needed() {
        return portal::open(parent.upcast_ref(), title, filters).await;
    }
    let buttons = [("_Cancel", ResponseType::Cancel), ("_Open", ResponseType::Accept)];
    let dialog =
        FileChooserDialog::with_buttons(Some(title), Some(parent), FileChooserAction::Open, &buttons);
    dialog.set_modal(true);
    dialog.set_destroy_with_parent(true);
    dialog.set_default_response(ResponseType::Accept);
    dialog.set_current_folder(folder);
    filters.into_iter().for_each(|filter| dialog.add_filter(filter));
    if dialog.run_future().await != ResponseType::Accept {
        done(&dialog);
        return None;
    }
    let file = dialog.filename();
    done(&dialog);
    file
}

/// Where Save As… is to put a document, and as which of the types.
pub struct Place {
    pub path: PathBuf,
    pub kind: usize,
}

/// A name with the extension of its type in the place of another type's.
pub fn with_extension(name: &str, wanted: usize, types: &[Type]) -> String {
    let stem = types.iter().find_map(|kind| {
        let (stem, end) = name.split_at_checked(name.len().checked_sub(kind.extension.len())?)?;
        (!stem.is_empty() && end.eq_ignore_ascii_case(&kind.extension)).then_some(stem)
    });
    format!("{}{}", stem.unwrap_or(name), types[wanted].extension)
}

/// Asks for a name, a folder and a type. `used` tells whether a file is a document
/// that is open, so that one of that type cannot take its place.
pub async fn save(
    parent: &impl IsA<gtk::Window>,
    name: &str,
    folder: &Path,
    types: &[Type],
    used: impl Fn(&Path, usize) -> bool,
) -> Option<Place> {
    if portal::needed() {
        return portal::save(parent.upcast_ref(), name, types, used).await;
    }
    let buttons = [("_Cancel", ResponseType::Cancel), ("_Save", ResponseType::Accept)];
    let dialog =
        FileChooserDialog::with_buttons(Some("Save As"), Some(parent), FileChooserAction::Save, &buttons);
    dialog.set_modal(true);
    dialog.set_destroy_with_parent(true);
    dialog.set_default_response(ResponseType::Accept);
    dialog.set_current_folder(folder);
    dialog.set_current_name(&with_extension(name, 0, types));
    let choice = gtk::ComboBoxText::new();
    for kind in types {
        choice.append_text(&kind.label);
    }
    choice.set_active(Some(0));
    choice.set_widget_name("type");
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    row.add(&gtk::Label::new(Some("Save as type:")));
    row.add(&choice);
    row.show_all();
    dialog.set_extra_widget(&row);
    let extensions: Vec<_> =
        types.iter().map(|kind| Type { label: String::new(), extension: kind.extension.clone() }).collect();
    let chooser = dialog.clone();
    choice.connect_changed(move |choice| {
        if let (Some(name), Some(kind)) = (chooser.current_name(), choice.active()) {
            chooser.set_current_name(&with_extension(&name, kind as usize, &extensions));
        }
    });
    let place = loop {
        if dialog.run_future().await != ResponseType::Accept {
            break None;
        }
        let Some(mut path) = dialog.filename() else { continue };
        let kind = choice.active().unwrap_or(0) as usize;
        // GTK asks nothing itself, as the name may still get its extension here.
        if path.extension().is_none() {
            path.set_file_name(with_extension(&crate::files::name(&path), kind, types));
        }
        if used(&path, kind) {
            tell(
                Some(dialog.upcast_ref()),
                "That document is currently in use. Save with a different name.",
                "",
            )
            .await;
        } else if !path.exists() || may_replace(&dialog, &path).await {
            break Some(Place { path, kind });
        }
    };
    done(&dialog);
    place
}

async fn may_replace(parent: &impl IsA<gtk::Window>, path: &Path) -> bool {
    let name = crate::files::name(path);
    let question = format!("A file named “{name}” already exists. Do you want to replace it?");
    ask(parent, &question, "Its present contents will be lost.", "_Replace").await
}

/// A question with Cancel and one other answer: whether it was that.
pub async fn ask(parent: &impl IsA<gtk::Window>, question: &str, more: &str, yes: &str) -> bool {
    let dialog = message(Some(parent.upcast_ref()), MessageType::Warning, ButtonsType::None, question, more);
    dialog.add_button("_Cancel", ResponseType::Cancel);
    dialog.add_button(yes, ResponseType::Accept).style_context().add_class("destructive-action");
    dialog.set_default_response(ResponseType::Cancel);
    let answer = dialog.run_future().await;
    done(&dialog);
    answer == ResponseType::Accept
}

pub async fn tell(parent: Option<&gtk::Window>, what: &str, more: &str) {
    let dialog = message(parent, MessageType::Error, ButtonsType::Ok, what, more);
    dialog.run_future().await;
    done(&dialog);
}

fn message(
    parent: Option<&gtk::Window>,
    kind: MessageType,
    buttons: ButtonsType,
    what: &str,
    more: &str,
) -> MessageDialog {
    let dialog = MessageDialog::new(
        parent,
        DialogFlags::MODAL | DialogFlags::DESTROY_WITH_PARENT,
        kind,
        buttons,
        what,
    );
    dialog.set_secondary_text((!more.is_empty()).then_some(more));
    dialog
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_type_has_its_extension() {
        let types: Vec<_> = [".wn", ".txt", ".txt", ".mw", ".wn", ".rtf"]
            .map(|extension| Type { label: String::new(), extension: extension.into() })
            .into();
        for (name, wanted, becomes) in [
            ("Untitled", 0, "Untitled.wn"),
            ("letter.wn", 1, "letter.txt"),
            ("letter.WN", 5, "letter.rtf"),
            ("letter.wn", 3, "letter.mw"),
            ("letter.txt", 0, "letter.wn"),
            ("Version 1.5", 0, "Version 1.5.wn"),
            (".wn", 0, ".wn.wn"),
        ] {
            assert_eq!(with_extension(name, wanted, &types), becomes, "{name}");
        }
    }
}
