//! The shell's text measurement, asked for each width once: a page of text has a few dozen characters,
//! and laying out a long document asks for every one of them.
//!
//! Text is as wide and as high as the shell's fonts are. But in the fonts that [`classic`] knows its characters stand
//! a little further apart or closer together, and bold ones are a little wider, so that lines break near where
//! WriteNow breaks them, unless Page Setup's Fractional Widths is on; and lines are as high as in WriteNow, whatever
//! the setting (spec/layout.md).

use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::CString;

use writethen_core::format::{CharFormat, FontName};
use writethen_core::layout::Metrics;
use writethen_core::mac_roman::shown_in;

use crate::{WtMetrics, classic, style_bits};

pub struct ShellMetrics {
    shell: WtMetrics,
    /// The fonts asked for, the last one at the end.
    fonts: RefCell<Vec<Font>>,
}

/// What the shell said of a font in a size and style.
struct Font {
    name: FontName,
    size: u16,
    style: u8,
    given: CString,
    /// The widths of the first characters, NaN for one not asked for yet, and of the others.
    first: [f64; 256],
    others: HashMap<char, f64>,
    clusters: HashMap<String, f64>,
    vertical: Option<(f64, f64)>,
    room: Option<Room>,
}

/// What gives the characters of a font the room they have in WriteNow: each is drawn `wide` times as wide as
/// the shell has it, and stands `apart` further from the next, or closer to it.
#[derive(Clone, Copy)]
struct Room {
    wide: f64,
    apart: f64,
}

/// The most that bold letters are widened. WriteNow makes a letter bold by drawing it a second time a pixel to
/// the right, so its bold letters are wider than a bold font has them; with all of that between the letters,
/// the text would look loose.
const WIDEST: f64 = 1.08;

impl Font {
    /// The width of a character asked for before.
    fn known(&self, c: char) -> Option<f64> {
        match self.first.get(u32::from(c) as usize) {
            Some(width) => Some(*width).filter(|w| !w.is_nan()),
            None => self.others.get(&c).copied(),
        }
    }
}

impl ShellMetrics {
    pub fn new(shell: WtMetrics) -> ShellMetrics {
        ShellMetrics { shell, fonts: RefCell::default() }
    }

    fn font<T>(&self, format: &CharFormat, ask: impl FnOnce(&mut Font) -> T) -> T {
        let style = style_bits(format);
        let same = |f: &Font| f.size == format.size && f.style == style && f.name == format.font;
        let mut fonts = self.fonts.borrow_mut();
        match fonts.iter().rposition(same) {
            Some(k) if k + 1 == fonts.len() => {}
            Some(k) => fonts[k..].rotate_left(1),
            None => fonts.push(Font {
                name: format.font.clone(),
                size: format.size,
                style,
                given: CString::new(format.font.replace('\0', "")).unwrap_or_default(),
                first: [f64::NAN; 256],
                others: HashMap::new(),
                clusters: HashMap::new(),
                vertical: None,
                room: None,
            }),
        }
        ask(fonts.last_mut().expect("the font just put there"))
    }

    /// How wide the shell draws a character.
    fn width(&self, format: &CharFormat, c: char) -> f64 {
        self.font(format, |font| {
            font.known(c).unwrap_or_else(|| {
                // The shell's font of the name has the sign under another character, in the fonts of signs.
                let shown = u32::from(shown_in(&font.name, c));
                let context = self.shell.context;
                let width = (self.shell.advance)(context, font.given.as_ptr(), font.size, font.style, shown);
                match font.first.get_mut(u32::from(c) as usize) {
                    Some(first) => *first = width,
                    None => drop(font.others.insert(c, width)),
                }
                width
            })
        })
    }

    /// The room of a font's characters, so that ordinary text is as wide as in WriteNow; in a font that has no
    /// number for it, that is their own width.
    fn room(&self, format: &CharFormat) -> Room {
        if let Some(room) = self.font(format, |font| font.room) {
            return room;
        }
        let count = classic::TEXT.chars().count() as f64;
        let average =
            |format: &CharFormat| classic::TEXT.chars().map(|c| self.width(format, c)).sum::<f64>() / count;
        let (wide, apart) = classic::average(format).map_or((1.0, 0.0), |plain| {
            let Some(wider) = classic::style(format) else {
                let (font, size) = (format.font.clone(), format.size);
                return (1.0, plain - average(&CharFormat { font, size, ..CharFormat::default() }));
            };
            let (theirs, ours) = (plain + wider, average(format));
            let wide = if format.bold && ours > 0.0 { (theirs / ours).clamp(1.0, WIDEST) } else { 1.0 };
            (wide, theirs - wide * ours)
        });
        self.font(format, |font| *font.room.insert(Room { wide, apart }))
    }
}

impl Metrics for ShellMetrics {
    fn advance(&self, format: &CharFormat, c: char) -> f64 {
        let (width, room) = self.font(format, |font| (font.known(c), font.room));
        let width = width.unwrap_or_else(|| self.width(format, c));
        let room = room.unwrap_or_else(|| self.room(format));
        // What has no width of its own, such as an accent, stays where it is.
        if width > 0.0 { (width * room.wide + room.apart).max(0.0) } else { width }
    }

    fn fractional_advance(&self, format: &CharFormat, c: char) -> f64 {
        self.width(format, c)
    }

    fn drawn(&self, format: &CharFormat, c: char) -> Option<(f64, f64)> {
        let wide = self.room(format).wide;
        Some((self.width(format, c) * wide, wide))
    }

    fn cluster_advance(&self, format: &CharFormat, cluster: &str) -> f64 {
        let Some(advance) = self.shell.cluster_advance else {
            return cluster.chars().map(|c| self.width(format, c)).sum();
        };
        self.font(format, |font| {
            let known = font.clusters.get(cluster).copied();
            known.unwrap_or_else(|| {
                let shown: String = cluster.chars().map(|c| shown_in(&font.name, c)).collect();
                let shown = CString::new(shown).unwrap_or_default();
                let context = self.shell.context;
                let width = advance(context, font.given.as_ptr(), font.size, font.style, shown.as_ptr());
                font.clusters.insert(cluster.to_owned(), width);
                width
            })
        })
    }

    fn vertical(&self, format: &CharFormat) -> (f64, f64) {
        if let Some(as_in_writenow) = classic::vertical(format) {
            return as_in_writenow;
        }
        self.font(format, |font| {
            *font.vertical.get_or_insert_with(|| {
                let (mut ascent, mut descent) = (0.0, 0.0);
                (self.shell.vertical)(
                    self.shell.context,
                    font.given.as_ptr(),
                    font.size,
                    font.style,
                    &mut ascent,
                    &mut descent,
                );
                (ascent, descent)
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::ffi::{c_char, c_void};

    extern "C" fn advance(asked: *mut c_void, _: *const c_char, size: u16, _: u8, c: u32) -> f64 {
        let asked = unsafe { &*asked.cast::<Cell<usize>>() };
        asked.set(asked.get() + 1);
        f64::from(size) + f64::from(c) + 0.25
    }

    extern "C" fn cluster_advance(
        asked: *mut c_void,
        _: *const c_char,
        size: u16,
        _: u8,
        _: *const c_char,
    ) -> f64 {
        advance(asked, std::ptr::null(), size, 0, 0)
    }

    extern "C" fn vertical(
        asked: *mut c_void,
        _: *const c_char,
        size: u16,
        _: u8,
        ascent: *mut f64,
        descent: *mut f64,
    ) {
        unsafe { (*ascent, *descent) = (advance(asked, std::ptr::null(), size, 0, 0), 1.0) };
    }

    #[test]
    fn the_shell_is_asked_once() {
        let asked = Cell::new(0usize);
        let shell = WtMetrics {
            context: std::ptr::from_ref(&asked).cast_mut().cast(),
            advance,
            vertical,
            cluster_advance: Some(cluster_advance),
        };
        let metrics = ShellMetrics::new(shell);
        let small = CharFormat { font: "Garamond".into(), size: 10, ..CharFormat::default() };
        let large = CharFormat { size: 20, ..small.clone() };
        for _ in 0..3 {
            for (format, size) in [(&small, 10.0), (&large, 20.0)] {
                assert_eq!(metrics.width(format, 'A'), size + 65.25);
                assert_eq!(metrics.width(format, 'Ж'), size + 1046.25);
                assert_eq!(metrics.cluster_advance(format, "e\u{301}"), size + 0.25);
                assert_eq!(metrics.vertical(format), (size + 0.25, 1.0));
            }
        }
        assert_eq!(asked.get(), 8);
        // Another style is another font.
        let bold = CharFormat { bold: true, ..small.clone() };
        assert_eq!(metrics.width(&bold, 'A'), 75.25);
        assert_eq!(asked.get(), 9);
    }

    /// In a font that WriteNow's lines are known for, ordinary text is as wide as there, whatever font the
    /// shell has for it, and every character as much wider or narrower. Other fonts are as they are.
    #[test]
    fn text_is_as_wide_as_in_writenow() {
        extern "C" fn uneven(_: *mut c_void, _: *const c_char, size: u16, style: u8, c: u32) -> f64 {
            let bold = if style & crate::WT_BOLD != 0 { 0.02 } else { 0.0 };
            f64::from(size) * (0.3 + f64::from(c % 32) / 80.0 + bold) * f64::from(u8::from(c != 0x301))
        }
        let shell =
            WtMetrics { context: std::ptr::null_mut(), advance: uneven, vertical, cluster_advance: None };
        let metrics = ShellMetrics::new(shell);
        let wide = |format: &CharFormat| {
            classic::TEXT.chars().map(|c| metrics.advance(format, c)).sum::<f64>().round()
        };
        let format =
            |font: &str, size, bold| CharFormat { font: font.into(), size, bold, ..CharFormat::default() };
        assert_eq!(classic::TEXT.chars().count(), 424);
        assert_eq!([10, 12, 72].map(|size| wide(&format("Geneva", size, false))), [2022.0, 2618.0, 14733.0]);
        // Bold is a pixel more for each character, and two in Times 24; in Times 36 it is a font of its own.
        assert_eq!(wide(&format("Monaco", 9, true)), 2544.0 + 424.0);
        assert_eq!(wide(&format("Times", 24, true)), 4090.0 + 848.0);
        assert_eq!(wide(&format("Times", 36, true)), 6042.0 + (36.0f64 * 0.02 * 424.0).round());
        // In Palatino it is less, a pixel from 18 points on, and 9 points has no bitmap font.
        assert_eq!([12, 18].map(|size| wide(&format("Palatino", size, true))), [2316.0, 3397.0 + 424.0]);
        assert_eq!(wide(&format("Palatino", 9, true)), 1636.0 + (9.0f64 * 0.02 * 424.0).round());
        assert_eq!(wide(&format("Chicago", 12, true)), 2795.0 + 424.0);
        let times = format("Times", 14, false);
        let drawn = |format: &CharFormat, c| metrics.drawn(format, c).unwrap();
        let apart = |format: &CharFormat, c| metrics.advance(format, c) - drawn(format, c).0;
        assert!((apart(&times, 'i') - apart(&times, 'W')).abs() < 1e-9);
        assert_eq!(metrics.advance(&times, '\u{301}'), 0.0);
        let other = format("Garamond", 14, false);
        for c in ['i', 'W'] {
            assert_eq!(drawn(&times, c), (metrics.fractional_advance(&times, c), 1.0));
            assert_eq!(drawn(&other, c), (metrics.advance(&other, c), 1.0));
        }
        // The letters of a bold font that is narrower than WriteNow's are drawn wider, by what is missing but
        // no more than 8 in a hundred, and stand apart for the rest; those of a wider one closer together.
        let bold = |font, size| {
            let format = format(font, size, true);
            let (width, wide) = drawn(&format, 'n');
            assert_eq!(width, metrics.fractional_advance(&format, 'n') * wide);
            (wide, apart(&format, 'n'))
        };
        let (wide, apart) = bold("Palatino", 12);
        assert!(wide > 1.0 && wide < WIDEST && apart.abs() < 1e-9, "{wide} {apart}");
        let (wide, apart) = bold("Chicago", 12);
        assert!(wide == WIDEST && apart > 0.1, "{wide} {apart}");
        let (wide, apart) = bold("Palatino", 14);
        assert!(wide == 1.0 && apart < 0.0, "{wide} {apart}");
    }
    /// Lines of WriteNow's fonts are as high as there, whatever the shell's reach.
    #[test]
    fn lines_are_as_high_as_in_writenow() {
        extern "C" fn width(_: *mut c_void, _: *const c_char, _: u16, _: u8, _: u32) -> f64 {
            7.0
        }
        extern "C" fn high(
            _: *mut c_void,
            _: *const c_char,
            _: u16,
            _: u8,
            ascent: *mut f64,
            descent: *mut f64,
        ) {
            unsafe { (*ascent, *descent) = (99.0, 33.0) };
        }
        let shell = WtMetrics {
            context: std::ptr::null_mut(),
            advance: width,
            vertical: high,
            cluster_advance: None,
        };
        let metrics = ShellMetrics::new(shell);
        let format = |font: &str, size| CharFormat { font: font.into(), size, ..CharFormat::default() };
        let reach = |font, size| metrics.vertical(&format(font, size));
        assert_eq!(reach("Geneva", 12), (12.0, 3.0));
        // Those of a bitmap font, and those of a size that has none.
        assert_eq!([24, 30].map(|size| reach("Times", size)), [(18.0, 6.0), (23.0, 7.0)]);
        assert_eq!([18, 100].map(|size| reach("Courier", size)), [(13.0, 4.0), (75.0, 25.0)]);
        assert_eq!([24, 25].map(|size| reach("Symbol", size)), [(23.0, 8.0), (18.0, 7.0)]);
        assert_eq!([12, 11].map(|size| reach("Palatino", size)), [(10.0, 4.0), (9.0, 3.0)]);
        assert_eq!(reach("Garamond", 12), (99.0, 33.0));
        // What styles add to it (L19).
        let times = format("Times", 24);
        let styled = |change: fn(&mut CharFormat)| {
            let mut format = times.clone();
            change(&mut format);
            metrics.vertical(&format)
        };
        assert_eq!(styled(|f| (f.bold, f.italic) = (true, true)), (18.0, 6.0));
        assert_eq!(styled(|f| f.outline = true), (19.0, 7.0));
        assert_eq!(styled(|f| f.shadow = true), (19.0, 8.0));
        assert_eq!(styled(|f| (f.outline, f.shadow) = (true, true)), (19.0, 9.0));
    }
}
