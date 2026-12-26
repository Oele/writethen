//! Check Spelling in Dutch, which WriteNow did not have. words/dutch.txt has the words, and marks at those
//! that compounds are made of (words/make_dutch.py says how they were found).

use super::{Words, changes, mark};

/// Two vowels that would be read as one sound: a compound has a hyphen between them ("zee-eend").
const CLASH: [&str; 16] =
    ["aa", "ae", "ai", "au", "ee", "ei", "eu", "ie", "ii", "ij", "oe", "oi", "oo", "ou", "ui", "uu"];
/// Two letters for one vowel, after which an s is written without an apostrophe ("cadeaus").
const DIGRAPHS: [&str; 12] = ["aa", "au", "ee", "ei", "eu", "ie", "ij", "oe", "oo", "ou", "ui", "uu"];
const VOWELS: &str = "aeiouyáàâäéèêëíìîïóòôöúùûü";

/// What sounds the same or nearly so, or is often taken for it: the first guesses have either in the place
/// of the other.
const ALIKE: [(&str, &str); 39] = [
    ("d", "t"),
    ("dt", "d"),
    ("dt", "t"),
    ("ei", "ij"),
    ("ou", "au"),
    ("ouw", "ou"),
    ("auw", "au"),
    ("ch", "g"),
    ("ch", "k"),
    ("sch", "sg"),
    ("sch", "s"),
    ("sch", "sj"),
    ("s", "z"),
    ("f", "v"),
    ("b", "p"),
    ("c", "k"),
    ("c", "s"),
    ("qu", "kw"),
    ("x", "ks"),
    ("ph", "f"),
    ("th", "t"),
    ("ng", "n"),
    ("i", "ie"),
    ("i", "y"),
    ("ie", "y"),
    ("ij", "y"),
    ("u", "oe"),
    ("eu", "u"),
    ("eau", "o"),
    ("eau", "oo"),
    ("e", "en"),
    ("s", "'s"),
    ("isch", "ies"),
    ("lijk", "lik"),
    ("tie", "sie"),
    ("s", "sie"),
    ("ctie", "xie"),
    ("ies", "y's"),
    ("kado", "cadeau"),
];
/// Letters that are the same but for what is on or under them.
const SAME: [&str; 9] = ["aàáâä", "eèéêë", "iìíîï", "oòóôö", "uùúûü", "cç", "nñ", "2²", "3³"];

/// Whether a word is right, given in lower case and as it is written.
pub(super) fn is_right(words: &Words, word: &str, written: &str) -> bool {
    // "IJs", and not what a keyboard makes of it.
    let half_digraph = written.starts_with("Ij") && !words.written(word).starts_with("Ij");
    // "veiligheids-" of "veiligheids- en gezondheidsregels".
    let part = || written.ends_with('-') && words.entry(word).is_some_and(|e| e.has(mark::FIRST));
    let is_known = || knows(words, word, written.contains(char::is_uppercase));
    !half_digraph && (is_known() || has_bare_capital(words, word, written)) || part()
}

/// "Eén" for "één": a capital goes without the accent of its letter.
fn has_bare_capital(words: &Words, word: &str, written: &str) -> bool {
    let accented = match written.chars().next() {
        Some('A') => "àáâ",
        Some('E') => "èéê",
        Some('I') => "ìíî",
        Some('O') => "òóô",
        Some('U') => "ùúû",
        _ => return false,
    };
    accented.chars().any(|letter| knows(words, &format!("{letter}{}", &word[1..]), true))
}

/// Whether there is such a word, given in lower case; `capital` is whether it had one, for a name needs it.
pub(super) fn knows(words: &Words, word: &str, capital: bool) -> bool {
    if let Some(entry) = words.entry(word)
        && !entry.has(mark::PART)
    {
        return !entry.has(mark::SLIP) && (capital || !entry.has(mark::CAPITAL));
    }
    parts(words, word).is_some() || has_apostrophe(words, word, capital) || is_number(word)
}

/// "foto's", "baby's" and "tv's".
fn has_apostrophe(words: &Words, word: &str, capital: bool) -> bool {
    word.strip_suffix("'s").is_some_and(|stem| {
        let vowel = stem.ends_with(['a', 'i', 'o', 'u', 'y']) && !DIGRAPHS.iter().any(|d| stem.ends_with(d));
        (vowel || !stem.contains(|c| VOWELS.contains(c))) && knows(words, stem, capital)
    })
}

/// "5", "5e" and "20ste".
fn is_number(word: &str) -> bool {
    let end = word.trim_start_matches(|c: char| c.is_ascii_digit());
    end.len() < word.len() && ["", "e", "de", "ste"].contains(&end)
}

/// The parts of a compound: one or two first ones and a last one.
pub(super) fn parts<'a>(words: &Words, word: &'a str) -> Option<Vec<&'a str>> {
    let last = |part: &str| words.entry(part).is_some_and(|e| e.has(mark::LAST));
    seams(words, word).find_map(|i| {
        let (first, rest) = word.split_at(i);
        let middle = || seams(words, rest).find(|&j| j > 3 && last(&rest[j..]));
        if last(rest) {
            Some(vec![first, rest])
        } else {
            middle().map(|j| vec![first, &rest[..j], &rest[j..]])
        }
    })
}

/// Where a first part ends and another part may start.
fn seams<'a>(words: &'a Words, word: &'a str) -> impl Iterator<Item = usize> {
    words.starts(word).filter(|(_, entry)| entry.has(mark::FIRST)).map(|(end, _)| end).filter(move |&i| {
        let clash = |two: &&str| word[..i].ends_with(&two[..1]) && word[i..].starts_with(&two[1..]);
        i < word.len() && !CLASH.iter().any(clash)
    })
}

/// What stands behind a loose 's, short for "des": "'s avonds".
const GENITIVES: [&str; 14] = [
    "avonds",
    "dinsdags",
    "donderdags",
    "maandags",
    "middags",
    "morgens",
    "nachts",
    "ochtends",
    "vrijdags",
    "winters",
    "woensdags",
    "zaterdags",
    "zomers",
    "zondags",
];

/// "'s avonds" and "'t boek" for "s'avonds" and "t'boek", with the apostrophe behind the letter that it stands
/// before, and for "savonds"; lower case.
fn loose(words: &Words, word: &str) -> Option<String> {
    let (letter, rest) = word.split_at_checked(1)?;
    let bare = rest.strip_prefix('\'');
    let is_right = match letter {
        "s" => GENITIVES.contains(&bare.unwrap_or(rest)),
        "t" => bare.is_some_and(|rest| words.entry(rest).is_some_and(|e| !e.has(mark::PART | mark::SLIP))),
        _ => false,
    };
    is_right.then(|| format!("'{letter} {}", bare.unwrap_or(rest)))
}

/// The guesses for a word in lower case, the likeliest first: an apostrophe on the wrong side of an s or a t, two letters swapped, then what sounds alike,
/// then the other changes of one letter, in the order they have in English. If none of that is a word, two
/// things that sound alike. Compounds that are not in the list stand behind the words that are, for a short
/// part fits nearly anywhere ("burgermeesterm"), and names behind both, but a longer word that only lacks its
/// capital does not: "Amsterdam".
pub(super) fn guesses(letters: &str, words: &Words) -> Vec<String> {
    let is_name = |word: &str| words.entry(word).is_some_and(|e| e.has(mark::CAPITAL));
    let right = |word: &str| match word.split_once('-') {
        Some((a, b)) => a.len() > 2 && b.len() > 2 && knows(words, a, true) && knows(words, b, true),
        None => knows(words, word, true),
    };
    let (mut found, mut compounds, mut names) = (Vec::new(), Vec::new(), Vec::new());
    let mut add = |mut changed: Vec<String>| {
        changed.retain(|w| right(w));
        changed.sort_unstable_by_key(|w| (words.entry(w).is_none(), w.clone()));
        for word in changed {
            let kind = if is_name(&word) && (word != letters || word.chars().count() < 5) {
                &mut names
            } else if words.entry(&word).is_none() && !word.contains(['\'', '-']) {
                &mut compounds
            } else {
                &mut found
            };
            if !kind.contains(&word) {
                kind.push(word);
            }
        }
        found.len() + compounds.len() + names.len()
    };
    let [mut swapped, put_in, left_out, other] = changes(letters);
    // Not two that are the same.
    swapped.retain(|w| w != letters);
    let alike = alike(letters);
    let mut count = 0;
    for changed in [swapped, alike.clone(), vec![letters.to_owned()], put_in, left_out, other] {
        count = add(changed);
    }
    if count == 0 {
        add(alike.iter().flat_map(|w| self::alike(w)).collect());
    }
    found.append(&mut compounds);
    found.append(&mut names);
    loose(words, letters).into_iter().chain(found).collect()
}

/// A word with one thing in it written as another that sounds alike: one of the pairs, a letter doubled
/// or a double one single, or a hyphen between two vowels.
fn alike(word: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (a, b) in ALIKE.iter().flat_map(|&(a, b)| [(a, b), (b, a)]) {
        out.extend(word.match_indices(a).map(|(i, _)| [&word[..i], b, &word[i + a.len()..]].concat()));
    }
    for (i, c) in word.char_indices() {
        for other in SAME.iter().filter(|s| s.contains(c)).flat_map(|s| s.chars()).filter(|&o| o != c) {
            out.push(format!("{}{other}{}", &word[..i], &word[i + c.len_utf8()..]));
        }
    }
    let clash = |i: &usize| CLASH.iter().any(|two| word[i - 1..].starts_with(two));
    out.extend(
        (1..word.len())
            .filter(|&i| word.is_char_boundary(i - 1))
            .filter(clash)
            .map(|i| [&word[..i], "-", &word[i..]].concat()),
    );
    let mut before = None;
    for (i, c) in word.char_indices().filter(|(_, c)| c.is_alphabetic()) {
        let next = i + c.len_utf8();
        if before == Some(c) {
            out.push([&word[..i], &word[next..]].concat());
        } else if !word[next..].starts_with(c) {
            out.push([&word[..next], &word[i..]].concat());
        }
        before = Some(c);
    }
    out
}

#[cfg(test)]
mod tests;
