//! Random edits in documents of Word that are saved in their place, now and then, and gone on with. After every save the
//! file must be what the document is: the same text and looks, and of Word what was there and nobody has touched, and no
//! more than that.
//!
//! The test does it with two small documents. In the lab it takes any: WORD_MONKEY="SEEDS STEPS FIRST" and
//! WORD_MONKEY_FILES, a list of files, one for each seed from FIRST on. It then says of each what went wrong, with
//! WORD_MONKEY_OUT it puts the last file of each seed in that folder, and with WORD_MONKEY_TRACE it says each step.
//! Most seeds go on in the file itself, one of eight in a new document with all of the file's text in it, and one in what
//! a .wn has kept of it; WORD_MONKEY_BEGINS=2, 0 or 1 has all of them do so.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::panic;
use std::sync::Mutex;

use super::again::{LINKS, NUMBERS, item, link, table};
use super::*;
use crate::cluster;
use crate::document::{Break, Cell, Content, Document, Position, Run, Story, Table};
use crate::docx::language::{self, Known};
use crate::find::FindOptions;
use crate::format::{Exact, ParaFormat, Tab};
use crate::layout::{Metrics, ScreenMetrics};
use crate::navigate::Selection;
use crate::of_word::Label;
use crate::of_word::copy::{self, Told};
use crate::of_word::table::{OfCell, OfPlace};
use crate::place::WindowPlace;
use crate::print::{Home, Part};
use crate::random::{Numbers, Trail, parted, step};
use crate::ruler::{Change, DragKey};
use crate::session::{Case, Habits, Session, StyleCommand, ViewKind};
use crate::watch::Watch;

type Edited<'m> = Session<&'m ScreenMetrics>;

/// A thing of Word's: its kind, and what and where it is.
type Thing = (&'static str, String);

/// It may also be gone.
const MAYBE: &str = "number, or text";

/// Before the list that a number is of, which another file has under another name.
const IN_LIST: &str = " in the list ";
/// Between two that are both right.
const OR: &str = " or else ";

/// Where the latest panic was.
static PLACE: Mutex<String> = Mutex::new(String::new());

/// The latest file, and the document that it was made of in words.
static LATEST: Mutex<(Vec<u8>, String)> = Mutex::new((Vec::new(), String::new()));

/// The PNG file that a shell has of every picture.
fn png(_: &Graphic) -> Option<Arc<[u8]>> {
    const PNG: [u8; 67] = [
        0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 13, 0x49, 0x48, 0x44, 0x52, 0, 0, 0, 1, 0,
        0, 0, 1, 8, 0, 0, 0, 0, 0x3a, 0x7e, 0x9b, 0x55, 0, 0, 0, 10, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c,
        0x63, 0x60, 0, 0, 0, 2, 0, 1, 0x48, 0xaf, 0xa4, 0x71, 0, 0, 0, 0, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42,
        0x60, 0x82,
    ];
    Some(PNG.into())
}

/// Opens a file as a shell does, with a grey picture for each that it would decode.
fn open_file(file: &[u8], metrics: &ScreenMetrics) -> Result<Opened, Refusal> {
    read(file, &greys(file)?, metrics)
}

/// Its pictures, all of them greyish and of each file another one, as a document knows by its picture which file it was.
fn greys(file: &[u8]) -> Result<Vec<Option<Graphic>>, Refusal> {
    let grey = |wanted: &Wanted| {
        let sum =
            wanted.bytes.iter().fold(0_u32, |sum, byte| sum.wrapping_mul(31).wrapping_add((*byte).into()));
        let [red, green, blue, _] = sum.to_le_bytes();
        crate::rtf_read::Image { width: 2, height: 2, rgba: [red, green, blue, 0x80].repeat(4) }
    };
    Ok(images(file)?.iter().map(|wanted| wanted.graphic(&grey(wanted))).collect())
}

// What a document has of Word.

/// What there is of Word in a paragraph that goes into a file, by the rules of docs/docx.md, each with where it is.
/// What brings in a header or a footer does not count: that is at the start of a paragraph in Word.
fn things(p: &Paragraph, lists: Option<u64>) -> Vec<Thing> {
    let is_band = |c: char| matches!(c, special::HEADER | special::FOOTER);
    let mut without = p.clone();
    for (at, c) in p.text().char_indices().rev().filter(|(_, c)| is_band(*c)) {
        without.delete(at..at + c.len_utf8());
    }
    let (p, all) = (&without, p.text());
    let mut out: Vec<Thing> = Vec::new();
    let starts = |n: usize| p.runs()[..n].iter().map(|run| run.len).sum::<usize>();
    let text = |runs: &std::ops::Range<usize>| &p.text()[starts(runs.start)..starts(runs.end)];
    let of = |n: usize| p.runs()[n].of_word.as_deref();
    // Runs beside each other of which `same` says the same.
    fn stretches<T: PartialEq>(
        count: usize,
        same: impl Fn(usize) -> Option<T>,
    ) -> Vec<std::ops::Range<usize>> {
        let mut out: Vec<std::ops::Range<usize>> = Vec::new();
        for n in 0..count {
            let now = same(n);
            match out.last_mut() {
                _ if now.is_none() => {}
                Some(last) if last.end == n && same(n - 1) == now => last.end = n + 1,
                _ => out.push(n..n + 1),
            }
        }
        out
    }
    let count = p.runs().len();
    for runs in stretches(count, |n| of(n)?.link.as_ref()) {
        let link = of(runs.start).and_then(|of| of.link.as_ref()).unwrap();
        let shown = text(&runs);
        if shown.trim().is_empty() || link.shows_address && !Link::is_shown_in(&link.to, shown) {
            continue;
        }
        let Link { to, place, tip, instruction, .. } = link;
        out.push((
            "link",
            format!("{shown:?} at {} to {to} {place:?} {tip:?} {instruction:?}", starts(runs.start)),
        ));
    }
    for runs in stretches(count, |n| Some(of(n)?.field.as_ref()?.number)) {
        let field = of(runs.start).and_then(|of| of.field.as_ref()).unwrap();
        let shown = text(&runs);
        let is_marker = shown.chars().count() == 1 && shown.chars().all(special::is_field);
        if shown == field.shown || is_marker {
            out.push(("field", format!("{shown:?} at {}: {}", starts(runs.start), field.instruction.trim())));
        }
    }
    let labels: Vec<_> = (0..count).map_while(|n| Some((n, of(n)?.label.as_ref()?))).collect();
    if let Some((_, label)) = labels.first().filter(|(_, label)| Some(label.file) == lists) {
        let end =
            labels.iter().take_while(|(_, l)| l.is_with(label)).last().map_or(0, |(n, _)| starts(n + 1));
        if p.text()[..end] == label.text {
            // Word gives it its looks, unless somebody chose others.
            let is_as_it_was = |n: usize| p.runs()[n].format == label.look;
            // Nor has a header begun within it.
            let is_whole = labels.iter().all(|&(n, _)| is_as_it_was(n))
                && all.trim_start_matches(is_band).starts_with(&label.text);
            let kind = if is_whole { "number" } else { MAYBE };
            let Label { text, level, said, list, .. } = label;
            let text = if *text == in_signs(said) { said } else { text };
            out.push((kind, format!("{text:?} on {level}, {said:?}{IN_LIST}{list}")));
        }
    }
    for n in 0..count {
        let (run, at) = (&p.runs()[n], starts(n));
        if let Some(description) =
            of(n).and_then(|of| of.description.as_ref()).filter(|_| run.graphic.is_some())
        {
            out.push(("description", format!("{description:?} at {at}")));
        }
        if let Some(tab) = of(n).and_then(|of| of.tab.as_ref()).filter(|tab| tab.stops == p.format.tabs) {
            let tabs = text(&(n..n + 1)).matches('\t').count();
            (0..tabs).for_each(|k| out.push(("tab", format!("{} at {}", tab.says, at + k))));
        }
        let (half_points, spacing) = (run.format.half_points(), run.format.spacing());
        if half_points % 2 == 1 || !matches!(spacing, -20 | 0 | 20) {
            for (k, _) in text(&(n..n + 1)).char_indices() {
                out.push(("size", format!("{half_points} {spacing} at {}", at + k)));
            }
        }
    }
    out
}

/// The same of a table.
fn things_of_table(table: &Table, margin: i32) -> Vec<Thing> {
    let mut out = Vec::new();
    let of_words: Vec<_> = table.cells.iter().map(|cell| cell.of_word.as_deref()).collect();
    if let Some(of) = of_words.iter().flatten().next() {
        out.push(("table", format!("{:?} grows {}", of.table.room, of.table.grows)));
        if !of.table.about.is_empty() {
            out.push(("table's description", of.table.about.clone()));
        }
        if of.place.ruler_here == OfPlace::of(&table.ruler) {
            // One in the middle or at the right is there in Word whatever its indent, or it has the indent alone when
            // most of the text has other margins.
            let is_aligned = matches!(table.ruler.alignment, Alignment::Center | Alignment::Right);
            let kind = if is_aligned { MAYBE } else { "table's place" };
            out.push((kind, format!("{}", margin + of.place.indent)));
            if !of.table.floats.is_empty() {
                out.push(("floating table", of.table.floats.clone()));
            }
        }
    }
    let here = |n: usize| {
        let rect = table.cells[n].rect;
        of_words[n].is_some_and(|of| of.place.sides_here == [rect.left, rect.right])
    };
    let is_as_wide = (0..table.cells.len()).all(here);
    // Two sides that are less than a point or two apart in the file can be one here, or the other way round. Of these
    // one goes where the other is.
    let mut sides: BTreeMap<i16, BTreeSet<i32>> = BTreeMap::new();
    for (cell, of) in table.cells.iter().zip(&of_words).filter_map(|(cell, of)| Some((cell, (*of)?))) {
        sides.entry(cell.rect.left).or_default().insert(of.place.sides[0]);
        sides.entry(cell.rect.right - 1).or_default().insert(of.place.sides[1]);
    }
    let of_one: Vec<_> =
        sides.iter().map(|(at, of)| (*at, *of.first().unwrap(), *of.last().unwrap())).collect();
    let is_plain = |at: i16| {
        let n = of_one.iter().position(|one| one.0 == at).unwrap();
        of_one[n].1 == of_one[n].2
            && of_one[..n].iter().all(|before| before.2 < of_one[n].1)
            && of_one[n + 1..].iter().all(|next| of_one[n].1 < next.1)
    };
    for (n, (cell, of)) in table.cells.iter().zip(&of_words).enumerate() {
        let Some(of) = of else { continue };
        if is_as_wide {
            let is_plain = is_plain(cell.rect.left) && is_plain(cell.rect.right - 1);
            let kind = if is_plain { "cell's width" } else { MAYBE };
            // Its sides are counted from the left one of the table, which can be one of two itself.
            out.push((kind, format!("{} of {n}", of.place.sides[1] - of.place.sides[0])));
        }
        if !of.more.is_empty() {
            out.push(("cell", format!("{} of {n}", of.more)));
        }
        for side in 0..4 {
            let line = of.lines[side].filter(|line| !matches!(line.kind, "nil" | "none"));
            if let Some(line) = line.filter(|_| of.lines_here[side] == cell.format.borders[side]) {
                out.push(("line", format!("{line:?} at side {side} of {n}")));
            }
        }
        // The first of its row that starts there says it.
        let is_first = !(0..n).any(|k| table.cells[k].rect.top == cell.rect.top && of_words[k].is_some());
        let left = |k: usize| table.cells[k].rect.left;
        let is_leftmost = (0..table.cells.len())
            .filter(|&k| table.cells[k].rect.top == cell.rect.top && of_words[k].is_some())
            .all(|k| left(k) >= left(n));
        if is_first && is_leftmost {
            out.push(("row", format!("whole {} heads {} of {n}", of.row.whole, of.row.heads)));
        }
    }
    out
}

/// The paragraphs of a document one after the other, each with the table before it.
fn all_things(doc: &Document) -> Vec<(String, Vec<Thing>)> {
    let mut out: Vec<(String, Vec<Thing>)> = Vec::new();
    // The lines so far that are one paragraph in Word.
    let mut lines: Vec<usize> = Vec::new();
    let lists = doc.word.as_ref().map(|word| word.lists.id);
    let margin = doc.word.as_ref().and_then(|word| word.margins).map_or(0, |(of_page, _)| of_page[0]);
    let stories = [&doc.body].into_iter().chain(&doc.footnotes);
    for (p, next) in stories.flat_map(|story| {
        let paragraphs = &story.paragraphs;
        paragraphs.iter().zip(paragraphs.iter().skip(1).map(Some).chain([None]))
    }) {
        if let Some(table) = &p.table_before {
            out.push(("a table".to_owned(), things_of_table(table, margin)));
            let cells = table.cells.iter().flat_map(|cell| &cell.story.paragraphs);
            out.extend(cells.map(|p| (format!("in a cell: {}", p.text()), things(p, lists))));
        }
        let mut own = things(p, lists);
        // Whether it is kept with the next one and all on one page.
        let together = next.is_some_and(|next| next.keep && !next.keep_anew);
        let [next_one, whole] = p.keeps_in_word.unwrap_or([p.keep && together, p.keep]);
        // Of lines that are one paragraph in Word the last one says whether it is kept with the next. They are one only
        // as long as they look alike.
        if !p.same_in_word || p.table_before.is_some() {
            lines.clear();
        }
        for &line in &lines {
            let says: &mut Thing = out[line].1.last_mut().expect("what was put there");
            let alone = says.1.split(OR).next().unwrap().to_owned();
            says.1 = format!("{alone}{OR}{:?}", [next_one, alone.ends_with("true]")]);
        }
        lines.push(out.len());
        own.push(("keeps", format!("{:?}", [next_one, whole])));
        out.push((p.text().to_owned(), own));
    }
    out
}

/// A number of a lower level tells that of the item above it too, "2.3". Under another item it is one that Word cannot
/// count to: text.
fn numbers_elsewhere(all: &mut [(String, Vec<Thing>)]) {
    let mut lists: HashMap<String, Vec<String>> = HashMap::new();
    for (kind, says) in all.iter_mut().flat_map(|(_, things)| things) {
        let Some((text, rest)) = says.split_once(" on ").filter(|_| *kind == "number") else { continue };
        let above = lists.entry(says.split(IN_LIST).nth(1).unwrap_or_default().to_owned()).or_default();
        let level: usize = rest.split(',').next().unwrap().parse().unwrap();
        let number: String = text.chars().filter(|c| c.is_alphanumeric() || *c == '.').collect();
        let number = number.trim_end_matches(['.', 't']).to_owned();
        above.truncate(level);
        // Levels between them that have no item yet begin at 1.
        let is_under = above.iter().rposition(|above| !above.is_empty()).is_some_and(|at| {
            let between = ".1".repeat(level - at - 1);
            number.starts_with(&format!("{}{between}.", above[at]))
        });
        if number.contains('.') && !is_under {
            *kind = MAYBE;
        }
        above.resize(level, String::new());
        above.push(number);
    }
}

/// What of Word one document has and the other has not.
fn things_differ(doc: &Document, back: &Document) -> Option<String> {
    let [mut doc, back] = [doc, back].map(|doc| all_things(&as_word_holds_it(doc)));
    numbers_elsewhere(&mut doc);
    if doc.len() != back.len() {
        return Some(format!("paragraphs: {} for {}", back.len(), doc.len()));
    }
    let what = |text: &str| text.chars().take(80).collect::<String>();
    // Behind a number that became text those with a part of it may be text too.
    let mut is_parted = false;
    for (n, ((text, own), (_, read))) in doc.iter().zip(&back).enumerate() {
        // A header that begins within a link or a field parts it.
        let parts = |kind: &str| {
            let is_band = |c: char| matches!(c, special::HEADER | special::FOOTER);
            matches!(kind, "link" | "field") && text.trim_start_matches(is_band).contains(is_band)
        };
        let has = |of: &[Thing], (kind, says): &Thing| {
            let kinds = [*kind, "number", MAYBE];
            let kinds = if *kind == "number" { &kinds[1..] } else { &kinds[..1] };
            // The lists have other names in another file.
            let of_word = |s: &str| s.split(IN_LIST).next().unwrap().to_owned();
            let is_same =
                |s: &str| of_word(s).split(OR).any(|one| of_word(says).split(OR).any(|says| one == says));
            of.iter().any(|(k, s)| kinds.contains(k) && is_same(s))
        };
        is_parted |= own.iter().any(|thing| thing.0 == MAYBE && !has(read, thing));
        let is_parted = |(kind, says): &Thing| {
            let number = says.split("\\t").next().unwrap().trim_end_matches('.');
            *kind == "number" && is_parted && number.contains('.')
        };
        let must = |thing: &&Thing| thing.0 != MAYBE && !parts(thing.0) && !is_parted(thing);
        if let Some((kind, gone)) = own.iter().filter(must).find(|thing| !has(read, thing)) {
            let same: Vec<_> = read.iter().filter(|(k, _)| k == kind).take(3).collect();
            return Some(format!("{kind} gone: {gone} in {n} {:?}, which has {same:?}", what(text)));
        }
        // Every table in a file has its measures.
        const USUAL: [&str; 6] = ["table", "table's place", "cell's width", "line", "row", MAYBE];
        let more = read
            .iter()
            .filter(|(kind, _)| !USUAL.contains(kind) && !parts(kind))
            .find(|thing| !has(own, thing));
        if let Some((kind, new)) = more {
            let same: Vec<_> = own.iter().filter(|(k, _)| k == kind).take(3).collect();
            return Some(format!("{kind} new: {new} in {n} {:?}, which had {same:?}", what(text)));
        }
    }
    None
}

/// Whether text has another language than it had. A file says nothing of text that is in the language of most of it, and
/// between Dutch and English the words of a paragraph count for more than what Word made of it.
fn languages_differ(doc: &Document, back: &Document) -> Option<String> {
    fn all(doc: &Document) -> Vec<&Paragraph> {
        let stories = [&doc.body].into_iter().chain(&doc.footnotes);
        let paragraphs = stories.flat_map(|story| &story.paragraphs);
        let with_cells = paragraphs.flat_map(|p| {
            let cells = p.table_before.iter().flat_map(|table| &table.cells);
            cells.flat_map(|cell| &cell.story.paragraphs).chain([p])
        });
        with_cells.collect()
    }
    let main = back.word.as_ref().and_then(|word| word.language.as_deref());
    let [doc, back] = [doc, back].map(as_word_holds_it);
    let own_all = all(&doc);
    for (n, (own, read)) in own_all.iter().copied().zip(all(&back)).enumerate() {
        // By letters, as a header's marker can be elsewhere.
        let letters = |p: &Paragraph| {
            let mut out: Vec<(char, usize)> = Vec::new();
            let mut from = 0;
            for (i, run) in p.runs().iter().enumerate() {
                let shown = p.text()[from..from + run.len].chars();
                out.extend(
                    shown.filter(|c| !matches!(*c, special::HEADER | special::FOOTER)).map(|c| (c, i)),
                );
                from += run.len;
            }
            out
        };
        // Lines with only a line break between them are one paragraph there.
        let is_line = |k: usize| own_all.get(k).is_some_and(|p| p.same_in_word);
        let first = (0..=n).rev().find(|k| !is_line(*k)).unwrap_or(0);
        let last = (n..).find(|k| !is_line(k + 1)).unwrap_or(n);
        let around: String = own_all[first..=last].iter().map(|p| format!("{}\n", p.text())).collect();
        for ((c, i), (_, k)) in letters(own).into_iter().zip(letters(read)) {
            // The number of a list's item is Word's own there, in the language of the paragraph's mark.
            if own.runs()[i].of_word.as_ref().is_some_and(|w| w.label.is_some()) {
                continue;
            }
            let Some(said) = own.runs()[i].format.exact.language.as_deref() else { continue };
            let now = read.runs()[k].format.exact.language.as_deref().or(main);
            let by_its_words = || {
                [own.text(), &around].into_iter().filter_map(language::of).any(|known| {
                    now.and_then(Known::of_name) == Some(known)
                        && Known::of_name(said).is_some_and(|said| said != known)
                })
            };
            if now != Some(said) && !by_its_words() {
                return Some(format!("language: {now:?} for {said} at {c:?} in {n} {:.80?}", own.text()));
            }
        }
    }
    None
}

/// The same of what the file has beside its text.
fn files_differ(doc: &Document, back: &Document) -> Option<String> {
    let (Some(a), Some(b)) = (&doc.word, &back.word) else { return None };
    let said = |word: &WordFile| {
        let settings = &word.settings;
        [
            ("settings", format!("{:?}", [&settings.first, &settings.before, &settings.behind])),
            ("properties", format!("{:?}", word.properties)),
            ("widows", format!("{:?}", word.widow_control)),
        ]
    };
    let both = said(a).into_iter().zip(said(b));
    both.into_iter().find(|(a, b)| a.1 != b.1).map(|(a, b)| format!("{}: {:?}", a.0, parted(&a.1, &b.1)))
}

// The steps.

const WORDS: [&str; 14] = [
    "a",
    " ",
    "word ",
    " and more",
    "1.",
    "2.\t",
    "x-y",
    "caf\u{e9}",
    "3",
    "→",
    "\t",
    "the quick brown fox jumps ",
    ".",
    "Привет",
];

/// All the paragraphs of a document in which one can type, each by its view and its story.
fn places(doc: &Document) -> Vec<(ViewKind, Part, usize, Paragraph)> {
    let mut out = Vec::new();
    let mut story = |view: ViewKind, home: Home, story: &Story| {
        for (i, p) in story.paragraphs.iter().enumerate() {
            for (c, cell) in p.table_before.iter().flat_map(|table| &table.cells).enumerate() {
                for (k, p) in cell.story.paragraphs.iter().enumerate() {
                    out.push((view, Part::Cell(home, i, c), k, p.clone()));
                }
            }
            out.push((view, home.into(), i, p.clone()));
        }
    };
    story(ViewKind::Document, Home::Body, &doc.body);
    doc.footnotes.iter().enumerate().for_each(|(i, s)| story(ViewKind::Footnotes, Home::Footnote(i), s));
    doc.headers
        .iter()
        .enumerate()
        .skip(1)
        .for_each(|(i, s)| story(ViewKind::HeaderFooter, Home::Header(i), s));
    doc.footers
        .iter()
        .enumerate()
        .skip(1)
        .for_each(|(i, s)| story(ViewKind::HeaderFooter, Home::Footer(i), s));
    out
}

/// A place in a text, mostly where something begins or ends.
fn offset(p: &Paragraph, n: &mut Numbers) -> usize {
    let text = p.text();
    let mut edges = vec![0, text.len()];
    edges.extend(p.runs().iter().scan(0, |at, run| {
        *at += run.len;
        Some(*at)
    }));
    let at = match n.next(3) {
        0 => n.next(text.len() + 1),
        1 => n.of(&edges),
        _ => (n.of(&edges) + n.of(&[0, 1, 2])).saturating_sub(1).min(text.len()),
    };
    (0..=at).rev().find(|&at| text.is_char_boundary(at) && cluster::is_edge(text, at)).unwrap_or(0)
}

/// Goes somewhere, mostly where there is something of Word's, with some text selected or none.
fn go(s: &mut Edited, n: &mut Numbers) -> String {
    let doc = s.document();
    let all = places(&doc);
    let lists = doc.word.as_ref().map(|word| word.lists.id);
    let mut some: Vec<usize> = (0..all.len()).filter(|&i| !things(&all[i].3, lists).is_empty()).collect();
    let has_things = |p: &Paragraph| p.runs().iter().any(|run| run.of_word.is_some());
    if n.next(2) == 0 {
        some.retain(|&i| has_things(&all[i].3));
    }
    let mut at = if some.is_empty() || n.next(3) == 0 { n.next(all.len()) } else { n.of(&some) };
    if n.next(4) == 0 {
        at = (at + n.of(&[0, 2])).saturating_sub(1).min(all.len() - 1);
    }
    let (view, part, i, p) = &all[at];
    let from = Position::new(*i, offset(p, n));
    let mut to = from;
    if n.next(2) == 0 {
        // Up to some paragraphs further on, in the same story.
        let far = if n.next(2) == 0 { 0 } else { n.of(&[1, 1, 1, 2, 3, 5]) };
        let last = all.iter().rfind(|(_, other, k, _)| other == part && *k <= i + far);
        let (_, _, k, p) = last.expect("itself");
        to = Position::new(*k, offset(p, n));
    }
    let (anchor, active) = if n.next(3) == 0 { (to, from) } else { (from, to) };
    let selection = Selection { anchor, active, goal_x: None };
    let start = WindowPlace::start(&doc.paper);
    s.end_typing();
    s.go_to(&WindowPlace { view: *view, part: *part, selection, ..start });
    format!("in {part:?} {}:{} to {}:{}", anchor.paragraph, anchor.offset, active.paragraph, active.offset)
}

/// Does what somebody does in a letter or a report, and says what.
fn edit(s: &mut Edited, n: &mut Numbers, other: &Document) -> String {
    match n.next(44) {
        0..=7 => {
            let word = n.of(&WORDS);
            s.type_text(word);
            format!("type {word:?}")
        }
        8..=14 => {
            let key =
                n.of(&["Return", "Return", "BackSpace", "BackSpace", "Delete", "Tab", "delete-word-left"]);
            let _ = s.key(key);
            format!("key {key}")
        }
        15 | 16 => {
            s.cut();
            "cut".to_owned()
        }
        17 | 18 => {
            s.copy();
            "copy".to_owned()
        }
        19..=22 => {
            s.paste();
            "paste".to_owned()
        }
        23 => {
            s.clear();
            "clear".to_owned()
        }
        24 | 25 => {
            let what = n.next(6);
            match what {
                0 => s.style(StyleCommand::Bold),
                1 => s.style(StyleCommand::Italic),
                2 => s.size(n.of(&[9, 11, 12, 24])),
                3 => s.font(n.of(&["Times", "Geneva"])),
                4 => s.style(StyleCommand::Color(Rgb { red: 0xffff, green: 0, blue: 0 })),
                _ => s.style(StyleCommand::Superscript),
            }
            format!("look {what}")
        }
        26 | 27 => {
            let points = Twips::points(n.next(300) as i32);
            let change = match n.next(6) {
                0 => Change::Align(n.of(&[Alignment::Left, Alignment::Center, Alignment::Justify])),
                1 => Change::SpaceBy(Twips(n.of(&[-20, 20, 60]))),
                2 => {
                    Change::Tab { from: None, to: Some(points), kind: n.of(&[TabKind::Left, TabKind::Right]) }
                }
                3 => Change::Margin(crate::ruler::Marker::LeftMargin, points),
                4 => Change::Margin(crate::ruler::Marker::FirstLine, points),
                _ => Change::Room(crate::format::SomeRoom {
                    above: Some(Twips(n.of(&[0, 120]))),
                    below: Some(Twips(n.of(&[0, 200]))),
                    none_between: None,
                }),
            };
            s.change_ruler(change, DragKey::None);
            format!("{change:?}")
        }
        28 => {
            let numbers: Vec<u8> = s.paragraph_styles_menu().iter().map(|style| style.0).collect();
            let number = n.of(&numbers);
            s.apply_paragraph_style(number);
            format!("paragraph style {number}")
        }
        29 => {
            let case = n.of(&[Case::Upper, Case::Lower, Case::Capitalize]);
            s.change_case(case);
            format!("change case {case:?}")
        }
        30 | 31 => {
            // A word that is there for another, once or everywhere.
            let text = s.story.paragraphs[s.selection.start().paragraph].text().to_owned();
            let words: Vec<&str> =
                text.split_whitespace().filter(|w| !w.contains(special::is_private)).collect();
            if words.is_empty() {
                return "no word to find".to_owned();
            }
            let word = words[n.next(words.len())];
            s.find.find_text = word.to_owned();
            s.find.replace_text = n.of(&["", "b", "alpha beta", "3."]).to_owned();
            s.find.options = FindOptions { wrap_around: true, ..FindOptions::default() };
            let all = n.next(3) == 0;
            if all {
                s.replace_all();
            } else {
                s.find_next();
                s.replace();
            }
            format!("replace {:?} by {:?}, all: {all}", word, s.find.replace_text)
        }
        32 => {
            s.insert_footnote();
            "footnote".to_owned()
        }
        33 if n.next(3) == 0 => {
            let kind = n.of(&[Break::Page, Break::Column]);
            s.insert_break(kind);
            format!("break {kind:?}")
        }
        33 => {
            let footer = n.next(2) == 0;
            s.insert_header_footer(footer);
            format!("header or footer {footer}")
        }
        34 | 35 => {
            let tool = 1 + n.next(7) as i32;
            format!("tool {tool} {:?}", s.table_tool(tool))
        }
        36 => {
            if s.palette_shown() || n.next(3) == 0 {
                s.table_to_text();
                "table to text".to_owned()
            } else if n.next(2) == 0 {
                s.text_to_table(1);
                "text to table".to_owned()
            } else {
                s.insert_table_with(1, 2, 2);
                "table".to_owned()
            }
        }
        37 => {
            let keep = n.next(2) == 0;
            s.keep_on_page(keep);
            format!("keep {keep}")
        }
        38 => {
            // Copied from another document, or that document itself.
            if n.next(2) == 0 {
                let mut from = Session::open(other.clone(), s.metrics().metrics);
                let _ = go(&mut from, n);
                if n.next(3) == 0 {
                    let _ = from.key("alt+a");
                }
                from.copy();
                if let Some(clipboard) = from.clipboard() {
                    s.set_clipboard(&clipboard);
                }
                s.paste();
                "paste from another document".to_owned()
            } else {
                s.insert_document(other.clone());
                "insert another document".to_owned()
            }
        }
        39 if n.next(4) == 0 => {
            // All of it.
            let _ = s.key("alt+a");
            let what = n.next(4);
            match what {
                0 => {
                    s.cut();
                    s.paste();
                }
                1 => {
                    s.copy();
                    s.paste();
                    s.paste();
                }
                2 => s.type_text("x"),
                _ => s.clear(),
            }
            format!("all of it, {what}, while Tab is held")
        }
        39 | 40 => {
            // A paragraph that is then pasted elsewhere, mostly.
            let paragraph = s.selection.start().paragraph;
            let end = s.story.paragraphs[paragraph].text().len();
            let after = if paragraph + 1 < s.story.paragraphs.len() {
                Position::new(paragraph + 1, 0)
            } else {
                Position::new(paragraph, end)
            };
            s.select(Selection { anchor: Position::new(paragraph, 0), active: after, goal_x: None });
            s.cut();
            format!("paragraph {paragraph} cut")
        }
        41 => {
            s.undo();
            "undo".to_owned()
        }
        42 => {
            s.redo();
            "redo".to_owned()
        }
        _ => step(s, n),
    }
}

// What must hold.

/// How often each thing was done.
#[derive(Default)]
struct Count {
    steps: usize,
    saves: usize,
    copies: usize,
    asked: usize,
}

/// The document with its styles numbered as in a file, where one that somebody deleted leaves no gap.
fn without_gaps(mut doc: Document) -> Document {
    fn story(of: &mut Story, number: &impl Fn(u8) -> u8) {
        for p in &mut of.paragraphs {
            let p = &mut **p;
            p.format.style = number(p.format.style);
            p.change_format_on(0, |f| CharFormat { style: number(f.style), ..f.clone() });
            let Some(table) = &mut p.table_before else { continue };
            table.ruler.style = number(table.ruler.style);
            table.cells.iter_mut().for_each(|cell| story(&mut cell.story, number));
        }
    }
    let numbers: Vec<u8> = doc.styles.numbers().collect();
    let number = |n: u8| (1..).zip(&numbers).find(|(_, was)| **was == n).map_or(0, |(now, _)| now);
    doc.styles.0.retain(Option::is_some);
    for style in doc.styles.0.iter_mut().flatten() {
        (style.based_on, style.next) = (number(style.based_on), number(style.next));
    }
    std::iter::once(&mut doc.body).chain(&mut doc.footnotes).for_each(|s| story(s, &number));
    doc
}

/// Two documents, of which one was written and the other is what was read, without what Word has another way for:
/// - what is kept on a page is compared as Word has it;
/// - the number of an item looks as the end of its paragraph does;
/// - the tab stops that Word has by itself go on behind the last one that somebody has set, up to some place;
/// - a row of Word's is as high as its text, unless it says otherwise. Here one stays as high as it was;
/// - a tab stop beyond the end of the lines, which a paragraph has of a style that somebody chose for it, is at their end
///   once the file is read.
fn alike(doc: &Document, back: &Document) -> [Document; 2] {
    let [mut own, mut read] = [doc, back].map(without_bands).map(without_gaps);
    // The room that a header had which nothing brings in any more.
    let shown = |stories: &[Story]| stories.iter().filter(|story| story.shows()).count();
    let has_room = |doc: &[Story], back: &[Story]| shown(doc) != shown(back) || shown(doc) == 0;
    if has_room(&doc.headers, &back.headers) {
        read.paper.header = own.paper.header;
    }
    if has_room(&doc.footers, &back.footers) {
        read.paper.footer = own.paper.footer;
    }
    // Word can be told of no margin that is wider than 22 inches, also for a header that is longer than the paper.
    let most = Twips(22 * 1440 - crate::rtf::BELOW_BAND);
    (own.paper.header, own.paper.footer) = (own.paper.header.min(most), own.paper.footer.min(most));
    let [own_width, read_width] = [&own, &read].map(|doc| doc.paper.column_width().as_points());
    for (own, read) in own.body.paragraphs.iter_mut().zip(&mut read.body.paragraphs) {
        let (own, read) = (&mut **own, &mut **read);
        (read.keep, read.keep_anew) = (own.keep, own.keep_anew);
        let (Some(own), Some(read)) = (&mut own.table_before, &mut read.table_before) else { continue };
        // Nor is one that is gone counted for the width.
        for table in [&mut *own, &mut *read] {
            let right = table.cells.iter().map(|cell| cell.rect.right).max();
            table.rect.right = right.unwrap_or(table.rect.right);
        }
        // One in the middle or at the right stands between the margins of its own page the first time, and then of the
        // first one's. These are in quarters of a point.
        let [here, there] = [&own.ruler, &read.ruler].map(|f| [f.left_margin, f.first_line, f.right_margin]);
        if own.ruler.alignment != Alignment::Left
            && own.ruler.alignment == read.ruler.alignment
            && (here.iter().zip(&there).all(|(a, b)| (a.0 - b.0).abs() <= 5)
                || (own.left(own_width) - read.left(read_width)).abs() <= 0.25)
        {
            read.ruler = own.ruler.clone();
        }
        sides_as_read(own, read);
        // Nor can Word be told of one that is higher than 22 inches.
        let tops: Vec<_> = own.cells.iter().map(|cell| i32::from(cell.rect.top)).collect();
        let is_as_text = |cell: &Cell| {
            let height = i32::from(cell.rect.bottom - cell.rect.top);
            // Nor has a row the height of its file any more that somebody made higher.
            let next = i32::from(cell.rect.top) + cell.of_word.as_ref().map_or(0, |of| of.height_here);
            let is_other = !tops.contains(&next) && next != i32::from(own.rect.bottom - 1);
            let is_exact = |of: &OfCell| of.row.height.is_some_and(|(_, exact)| exact) && !is_other;
            cell.of_word.as_ref().is_some_and(|of| !is_exact(of)) || height > 22 * 72
        };
        if own.cells.len() == read.cells.len()
            && own.cells.iter().any(is_as_text)
            && read.rect.bottom <= own.rect.bottom + 2
        {
            read.rect = own.rect;
            read.cells.iter_mut().zip(&own.cells).for_each(|(read, own)| read.rect = own.rect);
        }
    }
    for (own, read) in own.styles.0.iter().flatten().zip(read.styles.0.iter_mut().flatten()) {
        if own.kind == StyleKind::Character {
            read.next = own.next;
        }
    }
    let stories = |doc: &'_ mut Document| {
        std::iter::once(std::mem::take(&mut doc.body))
            .chain(std::mem::take(&mut doc.footnotes))
            .collect::<Vec<_>>()
    };
    let mut both = [stories(&mut own), stories(&mut read)];
    let [a, b] = &mut both;
    a.iter_mut().zip(b).for_each(|(own, read)| alike_text(own, read));
    let [a, b] = both;
    for (doc, mut all) in [(&mut own, a), (&mut read, b)] {
        doc.footnotes = all.split_off(1);
        doc.body = all.remove(0);
    }
    for (own, read) in own.styles.0.iter_mut().flatten().zip(read.styles.0.iter_mut().flatten()) {
        if let (Some(own), Some(read)) = (&mut own.para, &mut read.para) {
            cut_tabs(own, read);
        }
    }
    [own, read]
}

/// Puts a tab stop beyond the end of the lines at their end, where it is in what was read.
fn to_the_end(own: &mut Content, read: &Content) {
    if let Some((here, there)) = read.unseen.as_ref().and_then(|unseen| unseen.1)
        && let Some(at) = read.format.tabs.iter().position(|tab| tab.position == here)
        && let Some(tab) = own.format.tabs.get_mut(at).filter(|tab| tab.kind == TabKind::Right)
        && tab.position == crate::rtf_read::quarter(there)
    {
        tab.position = here;
    }
}

fn alike_text(own: &mut Story, read: &mut Story) {
    // Whether a number is before the text of the paragraph in Word.
    let mut is_item = false;
    for (own, read) in own.paragraphs.iter_mut().zip(&mut read.paragraphs) {
        let (own, read) = (&mut **own, &mut **read);
        if let (Some(own), Some(read)) = (&mut own.table_before, &mut read.table_before) {
            let cells = own.cells.iter_mut().zip(&mut read.cells);
            cells.for_each(|(own, read)| alike_text(&mut own.story, &mut read.story));
        }
        // Three signs are twice in one font, and a letter in a font that has only signs is a sign in Word.
        let count = |p: &Content| p.text().chars().count();
        let is_same = signs(own).map_or(count(own) == count(read), |own| Some(own) == signs(read));
        if is_same && signs(own).is_none_or(|_| own.text() != read.text()) {
            read.clone_from(own);
        }
        let label =
            |p: &Content| Some((p.text().to_owned(), p.runs().first()?.of_word.as_ref()?.label.clone()?));
        if let (Some((text, own_label)), Some((back, label))) = (label(own), label(read))
            && own_label.text != own_label.said
            && own_label.text == in_signs(&own_label.said)
            && back
                .strip_prefix(&label.text)
                .is_some_and(|back| text.strip_prefix(&own_label.text) == Some(back))
        {
            read.clone_from(own);
        }
        // It has the looks of the end there, also behind line breaks.
        let has_number =
            own.runs().iter().any(|run| run.of_word.as_ref().is_some_and(|of| of.label.is_some()));
        is_item = has_number || is_item && own.same_in_word;
        if is_item {
            read.mark.clone_from(&own.mark);
        }
        // Behind a line break the end of an empty line is that of text before it, and is raised only as that is.
        if own.same_in_word && own.text().is_empty() {
            for mark in [&mut own.mark, &mut read.mark].into_iter().flatten() {
                mark.vertical = VerticalPosition::Normal;
            }
        }
        // An end that looks as the last letter does, however much it is raised.
        let level = |f: &CharFormat| CharFormat {
            vertical: VerticalPosition::Normal,
            exact: Exact::default(),
            ..f.clone()
        };
        for p in [&mut *own, &mut *read] {
            let last = p.runs().last().filter(|run| run.len > 0).map(|run| level(&run.format));
            let is_other = |mark: &CharFormat| last.is_none() || last != Some(level(mark));
            p.mark = p.mark.take().filter(is_other);
        }
        // A picture that somebody made so small that it has no width or height has a point of it in Word.
        let at: Vec<_> = own.text().char_indices().map(|(at, _)| at).collect();
        for at in at {
            let side = |[top, left, bottom, right]: [f64; 4]| (bottom - top).min(right - left);
            if let (Some(small), Some(back)) = (own.graphic_at(at), read.graphic_at(at))
                && side(small.picture()).min(side(small.frame())) < 1.0
                && small.pict() == back.pict()
                && back.width() == small.width().max(1.0)
                && back.ascent() == small.ascent().max(1.0)
            {
                let small = Arc::clone(small);
                read.set_graphic(at, small);
            }
        }
        // The line between two tables is no text.
        let is_between = |p: &Content| {
            p.text().is_empty() && p.format.line_spacing == LineSpacing::Fixed(Twips::points(1))
        };
        if is_between(own) && is_between(read) {
            // But the room of a table beside it is its own there.
            read.format = ParaFormat { room: read.format.room, ..own.format.clone() };
            read.mark = own.mark.clone();
        }
        to_the_end(own, read);
        // Of two at one place it is the first that counts, and one at the very left never does.
        own.format.tabs.dedup_by_key(|tab| tab.position);
        for p in [&mut *own, &mut *read] {
            p.format.tabs.retain(|tab| tab.position > Twips(0));
        }
        cut_tabs(&mut own.format, &mut read.format);
        // Nor has a number a style of characters, also if it is text by now, or a line under it that is under the end of
        // its paragraph.
        let labels = [&*own, &*read].map(|p| {
            let of = p.runs().iter().map_while(|run| Some((run.len, run.of_word.as_ref()?.label.as_ref()?)));
            of.fold((0, true), |(end, no_line), (len, label)| {
                (end + len, no_line && label.look.underline == Underline::None)
            })
        });
        let end = labels[0].0.max(labels[1].0);
        let no_line = labels.iter().all(|(end, no_line)| *end > 0 && *no_line);
        if own.text() == read.text() {
            for p in [own, read] {
                p.change_format(0..end, |f| CharFormat {
                    style: 0,
                    underline: if no_line { Underline::None } else { f.underline },
                    ..f.clone()
                });
            }
        }
    }
}

/// A number as Word shows it in Wingdings, which a style can have that somebody gave its paragraph. When that is saved
/// again it is in no such font any more, and is a number.
fn in_signs(number: &str) -> String {
    let sign = |c: char| crate::code_page::sign_in("Wingdings", u8::try_from(c).ok()?);
    number.chars().map(|c| sign(c).unwrap_or(c)).collect()
}

/// The text as it shows. None if there are letters in a font that has only signs.
fn signs(p: &Content) -> Option<String> {
    let mut from = 0;
    let shown = |run: &Run| {
        from += run.len;
        let (text, font) = (&p.text()[from - run.len..from], &run.format.font);
        let has_signs = font.starts_with("Webdings") || font.starts_with("Wingdings");
        let is_sign = |c: char| matches!(c, '\u{f000}'..='\u{f0ff}');
        (!has_signs || text.chars().all(is_sign))
            .then(|| text.chars().map(|c| crate::mac_roman::shown_in(font, c)).collect::<String>())
    };
    p.runs().iter().map(shown).collect()
}

/// Leaves out the tab stops that only one of the two has behind the last one of the other. Where the tabs go to is
/// compared too.
fn cut_tabs(own: &mut ParaFormat, read: &mut ParaFormat) {
    let same = own.tabs.iter().zip(&read.tabs).take_while(|(own, read)| own == read).count();
    let is_left = |tabs: &[Tab]| tabs[same..].iter().all(|tab| tab.kind == TabKind::Left);
    if same == own.tabs.len() && is_left(&read.tabs) || same == read.tabs.len() && is_left(&own.tabs) {
        own.tabs.truncate(same);
        read.tabs.truncate(same);
    }
}

/// Whether a document has a table of Word's that is longer than a page: that is several when it is opened again, each on
/// its page.
fn has_long_table<'a>(
    doc: &Document,
    mut stories: impl Iterator<Item = &'a Story>,
    metrics: &dyn Metrics,
) -> bool {
    let window = crate::paginate::PageFrame::of(&doc.paper).window() as i32;
    // The notes to what is in it are on its page too.
    let notes = |n: usize, table: &Table| {
        let count: usize = table.cells.iter().map(|cell| cell.story.notes()).sum();
        if count == 0 {
            return 0;
        }
        let all =
            crate::print::note_heights(doc, metrics).into_iter().skip(doc.body.notes_before(n, Some(0)));
        let high: f64 = all.take(count).flatten().sum();
        (high + crate::paginate::NOTES_GAP).ceil() as i32
    };
    let is_long = |n: usize, table: &Table| {
        let window = window - notes(n, table);
        let longest = crate::table::needs(table, metrics).into_iter().max().unwrap_or(0);
        let of_word = || table.cells.iter().filter_map(|cell| cell.of_word.as_ref());
        longest.max(i32::from(table.rect.bottom)) >= window && of_word().next().is_some()
            || of_word().any(|of| of.part > 0)
    };
    stories.any(|story| {
        let tables =
            story.paragraphs.iter().enumerate().filter_map(|(n, p)| Some((n, p.table_before.as_ref()?)));
        tables.into_iter().any(|(n, table)| is_long(n, table))
    })
}

/// The text of a document alone, with signs for letters in a font of these, and for all numbers (see `in_signs`).
fn only_text(doc: &Document) -> String {
    fn text(story: &Story, out: &mut String) {
        let sign = |font: &str, c: char| {
            let is_sign = crate::code_page::is_of_signs(font) || matches!(c, '0'..='9' | '.');
            let font = if crate::code_page::is_of_signs(font) { font } else { "Wingdings" };
            let code = u8::try_from(c).ok().filter(|_| is_sign);
            code.and_then(|code| crate::code_page::sign_in(font, code)).unwrap_or(c)
        };
        for p in &story.paragraphs {
            let cells = p.table_before.iter().flat_map(|table| &table.cells);
            cells.for_each(|cell| text(&cell.story, out));
            let mut from = 0;
            for run in p.runs() {
                let own = p.text()[from..from + run.len].chars();
                from += run.len;
                let own = own.filter(|c| !matches!(*c, special::HEADER | special::FOOTER));
                out.extend(own.map(|c| sign(&run.format.font, c)));
            }
        }
    }
    let mut out = String::new();
    [&doc.body].into_iter().chain(&doc.footnotes).for_each(|story| text(story, &mut out));
    out
}

/// A leader is a tab stop's in Word, and so all tabs have it that go there, also behind line breaks. That is asked about.
fn leaders(story: &mut Story, width: Twips, metrics: &dyn Metrics) {
    for cell in story.paragraphs.iter_mut().filter_map(|p| p.table_before.as_mut()).flat_map(|t| &mut t.cells)
    {
        let width = crate::table::text_width(cell);
        leaders(&mut cell.story, width, metrics);
    }
    // Those of another style or with another ruler are paragraphs of their own there.
    let like = |a: &ParaFormat, b: &ParaFormat| {
        let one = ParaFormat { first_line: b.first_line, room: b.room, ..a.clone() };
        one == *b
    };
    let go_on = |a: &Paragraph, b: &Paragraph| b.same_in_word && like(&a.format, &b.format);
    for lines in story.paragraphs.chunk_by_mut(go_on).filter(|lines| lines.len() > 1) {
        let stops: Vec<_> = lines.iter().map(|p| crate::layout::stops(p, metrics, width)).collect();
        let tabs = lines
            .iter()
            .zip(&stops)
            .flat_map(|(p, stops)| stops.iter().map(|(at, to)| (p.leader_at(*at), *to)));
        let of_stops: Vec<(Twips, char)> = tabs.filter_map(|(leader, to)| Some((to?, leader?))).collect();
        for (p, stops) in lines.iter_mut().zip(&stops) {
            let own = |to: &Twips| p.format.tabs.iter().any(|tab| tab.position == *to);
            let leader = |to: Twips| of_stops.iter().find(|(at, _)| *at == to).map(|(_, leader)| *leader);
            let tabs = stops.iter().filter_map(|(at, to)| Some((*at, leader(to.filter(own)?)?)));
            let tabs: Vec<_> = tabs.collect();
            p.set_leaders(&tabs);
        }
    }
}

/// Where the document that was read differs from that which was written.
fn all_differs(doc: &Document, back: &Document, metrics: &dyn Metrics) -> Option<String> {
    if has_long_table(doc, [&doc.body].into_iter(), metrics) {
        return parted(&only_text(doc), &only_text(back)).map(|d| format!("text: {d}"));
    }
    let [mut own, read] = alike(doc, back);
    let column = own.paper.column_width();
    std::iter::once(&mut own.body)
        .chain(&mut own.footnotes)
        .for_each(|story| leaders(story, column, metrics));
    differs(&own, &read, metrics)
        .map(|d| format!("differs: {d}"))
        .or_else(|| things_differ(doc, back))
        .or_else(|| languages_differ(doc, back))
        .or_else(|| files_differ(doc, back))
}

/// The same as [`as_word_holds_it`], for headers and footers: without tab stops where there is no tab, and without the
/// looks of the ends of paragraphs, but where there is nothing else.
fn band_as_word_holds_it(doc: &Document) -> Document {
    fn paragraph(p: &mut Paragraph) {
        let p = &mut **p;
        if let Some(table) = &mut p.table_before {
            // Its rows are as high as their text again, when it is opened.
            let lines: std::collections::BTreeSet<i16> =
                table.cells.iter().flat_map(|cell| [cell.rect.top, cell.rect.bottom - 1]).collect();
            let place = |at: i16| lines.iter().position(|line| *line == at).unwrap() as i16;
            for cell in &mut table.cells {
                (cell.rect.top, cell.rect.bottom) = (place(cell.rect.top), place(cell.rect.bottom - 1) + 1);
                cell.story.paragraphs.iter_mut().for_each(paragraph);
                // No line is so long that it comes to those beyond the cell.
                let width = crate::table::text_width(cell);
                let tabs = cell.story.paragraphs.iter_mut().map(|p| &mut p.format.tabs);
                tabs.for_each(|tabs| tabs.retain(|tab| tab.position <= width));
            }
            table.rect.bottom = lines.len() as i16;
        }
        p.format.tabs.dedup_by_key(|tab| tab.position);
        p.format.tabs.retain(|tab| tab.position > Twips(0));
        // Those that Word has by itself go on as far as they are needed.
        let tabs = p.text().matches('\t').count();
        let is_as_word = p.format.tabs.iter().all(|tab| tab.kind == TabKind::Left);
        p.format.tabs.truncate(if is_as_word { tabs } else { tabs * 9 });
        // Behind stops of its own too, where there is one for every tab without them.
        let is_words = |tab: &Tab| tab.kind == TabKind::Left && tab.position.0 % 720 == 0;
        while p.format.tabs.len() > tabs && p.format.tabs.last().is_some_and(is_words) {
            p.format.tabs.pop();
        }
        let is_filled = p.format.line_spacing == LineSpacing::Fixed(crate::rtf_read::BLANK);
        if is_filled && p.text().is_empty() {
            // But the room of a table beside it is its own there.
            p.format = ParaFormat { room: p.format.room, ..ParaFormat::default() };
        }
        if is_filled || !p.text().is_empty() {
            p.mark = None;
            p.change_format_on(p.text().len(), |_| CharFormat::default());
        }
    }
    let mut doc = as_word_holds_it(doc);
    (doc.paper.header, doc.paper.footer) = (Twips(0), Twips(0));
    // One begins with the paragraph that it is in, in Word.
    for p in &mut doc.body.paragraphs {
        let is_band = |c: char| matches!(c, special::HEADER | special::FOOTER);
        let starts = p.text().chars().take_while(|c| is_band(*c)).count();
        let late: Vec<_> = p.text().char_indices().skip(starts).filter(|(_, c)| is_band(*c)).collect();
        for (k, (at, c)) in late.into_iter().enumerate() {
            let format = p.format_at(0).clone();
            p.delete(at..at + c.len_utf8());
            p.insert((starts + k) * c.len_utf8(), &c.to_string(), &format);
        }
    }
    let Document { headers, footers, styles, .. } = &mut doc;
    for style in styles.0.iter_mut().flatten() {
        style.next = 0;
        style.para.iter_mut().for_each(|para| para.tabs.clear());
    }
    headers.iter_mut().chain(footers).flat_map(|story| &mut story.paragraphs).for_each(paragraph);
    doc
}

/// Puts the sides of cells where they are in what was read, if that is a point aside at most and the table was made
/// narrower than it is in Word. Without some of its columns it is made so by another measure.
fn sides_as_read(own: &mut Table, read: &Table) {
    let is_narrower = |cell: &Cell| {
        let of = cell.of_word.as_ref().filter(|of| of.place.sides_here == [cell.rect.left, cell.rect.right]);
        let here = i32::from(cell.rect.right - 1 - cell.rect.left) * 20;
        of.is_some_and(|of| of.place.sides[1] - of.place.sides[0] > here + 20)
    };
    let sides = |table: &Table| {
        let rects = table.cells.iter().map(|cell| cell.rect).chain([table.rect]);
        rects.flat_map(|rect| [rect.left, rect.right]).collect::<Vec<_>>()
    };
    let are_near = own.cells.len() == read.cells.len()
        && sides(own).iter().zip(&sides(read)).all(|(own, read)| (own - read).abs() <= 1);
    if are_near && own.cells.iter().any(is_narrower) {
        (own.rect.left, own.rect.right) = (read.rect.left, read.rect.right);
        for (own, read) in own.cells.iter_mut().zip(&read.cells) {
            (own.rect.left, own.rect.right) = (read.rect.left, read.rect.right);
        }
    }
}

/// Whether lines come to a tab stop: not to one of Word's own beyond their end.
fn is_reached(tab: &Tab, end: Twips) -> bool {
    tab.kind != TabKind::Left || tab.position <= end
}

/// What was read, without the tab stops in its headers and footers that `as_high` takes from the other.
fn without_far_stops(mut back: Document) -> Document {
    let column = back.paper.column_width();
    for p in back.headers.iter_mut().chain(&mut back.footers).flat_map(|story| &mut story.paragraphs) {
        let end = crate::docx::end_of_lines(column, &p.format);
        p.format.tabs.retain(|tab| is_reached(tab, end));
    }
    back
}

/// The document with tables as high as they are in what was read, so that its pages begin where those do. In its headers
/// and footers a tab stop beyond the end of the lines is at their end.
fn as_high(doc: &Document, back: &Document) -> Document {
    let mut doc = doc.clone();
    for (own, read) in doc.body.paragraphs.iter_mut().zip(&back.body.paragraphs) {
        let (Some(own), Some(read)) = (&mut own.table_before, &read.table_before) else { continue };
        if own.cells.len() == read.cells.len() && own.rect.bottom + 2 >= read.rect.bottom {
            own.rect = read.rect;
            own.cells.iter_mut().zip(&read.cells).for_each(|(own, read)| own.rect = read.rect);
        }
    }
    // One that nothing brings in is left out, so that others have their numbers.
    let bands = back.headers.iter().chain(&back.footers).flat_map(|story| &story.paragraphs);
    let far: Vec<(Twips, Twips)> = bands
        .filter_map(|p| p.unseen.as_ref()?.1)
        .map(|(here, there)| (crate::rtf_read::quarter(there), here))
        .collect();
    let column = doc.paper.column_width();
    for p in doc.headers.iter_mut().chain(&mut doc.footers).flat_map(|story| &mut story.paragraphs) {
        let end = crate::docx::end_of_lines(column, &p.format);
        let is_far = |tab: &&mut Tab| tab.kind == TabKind::Right && far.contains(&(tab.position, end));
        p.format.tabs.iter_mut().filter(is_far).for_each(|tab| tab.position = end);
        // Nor do lines come to those of Word's own that are beyond their end.
        p.format.tabs.retain(|tab| is_reached(tab, end));
        let tables = back.headers.iter().chain(&back.footers).flat_map(|story| &story.paragraphs);
        let tables: Vec<_> = tables.filter_map(|p| p.table_before.as_deref()).collect();
        if let Some(own) = &mut p.table_before
            && !tables
                .iter()
                .any(|read| read.cells.iter().map(|c| c.rect).eq(own.cells.iter().map(|c| c.rect)))
        {
            tables.into_iter().for_each(|read| sides_as_read(own, read));
        }
    }
    doc
}

/// What a reader that is strict about XML has against a file, as Word is.
fn is_wrong_xml(file: &[u8]) -> Option<String> {
    let zip = crate::docx::zip::Zip::open(file)?;
    let part = |name: &str| (name.to_owned(), zip.part(name).map(|part| part.bytes).unwrap_or_default());
    crate::docx::strict::fault_in_parts(zip.names().map(part))
}

/// Saves the document and looks at the file: gives it, as it is opened again.
fn save(s: &Edited, told: &Told, count: &mut Count) -> Result<(Vec<u8>, Opened), String> {
    let metrics = s.metrics();
    let as_typed = s.document();
    let doc = crate::cluster::tests::composed_in(as_typed.clone());
    let written = s.export_docx(&png);
    let lost = written.lost();
    *LATEST.lock().unwrap() = (written.bytes.clone(), if log_wanted() { words(&doc) } else { String::new() });
    count.saves += 1;
    count.asked += usize::from(!lost.is_empty());
    if s.export_docx(&png) != written {
        return Err("twice: two files of one document differ".into());
    }
    if let Some(wrong) = is_wrong_xml(&written.bytes) {
        return Err(format!("XML: {wrong}"));
    }
    // One of the file's own is there as it was, and only a shell can read it.
    let pictures = greys(&written.bytes).map_err(|e| format!("opens: {e:?}"))?;
    let back = read(&written.bytes, &pictures, metrics).map_err(|e| format!("opens: {e:?}"))?;
    // A table with so much text in one row that it is as high as any can be here, which is 45 pages, is text again.
    let tables = doc.stories().flat_map(|story| &story.paragraphs).filter_map(|p| p.table_before.as_ref());
    let is_at_its_end = tables.map(|table| table.rect.bottom).max() == Some(i16::MAX);
    let tall_rows = if is_at_its_end { back.left_out.tall_rows } else { 0 };
    // Word has no place for how near the text comes to a footer, which is asked about: then its pages begin elsewhere,
    // and there can be none left for a header. So it is when the room was that of a header which no page has any more.
    let room = |doc: &Document| [doc.paper.wrap, doc.paper.header, doc.paper.footer];
    // And so it is when a table is lower there than here, where a row stays as high as it was without its text.
    let height = |doc: &Document| {
        let tables = doc.body.paragraphs.iter().filter_map(|p| p.table_before.as_ref());
        tables.map(|table| i32::from(table.rect.bottom) - i32::from(table.rect.top)).sum::<i32>()
    };
    let pages = |doc: &Document| crate::print::starts(doc, metrics).tops.len();
    let has_other_pages = room(&doc) != room(&back.document)
        || height(&back.document) < height(&doc) && pages(&back.document) < pages(&doc);
    // Nor does a section that comes after a long table begin where a page does, once that is in parts.
    let has_long_table = has_long_table(&doc, doc.stories(), metrics);
    let bands = if has_other_pages || has_long_table { back.left_out.bands } else { 0 };
    // Of a link whose address does not show it is always told.
    if back.left_out != (LeftOut { links: back.left_out.links, tall_rows, bands, ..LeftOut::default() })
        || !back.lost.is_empty()
    {
        return Err(format!("left out: {:?}", back.left_out));
    }
    if is_at_its_end {
        return Ok((written.bytes, back));
    }
    if let Some(d) = all_differs(&doc, &back.document, metrics) {
        return Err(d);
    }
    // A picture that is on the page after its marker is told apart there from what the marker is about.
    let is_beside =
        |p: &Paragraph| p.text().contains(special::GRAPHIC) && !p.text().starts_with(special::GRAPHIC);
    let has_picture = back.document.body.paragraphs.iter().any(is_beside);
    // A section begins where a page did when the file was made. If it is within one now, as a table is as high as its text
    // again or as what is kept together is no longer below a table, its headers begin on the next page.
    let [high, again] =
        [&as_high(&doc, &back.document), &back.document].map(|doc| crate::print::starts(doc, metrics));
    let is_top =
        |at: &(usize, bool)| again.tops.iter().flatten().any(|top| (top.paragraph, top.after_table) == *at);
    let is_other_page = crate::print::starts(&doc, metrics).bands != high.bands
        || !crate::sections::sections(&doc, metrics).iter().skip(1).all(|section| is_top(&section.at));
    let reached = without_far_stops(back.document.clone());
    if !has_long_table
        && !has_picture
        && !is_other_page
        && let (Some(d), _) =
            bands_differ([&as_high(&doc, &back.document), &reached], band_as_word_holds_it, metrics)
    {
        return Err(format!("bands: {d}"));
    }
    // What only WriteThen has is there, or it is asked about.
    if !lost.has(Loss::Own)
        && let Some(d) = own_differs(&doc, &back.document)
    {
        return Err(format!("not asked: {d}"));
    }
    // The second time it is the same.
    let again = crate::docx::to_docx_with(&back.document, metrics, &png);
    let twice = read(&again.bytes, &pictures, metrics).map_err(|e| format!("opens again: {e:?}"))?;
    if let Some(d) = all_differs(&back.document, &twice.document, metrics) {
        return Err(format!("again: {d}"));
    }
    copied(s, &as_typed, told, &written.bytes, count)?;
    Ok((written.bytes, back))
}

fn log_wanted() -> bool {
    std::env::var_os("WORD_MONKEY_OUT").is_some()
}

/// A document in words, for whoever looks for what went wrong.
fn words(doc: &Document) -> String {
    let mut out = String::new();
    let stories = [("body", &doc.body)].into_iter().chain(doc.footnotes.iter().map(|story| ("note", story)));
    let bands = doc.headers.iter().map(|story| ("header", story));
    for (name, story) in stories.chain(bands).chain(doc.footers.iter().map(|story| ("footer", story))) {
        for (n, p) in story.paragraphs.iter().enumerate() {
            if let Some(table) = &p.table_before {
                out += &format!("{name} {n} table {:?} {:?}\n", table.rect, table.ruler);
            }
            for cell in p.table_before.iter().flat_map(|table| &table.cells) {
                out += &format!("{name} {n} cell {:?} {:?}\n", cell.rect, cell.of_word);
                cell.story.paragraphs.iter().for_each(|p| out += &paragraph(p, "    "));
            }
            out += &format!("{name} {n}:\n{}", paragraph(p, "  "));
        }
    }
    fn paragraph(p: &Paragraph, before: &str) -> String {
        let (keeps, ruler) = ((p.keep, p.keep_anew, p.keeps_in_word), (&p.break_before, &p.format));
        let mut out = format!("{before}{keeps:?} {ruler:?} mark {:?}\n", p.mark);
        let mut at = 0;
        for run in p.runs() {
            out += &format!("{before}{:?} {:?} {:?}\n", &p.text()[at..at + run.len], run.format, run.of_word);
            at += run.len;
        }
        out
    }
    out
}

fn own_differs(doc: &Document, back: &Document) -> Option<String> {
    let own = |doc: &Document| {
        let leaders: Vec<_> = [&doc.body]
            .into_iter()
            .chain(&doc.footnotes)
            .flat_map(|story| &story.paragraphs)
            .flat_map(|p| p.text().match_indices('\t').map(|(at, _)| p.leader_at(at)).collect::<Vec<_>>())
            .collect();
        format!(
            "{:?} {:?}",
            (doc.paper.wrap, doc.paper.scale, doc.paper.ruler, doc.numbering.auto_notes),
            leaders
        )
    };
    parted(&own(doc), &own(back))
}

/// The copy for after a crash becomes the same file.
fn copied(s: &Edited, doc: &Document, told: &Told, file: &[u8], count: &mut Count) -> Result<(), String> {
    count.copies += 1;
    let bytes = s.to_write(&s.place()).copy(told);
    let mut back = crate::wn::read(&bytes).map_err(|e| format!("copy: {e:?}"))?;
    let has_word = doc.word.is_some() || told.iter().any(|lost| !lost.is_empty());
    match copy::take(&bytes, &mut back) {
        Some(again) if again == *told => {}
        // It is one of WriteThen's own files, which has nothing of Word.
        None if !has_word => return Ok(()),
        other => return Err(format!("copy: told {told:?} and not {other:?}")),
    }
    let again = crate::docx::to_docx_with(&back, s.metrics(), &png).bytes;
    if again == file {
        return Ok(());
    }
    // Runs that say the same may be parted elsewhere.
    let [mut is, was] =
        [&again[..], file].map(|file| read(file, &greys(file).unwrap(), s.metrics()).unwrap().document);
    // It has places in whole points. A table that is not where Word had it goes on with these, and so can an empty line.
    // Nor is a ruler found again that has a tab stop beyond the end of the lines, by a style that somebody chose.
    fn in_points(is: &mut Story, was: &Story, column: f64, has_two: bool) {
        for (is, was) in is.paragraphs.iter_mut().zip(&was.paragraphs) {
            let is_far =
                [&*is, was].iter().any(|p| p.unseen.as_ref().is_some_and(|unseen| unseen.1.is_some()));
            let are_near = |a: &ParaFormat, b: &ParaFormat| {
                let two = a.tabs.iter().zip(&b.tabs);
                // The stop itself is at the end of the lines in one of them.
                let is_end = |a: &Tab, b: &Tab| {
                    a.kind == TabKind::Right && b.kind == TabKind::Right && was.format.tabs.last() == Some(b)
                };
                a.tabs.len() == b.tabs.len()
                    && two.into_iter().all(|(a, b)| (a.position.0 - b.position.0).abs() < 20 || is_end(a, b))
            };
            let is_near = |a: &ParaFormat, b: &ParaFormat| {
                let [a, b] = [a, b].map(|f| [f.left_margin, f.first_line, f.right_margin]);
                a.iter().zip(&b).all(|(a, b)| (a.0 - b.0).abs() < 20)
            };
            let is_found =
                !is.text().is_empty() && !has_two && !(is_far && are_near(&is.format, &was.format));
            if is.text() == was.text() && !is_found && is_near(&is.format, &was.format) {
                is.format = was.format.clone();
            }
            let (Some(is), Some(was)) = (&mut is.table_before, &was.table_before) else { continue };
            // One in the middle is where two margins in whole points put it, which is in whole points again.
            let is_there = (is.left(column) - was.left(column)).abs() <= 1.0;
            if is_there {
                is.ruler = was.ruler.clone();
            }
            for (is, was) in is.cells.iter_mut().zip(&was.cells) {
                in_points(&mut is.story, &was.story, column, has_two);
                if let (Some(is), Some(was)) = (&mut is.of_word, &was.of_word)
                    && is_there
                {
                    let place = &mut Arc::make_mut(is).place;
                    (place.indent, place.ruler_here) = (was.place.indent, was.place.ruler_here);
                }
            }
        }
    }
    // Nor is a ruler found again that has two tab stops at one place, or one at the very left, nor text with one of the
    // signs that are twice in Symbol.
    let has_two = |p: &Paragraph| {
        let tabs = &p.format.tabs;
        tabs.windows(2).any(|two| two[0].position == two[1].position)
            || tabs.first().is_some_and(|tab| tab.position <= Twips(0))
            || p.runs().iter().any(|run| run.format.font == "Symbol") && p.text().contains(['\u{201a}', '“'])
    };
    let has_two = doc.footnotes.iter().chain([&doc.body]).flat_map(|story| &story.paragraphs).any(has_two);
    in_points(&mut is.body, &was.body, is.paper.column_width().as_points(), has_two);
    let shown = |stories: &[Story]| stories.iter().filter(|story| story.shows()).count();
    if shown(&doc.headers) != shown(&was.headers) || shown(&doc.footers) != shown(&was.footers) {
        (is.paper.header, is.paper.footer) = (was.paper.header, was.paper.footer);
    }
    is.footnotes.iter_mut().zip(&was.footnotes).for_each(|(is, was)| in_points(is, was, 0.0, has_two));
    let Some(d) = all_differs(&was, &is, s.metrics()) else { return Ok(()) };
    if let Ok(folder) = std::env::var("WORD_MONKEY_OUT") {
        std::fs::write(format!("{folder}/not-copied.docx"), file).unwrap();
    }
    *LATEST.lock().unwrap() = (again, words(&back));
    Err(format!("copy: {d}"))
}

/// Where two files differ.
fn files_part(a: &[u8], b: &[u8]) -> Option<String> {
    if a == b {
        return None;
    }
    let [a, b] = [a, b].map(|file| crate::docx::zip::Zip::open(file).expect("a file"));
    let text = |zip: &crate::docx::zip::Zip, name: &str| {
        String::from_utf8_lossy(&zip.part(name).map(|part| part.bytes).unwrap_or_default()).into_owned()
    };
    let names: Vec<String> = a.names().chain(b.names()).map(str::to_owned).collect();
    names.iter().find_map(|name| Some(format!("{name}: {}", parted(&text(&a, name), &text(&b, name))?)))
}

/// Opens a document, does so many things in it and saves it now and then.
fn go_on(
    file: &[u8],
    other: &Document,
    (seed, steps): (u64, usize),
    metrics: &ScreenMetrics,
    log: &mut Vec<String>,
    count: &mut Count,
    watch: &Watch,
) -> Result<Vec<u8>, String> {
    let trace = std::env::var_os("WORD_MONKEY_TRACE").is_some();
    let mut n = Numbers::new(seed);
    let opened = open_file(file, metrics).map_err(|e| format!("refused: {e:?}"))?;
    let mut told = [opened.lost, Losses::default()];
    let mut s = Session::open(opened.document, metrics);
    s.set_habits(Habits::Today);
    // A few begin as another document that gets all of this one, or as one of WriteThen's own with this one's text.
    let begins = std::env::var("WORD_MONKEY_BEGINS").ok().and_then(|n| n.parse().ok()).unwrap_or(seed % 8);
    if begins < 2 {
        let doc = if begins == 1 {
            crate::wn::read(&s.saved(&s.place())).map_err(|e| format!("own: {e:?}"))?
        } else {
            Document::default()
        };
        let mut new = Session::open(doc, metrics);
        new.set_habits(Habits::Today);
        if begins == 0 {
            let _ = s.key("alt+a");
            s.copy();
            if let Some(clipboard) = s.clipboard() {
                new.set_clipboard(&clipboard);
            }
            new.paste();
        }
        (s, told) = (Session::open(new.document(), metrics), Told::default());
        s.set_habits(Habits::Today);
    }
    let mut trail = Trail::default();
    let (mut first, _) = save(&s, &told, count).map_err(|e| format!("unedited: {e}"))?;
    let mut last = first.clone();
    for k in 0..steps {
        watch.on(format!("seed {seed}, step {k}, after {:?}", log.last()));
        log.push("?".to_owned());
        let mut at = String::new();
        if n.next(5) > 0 {
            at = go(&mut s, &mut n);
            *log.last_mut().unwrap() = format!("{at} ?");
        }
        let done = trail.follow(&mut s, |s| edit(s, &mut n, other)).map_err(|e| format!("undo: {e}"))?;
        let done = format!("{done} {at}");
        if trace {
            eprintln!("{k:4} {done}");
        }
        *log.last_mut().unwrap() = done;
        count.steps += 1;
        if n.next(12) != 0 && k + 1 < steps {
            continue;
        }
        s.end_typing();
        let (bytes, back) = save(&s, &told, count)?;
        // The user agrees.
        told = [Losses::default(), told[1].and(told[0]).and(s.export_docx(&png).lost())];
        last = bytes;
        match n.next(6) {
            // It is opened again.
            0 => {
                log.push("open again".to_owned());
                s = Session::open(back.document, metrics);
                s.set_habits(Habits::Today);
                trail = Trail::default();
                told = Told::default();
                first = s.export_docx(&png).bytes;
            }
            // All the way back, and on.
            1 => {
                log.push("back and on".to_owned());
                trail.back_and_on(&mut s).map_err(|e| format!("undo: {e}"))?;
                let now = s.export_docx(&png).bytes;
                if let Some(d) = files_part(&first, &now) {
                    return Err(format!("undone: {d}"));
                }
            }
            _ => {}
        }
    }
    Ok(last)
}

/// The files of the lab that are to be tried, or two small documents.
pub(super) fn files() -> Vec<(String, Vec<u8>)> {
    let read = |name: &str| std::fs::read(name).unwrap_or_else(|e| panic!("{name}: {e}"));
    let list = std::env::var("WORD_MONKEY_FILES").ok().map(|list| std::fs::read_to_string(list).unwrap());
    match list {
        Some(list) => list.lines().map(|name| (name.to_owned(), read(name))).collect(),
        None => small_documents().map(|(name, file)| (name.to_owned(), file)).into(),
    }
}

#[test]
fn edited_and_saved_again_and_again() {
    let numbers: Vec<usize> = std::env::var("WORD_MONKEY")
        .map(|of| of.split_whitespace().map(|n| n.parse().unwrap()).collect())
        .unwrap_or_default();
    let of = |at: usize, usual: usize| numbers.get(at).copied().unwrap_or(usual);
    let (seeds, steps, start) = (of(0, 40), of(1, 60), of(2, 0));
    let metrics = std::env::var("WRITETHEN_LAB").ok().filter(|_| !numbers.is_empty());
    let metrics = metrics.map(|lab| std::fs::read_to_string(format!("{lab}/metrics.txt")).unwrap());
    let metrics = metrics
        .map_or_else(ScreenMetrics::default, |text| ScreenMetrics::parse(&text).with_others_as("Times"));
    let files = files();
    // A document that has grown to 17,000 paragraphs takes half a minute to save, open and compare.
    let watch = Watch::new(std::time::Duration::from_secs(if numbers.is_empty() { 60 } else { 180 }));
    let folder = std::env::var("WORD_MONKEY_OUT").ok();
    let [_, (_, other)] = small_documents();
    let other = open_file(&other, &metrics).unwrap().document;
    let (mut wrong, mut count) = (0, Count::default());
    let hook = panic::take_hook();
    if !numbers.is_empty() {
        panic::set_hook(Box::new(|info| *PLACE.lock().unwrap() = info.to_string().replace('\n', " ")));
    }
    for seed in start..start + seeds {
        let (name, file) = &files[seed % files.len()];
        let mut log = Vec::new();
        let outcome = panic::catch_unwind(panic::AssertUnwindSafe(|| {
            go_on(file, &other, (seed as u64 + 1, steps), &metrics, &mut log, &mut count, &watch)
        }));
        let what = match outcome {
            Ok(Ok(bytes)) => {
                if let Some(folder) = &folder {
                    std::fs::write(format!("{folder}/{seed}.docx"), bytes).unwrap();
                    if let Some(lost) =
                        open_file(file, &metrics).ok().filter(|opened| !opened.lost.is_empty())
                    {
                        std::fs::write(format!("{folder}/{seed}.lost"), format!("{:?}", lost.lost)).unwrap();
                    }
                }
                continue;
            }
            Ok(Err(what)) => what,
            Err(_) => format!("panic: {}", PLACE.lock().unwrap()),
        };
        if what.starts_with("refused") {
            continue;
        }
        if let Some(folder) = &folder {
            let (latest, words) = &*LATEST.lock().unwrap();
            std::fs::write(format!("{folder}/{seed}-wrong.docx"), latest).unwrap();
            std::fs::write(format!("{folder}/{seed}-wrong.txt"), words).unwrap();
            let back =
                panic::catch_unwind(|| read(latest, &[], &metrics).map(|back| self::words(&back.document)));
            let back = back.ok().and_then(Result::ok).unwrap_or_default();
            std::fs::write(format!("{folder}/{seed}-back.txt"), back).unwrap();
            std::fs::write(format!("{folder}/{seed}-from.docx"), file).unwrap();
        }
        wrong += 1;
        let after = log[log.len().saturating_sub(25)..].join(" | ");
        println!("seed {seed}, {name}, step {}: {what}\n    after: {after}", log.len());
    }
    panic::set_hook(hook);
    let Count { steps, saves, copies, asked } = count;
    println!(
        "{seeds} documents, {steps} steps, {saves} saves, {copies} copies, {asked} asked, {wrong} went wrong"
    );
    assert_eq!(wrong, 0);
}

/// A report with all that is kept of Word, and a letter without lists of its own.
fn small_documents() -> [(&'static str, Vec<u8>); 2] {
    let styles = "<w:docDefaults><w:rPrDefault><w:rPr><w:sz w:val=\"21\"/><w:lang w:val=\"en-GB\"/></w:rPr></w:rPrDefault><w:pPrDefault>\
        <w:pPr><w:spacing w:after=\"160\" w:line=\"259\" w:lineRule=\"auto\"/></w:pPr></w:pPrDefault></w:docDefaults>\
        <w:style w:type=\"paragraph\" w:default=\"1\" w:styleId=\"Normal\"><w:name w:val=\"Normal\"/></w:style>\
        <w:style w:type=\"paragraph\" w:styleId=\"Heading1\"><w:name w:val=\"heading 1\"/><w:basedOn w:val=\"Normal\"/>\
        <w:next w:val=\"Normal\"/><w:qFormat/><w:pPr><w:keepNext/><w:numPr><w:numId w:val=\"9\"/></w:numPr></w:pPr></w:style>";
    let numbers = NUMBERS.replacen(
        "<w:num ",
        "<w:abstractNum w:abstractNumId=\"6\"><w:multiLevelType w:val=\"multilevel\"/><w:lvl w:ilvl=\"0\"><w:start w:val=\"1\"/>\
         <w:numFmt w:val=\"decimal\"/><w:pStyle w:val=\"Heading1\"/><w:lvlText w:val=\"%1\"/><w:lvlJc w:val=\"left\"/></w:lvl>\
         </w:abstractNum><w:num w:numId=\"9\"><w:abstractNumId w:val=\"6\"/></w:num><w:num ",
        1,
    );
    let heading = |text: &str| {
        format!("<w:p><w:pPr><w:pStyle w:val=\"Heading1\"/></w:pPr><w:r><w:t>{text}</w:t></w:r></w:p>")
    };
    let field = |instruction: &str, shown: &str| {
        format!("<w:fldSimple w:instr=\"{instruction}\"><w:r><w:t>{shown}</w:t></w:r></w:fldSimple>")
    };
    let run = |props: &str, text: &str| {
        format!("<w:r><w:rPr>{props}</w:rPr><w:t xml:space=\"preserve\">{text}</w:t></w:r>")
    };
    let words = format!(
        "<w:p>{}{}{}{}{}</w:p>",
        run("", "See "),
        link("a", "this page"),
        run("", " or write to "),
        link("b", "jo@example.com"),
        run("<w:lang w:val=\"de-DE\"/>", " Viele Grüße")
    );
    let counted = format!(
        "<w:p>{}{}{}{}</w:p>",
        run("", "Page "),
        field("PAGE \\* roman", "i"),
        run("<w:sz w:val=\"25\"/>", " of "),
        field("NUMPAGES", "12")
    );
    let props = "<w:tblInd w:w=\"63\" w:type=\"dxa\"/><w:tblCaption w:val=\"Prices\"/>";
    let tabbed = "<w:p><w:r><w:t>left</w:t><w:ptab w:relativeTo=\"margin\" w:alignment=\"right\" w:leader=\"none\"/><w:t>right</w:t></w:r></w:p>";
    let note = "<w:p><w:r><w:t>A word</w:t></w:r><w:r><w:footnoteReference w:id=\"2\"/></w:r><w:r><w:t>.</w:t></w:r></w:p>";
    let notes = format!(
        "<w:footnote w:id=\"2\"><w:p><w:r><w:footnoteRef/></w:r>{}</w:p></w:footnote>",
        run("", " Its note")
    );
    let body = [
        heading("Begin"),
        item(7, 0, "one"),
        item(7, 0, "two"),
        item(7, 1, "first"),
        item(7, 1, "second"),
        words,
        item(7, 0, "three"),
        item(8, 0, "sign"),
        counted,
        heading("Prices"),
        table(props, 0..4),
        tabbed.to_owned(),
        note.to_owned(),
        heading("End"),
        p("The end."),
    ];
    let settings = "<w:defaultTabStop w:val=\"709\"/><w:autoHyphenation/>\
        <w:compat><w:compatSetting w:name=\"compatibilityMode\" w:val=\"15\"/></w:compat>";
    let core =
        "<cp:coreProperties xmlns:cp=\"c\" xmlns:dc=\"d\"><dc:title>Plan</dc:title></cp:coreProperties>";
    let parts = [
        ("styles", styles),
        ("numbering", &numbers),
        ("settings", settings),
        ("footnotes", &notes),
        ("docProps/core.xml", core),
        LINKS,
    ];
    let report = file(&body.concat(), &parts);
    let letter = [
        p("Dear Jo,"),
        link("a", "a link").replace("<w:hyperlink", "<w:p><w:hyperlink") + "</w:p>",
        item(7, 0, "own"),
    ];
    let letter = file(&letter.concat(), &[("numbering", &NUMBERS.replace("%1.", "%1)")), LINKS]);
    [("a report", report), ("a letter", letter)]
}
