use std::fs::read_to_string;
use std::time::{Duration, Instant};

use super::*;
use crate::document::{Position, Story};
use crate::find::Place;
use crate::format::CharFormat;
use crate::spelling::{self, Language};

const DUTCH: &str = include_str!("../../../../words/dutch.txt");

fn right(word: &str, words: &Words) -> bool {
    spelling::is_right(word, words, |_| false, |_| false)
}

fn words_of(line: &str) -> Vec<String> {
    let mut story = Story::default();
    story.insert(Position::new(0, 0), line, &CharFormat::default());
    let place = Place { story: &story, paragraphs: 0..1 };
    spelling::words(&place).into_iter().map(|(.., word)| word).collect()
}

fn wrong_ones<'a>(text: &'a str, words: &Words) -> Vec<&'a str> {
    text.split(' ').filter(|w| words_of(w).iter().any(|w| !right(w, words))).collect()
}

#[test]
fn right_and_wrong() {
    let words = Words::parse(DUTCH);
    assert_eq!(words.language(), Language::Dutch);
    let all = "Fietsenmakers financi\u{eb}le zee-eend auto-ongeluk zo\u{2019}n \u{2019}s-Gravenhage \u{2019}t \
        Amsterdam AMSTERDAM Nederlandse IJsselmeer ijs IJs IJS DNA PvdA CO\u{2082}-uitstoot vicieuze ad hoc \
        5 5e 20ste veiligheids- en gezondheidsregels \u{2019}s avonds 's nachts \u{2019}t";
    assert_eq!(wrong_ones(all, &words), [""; 0]);
    // A name has its capital, and the digraph two.
    let none = "amsterdam nederlandse dna Ijsselmeer Ijs fietsemakers financiele zeeeend autoongeluk 20steen \
        jaarlijk veiligheids gezondheits- xqz";
    assert_eq!(wrong_ones(none, &words), none.split_whitespace().collect::<Vec<_>>());
}

/// A capital goes without the accent that its letter has.
#[test]
fn capitals_without_an_accent() {
    let words = Words::parse(DUTCH);
    let all = "E\u{e9}n \u{c9}\u{e9}n E\u{e9}n- E\u{e9}nmaal E\u{e9}nrichtingsverkeer V\u{f3}\u{f3}r";
    assert_eq!(wrong_ones(all, &words), [""; 0]);
    let none = "e\u{e9}n Vo\u{f3}r Ee\u{e9}n E\u{e9}";
    assert_eq!(wrong_ones(none, &words), none.split(' ').collect::<Vec<_>>());
}

/// What was added to OpenTaal's words.
#[test]
fn more_words() {
    let words = Words::parse(DUTCH);
    let all = "emoji emoji's emojitoetsenbord trackpad trackpads trackpadgebruiker uiterlijken Edge Legal";
    assert_eq!(wrong_ones(all, &words), [""; 0]);
    assert_eq!(wrong_ones("edge legal", &words), ["edge", "legal"]);
}

/// Words that are in no list: two or three parts with what Dutch has between them.
#[test]
fn compounds() {
    let words = Words::parse(DUTCH);
    let all = "boekenkastdeurtje stadsmuseumdirecteur appeltaartrecept klantenservicemedewerkster \
        regeringsbesluitenlijst vakantiehuisjesverhuurder kattenbakverhaal geboortekaartje spinachtig \
        tweehonderdtwee\u{eb}ntachtig";
    for word in all.split_whitespace() {
        assert!(right(word, &words), "{word}");
        assert!(words.entry(word).is_none(), "{word} is in the list");
    }
    // Without the s it has to have, with the wrong vowels at the seam, with a part that is none, too many.
    let none = "regeringbeleidsplan veiligheidriem boekekast mediaaandacht veertrekken \
        bedrijvenverzamelgebouwbeheerderskosten";
    for word in none.split_whitespace() {
        assert!(!right(word, &words), "{word}");
    }
}

#[test]
fn an_apostrophe_after_a_vowel() {
    let words = Words::parse(DUTCH);
    for word in "foto's baby's taxi's menu's Anna's tv's filmscenario's cadeaus".split(' ') {
        assert!(right(word, &words), "{word}");
    }
    for word in "tafel's cadeau's boek's fotos babys fotos'".split(' ') {
        assert!(words_of(word).iter().any(|w| !right(w, &words)), "{word}");
    }
}

#[test]
fn guesses() {
    let words = Words::parse(DUTCH);
    let first = |word: &str| spelling::guesses(word, &words).first().cloned().unwrap_or_default();
    for (slip, want) in [
        ("gebeurdt", "gebeurd"),
        ("altijt", "altijd"),
        ("eindelik", "eindelijk"),
        ("trijn", "trein"),
        ("vrou", "vrouw"),
        ("paralel", "parallel"),
        ("adress", "adres"),
        ("geinteresseerd", "ge\u{ef}nteresseerd"),
        ("ideeen", "idee\u{eb}n"),
        ("enquete", "enqu\u{ea}te"),
        ("zeeeend", "zee-eend"),
        ("fotos", "foto's"),
        ("hobbies", "hobby's"),
        ("kado", "cadeau"),
        ("pannekoek", "pannenkoek"),
        ("verkeersveilgheid", "verkeersveiligheid"),
        ("accomodatie", "accommodatie"),
        ("burgermeester", "burgemeester"),
        ("harterlijk", "hartelijk"),
        ("Ijsland", "IJsland"),
        ("ijsland", "IJsland"),
        ("Iejs", "IJs"),
        ("IJSS", "IJS"),
        ("nederlandse", "Nederlandse"),
        ("Fitesen", "Fietsen"),
        ("FITESEN", "FIETSEN"),
        ("onmidelijk", "onmiddellijk"),
        // One word, for the apostrophe is between letters; loose, 's and 't are right.
        ("s\u{2019}avonds", "'s avonds"),
        ("s'morgens", "'s morgens"),
        ("s\u{2019}middags", "'s middags"),
        ("s'nachts", "'s nachts"),
        ("snachts", "'s nachts"),
        ("S\u{2019}avonds", "'s Avonds"),
        ("S'AVONDS", "'S AVONDS"),
        ("t\u{2019}is", "'t is"),
        ("T\u{2019}was", "'t Was"),
        ("t'huis", "'t huis"),
        ("qqqqq", ""),
    ] {
        assert_eq!(first(slip), want, "{slip}: {:?}", spelling::guesses(slip, &words));
    }
}

/// A list of the user's behind the Dutch one: its words are words however they are written.
#[test]
fn with_a_list_of_the_users() {
    let words = Words::parse(&format!("{DUTCH}\n# mine\nAmsterdam\nsmorf\nXylem+\n"));
    for word in "amsterdam Amsterdam smorf SMORF kast".split(' ') {
        assert!(right(word, &words), "{word}");
    }
    assert!(!right("nederlandse", &words) && !right("smorfkast", &words));
}

/// The list in the repository is as make_dutch.py leaves it.
#[test]
fn the_list() {
    let lines: Vec<&str> = DUTCH.lines().collect();
    assert_eq!((lines[1], lines.last()), ("#language nl", Some(&"#end")));
    let bare = |l: &str| l.trim_matches(['*', '-', '+']).to_lowercase();
    assert!(lines[2..lines.len() - 1].is_sorted_by(|a, b| bare(a) < bare(b)));
    assert_eq!(Words::parse(DUTCH).entries.len(), lines.len() - 3);
}

/// Over texts of the lab: how many right words are called wrong, how many slips are found, how often the
/// right guess comes first, and which paragraphs are taken for another language (docs/deviations.md).
#[test]
fn against_large_texts() {
    let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
    let read = |name: &str| read_to_string(format!("{lab}/spelling/{name}")).expect(name);
    let percent = |a: usize, b: usize| 100.0 * a as f64 / b as f64;
    let start = Instant::now();
    let dutch = Words::parse(DUTCH);
    let bytes = dutch.text.len() + size_of_val(&dutch.entries[..]);
    eprintln!("the list: {} words, {bytes} bytes, read in {:?}", dutch.entries.len(), start.elapsed());
    for line in read("opentaal.txt").lines() {
        for word in words_of(line) {
            assert!(right(&word, &dutch), "{word} of {line}");
        }
    }
    let text = read("dutch.txt");
    let (mut all, mut wrong) = ([0; 2], [0; 2]);
    for word in text.lines().flat_map(words_of) {
        let small = usize::from(!word.contains(char::is_uppercase));
        all[small] += 1;
        wrong[small] += usize::from(!right(&word, &dutch));
    }
    let (small, any) = (percent(wrong[1], all[1]), percent(wrong[0] + wrong[1], all[0] + all[1]));
    eprintln!("{} words of text: {any:.2}% wrong, {small:.2}% of those without a capital", all[0] + all[1]);
    assert!(any < 4.7 && small < 1.1);
    for (name, least, first_least) in
        [("slips.tsv", 91.0, 88.0), ("slips-long.tsv", 98.4, 95.0), ("corrections.tsv", 99.9, 75.0)]
    {
        let text = read(name);
        let slips: Vec<_> = text.lines().filter_map(|l| l.split_once('\t')).collect();
        let found: Vec<_> = slips.iter().filter(|(_, slip)| !right(slip, &dutch)).collect();
        let (mut places, mut time) = ([0; 3], Duration::ZERO);
        for (want, slip) in &found {
            let start = Instant::now();
            let guesses = spelling::guesses(slip, &dutch);
            time += start.elapsed();
            places[match guesses.iter().position(|g| g == want) {
                Some(0) => 0,
                Some(1..5) => 1,
                _ => 2,
            }] += 1;
        }
        let share = percent(found.len(), slips.len());
        let [first, near] = [places[0], places[0] + places[1]].map(|n| percent(n, found.len()));
        let each = time / u32::try_from(found.len()).unwrap();
        eprintln!(
            "{name}: {share:.2}% found; the right guess first {first:.1}%, in the first five {near:.1}%; {each:?} each"
        );
        assert!(share > least && first > first_least);
    }
}
