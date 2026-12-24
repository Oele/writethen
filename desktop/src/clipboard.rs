//! The computer's clipboard: text and RTF for other programs, and everything for WriteThen's own
//! windows.

use futures_channel::oneshot;
use gtk::glib::translate::ToGlibPtr;
use gtk::{Clipboard, SelectionData, TargetEntry, TargetFlags, gdk, glib};
use serde::{Deserialize, Serialize};

/// What WriteThen's windows give each other, in the page's own form.
const OWN: &str = "application/x-writethen";
const RTF: [&str; 3] = ["text/rtf", "application/rtf", "text/richtext"];
const TEXT: [&str; 5] = ["text/plain;charset=utf-8", "UTF8_STRING", "text/plain", "TEXT", "STRING"];

/// What the page copies (`all`, `text`, `rtf`) or gets to paste (`all`, `text`, `image`).
#[derive(Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Clip {
    pub all: Option<String>,
    pub text: Option<String>,
    pub rtf: Option<String>,
    /// A PNG file, in base 64.
    pub image: Option<String>,
}

fn clipboard() -> Clipboard {
    Clipboard::get(&gdk::SELECTION_CLIPBOARD)
}

pub fn put(clip: Clip) {
    let kinds = [(0, &[OWN][..]), (1, &RTF), (2, &TEXT)];
    let targets: Vec<_> = kinds
        .into_iter()
        .flat_map(|(what, targets)| {
            targets.iter().map(move |target| TargetEntry::new(target, TargetFlags::empty(), what))
        })
        .collect();
    let clipboard = clipboard();
    clipboard.set_with_data(&targets, move |_, data, what| {
        let bytes = |text: &Option<String>| {
            data.set(&data.target(), 8, text.as_deref().unwrap_or_default().as_bytes())
        };
        match what {
            0 => bytes(&clip.all),
            1 => bytes(&clip.rtf),
            _ => {
                data.set_text(clip.text.as_deref().unwrap_or_default());
            }
        }
    });
    // It is to be there when the program has ended too, where the desktop sees to that.
    // SAFETY: no list means every target there is.
    unsafe { gtk::ffi::gtk_clipboard_set_can_store(clipboard.to_glib_none().0, std::ptr::null(), 0) };
}

/// What the clipboard has in one form.
async fn contents<T: 'static>(
    target: &str,
    read: impl Fn(&SelectionData) -> Option<T> + 'static,
) -> Option<T> {
    let (sender, receiver) = oneshot::channel();
    clipboard().request_contents(&gdk::Atom::intern(target), move |_, data| {
        let _ = sender.send(if data.length() > 0 { read(data) } else { None });
    });
    receiver.await.ok()?
}

/// The same in WriteThen's own form or in RTF, for the self-test too.
pub async fn text_as(target: &str) -> Option<String> {
    contents(target, |data| String::from_utf8(data.data()).ok()).await
}

pub async fn get() -> Clip {
    let all = text_as(OWN).await;
    let (sender, receiver) = oneshot::channel();
    clipboard().request_text(move |_, text| {
        let _ = sender.send(text.map(str::to_owned));
    });
    let text = receiver.await.ok().flatten();
    if all.is_some() || text.is_some() {
        return Clip { all, text, ..Clip::default() };
    }
    let (sender, receiver) = oneshot::channel();
    clipboard().request_image(move |_, image| {
        let png = image.and_then(|image| image.save_to_bufferv("png", &[]).ok());
        let _ = sender.send(png.map(|png| glib::base64_encode(&png).into()));
    });
    Clip { image: receiver.await.ok().flatten(), ..Clip::default() }
}
