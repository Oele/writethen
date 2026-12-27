//! Pictures of a .docx, in drawings of today (ECMA-376 part 1, 20 and 21) and of before 2010 (part 4, 19), and
//! what stands in the text for those that cannot be shown.
//!
//! JPEG files stay as they are, in a QuickDraw picture around them. Others a shell decodes, which can do that anyhow.
//! The drawings of Windows, WMF and EMF, no system but that one knows; of 305 of them in files to test with, four
//! were nothing but an image. Words say what was there.

use std::collections::HashMap;
use std::sync::Arc;

use super::Package;
use crate::docx::xml::{Element, Node, Ns};
use crate::docx::{POINT, ending};
use crate::graphic::Graphic;
use crate::of_word::MadeOf;
use crate::rtf_read::Image;

/// The largest side of a picture, in points.
const LARGEST: f64 = 5000.0;
/// All pictures of a file together, in bytes.
const MOST_BYTES: usize = 512 << 20;
/// Letters of a picture's description.
const LONGEST: usize = 300;

/// How a picture is turned: quarters of a turn to the right, after it was flipped across or down.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(super) struct Turn {
    quarters: u8,
    across: bool,
    down: bool,
}

/// An image that the shell is to decode, for [`super::read`].
pub struct Wanted {
    pub bytes: Vec<u8>,
    turn: Turn,
}

impl Wanted {
    /// The picture that [`super::read`] takes, of the image as the shell decoded it. It may have fewer pixels than the
    /// file.
    pub fn graphic(&self, image: &Image) -> Option<Graphic> {
        let (width, height) = (image.width, image.height);
        // Without a size on paper a pixel is three quarters of a point, as today.
        let points = |pixels: usize| (pixels as f64 * 0.75).round().clamp(1.0, LARGEST) as u16;
        if self.turn == Turn::default() {
            return Graphic::from_rgba(width, height, &image.rgba, (points(width), points(height)));
        }
        if image.rgba.len() != 4 * width * height {
            return None;
        }
        let on_side = self.turn.quarters % 2 == 1;
        let (across, down) = if on_side { (height, width) } else { (width, height) };
        let mut rgba = Vec::with_capacity(image.rgba.len());
        for y in 0..down {
            for x in 0..across {
                let (mut from_x, mut from_y) = match self.turn.quarters {
                    0 => (x, y),
                    1 => (y, height - 1 - x),
                    2 => (width - 1 - x, height - 1 - y),
                    _ => (width - 1 - y, x),
                };
                from_x = if self.turn.across { width - 1 - from_x } else { from_x };
                from_y = if self.turn.down { height - 1 - from_y } else { from_y };
                let at = 4 * (from_y * width + from_x);
                rgba.extend_from_slice(&image.rgba[at..at + 4]);
            }
        }
        Graphic::from_rgba(across, down, &rgba, (points(across), points(down)))
    }
}

/// The pictures in a file: those that a shell is to decode are numbered in the order they come in.
#[derive(Default)]
pub(super) struct Pictures<'p> {
    decoded: &'p [Option<Graphic>],
    /// Each as it is by itself; None for one that cannot be shown.
    known: HashMap<(String, Turn), Option<Graphic>>,
    /// The images for the shell, if that is what the file is read for, and how many there have been.
    pub(super) wanted: Option<Vec<Wanted>>,
    count: usize,
    /// How many bytes all of them have.
    bytes: usize,
    /// The files that a shell decoded: [`crate::of_word::WordFile::pictures`].
    pub(super) made_of: Vec<MadeOf>,
}

impl<'p> Pictures<'p> {
    pub(super) fn new(decoded: &'p [Option<Graphic>]) -> Pictures<'p> {
        Pictures { decoded, ..Pictures::default() }
    }

    /// The picture in the part of this name.
    fn get(&mut self, package: &Package, name: &str, turn: Turn) -> Option<Graphic> {
        let key = (name.to_owned(), turn);
        if let Some(known) = self.known.get(&key) {
            return known.clone();
        }
        let bytes = package.part(name).unwrap_or_default();
        let is_ours = package.ours && name.ends_with(".pict");
        self.bytes += bytes.len();
        let picture = match () {
            () if self.bytes > MOST_BYTES => None,
            // As a document of WriteNow's has it, whatever it is. How large it is, is said where it stands.
            () if is_ours => Some(Graphic::new(1, 1, bytes)),
            () => self.read(bytes, turn),
        };
        self.known.insert(key, picture.clone());
        picture
    }

    /// A picture where it stands; None for one that cannot be shown.
    pub(super) fn placed(&mut self, package: &Package, place: &Place) -> Option<Graphic> {
        let original = place.original.as_ref().filter(|_| package.ours);
        let (picture, turn) = match original.and_then(|name| self.get(package, name, Turn::default())) {
            Some(picture) => {
                if place.is_made {
                    self.is_made_of(&picture, package.part(&place.name).unwrap_or_default());
                }
                (picture, Turn::default())
            }
            None => (self.get(package, &place.name, place.turn)?, place.turn),
        };
        let [top, left, bottom, right] = picture.frame();
        let mut size = place.size.unwrap_or([right - left, bottom - top]);
        let [mut top, mut left, mut bottom, mut right] = place.crop;
        if turn.across {
            (left, right) = (right, left);
        }
        if turn.down {
            (top, bottom) = (bottom, top);
        }
        for _ in 0..turn.quarters {
            (top, right, bottom, left) = (left, top, right, bottom);
        }
        if turn.quarters % 2 == 1 && place.size.is_some() {
            size.swap(0, 1);
        }
        let [width, height] = size.map(|side| side.round().clamp(1.0, LARGEST));
        // How large all of it is, and what is cut off at its near and at its far side.
        let whole = |shown: f64, near: f64, far: f64| {
            let some = near.abs() < 100.0 && far.abs() < 100.0 && near + far < 0.999;
            let (near, far) = if some { (near, far) } else { (0.0, 0.0) };
            let whole = (shown / (1.0 - near - far)).round().clamp(1.0, 32_000.0);
            let near = (near * whole).round();
            (whole as u16, near as i32, (whole - near - shown) as i32)
        };
        let ((all_across, left, right), (all_down, top, bottom)) =
            (whole(width, left, right), whole(height, top, bottom));
        let picture = picture.sized(all_across, all_down);
        let cut = [top, left, bottom, right];
        Some(if cut == [0; 4] { picture } else { picture.cropped(cut) })
    }

    fn read(&mut self, bytes: Vec<u8>, turn: Turn) -> Option<Graphic> {
        if turn == Turn::default() {
            // Files of QuickDraw's begin with 512 bytes for programs' own use.
            for pict in [Some(&bytes[..]), bytes.get(512..)].into_iter().flatten() {
                if let Some((width, height)) = crate::pict::size(pict) {
                    let [width, height] = [width, height].map(|n| n.clamp(1, LARGEST as usize) as u16);
                    return Some(Graphic::new(width, height, pict.to_vec()));
                }
            }
            if let Some(size) = crate::pict::jpeg_size(&bytes) {
                let points = |pixels: u16| (f64::from(pixels) * 0.75).round().clamp(1.0, LARGEST) as u16;
                return Graphic::from_jpeg(&bytes, (points(size.0), points(size.1)));
            }
        }
        ending(&bytes)?;
        self.count += 1;
        if let Some(wanted) = &mut self.wanted {
            wanted.push(Wanted { bytes: unturned(bytes), turn });
            return None;
        }
        let picture = self.decoded.get(self.count - 1)?.clone()?;
        // One that was turned here is none that the file has.
        if turn == Turn::default() {
            self.is_made_of(&picture, bytes);
        }
        Some(picture)
    }

    fn is_made_of(&mut self, picture: &Graphic, file: Vec<u8>) {
        let pict = picture.shared_pict();
        if self.made_of.iter().all(|(made, _)| !Arc::ptr_eq(made, &pict)) {
            self.made_of.push((pict, file.into()));
        }
    }
}

/// A JPEG file without what a camera says of how it was held: Word takes no notice of that, and says itself how the
/// picture is turned.
fn unturned(mut bytes: Vec<u8>) -> Vec<u8> {
    let mut at = 2;
    while let Some([0xff, marker, high, low, rest @ ..]) =
        bytes.get(at..).filter(|_| bytes.starts_with(b"\xff\xd8"))
    {
        let end = at + 2 + usize::from(u16::from_be_bytes([*high, *low]));
        if *marker == 0xda {
            break;
        }
        if *marker == 0xe1 && rest.starts_with(b"Exif") && end <= bytes.len() {
            bytes.drain(at..end);
        } else {
            at = end;
        }
    }
    bytes
}

/// A drawing while it is read.
#[derive(Clone, Debug)]
pub(super) struct Drawing {
    /// How large it is, in points.
    size: Option<[f64; 2]>,
    /// How large in points is what the group it is in has as one.
    scale: [f64; 2],
    /// It does not stand in a line of the text.
    pub(super) floats: bool,
    /// What somebody wrote about it for those who cannot see it.
    pub(super) about: Option<String>,
    /// The program that made it, as Windows has its name.
    program: Option<String>,
    /// What else it is: a chart.
    kind: Option<&'static str>,
    /// How much of it could not be shown.
    pub(super) missing: usize,
}

impl Default for Drawing {
    fn default() -> Drawing {
        Drawing {
            size: None,
            scale: [1.0; 2],
            floats: false,
            about: None,
            program: None,
            kind: None,
            missing: 0,
        }
    }
}

/// A picture in a drawing: its part, how it stands and how large it is.
#[derive(Debug, Default)]
pub(super) struct Place {
    name: String,
    /// The picture that it is a form of, in WriteThen's own files.
    original: Option<String>,
    /// And it was made of this one.
    is_made: bool,
    turn: Turn,
    size: Option<[f64; 2]>,
    /// The parts of it that are cut off at the top, left, bottom and right.
    crop: [f64; 4],
}

fn number(e: &Element, name: &str) -> Option<f64> {
    e.get(name)?.trim().parse().ok().filter(|n: &f64| n.is_finite())
}

impl Drawing {
    /// Takes what an element says of the drawing.
    pub(super) fn takes(&mut self, e: &Element) {
        match (e.ns, e.name) {
            (Ns::Wp, "anchor") => self.floats = true,
            (Ns::Wp, "extent") => self.size = pair(e, ["cx", "cy"]).map(|size| size.map(|n| n / POINT)),
            (Ns::Wp, "docPr") => {
                let said = |name: &str| e.get(name).filter(|t| !t.trim().is_empty()).map(str::to_owned);
                self.about = said("descr").or_else(|| said("title"));
            }
            (Ns::V, _) => {
                let style = e.get("style").unwrap_or_default();
                let measure = |wanted: &str, scale: f64| {
                    let named =
                        |part: &&str| part.split_once(':').is_some_and(|(name, _)| name.trim() == wanted);
                    let (_, value) = style.split(';').find(named)?.split_once(':')?;
                    points(value.trim(), scale).filter(|n| *n > 0.0)
                };
                let size = [measure("width", self.scale[0]), measure("height", self.scale[1])];
                if let [Some(width), Some(height)] = size {
                    self.size = Some([width, height]);
                    if e.name == "group" {
                        // Measures in it have no unit.
                        let of = e.get("coordsize").and_then(|s| s.split_once(','));
                        let of = of.and_then(|(x, y)| Some([x.trim().parse().ok()?, y.trim().parse().ok()?]));
                        self.scale = scaled([width, height], of.unwrap_or([1000.0; 2]));
                    }
                }
                self.about =
                    e.get("alt").filter(|t| !t.trim().is_empty()).map(str::to_owned).or(self.about.take());
            }
            (Ns::O, "OLEObject") => self.program = e.get("ProgID").map(str::to_owned),
            _ => {}
        }
    }

    pub(super) fn scale(&self) -> [f64; 2] {
        self.scale
    }

    /// What is in a group is measured by its own rule, until [`Self::end_group`].
    pub(super) fn group(&mut self, properties: &Node) {
        let Some(place) = properties.child_in(Ns::A, "xfrm") else { return };
        let sides = |name: &str| place.child(name).and_then(|n| pair(n, ["cx", "cy"]));
        if let (Some(size), Some(of)) = (sides("ext"), sides("chExt")) {
            let [x, y] = scaled(size, of);
            self.scale = [self.scale[0] * x, self.scale[1] * y];
        }
    }

    pub(super) fn end_group(&mut self, scale: [f64; 2]) {
        self.scale = scale;
    }

    /// Where a picture of today stands: a `pic:pic`.
    pub(super) fn picture(&self, node: &Node, part: impl Fn(&str) -> Option<String>) -> Option<Place> {
        let fill = node.child("blipFill")?;
        let mut place = self.blip(fill.child_in(Ns::A, "blip")?, part)?;
        if let Some(crop) = fill.child_in(Ns::A, "srcRect") {
            let side = |name: &str| {
                let value = crop.get(name)?.trim();
                let part = match value.strip_suffix('%') {
                    Some(n) => n.parse::<f64>().ok()? / 100.0,
                    None => value.parse::<f64>().ok()? / 100_000.0,
                };
                part.is_finite().then_some(part)
            };
            place.crop = ["t", "l", "b", "r"].map(|name| side(name).unwrap_or(0.0));
        }
        if let Some(form) = node.child("spPr").and_then(|n| n.child_in(Ns::A, "xfrm")) {
            let on = |name: &str| form.get(name).is_some_and(|v| matches!(v, "1" | "true"));
            // In sixty thousandths of a degree. What is turned a little stands as if it was not.
            let turned = number(form, "rot").unwrap_or(0.0) / 5_400_000.0;
            let near = turned.round();
            let quarters = if (turned - near).abs() < 0.12 { near.rem_euclid(4.0) as u8 } else { 0 };
            place.turn = Turn { quarters, across: on("flipH"), down: on("flipV") };
            // In a group the drawing's size is that of the whole.
            let own = form.child_in(Ns::A, "ext").and_then(|n| pair(n, ["cx", "cy"]));
            let in_group = self.scale != [1.0; 2];
            if let Some([width, height]) = own.filter(|_| in_group || self.size.is_none()) {
                place.size = Some([width * self.scale[0] / POINT, height * self.scale[1] / POINT]);
            }
        }
        Some(place)
    }

    /// The same of an `a:blip` by itself, with which a shape is filled.
    pub(super) fn blip(&self, node: &Node, part: impl Fn(&str) -> Option<String>) -> Option<Place> {
        let own = node.child("extLst").into_iter().flat_map(|n| &n.children).flat_map(|n| &n.children);
        let mut own = own.filter(|n| n.is(Ns::Own, "original"));
        let own = own.find_map(|n| Some((part(n.get_in(Ns::R, "embed")?)?, n.get("made").is_some())));
        let (original, is_made) = own.map_or((None, false), |(name, made)| (Some(name), made));
        // One that is a file elsewhere has no part.
        let name = node.get_in(Ns::R, "embed").and_then(part).unwrap_or_default();
        Some(Place { name, original, is_made, size: self.size, ..Place::default() })
    }

    /// The same of a `v:imagedata`.
    pub(super) fn old(&self, e: &Element, part: impl Fn(&str) -> Option<String>) -> Place {
        let id =
            ["id", "pict"].into_iter().find_map(|name| e.get_in(Ns::R, name)).or(e.get_in(Ns::O, "relid"));
        // Parts of one, or of 65536 with an f behind them.
        let side = |name: &str| {
            let value = e.get(name)?.trim();
            let part = match value.strip_suffix('f') {
                Some(n) => n.parse::<f64>().ok()? / 65536.0,
                None => value.parse().ok()?,
            };
            part.is_finite().then_some(part)
        };
        let crop = ["croptop", "cropleft", "cropbottom", "cropright"].map(|name| side(name).unwrap_or(0.0));
        let name = id.and_then(part).unwrap_or_default();
        Place { name, size: self.size, crop, ..Place::default() }
    }

    /// It is a chart with this title.
    pub(super) fn is_chart(&mut self, title: String) {
        self.kind = Some("Chart");
        self.about = Some(title).filter(|t| !t.trim().is_empty()).or(self.about.take());
        self.missing += 1;
    }

    /// The words that stand for what cannot be shown.
    pub(super) fn words(&self) -> String {
        let program = self.program.as_deref().map(|p| p.split('.').next().unwrap_or(p));
        let (kind, program) = match (self.kind, program) {
            (Some(kind), _) => (kind, None),
            (_, None) => ("Picture", None),
            (_, Some(p)) if p.starts_with("Equation") => ("Formula", None),
            (_, Some("Package")) => ("Object", None),
            (_, program) => ("Object", program),
        };
        let about = self.about.as_deref().or(program).unwrap_or_default();
        let about: Vec<&str> = about.split_whitespace().collect();
        match about.join(" ").chars().take(LONGEST).collect::<String>() {
            about if about.is_empty() => format!("[{kind}]"),
            about => format!("[{kind}: {about}]"),
        }
    }
}

fn pair(e: &Element, names: [&str; 2]) -> Option<[f64; 2]> {
    let [Some(x), Some(y)] = names.map(|name| number(e, name).filter(|n| *n > 0.0)) else { return None };
    Some([x, y])
}

/// How large one of the measures is in which `size` is `of`.
fn scaled(size: [f64; 2], of: [f64; 2]) -> [f64; 2] {
    [0, 1].map(|k| if of[k] > 0.0 { size[k] / of[k] } else { 1.0 })
}

/// A measure of a style, as "12.5pt" or "2in", in points; one without a unit is a group's own.
fn points(value: &str, scale: f64) -> Option<f64> {
    let end = value.find(|c: char| c.is_ascii_alphabetic() || c == '%').unwrap_or(value.len());
    let (n, unit) = value.split_at(end);
    let n: f64 = n.trim().parse().ok().filter(|n: &f64| n.is_finite())?;
    Some(match unit {
        "" => n * scale,
        "pt" => n,
        "in" => n * 72.0,
        "cm" => n * 72.0 / 2.54,
        "mm" => n * 7.2 / 2.54,
        "pc" => n * 12.0,
        "px" => n * 0.75,
        _ => return None,
    })
}
