//! A drawn picture is a pile of layers: pixels, and texts, which the application draws in its own fonts and
//! in the sharpness it has. What is drawn after a text and does not touch it goes below it, so that few
//! pictures have more than two.

use super::{Image, MOST_PIXELS, Rect};
use crate::format::{CharFormat, Rgb};

/// The most texts of a picture that are drawn: a damaged one may have millions.
const MOST_TEXTS: usize = 20_000;

/// How many texts are looked at one by one, whether something touches them; more count as one.
const ONE_BY_ONE: usize = 200;

/// A picture in layers, the lowest first.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Picture {
    /// Its size in points.
    pub width: usize,
    pub height: usize,
    pub layers: Vec<Layer>,
}

/// So many times as sharp as the screen's 72 dots an inch is a picture with text drawn as pixels.
const SHARP_TEXT: f64 = 4.0;

impl Picture {
    /// How many pixels a point takes to show all there is in it: 1, more for a photograph of its own
    /// sharpness or for text; but no more than make [`MOST_PIXELS`], or 8192 across or down.
    pub fn density(&self) -> f64 {
        let own = self.layers.iter().map(|layer| match layer {
            Layer::Paint { place: [.., across, down], image }
            | Layer::Invert { place: [.., across, down], image } => {
                let along = |pixels: usize, points: usize| pixels as f64 / points.max(1) as f64;
                along(image.width, *across).max(along(image.height, *down))
            }
            Layer::Text(_) => SHARP_TEXT,
        });
        let (width, height) = (self.width.max(1) as f64, self.height.max(1) as f64);
        let most = (MOST_PIXELS as f64 / (width * height)).sqrt().min(8192.0 / width.max(height));
        own.fold(1.0, f64::max).min(most)
    }
}

/// The `place` of pixels is their left, top, width and height in points of the picture.
#[derive(Clone, Debug, PartialEq)]
pub enum Layer {
    /// Pixels, a point each, or more of them if they are a photograph's own.
    Paint {
        place: [usize; 4],
        image: Image,
    },
    /// The same as a mask: what is below its pixels that are not clear becomes its opposite, white black and
    /// black white.
    Invert {
        place: [usize; 4],
        image: Image,
    },
    Text(Text),
}

/// A text in a picture. Places are in points from the picture's top left corner.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Text {
    /// Where it starts, on its baseline.
    pub x: f64,
    pub y: f64,
    /// How many times as wide and as high as its font's size says it is.
    pub scale: [f64; 2],
    /// How wide it is, scaled.
    pub width: f64,
    /// Its words, or its characters if they have room between them, and how far each is from the start,
    /// before scaling.
    pub pieces: Vec<(f64, String)>,
    pub format: CharFormat,
    /// Whether what is below it becomes its opposite, as with [`Layer::Invert`].
    pub inverts: bool,
    /// Top, left, bottom and right of what shows of it, if that is not all.
    pub clip: Option<[f64; 4]>,
}

/// The pile while it is being drawn.
pub(super) struct Pile {
    pub image: Image,
    /// Whether `image` is a mask of what is inverted.
    inverts: bool,
    /// What of `image` was drawn on.
    drawn: Option<Rect>,
    /// The texts above `image`, each with the room it takes.
    texts: Vec<(Text, Rect)>,
    /// The room all of them take.
    room: Rect,
    count: usize,
    layers: Vec<Layer>,
    /// White for what is inverted though it may be on nothing but the paper: goes below all else.
    ground: Option<(Vec<bool>, Rect)>,
    /// How many pixels the layers can have still.
    left: usize,
}

impl Pile {
    pub fn new(width: usize, height: usize) -> Pile {
        Pile {
            image: Image { width, height, rgba: vec![0; 4 * width * height] },
            inverts: false,
            drawn: None,
            texts: Vec::new(),
            room: Rect::default(),
            count: 0,
            layers: Vec::new(),
            ground: None,
            left: 4 * MOST_PIXELS,
        }
    }

    /// Something is to be drawn within `bounds` but outside `hole`, in the image's pixels: over the texts it
    /// touches.
    pub fn over(&mut self, bounds: Rect, hole: Option<Rect>) {
        let touches = |room: &Rect| bounds.meets(*room) && hole.is_none_or(|hole| hole.with(*room) != hole);
        if !self.texts.is_empty()
            && touches(&self.room)
            && (self.texts.len() > ONE_BY_ONE || self.texts.iter().any(|(_, room)| touches(room)))
        {
            self.close();
        }
    }

    /// Puts what was drawn so far away as layers. If there are too many already, the last goes on.
    fn close(&mut self) {
        let drawn = self.drawn.unwrap_or_default();
        let (left, top) = (drawn.left as usize, drawn.top as usize);
        let (width, height) = (drawn.width() as usize, drawn.height() as usize);
        let Some(rest) = self.left.checked_sub(width * height + 1) else { return };
        self.left = rest;
        if self.drawn.take().is_some() {
            let mut rgba = Vec::with_capacity(4 * width * height);
            for row in self.image.rgba.chunks_mut(4 * self.image.width).skip(top).take(height) {
                let row = &mut row[4 * left..4 * (left + width)];
                rgba.extend_from_slice(row);
                row.fill(0);
            }
            let (place, image) = ([left, top, width, height], Image { width, height, rgba });
            self.layers.push(match self.inverts {
                true => Layer::Invert { place, image },
                false => Layer::Paint { place, image },
            });
        }
        self.inverts = false;
        self.layers.extend(self.texts.drain(..).map(|(text, _)| Layer::Text(text)));
    }

    /// Puts an image with pixels of its own over all that is there, to fill `room`, which lies in the
    /// picture. False if there are too many pixels already.
    pub fn photograph(&mut self, room: Rect, image: Image) -> bool {
        self.close();
        let Some(rest) = self.left.checked_sub(image.width * image.height + 1) else { return false };
        // What was there may be too much for a layer.
        if self.drawn.is_some() || !self.texts.is_empty() {
            return false;
        }
        self.left = rest;
        let place = [room.left, room.top, room.width(), room.height()].map(|n| n as usize);
        self.layers.push(Layer::Paint { place, image });
        true
    }

    fn touch(&mut self, x: usize, y: usize) -> usize {
        let (x, y) = (x as i32, y as i32);
        let pixel = Rect { top: y, left: x, bottom: y + 1, right: x + 1 };
        self.drawn = Some(self.drawn.map_or(pixel, |drawn| drawn.with(pixel)));
        4 * (y as usize * self.image.width + x as usize)
    }

    pub fn put(&mut self, x: usize, y: usize, [r, g, b]: super::Color) {
        if self.inverts {
            self.close();
            if self.inverts {
                return;
            }
        }
        let at = self.touch(x, y);
        self.image.rgba[at..at + 4].copy_from_slice(&[r, g, b, 255]);
    }

    pub fn invert(&mut self, x: usize, y: usize) {
        let at = 4 * (y * self.image.width + x);
        let clear = self.image.rgba[at + 3] == 0;
        // What was not drawn on is the paper's white, unless something else is below.
        if clear && !self.inverts && !self.layers.is_empty() {
            self.close();
            self.inverts = self.drawn.is_none();
        }
        self.touch(x, y);
        if self.inverts {
            self.ground(Rect { top: y as i32, left: x as i32, bottom: y as i32 + 1, right: x as i32 + 1 });
        }
        let pixel = &mut self.image.rgba[at..at + 4];
        if self.inverts {
            pixel.copy_from_slice(&if clear { [255; 4] } else { [0; 4] });
        } else {
            pixel.iter_mut().take(3).for_each(|c| *c = if clear { 0 } else { 255 - *c });
            pixel[3] = 255;
        }
    }

    /// Makes the paper white in `r`, which lies in the image.
    fn ground(&mut self, r: Rect) {
        let width = self.image.width;
        let empty = || (vec![false; width * self.image.height], r);
        let (ground, all) = self.ground.get_or_insert_with(empty);
        *all = all.with(r);
        for y in r.top as usize..r.bottom as usize {
            ground[y * width + r.left as usize..y * width + r.right as usize].fill(true);
        }
    }

    /// Whether something was drawn in `r`, which lies in the image.
    fn is_drawn(&self, r: Rect) -> bool {
        let below = |layer: &Layer| match layer {
            Layer::Paint { place, .. } | Layer::Invert { place, .. } => {
                let [left, top, width, height] = place.map(|n| n as i32);
                r.meets(Rect { top, left, bottom: top + height, right: left + width })
            }
            Layer::Text(_) => true,
        };
        let rows = self.image.rgba.chunks(4 * self.image.width.max(1));
        self.layers.iter().any(below)
            || self.texts.iter().any(|(_, room)| r.meets(*room))
            || rows.skip(r.top as usize).take(r.height() as usize).any(|row| {
                row[4 * r.left as usize..4 * r.right as usize].chunks(4).any(|pixel| pixel[3] != 0)
            })
    }

    /// Adds a text that takes `room`, which lies in the image.
    pub fn text(&mut self, mut text: Text, room: Rect) {
        self.count += 1;
        if self.count > MOST_TEXTS {
            return;
        }
        if text.inverts {
            // On nothing it is black.
            text.inverts = self.is_drawn(room);
            text.format.color = if text.inverts { Rgb::WHITE } else { Rgb::BLACK };
        }
        if text.inverts {
            self.ground(room);
        }
        // Texts lie above the pixels they stand among, and a mask is over all that is below it.
        if self.inverts {
            self.close();
        }
        self.room = if self.texts.is_empty() { room } else { self.room.with(room) };
        self.texts.push((text, room));
    }

    /// The last text, if nothing was drawn over it.
    pub fn last(&mut self) -> Option<&mut Text> {
        self.texts.last_mut().map(|(text, _)| text)
    }

    pub fn finish(mut self) -> Picture {
        let (width, height) = (self.image.width, self.image.height);
        self.left = usize::MAX;
        self.close();
        if let Some((ground, all)) = self.ground {
            let (left, top) = (all.left as usize, all.top as usize);
            let (across, down) = (all.width() as usize, all.height() as usize);
            let rows = ground.chunks(width).skip(top).take(down).flat_map(|row| &row[left..left + across]);
            let rgba = rows.flat_map(|&white| if white { [255; 4] } else { [0; 4] }).collect();
            let image = Image { width: across, height: down, rgba };
            self.layers.insert(0, Layer::Paint { place: [left, top, across, down], image });
        }
        Picture { width, height, layers: self.layers }
    }
}
