//! Reads the JPEG images QuickTime put into pictures: baseline ones, by the standard (ITU-T T.81), in grey
//! or in the colours of JFIF.

use super::Image;

/// The place in a block of 8 by 8 of each coefficient in the order they come in.
const ZIGZAG: [usize; 64] = [
    0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5, 12, 19, 26, 33, 40, 48, 41, 34, 27, 20, 13, 6, 7,
    14, 21, 28, 35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51, 58, 59, 52, 45, 38, 31, 39,
    46, 53, 60, 61, 54, 47, 55, 62, 63,
];

/// A Huffman code: for each length the first code beyond it, as if it had 16 bits, and what to add to a
/// code of that length to find its value.
#[derive(Clone, Default)]
struct Code {
    ends: [u32; 17],
    first: [i32; 17],
    values: Vec<u8>,
}

impl Code {
    fn new(counts: &[u8], values: &[u8]) -> Code {
        let mut code = Code { values: values.to_vec(), ..Code::default() };
        let (mut next, mut index) = (0u32, 0i32);
        for (len, &count) in (1..).zip(counts) {
            next <<= 1;
            code.first[len] = index - next as i32;
            next += u32::from(count);
            index += i32::from(count);
            code.ends[len] = next << (16 - len);
        }
        code
    }
}

/// The scan's bits, without the zeros stuffed after 0xff; after its end, or a marker, they are all 0.
struct Bits<'a> {
    data: &'a [u8],
    at: usize,
    bits: u32,
    count: u32,
    /// How many bytes were read that are not there.
    beyond: usize,
}

impl Bits<'_> {
    /// The next 16 bits, without going on.
    fn peek(&mut self) -> u32 {
        while self.count < 16 {
            let byte = match self.data.get(self.at..) {
                Some([0xff, 0, ..]) => {
                    self.at += 2;
                    0xff
                }
                Some([0xff, ..] | []) | None => {
                    self.beyond += 1;
                    0
                }
                Some([byte, ..]) => {
                    self.at += 1;
                    *byte
                }
            };
            self.bits = self.bits << 8 | u32::from(byte);
            self.count += 8;
        }
        self.bits >> (self.count - 16) & 0xffff
    }

    fn take(&mut self, n: u32) -> i32 {
        let bits = self.peek() >> (16 - n);
        self.count -= n;
        bits as i32
    }

    fn value(&mut self, code: &Code) -> Option<u8> {
        let bits = self.peek();
        let len = (1..=16).find(|&len| bits < code.ends[len])?;
        self.count -= len as u32;
        code.values.get(usize::try_from((bits >> (16 - len)) as i32 + code.first[len]).ok()?).copied()
    }

    /// A number of `n` bits; those that begin with 0 are below zero.
    fn number(&mut self, n: u32) -> i32 {
        if n == 0 {
            return 0;
        }
        let bits = self.take(n);
        if bits < 1 << (n - 1) { bits - (1 << n) + 1 } else { bits }
    }
}

/// One of the image's components: brightness or a colour.
struct Component {
    id: u8,
    /// How many blocks of it across and down a unit of the scan has.
    across: usize,
    down: usize,
    table: usize,
    codes: (usize, usize),
    last: i32,
    /// Its samples, `stride` to a row.
    stride: usize,
    samples: Vec<u8>,
}

struct Frame {
    width: usize,
    height: usize,
    components: Vec<Component>,
}

/// The next piece of the image's head, its kind and what is in it, which it takes off `rest`.
fn segment<'a>(rest: &mut &'a [u8]) -> Option<(u8, &'a [u8])> {
    while let [0xff, 0xff, ..] = rest {
        *rest = &rest[1..];
    }
    let [0xff, marker, high, low, ..] = **rest else { return None };
    let len = usize::from(u16::from_be_bytes([high, low])).max(2);
    let body = rest.get(4..2 + len)?;
    *rest = &rest[2 + len..];
    Some((marker, body))
}

/// The width and height of an image that [`decode`] can read, by its head.
pub(super) fn size(data: &[u8]) -> Option<(usize, usize)> {
    let mut frame = None;
    let mut rest = data.strip_prefix(&[0xff, 0xd8])?;
    loop {
        match segment(&mut rest)? {
            (0xc0 | 0xc1, body) => frame = Some(read_frame(body)?),
            (0xda, body) => {
                let mut frame = frame?;
                read_scan(body, &mut frame)?;
                return Some((frame.width, frame.height));
            }
            (0xc2..=0xc3 | 0xc5..=0xcf, _) => return None,
            _ => {}
        }
    }
}

/// The image in `data`, which must be of `size`; one that breaks off is grey or empty from there.
pub(super) fn decode(data: &[u8], size: (usize, usize)) -> Option<Image> {
    let mut tables = [[1u16; 64]; 4];
    let mut codes: [[Code; 4]; 2] = Default::default();
    let mut frame = None;
    let mut restart = 0;
    // Adobe's mark says whether three components are red, green and blue.
    let mut is_rgb = false;
    let mut rest = data.strip_prefix(&[0xff, 0xd8])?;
    loop {
        let (marker, body) = segment(&mut rest)?;
        match marker {
            0xdb => read_tables(body, &mut tables)?,
            0xc4 => read_codes(body, &mut codes)?,
            0xc0 | 0xc1 => frame = Some(read_frame(body).filter(|f| (f.width, f.height) == size)?),
            0xdd => restart = usize::from(u16::from_be_bytes([*body.first()?, *body.get(1)?])),
            0xee if body.starts_with(b"Adobe") => is_rgb = body.get(11) == Some(&0),
            0xda => {
                let mut frame = frame?;
                read_scan(body, &mut frame)?;
                draw_scan(rest, &mut frame, &tables, &codes, restart);
                return Some(image(&frame, is_rgb));
            }
            // The other ways to compress.
            0xc2..=0xcf => return None,
            _ => {}
        }
    }
}

fn read_tables(mut body: &[u8], tables: &mut [[u16; 64]; 4]) -> Option<()> {
    while let [kind, ref rest @ ..] = *body {
        let table = tables.get_mut(usize::from(kind & 15))?;
        let bytes = if kind >> 4 == 0 { 1 } else { 2 };
        for (value, &at) in rest.get(..64 * bytes)?.chunks(bytes).zip(&ZIGZAG) {
            table[at] = value.iter().fold(0, |n, &b| n << 8 | u16::from(b));
        }
        body = &rest[64 * bytes..];
    }
    Some(())
}

fn read_codes(mut body: &[u8], codes: &mut [[Code; 4]; 2]) -> Option<()> {
    while let [kind, ref rest @ ..] = *body {
        let counts = rest.get(..16)?;
        let len = counts.iter().map(|&n| usize::from(n)).sum::<usize>();
        let values = rest.get(16..16 + len)?;
        *codes.get_mut(usize::from(kind >> 4))?.get_mut(usize::from(kind & 15))? = Code::new(counts, values);
        body = &rest[16 + len..];
    }
    Some(())
}

fn read_frame(body: &[u8]) -> Option<Frame> {
    let [8, h1, h2, w1, w2, count, ref rest @ ..] = *body else { return None };
    let (width, height) =
        (usize::from(u16::from_be_bytes([w1, w2])), usize::from(u16::from_be_bytes([h1, h2])));
    let components: Vec<Component> = rest
        .as_chunks::<3>()
        .0
        .iter()
        .take(usize::from(count))
        .map(|c| Component {
            id: c[0],
            across: usize::from(c[1] >> 4),
            down: usize::from(c[1] & 15),
            table: usize::from(c[2] & 3),
            codes: (0, 0),
            last: 0,
            stride: 0,
            samples: Vec::new(),
        })
        .collect();
    let good = components.iter().all(|c| (1..=4).contains(&c.across) && (1..=4).contains(&c.down));
    let known = matches!(components.len(), 1 | 3) && components.len() == usize::from(count);
    (good && known && width > 0 && height > 0).then_some(Frame { width, height, components })
}

/// The scan's own head: which codes each component has. All have to be in it.
fn read_scan(body: &[u8], frame: &mut Frame) -> Option<()> {
    let (count, rest) = body.split_first()?;
    if usize::from(*count) != frame.components.len() {
        return None;
    }
    for of in rest.as_chunks::<2>().0.iter().take(usize::from(*count)) {
        let component = frame.components.iter_mut().find(|c| c.id == of[0])?;
        component.codes = (usize::from(of[1] >> 4 & 3), usize::from(of[1] & 3));
    }
    Some(())
}

fn draw_scan(
    data: &[u8],
    frame: &mut Frame,
    tables: &[[u16; 64]; 4],
    codes: &[[Code; 4]; 2],
    restart: usize,
) {
    // With one component a unit is one block, whatever it says.
    if let [one] = frame.components.as_mut_slice() {
        (one.across, one.down) = (1, 1);
    }
    let across = frame.components.iter().map(|c| c.across).max().unwrap_or(1);
    let down = frame.components.iter().map(|c| c.down).max().unwrap_or(1);
    let (columns, rows) = (frame.width.div_ceil(8 * across), frame.height.div_ceil(8 * down));
    for c in &mut frame.components {
        c.stride = 8 * c.across * columns;
        c.samples = vec![128; c.stride * 8 * c.down * rows];
    }
    let waves = waves();
    let mut bits = Bits { data, at: 0, bits: 0, count: 0, beyond: 0 };
    for unit in 0..columns * rows {
        if restart > 0 && unit > 0 && unit % restart == 0 {
            // On to the marker, which stands on a byte of its own.
            let marker =
                data[bits.at..].windows(2).position(|w| w[0] == 0xff && (0xd0..0xd8).contains(&w[1]));
            let Some(marker) = marker else { return };
            bits = Bits { data, at: bits.at + marker + 2, bits: 0, count: 0, beyond: 0 };
            frame.components.iter_mut().for_each(|c| c.last = 0);
        }
        for c in &mut frame.components {
            for block in 0..c.across * c.down {
                let x = 8 * (unit % columns * c.across + block % c.across);
                let y = 8 * (unit / columns * c.down + block / c.across);
                let Some(values) = read_block(&mut bits, c, tables, codes) else { return };
                put_block(&values, &waves, &mut c.samples[y * c.stride + x..], c.stride);
            }
        }
        if bits.beyond > 8 {
            return;
        }
    }
}

/// A block's coefficients in their places, multiplied by the table's.
fn read_block(
    bits: &mut Bits,
    c: &mut Component,
    tables: &[[u16; 64]; 4],
    codes: &[[Code; 4]; 2],
) -> Option<[f32; 64]> {
    let (table, first, others) = (&tables[c.table], &codes[0][c.codes.0], &codes[1][c.codes.1]);
    let mut values = [0.0; 64];
    let len = u32::from(bits.value(first)?);
    if len > 11 {
        return None;
    }
    c.last = (c.last + bits.number(len)).clamp(-0x8000, 0x7fff);
    values[0] = c.last as f32 * f32::from(table[0]);
    let mut at = 1;
    while at < 64 {
        let run = bits.value(others)?;
        let (zeros, len) = (usize::from(run >> 4), u32::from(run & 15));
        if len == 0 && zeros < 15 {
            break;
        }
        at += zeros;
        let place = *ZIGZAG.get(at)?;
        values[place] = bits.number(len) as f32 * f32::from(table[place]);
        at += 1;
    }
    Some(values)
}

/// For each of the 8 places in a row or column what each of its 8 coefficients adds there.
fn waves() -> [[f32; 8]; 8] {
    std::array::from_fn(|x| {
        std::array::from_fn(|n| {
            let angle = (2 * x + 1) as f64 * n as f64 * std::f64::consts::PI / 16.0;
            (angle.cos() / if n == 0 { 8f64.sqrt() } else { 2.0 }) as f32
        })
    })
}

fn put_block(values: &[f32; 64], waves: &[[f32; 8]; 8], to: &mut [u8], stride: usize) {
    let mut rows = [[0.0f32; 8]; 8];
    for (row, values) in rows.iter_mut().zip(values.as_chunks::<8>().0) {
        if values.iter().any(|&v| v != 0.0) {
            *row = std::array::from_fn(|x| waves[x].iter().zip(values).map(|(w, v)| w * v).sum());
        }
    }
    for (y, wave) in waves.iter().enumerate() {
        for x in 0..8 {
            let sum: f32 = wave.iter().zip(&rows).map(|(w, row)| w * row[x]).sum();
            to[y * stride + x] = (sum + 128.0).round() as u8;
        }
    }
}

/// Which two of a component's `count` samples in one direction are nearest to the image's pixel `at`, and how
/// much of the second belongs to it: the component has `own` samples for each `all` pixels.
fn between(at: usize, own: usize, all: usize, count: usize) -> (usize, usize, f32) {
    let place = ((2 * at + 1) * own) as f32 / (2 * all) as f32 - 0.5;
    let first = place.max(0.0).floor();
    let last = count.saturating_sub(1);
    ((first as usize).min(last), (first as usize + 1).min(last), (place - first).max(0.0))
}

fn image(frame: &Frame, is_rgb: bool) -> Image {
    let across = frame.components.iter().map(|c| c.across).max().unwrap_or(1);
    let down = frame.components.iter().map(|c| c.down).max().unwrap_or(1);
    let mut planes = Vec::new();
    for c in &frame.components {
        let (width, height) =
            ((frame.width * c.across).div_ceil(across), (frame.height * c.down).div_ceil(down));
        let columns: Vec<_> = (0..frame.width).map(|x| between(x, c.across, across, width)).collect();
        let row = |y: usize| &c.samples[y * c.stride..][..c.stride];
        let mut plane = Vec::with_capacity(frame.width * frame.height);
        for y in 0..frame.height {
            let (above, below, part) = between(y, c.down, down, height);
            let (above, below) = (row(above), row(below));
            plane.extend(columns.iter().map(|&(left, right, on)| {
                let mix = |a: u8, b: u8, part: f32| f32::from(a) + (f32::from(b) - f32::from(a)) * part;
                let (a, b) = (mix(above[left], above[right], on), mix(below[left], below[right], on));
                (a + (b - a) * part).round() as u8
            }));
        }
        planes.push(plane);
    }
    let mut rgba = Vec::with_capacity(4 * frame.width * frame.height);
    for at in 0..frame.width * frame.height {
        let [r, g, b] = match planes.as_slice() {
            [r, g, b] if is_rgb => [r[at], g[at], b[at]],
            [bright, blue, red] => {
                let (bright, blue, red) =
                    (f32::from(bright[at]), f32::from(blue[at]) - 128.0, f32::from(red[at]) - 128.0);
                let green = bright - 0.344_136 * blue - 0.714_136 * red;
                [bright + 1.402 * red, green, bright + 1.772 * blue].map(|c| c.round() as u8)
            }
            all => [all.first().map_or(128, |grey| grey[at]); 3],
        };
        rgba.extend([r, g, b, 255]);
    }
    Image { width: frame.width, height: frame.height, rgba }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A file with an image 21 by 11 pixels large.
    pub(crate) fn a_jpeg() -> Vec<u8> {
        written((21, 11), &[(1, 1)], 0, |_, x, y| (20 + 7 * x + 3 * y) as f64)
    }

    /// A writer of JPEG images: quantised by 1, with codes of 4 bits for the first coefficient's lengths and
    /// of 8 for the others'.
    struct Writer {
        out: Vec<u8>,
        bits: u64,
        count: u32,
    }

    impl Writer {
        fn segment(&mut self, marker: u8, body: &[u8]) {
            self.out.extend([0xff, marker]);
            self.out.extend((body.len() as u16 + 2).to_be_bytes());
            self.out.extend(body);
        }
        fn put(&mut self, value: u32, count: u32) {
            self.bits = self.bits << count | u64::from(value);
            self.count += count;
            while self.count >= 8 {
                let byte = (self.bits >> (self.count - 8)) as u8;
                self.count -= 8;
                self.out.push(byte);
                if byte == 0xff {
                    self.out.push(0);
                }
            }
        }
        /// Fills the last byte with ones.
        fn flush(&mut self) {
            if self.count > 0 {
                self.put((1 << (8 - self.count)) - 1, 8 - self.count);
            }
            self.count = 0;
        }
        fn number(&mut self, n: i32) -> (u32, u32) {
            let len = 32 - n.unsigned_abs().leading_zeros();
            (len, if n < 0 { (n + (1 << len) - 1) as u32 } else { n as u32 })
        }
    }

    /// The codes of the other coefficients in their order: the end, sixteen zeros, and each run with each length.
    fn others() -> Vec<u8> {
        let runs = (0..16u8).flat_map(|run| (1..=10u8).map(move |len| run << 4 | len));
        [0, 0xf0].into_iter().chain(runs).collect()
    }

    /// An image whose pixels are `of` for each component, place across and down, of which each component has
    /// `factors` in a unit.
    fn written(
        (width, height): (usize, usize),
        factors: &[(usize, usize)],
        restart: usize,
        of: impl Fn(usize, usize, usize) -> f64,
    ) -> Vec<u8> {
        let mut w = Writer { out: vec![0xff, 0xd8], bits: 0, count: 0 };
        w.segment(0xe0, b"JFIF\0");
        w.segment(0xdb, &[&[0][..], &[1; 64]].concat());
        let mut frame = vec![8, 0, height as u8, 0, width as u8, factors.len() as u8];
        let mut scan = vec![factors.len() as u8];
        for (i, (across, down)) in factors.iter().enumerate() {
            frame.extend([i as u8 + 1, (across << 4 | down) as u8, 0]);
            scan.extend([i as u8 + 1, 0]);
        }
        scan.extend([0, 63, 0]);
        w.segment(0xc0, &frame);
        let counts =
            |len: usize, count: u8| (1..=16).map(|n| if n == len { count } else { 0 }).collect::<Vec<u8>>();
        w.segment(
            0xc4,
            &[vec![0x00], counts(4, 12), (0..12).collect(), vec![0x10], counts(8, 162), others()].concat(),
        );
        w.segment(0xdd, &[0, restart as u8]);
        w.segment(0xda, &scan);
        let most = factors.iter().fold((1, 1), |a, b| (a.0.max(b.0), a.1.max(b.1)));
        let (columns, rows) = (width.div_ceil(8 * most.0), height.div_ceil(8 * most.1));
        let mut last = vec![0; factors.len()];
        let waves = waves();
        for unit in 0..columns * rows {
            if restart > 0 && unit > 0 && unit % restart == 0 {
                w.flush();
                w.out.extend([0xff, 0xd0 + ((unit / restart - 1) % 8) as u8]);
                last.fill(0);
            }
            for (i, &(across, down)) in factors.iter().enumerate() {
                for block in 0..across * down {
                    let (left, top) =
                        (unit % columns * across + block % across, unit / columns * down + block / across);
                    let sample = |x: usize, y: usize| of(i, 8 * left + x, 8 * top + y) - 128.0;
                    let coefficient = |place: usize| {
                        let wave = |x: usize, y: usize| f64::from(waves[x][place % 8] * waves[y][place / 8]);
                        let sum: f64 = (0..64).map(|n| sample(n % 8, n / 8) * wave(n % 8, n / 8)).sum();
                        sum.round() as i32
                    };
                    let values: Vec<i32> = ZIGZAG.iter().map(|&place| coefficient(place)).collect();
                    let (len, bits) = w.number(values[0] - last[i]);
                    last[i] = values[0];
                    w.put(len, 4);
                    w.put(bits, len);
                    let mut zeros = 0;
                    for &value in &values[1..] {
                        if value == 0 {
                            zeros += 1;
                            continue;
                        }
                        let (len, bits) = w.number(value);
                        for symbol in
                            vec![0xf0; zeros / 16].into_iter().chain([((zeros % 16) << 4) as u8 | len as u8])
                        {
                            w.put(others().iter().position(|&s| s == symbol).expect("a code") as u32, 8);
                        }
                        w.put(bits, len);
                        zeros = 0;
                    }
                    if zeros > 0 {
                        w.put(0, 8);
                    }
                }
            }
        }
        w.flush();
        w.out.extend([0xff, 0xd9]);
        w.out
    }

    /// The largest difference between a decoded image and what it should be.
    fn off(image: &Image, of: impl Fn(usize, usize) -> [f64; 3]) -> f64 {
        let pixels = image.rgba.chunks(4).enumerate();
        let off = pixels.flat_map(|(i, p)| {
            let should = of(i % image.width, i / image.width);
            (0..3)
                .map(move |c| (f64::from(p[c]) - should[c].round().clamp(0.0, 255.0)).abs())
                .collect::<Vec<_>>()
        });
        off.fold(0.0, f64::max)
    }

    #[test]
    fn grey() {
        // Of every frequency something: a slope, and dots.
        let of =
            |x: usize, y: usize| (20 + 7 * x + 3 * y + if (x * y).is_multiple_of(5) { 60 } else { 0 }) as f64;
        let data = written((21, 11), &[(1, 1)], 0, |_, x, y| of(x, y).min(255.0));
        let image = decode(&data, (21, 11)).expect("an image");
        assert!(off(&image, |x, y| [of(x, y).min(255.0); 3]) <= 2.0);
        assert_eq!(decode(&data, (20, 11)), None);
    }

    /// Colours with half the samples each way, and marks to start anew at.
    #[test]
    fn colors() {
        let data = written((40, 34), &[(2, 2), (1, 1), (1, 1)], 2, |i, x, y| match i {
            0 => (100 + 2 * x + y) as f64,
            1 => 90.0,
            _ => (120 + 2 * x + y) as f64,
        });
        let image = decode(&data, (40, 34)).expect("an image");
        let of = |x: usize, y: usize| {
            // A slope is as straight between the samples as on them.
            let (x, y) = (x as f64, y as f64);
            let bright = 100.0 + 2.0 * x + y;
            let (blue, red) = (90.0 - 128.0, 120.0 + 2.0 * (x / 2.0 - 0.25) + y / 2.0 - 0.25 - 128.0);
            [bright + 1.402 * red, bright - 0.344_136 * blue - 0.714_136 * red, bright + 1.772 * blue]
        };
        // At the edges there is no sample beyond.
        assert!(off(&image, of) <= 4.0, "{}", off(&image, of));
    }

    /// One that breaks off keeps what came before, and is grey after it.
    #[test]
    fn cut_off() {
        let data = written((64, 64), &[(1, 1)], 0, |_, x, y| ((3 * x + y) % 256) as f64);
        let image = decode(&data[..data.len() / 2], (64, 64)).expect("an image");
        assert!(image.rgba[0] <= 2 && image.rgba[4 * 64 * 64 - 4] == 128);
        for len in 0..300.min(data.len()) {
            decode(&data[..len], (64, 64));
        }
    }
}
