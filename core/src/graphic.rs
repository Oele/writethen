//! Pictures in the text (G1): File ▸ Insert Document/Graphic… puts one in, and Format ▸ Insert
//! Horizontal Line… does too: its line is a picture like others (H1). On a line a picture is one
//! character that stands on the baseline, as wide and as tall as it is.

use std::sync::Arc;

/// A picture and the record WriteNow keeps of it in the text (spec/file-format.md).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Graphic {
    /// The record's fields as in the file, without the picture's number: some are not known.
    record: [u8; Graphic::RECORD],
    /// A QuickDraw picture as in a PICT file, without the 512 bytes such a file starts with.
    pict: Arc<[u8]>,
}

/// Hashed without its bytes, of which there are many.
impl std::hash::Hash for Graphic {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        (self.record, self.pict.len()).hash(state);
    }
}

/// The two rectangles a record gives its picture, in points from where it stands on the
/// baseline: top (negative), left, bottom, right. The first is where the picture is drawn,
/// scaled to it; the second is the frame, the part that shows and takes room (G3).
const PICTURE: usize = 8;
const FRAME: usize = 16;
/// Where the record has the picture's number: its entry in the table of the settings block.
const NUMBER: usize = 52;

impl Graphic {
    /// How many bytes the record has.
    pub const RECORD: usize = 54;

    /// A picture `width` by `height` points.
    pub fn new(width: u16, height: u16, pict: Vec<u8>) -> Graphic {
        let mut record = [0; Self::RECORD];
        let top = (height.min(i16::MAX as u16) as i16).wrapping_neg() as u16;
        let fields = [(4, height), (6, width), (8, top), (14, width), (16, top), (22, width)];
        // What every record seen has: 1 at 24, 28 and 48, and then the type of the block the
        // picture is in.
        for (at, n) in fields.into_iter().chain([(24, 1), (28, 1), (48, 1), (50, 14)]) {
            record[at..at + 2].copy_from_slice(&n.to_be_bytes());
        }
        Graphic { record, pict: pict.into() }
    }

    /// An image as a picture `points` wide and high: `rgba` has four bytes a pixel, row by row from
    /// the top; what is transparent becomes white. None if there are more pixels than a PICT's
    /// rows can hold or the numbers do not fit each other.
    pub fn from_rgba(width: usize, height: usize, rgba: &[u8], points: (u16, u16)) -> Option<Graphic> {
        if !(1..=4000).contains(&width) || !(1..=4000).contains(&height) || rgba.len() != 4 * width * height {
            return None;
        }
        let (w, h) = (width as u16, height as u16);
        let frame = [0, 0, points.1, points.0];
        let mut head = vec![0];
        head.extend(frame);
        // Version 2 and its header, then the clipping region.
        head.extend([0x0011, 0x02ff, 0x0c00, 0xffff, 0xffff, 0, 0, 0, 0, points.0, 0, points.1, 0, 0, 0]);
        head.extend([0x0001, 10]);
        head.extend(frame);
        // DirectBitsRect: 32 bits a pixel, a row's reds, greens and blues packed one after another.
        head.extend([0x009a, 0, 0x00ff, 0x8000 | (4 * w), 0, 0, h, w, 0, 4, 0, 0, 72, 0, 72, 0]);
        head.extend([16, 32, 3, 8, 0, 0, 0, 0, 0, 0]);
        head.extend([0, 0, h, w]);
        head.extend(frame);
        head.push(0);
        let mut bytes = words(&head);
        for row in rgba.chunks(4 * width) {
            let over_white = |c: u8, a: u8| (u32::from(c) * u32::from(a) / 255 + 255 - u32::from(a)) as u8;
            let planes: Vec<u8> =
                (0..3).flat_map(|k| row.chunks(4).map(move |p| over_white(p[k], p[3]))).collect();
            if width == 1 {
                // Rows under 8 bytes are never packed.
                bytes.push(0);
                bytes.extend(planes);
                continue;
            }
            let packed = pack(&planes);
            match 4 * width > 250 {
                true => bytes.extend((packed.len() as u16).to_be_bytes()),
                false => bytes.push(packed.len() as u8),
            }
            bytes.extend(packed);
        }
        if bytes.len() % 2 == 1 {
            bytes.push(0);
        }
        bytes.extend([0, 0xff]);
        Some(Graphic::new(points.0, points.1, bytes))
    }

    /// A JPEG file as a picture `points` wide and high, which has the file as it is. None for one that
    /// [`crate::pict`] cannot draw.
    pub fn from_jpeg(data: &[u8], points: (u16, u16)) -> Option<Graphic> {
        Some(Graphic::new(points.0, points.1, crate::pict::of_jpeg(data, points)?))
    }

    /// The same picture, all of it, `width` by `height` points large.
    pub fn sized(&self, width: u16, height: u16) -> Graphic {
        Graphic { pict: Arc::clone(&self.pict), ..Graphic::new(width, height, Vec::new()) }
    }

    /// The picture of a record read from a file; none if it has another length. `pict` gives the
    /// data of the picture with a number, the record's last word.
    pub fn from_record(record: &[u8], pict: impl Fn(u16) -> Vec<u8>) -> Option<Graphic> {
        let mut record: [u8; Self::RECORD] = record.try_into().ok()?;
        let pict = pict(u16::from_be_bytes([record[NUMBER], record[NUMBER + 1]]));
        // The number is the file's; without it, equal pictures are equal.
        record[NUMBER..].fill(0);
        Some(Graphic { record, pict: pict.into() })
    }

    /// The record for a file in which the picture has this number.
    pub fn to_record(&self, number: u16) -> [u8; Self::RECORD] {
        let mut record = self.record;
        record[NUMBER..].copy_from_slice(&number.to_be_bytes());
        record
    }

    /// The same picture with this many points cut off at its top, left, bottom and right; what is left
    /// stands on the baseline.
    pub fn cropped(mut self, [top, left, bottom, right]: [i32; 4]) -> Graphic {
        let [_, _, _, width] = self.rect(PICTURE).map(i32::from);
        let height = -i32::from(self.rect(PICTURE)[0]);
        // At least a point shows.
        let (shown, wide) = ((height - top - bottom).max(1), (width - left - right).max(1));
        self.set_rect(FRAME, [-shown, 0, 0, wide]);
        self.set_rect(PICTURE, [-shown - top, -left, height - shown - top, width - left]);
        self
    }

    /// The picture as it was put in: as large as the record says that it is itself, and all of it in its
    /// frame. None if the record does not say.
    pub fn whole(&self) -> Option<Graphic> {
        let [height, width] =
            [4, 6].map(|at| i32::from(u16::from_be_bytes([self.record[at], self.record[at + 1]])));
        let mut whole = self.clone();
        for rect in [PICTURE, FRAME] {
            whole.set_rect(rect, [-height, 0, 0, width]);
        }
        (height > 0 && width > 0).then_some(whole)
    }

    pub fn pict(&self) -> &[u8] {
        &self.pict
    }

    /// The same bytes to keep: resized and copied pictures share them.
    pub fn shared_pict(&self) -> Arc<[u8]> {
        self.pict.clone()
    }

    /// The top, left, bottom and right of one of the two rectangles.
    fn rect(&self, at: usize) -> [i16; 4] {
        [0, 2, 4, 6].map(|i| i16::from_be_bytes([self.record[at + i], self.record[at + i + 1]]))
    }

    fn set_rect(&mut self, at: usize, rect: [i32; 4]) {
        for (i, n) in rect.into_iter().enumerate() {
            let n = n.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;
            self.record[at + 2 * i..at + 2 * i + 2].copy_from_slice(&n.to_be_bytes());
        }
    }

    /// Where the picture is drawn, scaled to it: its top, left, bottom and right from where it
    /// stands on the baseline. Only what is within [`Self::frame`] shows.
    pub fn picture(&self) -> [f64; 4] {
        self.rect(PICTURE).map(f64::from)
    }

    /// The part that shows and takes room, in the same way.
    pub fn frame(&self) -> [f64; 4] {
        self.rect(FRAME).map(f64::from)
    }

    /// The room it takes on its line, in points.
    pub fn width(&self) -> f64 {
        let [_, left, _, right] = self.frame();
        (right - left).max(0.0)
    }

    /// How far it reaches above the baseline.
    pub fn ascent(&self) -> f64 {
        (-self.frame()[0]).max(0.0)
    }

    /// How far it reaches below the baseline: 0 in every record seen.
    pub fn descent(&self) -> f64 {
        self.frame()[2].max(0.0)
    }

    /// The picture after a drag of one of its handles by `dx` to the right and `dy` down (G3).
    /// The right and the bottom one move that edge of the frame, the picture staying at its top
    /// left; the corner one scales the picture and its frame, by as much across as down: by the
    /// smaller of what the two directions ask. Dragging the picture itself moves it within its
    /// frame.
    pub fn dragged(&self, handle: Handle, dx: i32, dy: i32) -> Graphic {
        let mut g = self.clone();
        let whole = |r: [i16; 4]| r.map(i32::from);
        let (picture, frame) = (whole(self.rect(PICTURE)), whole(self.rect(FRAME)));
        let [top, left, bottom, right] = frame;
        match handle {
            Handle::Right => g.set_rect(FRAME, [top, left, bottom, (right + dx).max(left + 1)]),
            Handle::Bottom => {
                // The frame stands on the baseline: what is above moves up.
                let dy = dy.max(1 - (bottom - top));
                g.set_rect(FRAME, [top - dy, left, bottom, right]);
                g.set_rect(PICTURE, [picture[0] - dy, picture[1], picture[2] - dy, picture[3]]);
            }
            Handle::Inside => {
                let [top, left, bottom, right] = picture;
                g.set_rect(PICTURE, [top + dy, left + dx, bottom + dy, right + dx]);
            }
            Handle::Corner => {
                let (w, h) = ((right - left).max(1), (bottom - top).max(1));
                let across = f64::from((w + dx).max(1)) / f64::from(w);
                let scale = across.min(f64::from((h + dy).max(1)) / f64::from(h));
                // The new height is a whole number of points and the rest follows it (G3 line: 468
                // by 9 dragged 100 narrower became 364 by 7).
                let height = ((f64::from(h) * scale) as i32).max(1);
                let mut scaled = frame.map(|n| n * height / h);
                // Something of a narrow picture stays to be taken hold of.
                scaled[3] = scaled[3].max(scaled[1] + 1);
                // The picture goes from the old frame to the new one, counted from the top left
                // corner in whole points (G3 during, with a cropped and moved picture).
                let (high, wide) = ((scaled[2] - scaled[0]).max(1), (scaled[3] - scaled[1]).max(1));
                let down = |n: i32| scaled[0] + (n - top) * high / (bottom - top).max(1);
                let across = |n: i32| scaled[1] + (n - left) * wide / (right - left).max(1);
                g.set_rect(FRAME, scaled);
                g.set_rect(
                    PICTURE,
                    [down(picture[0]), across(picture[1]), down(picture[2]), across(picture[3])],
                );
            }
        }
        g
    }
}

/// The lines of the Insert Horizontal Line… dialog's Line menu, from the second item on, in
/// points: black, white, black and so on (H2). Its first, Hairline, is a quarter of a point on
/// paper.
const LINES: [&[u8]; 23] = [
    &[1],
    &[2],
    &[3],
    &[4],
    &[8],
    &[10],
    &[12],
    &[14],
    &[1, 1, 1],
    &[1, 2, 1],
    &[2, 1, 2],
    &[2, 2, 2],
    &[1, 2, 2],
    &[2, 2, 1],
    &[2, 2, 3],
    &[3, 2, 2],
    &[1, 1, 1, 1, 1],
    &[1, 2, 1, 2, 1],
    &[1, 2, 2, 2, 1],
    &[2, 1, 1, 1, 2],
    &[2, 2, 1, 2, 2],
    &[2, 1, 2, 1, 2],
    &[2, 2, 2, 2, 2],
];

/// The fills of the dialog's Fill menu that are plain geometry, by picture row and column: the
/// first 21 of WriteNow's. The ornaments that follow there are its own artwork.
const FILLS: [[u8; 8]; 21] = [
    [0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff], // black,
    [0xdd, 0x77, 0xdd, 0x77, 0xdd, 0x77, 0xdd, 0x77], // 75 % grey,
    [0xaa, 0x55, 0xaa, 0x55, 0xaa, 0x55, 0xaa, 0x55], // 50 %,
    [0x44, 0x11, 0x44, 0x11, 0x44, 0x11, 0x44, 0x11], // 25 %,
    [0xaa, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa], // upright lines, every 2nd,
    [0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80], // every 8th,
    [0x88, 0x88, 0x88, 0x88, 0x88, 0x88, 0x88, 0x88], // every 4th,
    [0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc], // 2 of 4,
    [0xee, 0xee, 0xee, 0xee, 0xee, 0xee, 0xee, 0xee], // 3 of 4,
    [0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0, 0xf0], // 4 of 8,
    [0xfc, 0xfc, 0xfc, 0xfc, 0xfc, 0xfc, 0xfc, 0xfc], // 6 of 8,
    [0x08, 0x04, 0x02, 0x01, 0x80, 0x40, 0x20, 0x10], // thin lines down to the right, every 8th,
    [0x88, 0x44, 0x22, 0x11, 0x88, 0x44, 0x22, 0x11], // every 4th,
    [0x0e, 0x07, 0x83, 0xc1, 0xe0, 0x70, 0x38, 0x1c], // thick lines down to the right,
    [0x77, 0xbb, 0xdd, 0xee, 0x77, 0xbb, 0xdd, 0xee], // thicker, 3 of 4,
    [0x10, 0x20, 0x40, 0x80, 0x01, 0x02, 0x04, 0x08], // thin lines down to the left, every 8th,
    [0x11, 0x22, 0x44, 0x88, 0x11, 0x22, 0x44, 0x88], // every 4th,
    [0x70, 0xe0, 0xc1, 0x83, 0x07, 0x0e, 0x1c, 0x38], // thick lines down to the left,
    [0xee, 0xdd, 0xbb, 0x77, 0xee, 0xdd, 0xbb, 0x77], // thicker, 3 of 4,
    [0x3c, 0x3c, 0xc3, 0xc3, 0xc3, 0xc3, 0x3c, 0x3c], // checks of 4,
    [0xcc, 0xcc, 0x33, 0x33, 0xcc, 0xcc, 0x33, 0x33], // checks of 2,
];

/// A chosen picture's handles (G2 dclick).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handle {
    Right,
    Bottom,
    Corner,
    /// The picture itself, anywhere between them.
    Inside,
}

/// How many rows are left white above and below a line.
const MARGIN: u16 = 4;

/// What the Insert Horizontal Line… dialog makes (H1, H2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HorizontalLine {
    /// Which of the Line menu's items, 0 the hairline.
    pub line: u8,
    /// Which of the Fill menu's items, 0 black. The hairline takes no notice of it.
    pub fill: u8,
}

impl Default for HorizontalLine {
    /// What the dialog shows at first: a line of one point, black.
    fn default() -> Self {
        HorizontalLine { line: 1, fill: 0 }
    }
}

impl HorizontalLine {
    /// How many lines and fills there are to choose from.
    pub const LINES: u8 = 1 + LINES.len() as u8;
    pub const FILLS: u8 = FILLS.len() as u8;

    /// The line's rows, black or white: a hairline is one row.
    fn rows(self) -> Vec<bool> {
        let bands: &[u8] = match self.line {
            0 => &[1],
            n => LINES[usize::from(n - 1).min(LINES.len() - 1)],
        };
        let bands = bands.iter().enumerate();
        bands.flat_map(|(i, &n)| std::iter::repeat_n(i % 2 == 0, usize::from(n))).collect()
    }

    /// The line as a picture `width` points wide, as WriteNow makes it: a bitmap, or for the
    /// hairline a drawn line with the comment that sets its width on a LaserWriter.
    pub fn graphic(self, width: u16) -> Graphic {
        let rows = self.rows();
        let height = rows.len() as u16 + 2 * MARGIN;
        let frame = [0, 0, height, width];
        let mut w = vec![0];
        w.extend(frame);
        // Version 2 and its header, with the frame once more.
        w.extend([0x0011, 0x02ff, 0x0c00, 0xffff, 0xffff, 0, 0, 0, 0, width, 0, height, 0, 0, 0]);
        let clip = [[0x0001, 10].as_slice(), &frame].concat();
        let comment = |num: u16, den: u16| [0x00a1, 182, 4, num, den];
        let mut bytes;
        if self.line == 0 {
            w.extend(comment(1, 4));
            w.extend(clip);
            w.extend([0x0020, MARGIN, 0, MARGIN, width]);
            w.extend(comment(4, 1));
            w.extend(comment(1, 1));
            bytes = words(&w);
        } else {
            let row_bytes = width.div_ceil(16) * 2;
            let bounds = [height.wrapping_neg(), 0, 0, width];
            w.extend(clip);
            w.extend([0x0098, row_bytes]);
            w.extend(bounds.into_iter().chain(bounds).chain(frame));
            w.push(0);
            bytes = words(&w);
            let fill = FILLS[usize::from(self.fill).min(FILLS.len() - 1)];
            let margin = std::iter::repeat_n(false, usize::from(MARGIN));
            for (y, black) in margin.clone().chain(rows).chain(margin).enumerate() {
                let byte = if black { fill[y % 8] } else { 0 };
                let mut row = vec![byte; usize::from(row_bytes)];
                // Nothing beyond the width.
                for (i, b) in row.iter_mut().enumerate() {
                    let left = i32::from(width) - 8 * i as i32;
                    *b &= if left >= 8 {
                        0xff
                    } else {
                        !(0xff_u8.checked_shr(left.max(0) as u32).unwrap_or(0))
                    };
                }
                let packed = pack(&row);
                match u8::try_from(packed.len()) {
                    Ok(n) if row_bytes <= 250 => bytes.push(n),
                    _ => bytes.extend((packed.len() as u16).to_be_bytes()),
                }
                bytes.extend(packed);
            }
            if bytes.len() % 2 == 1 {
                bytes.push(0);
            }
        }
        bytes.extend([0, 0xff]);
        let size = (bytes.len() as u16).to_be_bytes();
        bytes[..2].copy_from_slice(&size);
        Graphic::new(width, height, bytes)
    }
}

fn words(words: &[u16]) -> Vec<u8> {
    words.iter().flat_map(|w| w.to_be_bytes()).collect()
}

/// Apple's PackBits: runs of 3 bytes and more as a count and the byte, the rest as it is.
fn pack(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut at = 0;
    let run_at = |at: usize| data[at..].iter().take(128).take_while(|&&b| b == data[at]).count();
    while at < data.len() {
        let run = run_at(at);
        if run >= 3 {
            out.extend([(1 - run as i32) as i8 as u8, data[at]]);
            at += run;
            continue;
        }
        let start = at;
        while at < data.len() && at - start < 128 && run_at(at) < 3 {
            at += 1;
        }
        out.push((at - start - 1) as u8);
        out.extend(&data[start..at]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The record of G1's picture of 100 by 60 points.
    #[test]
    fn images_come_back() {
        for (w, h) in [(3usize, 2usize), (70, 5), (300, 2)] {
            let rgba: Vec<u8> = (0..w * h)
                .flat_map(|i| [(i * 7) as u8, (i / 3) as u8, if i % 5 == 0 { 200 } else { 9 }, 255])
                .collect();
            let g = Graphic::from_rgba(w, h, &rgba, (w as u16, h as u16)).unwrap();
            let shown = crate::pict::draw(g.pict()).unwrap();
            assert_eq!((shown.width, shown.height), (w, h));
            assert!(shown.rgba == rgba, "{w} by {h}");
        }
        let clear = Graphic::from_rgba(1, 1, &[9, 9, 9, 0], (1, 1)).unwrap();
        assert_eq!(crate::pict::draw(clear.pict()).unwrap().rgba, [255; 4]);
        assert!(Graphic::from_rgba(2, 2, &[0; 4], (2, 2)).is_none());
    }

    #[test]
    fn record_as_writenow() {
        let g = Graphic::new(100, 60, Vec::new());
        let words: Vec<String> = g
            .to_record(8)
            .as_chunks::<2>()
            .0
            .iter()
            .map(|w| format!("{:04x}", u16::from_be_bytes(*w)))
            .collect();
        assert_eq!(
            words.join(" "),
            "0000 0000 003c 0064 ffc4 0000 0000 0064 ffc4 0000 0000 0064 0001 0000 0001 0000 0000 0000 \
             0000 0000 0000 0000 0000 0000 0001 000e 0008"
        );
        assert_eq!((g.width(), g.ascent(), g.descent()), (100.0, 60.0, 0.0));
    }

    /// Every line and every plain fill, as many points wide as asked, and never outside its rows.
    #[test]
    fn horizontal_lines() {
        for line in 0..HorizontalLine::LINES {
            for fill in 0..HorizontalLine::FILLS {
                let g = HorizontalLine { line, fill }.graphic(468);
                let image = crate::pict::draw(g.pict()).expect("a picture");
                assert_eq!((image.width as f64, image.height as f64), (468.0, g.ascent()));
                let dark =
                    |y: usize| image.rgba[4 * 468 * y..][..4 * 468].chunks(4).any(|p| p[3] > 0 && p[0] == 0);
                let bottom = image.height - usize::from(MARGIN);
                assert!((0..image.height).all(|y| !dark(y) || (4..bottom).contains(&y)), "{line} {fill}");
                assert!((4..bottom).any(dark), "{line} {fill}");
            }
        }
    }

    /// The pictures WriteNow made for its lines and fills, pixel by pixel (H2).
    #[test]
    fn lab_horizontal_lines() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let made = |line: u8, fill: u8| HorizontalLine { line, fill };
        let documents = [
            ("lines", (0..24).map(|i| made(i, 0)).collect::<Vec<_>>()),
            ("fills", (0..HorizontalLine::FILLS).map(|i| made(8, i)).collect()),
            ("mixed", vec![made(11, 1), made(11, 5), made(20, 5), made(20, 1)]),
        ];
        for (name, lines) in documents {
            let path = std::path::Path::new(&lab).join(format!("docs/H2/{name}.wn"));
            let Ok(data) = std::fs::read(path) else { continue };
            let doc = crate::wn::read(&data).unwrap();
            let runs = doc.body.paragraphs.iter().flat_map(|p| p.runs());
            let theirs: Vec<_> = runs.filter_map(|r| r.graphic.clone()).collect();
            assert!(theirs.len() >= lines.len(), "{name}: {} pictures", theirs.len());
            for (line, theirs) in lines.into_iter().zip(theirs) {
                let ours = line.graphic(theirs.width() as u16);
                assert_eq!(ours.to_record(8), theirs.to_record(8), "{name} {line:?}");
                let draw = |g: &Graphic| crate::pict::draw(g.pict()).unwrap();
                assert!(draw(&ours) == draw(&theirs), "{name} {line:?}");
            }
        }
    }
}
