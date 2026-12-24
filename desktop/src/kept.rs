//! What WriteThen keeps for the next time, in the folders the XDG Base Directory Specification gives
//! programs: the preferences, the default document and the user's words, by the names the page has
//! for them, and the size of the window.

use std::path::PathBuf;
use std::{env, fs, io};

use gtk::glib;

use crate::files::replace;

pub struct Kept {
    config: PathBuf,
    data: PathBuf,
    state: PathBuf,
}

/// What a window gets as it opens; the page asks for the others when it needs them.
pub const AT_START: [&str; 3] = ["writethen.preferences", "writethen.default-document", "writethen.learned"];
pub const WINDOW: &str = "window";

impl Kept {
    pub fn new() -> Self {
        let state = env::var_os("XDG_STATE_HOME").map(PathBuf::from).filter(|folder| folder.is_absolute());
        Self {
            config: glib::user_config_dir().join("writethen"),
            data: glib::user_data_dir().join("writethen"),
            state: state.unwrap_or_else(|| glib::home_dir().join(".local/state")).join("writethen"),
        }
    }

    /// The same in a folder of its own, for a self-test.
    pub fn within(folder: PathBuf) -> Self {
        let own = |kind| folder.join(kind).join("writethen");
        Self { config: own("config"), data: own("data"), state: own("state") }
    }

    /// The folder with the copies of what is not saved.
    pub fn unsaved(&self) -> PathBuf {
        self.state.join("unsaved")
    }

    fn place(&self, name: &str) -> Option<PathBuf> {
        Some(match name {
            "writethen.preferences" => self.config.join("preferences.json"),
            "writethen.default-document" => self.data.join("default-document"),
            "writethen.learned" => self.data.join("learned-words"),
            "writethen.own-words" => self.data.join("own-words.json"),
            WINDOW => self.state.join("window.json"),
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
