//! Documents of Word that are damaged from within, or say what none should: things are gone, twice or elsewhere in their
//! parts, and numbers are such as no paper, table or list has. One may be refused or read wrongly, but whatever is read
//! can be shown, changed, printed and saved, and nothing of that goes on for ever.
//!
//! The test does it with two small documents. In the lab it takes any: WORD_DAMAGE="ROUNDS FIRST" and WORD_MONKEY_FILES, a
//! list of files, each of which is damaged in so many ways. It then says of each what went wrong, and with
//! WORD_MONKEY_OUT it puts the file of each in that folder.

use std::panic;
use std::sync::Mutex;

use super::*;
use crate::docx::zip::Zip;
use crate::layout::ScreenMetrics;
use crate::strange::use_all;
use crate::watch::Watch;

/// Where the latest panic was.
static PLACE: Mutex<String> = Mutex::new(String::new());

/// Longer things are not put somewhere else, as a file would grow with every one.
const LONGEST: usize = 20_000;

/// What a file could say in the place of another number or word.
const SAYS: [&str; 22] = [
    "",
    "0",
    "1",
    "-1",
    "2",
    "9",
    "255",
    "256",
    "-720",
    "31680",
    "32768",
    "-32769",
    "65536",
    "99999999",
    "2147483647",
    "-2147483648",
    "4294967296",
    "1e400",
    "50%",
    "auto",
    "Normal",
    "\u{1f600}",
];

/// Where a tag of the part starts, each with where its element ends if that is known.
fn elements(part: &str) -> Vec<(usize, Option<usize>)> {
    let (mut all, mut open) = (Vec::new(), Vec::new());
    let mut from = 0;
    while let Some(at) = part[from..].find('<').map(|at| from + at) {
        let Some(end) = part[at..].find('>').map(|end| at + end + 1) else { break };
        from = end;
        if part[at..].starts_with("</") {
            if let Some(n) = open.pop() {
                let of: &mut (usize, Option<usize>) = &mut all[n];
                of.1 = Some(end);
            }
        } else if part[..end].ends_with("/>") {
            all.push((at, Some(end)));
        } else if !part[at..].starts_with("<?") {
            open.push(all.len());
            all.push((at, None));
        }
    }
    all
}

/// Where the values of its attributes are.
fn values(part: &str) -> Vec<std::ops::Range<usize>> {
    let quotes: Vec<_> = part.match_indices('"').map(|(at, _)| at).collect();
    quotes.windows(2).filter(|two| part[..two[0]].ends_with('=')).map(|two| two[0] + 1..two[1]).collect()
}

/// A part with one more thing wrong. All of it is still XML, as Word reads no other.
fn damaged(part: &mut String, numbers: &mut Numbers) {
    if numbers.below(3) == 0 {
        let all = values(part);
        if let Some(at) = all.get(numbers.below(all.len())).cloned() {
            // Also what it says elsewhere, such as the name of a style.
            let other = all[numbers.below(all.len())].clone();
            let says =
                if numbers.below(3) == 0 { part[other].to_owned() } else { numbers.of(&SAYS).to_owned() };
            part.replace_range(at, &says);
        }
        return;
    }
    let all = elements(part);
    // Not the first, which has all the others in it.
    let mut one = || {
        let (at, end) = *all.get(1 + numbers.below(all.len().max(2) - 1))?;
        Some((at..end?, numbers.below(3)))
    };
    let (Some((from, what)), Some((to, _))) = (one(), one()) else { return };
    let thing = part[from.clone()].to_owned();
    if what < 2 && thing.len() < LONGEST {
        // Before another one, or as the first in it.
        let first = part[to.clone()].find('>').map_or(to.end, |end| to.start + end + 1);
        let is_empty = part[..first].ends_with("/>");
        let at = if what == 0 || is_empty { to.start } else { first };
        part.insert_str(at, &thing);
        return;
    }
    if thing.len() < LONGEST {
        part.replace_range(from, "");
    }
}

/// A file with up to so many things wrong in its parts.
fn damaged_file(file: &[u8], numbers: &mut Numbers) -> Option<Vec<u8>> {
    let zip = Zip::open(file)?;
    let mut parts: Vec<(String, Vec<u8>)> =
        zip.names().filter_map(|name| Some((name.to_owned(), zip.part(name)?.bytes.to_vec()))).collect();
    let is_xml = |name: &str| name.ends_with(".xml") || name.ends_with(".rels");
    let count = parts.iter().filter(|(name, _)| is_xml(name)).count();
    for _ in 0..1 + numbers.below(12) {
        // Half of it in the text itself.
        let of_text = numbers.below(2) == 0;
        let n = numbers.below(count);
        let mut all = parts.iter_mut().filter(|(name, _)| is_xml(name));
        let part = if of_text { all.find(|(name, _)| name == "word/document.xml") } else { all.nth(n) };
        let Some((_, bytes)) = part else { continue };
        let Ok(mut text) = String::from_utf8(bytes.clone()) else { continue };
        damaged(&mut text, numbers);
        *bytes = text.into_bytes();
    }
    let mut again = ZipWriter::default();
    parts.iter().for_each(|(name, part)| again.add(name, part));
    Some(again.finish())
}

/// Reads such a file, and does with it all that somebody can. Whether it was read.
fn used(file: &[u8], metrics: &ScreenMetrics, numbers: &mut Numbers) -> bool {
    let Ok(opened) = read(file, &[], metrics) else { return false };
    let _ = images(file);
    // Saved in its place, and opened again.
    let again = crate::docx::to_docx_with(&opened.document, metrics, &|_| None).bytes;
    assert!(read(&again, &[], metrics).is_ok(), "the saved file does not open");
    use_all(opened.document, metrics, &mut |n| numbers.below(n));
    true
}

#[test]
fn damaged_from_within() {
    let of_lab: Option<Vec<usize>> = std::env::var("WORD_DAMAGE")
        .ok()
        .map(|of| of.split_whitespace().map(|n| n.parse().expect("a number")).collect());
    let (rounds, first) = of_lab.as_deref().map_or((40, 0), |of| (of[0], of.get(1).copied().unwrap_or(0)));
    let metrics = std::env::var("WRITETHEN_LAB").ok().filter(|_| of_lab.is_some());
    let metrics = metrics.map(|lab| std::fs::read_to_string(format!("{lab}/metrics.txt")).unwrap());
    let metrics = metrics.map_or_else(ScreenMetrics::default, |text| ScreenMetrics::parse(&text));
    let folder = std::env::var("WORD_MONKEY_OUT").ok();
    let watch = Watch::of_test();
    let hook = panic::take_hook();
    if of_lab.is_some() {
        panic::set_hook(Box::new(|info| *PLACE.lock().unwrap() = info.to_string().replace('\n', " ")));
    }
    let (mut opened, mut refused, mut wrong) = (0, 0, 0);
    for (n, (name, file)) in monkey::files().iter().enumerate() {
        for round in first..first + rounds {
            let mut numbers =
                Numbers(((n * 100_000 + round) as u64 + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
            let Some(bad) = damaged_file(file, &mut numbers) else { continue };
            watch.on(format!("{name}, round {round}"));
            let start = std::time::Instant::now();
            let outcome = panic::catch_unwind(panic::AssertUnwindSafe(|| used(&bad, &metrics, &mut numbers)));
            let seconds = start.elapsed().as_secs();
            match outcome {
                Ok(true) => opened += 1,
                Ok(false) => refused += 1,
                Err(_) => {
                    wrong += 1;
                    println!("{name}, round {round}: {}", PLACE.lock().unwrap());
                    if let Some(folder) = &folder {
                        std::fs::write(format!("{folder}/{n}-{round}.docx"), &bad).unwrap();
                    }
                }
            }
            if seconds > 20 {
                println!("{name}, round {round}: took {seconds} seconds");
            }
        }
    }
    panic::set_hook(hook);
    println!("{opened} read, {refused} refused, {wrong} went wrong");
    assert_eq!(wrong, 0);
    assert!(opened > 4 * refused, "{opened} read, {refused} refused");
}
