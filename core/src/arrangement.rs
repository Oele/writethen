//! View ▸ Clean Up Windows…: the five ways to lay out the documents' windows (spec/screen.md, CW1).

use crate::view::Rect;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Arrangement {
    /// On one place, each title above the next one's.
    Fanned,
    /// On one place.
    Together,
    /// Above each other.
    Above,
    /// Beside each other.
    Beside,
    /// As small as they go, in rows.
    Small,
}

impl Arrangement {
    /// In the order of the dialog.
    pub const ALL: [Self; 5] = [Self::Fanned, Self::Together, Self::Above, Self::Beside, Self::Small];

    /// The frames of windows this wide, or as wide as there is room, the front one first, on a screen of
    /// this width and height; y goes down. No window gets smaller than the smallest: those there is no room
    /// for go behind the first ones, and like the fanned ones they show their titles above the window in
    /// front of them, `title` high.
    pub fn frames(self, widths: &[f64], screen: (f64, f64), smallest: (f64, f64), title: f64) -> Vec<Rect> {
        let fit = |room: f64, each: f64| ((room / each) as usize).max(1);
        let (across, down) = (fit(screen.0, smallest.0), fit(screen.1, smallest.1));
        let (columns, rows) = match self {
            Self::Fanned | Self::Together => (1, 1),
            Self::Above => (1, widths.len().clamp(1, down)),
            Self::Beside => (widths.len().clamp(1, across), 1),
            Self::Small => (across, down),
        };
        let places = columns * rows;
        let small = self == Self::Small;
        let (width, height) = if small {
            smallest
        } else {
            ((screen.0 / columns as f64).floor(), (screen.1 / rows as f64).floor())
        };
        let frame = |(n, wide): (usize, &f64)| {
            let (place, behind) = (n % places, n / places);
            let last = (widths.len() - 1 - place) / places;
            let titles = if self == Self::Together { 0 } else { last - behind };
            let lower = (titles as f64 * title).min((screen.1 - smallest.1).max(0.0));
            Rect {
                x: (place % columns) as f64 * width,
                y: (place / columns) as f64 * height + lower,
                width: if small { width } else { wide.min(width) },
                height: (height - lower).max(smallest.1.min(height)),
            }
        };
        widths.iter().enumerate().map(frame).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// On a screen of 740 by 555 with windows of at least 185 by 130 points.
    #[test]
    fn windows_are_arranged() {
        let frames = |arrangement: Arrangement, count| -> Vec<_> {
            let frames = arrangement.frames(&vec![630.0; count], (740.0, 555.0), (185.0, 130.0), 10.0);
            frames.iter().map(|r| [r.x, r.y, r.width, r.height].map(|n| n as i32)).collect()
        };
        use Arrangement::*;
        assert_eq!(frames(Fanned, 3), [[0, 20, 630, 535], [0, 10, 630, 545], [0, 0, 630, 555]]);
        assert_eq!(frames(Together, 2), [[0, 0, 630, 555], [0, 0, 630, 555]]);
        assert_eq!(frames(Above, 3), [[0, 0, 630, 185], [0, 185, 630, 185], [0, 370, 630, 185]]);
        assert_eq!(frames(Beside, 1), [[0, 0, 630, 555]]);
        assert_eq!(frames(Beside, 2), [[0, 0, 370, 555], [370, 0, 370, 555]]);
        // Four fit; the fifth goes behind the first, which shows its title.
        assert_eq!(
            frames(Beside, 5),
            [[0, 10, 185, 545], [185, 0, 185, 555], [370, 0, 185, 555], [555, 0, 185, 555], [0, 0, 185, 555]]
        );
        assert_eq!(frames(Above, 5).iter().map(|r| r[1]).collect::<Vec<_>>(), [10, 138, 276, 414, 0]);
        assert_eq!(
            frames(Small, 5),
            [
                [0, 0, 185, 130],
                [185, 0, 185, 130],
                [370, 0, 185, 130],
                [555, 0, 185, 130],
                [0, 130, 185, 130]
            ]
        );
        // On a screen smaller than that each has all of it.
        let tiny = Beside.frames(&[630.0; 2], (100.0, 90.0), (185.0, 130.0), 10.0);
        assert_eq!(tiny.iter().map(|r| (r.width, r.height)).collect::<Vec<_>>(), [(100.0, 90.0); 2]);
        assert!(Small.frames(&[], (740.0, 555.0), (185.0, 130.0), 10.0).is_empty());
    }
}
