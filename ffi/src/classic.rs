//! How wide text in the fonts of the old Macs is, and how high a line of it, so that lines and pages end near where
//! WriteNow ends them though a computer has other fonts of these names, or others in their place. For the width it is
//! one number for each font and size, that of a text, and no letter's own (spec/layout.md, "Other fonts than
//! WriteNow's").

use writethen_core::format::CharFormat;
use writethen_core::layout::beyond;

/// The text that was measured: ordinary English, from the letter of experiment FW1.
pub const TEXT: &str = "We have been busy here. John has finished painting the kitchen, in a colour that the shop \
    calls \"Winter Wheat\" and that everyone else calls yellow, and the children go back to school on Monday. \
    Emma will be in the fifth grade this year. She has decided that she wants to play the violin, so I have been \
    calling around to find out what it costs to rent one; it seems to be about $18.50 a month, with the first two \
    weeks free.";

const SIZES: [u16; 10] = [9, 10, 11, 12, 13, 14, 16, 18, 20, 24];

/// How many pixels wide the text is in WriteNow in each of the sizes, and in one of 72 points, from which the
/// other sizes follow.
const WIDTHS: [(&str, [u16; 10], u16); 8] = [
    ("Geneva", [1886, 2022, 2272, 2618, 2774, 3011, 3264, 3746, 4044, 5236], 14733),
    ("New York", [1991, 2284, 2486, 2608, 2789, 2980, 3505, 3982, 4561, 5216], 15826),
    ("Times", [1585, 1689, 1918, 1979, 2216, 2393, 2610, 3075, 3352, 4090], 12084),
    ("Helvetica", [1661, 1833, 2014, 2246, 2367, 2549, 3020, 3242, 3798, 4241], 13300),
    ("Courier", [2120, 2544, 2968, 2968, 3392, 3392, 4240, 4664, 5088, 5936], 18232),
    ("Monaco", [2544, 2544, 2968, 2968, 3392, 3392, 4240, 4664, 5088, 5936], 18232),
    ("Palatino", [1636, 1900, 2035, 2316, 2408, 2586, 2919, 3397, 3741, 4540], 13238),
    ("Chicago", [2088, 2446, 2535, 2795, 3031, 3146, 3688, 4251, 4682, 5590], 16770),
];

/// The width of the text's average character in a font and size without styles; None in other fonts.
pub fn average(format: &CharFormat) -> Option<f64> {
    let (_, widths, large) = WIDTHS.iter().find(|w| format.font == w.0)?;
    let known = SIZES.iter().position(|&s| s == format.size).map(|k| f64::from(widths[k]));
    let width = known.unwrap_or(f64::from(*large) * f64::from(format.size) / 72.0);
    Some(width / TEXT.chars().count() as f64)
}

/// How much wider a style makes each character, by the rules of spec/layout.md. None where a TrueType font
/// of the style takes the plain one's place: these four in bold, in a size without a bitmap font.
pub fn style(format: &CharFormat) -> Option<f64> {
    let [bold, outline, shadow, condense, extend] =
        [format.bold, format.outline, format.shadow, format.condense, format.extend]
            .map(|on| f64::from(u8::from(on)));
    let font = &*format.font;
    let bitmap = matches!(format.size, 10 | 12 | 14 | 18 | 24) || format.size == 9 && font != "Palatino";
    if matches!(font, "Times" | "Helvetica" | "Courier" | "Palatino") && format.bold && !bitmap {
        return None;
    }
    Some(match font {
        "Times" | "Helvetica" | "Palatino" => {
            let bold = bold * if font == "Palatino" { 119.0 } else { 341.0 };
            let parts = bold + 341.0 * (shadow + extend - condense) + 256.0 * outline;
            (parts * f64::from(format.size) / 4096.0).round()
        }
        _ => bold + outline + 2.0 * shadow + extend - condense,
    })
}

/// How far each font reaches above and below the baseline (L19): in pixels in the sizes whose bitmap font has its own
/// measures, and in ten thousandths of the size in all others.
type Heights = (&'static str, &'static [(u16, u8, u8)], [u16; 2]);
const HEIGHTS: [Heights; 9] = [
    ("Chicago", &[], [10_000, 2_500]),
    ("Courier", &[(9, 8, 2), (10, 9, 2), (12, 10, 2), (18, 13, 4), (24, 17, 5)], [7_539, 2_461]),
    ("Geneva", &[(9, 10, 2), (14, 14, 4), (20, 20, 4), (24, 22, 6)], [10_000, 2_500]),
    ("Helvetica", &[(9, 8, 2), (10, 9, 2), (12, 10, 3), (24, 20, 5)], [7_700, 2_300]),
    ("Monaco", &[], [10_000, 2_500]),
    ("New York", &[(9, 10, 2), (18, 17, 4), (20, 18, 4), (24, 21, 5)], [10_000, 2_500]),
    ("Palatino", &[(10, 9, 3), (12, 10, 4), (24, 18, 7)], [8_228, 2_773]),
    ("Symbol", &[(9, 10, 3), (10, 9, 2), (12, 13, 4), (14, 12, 3), (18, 18, 6), (24, 23, 8)], [7_012, 2_988]),
    ("Times", &[(9, 8, 2), (10, 9, 2), (14, 12, 3)], [7_500, 2_500]),
];

/// How far text reaches above and below its baseline in one of WriteNow's nine fonts, whatever font the shell has for
/// it; None in other fonts. Of the styles only outline and shadow change it.
pub fn vertical(format: &CharFormat) -> Option<(f64, f64)> {
    let (_, own, parts) = HEIGHTS.iter().find(|h| format.font == h.0)?;
    let (above, below) = match own.iter().find(|h| h.0 == format.size) {
        Some(&(_, above, below)) => (f64::from(above), f64::from(below)),
        None => {
            let [up, down] = parts.map(|part| f64::from(part) * f64::from(format.size) / 10_000.0);
            // Half a pixel counts above the baseline, not below it.
            ((up + 0.5).floor(), (down - 0.5).ceil())
        }
    };
    let (more_above, more_below) = beyond(format.outline, format.shadow);
    Some((above + more_above, below + more_below))
}

#[cfg(test)]
mod tests {
    use super::*;
    use writethen_core::layout::{Metrics, ScreenMetrics};

    /// The heights are those that the lab's fonts give, in every size and style.
    #[test]
    fn lab_heights() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let Ok(lab) = std::fs::read_to_string(std::path::Path::new(&lab).join("metrics.txt")) else { return };
        let lab = ScreenMetrics::parse(&lab);
        for (font, ..) in HEIGHTS {
            for (size, styles) in (1..=127).flat_map(|size| (0..64u8).map(move |styles| (size, styles))) {
                let [bold, italic, outline, shadow, condense, extend] =
                    [1, 2, 4, 8, 16, 32].map(|bit| styles & bit != 0);
                let font = font.into();
                let other = CharFormat::default();
                let format =
                    CharFormat { font, size, bold, italic, outline, shadow, condense, extend, ..other };
                assert_eq!(vertical(&format), Some(lab.vertical(&format)), "{format:?}");
            }
        }
    }
}
