//! WriteThen's own texts in other languages than English. The program is written in English, and a text is looked up
//! where it comes on the screen, by its English words: the shells ask through the C interface, the core itself for the
//! names of styles, definitions and dates. Each language is a table in `i18n/`, whose README says how it is written.

use std::collections::HashMap;
use std::sync::LazyLock;

/// The tables there are: a language's code and its texts.
const TABLES: [(&str, &str); 1] = [("nl", include_str!("../../i18n/nl.json"))];

static LANGUAGES: LazyLock<Vec<Table>> =
    LazyLock::new(|| TABLES.iter().map(|(code, json)| Table::read(code, json).unwrap()).collect());

/// A language the program can speak. English is the one its texts are written in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Language {
    /// Its place in `TABLES`, from 1; 0 is English.
    number: usize,
    /// Whether it uses the words that a Mac has where others have their own.
    mac: bool,
}

/// What a text is after the other languages' rules.
#[derive(Debug)]
struct Table {
    code: &'static str,
    /// What is said elsewhere, and what on a Mac.
    texts: HashMap<String, [String; 2]>,
    /// The texts with something filled in, those that say most first.
    patterns: Vec<String>,
}

impl Language {
    pub const ENGLISH: Language = Language { number: 0, mac: false };

    /// The language of a code as systems have it, such as "nl", "nl-BE" or "nl_NL.UTF-8"; English for one that there
    /// is no table of.
    pub fn find(code: &str, mac: bool) -> Self {
        let code = code.split(['-', '_', '.']).next().unwrap_or_default().to_ascii_lowercase();
        let number = LANGUAGES.iter().position(|t| t.code == code).map_or(0, |n| n + 1);
        Language { number, mac }
    }

    /// The languages besides English: the code and the name of each, in the language itself.
    pub fn all() -> Vec<(&'static str, &'static str)> {
        LANGUAGES.iter().map(|t| (t.code, t.texts["English [name]"][0].as_str())).collect()
    }

    fn table(self) -> Option<&'static Table> {
        LANGUAGES.get(self.number.checked_sub(1)?)
    }

    pub fn code(self) -> &'static str {
        self.table().map_or("en", |t| t.code)
    }

    /// What `text` is in this language, where the table has it. `context` is for words that mean one thing in one
    /// place and another elsewhere; a text that the table does not have for it is taken without.
    pub fn find_text(self, text: &str, context: &str) -> Option<String> {
        let start = text.len() - text.trim_start().len();
        let said = self.look_up(&text[start..], context)?;
        Some(format!("{}{said}", &text[..start]))
    }

    fn look_up(self, text: &str, context: &str) -> Option<String> {
        let table = self.table()?;
        let mac = usize::from(self.mac);
        if !context.is_empty()
            && let Some(said) = self.exact(text, context)
        {
            return Some(said.to_owned());
        }
        if let Some(said) = table.texts.get(text) {
            return Some(said[mac].clone());
        }
        // The same name has a colon after it, three dots or nothing, by the place it is in.
        let (name, end) = split_end(text);
        for other in ["", ":", "…"] {
            if let Some(said) = table.texts.get(&format!("{name}{other}")) {
                return Some(format!("{}{end}", split_end(&said[mac]).0));
            }
        }
        if end == ":" {
            return self.look_up(name, context).map(|said| said + end);
        }
        table.patterns.iter().find_map(|key| {
            let (pattern, only) = split_context(key);
            if !only.is_empty() && only != context {
                return None;
            }
            let parts = matched(pattern, text)?;
            Some(self.fill(&table.texts[key][mac], &parts))
        })
    }

    /// What the table has for this context alone.
    fn exact(self, text: &str, context: &str) -> Option<&'static str> {
        Some(self.table()?.texts.get(&format!("{text} [{context}]"))?[usize::from(self.mac)].as_str())
    }

    /// `text` in this language, or as it is.
    pub fn say(self, text: &str, context: &str) -> String {
        self.find_text(text, context).unwrap_or_else(|| text.to_owned())
    }

    /// Puts what was found in its places: `{1}` as it is, `{1 number}` as a number, and with any other word in this
    /// language, with that word for its context; `{1 Word}` gives it a capital.
    fn fill(self, said: &str, parts: &[&str]) -> String {
        let mut out = String::new();
        let mut rest = said;
        while let Some((before, (place, after))) =
            rest.split_once('{').and_then(|(before, more)| Some((before, more.split_once('}')?)))
        {
            out.push_str(before);
            let (n, how) = place.split_once(' ').unwrap_or((place, ""));
            let part = n
                .parse::<usize>()
                .ok()
                .and_then(|n| parts.get(n.checked_sub(1)?))
                .copied()
                .unwrap_or_default();
            match how {
                "" => out.push_str(part),
                "number" => out.push_str(&self.number(part)),
                context => {
                    // "text" is no context, but the word for none.
                    let text = self.say(part, &context.to_lowercase());
                    let mut letters = text.chars();
                    // With a capital there, what is filled in has one too.
                    match letters.next().filter(|_| context.starts_with(char::is_uppercase)) {
                        Some(first) => out.extend(first.to_uppercase().chain(letters)),
                        None => out.push_str(&text),
                    }
                }
            }
            rest = after;
        }
        out.push_str(rest);
        out
    }

    /// A number written with a decimal point.
    pub fn number(self, number: &str) -> String {
        number.replace('.', &self.say(".", "decimals"))
    }

    /// The names of WriteNow's own styles, which are English in every document. One that a user has made has the name
    /// that was given to it.
    pub fn style_name(self, name: &str) -> String {
        self.of_styles()
            .find_map(|(key, shown)| refilled(key, shown, name))
            .unwrap_or_else(|| name.to_owned())
    }

    /// The name in a document of a style that is called so on the screen.
    pub fn style_named(self, shown: &str) -> String {
        self.of_styles()
            .find_map(|(key, said)| refilled(said, key, shown))
            .unwrap_or_else(|| shown.to_owned())
    }

    /// The styles' names that the table has, and what they are on the screen.
    fn of_styles(self) -> impl Iterator<Item = (&'static str, &'static str)> {
        let texts = self.table().into_iter().flat_map(|t| &t.texts);
        texts.filter_map(move |(key, said)| {
            Some((key.strip_suffix(" [style]")?, said[usize::from(self.mac)].as_str()))
        })
    }

    /// Every text of the table with its translations, for the tests.
    #[doc(hidden)]
    pub fn texts(self) -> Vec<(&'static str, [&'static str; 2])> {
        let texts = self.table().into_iter().flat_map(|t| &t.texts);
        texts.map(|(key, [other, mac])| (key.as_str(), [other.as_str(), mac.as_str()])).collect()
    }
}

/// A name, and the colon or the three dots after it.
#[doc(hidden)]
pub fn split_end(text: &str) -> (&str, &str) {
    text.split_at(text.trim_end_matches([':', '…']).len())
}

/// A key without the context at its end.
#[doc(hidden)]
pub fn split_context(key: &str) -> (&str, &str) {
    key.strip_suffix(']').and_then(|k| k.rsplit_once(" [")).unwrap_or((key, ""))
}

/// `text`, which is as `pattern` has it, as `other` has it, with the same filled in.
fn refilled(pattern: &str, other: &str, text: &str) -> Option<String> {
    let parts = matched(pattern, text)?;
    Some(
        parts
            .iter()
            .enumerate()
            .fold(other.to_owned(), |s, (n, part)| s.replace(&format!("{{{}}}", n + 1), part)),
    )
}

/// What stands in `text` where `pattern` has `{1}`, `{2}` and so on, if it is such a text.
fn matched<'a>(pattern: &str, text: &'a str) -> Option<Vec<&'a str>> {
    let mut words = pattern
        .split('{')
        .enumerate()
        .map(|(n, s)| if n == 0 { s } else { s.split_once('}').map_or("", |s| s.1) });
    let mut rest = text.strip_prefix(words.next()?)?;
    if !pattern.contains('{') {
        return rest.is_empty().then(Vec::new);
    }
    let mut parts = Vec::new();
    let mut words = words.peekable();
    while let Some(word) = words.next() {
        let end = if words.peek().is_none() {
            rest.len().checked_sub(word.len()).filter(|_| rest.ends_with(word))?
        } else {
            // Something is filled in everywhere.
            let from = rest.chars().next()?.len_utf8();
            from + rest[from..].find(word)?
        };
        if end == 0 {
            return None;
        }
        parts.push(&rest[..end]);
        rest = &rest[end + word.len()..];
    }
    Some(parts)
}

impl Table {
    fn read(code: &'static str, json: &str) -> Result<Table, String> {
        let mut texts = HashMap::new();
        let mut reader = Json { rest: json };
        reader.object(&mut texts)?;
        if !reader.rest.trim().is_empty() {
            return Err(format!("more after the table: {}", reader.here()));
        }
        let words = |key: &String| {
            split_context(key).0.split('{').map(|s| s.split_once('}').map_or(s, |s| s.1).len()).sum::<usize>()
        };
        let mut patterns: Vec<String> = texts.keys().filter(|key| key.contains("{1}")).cloned().collect();
        patterns.sort_by_key(|key| (std::cmp::Reverse(words(key)), key.clone()));
        Ok(Table { code, texts, patterns })
    }
}

/// As much of JSON as the tables have: objects of texts, of pairs of texts, and of such objects, which are there to
/// keep together what belongs together.
struct Json<'a> {
    rest: &'a str,
}

impl Json<'_> {
    fn here(&self) -> String {
        self.rest.chars().take(40).collect()
    }

    fn takes(&mut self, sign: char) -> bool {
        self.rest = self.rest.trim_start();
        let there = self.rest.strip_prefix(sign);
        self.rest = there.unwrap_or(self.rest);
        there.is_some()
    }

    fn needs(&mut self, sign: char) -> Result<(), String> {
        if self.takes(sign) { Ok(()) } else { Err(format!("no {sign} before {}", self.here())) }
    }

    fn object(&mut self, texts: &mut HashMap<String, [String; 2]>) -> Result<(), String> {
        self.needs('{')?;
        loop {
            let key = self.string()?;
            self.needs(':')?;
            if self.rest.trim_start().starts_with('{') {
                self.object(texts)?;
            } else {
                let said = if self.takes('[') {
                    let other = self.string()?;
                    self.needs(',')?;
                    let mac = self.string()?;
                    self.needs(']')?;
                    [other, mac]
                } else {
                    let same = self.string()?;
                    [same.clone(), same]
                };
                if texts.insert(key.clone(), said).is_some() {
                    return Err(format!("{key} is there twice"));
                }
            }
            if !self.takes(',') {
                return self.needs('}');
            }
        }
    }

    fn string(&mut self) -> Result<String, String> {
        self.needs('"')?;
        let mut out = String::new();
        let mut letters = self.rest.char_indices();
        while let Some((at, c)) = letters.next() {
            match c {
                '"' => {
                    self.rest = &self.rest[at + 1..];
                    return Ok(out);
                }
                '\\' => match letters.next() {
                    Some((_, 'n')) => out.push('\n'),
                    Some((_, c @ ('"' | '\\' | '/'))) => out.push(c),
                    _ => return Err(format!("a sign that is not known in {}", self.here())),
                },
                c => out.push(c),
            }
        }
        Err(format!("a text without an end: {}", self.here()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn languages() {
        let codes = ["nl", "nl-NL", "nl_BE.UTF-8", "NL"].map(|c| Language::find(c, false).code());
        assert_eq!(codes, ["nl"; 4]);
        assert_eq!(["en-GB", "fr", "", "nld"].map(|c| Language::find(c, true).code()), ["en"; 4]);
        assert_eq!(Language::all(), [("nl", "Nederlands")]);
        assert_eq!(Language::default().say("Cut", ""), "Cut");
        assert_eq!(Language::default().find_text("Cut", ""), None);
    }

    #[test]
    fn texts() {
        let [other, mac] = [false, true].map(|mac| Language::find("nl", mac));
        assert_eq!([other, mac].map(|l| l.say("Cut", "")), ["Knippen", "Knip"]);
        // What is filled in is said too, and the sentence keeps its capital.
        assert_eq!([other, mac].map(|l| l.say("Undo Typing", "")), ["Typen ongedaan maken", "Herstel typen"]);
        let files = "“Cut” heeft alleen tekst, en geen stijlen.";
        assert_eq!(mac.say("“Cut” has text alone, and no styles.", ""), files, "a file’s name stays");
        assert_eq!(mac.say("Nothing of the kind", ""), "Nothing of the kind");
        assert_eq!(mac.find_text("Nothing of the kind", ""), None);
        assert_eq!(mac.number("2.54"), "2,54");
    }

    #[test]
    fn styles() {
        let dutch = Language::find("nl", true);
        assert_eq!(dutch.style_name("Body Style"), "Hoofdtekst");
        assert_eq!(dutch.style_named("Hoofdtekst"), "Body Style");
        // Word's own, which it says in the reader's language too.
        assert_eq!([dutch.style_name("Heading 2"), dutch.style_named("Kop 2")], ["Kop 2", "Heading 2"]);
        assert_eq!(dutch.style_name("Paragraph Style-12"), "Alineastijl-12");
        assert_eq!(dutch.style_named("Alineastijl-12"), "Paragraph Style-12");
        // A name of the user's own may be a word of the program's.
        assert_eq!([dutch.style_name("Cut"), dutch.style_named("Knip")], ["Cut", "Knip"]);
    }

    #[test]
    fn patterns() {
        assert_eq!(matched("Undo {1}", "Undo Page Break"), Some(vec!["Page Break"]));
        assert_eq!([matched("Undo", "Undo"), matched("Undo", "Undone")], [Some(vec![]), None]);
        assert_eq!(matched("{1} in. {2}", "1.5 in. Left"), Some(vec!["1.5", "Left"]));
        assert_eq!(matched("“{1}” or “{2}”?", "“a” or “b”?"), Some(vec!["a", "b"]));
        for (pattern, text) in
            [("Undo {1}", "Undo "), ("Undo {1}", "Redo Typing"), ("{1} in. {2}", " in. Left"), ("{1}x", "")]
        {
            assert_eq!(matched(pattern, text), None, "{pattern}");
        }
        for wrong in [
            "",
            "{\"a\": 1}",
            "{\"a\": \"b\" \"c\"}",
            "{\"a\": \"b\", \"a\": \"c\"}",
            "{\"a\": \"b\"} {",
            "{\"a\": \"b",
        ] {
            assert!(Table::read("xx", wrong).is_err(), "{wrong}");
        }
    }
}
