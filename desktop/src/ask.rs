//! What the page asks the program (web/page/host.js), and how it is answered. The page sends
//! `POST host/{"ask": …}`, escaped as an address needs it, with bytes or a text as the body.

use gtk::glib;
use serde::Deserialize;

#[derive(Debug, Deserialize, PartialEq)]
#[serde(tag = "ask", rename_all = "kebab-case")]
pub enum Ask {
    /// The file this window was opened for: `Given`, or nothing. For a copy that was left behind also
    /// what is known of it: `back`.
    Opened,
    /// Shows a dialog to open a document: `Given`.
    Open,
    /// The same for something else the page wants to read, which `title` names.
    Choose {
        title: String,
    },
    /// The document a letter calls `name`, if it is beside the letter: `Given`.
    Find {
        name: String,
    },
    /// The files that were just dropped on the window: `Given`s, with what each is.
    Dropped,
    /// A file's bytes.
    Read {
        file: usize,
    },
    /// Shows a file in a window, or a new document.
    Show {
        file: Option<usize>,
    },
    /// Shows a new document, the body, that nobody has saved yet.
    Letters,
    /// From now on the window's document is this file, or none.
    Adopt {
        file: Option<usize>,
    },
    /// Whether the document has changes that are not saved, each time that this turns.
    Changed {
        changed: bool,
    },
    /// Puts the body in the document's file: `CHANGED` if another program has changed that since,
    /// unless it is to be replaced all the same.
    Save {
        replace: bool,
    },
    /// The page cannot go on, or was asked to close since.
    Stopped,
    /// Keeps the body as the copy of the document, which has changed, for after a crash.
    KeepCopy {
        name: String,
        format: u32,
    },
    /// The document was saved or given up: the copy goes.
    DropCopy,
    /// The page is about to show the copy the window was opened for, or has shown it.
    TryCopy {
        now: bool,
    },
    /// The page cannot read the copy the window was opened for: it stays for another version.
    LeaveCopy,
    /// Shows a dialog to save under a name and as one of the types: `Place`.
    SaveAs {
        name: String,
        types: Vec<Type>,
    },
    /// Puts the body in a file; with `own` that is the document's file from then on.
    Write {
        file: usize,
        own: bool,
    },
    /// A text that was kept; nothing if there is none.
    Kept {
        name: String,
    },
    /// Keeps the body under a name.
    Keep {
        name: String,
    },
    Forget {
        name: String,
    },
    /// The names of the computer's fonts.
    Fonts,
    /// Puts on the clipboard what the body holds: `Clip`.
    Copy,
    /// What is on the clipboard: `Clip`.
    Clipboard,
    /// Prints what the page has ready, on paper of this size in points.
    Print {
        width: f64,
        height: f64,
    },
    /// The window can go.
    Close,
    /// Closes every window, each after its own question.
    Quit,
}

/// A type in the Save As… dialog, with the extension its files get.
#[derive(Debug, Deserialize, PartialEq)]
pub struct Type {
    pub label: String,
    pub extension: String,
}

pub const CHANGED: u32 = 409;

/// An answer to the page.
pub enum Answer {
    Nothing,
    Json(serde_json::Value),
    Bytes(Vec<u8>),
    /// A status and what to tell the user.
    Refused(u32, String),
}

impl Answer {
    pub fn failed(message: impl Into<String>) -> Self {
        Self::Refused(500, message.into())
    }
}

impl From<Result<(), String>> for Answer {
    fn from(done: Result<(), String>) -> Self {
        done.map_or_else(Self::failed, |()| Self::Nothing)
    }
}

/// Reads what the page asks from the address behind `host/`.
pub fn parse(address: &str) -> Result<Ask, String> {
    let text = glib::Uri::unescape_string(address, None).ok_or("an address with wrong escapes")?;
    serde_json::from_str(&text).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asking() {
        let find = |name: &str| Ok(Ask::Find { name: name.into() });
        assert_eq!(
            parse("%7B%22ask%22%3A%22find%22%2C%22name%22%3A%22R%C3%A9sum%C3%A9%20100%25%22%7D"),
            find("Résumé 100%")
        );
        assert_eq!(parse("%7B%22ask%22%3A%22show%22%7D"), Ok(Ask::Show { file: None }));
        assert!(parse("%7B%22ask%22%3A%22read%22%2C%22file%22%3A%22..%2Fx%22%7D").is_err());
        assert!(parse("%7B%22ask%22%3A%22format-disk%22%7D").is_err());
        assert!(parse("%zz").is_err());
    }
}
