//! GTK's dialogs: files to open, a place to save, and questions the page cannot ask. What they are given in English is
//! said here in the language chosen; the titles and types of the page are that already.

use std::path::{Path, PathBuf};

use gtk::prelude::*;
use gtk::{
    ButtonsType, DialogFlags, FileChooserAction, FileChooserDialog, FileFilter, MessageDialog, MessageType,
    ResponseType,
};

use super::{Frame, portal};
use crate::ask::{Place, Type, has_extension, meant, with_extension};
use crate::words::say;

/// Takes a dialog away that has its answer. Its `close` would only ask for that, in vain while
/// something else is in front, such as the list of names under a field.
fn done(dialog: &impl IsA<gtk::Widget>) {
    // SAFETY: the functions below end with this, and nothing else has their dialogs.
    unsafe { dialog.destroy() };
}

/// Every file shows at first: a document of WriteNow's time has no extension.
fn filters(documents: bool) -> Vec<FileFilter> {
    let all = FileFilter::new();
    all.set_name(Some(&say("All files")));
    all.add_pattern("*");
    let own = FileFilter::new();
    own.set_name(Some(&say("WriteThen, WriteNow, MacWrite, Word, RTF and text documents")));
    for pattern in ["*.wn", "*.WN", "*.mw", "*.MW", "*.rtf", "*.RTF", "*.docx", "*.DOCX"] {
        own.add_pattern(pattern);
    }
    for kind in [
        "application/x-writenow",
        "application/x-macwrite",
        "application/rtf",
        "text/rtf",
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "text/plain",
    ] {
        own.add_mime_type(kind);
    }
    if documents { vec![all, own] } else { vec![all] }
}

/// Asks for a file, first looking in `folder`.
pub async fn open(parent: &Frame, title: &str, documents: bool, folder: &Path) -> Option<PathBuf> {
    let filters = filters(documents);
    if portal::needed() {
        return portal::open(parent, title, filters).await;
    }
    let [cancel, open] = ["_Cancel", "_Open"].map(say);
    let buttons = [(&*cancel, ResponseType::Cancel), (&*open, ResponseType::Accept)];
    let dialog =
        FileChooserDialog::with_buttons(Some(title), Some(&parent.gtk), FileChooserAction::Open, &buttons);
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

/// The name of the row that is a line in the list of types.
const LINE: &str = "line";

/// Asks for a name, a folder and a type, which is `first` until it is changed. `used` tells whether a file is a
/// document that is open, so that one of that type cannot take its place.
pub async fn save(
    parent: &Frame,
    name: &str,
    folder: &Path,
    types: &[Type],
    first: usize,
    used: impl Fn(&Path, usize) -> bool,
) -> Option<Place> {
    if portal::needed() {
        return portal::save(parent, name, types, first, used).await;
    }
    let [cancel, save] = ["_Cancel", "_Save"].map(say);
    let buttons = [(&*cancel, ResponseType::Cancel), (&*save, ResponseType::Accept)];
    let dialog = FileChooserDialog::with_buttons(
        Some(&say("Save As")),
        Some(&parent.gtk),
        FileChooserAction::Save,
        &buttons,
    );
    dialog.set_modal(true);
    dialog.set_destroy_with_parent(true);
    dialog.set_default_response(ResponseType::Accept);
    dialog.set_current_folder(folder);
    dialog.set_current_name(&with_extension(name, first, types));
    let choice = gtk::ComboBoxText::new();
    // Each has its number as its name, as the line takes a place too.
    for (number, kind) in types.iter().enumerate() {
        if kind.older && !types[number - 1].older {
            choice.append(Some(LINE), "");
        }
        choice.append(Some(&number.to_string()), &kind.label);
    }
    choice.set_row_separator_func(|model, row| {
        model.value(row, 1).get::<String>().is_ok_and(|name| name == LINE)
    });
    let chosen = |choice: &gtk::ComboBoxText| choice.active_id().and_then(|n| n.parse().ok()).unwrap_or(0);
    choice.set_active_id(Some(&first.to_string()));
    choice.set_widget_name("type");
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    row.add(&gtk::Label::new(Some(&say("Save as type:"))));
    row.add(&choice);
    row.show_all();
    dialog.set_extra_widget(&row);
    let (chooser, all) = (dialog.clone(), types.to_owned());
    choice.connect_changed(move |choice| {
        if let Some(name) = chooser.current_name() {
            chooser.set_current_name(&with_extension(&name, chosen(choice), &all));
        }
    });
    let place = loop {
        if dialog.run_future().await != ResponseType::Accept {
            break None;
        }
        let Some(mut path) = dialog.filename() else { continue };
        let kind = chosen(&choice);
        // GTK asks nothing itself, as the name may still get its extension here.
        if !has_extension(&crate::files::name(&path)) {
            path.set_file_name(with_extension(&crate::files::name(&path), kind, types));
        }
        let kind = meant(&crate::files::name(&path), kind, types);
        if used(&path, kind) {
            show(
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
    confirm(parent, &question, "Its present contents will be lost.", "_Replace").await
}

/// A question with Cancel and one other answer: whether it was that.
pub async fn ask(parent: &Frame, question: &str, more: &str, yes: &str) -> bool {
    confirm(&parent.gtk, question, more, yes).await
}

async fn confirm(parent: &impl IsA<gtk::Window>, question: &str, more: &str, yes: &str) -> bool {
    let dialog = message(Some(parent.upcast_ref()), MessageType::Warning, ButtonsType::None, question, more);
    dialog.add_button(&say("_Cancel"), ResponseType::Cancel);
    dialog.add_button(&say(yes), ResponseType::Accept).style_context().add_class("destructive-action");
    dialog.set_default_response(ResponseType::Cancel);
    let answer = dialog.run_future().await;
    done(&dialog);
    answer == ResponseType::Accept
}

pub async fn tell(parent: Option<&Frame>, what: &str, more: &str) {
    show(parent.map(|parent| parent.gtk.upcast_ref()), what, more).await;
}

async fn show(parent: Option<&gtk::Window>, what: &str, more: &str) {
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
        &say(what),
    );
    dialog.set_secondary_text((!more.is_empty()).then(|| say(more)).as_deref());
    dialog
}
