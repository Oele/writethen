//! What the copy that a shell keeps of a changed document has of its Word file.
//!
//! The copy is a file of WriteNow, which has a place for all that is seen and for nothing that this module's parent is
//! about. So the document stands behind it once more as .docx, for that alone, and with it what was left out of its
//! file when it was opened. WriteNow's files say themselves where their blocks are, so nobody minds what stands behind.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::sync::Arc;

use crate::code_page;
use crate::document::{Document, Paragraph, Story, special};
use crate::docx::to_docx_whole;
use crate::docx_read::{self, Losses};
use crate::format::{CharFormat, Exact, LineSpacing, ParaFormat};
use crate::layout::Metrics;
use crate::of_word::{Lines, OfCell, WordFile};
use crate::style::{self, StyleSheet};
use crate::units::Twips;

/// The last bytes of such a copy.
const MARK: &[u8; 8] = b"\0OfWord\x01";

/// What stands there of a document that is not of Word itself.
const OWN: &str = "own";

/// What would be lost of a file if the document were saved there, and what the user has agreed to lose.
pub type Told = [Losses; 2];

/// Nobody measures what is only looked through for what belongs to its text. No line is parted, and so no table but
/// one that is longer than a page in the document too.
struct Unmeasured;

impl Metrics for Unmeasured {
    fn advance(&self, _: &CharFormat, _: char) -> f64 {
        0.0
    }
}

/// Puts it behind a copy, if there is anything of a Word file to be put there.
pub fn add(copy: &mut Vec<u8>, doc: &Document, told: &Told) {
    // One of WriteThen's own can have text that was copied from a file of Word.
    let mut stories = [&doc.body].into_iter().chain(&doc.headers).chain(&doc.footers).chain(&doc.footnotes);
    let is_of_word = doc.word.is_some() || stories.any(has_of_word);
    if !is_of_word && told.iter().all(Losses::is_empty) {
        return;
    }
    let (file, beside) = if is_of_word {
        (to_docx_whole(doc, &Unmeasured), beside(doc, doc.word.as_deref()))
    } else {
        (Vec::new(), String::new())
    };
    copy.extend(&file);
    copy.extend(beside.as_bytes());
    told.iter().for_each(|lost| copy.extend(lost.bytes()));
    [file.len(), beside.len()].iter().for_each(|length| copy.extend((*length as u32).to_le_bytes()));
    copy.extend(MARK);
}

fn has_of_word(story: &Story) -> bool {
    story.paragraphs.iter().any(|p| {
        let mut cells = p.table_before.iter().flat_map(|table| &table.cells);
        p.keeps_in_word.is_some()
            || p.same_in_word
            || p.unseen.is_some()
            || p.runs().iter().any(|run| run.of_word.is_some() || run.format.exact != Exact::default())
            || cells.any(|cell| cell.of_word.is_some() || has_of_word(&cell.story))
    })
}

/// What is only right with the heights of letters, or where a table is parted: the line spacing that is known in lines,
/// the margins that a table is measured from and those at the top and at the bottom, and then a line for each cell of a
/// table. Without `word` the document is not one of Word's, which the first line says instead.
fn beside(doc: &Document, word: Option<&WordFile>) -> String {
    let Some(word) = word else { return OWN.to_owned() + &of_cells(doc) };
    let mut out: String = String::new();
    for (style, lines) in &word.lines {
        match lines {
            Lines::Times(n) => write!(out, "{style} {n};"),
            Lines::Twips(n) => write!(out, "{style} {n} t;"),
        }
        .unwrap();
    }
    out.push('|');
    if let Some(([left, right], [then_left, then_right])) = word.margins {
        write!(out, "{left} {right} {} {}", then_left.0, then_right.0).unwrap();
    }
    out.push('|');
    if let Some([[top, bottom], [header, footer]]) = word.page.margins {
        write!(out, "{top} {bottom} {header} {footer}").unwrap();
    }
    out + &of_cells(doc)
}

fn of_cells(doc: &Document) -> String {
    let mut out = String::new();
    paragraphs(&mut doc.clone(), &mut |p| {
        for cell in p.table_before.iter().flat_map(|table| &table.cells) {
            out.push('\n');
            cell.of_word.iter().for_each(|of_word| of_word.write(&mut out));
        }
    });
    out
}

/// Gives a document that was read from such a copy what stands behind it.
pub fn take(copy: &[u8], doc: &mut Document) -> Option<Told> {
    fn split(rest: &[u8], length: [u8; 4]) -> Option<(&[u8], &[u8])> {
        rest.split_at_checked(rest.len().checked_sub(u32::from_le_bytes(length) as usize)?)
    }
    let rest = copy.strip_suffix(MARK)?;
    let (rest, of_beside) = rest.split_last_chunk::<4>()?;
    let (rest, of_file) = rest.split_last_chunk::<4>()?;
    let (rest, agreed) = rest.split_last_chunk::<{ Losses::BYTES }>()?;
    let (rest, lost) = rest.split_last_chunk::<{ Losses::BYTES }>()?;
    let (rest, beside) = split(rest, *of_beside)?;
    let (_, file) = split(rest, *of_file)?;
    if !file.is_empty() {
        give(doc, docx_read::read(file, &[], &Unmeasured).ok()?.document);
        let mut beside = std::str::from_utf8(beside).ok()?.split('\n');
        let of_line = |line: &str| {
            let (style, lines) = line.split_once(' ')?;
            let lines = match lines.strip_suffix(" t") {
                Some(twips) => Lines::Twips(twips.parse().ok()?),
                None => Lines::Times(lines.parse().ok()?),
            };
            Some((style.parse().ok()?, lines))
        };
        let says = beside.next()?;
        let mut first = says.split('|');
        let lines = first.next()?;
        let mut margins =
            first.map(|all| all.split(' ').filter_map(|at| at.parse().ok()).collect::<Vec<i32>>());
        let word = Arc::make_mut(doc.word.as_mut()?);
        word.lines = lines.split(';').filter_map(of_line).collect();
        if let Some([left, right, then_left, then_right]) = margins.next().as_deref() {
            word.margins = Some(([*left, *right], [Twips(*then_left), Twips(*then_right)]));
        }
        // A copy of an earlier version does not say these.
        if let Some(edges) = margins.next() {
            word.page.margins = <[i32; 4]>::try_from(edges).ok().map(|[a, b, c, d]| [[a, b], [c, d]]);
        }
        doc.word.take_if(|_| says == OWN);
        paragraphs(doc, &mut |p| {
            let Some(table) = &mut p.table_before else { return };
            for cell in &mut table.cells {
                cell.of_word = beside.next().and_then(OfCell::read).map(Arc::new);
            }
            if let Some(of_word) = table.cells.first().and_then(|cell| cell.of_word.as_ref()) {
                of_word.place.right(&mut table.ruler);
            }
        });
    }
    Some([Losses::of_bytes(lost), Losses::of_bytes(agreed)])
}

/// Gives a document what the same one has of Word.
fn give(doc: &mut Document, mut from: Document) {
    let same = same_styles(&doc.styles, &from.styles);
    for &(own, other) in &same {
        if let (Some(style), Some(other)) = (doc.styles.get_mut(own), from.styles.get(other)) {
            style.chars.exact = other.chars.exact.clone();
            style.para.iter_mut().zip(&other.para).for_each(|(own, other)| rule(own, other));
        }
    }
    let of_style = |n: u8, name: &str| {
        let (own, _) = same.iter().find(|(_, other)| *other == n)?;
        // Not of one that had the name before.
        from.styles.get(n).filter(|style| style.name == name)?;
        Some((*own, doc.styles.get(*own)?.name.clone()))
    };
    doc.word = from.word.take().map(|word| {
        let mut word = Arc::unwrap_or_clone(word);
        let items = word.items.into_iter();
        word.items =
            items.filter_map(|(n, name, of)| of_style(n, &name).map(|(n, name)| (n, name, of))).collect();
        let keeps = word.keeps.into_iter();
        word.keeps =
            keeps.filter_map(|(n, name, of)| of_style(n, &name).map(|(n, name)| (n, name, of))).collect();
        let unseen = word.unseen.into_iter();
        word.unseen =
            unseen.filter_map(|(n, name, of)| of_style(n, &name).map(|(n, name)| (n, name, of))).collect();
        let names = word.names.into_iter();
        word.names =
            names.filter_map(|(n, name, of)| of_style(n, &name).map(|(n, name)| (n, name, of))).collect();
        // The bytes of a picture are here in another place.
        let mut here: Vec<_> = doc.pictures().into_iter().map(|graphic| graphic.shared_pict()).collect();
        here.sort_by_key(|pict| pict.as_ptr());
        here.dedup_by(|one, other| Arc::ptr_eq(one, other));
        let file =
            |pict: &Arc<[u8]>| word.pictures.iter().find(|(made, _)| made == pict).map(|(_, file)| file);
        word.pictures =
            here.iter().filter_map(|pict| Some((Arc::clone(pict), Arc::clone(file(pict)?)))).collect();
        for (n, _) in &mut word.style_ids {
            *n = same.iter().find(|(_, other)| other == n).map_or(0, |(own, _)| *own);
        }
        Arc::new(word)
    });
    say_keeps(&mut from, false);
    let mut others = Vec::new();
    paragraphs(&mut from, &mut |p| others.push(p.clone()));
    let mut by_text: HashMap<String, Vec<&Paragraph>> = HashMap::new();
    others.iter().rev().for_each(|p| by_text.entry(text_in_file(p)).or_default().push(p));
    // Of several with one text, each has its own: the next one, or one soon after it with the same ruler. Headers stand
    // more often in one of the two, and empty lines do too.
    paragraphs(doc, &mut |p| {
        let text = text_in_file(p);
        let Some(same) = by_text.get_mut(&text) else { return };
        let soon = (0..same.len()).rev().take(1000);
        // An empty line that is not in the file, as between the parts of a long table, has none.
        let next = soon.clone().next().filter(|_| !text.is_empty());
        let at = soon.clone().find(|&at| is_rounded(&p.format, &same[at].format)).or(next);
        let Some(other) = at.map(|at| if same.len() > 1 { same.remove(at) } else { same[at] }) else {
            return;
        };
        rule(&mut p.format, &other.format);
        p.keeps_in_word = other.keeps_in_word;
        p.same_in_word = other.same_in_word;
        p.unseen.clone_from(&other.unseen);
        p.take_of_word(other, is_in_file);
    });
    say_keeps(doc, true);
}

/// The styles that are the same in a document and in the file made of it, which numbers them one after the other.
fn same_styles(own: &StyleSheet, other: &StyleSheet) -> Vec<(u8, u8)> {
    let [own, other] = [own, other].map(|styles| {
        let numbers = styles.numbers();
        numbers.partition::<Vec<u8>, _>(|n| *n <= style::TABLE)
    });
    let of_all = own.0.into_iter().filter(|n| other.0.contains(n)).map(|n| (n, n));
    of_all.chain(own.1.into_iter().zip(other.1)).collect()
}

/// Whether a file has a character of the text at the same place. It has the start of a header at the start of a
/// paragraph, and nothing for what does not show.
fn is_in_file(c: char) -> bool {
    !matches!(c, special::HEADER | special::FOOTER) && (!c.is_control() || matches!(c, '\t' | '\n'))
}

/// The text of a paragraph as its file has it. Letters in a font of signs are read as the signs.
fn text_in_file(p: &Paragraph) -> String {
    let (mut out, mut from) = (String::new(), 0);
    for run in p.runs() {
        let font = &run.format.font;
        let shown = |c: char| match c {
            '!'..='~' if code_page::is_of_signs(font) => code_page::sign_in(font, c as u8).unwrap_or(c),
            _ => c,
        };
        out.extend(p.text()[from..from + run.len].chars().filter(|c| is_in_file(*c)).map(shown));
        from += run.len;
    }
    out
}

/// Has each paragraph of the main text say itself how it is kept with the next one, or only those of which it is not
/// to be seen.
fn say_keeps(doc: &mut Document, only_others: bool) {
    let paragraphs = &mut doc.body.paragraphs;
    for i in 0..paragraphs.len() {
        let together = paragraphs.get(i + 1).is_some_and(|next| next.keep && !next.keep_anew);
        let p = &mut paragraphs[i];
        let seen = [p.keep && together, p.keep];
        let says = if only_others {
            p.keeps_in_word.filter(|says| *says != seen)
        } else {
            p.keeps_in_word.or(Some(seen))
        };
        if says != p.keeps_in_word {
            p.keeps_in_word = says;
        }
    }
}

/// A ruler of the copy is rounded to whole points: this makes it what it was. Behind the last tab stop that is typed
/// Word may have another number of its own.
fn rule(own: &mut ParaFormat, other: &ParaFormat) {
    if is_rounded(own, other) {
        (own.left_margin, own.first_line) = (other.left_margin, other.first_line);
        (own.right_margin, own.line_spacing) = (other.right_margin, other.line_spacing);
        own.tabs.iter_mut().zip(&other.tabs).for_each(|(own, other)| *own = *other);
    }
}

/// Whether a ruler is another one in whole points.
fn is_rounded(own: &ParaFormat, other: &ParaFormat) -> bool {
    fn measures(f: &ParaFormat) -> impl Iterator<Item = (i32, Twips)> {
        let (kind, lines) = match f.line_spacing {
            LineSpacing::Fixed(lines) => (0, lines),
            LineSpacing::Flexible(lines) => (1, lines),
        };
        let all = [(kind, lines), (0, f.left_margin), (0, f.first_line), (0, f.right_margin)];
        all.into_iter().chain(f.tabs.iter().map(|tab| (2 + tab.kind as i32, tab.position)))
    }
    let is_near = |((kind, at), (other, exact)): ((i32, Twips), (i32, Twips))| {
        kind == other && (at.0 - exact.0).abs() < Twips::points(1).0
    };
    measures(own).zip(measures(other)).all(is_near)
}

/// All paragraphs, in all stories, in the order of the document.
fn paragraphs(doc: &mut Document, each: &mut impl FnMut(&mut Paragraph)) {
    let others = doc.headers.iter_mut().chain(&mut doc.footers).chain(&mut doc.footnotes);
    for p in std::iter::once(&mut doc.body).chain(others).flat_map(|story| &mut story.paragraphs) {
        let cells = p.table_before.iter_mut().flat_map(|table| &mut table.cells);
        cells.flat_map(|cell| &mut cell.story.paragraphs).for_each(&mut *each);
        each(p);
    }
}
