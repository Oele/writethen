//! What the page asks the program (web/page/host.js), and how it is answered. The page sends
//! `POST host/{"ask": …}`, escaped as an address needs it, with bytes or a text as the body.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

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
    /// Shows the guide in a window of its own.
    Guide,
    /// The end of the View menu: the documents' windows, and which of the next commands can be done.
    Windows,
    /// Puts one of those windows in front.
    Raise {
        window: usize,
    },
    /// Send Window Behind.
    SendBehind,
    /// Clean Up Windows…, with one of the five arrangements.
    CleanUp {
        arrangement: usize,
    },
    /// From now on the window's document is this file, or none.
    Adopt {
        file: Option<usize>,
    },
    /// Whether the document has changes that are not saved, each time that this turns.
    Changed {
        changed: bool,
    },
    /// Whether the document's file is where only programs keep theirs, so that Save asks for a place first.
    Lent,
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
    /// Shows a dialog to save under a name and as one of the types, at first the one with the number `chosen`: `Place`,
    /// and whether that is the document's present file.
    SaveAs {
        name: String,
        types: Vec<Type>,
        chosen: usize,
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
    /// Whether this window is to have the user choose a look: at most one does.
    AsksLook,
    /// The names of the computer's fonts.
    Fonts,
    /// Whether something reads the screen aloud now, as far as the system knows.
    IsRead,
    /// Has a screen reader say the body.
    Say,
    /// Puts on the clipboard what the body holds: `Clip`.
    Copy,
    /// What is on the clipboard: `Found`.
    Clipboard,
    /// Prints what the page has ready: so many pages, on paper of this size in points.
    Print {
        width: f64,
        height: f64,
        pages: u32,
    },
    /// The window can go.
    Close,
    /// Closes every window, each after its own question.
    Quit,
}

/// A type in the Save As… dialog, with the extension its files get.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct Type {
    pub label: String,
    pub extension: String,
    /// It stands below a line, where the dialog can have one.
    pub older: bool,
    /// Whether the document's own file is of this type: no other takes its place.
    pub own: bool,
}

/// Where Save As… is to put a document, and as which of the types.
pub struct Place {
    pub path: PathBuf,
    pub kind: usize,
}

/// The type that is meant with a name, where one was chosen: a name that ends as those of another do means that one.
pub fn meant(name: &str, chosen: usize, types: &[Type]) -> usize {
    let has = |kind: &Type| name.to_lowercase().ends_with(&kind.extension);
    if has(&types[chosen]) { chosen } else { types.iter().position(has).unwrap_or(chosen) }
}

/// A name with the extension of its type in the place of another type's.
pub fn with_extension(name: &str, wanted: usize, types: &[Type]) -> String {
    let stem = types.iter().find_map(|kind| {
        let (stem, end) = name.split_at_checked(name.len().checked_sub(kind.extension.len())?)?;
        (!stem.is_empty() && end.eq_ignore_ascii_case(&kind.extension)).then_some(stem)
    });
    format!("{}{}", stem.unwrap_or(name), types[wanted].extension)
}

/// Whether a name has an extension, if not one of those types: “Dr. Smith” and “Version 1.5” have none.
#[cfg(any(not(windows), test))]
pub fn has_extension(name: &str) -> bool {
    let is_one =
        |end: &str| end.chars().all(|c| c.is_alphanumeric() || c == '_') && end.contains(char::is_alphabetic);
    name.rsplit_once('.').is_some_and(|(stem, end)| !stem.is_empty() && is_one(end))
}

/// What the page copies; without `all` the clipboard is to be empty.
#[derive(Deserialize)]
pub struct Clip {
    pub all: Option<String>,
    pub text: String,
    pub rtf: Option<String>,
    /// The picture that is all there is, as a PNG file in base 64.
    pub image: Option<String>,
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
    /// What was copied where the computer shows its files. The page gets those with pictures, as numbers.
    #[serde(skip)]
    pub files: Vec<PathBuf>,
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
    let text = unescape(address).ok_or("an address with wrong escapes")?;
    serde_json::from_slice(&text).map_err(|error| error.to_string())
}

/// The bytes that an address writes as %XX.
fn unescape(address: &str) -> Option<Vec<u8>> {
    let mut parts = address.split('%');
    let mut bytes: Vec<u8> = parts.next()?.into();
    for part in parts {
        let (number, rest) = part.split_at_checked(2)?;
        bytes.push(u8::from_str_radix(number, 16).ok()?);
        bytes.extend(rest.bytes());
    }
    Some(bytes)
}

/// Bytes as the page gets them within a text.
pub fn base64(bytes: &[u8]) -> String {
    const SIGNS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for three in bytes.chunks(3) {
        let bits = (0..3).fold(0, |bits, k| bits << 8 | usize::from(*three.get(k).unwrap_or(&0)));
        for k in 0..4 {
            text.push(if k > three.len() { '=' } else { SIGNS[bits >> (18 - 6 * k) & 63].into() });
        }
    }
    text
}

/// What was written in base 64; a sign that is not of it ends it.
pub fn from_base64(text: &str) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(text.len() / 4 * 3);
    let (mut bits, mut known) = (0_u32, 0);
    for sign in text.bytes() {
        let value = match sign {
            b'A'..=b'Z' => sign - b'A',
            b'a'..=b'z' => sign - b'a' + 26,
            b'0'..=b'9' => sign - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => break,
        };
        bits = bits << 6 | u32::from(value);
        known += 6;
        if known >= 8 {
            known -= 8;
            bytes.push((bits >> known) as u8);
        }
    }
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bytes_in_a_text() {
        let cases: [&[u8]; 5] = [b"", b"a", b"ab", b"abc", &[0xff, 0xef, 0, 0x3e]];
        assert_eq!(cases.map(base64), ["", "YQ==", "YWI=", "YWJj", "/+8APg=="]);
        assert_eq!(cases.map(|bytes| from_base64(&base64(bytes))), cases);
    }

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

    #[test]
    fn a_type_has_its_extension() {
        let types: Vec<_> = [".wn", ".txt", ".txt", ".mw", ".wn", ".rtf", ".docx"]
            .map(|extension| Type { extension: extension.into(), ..Type::default() })
            .into();
        for (name, wanted, becomes) in [
            ("Untitled", 0, "Untitled.wn"),
            ("letter.wn", 1, "letter.txt"),
            ("letter.WN", 5, "letter.rtf"),
            ("letter.docx", 6, "letter.docx"),
            ("letter.rtf", 6, "letter.docx"),
            ("letter.wn", 3, "letter.mw"),
            ("letter.txt", 0, "letter.wn"),
            ("Version 1.5", 0, "Version 1.5.wn"),
            (".wn", 0, ".wn.wn"),
        ] {
            assert_eq!(with_extension(name, wanted, &types), becomes, "{name}");
        }
        for (name, has) in [
            ("letter.wn", true),
            ("letter.2.bak", true),
            ("song.mp3", true),
            ("letter", false),
            (".letter", false),
            ("Letter to Dr. Smith", false),
            ("Version 1.5", false),
            ("Dear Ann...", false),
        ] {
            assert_eq!(has_extension(name), has, "{name}");
        }
    }
}
