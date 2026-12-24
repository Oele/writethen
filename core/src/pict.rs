//! Draws QuickDraw pictures (PICT, versions 1 and 2) for shells: no system draws them any more. The
//! format is Apple's, published in Inside Macintosh: Imaging With QuickDraw, appendix A, and for
//! QuickTime's images in Inside Macintosh: QuickTime.
//!
//! Lines, rectangles, rounded rectangles, ovals, arcs, polygons and regions, with patterns and colours,
//! bitmaps and pixel maps in every depth, packed or not, and JPEG photographs become pixels, one per
//! point; a photograph with more than that keeps its own (see [`layers`]). Text ([`text`]) stays text, which the shell draws in its own fonts; see [`layers`]. Of
//! QuickTime's other codecs a picture shows what its maker put in for a Mac without QuickTime, a line
//! that says what is missing. A picture that breaks off shows what came before.

use crate::layout::Metrics;

mod jpeg;
mod layers;
mod quicktime;
mod text;

use layers::Pile;
pub use layers::{Layer, Picture, Text};

/// A drawn picture: red, green, blue and alpha for each pixel, row by row; alpha is 0 where
/// nothing was drawn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
}

/// Larger pictures are not drawn: a damaged file may claim any size.
const MOST_PIXELS: usize = 1 << 24;

/// How much any picture may do, in pixels looked at or so, before it is taken to break off: each
/// operation of a damaged one could go over all its pixels. A large one may go over them 64 times.
const LEAST_WORK: usize = 1 << 28;

/// Nothing is drawn farther from the picture's origin than this.
const FAR: i32 = 1 << 20;

type Color = [u8; 3];
const BLACK: Color = [0; 3];
const WHITE: Color = [255; 3];

/// A rectangle as QuickDraw keeps it: from `left`, `top` up to, not including, `right`, `bottom`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Rect {
    top: i32,
    left: i32,
    bottom: i32,
    right: i32,
}

impl Rect {
    fn width(self) -> i32 {
        self.right - self.left
    }
    fn height(self) -> i32 {
        self.bottom - self.top
    }
    fn contains(self, x: i32, y: i32) -> bool {
        (self.left..self.right).contains(&x) && (self.top..self.bottom).contains(&y)
    }
    fn inset(self, dx: i32, dy: i32) -> Rect {
        Rect { top: self.top + dy, left: self.left + dx, bottom: self.bottom - dy, right: self.right - dx }
    }
    fn moved(self, dx: i32, dy: i32) -> Rect {
        Rect { top: self.top + dy, left: self.left + dx, bottom: self.bottom + dy, right: self.right + dx }
    }
    fn within(self, other: Rect) -> Rect {
        Rect {
            top: self.top.max(other.top),
            left: self.left.max(other.left),
            bottom: self.bottom.min(other.bottom),
            right: self.right.min(other.right),
        }
    }
    /// The smallest that holds both.
    fn with(self, other: Rect) -> Rect {
        Rect {
            top: self.top.min(other.top),
            left: self.left.min(other.left),
            bottom: self.bottom.max(other.bottom),
            right: self.right.max(other.right),
        }
    }
    fn is_empty(self) -> bool {
        self.width() <= 0 || self.height() <= 0
    }
    fn meets(self, other: Rect) -> bool {
        !self.within(other).is_empty()
    }
    fn area(self) -> usize {
        if self.is_empty() { 0 } else { self.width() as usize * self.height() as usize }
    }
}

struct Reader<'a> {
    data: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let bytes = self.data.get(self.at..self.at.checked_add(n)?)?;
        self.at += n;
        Some(bytes)
    }
    fn u8(&mut self) -> Option<u8> {
        self.take(1).map(|b| b[0])
    }
    fn u16(&mut self) -> Option<u16> {
        self.take(2).map(|b| u16::from_be_bytes([b[0], b[1]]))
    }
    fn u32(&mut self) -> Option<u32> {
        self.take(4).map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
    }
    fn i8(&mut self) -> Option<i32> {
        self.u8().map(|b| i32::from(b as i8))
    }
    fn i16(&mut self) -> Option<i32> {
        self.u16().map(|n| i32::from(n as i16))
    }
    fn rect(&mut self) -> Option<Rect> {
        Some(Rect { top: self.i16()?, left: self.i16()?, bottom: self.i16()?, right: self.i16()? })
    }
    /// A point, vertical first as the Mac keeps it: returned as x, y.
    fn point(&mut self) -> Option<(i32, i32)> {
        let y = self.i16()?;
        Some((self.i16()?, y))
    }
    fn color(&mut self) -> Option<Color> {
        Some([self.u16()?, self.u16()?, self.u16()?].map(|c| (c >> 8) as u8))
    }
    fn pattern(&mut self) -> Option<Pattern> {
        Some(Pattern::Bits(self.take(8)?.try_into().ok()?))
    }
    /// A region or polygon: its size, which counts itself, and its data.
    fn sized(&mut self) -> Option<Reader<'a>> {
        let size = usize::from(self.u16()?);
        Some(Reader { data: self.take(size.max(2) - 2)?, at: 0 })
    }
}

/// An 8 by 8 pattern: in the pen's two colours, or in its own.
#[derive(Clone, Debug, PartialEq)]
enum Pattern {
    Bits([u8; 8]),
    Color(Color),
}

const SOLID: Pattern = Pattern::Bits([0xff; 8]);
const EMPTY: Pattern = Pattern::Bits([0; 8]);

/// What a region covers: its rectangle, or in that from each of `rows` on the columns where it begins and
/// ends by turns.
struct Region {
    bounds: Rect,
    rows: Vec<(i32, Vec<i32>)>,
}

/// The most columns in a region's rows: more are in no region a picture can hold, unless it is damaged.
const MOST_COLUMNS: usize = 1 << 20;

impl Region {
    /// A region has the columns that change from one row to the next.
    fn read(r: &mut Reader) -> Option<Region> {
        let mut r = r.sized()?;
        let bounds = r.rect()?;
        let mut rows: Vec<(i32, Vec<i32>)> = Vec::new();
        let mut columns = 0;
        while let Some(y) = r.i16().filter(|&y| y != 0x7fff && columns < MOST_COLUMNS) {
            let mut row = rows.last().map_or(Vec::new(), |(_, row)| row.clone());
            row.extend(std::iter::from_fn(|| r.i16().filter(|&x| x != 0x7fff)));
            row.sort_unstable();
            columns += row.len() + 1;
            rows.push((y, without_pairs(&row)));
        }
        Some(Region { bounds, rows })
    }

    /// A polygon, in the rows that `shown` has.
    fn polygon(points: &[(i32, i32)], shown: Rect) -> Region {
        let of = |(x, y): (i32, i32)| Rect { top: y, left: x, bottom: y, right: x };
        let bounds = points.iter().copied().map(of).reduce(Rect::with).unwrap_or_default();
        let mut rows = vec![(i32::MIN, Vec::new())];
        let mut columns = 0;
        for y in bounds.top.max(shown.top)..bounds.bottom.min(shown.bottom) {
            // Where the middle of a pixel comes to be inside or outside.
            let middle = f64::from(y) + 0.5;
            let crossing = |i: usize| {
                let ((x1, y1), (x2, y2)) = (points[i], points[(i + 1) % points.len()]);
                let (x1, y1, x2, y2) = (f64::from(x1), f64::from(y1), f64::from(x2), f64::from(y2));
                let crosses = (y1 > middle) != (y2 > middle);
                crosses.then(|| ((x2 - x1) * (middle - y1) / (y2 - y1) + x1 - 0.5).ceil() as i32)
            };
            let mut row: Vec<i32> = (0..points.len()).filter_map(crossing).collect();
            row.sort_unstable();
            columns += row.len() + 1;
            if columns > MOST_COLUMNS {
                break;
            }
            rows.push((y, without_pairs(&row)));
        }
        Region { bounds, rows }
    }

    fn contains(&self, x: i32, y: i32) -> bool {
        if !self.bounds.contains(x, y) || self.rows.is_empty() {
            return self.bounds.contains(x, y);
        }
        let row = self.rows.partition_point(|(from, _)| *from <= y);
        row > 0 && self.rows[row - 1].1.partition_point(|&at| at <= x) % 2 == 1
    }
}

/// Of sorted columns those that are there an odd number of times: at the others nothing changes.
fn without_pairs(row: &[i32]) -> Vec<i32> {
    row.chunk_by(|a, b| a == b).filter(|same| same.len() % 2 == 1).map(|same| same[0]).collect()
}

#[derive(Clone, Copy, PartialEq)]
enum Verb {
    Frame,
    Paint,
    Erase,
    Invert,
    Fill,
}

impl Verb {
    fn of(code: u16) -> Option<Verb> {
        [Verb::Frame, Verb::Paint, Verb::Erase, Verb::Invert, Verb::Fill].get(usize::from(code & 7)).copied()
    }
}

struct Drawing<'a> {
    pile: Pile,
    /// What measures the text; without it text is left out.
    metrics: Option<&'a dyn Metrics>,
    /// The picture's frame: pixel 0, 0 of the image is its top left corner.
    frame: Rect,
    origin: (i32, i32),
    clip: Option<Region>,
    pen: (i32, i32),
    pen_size: (i32, i32),
    pen_mode: u16,
    pen_pattern: Pattern,
    fill_pattern: Pattern,
    back_pattern: Pattern,
    fore: Color,
    back: Color,
    oval: (i32, i32),
    rects: [Rect; 4],
    polygon: Vec<(i32, i32)>,
    region: Option<Region>,
    text: text::State,
    /// Where QuickTime's image went that the last operation drew.
    photograph: Option<Rect>,
    /// How much work it has done, and may do.
    work: usize,
    most_work: usize,
}

impl Drawing<'_> {
    /// The pixel of the image at a point of the picture, if it is one that can be drawn on.
    fn pixel(&self, x: i32, y: i32) -> Option<(usize, usize)> {
        if self.clip.as_ref().is_some_and(|c| !c.contains(x, y)) {
            return None;
        }
        let (x, y) = (x - self.frame.left - self.origin.0, y - self.frame.top - self.origin.1);
        let (x, y) = (usize::try_from(x).ok()?, usize::try_from(y).ok()?);
        (x < self.pile.image.width && y < self.pile.image.height).then_some((x, y))
    }

    fn put(&mut self, x: i32, y: i32, color: Color) {
        if let Some((x, y)) = self.pixel(x, y) {
            self.pile.put(x, y, color);
        }
    }

    fn invert(&mut self, x: i32, y: i32) {
        if let Some((x, y)) = self.pixel(x, y) {
            self.pile.invert(x, y);
        }
    }

    /// What of the picture can be drawn on, or a rectangle that holds it.
    fn shown(&self) -> Rect {
        let frame = self.frame.moved(self.origin.0, self.origin.1);
        self.clip.as_ref().map_or(frame, |clip| frame.within(clip.bounds))
    }

    /// The same rectangle in the image's pixels.
    fn in_image(&self, r: Rect) -> Rect {
        r.moved(-self.frame.left - self.origin.0, -self.frame.top - self.origin.1)
    }

    /// Whether the picture may do this much more.
    fn may(&mut self, work: usize) -> bool {
        self.work = self.work.saturating_add(work);
        self.work <= self.most_work
    }

    /// Something is to be drawn in `bounds`, though not in `hole`: gives as much of it as shows, if there
    /// is any.
    fn begin(&mut self, bounds: Rect, hole: Option<Rect>) -> Option<Rect> {
        let shown = bounds.within(self.shown());
        if shown.is_empty() {
            return None;
        }
        self.pile.over(self.in_image(shown), hole.map(|r| self.in_image(r)));
        Some(shown)
    }

    /// Copies an image that has more pixels than points as it is, so that it stays as sharp as it was: that
    /// is for programs and printers of today. Only where nothing of it is hidden, and in a picture in layers:
    /// `size` is the whole image's, `source` what is copied of it. False if it is to be drawn point by point.
    fn sharp(
        &mut self,
        (source, target): (Rect, Rect),
        size: (usize, usize),
        color_at: impl Fn(usize, usize) -> Option<Color>,
    ) -> bool {
        let whole = Rect { top: 0, left: 0, bottom: size.1 as i32, right: size.0 as i32 };
        let shown = self.shown();
        let all = |clip: &Region| clip.rows.is_empty();
        if self.metrics.is_none()
            || source.is_empty()
            || target.is_empty()
            || source.within(whole) != source
            || target.within(shown) != target
            || !self.clip.as_ref().is_none_or(all)
            || source.width() < target.width()
            || source.height() < target.height()
            || source.area() == target.area()
            || !self.may(source.area())
        {
            return false;
        }
        let (width, height) = (source.width() as usize, source.height() as usize);
        let mut rgba = Vec::with_capacity(4 * width * height);
        for y in source.top..source.bottom {
            for x in source.left..source.right {
                let Some([r, g, b]) = color_at(x as usize, y as usize) else { return false };
                rgba.extend([r, g, b, 255]);
            }
        }
        self.pile.photograph(self.in_image(target), Image { width, height, rgba })
    }

    /// One source pixel, black (`on`) or white, in a transfer mode (`srcCopy` 0, `srcOr` 1,
    /// `srcXor` 2, `srcBic` 3, the inverted ones 4 to 7, the pattern modes 8 above).
    fn mix(&mut self, x: i32, y: i32, on: bool, mode: u16) {
        let on = on != (mode & 4 != 0);
        match (mode & 3, on) {
            (0, _) => self.put(x, y, if on { self.fore } else { self.back }),
            (1, true) => self.put(x, y, self.fore),
            (2, true) => self.invert(x, y),
            (3, true) => self.put(x, y, self.back),
            _ => {}
        }
    }

    fn stamp(&mut self, x: i32, y: i32, pattern: &Pattern, mode: u16) {
        match pattern {
            Pattern::Color(c) => self.put(x, y, *c),
            Pattern::Bits(rows) => {
                let row = rows[y.rem_euclid(8) as usize];
                self.mix(x, y, row & 0x80 >> x.rem_euclid(8) != 0, mode);
            }
        }
    }

    /// Does `verb` to the pixels `inside` holds for, within `bounds`; a frame goes along the
    /// inside of the shape, as wide as the pen: the pixels that are not in `core`. `hole` is a rectangle
    /// that is all in that.
    fn shape(
        &mut self,
        verb: Verb,
        bounds: Rect,
        inside: impl Fn(i32, i32) -> bool,
        core: impl Fn(i32, i32) -> bool,
        hole: Option<Rect>,
    ) {
        let hole = hole.filter(|r| verb == Verb::Frame && !r.is_empty());
        let Some(shown) = self.begin(bounds, hole) else { return };
        let hole = hole.map_or(Rect::default(), |r| r.within(shown));
        if !self.may(shown.area() - hole.area()) {
            return;
        }
        let (pattern, mode) = match verb {
            Verb::Frame | Verb::Paint => (self.pen_pattern.clone(), self.pen_mode),
            Verb::Fill => (self.fill_pattern.clone(), 8),
            Verb::Erase => (self.back_pattern.clone(), 8),
            Verb::Invert => (SOLID, 10),
        };
        for y in shown.top..shown.bottom {
            let parts = match (hole.top..hole.bottom).contains(&y) {
                true => [shown.left..hole.left, hole.right..shown.right],
                false => [shown.left..shown.right, 0..0],
            };
            for x in parts.into_iter().flatten() {
                if inside(x, y) && !(verb == Verb::Frame && core(x, y)) {
                    self.stamp(x, y, &pattern, mode);
                }
            }
        }
    }

    /// A shape with a rectangle: 0x30 a rectangle, 0x40 a rounded one, 0x50 an oval.
    fn in_rect(&mut self, family: u16, verb: Verb, r: Rect) {
        let (w, h) = self.pen_size;
        let core = r.inset(w, h);
        let corner = |r: Rect, (w, h): (i32, i32)| match family {
            0x30 => (0, 0),
            0x40 => (w.min(r.width()), h.min(r.height())),
            _ => (r.width(), r.height()),
        };
        let (outer, inner) = (corner(r, self.oval), corner(core, (self.oval.0 - 2 * w, self.oval.1 - 2 * h)));
        let hole = (family == 0x30).then_some(core);
        self.shape(verb, r, |x, y| in_round(r, outer, x, y), |x, y| in_round(core, inner, x, y), hole);
    }

    fn arc(&mut self, verb: Verb, r: Rect, start: i32, angle: i32) {
        // Clockwise from twelve o'clock, on a circle stretched to the rectangle.
        let (from, sweep) = if angle < 0 { (start + angle, -angle) } else { (start, angle) };
        let (cx, cy) = (f64::from(r.left + r.right) / 2.0, f64::from(r.top + r.bottom) / 2.0);
        let (rx, ry) = (f64::from(r.width().max(1)) / 2.0, f64::from(r.height().max(1)) / 2.0);
        let in_wedge = |x: i32, y: i32| {
            let (dx, dy) = ((f64::from(x) + 0.5 - cx) / rx, (f64::from(y) + 0.5 - cy) / ry);
            let degrees = dx.atan2(-dy).to_degrees();
            (degrees - f64::from(from)).rem_euclid(360.0) <= f64::from(sweep)
        };
        let (size, core) = ((r.width(), r.height()), r.inset(self.pen_size.0, self.pen_size.1));
        let core_size = (core.width(), core.height());
        let inside = |x, y| in_round(r, size, x, y) && in_wedge(x, y);
        self.shape(verb, r, inside, |x, y| in_round(core, core_size, x, y), None);
    }

    fn polygon(&mut self, verb: Verb) {
        let points = std::mem::take(&mut self.polygon);
        if verb == Verb::Frame {
            points.windows(2).for_each(|w| self.line(w[0], w[1]));
        } else {
            let shown = self.shown();
            if self.may(points.len() * shown.height().max(0) as usize) {
                let region = Region::polygon(&points, shown);
                self.shape(verb, region.bounds, |x, y| region.contains(x, y), |_, _| false, None);
            }
        }
        self.polygon = points;
    }

    fn region(&mut self, verb: Verb) {
        let Some(region) = self.region.take() else { return };
        let (w, h) = self.pen_size;
        let core =
            |x, y| [(-w, 0), (w, 0), (0, -h), (0, h)].iter().all(|(dx, dy)| region.contains(x + dx, y + dy));
        self.shape(verb, region.bounds, |x, y| region.contains(x, y), core, None);
        self.region = Some(region);
    }

    /// A line of the pen's size, which hangs below and to the right of its points; the pen is at
    /// its end afterwards.
    fn line(&mut self, from: (i32, i32), to: (i32, i32)) {
        // Farther off nothing can be drawn, and nothing overflows.
        self.pen = (to.0.clamp(-FAR, FAR), to.1.clamp(-FAR, FAR));
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let steps = dx.abs().max(dy.abs());
        let (w, h) = self.pen_size;
        let pen = |(x, y): (i32, i32)| Rect { top: y, left: x, bottom: y + h, right: x + w };
        let Some(shown) = self.begin(pen(from).with(pen(to)), None) else { return };
        let room = (w.min(shown.width()) as usize, h.min(shown.height()) as usize);
        if !self.may(room.0 * room.1 + (steps as usize + 1) * (room.0 + room.1)) {
            return;
        }
        let pattern = self.pen_pattern.clone();
        let mut last = Rect::default();
        for i in 0..=steps {
            let along = |d: i32| {
                let (d, i, steps) = (i64::from(d), i64::from(i), i64::from(steps));
                if steps == 0 { 0 } else { ((2 * d * i + d.signum() * steps) / (2 * steps)) as i32 }
            };
            let now = pen((from.0 + along(dx), from.1 + along(dy))).within(shown);
            if now.is_empty() {
                continue;
            }
            // Where the pen was a step before is drawn: an exclusive-or line touches each pixel once.
            for y in now.top..now.bottom {
                let (mut left, mut right) = (now.left, now.right);
                if (last.top..last.bottom).contains(&y) {
                    if now.left < last.left {
                        right = right.min(last.left);
                    } else {
                        left = left.max(last.right);
                    }
                }
                (left..right).for_each(|x| self.stamp(x, y, &pattern, self.pen_mode));
            }
            last = now;
        }
    }

    /// BitsRect and its kin: a bitmap or pixel map, copied from one rectangle to another.
    fn bits(&mut self, r: &mut Reader, code: u16) -> Option<()> {
        let photograph = self.photograph.take();
        let (packed, masked, direct) = (code & 8 != 0, code & 1 != 0, code & 2 != 0);
        if direct {
            r.u32()?; // the address of the pixels, meaningless here
        }
        let row_word = r.u16()?;
        let (row_bytes, is_map) = (usize::from(row_word & 0x3fff), row_word & 0x8000 != 0);
        let bounds = r.rect()?;
        let (mut depth, mut packing) = (1, 0);
        let mut colors = Vec::new();
        if is_map || direct {
            r.u16()?; // version
            packing = r.u16()?;
            r.take(4 + 8 + 2)?; // the packed size, the resolution, the pixel type
            depth = r.u16()?;
            r.take(2 + 2 + 4 + 4 + 4)?; // components, their size, planes, the table, reserved
        }
        if is_map && !direct {
            r.u32()?;
            let flags = r.u16()?;
            for i in 0..=r.u16()? {
                let (value, color) = (r.u16()?, r.color()?);
                // A device's table is in order; its values mean nothing.
                let index = usize::from(if flags & 0x8000 != 0 { i } else { value });
                if index < 256 {
                    colors.resize(colors.len().max(index + 1), BLACK);
                    colors[index] = color;
                }
            }
        }
        let (source, target, mode) = (r.rect()?, r.rect()?, r.u16()?);
        let mask = if masked { Some(Region::read(r)?) } else { None };
        let (width, height) = (usize::try_from(bounds.width()).ok()?, usize::try_from(bounds.height()).ok()?);
        if width.checked_mul(height)? > MOST_PIXELS || !matches!(depth, 1 | 2 | 4 | 8 | 16 | 32) {
            return None;
        }
        let mut rows = Vec::with_capacity(height.min(1 << 14));
        for _ in 0..height {
            rows.push(self::row(r, row_bytes, packed, depth, packing, 4 * width + 4)?);
        }
        let (fore, back) = (self.fore, self.back);
        let planar = depth == 32 && packing == 4 && row_bytes >= 8;
        let color_at = |x: usize, y: usize| -> Option<(bool, Color)> {
            let row: &[u8] = &rows[y];
            Some(match depth {
                16 => {
                    let n = u16::from_be_bytes([*row.get(2 * x)?, *row.get(2 * x + 1)?]);
                    let five = |n: u16| ((n & 31) * 255 / 31) as u8;
                    (true, [five(n >> 10), five(n >> 5), five(n)])
                }
                32 if planar => {
                    // The planes, one after the other: a fourth, alpha, would come first.
                    let first = (row.len() / width.max(1)).saturating_sub(3) * width;
                    let of = |plane: usize| row.get(first + plane * width + x).copied();
                    (true, [of(0)?, of(1)?, of(2)?])
                }
                32 if packing == 2 => (true, row.get(3 * x..3 * x + 3)?.try_into().ok()?),
                32 => (true, row.get(4 * x + 1..4 * x + 4)?.try_into().ok()?),
                _ => {
                    let depth = usize::from(depth);
                    let shift = 8 - depth - x * depth % 8;
                    let index = usize::from(*row.get(x * depth / 8)? >> shift) & ((1 << depth) - 1);
                    match colors.get(index) {
                        Some(c) => (*c != WHITE, *c),
                        None => (index != 0, if index != 0 { fore } else { back }),
                    }
                }
            })
        };
        let colored = depth > 1 || !colors.is_empty();
        // For a Mac without QuickTime a picture may have a sign over the photograph's place.
        if photograph == Some(target) && !is_map && !direct {
            return Some(());
        }
        // Modes that leave white out, or mix it with what is below, go point by point.
        let copies = colored && mask.is_none() && matches!(mode, 0 | 64);
        let inside = source.moved(-bounds.left, -bounds.top);
        if copies && self.sharp((inside, target), (width, height), |x, y| color_at(x, y).map(|(_, c)| c)) {
            return Some(());
        }
        let Some(shown) = self.begin(target, None) else { return Some(()) };
        if !self.may(width * height + shown.area()) {
            return None;
        }
        for y in shown.top..shown.bottom {
            for x in shown.left..shown.right {
                let sx = scaled(x, target.left, target.width(), source.left, source.width());
                let sy = scaled(y, target.top, target.height(), source.top, source.height());
                let (sx, sy) = (usize::try_from(sx - bounds.left), usize::try_from(sy - bounds.top));
                let (Ok(sx), Ok(sy)) = (sx, sy) else { continue };
                if sx >= width || sy >= height || mask.as_ref().is_some_and(|m| !m.contains(x, y)) {
                    continue;
                }
                let Some((on, color)) = color_at(sx, sy) else { continue };
                match mode {
                    // Colours are copied as they are; the modes that leave white out do so.
                    m if colored && (m & 7 != 1 && m & 7 != 36 & 7 || on) => self.put(x, y, color),
                    _ if colored => {}
                    m => self.mix(x, y, on, m),
                }
            }
        }
        Some(())
    }

    /// A photograph of QuickTime's. After it comes what a Mac without QuickTime is to draw instead: a
    /// PnSize that is 174 high and as wide as what follows is long, words; or else a bitmap in the same place.
    fn quicktime(&mut self, r: &mut Reader) -> Option<()> {
        let len = r.u32()? as usize;
        let mut data = Reader { data: r.take(len)?, at: 0 };
        let Some(photo) = quicktime::Photograph::read(&mut data) else { return Some(()) };
        let (target, source) = (photo.target, photo.source);
        if !self.may(len + 4 * photo.size.0 * photo.size.1) {
            return None;
        }
        let Some(image) = photo.image() else { return Some(()) };
        let color_at = |x: usize, y: usize| {
            let at = 4 * (y * image.width + x);
            Some([image.rgba[at], image.rgba[at + 1], image.rgba[at + 2]])
        };
        let size = (image.width, image.height);
        if photo.mask.is_none() && self.sharp((source, target), size, color_at) {
            // As sharp as it is.
        } else if let Some(shown) = self.begin(target, None).filter(|shown| self.may(shown.area())) {
            for y in shown.top..shown.bottom {
                for x in shown.left..shown.right {
                    let sx = scaled(x, target.left, target.width(), source.left, source.width());
                    let sy = scaled(y, target.top, target.height(), source.top, source.height());
                    let (Ok(sx), Ok(sy)) = (usize::try_from(sx), usize::try_from(sy)) else { continue };
                    if sx < image.width
                        && sy < image.height
                        && photo.mask.as_ref().is_none_or(|m| m.contains(x, y))
                    {
                        let at = 4 * (sy * image.width + sx);
                        self.put(x, y, [image.rgba[at], image.rgba[at + 1], image.rgba[at + 2]]);
                    }
                }
            }
        }
        self.photograph = Some(target);
        let next = r.at + r.at % 2;
        if let Some(&[0, 7, 0, 174, high, low]) = r.data.get(next..next + 6) {
            let after = next + 6 + usize::from(u16::from_be_bytes([high, low]));
            if after <= r.data.len() {
                r.at = after;
            }
        }
        Some(())
    }

    /// Does the operation `code`; none when the picture breaks off, false at its end.
    fn step(&mut self, r: &mut Reader, code: u16) -> Option<bool> {
        if !matches!(code, 0x90 | 0x98) {
            self.photograph = None;
        }
        match code {
            0x01 => self.clip = Some(Region::read(r)?),
            0x02 => self.back_pattern = r.pattern()?,
            0x07 => self.pen_size = r.point()?,
            0x08 => self.pen_mode = r.u16()?,
            0x09 => self.pen_pattern = r.pattern()?,
            0x0a => self.fill_pattern = r.pattern()?,
            0x0b => self.oval = r.point()?,
            0x0c => {
                let (dx, dy) = (r.i16()?, r.i16()?);
                let to = (self.origin.0 + dx, self.origin.1 + dy);
                self.origin = (to.0.clamp(-FAR, FAR), to.1.clamp(-FAR, FAR));
            }
            0x0e => self.fore = classic(r.u32()?),
            0x0f => self.back = classic(r.u32()?),
            0x12..=0x14 => {
                let pattern = pixel_pattern(r)?;
                match code {
                    0x12 => self.back_pattern = pattern,
                    0x13 => self.pen_pattern = pattern,
                    _ => self.fill_pattern = pattern,
                }
            }
            0x1a => self.fore = r.color()?,
            0x1b => self.back = r.color()?,
            0x20 => {
                let (from, to) = (r.point()?, r.point()?);
                self.line(from, to);
            }
            0x21 => {
                let to = r.point()?;
                self.line(self.pen, to);
            }
            0x22 => {
                let (from, dx, dy) = (r.point()?, r.i8()?, r.i8()?);
                self.line(from, (from.0 + dx, from.1 + dy));
            }
            0x23 => {
                let (dx, dy) = (r.i8()?, r.i8()?);
                self.line(self.pen, (self.pen.0 + dx, self.pen.1 + dy));
            }
            0x30..=0x5f => {
                let family = code & 0x70;
                let slot = usize::from((family >> 4) - 3);
                if code & 8 == 0 {
                    self.rects[slot] = r.rect()?;
                }
                if let Some(verb) = Verb::of(code) {
                    self.in_rect(family, verb, self.rects[slot]);
                }
            }
            0x60..=0x6f => {
                if code & 8 == 0 {
                    self.rects[3] = r.rect()?;
                }
                let (start, angle) = (r.i16()?, r.i16()?);
                if let Some(verb) = Verb::of(code) {
                    self.arc(verb, self.rects[3], start, angle);
                }
            }
            0x70..=0x7f => {
                if code & 8 == 0 {
                    let mut points = r.sized()?;
                    points.rect()?;
                    self.polygon = std::iter::from_fn(|| points.point()).collect();
                }
                if let Some(verb) = Verb::of(code) {
                    self.polygon(verb);
                }
            }
            0x80..=0x8f => {
                if code & 8 == 0 {
                    self.region = Some(Region::read(r)?);
                }
                if let Some(verb) = Verb::of(code) {
                    self.region(verb);
                }
            }
            0x90 | 0x91 | 0x98..=0x9b => self.bits(r, code)?,
            0x03..=0x06 | 0x0d | 0x10 | 0x16 | 0x28..=0x2d => self.text_operation(r, code)?,
            0x8200 => self.quicktime(r)?,
            0xff => return Some(false),
            _ => skip(r, code)?,
        }
        self.may(1).then_some(true)
    }
}

/// From where in `source` the pixel `at` of a target comes, in one direction, by both their starts and
/// lengths.
fn scaled(at: i32, start: i32, len: i32, source: i32, source_len: i32) -> i32 {
    let on = i64::from(at - start) * i64::from(source_len) / i64::from(len.max(1));
    (on + i64::from(source)) as i32
}

/// Passes over the data of an operation that draws nothing here.
fn skip(r: &mut Reader, code: u16) -> Option<()> {
    let n = match code {
        0x00 | 0x17..=0x19 | 0x1c | 0x1e | 0xb0..=0xcf | 0x8000..=0x80ff => 0,
        0x11 => 1,
        0x15 | 0xa0 => 2,
        0x1d | 0x1f => 6,
        0xa1 => {
            r.u16()?;
            usize::from(r.u16()?)
        }
        0x24..=0x27 | 0x2e..=0x2f | 0x92..=0x97 | 0x9c..=0x9f | 0xa2..=0xaf => usize::from(r.u16()?),
        0xd0..=0xfe | 0x8100.. => r.u32()? as usize,
        0x0100..=0x7fff => usize::from(code >> 8) * 2,
        _ => 0,
    };
    r.take(n).map(|_| ())
}

/// One row of a bitmap's data, unpacked; no more of it than `most` bytes and a little.
fn row(
    r: &mut Reader,
    row_bytes: usize,
    packed: bool,
    depth: u16,
    packing: u16,
    most: usize,
) -> Option<Vec<u8>> {
    if row_bytes < 8 || !packed || (depth >= 16 && packing == 1) {
        return r.take(row_bytes).map(<[u8]>::to_vec);
    }
    if depth == 32 && packing == 2 {
        return r.take(row_bytes / 4 * 3).map(<[u8]>::to_vec);
    }
    let len = if row_bytes > 250 { usize::from(r.u16()?) } else { usize::from(r.u8()?) };
    let mut data = Reader { data: r.take(len)?, at: 0 };
    // Sixteen-bit pixels are packed as whole words.
    let unit = if depth == 16 { 2 } else { 1 };
    let mut out = Vec::with_capacity(row_bytes.min(most));
    while let Some(n) = data.i8().filter(|_| out.len() < most) {
        match n {
            0.. => out.extend(data.take((n as usize + 1) * unit)?),
            -128 => {}
            _ => {
                let one = data.take(unit)?;
                (0..1 - n).for_each(|_| out.extend(one));
            }
        }
    }
    Some(out)
}

/// A colour of the eight QuickDraw had before Color QuickDraw.
fn classic(n: u32) -> Color {
    match n {
        30 => WHITE,
        69 => [255, 255, 0],
        137 => [255, 0, 255],
        205 => [221, 8, 6],
        273 => [2, 171, 234],
        341 => [0, 128, 17],
        409 => [0, 0, 212],
        _ => BLACK,
    }
}

/// A pattern of colours: one made of a colour (type 2), or else its black and white stand-in.
fn pixel_pattern(r: &mut Reader) -> Option<Pattern> {
    let kind = r.u16()?;
    let bits = r.pattern()?;
    if kind == 2 {
        return r.color().map(Pattern::Color);
    }
    let row_bytes = usize::from(r.u16()? & 0x3fff);
    let bounds = r.rect()?;
    r.u16()?;
    let packing = r.u16()?;
    r.take(4 + 8 + 2)?;
    let depth = r.u16()?;
    r.take(2 + 2 + 4 + 4 + 4)?;
    r.take(6)?;
    let entries = usize::from(r.u16()?) + 1;
    r.take(8 * entries)?;
    for _ in 0..bounds.height().max(0) {
        row(r, row_bytes, true, depth, packing, 0)?;
    }
    Some(bits)
}

/// Whether a pixel is in a rectangle with corners of the oval `size`; with an oval as large as
/// the rectangle, in that oval.
fn in_round(r: Rect, size: (i32, i32), x: i32, y: i32) -> bool {
    if !r.contains(x, y) {
        return false;
    }
    let (rx, ry) = (f64::from(size.0) / 2.0, f64::from(size.1) / 2.0);
    if rx <= 0.0 || ry <= 0.0 {
        return true;
    }
    // How far the pixel's middle is into a corner, across and down.
    let into = |at: i32, low: i32, high: i32, radius: f64| {
        let at = f64::from(at) + 0.5;
        (f64::from(low) + radius - at).max(at - (f64::from(high) - radius)).max(0.0) / radius
    };
    let (a, b) = (into(x, r.left, r.right, rx), into(y, r.top, r.bottom, ry));
    a * a + b * b <= 1.0
}

/// The size of a picture in points, from its frame.
pub fn size(pict: &[u8]) -> Option<(usize, usize)> {
    let mut r = Reader { data: pict, at: 2 };
    let frame = r.rect()?;
    // Version 1 starts with the operation 0x11 and the byte 1, version 2 with the words 0x0011
    // and 0x02ff.
    let operations = pict.get(r.at..)?;
    if !operations.starts_with(&[0x11, 1]) && !operations.starts_with(&[0, 0x11, 2, 0xff]) {
        return None;
    }
    Some((usize::try_from(frame.width()).ok()?, usize::try_from(frame.height()).ok()?))
}

/// The width and height in pixels of a JPEG file that pictures can have in them and [`draw`] draws.
pub fn jpeg_size(data: &[u8]) -> Option<(u16, u16)> {
    let (width, height) = jpeg::size(data).filter(|(width, height)| width * height <= MOST_PIXELS)?;
    Some((width.try_into().ok()?, height.try_into().ok()?))
}

/// What a picture has after its frame, up to a photograph's data, whose length comes next.
fn before_photograph([width, height]: [u16; 2]) -> Vec<u8> {
    // Version 2, its header, and the part that shows.
    let version = [0x0011, 0x02ff, 0x0c00, 0xffff, 0xffff, 0, 0, 0, 0, width, 0, height, 0, 0, 0];
    let shows = [0x0001, 10, 0, 0, height, width, 0x8200];
    version.into_iter().chain(shows).flat_map(u16::to_be_bytes).collect()
}

/// A JPEG file as a picture, `points` wide and high, as QuickTime put one in. None if [`draw`] cannot draw it.
pub fn of_jpeg(data: &[u8], points: (u16, u16)) -> Option<Vec<u8>> {
    let photograph = quicktime::written(data, jpeg_size(data)?, points);
    let mut pict = vec![0; 2];
    [0, 0, points.1, points.0].iter().for_each(|n: &u16| pict.extend(n.to_be_bytes()));
    pict.extend(before_photograph(points.into()));
    pict.extend(u32::try_from(photograph.len()).ok()?.to_be_bytes());
    pict.extend(photograph);
    if pict.len() % 2 == 1 {
        pict.push(0);
    }
    pict.extend([0, 0xff]);
    Some(pict)
}

/// The JPEG file that a picture of [`of_jpeg`] is, if it is one.
pub fn jpeg_in(pict: &[u8]) -> Option<&[u8]> {
    let (width, height) = size(pict)?;
    let points = [u16::try_from(width).ok()?, u16::try_from(height).ok()?];
    let rest = pict.get(10..)?.strip_prefix(&before_photograph(points)[..])?;
    let (len, rest) = rest.split_first_chunk::<4>()?;
    let jpeg = quicktime::jpeg_in(rest.get(..u32::from_be_bytes(*len) as usize)?)?;
    (of_jpeg(jpeg, points.into()).as_deref() == Some(pict)).then_some(jpeg)
}

/// Draws a picture: `pict` as in a PICT file, without its first 512 bytes. None if it is none. Its text,
/// which needs fonts, is left out: see [`layers`].
pub fn draw(pict: &[u8]) -> Option<Image> {
    drawn(pict, None).map(|pile| pile.image)
}

/// The same with its text, in layers.
pub fn layers(pict: &[u8], metrics: &dyn Metrics) -> Option<Picture> {
    drawn(pict, Some(metrics)).map(Pile::finish)
}

fn drawn(pict: &[u8], metrics: Option<&dyn Metrics>) -> Option<Pile> {
    let (width, height) = size(pict)?;
    if width.checked_mul(height)? > MOST_PIXELS {
        return None;
    }
    let mut r = Reader { data: pict, at: 2 };
    let frame = r.rect()?;
    let mut drawing = Drawing {
        pile: Pile::new(width, height),
        metrics,
        frame,
        origin: (0, 0),
        clip: None,
        pen: (0, 0),
        pen_size: (1, 1),
        pen_mode: 8,
        pen_pattern: SOLID,
        fill_pattern: SOLID,
        back_pattern: EMPTY,
        fore: BLACK,
        back: WHITE,
        oval: (0, 0),
        rects: [Rect::default(); 4],
        polygon: Vec::new(),
        region: None,
        text: text::State::default(),
        photograph: None,
        work: 0,
        most_work: LEAST_WORK.max(64 * width * height),
    };
    // Version 2's operations are words, on even places.
    let wide = r.data.get(r.at..)?.starts_with(&[0, 0x11]);
    loop {
        let code = if wide {
            r.at += r.at % 2;
            r.u16()
        } else {
            r.u8().map(u16::from)
        };
        let Some(code) = code else { break };
        // The version word of version 2 is data of the operation 0x11.
        if wide && code == 0x11 {
            r.at += 2;
            continue;
        }
        if drawing.step(&mut r, code) != Some(true) {
            break;
        }
    }
    Some(drawing.pile)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) use super::jpeg::tests::a_jpeg;

    fn words(words: &[u16]) -> Vec<u8> {
        words.iter().flat_map(|w| w.to_be_bytes()).collect()
    }

    /// The picture as text: # black, . white, a space where nothing was drawn, + a colour.
    fn show(pict: &[u8]) -> Vec<String> {
        let image = draw(pict).expect("a picture");
        let rows = image.rgba.chunks(4 * image.width);
        let of = |p: &[u8]| match p {
            [_, _, _, 0] => ' ',
            [0, 0, 0, _] => '#',
            [255, 255, 255, _] => '.',
            _ => '+',
        };
        rows.map(|row| row.chunks(4).map(of).collect()).collect()
    }

    /// A version 1 picture of 8 by 5: a frame, a grey rectangle and a line.
    #[test]
    fn version_1() {
        let mut p = words(&[0, 0, 0, 5, 8]);
        p.extend([0x11, 1, 0x30, 0, 0, 0, 0, 0, 5, 0, 8]);
        p.extend([0x0a, 0xaa, 0x55, 0xaa, 0x55, 0xaa, 0x55, 0xaa, 0x55, 0x34, 0, 1, 0, 1, 0, 3, 0, 4]);
        p.extend([0x20, 0, 1, 0, 6, 0, 3, 0, 4, 0xff]);
        assert_eq!(show(&p), ["########", "##.#  ##", "#.#. # #", "#   #  #", "########"]);
    }

    /// Version 2: a packed bitmap in black and white, stretched to twice its size, and an oval in
    /// a colour.
    #[test]
    fn version_2() {
        let mut p = words(&[0, 0, 0, 6, 16, 0x0011, 0x02ff, 0x0c00]);
        p.extend([0; 24]);
        // PackBitsRect: 8 bytes to a row, 1 row of 64 pixels, its first 8 onto 16.
        p.extend(words(&[0x0098, 8, 0, 0, 1, 64, 0, 0, 1, 8, 0, 0, 2, 16, 0]));
        p.extend([4, 0, 0b1010_0000, 0xfa, 0]);
        p.push(0); // to an even place
        p.extend(words(&[0x001a, 0xffff, 0, 0, 0x0051, 2, 0, 6, 4, 0x00ff]));
        let rows = show(&p);
        assert_eq!(rows[..2], ["##..##..........", "##..##.........."]);
        assert_eq!(
            rows[2..],
            [" ++             ", "++++            ", "++++            ", " ++             "]
        );
    }

    /// A photograph with more pixels than points keeps them in a layer of its own, unless something of it is
    /// hidden; what is drawn over it comes in the next.
    #[test]
    fn a_photograph_stays_sharp() {
        struct Even;
        impl Metrics for Even {
            fn advance(&self, _: &crate::format::CharFormat, _: char) -> f64 {
                6.0
            }
        }
        let rgba: Vec<u8> = (0..4 * 8 * 6).map(|i| if i % 4 == 3 { 255 } else { i as u8 }).collect();
        let made = |points| {
            let graphic = crate::graphic::Graphic::from_rgba(8, 6, &rgba, points).unwrap();
            graphic.pict().to_vec()
        };
        let pict = made((4, 3));
        let whole =
            Layer::Paint { place: [0, 0, 4, 3], image: Image { width: 8, height: 6, rgba: rgba.clone() } };
        let picture = layers(&pict, &Even).unwrap();
        assert_eq!((picture.density(), &picture.layers[..]), (2.0, &[whole.clone()][..]));
        // PaintRect over a part.
        let mut under = pict[..pict.len() - 2].to_vec();
        under.extend(words(&[0x31, 1, 1, 2, 3, 0xff]));
        let picture = layers(&under, &Even).unwrap();
        let black = Image { width: 2, height: 1, rgba: [0, 0, 0, 255].repeat(2) };
        assert_eq!(picture.layers, [whole, Layer::Paint { place: [1, 1, 2, 1], image: black }]);
        // Its clipping region, which is all of it, is the rectangle before the bits.
        let clip = pict.windows(4).position(|w| w == [0, 1, 0, 10]).unwrap() + 4;
        let mut hidden = pict.clone();
        hidden[clip + 5] = 2;
        let points = |pict: &[u8]| {
            let picture = layers(pict, &Even).unwrap();
            assert_eq!(picture.density(), 1.0);
            match &picture.layers[..] {
                [Layer::Paint { place, image }] => (*place, image.width, image.height),
                other => panic!("{other:?}"),
            }
        };
        assert_eq!(points(&hidden), ([0, 0, 4, 2], 4, 2));
        assert_eq!(points(&made((8, 6))), ([0, 0, 8, 6], 8, 6));
        assert_eq!(points(&made((16, 6))), ([0, 0, 16, 6], 16, 6));
        // Of one that is as large as a picture can be, a point has no more than one.
        let most = |width, height| {
            Picture { width, height, layers: vec![Layer::Text(Default::default())] }.density()
        };
        assert_eq!((most(100, 50), most(4096, 1024), most(4096, 4096)), (4.0, 2.0, 1.0));
    }

    /// Damaged pictures draw what came before, or nothing, and never fail.
    #[test]
    fn damaged() {
        assert_eq!(draw(&[]), None);
        assert_eq!(draw(&words(&[0, 0, 0, 0x7fff, 0x7fff])), None);
        let mut p = words(&[0, 0, 0, 5, 8]);
        p.extend([0x11, 1, 0x31, 0, 0, 0, 0, 0, 1, 0, 2, 0x99, 0x80]);
        assert_eq!(show(&p)[0], "##      ");
    }
}
