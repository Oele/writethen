//! Print Preview (File ▸ Print Preview, ⇧⌘P): where the reduced pages lie in the window
//! (spec/screen.md, V2, V5, V8 and V9).
//!
//! The pages lie on grey in one, two or many at a time, with Facing as spreads: page 1 alone on
//! the right of the first, 2 and 3 on the second. What does not fit is scrolled a row at a time.

use crate::view::Rect;

/// The room for the pages on the lab's screen: 676 by 545 pixels from 9,29.
pub const ROOM: (f64, f64) = (676.0, 545.0);
/// A page's black outline, and the shadow with it along the right and bottom edges.
pub const OUTLINE: f64 = 1.0;
pub const SHADOW: f64 = 3.0;
/// The box with a page's number below its shadow, in the views of more than one row.
pub const LABEL: f64 = 11.0;
/// The most pages, or spreads, across and down in the view of many (V9 p110).
const MOST_PAGES: (usize, usize) = (15, 7);
const MOST_SPREADS: (usize, usize) = (7, 7);
/// How much taller pages must come out to be shown in a row less: 15 pixels did (16 spreads), 12
/// did not (30 pages).
const TALLER: f64 = 14.0;

/// The panel's Views: one page, two side by side, or many (V5); with Facing one spread, two below
/// each other, or many.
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

/// What the preview shows.
#[derive(Clone, Debug, PartialEq)]
pub struct Preview {
    pub pages: Vec<PreviewPage>,
    /// The other halves of the first and the last spread, where there is no page: dashed.
    pub blanks: Vec<Rect>,
    /// The first row shown, how many there are, and how many show at once: the scroll bar.
    pub row: usize,
    pub rows: usize,
    pub visible: usize,
    /// The first page shown.
    pub first: usize,
}

/// How large pages come out in a grid, and where they lie.
#[derive(Clone, Copy, Debug)]
struct Grid {
    columns: usize,
    rows: usize,
    /// A page, or a spread of two with a line between them, without outline and shadow.
    cell: (f64, f64),
    labels: bool,
}

impl Grid {
    /// The largest pages of this shape in `columns` by `rows` in the room.
    fn new(
        room: (f64, f64),
        paper: (f64, f64),
        (columns, rows): (usize, usize),
        facing: bool,
        labels: bool,
    ) -> Self {
        let (across, down) = (columns as f64, rows as f64);
        let widest = ((room.0 - 3.0 - 6.0 * across) / across).floor().max(1.0);
        let tallest = if labels { (room.1 - 2.0 - 19.0 * down) / down } else { room.1 - 8.0 };
        let tallest = tallest.floor().max(1.0);
        let page = if facing { (widest - 1.0) / 2.0 } else { widest };
        let cell = if page * paper.1 / paper.0 <= tallest {
            (widest, (page * paper.1 / paper.0).floor())
        } else {
            let page = tallest * paper.0 / paper.1;
            ((if facing { 2.0 * page + 1.0 } else { page }).floor(), tallest)
        };
        Self { columns, rows, cell: (cell.0.max(1.0), cell.1.max(1.0)), labels }
    }

    /// The top left of the cell at `column`, `row`: as much grey between the cells as around them.
    fn place(&self, room: (f64, f64), column: usize, row: usize) -> (f64, f64) {
        let spread = |room: f64, count: usize, size: f64, up: bool| {
            let left = room - count as f64 * size;
            let gap = (left / (count as f64 + 1.0)).floor().max(0.0);
            let start = (left - (count as f64 - 1.0) * gap) / 2.0;
            (if up { start.ceil() } else { start.floor() }, size + gap)
        };
        let frame = OUTLINE + SHADOW;
        let (x, step) = spread(room.0, self.columns, self.cell.0 + frame, true);
        let (y, fall) = if self.labels {
            spread(room.1, self.rows, self.cell.1 + SHADOW + LABEL, false)
        } else {
            spread(room.1 + 1.0, self.rows, self.cell.1 + frame, true)
        };
        (x + column as f64 * step + OUTLINE, y + row as f64 * fall + OUTLINE)
    }
}

/// The grid for `count` pages, or spreads. The fewest rows that hold them all at the height those
/// rows leave, in as few columns as that takes; but a row less, with narrower pages, if they come
/// out clearly taller for it. This rule was found from the grids of 3 to 110 pages with and
/// without Facing and gives all of them (V5, V8, V9); WriteNow's own may be another. What does not
/// fit in the most rows and columns there are is scrolled.
fn many(room: (f64, f64), paper: (f64, f64), count: usize, facing: bool) -> Grid {
    let count = count.max(1);
    let (across, down) = if facing { MOST_SPREADS } else { MOST_PAGES };
    let grid = |rows: usize| {
        let columns = count.div_ceil(rows).min(across);
        Grid::new(room, paper, (columns, count.div_ceil(columns).min(down)), facing, true)
    };
    let holds = |rows: usize| {
        let page = ((room.1 - 2.0 - 19.0 * rows as f64) / rows as f64).floor() * paper.0 / paper.1;
        let width = (if facing { 2.0 * page + 1.0 } else { page }).floor().max(1.0);
        ((room.0 - 3.0) / (width + 6.0)).floor() as usize * rows
    };
    let rows = (1..down).find(|&rows| holds(rows) >= count).unwrap_or(down);
    let best = grid(rows);
    match (rows > 1).then(|| grid(rows - 1)) {
        Some(fewer) if fewer.cell.1 >= best.cell.1 + TALLER && fewer.rows * fewer.columns >= count => fewer,
        _ => best,
    }
}

/// The spread a page is on, counted from 0: the first page has the first one to itself.
fn spread_of(page: usize) -> usize {
    page.div_ceil(2)
}

/// What a preview of `count` pages on paper of the given size in points shows in `room`: the row
/// that `page` (from 0) is on first, moved on by `turn` rows, as far as there are rows.
///
/// Another view or Facing keeps the page shown first (V8 two, V9 one, turn), so a shell passes
/// `Preview::first` back as `page`.
pub fn layout(
    room: (f64, f64),
    paper: (f64, f64),
    count: usize,
    (view, facing): (PreviewView, bool),
    page: usize,
    turn: isize,
) -> Preview {
    let count = count.max(1);
    let cells = if facing { spread_of(count - 1) + 1 } else { count };
    let grid = match (view, facing) {
        (PreviewView::One, _) => Grid::new(room, paper, (1, 1), facing, false),
        (PreviewView::Two, false) => Grid::new(room, paper, (2, 1), false, false),
        (PreviewView::Two, true) => Grid::new(room, paper, (1, 2), true, true),
        (PreviewView::Many, _) => many(room, paper, cells, facing),
    };
    let rows = cells.div_ceil(grid.columns);
    let page = page.min(count - 1);
    let at = if facing { spread_of(page) } else { page } / grid.columns;
    let row = at.saturating_add_signed(turn).min(rows.saturating_sub(grid.rows));

    let (mut pages, mut blanks) = (Vec::new(), Vec::new());
    let shown = row * grid.columns..((row + grid.rows) * grid.columns).min(cells);
    for (k, cell) in shown.clone().enumerate() {
        let (x, y) = grid.place(room, k % grid.columns, k / grid.columns);
        let (width, height) = grid.cell;
        let mut put = |page: Option<usize>, x: f64, width: f64| {
            let rect = Rect { x, y, width, height };
            let Some(page) = page.filter(|&p| p < count) else { return blanks.push(rect) };
            let label = grid.labels.then(|| {
                let digits = (page + 1).ilog10() + 1;
                let wide = LABEL + 6.0 * f64::from(digits - 1);
                let x = x - OUTLINE + ((width + OUTLINE + SHADOW - wide) / 2.0).ceil();
                Rect { x, y: y + height + SHADOW, width: wide, height: LABEL }
            });
            pages.push(PreviewPage { page, rect, label });
        };
        if facing {
            let left = ((width - 1.0) / 2.0).ceil();
            put((2 * cell).checked_sub(1), x, left);
            put(Some(2 * cell), x + left + 1.0, width - 1.0 - left);
        } else {
            put(Some(cell), x, width);
        }
    }
    let first = pages.first().map_or(0, |p| p.page);
    Preview { pages, blanks, row, rows, visible: grid.rows.min(rows), first }
}

/// The page at full size, as a click with the magnifier shows it: how far it is scrolled down in
/// a room `room` tall so that the point `at` down the page is in the middle, as far as the page
/// goes, with 8 pixels of grey above and below it (V8 hand, V9 zoommid, zoommany).
pub fn zoomed(room: f64, height: f64, at: f64) -> f64 {
    (at + ZOOM_MARGIN - room / 2.0).clamp(0.0, (height + 2.0 * ZOOM_MARGIN - room).max(0.0))
}

/// The grey above and below a page at full size.
pub const ZOOM_MARGIN: f64 = 8.0;

#[cfg(test)]
mod tests {
    use super::*;

    const LETTER: (f64, f64) = (612.0, 792.0);

    fn shown(count: usize, view: PreviewView, facing: bool) -> Preview {
        layout(ROOM, LETTER, count, (view, facing), 0, 0)
    }

    /// First and last pixel across and down, on the lab's screen.
    fn corners(r: &Rect) -> [f64; 4] {
        [r.x + 9.0, r.y + 29.0, r.x + 8.0 + r.width, r.y + 28.0 + r.height]
    }

    fn rects(p: &Preview) -> Vec<[f64; 4]> {
        p.pages.iter().map(|p| corners(&p.rect)).collect()
    }

    /// V2, V5 and V8: the white of each page.
    #[test]
    fn preview_pages() {
        use PreviewView::*;
        assert_eq!(rects(&shown(3, One, false)), [[139.0, 33.0, 552.0, 569.0]]);
        assert_eq!(rects(&shown(3, Two, false)), [[13.0, 88.0, 342.0, 514.0], [349.0, 88.0, 678.0, 514.0]]);
        let many = shown(3, Many, false);
        assert_eq!(
            rects(&many),
            [[13.0, 154.0, 230.0, 435.0], [237.0, 154.0, 454.0, 435.0], [461.0, 154.0, 678.0, 435.0]]
        );
        let labels: Vec<_> = many.pages.iter().map(|p| corners(p.label.as_ref().unwrap())).collect();
        assert_eq!(labels.iter().map(|l| l[0]).collect::<Vec<_>>(), [118.0, 342.0, 566.0]);
        assert_eq!(labels[0], [118.0, 439.0, 128.0, 449.0]);
    }

    /// V5 onepage, facing and V9 one: spreads, the first page alone on the right.
    #[test]
    fn preview_facing() {
        use PreviewView::*;
        let one = shown(12, One, true);
        assert_eq!(rects(&one), [[347.0, 86.0, 679.0, 515.0]]);
        assert_eq!(corners(&one.blanks[0]), [13.0, 86.0, 345.0, 515.0]);
        assert_eq!((one.rows, one.visible), (7, 1));
        let last = layout(ROOM, LETTER, 12, (One, true), 11, 0);
        assert_eq!((rects(&last), last.row), (vec![[13.0, 86.0, 345.0, 515.0]], 6));

        let two = shown(12, Two, true);
        assert_eq!(
            rects(&two),
            [[347.0, 34.0, 540.0, 285.0], [151.0, 304.0, 345.0, 555.0], [347.0, 304.0, 540.0, 555.0]]
        );
        let label = |k: usize| corners(two.pages[k].label.as_ref().unwrap());
        assert_eq!((label(0)[0], label(1)[0]), (440.0, 244.0));
        assert_eq!((two.rows, two.visible), (7, 2));
    }

    /// V8 many, V9 p5 to p110: how many across and down, and the first and last page's place,
    /// within two pixels of WriteNow's, and within four for seven rows of spreads, whose rows lie a
    /// pixel nearer each other than the rule has them.
    #[test]
    fn preview_grids() {
        let near = |got: [f64; 4], want: [f64; 4], (facing, rows): (bool, usize), what: &str| {
            assert!(
                got.iter()
                    .zip(want)
                    .all(|(g, w)| (g - w).abs() <= if facing && rows == 7 { 4.0 } else { 2.0 }),
                "{what}: {got:?}, not {want:?}"
            );
        };
        let grid = |count, facing, columns: usize, rows, first, last| {
            let p = shown(count, PreviewView::Many, facing);
            let what = format!("{count} pages, facing {facing}");
            assert_eq!(p.visible, rows, "{what}");
            let cells = if facing { spread_of(count - 1) + 1 } else { count };
            assert_eq!(p.rows, cells.div_ceil(columns), "{what}");
            let all = rects(&p);
            near(all[0], first, (facing, rows), &what);
            near(*all.last().unwrap(), last, (facing, rows), &what);
        };
        grid(5, false, 3, 2, [31.0, 34.0, 224.0, 285.0], [249.0, 304.0, 442.0, 555.0]);
        grid(7, false, 4, 2, [13.0, 62.0, 174.0, 270.0], [349.0, 318.0, 510.0, 526.0]);
        grid(12, false, 4, 3, [42.0, 34.0, 166.0, 195.0], [525.0, 394.0, 649.0, 555.0]);
        grid(20, false, 5, 4, [46.0, 36.0, 134.0, 151.0], [558.0, 438.0, 646.0, 553.0]);
        grid(30, false, 6, 5, [47.0, 34.0, 114.0, 122.0], [577.0, 466.0, 644.0, 554.0]);
        grid(50, false, 9, 6, [27.0, 34.0, 80.0, 104.0], [319.0, 484.0, 372.0, 554.0]);
        grid(60, false, 10, 6, [22.0, 34.0, 75.0, 104.0], [616.0, 484.0, 669.0, 554.0]);
        grid(110, false, 15, 7, [19.0, 42.0, 56.0, 90.0], [635.0, 498.0, 672.0, 546.0]);
        grid(5, true, 2, 2, [179.0, 60.0, 342.0, 271.0], [179.0, 318.0, 342.0, 529.0]);
        grid(7, true, 2, 2, [179.0, 60.0, 342.0, 271.0], [515.0, 318.0, 678.0, 529.0]);
        grid(12, true, 3, 3, [123.0, 51.0, 230.0, 190.0], [13.0, 399.0, 121.0, 538.0]);
        grid(20, true, 3, 4, [132.0, 36.0, 220.0, 151.0], [256.0, 438.0, 345.0, 553.0]);
        grid(30, true, 4, 4, [95.0, 45.0, 174.0, 148.0], [517.0, 441.0, 597.0, 544.0]);
        grid(50, true, 5, 6, [85.0, 34.0, 138.0, 104.0], [29.0, 484.0, 83.0, 554.0]);
        grid(60, true, 5, 7, [91.0, 38.0, 134.0, 95.0], [45.0, 494.0, 89.0, 551.0]);
        grid(110, true, 7, 7, [59.0, 38.0, 102.0, 94.0], [635.0, 494.0, 678.0, 550.0]);
    }

    /// V8 scroll, two and keys, V9 turn, end2 and at3: which pages show.
    #[test]
    fn preview_rows() {
        use PreviewView::*;
        let pages = |view, facing, page, turn| {
            let p = layout(ROOM, LETTER, 12, (view, facing), page, turn);
            assert_eq!(p.first, p.pages[0].page);
            p.pages.iter().map(|p| p.page + 1).collect::<Vec<_>>()
        };
        assert_eq!(pages(One, false, 0, 1), [2]);
        assert_eq!(pages(One, false, 0, isize::MAX), [12]);
        assert_eq!(pages(One, false, 3, isize::MIN), [1]);
        assert_eq!(pages(Two, false, 0, 1), [3, 4]);
        assert_eq!(pages(Two, false, 2, 1), [5, 6]);
        // From pages 5 and 6 to spreads: the one page 5 is on, and the next.
        assert_eq!(pages(Two, true, 4, 0), [4, 5, 6, 7]);
        assert_eq!(pages(Two, true, 3, 1), [6, 7, 8, 9]);
        assert_eq!(pages(Two, true, 0, isize::MAX), [10, 11, 12]);
        assert_eq!(pages(Two, false, 1, 0), [1, 2]);
        assert_eq!(pages(One, true, 0, 1), [2, 3]);
        assert_eq!(pages(Many, false, 10, 0), (1..=12).collect::<Vec<_>>());
    }

    /// V8 hand-1, V9 zoommid, zoommany and zoomkeys: the page's top on the lab's screen.
    #[test]
    fn preview_zoomed() {
        let top = |click: f64, page: (f64, f64)| {
            let at = (click - page.0) * 792.0 / page.1;
            (29.0 + ZOOM_MARGIN + OUTLINE - zoomed(ROOM.1, 792.0, at)).round()
        };
        for (click, page, want) in [
            (100.0, (33.0, 537.0), 38.0),
            (250.0, (33.0, 537.0), -17.0),
            (330.0, (33.0, 537.0), -135.0),
            (400.0, (33.0, 537.0), -225.0),
            (300.0, (214.0, 162.0), -117.0),
        ] {
            assert!((top(click, page) - want).abs() <= 1.0, "{click}: {} not {want}", top(click, page));
        }
    }
}
