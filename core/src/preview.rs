//! Print Preview (File ▸ Print Preview, ⇧⌘P): where the reduced pages lie in the window, left
//! of the panel (spec/screen.md, V2 and V5).
//!
//! The pages lie in an area 692 pixels wide from the screen's left edge and 563 tall from
//! y 20, with 13 pixels to spare on every side and 6 between pages. They are reduced as
//! much as the tighter of height and width needs, rounded down to whole pixels, and centred.
//! In the view of many pages each has its number in a small box below it.

use crate::view::Rect;

/// The preview's area on the lab's screen, the room kept free around the pages, and between
/// them (V5).
pub const AREA: Rect = Rect { x: 0.0, y: 20.0, width: 692.0, height: 563.0 };
pub const MARGIN: f64 = 13.0;
pub const GAP: f64 = 6.0;
/// The shadow along a page's right and bottom edges, and the box with its number below it in
/// the view of many pages.
pub const SHADOW: f64 = 3.0;
pub const LABEL: f64 = 11.0;

/// The panel's Views: one page, two side by side, or many (V5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewView {
    One,
    Two,
    Many,
}

/// A page in the preview: its index, where it lies, and its number's box, if any.
#[derive(Clone, Debug, PartialEq)]
pub struct PreviewPage {
    pub page: usize,
    pub rect: Rect,
    pub label: Option<Rect>,
}

/// The pages a preview shows from page `first` (counted from 0) of `count`, on paper of the
/// given size in points. Many shows all the pages in one row (V5 had three; more untested).
pub fn layout(paper: (f64, f64), count: usize, first: usize, view: PreviewView) -> Vec<PreviewPage> {
    let (width, height) = paper;
    let pages: Vec<usize> = match view {
        PreviewView::One => vec![first],
        PreviewView::Two => (first..first + 2).collect(),
        PreviewView::Many => (0..count).collect(),
    };
    let pages: Vec<usize> = pages.into_iter().filter(|&p| p < count.max(1)).collect();
    let n = pages.len().max(1) as f64;
    let below = if view == PreviewView::Many { SHADOW + LABEL } else { 0.0 };
    let tall = AREA.height - 2.0 * MARGIN - below;
    let wide = ((AREA.width - 2.0 * MARGIN - GAP * (n - 1.0)) / n).floor();
    let (w, h) = if tall / height <= wide / width {
        ((width * tall / height).floor(), tall)
    } else {
        (wide, (height * wide / width).floor())
    };
    let row = n * w + (n - 1.0) * GAP;
    let left = AREA.x + ((AREA.width - row) / 2.0).floor();
    let top = AREA.y + ((AREA.height - h - below) / 2.0 + 0.5).floor();
    pages
        .iter()
        .enumerate()
        .map(|(k, &page)| {
            let x = left + k as f64 * (w + GAP);
            let label = (view == PreviewView::Many).then(|| Rect {
                x: x + ((w - LABEL) / 2.0).floor(),
                y: top + h + SHADOW,
                width: LABEL,
                height: LABEL,
            });
            PreviewPage { page, rect: Rect { x, y: top, width: w, height: h }, label }
        })
        .collect()
}

/// The page at full size, as a click with the magnifier shows it: centred across, its top at
/// screen y 38 (V5).
pub fn full_size(paper: (f64, f64)) -> Rect {
    Rect { x: AREA.x + ((AREA.width - paper.0) / 2.0).floor(), y: 38.0, width: paper.0, height: paper.1 }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rects(view: PreviewView) -> Vec<(f64, f64, f64, f64)> {
        layout((612.0, 792.0), 3, 0, view)
            .iter()
            .map(|p| (p.rect.x, p.rect.y, p.rect.x + p.rect.width - 1.0, p.rect.y + p.rect.height - 1.0))
            .collect()
    }

    /// V2 and V5: the white of each page, first and last pixel across and down.
    #[test]
    fn preview_pages() {
        assert_eq!(rects(PreviewView::One), [(139.0, 33.0, 552.0, 569.0)]);
        assert_eq!(rects(PreviewView::Two), [(13.0, 88.0, 342.0, 514.0), (349.0, 88.0, 678.0, 514.0)]);
        assert_eq!(
            rects(PreviewView::Many),
            [(13.0, 154.0, 230.0, 435.0), (237.0, 154.0, 454.0, 435.0), (461.0, 154.0, 678.0, 435.0)]
        );
        let label = layout((612.0, 792.0), 3, 0, PreviewView::Many)[0].label.unwrap();
        assert_eq!((label.y, label.height), (439.0, 11.0));
        assert_eq!(full_size((612.0, 792.0)).x, 40.0);
    }
}
