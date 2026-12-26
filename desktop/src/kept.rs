//! What WriteThen keeps for the next time, in the folders the system gives programs for it: the
//! preferences, the language, that the user has chosen a look, the default document, the user's words, the language
//! that spelling is checked in, where Classic's window and the panels are and how large the pages show, by the names
//! the page has for them, and the places of the windows.

use std::path::{Path, PathBuf};
use std::{fs, io};

use crate::files::replace;
use crate::system;
use crate::words::CHOSEN;

pub struct Kept {
    config: PathBuf,
    data: PathBuf,
    state: PathBuf,
    unsaved: PathBuf,
}

/// What a window gets as it opens; the page asks for the others when it needs them.
pub const AT_START: [&str; 10] = [
    "writethen.preferences",
    CHOSEN,
    LOOK,
    "writethen.window",
    "writethen.panels",
    "writethen.zoom",
    "writethen.default-document",
    "writethen.learned",
    "writethen.spelling-language",
    "writethen.date-form",
];
/// There once the user has chosen between Modern and Classic.
pub const LOOK: &str = "writethen.look-chosen";
/// The size of the last window, and the places of the files' windows.
pub const WINDOW: &str = "window";
pub const PLACES: &str = "places";

impl Kept {
    pub fn new() -> Self {
        Self::arranged(system::folders())
    }

    /// The same in a folder of its own, for a self-test, which is not asked to choose a look.
    pub fn within(folder: &Path) -> Self {
        let kept = Self::arranged(system::folders_of(folder));
        kept.set(LOOK, Some("1")).expect("a folder for the self-test");
        kept
    }

    fn arranged([config, data, state, unsaved]: [PathBuf; 4]) -> Self {
        Self { config, data, state, unsaved }
    }

    /// The folder with the copies of what is not saved.
    pub fn unsaved(&self) -> PathBuf {
        self.unsaved.clone()
    }

    fn place(&self, name: &str) -> Option<PathBuf> {
        Some(match name {
            "writethen.preferences" => self.config.join("preferences.json"),
            CHOSEN => self.config.join("language"),
            LOOK => self.config.join("look-chosen"),
            "writethen.spelling-language" => self.config.join("spelling-language"),
            // What the user wrote: windows/mod.rs has these three names as well.
            "writethen.default-document" => self.data.join("default-document"),
            "writethen.learned" => self.data.join("learned-words"),
            "writethen.own-words" => self.data.join("own-words.json"),
            // Where Classic draws its own window in this one.
            "writethen.window" => self.state.join("classic-window.json"),
            "writethen.panels" => self.state.join("panels.json"),
            "writethen.zoom" => self.state.join("zoom.json"),
            "writethen.date-form" => self.state.join("date-form"),
            WINDOW => self.state.join("window.json"),
            PLACES => self.state.join("places.json"),
            _ => return None,
        })
    }

    pub fn get(&self, name: &str) -> Option<String> {
        fs::read_to_string(self.place(name)?).ok()
    }

    /// Keeps a text, or forgets it.
    pub fn set(&self, name: &str, text: Option<&str>) -> io::Result<()> {
        let place = self.place(name).ok_or(io::ErrorKind::NotFound)?;
        match text {
            Some(text) => {
                fs::create_dir_all(place.parent().expect("a file is in a folder"))?;
                replace(&place, text.as_bytes())
            }
            None => match fs::remove_file(place) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
                _ => Ok(()),
            },
        }
    }
}
