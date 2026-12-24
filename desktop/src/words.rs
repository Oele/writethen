//! The program's own texts in the language that the user chose, from the table of the core (i18n/README.md). They are
//! written in English, and said where they come on the screen: here in the dialogs and the names of windows, and by
//! the page what that shows, as why a file could not be saved.

use std::sync::{LazyLock, RwLock};

use writethen_core::words::Language;

use crate::system;

/// Under this name the page keeps the language that was chosen; nothing for the computer's.
pub const CHOSEN: &str = "writethen.language";

/// The computer's languages, the first one first.
pub static COMPUTERS: LazyLock<Vec<String>> = LazyLock::new(system::languages);

static SPOKEN: RwLock<Language> = RwLock::new(Language::ENGLISH);

/// Speaks the language chosen from now on, or the first of the computer's that there is a table for.
pub fn speak(chosen: Option<&str>, computers: &[String]) {
    let language = |code: &str| Language::find(code, false);
    let there =
        |code: &&str| code.split(['-', '_', '.']).next() == Some("en") || language(code) != language("en");
    let code = chosen.or_else(|| computers.iter().map(String::as_str).find(there));
    *SPOKEN.write().unwrap() = language(code.unwrap_or("en"));
}

/// The code of that language, "en" for English.
pub fn code() -> &'static str {
    SPOKEN.read().unwrap().code()
}

pub fn say(text: &str) -> String {
    SPOKEN.read().unwrap().say(text, "")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_language_chosen_or_the_computers() {
        let computers = |codes: &[&str]| codes.iter().map(|code| code.to_string()).collect::<Vec<_>>();
        let dutch = ["Naamloos", "Naamloos 2"];
        for (chosen, codes, there) in [
            (None, &["nl_NL.UTF-8", "nl_NL", "nl", "C"][..], dutch),
            (None, &["fr-FR", "nl-BE", "en-US"], dutch),
            (None, &["en-GB", "nl-NL"], ["Untitled", "Untitled 2"]),
            (None, &["C"], ["Untitled", "Untitled 2"]),
            (Some("nl"), &["en-GB"], dutch),
            (Some("en"), &["nl-NL"], ["Untitled", "Untitled 2"]),
        ] {
            speak(chosen, &computers(codes));
            assert_eq!(["Untitled", "Untitled 2"].map(say), there, "{chosen:?} {codes:?}");
            assert_eq!(code(), if there == dutch { "nl" } else { "en" }, "{chosen:?} {codes:?}");
        }
        speak(Some("en"), &[]);
    }
}
