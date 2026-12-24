//! The shell's text measurement, asked for each width once: a page of text has a few dozen characters,
//! and laying out a long document asks for every one of them.

use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::CString;

use writethen_core::format::CharFormat;
use writethen_core::layout::Metrics;
use writethen_core::mac_roman::shown_in;

use crate::{WtAdvance, WtMetrics, style_bits};

pub struct ShellMetrics {
    shell: WtMetrics,
    /// The fonts asked for, the last one at the end.
    fonts: RefCell<Vec<Font>>,
}

/// What the shell said of a font in a size and style.
struct Font {
    name: String,
    size: u16,
    style: u8,
    given: CString,
    /// The widths of the first characters, NaN for one not asked for yet, and of the others.
    first: [f64; 256],
    others: HashMap<char, f64>,
    fractional: HashMap<char, f64>,
    clusters: HashMap<String, f64>,
    vertical: Option<(f64, f64)>,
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
                fractional: HashMap::new(),
                clusters: HashMap::new(),
                vertical: None,
            }),
        }
        ask(fonts.last_mut().expect("the font just put there"))
    }

    /// The shell's font of the name has the sign under another character, in the fonts of signs.
    fn width(&self, font: &Font, advance: WtAdvance, c: char) -> f64 {
        let shown = u32::from(shown_in(&font.name, c));
        advance(self.shell.context, font.given.as_ptr(), font.size, font.style, shown)
    }
}

impl Metrics for ShellMetrics {
    fn advance(&self, format: &CharFormat, c: char) -> f64 {
        self.font(format, |font| {
            let place = u32::from(c) as usize;
            let known = font.first.get(place).copied().filter(|w| !w.is_nan());
            known.or_else(|| font.others.get(&c).copied()).unwrap_or_else(|| {
                let width = self.width(font, self.shell.advance, c);
                match font.first.get_mut(place) {
                    Some(first) => *first = width,
                    None => drop(font.others.insert(c, width)),
                }
                width
            })
        })
    }

    fn fractional_advance(&self, format: &CharFormat, c: char) -> f64 {
        let Some(advance) = self.shell.fractional_advance else { return self.advance(format, c) };
        self.font(format, |font| {
            let known = font.fractional.get(&c).copied();
            known.unwrap_or_else(|| {
                let width = self.width(font, advance, c);
                font.fractional.insert(c, width);
                width
            })
        })
    }

    fn cluster_advance(&self, format: &CharFormat, cluster: &str) -> f64 {
        let Some(advance) = self.shell.cluster_advance else {
            return cluster.chars().map(|c| self.advance(format, c)).sum();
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
        f64::from(size) + f64::from(c)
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
            fractional_advance: Some(advance),
            cluster_advance: Some(cluster_advance),
        };
        let metrics = ShellMetrics::new(shell);
        let small = CharFormat { size: 10, ..CharFormat::default() };
        let large = CharFormat { size: 20, ..CharFormat::default() };
        for _ in 0..3 {
            for (format, size) in [(&small, 10.0), (&large, 20.0)] {
                assert_eq!(metrics.advance(format, 'A'), size + 65.0);
                assert_eq!(metrics.advance(format, 'Ж'), size + 1046.0);
                assert_eq!(metrics.fractional_advance(format, 'A'), size + 65.0);
                assert_eq!(metrics.cluster_advance(format, "e\u{301}"), size);
                assert_eq!(metrics.vertical(format), (size, 1.0));
            }
        }
        assert_eq!(asked.get(), 10);
        // Another style is another font.
        let bold = CharFormat { bold: true, ..small.clone() };
        assert_eq!(metrics.advance(&bold, 'A'), 75.0);
        assert_eq!(asked.get(), 11);
    }
}
