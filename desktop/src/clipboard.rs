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

/// What the page copies; without `all` the clipboard is to be empty.
#[derive(Deserialize)]
pub struct Clip {
    all: Option<String>,
    text: String,
    rtf: Option<String>,
}

/// What there is to paste.
#[derive(Default, Serialize)]
pub struct Found {
    pub all: Option<String>,
    pub text: Option<String>,
    /// In base 64, as other programs may put letters of any code page in it.
    pub rtf: Option<String>,
    /// A PNG file, in base 64.
    pub image: Option<String>,
}

fn clipboard() -> Clipboard {
    Clipboard::get(&gdk::SELECTION_CLIPBOARD)
}

pub fn put(Clip { all, text, rtf }: Clip) {
    let (Some(all), Some(rtf)) = (all, rtf) else { return clipboard().clear() };
    let kinds = [(0, &[OWN][..]), (1, &RTF), (2, &TEXT)];
    let targets: Vec<_> = kinds
        .into_iter()
        .flat_map(|(what, targets)| {
            targets.iter().map(move |target| TargetEntry::new(target, TargetFlags::empty(), what))
        })
        .collect();
    let clipboard = clipboard();
    clipboard.set_with_data(&targets, move |_, data, what| {
        match what {
            0 => data.set(&data.target(), 8, all.as_bytes()),
            1 => data.set(&data.target(), 8, rtf.as_bytes()),
            _ => {
                data.set_text(&text);
            }
        };
    });
    // It is to be there when the program has ended too, where the desktop sees to that.
    // SAFETY: no list means every target there is.
    unsafe { gtk::ffi::gtk_clipboard_set_can_store(clipboard.to_glib_none().0, std::ptr::null(), 0) };
}

/// What the clipboard has in one form.
pub async fn contents<T: 'static>(
    target: &str,
    read: impl Fn(&SelectionData) -> Option<T> + 'static,
) -> Option<T> {
    let (sender, receiver) = oneshot::channel();
    clipboard().request_contents(&gdk::Atom::intern(target), move |_, data| {
        let _ = sender.send(if data.length() > 0 { read(data) } else { None });
    });
    receiver.await.ok()?
}

pub async fn get() -> Found {
    let targets = contents("TARGETS", SelectionData::targets).await.unwrap_or_default();
    let offered = |target: &str| targets.iter().any(|there| there.name() == target);
    let mut found = Found::default();
    if offered(OWN) {
        found.all = contents(OWN, |data| String::from_utf8(data.data()).ok()).await;
    } else if let Some(target) = RTF.into_iter().find(|target| offered(target)) {
        found.rtf = contents(target, |data| {
            let bytes = data.data();
            // Some programs end it as C does.
            let end = bytes.iter().rposition(|&byte| byte != 0)?;
            Some(glib::base64_encode(&bytes[..=end]).into())
        })
        .await;
    }
    let (sender, receiver) = oneshot::channel();
    clipboard().request_text(move |_, text| {
        let _ = sender.send(text.map(str::to_owned));
    });
    found.text = receiver.await.ok().flatten();
    if found.all.is_none() && found.text.is_none() && found.rtf.is_none() {
        let (sender, receiver) = oneshot::channel();
        clipboard().request_image(move |_, image| {
            let png = image.and_then(|image| image.save_to_bufferv("png", &[]).ok());
            let _ = sender.send(png.map(|png| glib::base64_encode(&png).into()));
        });
        found.image = receiver.await.ok().flatten();
    }
    found
}
