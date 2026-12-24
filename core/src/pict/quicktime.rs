//! QuickTime's compressed images in a picture (operation 0x8200, Inside Macintosh: QuickTime, "Image
//! Compression Manager"): where the image goes, what of it, and an image description before its data.

use super::{Image, MOST_PIXELS, Reader, Rect, Region, jpeg};

pub(super) struct Photograph<'a> {
    /// Where in the picture it goes, and which part of it.
    pub target: Rect,
    pub source: Rect,
    /// What of the target shows.
    pub mask: Option<Region>,
    pub size: (usize, usize),
    data: &'a [u8],
}

impl<'a> Photograph<'a> {
    /// None for a codec other than JPEG.
    pub fn read(r: &mut Reader<'a>) -> Option<Photograph<'a>> {
        r.u16()?; // version
        // A matrix of three rows of three: 16 bits after the point, but 30 in the last column.
        let mut matrix = [0.0; 9];
        for m in &mut matrix {
            *m = f64::from(r.u32()? as i32) / 65536.0;
        }
        let [across, turned, _, turned_too, down, _, x, y, _] = matrix;
        let matte = r.u32()?;
        r.rect()?;
        r.u16()?; // transfer mode
        let source = r.rect()?;
        r.u32()?; // accuracy
        let mask = r.u32()? as usize;
        if matte > 0 {
            // It has a description of its own, whose length comes first.
            let description = r.u32()? as usize;
            r.take(description.checked_sub(4)?.checked_add(matte as usize)?)?;
        }
        let mask = if mask > 0 { Region::read(&mut Reader { data: r.take(mask)?, at: 0 }) } else { None };
        let description = r.u32()? as usize;
        let mut d = Reader { data: r.take(description.checked_sub(4)?)?, at: 0 };
        let codec = d.take(4)?;
        d.take(24)?;
        let size = (usize::from(d.u16()?), usize::from(d.u16()?));
        let scales = turned == 0.0 && turned_too == 0.0 && across > 0.0 && down > 0.0;
        if codec != b"jpeg" || !scales || size.0 * size.1 > MOST_PIXELS {
            return None;
        }
        let place = |n: i32, by: f64, on: f64| (f64::from(n) * by + on).round().clamp(-1e6, 1e6) as i32;
        let target = Rect {
            top: place(source.top, down, y),
            left: place(source.left, across, x),
            bottom: place(source.bottom, down, y),
            right: place(source.right, across, x),
        };
        Some(Photograph { target, source, mask, size, data: &r.data[r.at..] })
    }

    pub fn image(&self) -> Option<Image> {
        jpeg::decode(self.data, self.size)
    }
}
