//! Strange documents, as a damaged file or a careless program can hold them, and a session that uses all of
//! one: for the tests, and for the example `wndamage`, which has this file too.

use super::document::{Document, Story};
use super::format::{LineSpacing, ParaFormat, Room, Tab, TabKind};
use super::layout::ScreenMetrics;
use super::session::{Session, StyleCommand, ViewKind};
use super::units::Twips;
use super::{docx, docx_read, macwrite, preview, print, rtf, rtf_read, whole, wn_write, wn2};

/// Gives some number below another.
pub type Below<'a> = &'a mut dyn FnMut(usize) -> usize;

/// Files with what they are of.
type Files = Vec<(&'static str, Vec<u8>)>;

/// Lengths that a ruler, a table or a paper has never, in twips.
const LENGTHS: [i32; 11] = [0, 0, 1, 19, 20, -1, -20, 1440, 20 * 700, 20 * 32_000, -20 * 32_000];

fn length(below: Below) -> Twips {
    Twips(LENGTHS[below(LENGTHS.len())])
}

/// The stories of a document, but for those of the cells.
fn stories(doc: &mut Document) -> Vec<&mut Story> {
    let bands = doc.headers.iter_mut().chain(&mut doc.footers).chain(&mut doc.footnotes);
    bands.chain([&mut doc.body]).collect()
}

fn strange_ruler(ruler: &mut ParaFormat, below: Below) {
    match below(6) {
        0 => ruler.left_margin = length(below),
        1 => ruler.right_margin = length(below),
        2 => (ruler.left_margin, ruler.first_line) = (length(below), length(below)),
        // Tab stops at the same place, and at places where there is no text.
        3 => {
            let position = length(below);
            let kinds = [TabKind::Left, TabKind::Center, TabKind::Right, TabKind::Decimal, TabKind::Right];
            ruler.tabs = kinds.map(|kind| Tab { position, kind }).to_vec();
        }
        4 => ruler.room = Room { above: length(below), below: length(below), none_between: below(3) == 0 },
        _ => {
            let height = length(below);
            ruler.line_spacing = match below(2) {
                0 => LineSpacing::Fixed(height),
                _ => LineSpacing::Flexible(height),
            };
        }
    }
}

/// Puts something in a document that no document should have. Gives what it was.
fn make_strange(doc: &mut Document, below: Below) -> &'static str {
    match below(7) {
        // Styles based on each other in rings, on themselves and on none that is there, and next ones too.
        0 | 1 => {
            let last = doc.styles.0.len();
            for style in doc.styles.0.iter_mut().flatten() {
                (style.based_on, style.next) = (below(last + 2) as u8, below(last + 2) as u8);
            }
            "rings of styles"
        }
        2 => {
            let mut some = |story: &mut Story| {
                for ruler in story.rulers_mut() {
                    if below(3) == 0 {
                        strange_ruler(ruler, below);
                    }
                }
            };
            for story in stories(doc) {
                some(story);
                let tables = story.paragraphs.iter_mut().filter_map(|p| p.table_before.as_deref_mut());
                tables.flat_map(|t| &mut t.cells).for_each(|cell| some(&mut cell.story));
            }
            for ruler in doc.styles.0.iter_mut().flatten().filter_map(|s| s.para.as_mut()) {
                strange_ruler(ruler, below);
            }
            "rulers"
        }
        3 => {
            let points = [0, 0, 1, -1, 30, 700, i16::MAX, i16::MIN];
            for table in doc.body.paragraphs.iter_mut().filter_map(|p| p.table_before.as_deref_mut()) {
                // No width or height at all, or only of some cells.
                let (all, of) = (below(3) == 0, points[below(points.len())]);
                let upright = below(2) == 0;
                for rect in table.cells.iter_mut().map(|c| &mut c.rect).chain([&mut table.rect]) {
                    let (from, to) =
                        if upright { (rect.top, &mut rect.bottom) } else { (rect.left, &mut rect.right) };
                    match below(4) {
                        _ if all => *to = from,
                        0 => *to = of,
                        _ => {}
                    }
                }
            }
            "tables"
        }
        4 => {
            let paper = &mut doc.paper;
            match below(5) {
                0 => (paper.header, paper.footer) = (length(below), length(below)),
                // No room between header and footer.
                1 => {
                    (paper.header, paper.footer) = (paper.height, paper.height);
                    paper.fixed_bands = below(2) == 0;
                }
                2 => (paper.width, paper.height) = (length(below), length(below)),
                3 => (paper.wrap, paper.binding) = (length(below), [length(below), length(below)]),
                _ => {
                    let few = [0, 1, 255];
                    paper.columns = few[below(3)] as u8;
                    (paper.scale, paper.ruler) = (few[below(3)], few[below(3)]);
                }
            }
            "paper"
        }
        // Markers and references without a story of theirs.
        5 => {
            for list in [&mut doc.headers, &mut doc.footers, &mut doc.footnotes] {
                list.truncate(below(2));
            }
            "missing notes and headers"
        }
        // Notes and headers that are higher than a page.
        _ => {
            let more = 1 + below(40);
            for story in doc.footnotes.iter_mut().chain(doc.headers.iter_mut().skip(1)) {
                let last = story.paragraphs.last().expect("a paragraph").clone();
                for i in 0..more {
                    let mut p = last.clone();
                    p.end_with_mark();
                    story.paragraphs.insert(i, p);
                }
            }
            "long notes and headers"
        }
    }
}

/// What was put in a document that no document should have, and the files that say so.
pub fn strange_files(mut doc: Document, metrics: &ScreenMetrics, below: Below) -> (&'static str, Files) {
    let what = make_strange(&mut doc, below);
    // No reader lets such a table through, so that only WriteNow's own format can have it.
    if what == "tables" {
        return (what, vec![("WriteNow 4", wn_write::write(&doc, metrics))]);
    }
    (what, files(&doc, metrics))
}

/// Opens a document and does what a user can do with it: its styles, its views, its pages, and saving.
pub fn use_all(doc: Document, metrics: &ScreenMetrics, below: Below) {
    let mut s = Session::open(doc, metrics);
    let _ = (s.view(), s.window_view());
    use_styles(&mut s, below);
    for kind in [ViewKind::HeaderFooter, ViewKind::Footnotes, ViewKind::Document] {
        s.show(kind);
        for key in [
            "super+Down",
            "alt+Down",
            "Tab",
            "Return",
            "alt+Up",
            "super+Up",
            "Down",
            "alt+Right",
            "shift+super+Down",
        ] {
            let _ = s.key(key);
        }
        s.click_view(below(620) as f64, below(900) as f64, 1 + below(3) as u8);
        s.release();
        let _ = (s.view(), s.window_view());
    }
    for key in ["alt+a", "alt+c", "Right", "alt+v", "alt+z"] {
        let _ = s.key(key);
    }
    let _ = (s.clipboard(), s.clipboard_rtf(&|_| None), s.clipboard_text());
    let doc = s.document();
    let pages = print::print(&doc, metrics);
    for view in [preview::PreviewView::One, preview::PreviewView::Many] {
        let paper = (doc.paper.width.as_points(), doc.paper.height.as_points());
        let _ = preview::layout((600.0, 400.0), paper, pages.len(), (view, below(2) == 0), 0, 0);
    }
    let _ = whole::missing(&doc, metrics);
    let _ = files(&doc, metrics);
}

/// The styles in their dialogs, each with another base, next style and name if it can have them, and gone.
fn use_styles(s: &mut Session<&ScreenMetrics>, below: Below) {
    let sheet = s.styles();
    let paragraph = |n: &u8| sheet.get(*n).is_some_and(|s| s.para.is_some());
    let numbers: Vec<u8> = sheet.numbers().collect();
    // Each is in the menu once, however they are based on each other.
    let mut listed: Vec<u8> = s.paragraph_styles_menu().iter().map(|row| row.0).collect();
    listed.sort_unstable();
    let there: Vec<u8> = numbers.iter().copied().filter(paragraph).collect();
    assert_eq!(listed, there, "the paragraph styles in the menu");
    let _ = (s.character_styles_menu(), s.style_bar());
    // A damaged file can have none at all.
    if numbers.is_empty() {
        return;
    }
    for k in 0..6 {
        let number = numbers[below(numbers.len())];
        s.open_style(number);
        let bases = s.bases_offered();
        s.choose_base(bases.get(below(bases.len() + 1)).copied().unwrap_or(0));
        s.choose_next(numbers[below(numbers.len())]);
        s.name_style(&format!("Name {k}"));
        // What a style based on another sets itself, and the change that those based on it follow.
        (0..11).filter(|_| below(2) == 0).for_each(|affects| s.toggle_affects(affects));
        s.style(StyleCommand::Bold);
        s.size(9 + below(9) as u16);
        let _ = s.style_definition();
        let _ = s.key("Return");
        s.apply_paragraph_style(number);
        s.add_to_style();
        match below(3) {
            0 => s.undo(),
            1 => {
                s.edit_delete_style();
                s.select_listed_style(number);
                s.delete_listed_style();
                s.cancel_style_list();
            }
            _ => {}
        }
    }
    let sheet = s.styles().clone();
    let mut other = Session::new(s.metrics());
    other.import_styles(&sheet);
    s.import_styles(&other.styles().clone());
}

/// A document as the files that can be made of it.
fn files(doc: &Document, metrics: &ScreenMetrics) -> Files {
    let old = wn2::write(doc).map(|file| ("WriteNow 2", file));
    let macwrite = macwrite::write(doc, metrics).ok().map(|copy| ("MacWrite", copy.bytes));
    let rtf = rtf::to_rtf(doc, metrics).into_bytes();
    let docx = docx::to_docx(doc, metrics, None);
    let new = [("WriteNow 4", wn_write::write(doc, metrics)), ("RTF", rtf), ("Word", docx)];
    new.into_iter().chain(old).chain(macwrite).collect()
}

/// Reads any of these.
pub fn read(file: &[u8], metrics: &ScreenMetrics) -> Option<Document> {
    if rtf_read::is_rtf(file) {
        return rtf_read::read(file, &[], metrics);
    }
    if let Ok(opened) = docx_read::read(file, &[], metrics) {
        return Some(opened.document);
    }
    macwrite::read(file, metrics).or_else(|| wn2::read_any(file).ok())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::watch::Watch;

    /// What a file says is read so that it can be shown, changed, printed and saved, and nothing of that
    /// goes on for ever: not with styles in rings, tables without height, tab stops on top of each other,
    /// lines of no height, notes longer than a page or headers that leave no room.
    #[test]
    fn strange_documents() {
        let watch = Watch::of_test();
        let metrics = ScreenMetrics::default();
        for seed in 1..=150u64 {
            let mut numbers = crate::rtf_read::tests::Numbers(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
            watch.on(format!("document {seed}"));
            let (what, made) = strange_files(numbers.document(), &metrics, &mut |n| numbers.below(n));
            for (kind, file) in made {
                watch.on(format!("document {seed} with {what} as {kind}"));
                let doc = read(&file, &metrics).expect("a document");
                use_all(doc, &metrics, &mut |n| numbers.below(n));
            }
        }
    }
}
