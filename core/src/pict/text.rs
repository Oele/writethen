//! The text of a picture. The picture says where each text starts and on what baseline; how wide it gets is
//! the font's business, so where the shell's fonts are wider or narrower than the Mac's were, nothing is
//! off but the text itself.

use std::collections::HashMap;

use super::{Color, Drawing, Reader, Rect, Text};
use crate::format::{CharFormat, Rgb, Underline};
use crate::mac_roman;

/// How the next text is drawn.
#[derive(Default)]
pub(super) struct State {
    font: i32,
    /// 0 for the system font's 12 points.
    size: u16,
    face: u8,
    /// None: drawn over what is there, as srcOr does.
    mode: Option<u16>,
    /// The height and width of 1 and of what it becomes.
    ratio: Option<[i32; 4]>,
    /// What each space has more, in points.
    space: f64,
    /// What each other character has more, in the font's sizes.
    each: f64,
    /// Where the last text began: the offsets of the short operations count from it.
    at: (i32, i32),
    /// The fonts the picture names itself; its numbers may mean others elsewhere.
    names: HashMap<i32, String>,
}

/// The narrowest a text is made to stay out of the way of the next, or in the part that shows.
const NARROWEST: f64 = 0.7;

/// How far a text may be over that without being made narrower, in points.
const OVER: f64 = 2.0;

/// Fixed-point numbers of 16 bits before the point and 16 after it.
fn fixed(n: u32) -> f64 {
    f64::from(n as i32) / 65536.0
}

fn rgb(color: Color) -> Rgb {
    let [red, green, blue] = color.map(|c| u16::from(c) * 257);
    Rgb { red, green, blue }
}

impl State {
    fn format(&self, color: Color) -> CharFormat {
        let known =
            || crate::wn2::FONTS.iter().find(|(n, _)| i32::from(*n) == self.font).map(|(_, name)| *name);
        let name = self.names.get(&self.font).map(String::as_str).or_else(known);
        let on = |bit: u8| self.face & bit != 0;
        CharFormat {
            font: name.unwrap_or("Geneva").to_owned(),
            size: if self.size == 0 { 12 } else { self.size.min(2048) },
            bold: on(1),
            italic: on(2),
            underline: if on(4) { Underline::Single } else { Underline::None },
            outline: on(8),
            shadow: on(16),
            condense: on(32),
            extend: on(64),
            color: rgb(color),
            ..CharFormat::default()
        }
    }
}

/// The characters of a text: a Return has no width and no sign, a tab and a zero are as spaces, and what
/// else is no character showed as a box at most.
fn characters(bytes: &[u8]) -> impl Iterator<Item = char> {
    bytes.iter().filter_map(|&b| match b {
        0 | 9 => Some(' '),
        1..0x20 | 0x7f => None,
        _ => Some(mac_roman::decode_byte(b)),
    })
}

impl Drawing<'_> {
    pub(super) fn text_operation(&mut self, r: &mut Reader, code: u16) -> Option<()> {
        let from = self.text.at;
        let to = match code {
            0x28 => r.point()?,
            0x29 => (from.0 + i32::from(r.u8()?), from.1),
            0x2a => (from.0, from.1 + i32::from(r.u8()?)),
            0x2b => (from.0 + i32::from(r.u8()?), from.1 + i32::from(r.u8()?)),
            _ => return self.text_state(r, code),
        };
        let len = usize::from(r.u8()?);
        let bytes = r.take(len)?;
        self.text.at = (to.0.clamp(-super::FAR, super::FAR), to.1.clamp(-super::FAR, super::FAR));
        self.text(bytes);
        Some(())
    }

    fn text_state(&mut self, r: &mut Reader, code: u16) -> Option<()> {
        let text = &mut self.text;
        match code {
            0x03 => text.font = r.i16()?,
            0x04 => text.face = r.u8()?,
            0x05 => text.mode = Some(r.u16()?),
            0x06 => text.space = fixed(r.u32()?),
            0x0d => text.size = r.u16()?,
            0x10 => text.ratio = Some([r.i16()?, r.i16()?, r.i16()?, r.i16()?]),
            0x16 => text.each = f64::from(r.i16()?) / 4096.0,
            _ => {
                let len = usize::from(r.u16()?);
                let mut r = Reader { data: r.take(len)?, at: 0 };
                if code == 0x2d {
                    // The room between characters; the line's room in all, which comes after it, does nothing.
                    text.each = fixed(r.u32()?);
                } else if let (Some(number), Some(len)) = (r.i16(), r.u8()) {
                    let name = r.data.get(r.at..r.at + usize::from(len)).unwrap_or_default();
                    // A damaged picture may name one after the other.
                    if !name.is_empty() && text.names.len() < 1000 {
                        text.names.insert(number, mac_roman::decode(name));
                    }
                }
            }
        }
        Some(())
    }

    fn text(&mut self, bytes: &[u8]) {
        let Some(metrics) = self.metrics else { return };
        let mean = || std::array::from_fn(|i| u8::midpoint(self.fore[i], self.back[i]));
        // The color of the text and of what it stands on, and whether they invert what is there.
        let (color, ground, inverts) = match self.text.mode.unwrap_or(1) {
            49 => (mean(), None, false),
            mode @ 0..=15 => match mode & 7 {
                0 | 7 => (self.fore, Some(self.back), false),
                2 | 6 => (self.fore, None, true),
                3 => (self.back, None, false),
                4 | 5 => (self.back, Some(self.fore), false),
                _ => (self.fore, None, false),
            },
            _ => (self.fore, None, false),
        };
        let format = self.text.format(color);
        let each = self.text.each * f64::from(format.size);
        let mut pieces: Vec<(f64, String)> = Vec::new();
        let (mut width, mut begins) = (0.0, true);
        for c in characters(bytes) {
            if begins {
                pieces.push((width, String::new()));
            }
            if let Some((_, piece)) = pieces.last_mut() {
                piece.push(c);
            }
            width += metrics.advance(&format, c) + if c == ' ' { self.text.space } else { each };
            begins = each != 0.0 || c == ' ' && self.text.space != 0.0;
        }
        if pieces.iter().all(|(_, piece)| piece.trim().is_empty()) && ground.is_none() {
            return;
        }
        let scale = self.text.ratio.map_or([1.0; 2], |[down, across, of_down, of_across]| {
            let part = |n: i32, of: i32| (f64::from(n) / f64::from(of.max(1))).clamp(0.01, 100.0);
            [part(across, of_across), part(down, of_down)]
        });
        let shown = self.in_image(self.shown());
        let origin = self.in_image(Rect::default());
        let (x, y) = (f64::from(self.text.at.0 + origin.left), f64::from(self.text.at.1 + origin.top));
        let mut text = Text { x, y, scale, width: width * scale[0], pieces, format, inverts, clip: None };
        if let Some(last) = self.pile.last().filter(|last| last.y == y && last.x < x) {
            last.fit(x);
        }
        if text.x < f64::from(shown.right) {
            text.fit(f64::from(shown.right));
        }
        let (above, below) = metrics.vertical(&text.format);
        let high = [y - above * scale[1], y + below * scale[1]];
        let to = |n: f64| n.clamp(-1e6, 1e6) as i32;
        let line = Rect {
            top: to(high[0].floor()),
            left: to(x),
            bottom: to(high[1].ceil()),
            right: to((x + text.width).ceil()),
        };
        // Slanted and shadowed letters reach beyond their line.
        let slant = to(f64::from(text.format.size) * scale[0] / 4.0) + 2;
        let room = line.inset(-slant, -2);
        if room.within(shown) != room {
            let [top, left, bottom, right] =
                [shown.top, shown.left, shown.bottom, shown.right].map(f64::from);
            text.clip = Some([top, left, bottom, right]);
        }
        let room = room.within(shown);
        if room.is_empty() {
            return;
        }
        if ground.is_some() || self.text.mode == Some(6) {
            let bounds = line.moved(-origin.left, -origin.top);
            if let Some(shown) = self.begin(bounds, None).filter(|shown| self.may(shown.area())) {
                for (x, y) in
                    (shown.top..shown.bottom).flat_map(|y| (shown.left..shown.right).map(move |x| (x, y)))
                {
                    match ground {
                        Some(color) => self.put(x, y, color),
                        None => self.invert(x, y),
                    }
                }
            }
        }
        self.pile.text(text, room);
    }
}

impl Text {
    /// Makes the text narrower if it would go a little beyond `right`, as it can in a font that is wider
    /// than the picture's was. One much too long was so on the Mac.
    fn fit(&mut self, right: f64) {
        let part = (right - self.x) / self.width.max(1.0);
        if self.width > right - self.x + OVER && part >= NARROWEST {
            self.scale[0] *= part;
            self.width *= part;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::Metrics;
    use crate::pict::{Layer, Picture, layers};

    /// Every character is half as wide as the font is high; with 4 points of each 5 above the baseline.
    struct Even;
    impl Metrics for Even {
        fn advance(&self, format: &CharFormat, _c: char) -> f64 {
            f64::from(format.size) / 2.0
        }
        fn vertical(&self, format: &CharFormat) -> (f64, f64) {
            (f64::from(format.size) * 0.8, f64::from(format.size) * 0.2)
        }
    }

    /// A version 1 picture of 200 by 100 points with these operations, which starts at 10, 20.
    struct Made(Vec<u8>);

    impl Made {
        fn new() -> Made {
            let mut data = vec![0, 0];
            [20i16, 10, 120, 210].iter().for_each(|n| data.extend(n.to_be_bytes()));
            data.extend([0x11, 1]);
            Made(data)
        }
        fn op(mut self, code: u8, words: &[i16]) -> Made {
            self.0.push(code);
            words.iter().for_each(|n| self.0.extend(n.to_be_bytes()));
            self
        }
        fn bytes(mut self, bytes: &[u8]) -> Made {
            self.0.extend(bytes);
            self
        }
        /// A text at a place, or with a short operation's offsets.
        fn text(self, code: u8, words: &[i16], text: &str) -> Made {
            let bytes = crate::mac_roman::encode(text);
            let short = |n: &i16| u8::try_from(*n).expect("a byte");
            let made = match code {
                0x28 => self.op(code, words),
                _ => self.op(code, &[]).bytes(&words.iter().map(short).collect::<Vec<_>>()),
            };
            made.bytes(&[bytes.len() as u8]).bytes(&bytes)
        }
        fn layers(self) -> Picture {
            layers(&self.op(0xff, &[]).0, &Even).expect("a picture")
        }
        /// Its texts; the letters of one are joined, with | between its pieces.
        fn texts(self) -> Vec<(String, Text)> {
            let texts = self.layers().layers.into_iter().filter_map(|layer| match layer {
                Layer::Text(text) => Some(text),
                _ => None,
            });
            let joined = |t: &Text| t.pieces.iter().map(|p| p.1.as_str()).collect::<Vec<_>>().join("|");
            texts.map(|t| (joined(&t), t)).collect()
        }
        fn places(self) -> Vec<(String, f64, f64)> {
            self.texts().into_iter().map(|(text, t)| (text, t.x, t.y)).collect()
        }
    }

    fn at(text: &str, x: f64, y: f64) -> (String, f64, f64) {
        (text.to_owned(), x, y)
    }

    /// The offsets of the short operations count from where the last text began, whatever was drawn or
    /// said between (PT1 moves).
    #[test]
    fn places() {
        let made =
            Made::new().text(0x2b, &[30, 40], "first").text(0x28, &[50, 30], "A").text(0x29, &[60], "B");
        let made = made.text(0x2a, &[16], "C").op(0x20, &[60, 100, 60, 120]).text(0x2b, &[10, 16], "D");
        // Origin moves what is drawn, not where the last text is.
        let made = made.op(0x0c, &[20, 10]).text(0x29, &[0], "E").op(0x0c, &[-20, -10]).text(0x29, &[0], "F");
        let of = |name: &str, x: f64, y: f64| at(name, x - 10.0, y - 20.0);
        let expected =
            [of("first", 30.0, 40.0), of("A", 30.0, 50.0), of("B", 90.0, 50.0), of("C", 90.0, 66.0)];
        let more = [of("D", 100.0, 82.0), of("E", 80.0, 72.0), of("F", 100.0, 82.0)];
        assert_eq!(made.places(), [expected.as_slice(), &more].concat());
    }

    /// The look of a text: fonts by their Mac OS numbers and by the names a picture gives them (PT1 fonts,
    /// names, faces).
    #[test]
    fn looks() {
        let name = [&[0, 8, 0x04, 0xd2, 5][..], b"Times"].concat();
        let made =
            Made::new().text(0x28, &[40, 20], "a").op(0x03, &[21]).op(0x0d, &[9]).op(0x04, &[]).bytes(&[5]);
        let made = made.text(0x28, &[40, 60], "b").op(0x03, &[1234]).text(0x28, &[60, 20], "c");
        let made = made.op(0x2c, &[]).bytes(&name).op(0x0d, &[0]).text(0x28, &[60, 60], "d");
        let texts = made.texts();
        let looks: Vec<_> = texts.iter().map(|(_, t)| (t.format.font.as_str(), t.format.size)).collect();
        assert_eq!(looks, [("Chicago", 12), ("Helvetica", 9), ("Geneva", 9), ("Times", 12)]);
        let styles: Vec<_> = texts.iter().map(|(_, t)| crate::style::style_bits(&t.format)).collect();
        assert_eq!(styles, [0, 5, 5, 5]);
    }

    /// Characters that are none have no room, but a tab and a zero have a space's (PT1 signs).
    #[test]
    fn signs() {
        let made = Made::new().text(0x28, &[40, 20], "a\rb\tc\0d\x7f\x01é");
        assert_eq!(made.places(), [at("ab c dé", 10.0, 20.0)]);
        assert_eq!(Made::new().text(0x28, &[40, 20], "\r").places(), []);
    }

    /// More room in the spaces, and between the other characters in parts of the font's size; TxRatio
    /// stretches all of it (PT1 extra, ratio).
    #[test]
    fn spaces_and_ratio() {
        let row = |made: Made| {
            let (text, t) = made.op(0x0d, &[10]).text(0x28, &[40, 10], "ab c").texts().remove(0);
            (text, t.pieces.iter().map(|p| p.0).collect::<Vec<_>>(), t.width, t.scale)
        };
        let pieces =
            |text: &str, starts: &[f64], width: f64| (text.to_owned(), starts.to_vec(), width, [1.0; 2]);
        assert_eq!(row(Made::new()), pieces("ab c", &[0.0], 20.0));
        assert_eq!(row(Made::new().op(0x06, &[4, 0])), pieces("ab |c", &[0.0, 19.0], 24.0));
        let apart = pieces("a|b| |c", &[0.0, 10.0, 20.0, 25.0], 35.0);
        assert_eq!(row(Made::new().op(0x16, &[0x800])), apart);
        assert_eq!(row(Made::new().op(0x2d, &[8, 0, -0x8000, 30, 0])), apart);
        let wide = ("ab c".to_owned(), vec![0.0], 40.0, [2.0, 1.5]);
        assert_eq!(row(Made::new().op(0x10, &[3, 4, 2, 2])), wide);
    }

    /// A font wider than the picture's: the text gets out of the way of the next and stays in the part that
    /// shows, but not one that is much longer.
    #[test]
    fn fits() {
        let made = Made::new().op(0x0d, &[10]).text(0x28, &[40, 10], "eight ch").text(0x29, &[30], "next");
        let made = made.text(0x28, &[60, 10], "much too long for that").text(0x29, &[30], "next");
        let made = made.op(0x01, &[10, 70, 10, 90, 45]).text(0x28, &[80, 10], "eight ch");
        let widths: Vec<_> = made.texts().iter().map(|(_, t)| (t.width, t.scale)).collect();
        let (narrow, as_is) = ((30.0, [0.75, 1.0]), |width| (width, [1.0; 2]));
        assert_eq!(widths, [narrow, as_is(20.0), as_is(110.0), as_is(20.0), (35.0, [0.875, 1.0])]);
    }

    /// Only what the clip and the frame leave shows; a text of which nothing does is left out (PT1 clipped).
    #[test]
    fn clips() {
        let clip = |made: Made, r: [i16; 4]| made.op(0x01, &[10, r[0], r[1], r[2], r[3]]);
        let made = clip(Made::new(), [30, 20, 38, 60]).text(0x28, &[40, 10], "half of it in it");
        let made = clip(made, [0, 0, 0, 0]).text(0x28, &[60, 10], "none of it");
        let made = clip(made, [0, 0, 300, 300]).text(0x28, &[60, 180], "over the edge of it").text(
            0x28,
            &[80, 40],
            "in",
        );
        let clips: Vec<_> = made.texts().into_iter().map(|(text, t)| (text, t.clip)).collect();
        let of = |text: &str, clip| (text.to_owned(), clip);
        assert_eq!(
            clips,
            [
                of("half of it in it", Some([10.0, 10.0, 18.0, 50.0])),
                of("over the edge of it", Some([0.0, 0.0, 100.0, 200.0])),
                of("in", None)
            ]
        );
    }

    /// The layers as text: what each is and where, and of pixels their colours.
    fn piled(made: Made) -> Vec<String> {
        let colors = |image: &crate::pict::Image| {
            let mut all: Vec<_> = image
                .rgba
                .chunks(4)
                .map(|p| if p[3] == 0 { "clear" } else { ["black", "white"][usize::from(p[0] / 255)] })
                .collect();
            all.sort_unstable();
            all.dedup();
            all.join("+")
        };
        let of = |layer: &Layer| match layer {
            Layer::Paint { place: [left, top, ..], image } => {
                format!("{left},{top} {}x{} {}", image.width, image.height, colors(image))
            }
            Layer::Invert { place: [left, top, ..], image } => {
                format!("invert {left},{top} {}x{}", image.width, image.height)
            }
            Layer::Text(t) => {
                let color = if t.format.color == Rgb::BLACK { "black" } else { "white" };
                format!("{}{color} {}", if t.inverts { "inverting " } else { "" }, t.pieces[0].1)
            }
        };
        made.layers().layers.iter().map(of).collect()
    }

    /// Texts lie above the pixels that were there before them, and below those that touch them later;
    /// what does not touch them goes with the first (PT1 order).
    #[test]
    fn piles() {
        let made = Made::new().op(0x31, &[30, 20, 50, 60]).text(0x28, &[45, 25], "over");
        // Far away, and a frame around it: with the box before it.
        let made = made.op(0x31, &[100, 20, 110, 60]).op(0x30, &[25, 15, 55, 80]);
        assert_eq!(piled(made), ["5,5 65x85 black+clear", "black over"]);
        let made = Made::new().text(0x28, &[45, 25], "under").op(0x32, &[30, 20, 50, 40]);
        assert_eq!(
            piled(made.text(0x28, &[80, 25], "next")),
            ["black under", "10,10 20x20 white", "black next"]
        );
        // Inverted text and paper: the paper is white, whatever the picture lies on.
        let made = Made::new().text(0x28, &[45, 25], "turned").op(0x33, &[30, 20, 50, 40]);
        assert_eq!(piled(made), ["10,10 20x20 white", "black turned", "invert 10,10 20x20"]);
    }

    /// The transfer modes of text, and the box behind it (PT1 modes).
    #[test]
    fn modes() {
        let of =
            |mode: i16| piled(Made::new().op(0x0d, &[10]).op(0x05, &[mode]).text(0x28, &[48, 30], "mode"));
        assert_eq!(of(0), ["20,20 20x10 white", "black mode"]);
        for or in [1, 9, 36] {
            assert_eq!(of(or), ["black mode"]);
        }
        assert_eq!((of(2), of(3)), (vec!["black mode".to_owned()], vec!["white mode".to_owned()]));
        assert_eq!(of(4), ["20,20 20x10 black", "white mode"]);
        let made = Made::new().op(0x31, &[30, 20, 60, 100]).op(0x05, &[2]).text(0x28, &[48, 30], "xor");
        let piled = piled(made);
        assert_eq!((piled.len(), piled[2].as_str()), (3, "inverting white xor"));
    }

    /// Damaged or endless pictures of texts draw what there is.
    #[test]
    fn damaged() {
        let first = Made::new().text(0x28, &[40, 20], "x");
        let long = (0..30_000).fold(first, |made, _| made.text(0x29, &[0], "x"));
        assert_eq!(long.layers().layers.len(), 20_000);
        let mut cut = Made::new().text(0x28, &[40, 20], "whole").text(0x28, &[60, 20], "cut off").0;
        cut.truncate(cut.len() - 2);
        assert_eq!(layers(&cut, &Even).expect("a picture").layers.len(), 1);
        // Texts and boxes over each other by turns: no more layers than the pixels allow.
        let turns = (0..2000)
            .fold(Made::new(), |made, _| made.op(0x31, &[20, 10, 120, 210]).text(0x28, &[60, 20], "x"));
        assert!(turns.layers().layers.len() <= 4000);
    }

    /// The texts of PT1 begin and end where WriteNow's do. `ink.txt` has for each its place, and the first
    /// and last column of ink in the ten rows above its baseline, as measured on the photographs.
    #[test]
    fn lab_places() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let read = |name: &str| std::fs::read(format!("{lab}/{name}")).expect(name);
        let metrics = String::from_utf8(read("metrics.txt")).unwrap();
        let metrics = crate::layout::ScreenMetrics::parse(&metrics);
        let ink = String::from_utf8(read("docs/PT1/ink.txt")).unwrap();
        let (mut seen, mut failures) = (0, Vec::new());
        for line in ink.lines() {
            let (name, places) = line.split_once(' ').unwrap();
            let places: Vec<f64> = places.split(' ').map(|n| n.parse().unwrap()).collect();
            let [x, y, first, last] = places[..] else { panic!("{line}") };
            // A file begins with 512 bytes of its maker's.
            let file = read(&format!("docs/PT1/{name}.pict"));
            let drawn = layers(&file[512..], &metrics).expect(name);
            let text = drawn.layers.iter().find_map(|layer| match layer {
                Layer::Text(t) if (t.x, t.y) == (x, y) => Some(t),
                _ => None,
            });
            let text = text.expect(line);
            // Without the room after the last character.
            let (at, end) = text.pieces.last().unwrap();
            let end: f64 = end.chars().map(|c| metrics.advance(&text.format, c)).sum();
            let width = text.scale[0] * (at + end);
            // A stretched text has the widths of a larger font, and an italic letter leans over its room.
            let (less, more) = if text.scale[0] == 1.0 { (3.5, 4.5) } else { (3.0 + 0.05 * width, 1.0) };
            if !(0.0..=3.0).contains(&(first - x)) || !(-less..=more).contains(&(last - x - width)) {
                failures.push(format!("{line}: {width}"));
            }
            seen += 1;
        }
        assert!(failures.is_empty() && seen > 100, "{} of {seen}:\n{}", failures.len(), failures.join("\n"));
    }
}
