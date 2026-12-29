//! The tables of the other languages (`i18n/`) against the sources: every text that the program shows has its
//! translation, and none in a table is left over. A string counts as such a text if its first letter is a capital and
//! it goes on in small ones, or if it is a sentence; the few that are something else are listed below.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use writethen_core::words::{Language, split_context, split_end};

/// The sources with texts for the screen; of a folder all but the tests.
const SOURCES: [&str; 19] = [
    "core/src/session.rs",
    "core/src/session",
    "core/src/definition.rs",
    "core/src/foreign.rs",
    "core/src/merge.rs",
    "core/src/clock.rs",
    "core/src/count.rs",
    "core/src/style.rs",
    "core/src/wn2.rs",
    "core/src/macwrite/write.rs",
    "core/src/docx/written.rs",
    "core/src/docx_read/left_out.rs",
    "core/src/docx_read/losses.rs",
    "mac/Sources/Core",
    "mac/Sources/WriteThen",
    "web/page",
    "desktop/src",
    "desktop/src/linux",
    "desktop/src/windows",
];

const TESTS: [&str; 4] = ["SelfTest", "CrashTest", "selftest", "tests"];

/// What no reader sees, or what is no text: the names of fonts and keys, and under what something is kept.
const NOT_SHOWN: &[&str] = &[
    // Folders.
    "CloudStorage",
    "Library",
    "Mobile Documents",
    // An element of Word's files.
    "OLEObject",
    // Fonts.
    "Athens",
    "Avant Garde",
    "Bookman",
    "Cairo",
    "Chicago",
    "Courier",
    "Geneva",
    "Helvetica",
    "London",
    "Los Angeles",
    "Monaco",
    "N Helvetica Narrow",
    "New Century Schlbk",
    "New York",
    "Palatino",
    "San Francisco",
    "Symbol",
    "Taliesin",
    "Times",
    "Toronto",
    "Venice",
    "Zapf Chancery",
    "Zapf Dingbats",
    "The meeting is on Saturday the 17th, from 9:30 until noon. There are chairs for forty people.",
    // Keys.
    "ArrowDown",
    "ArrowLeft",
    "ArrowRight",
    "ArrowUp",
    "BackSpace",
    "Control",
    "Ctrl",
    "Ctrl+",
    "Ctrl+Shift+",
    "Ctrl+{1}{2}",
    "Down",
    "End",
    "Enter",
    "Escape",
    "Home",
    "KP_Enter",
    "Left",
    "Meta",
    "Meta+",
    "Next",
    "Page_Down",
    "Page_Up",
    "Prior",
    "Return",
    "Right",
    "Shift+",
    "Tab",
    "+Plus",
    "+Tab",
    "AndModifySelection",
    "ContextMenu",
    "Ctrl+V",
    "Unidentified",
    "Up",
    // The browser's errors.
    "AbortError",
    "NotFoundError",
    // Names that are the same everywhere.
    "English",
    "Nederlands",
    "MacWrite",
    "WriteNow",
    "WriteNow 2.2",
    "WriteThen",
    "Word (.docx)",
    "WriteThen Default Document.wn",
    "{1} – WriteThen",
    "{1}{2} – WriteThen",
    "– WriteThen",
    "WriteThen {1}",
    // For who writes the program.
    "click outside the Change Case buttons: {1}",
    "the core gave a {1} that cannot be read: {2}",
    "AVAToWaYeLTP. fi fl ffi r, y.",
    "Files",
    "Symbol, ",
    "The program does not know this.",
    "Refused",
    // For the terminal.
    "Usage: writethen [FILE]...\nA word processor that aims to behave like WriteNow, for its documents, Word, RTF and \
     text files.\n\n  --selftest FOLDER   tries the program out, with pictures and files in the folder\n  --version           \
     tells the version",
    // Names that systems know.
    "Accept-Language",
    "Alt",
    "AlternateContent",
    "Range",
    "Change",
    "Cache-Control",
    "Content-Security-Policy",
    "Content-Type",
    "JSC_useConcurrentJIT",
    "MS Shell Dlg",
    "Rich Text Format",
    "Runtime.evaluate",
    "User-Agent",
    "WriteThen.First",
    "WriteThen.Turns",
    // Under what the Mac keeps something, and files.
    "AppleLanguages",
    "CFBundleVersion",
    "Centimetres",
    "ClassicAppearance",
    "DateForm",
    "DropChangesByHand",
    "EEEEdMMMMy",
    "LearnedWords",
    "LookChosen",
    "OpenNextTime",
    "Own Words.txt",
    "Picture {1}.png",
    "PlainFontMenu",
    "RulerUnit",
    "StraightQuotationMarks",
    "TXT.rtf",
    "SpellingLanguage",
    "Table Tools",
    "ThickTextPointer",
    "UpdateLater",
    "UpdateToldToMove",
    "WindowPlaces",
    "WriteThen/Unsaved",
    "WriteThenDidLookForCopies",
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_owned()
}

fn sources() -> Vec<PathBuf> {
    let mut files = Vec::new();
    for source in SOURCES {
        let path = root().join(source);
        let folder = std::fs::read_dir(&path).map(|all| all.map(|file| file.unwrap().path()).collect());
        files.extend(folder.unwrap_or_else(|_| vec![path]));
    }
    files.retain(|file| {
        let name = file.file_name().unwrap().to_string_lossy();
        let known =
            ["rs", "swift", "js", "html"].iter().any(|end| file.extension().is_some_and(|e| e == *end));
        known && !TESTS.iter().any(|test| name.contains(test))
    });
    files.sort();
    files
}

/// The strings of a source, with `{1}`, `{2}` for what is filled in, and the lines they are on.
fn strings(file: &Path) -> Vec<(usize, String)> {
    let source = std::fs::read_to_string(file).unwrap();
    if file.extension().is_some_and(|e| e == "html") {
        return page_strings(&source);
    }
    let rust = file.extension().is_some_and(|e| e == "rs");
    // Its own tests stand at the end of a file.
    let tests = source.match_indices("#[cfg(test)]\n").find(|(at, _)| {
        source[*at..].lines().nth(1).is_some_and(|line| line.contains("mod ") && line.ends_with('{'))
    });
    let source = &source[..tests.map_or(source.len(), |(at, _)| at)];
    let mut reader = Reader { rest: source, line: 1, before: ' ', found: Vec::new(), rust };
    while !reader.rest.is_empty() {
        reader.step();
    }
    reader.found
}

/// What a page says itself: the texts between its tags, and what a screen reader or a tooltip has.
fn page_strings(source: &str) -> Vec<(usize, String)> {
    let mut found = Vec::new();
    for (n, line) in source.lines().enumerate() {
        for tag in line.split('<').skip(1) {
            let (tag, text) = tag.split_once('>').unwrap_or((tag, ""));
            let told = ["aria-label=\"", "title=\""].iter().filter_map(|name| tag.split_once(name));
            found.extend(told.map(|(_, rest)| (n + 1, rest.split('"').next().unwrap().to_owned())));
            found.push((n + 1, text.trim().to_owned()));
        }
    }
    found
}

/// Reads as much of Rust, Swift and JavaScript as it takes to know what is a string and what is not.
struct Reader<'a> {
    rest: &'a str,
    line: usize,
    /// The last sign that was no space: whether a `/` begins a pattern.
    before: char,
    found: Vec<(usize, String)>,
    rust: bool,
}

impl Reader<'_> {
    fn take(&mut self, count: usize) {
        self.line += self.rest[..count].matches('\n').count();
        self.rest = &self.rest[count..];
    }

    fn next(&mut self) -> Option<char> {
        let c = self.rest.chars().next()?;
        self.take(c.len_utf8());
        Some(c)
    }

    /// Something of the program, or a comment or a string.
    fn step(&mut self) {
        let to = |rest: &str, end: &str| rest.find(end).map_or(rest.len(), |at| at + end.len());
        if self.rest.starts_with("//") {
            return self.take(to(self.rest, "\n"));
        }
        if self.rest.starts_with("/*") {
            return self.take(to(self.rest, "*/"));
        }
        if self.rust && self.rest.starts_with("r#\"") {
            return self.take(to(self.rest, "\"#"));
        }
        if self.rust && self.rest.starts_with("r\"") {
            return self.take(2 + to(&self.rest[2..], "\""));
        }
        // Bytes are no text.
        if self.rust && self.rest.starts_with("b\"") {
            self.take(2);
            let texts = self.found.len();
            self.string('"');
            return self.found.truncate(texts);
        }
        if self.rest.starts_with("\"\"\"") {
            return self.take(3 + to(&self.rest[3..], "\"\"\""));
        }
        let Some(c) = self.next() else { return };
        match c {
            '"' | '`' => self.string(c),
            // A letter in Rust, or the name of a lifetime.
            '\'' if self.rust => {
                let letter = self.rest.starts_with('\\') || self.rest.chars().nth(1) == Some('\'');
                if letter {
                    self.next().filter(|&c| c == '\\').and_then(|_| self.next());
                    self.take(to(self.rest, "'"));
                }
            }
            '\'' => self.string(c),
            '/' if "(,=:[!&|?{};>".contains(self.before) => {
                while let Some(c) = self.next().filter(|&c| c != '/' && c != '\n') {
                    if c == '\\' {
                        self.next();
                    }
                    if c == '[' {
                        self.take(to(self.rest, "]"));
                    }
                }
            }
            _ => {}
        }
        if !c.is_whitespace() {
            self.before = c;
        }
    }

    fn string(&mut self, quote: char) {
        let line = self.line;
        let (mut text, mut filled) = (String::new(), 0);
        let mut fill = |text: &mut String| {
            filled += 1;
            text.push_str(&format!("{{{filled}}}"));
        };
        while let Some(c) = self.next().filter(|&c| c != quote) {
            match c {
                '\\' if self.rest.starts_with('(') => {
                    self.next();
                    self.program('(', ')');
                    fill(&mut text);
                }
                '\\' => match self.next() {
                    Some('n') => text.push('\n'),
                    Some('u') if self.rest.starts_with('{') => {
                        self.take(self.rest.find('}').unwrap() + 1);
                        text.push('?');
                    }
                    // A string that goes on in the next line.
                    Some('\n') => self.take(self.rest.len() - self.rest.trim_start().len()),
                    Some(c) => text.push(c),
                    None => {}
                },
                '$' if quote == '`' && self.rest.starts_with('{') => {
                    self.next();
                    self.program('{', '}');
                    fill(&mut text);
                }
                '{' if self.rust && self.rest.starts_with('{') => {
                    self.next();
                    text.push('{');
                }
                '{' if self.rust => {
                    self.take(self.rest.find('}').unwrap_or(0) + 1);
                    fill(&mut text);
                }
                c => text.push(c),
            }
        }
        self.found.push((line, text));
    }

    /// What is filled in, up to its end: it may have strings of its own.
    fn program(&mut self, open: char, close: char) {
        let mut depth = 1;
        while depth > 0 && !self.rest.is_empty() {
            depth += i32::from(self.rest.starts_with(open)) - i32::from(self.rest.starts_with(close));
            self.step();
        }
    }
}

/// Whether a string looks like a text for a reader.
fn is_text(string: &str) -> bool {
    let words = pieces(string).concat();
    let Some(first) = words.find(char::is_alphabetic) else { return false };
    let small = words[first..].chars().filter(|c| c.is_lowercase()).count();
    let capital = words[first..].starts_with(char::is_uppercase);
    let sentence = words.contains(' ') && words.trim_end().ends_with(['.', ':', '?']) && !words.contains("_");
    // How a line is drawn, and what stands in for a font.
    let mut start = string.chars();
    let drawn = start.next() == Some('M') && start.next().is_some_and(|c| "-{0123456789".contains(c));
    let fonts = words.ends_with("serif") || words.ends_with("monospace");
    let terminal = words.starts_with("writethen: ");
    small > 0 && (capital || sentence) && !words.contains("::") && !drawn && !fonts && !terminal
}

/// What stands round what is filled in.
fn pieces(text: &str) -> Vec<&str> {
    text.split('{')
        .enumerate()
        .map(|(n, s)| if n == 0 { s } else { s.split_once('}').map_or("", |s| s.1) })
        .collect()
}

/// What is filled in: the numbers, and how.
fn places(text: &str) -> Vec<(&str, &str)> {
    let all = text.split('{').skip(1).filter_map(|s| s.split_once('}'));
    all.map(|(place, _)| place.split_once(' ').unwrap_or((place, ""))).collect()
}

fn tables() -> Vec<Language> {
    Language::all().iter().map(|(code, _)| Language::find(code, false)).collect()
}

/// The table's English texts without their contexts and what may stand after them or not.
fn known(language: Language) -> BTreeSet<&'static str> {
    language.texts().iter().map(|(key, _)| split_end(split_context(key).0).0).collect()
}

#[test]
fn every_text_has_a_translation() {
    for language in tables() {
        let known = known(language);
        let mut missing = Vec::new();
        for file in sources() {
            for (line, string) in strings(&file) {
                let text = string.trim_start().trim_end_matches('\n');
                let name = split_end(text).0;
                // What another word is put behind.
                let goes_on =
                    |key: &&str| key.strip_prefix(text).is_some_and(|rest| rest.trim_start() == "{1}");
                if is_text(text)
                    && !NOT_SHOWN.contains(&text)
                    && !known.contains(name)
                    && !known.iter().any(goes_on)
                {
                    missing.push(format!("{}:{line}: {text}", file.strip_prefix(root()).unwrap().display()));
                }
            }
        }
        assert!(missing.is_empty(), "{} has nothing for\n{}", language.code(), missing.join("\n"));
    }
}

/// The styles that Word's own documents bring with them, by the names that Word shows in English.
const OF_WORD: [&str; 8] =
    ["Title", "Subtitle", "List Paragraph", "No Spacing", "Quote", "Caption", "Strong", "Emphasis"];

#[test]
fn nothing_is_left_over() {
    let strings: BTreeSet<String> =
        sources().iter().flat_map(|file| strings(file)).map(|(_, text)| text).collect();
    let texts: BTreeSet<&str> = strings.iter().map(|text| text.trim_start().trim_end_matches('\n')).collect();
    let names: BTreeSet<&str> = texts.iter().map(|text| split_end(text).0).collect();
    let unused: Vec<&&str> = NOT_SHOWN.iter().filter(|text| !texts.contains(**text)).collect();
    assert!(unused.is_empty(), "listed here and not in the sources: {unused:?}");
    for language in tables() {
        // A text with something behind it may be put together: "Undo" and the name of a step.
        let is_used = |key: &str| {
            let made = |text: &&str| {
                let rest = key.strip_prefix(*text);
                text.len() > 3
                    && rest.is_some_and(|rest| !pieces(rest).concat().contains(char::is_alphabetic))
            };
            names.contains(key) || texts.iter().any(made)
        };
        let of_word = |key: &str| {
            let heading = key.strip_prefix("Heading ").is_some_and(|level| level.len() == 1);
            heading || OF_WORD.contains(&key)
        };
        let unused: Vec<&str> = known(language)
            .into_iter()
            .filter(|key| *key != "English" && !is_used(key) && !of_word(key))
            .collect();
        assert!(
            unused.is_empty(),
            "{} has these, which are nowhere:\n{}",
            language.code(),
            unused.join("\n")
        );
    }
}

#[test]
fn translations_are_whole() {
    let mut faults = Vec::new();
    for language in tables() {
        let texts = language.texts();
        let contexts: BTreeSet<&str> = texts.iter().map(|(key, _)| split_context(key).1).collect();
        for (key, translations) in texts {
            let (english, _) = split_context(key);
            let numbers = |text| places(text).iter().map(|place| place.0).collect::<BTreeSet<_>>();
            for text in translations {
                let mut wrong =
                    |what: &str| faults.push(format!("{}: {what}: {key}: {text}", language.code()));
                if numbers(english) != numbers(text) {
                    wrong("not the same is filled in");
                }
                for (_, how) in places(text) {
                    if !["", "number", "text"].contains(&how)
                        && !contexts.contains(how.to_lowercase().as_str())
                    {
                        wrong("a context that nothing has");
                    }
                }
                let end =
                    |text: &str| ["…", ":", ".", "?", " ", "»"].into_iter().find(|end| text.ends_with(end));
                let short = english.ends_with("in.") || english.chars().count() <= 3;
                if !short && end(english) != end(text) {
                    wrong("another end");
                }
                if text.is_empty() || text.contains('\'') || text.starts_with(' ') || text.contains("  ") {
                    wrong("not written well");
                }
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// No text may be shown twice over in one language as if it were English: what comes through two of the functions
/// that look a text up would be translated again.
#[test]
fn a_translation_is_not_translated() {
    for language in ["nl"].map(|code| [false, true].map(|mac| Language::find(code, mac))).concat() {
        let mut faults = Vec::new();
        for (key, _) in language.texts() {
            let (english, context) = split_context(key);
            if english.contains('{') || !context.is_empty() {
                continue;
            }
            let said = language.say(english, "");
            let again = language.say(&said, "");
            if again != said {
                faults.push(format!("{english}: {said}: {again}"));
            }
        }
        assert!(faults.is_empty(), "{}", faults.join("\n"));
    }
}
