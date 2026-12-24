//! The Mac OS Roman character set, in which classic Mac documents store their text.

/// Characters 0x80 to 0xFF. 0xDB is the currency sign ¤, as in the System 7 era; Mac OS 8.5
/// later put the euro sign there, so [`encode`] accepts both.
const HIGH: [char; 128] = [
    '\u{00c4}', '\u{00c5}', '\u{00c7}', '\u{00c9}', '\u{00d1}', '\u{00d6}', '\u{00dc}', '\u{00e1}',
    '\u{00e0}', '\u{00e2}', '\u{00e4}', '\u{00e3}', '\u{00e5}', '\u{00e7}', '\u{00e9}', '\u{00e8}',
    '\u{00ea}', '\u{00eb}', '\u{00ed}', '\u{00ec}', '\u{00ee}', '\u{00ef}', '\u{00f1}', '\u{00f3}',
    '\u{00f2}', '\u{00f4}', '\u{00f6}', '\u{00f5}', '\u{00fa}', '\u{00f9}', '\u{00fb}', '\u{00fc}',
    '\u{2020}', '\u{00b0}', '\u{00a2}', '\u{00a3}', '\u{00a7}', '\u{2022}', '\u{00b6}', '\u{00df}',
    '\u{00ae}', '\u{00a9}', '\u{2122}', '\u{00b4}', '\u{00a8}', '\u{2260}', '\u{00c6}', '\u{00d8}',
    '\u{221e}', '\u{00b1}', '\u{2264}', '\u{2265}', '\u{00a5}', '\u{00b5}', '\u{2202}', '\u{2211}',
    '\u{220f}', '\u{03c0}', '\u{222b}', '\u{00aa}', '\u{00ba}', '\u{03a9}', '\u{00e6}', '\u{00f8}',
    '\u{00bf}', '\u{00a1}', '\u{00ac}', '\u{221a}', '\u{0192}', '\u{2248}', '\u{2206}', '\u{00ab}',
    '\u{00bb}', '\u{2026}', '\u{00a0}', '\u{00c0}', '\u{00c3}', '\u{00d5}', '\u{0152}', '\u{0153}',
    '\u{2013}', '\u{2014}', '\u{201c}', '\u{201d}', '\u{2018}', '\u{2019}', '\u{00f7}', '\u{25ca}',
    '\u{00ff}', '\u{0178}', '\u{2044}', '\u{00a4}', '\u{2039}', '\u{203a}', '\u{fb01}', '\u{fb02}',
    '\u{2021}', '\u{00b7}', '\u{201a}', '\u{201e}', '\u{2030}', '\u{00c2}', '\u{00ca}', '\u{00c1}',
    '\u{00cb}', '\u{00c8}', '\u{00cd}', '\u{00ce}', '\u{00cf}', '\u{00cc}', '\u{00d3}', '\u{00d4}',
    '\u{f8ff}', '\u{00d2}', '\u{00da}', '\u{00db}', '\u{00d9}', '\u{0131}', '\u{02c6}', '\u{02dc}',
    '\u{00af}', '\u{02d8}', '\u{02d9}', '\u{02da}', '\u{00b8}', '\u{02dd}', '\u{02db}', '\u{02c7}',
];

/// Decodes Mac OS Roman bytes. Every byte has a character, so this cannot fail.
pub fn decode(bytes: &[u8]) -> String {
    bytes.iter().map(|&b| decode_byte(b)).collect()
}

/// The character a Mac OS Roman byte stands for.
pub fn decode_byte(b: u8) -> char {
    if b < 0x80 { char::from(b) } else { HIGH[usize::from(b - 0x80)] }
}

/// Encodes one character, or `None` if Mac OS Roman has no such character.
pub fn encode_char(c: char) -> Option<u8> {
    if c.is_ascii() {
        return Some(c as u8);
    }
    if c == '\u{20ac}' {
        return Some(0xdb);
    }
    HIGH.iter().position(|&h| h == c).map(|i| 0x80 + i as u8)
}

/// What the Symbol font shows for the codes from 0x20 on; 0: it has nothing there.
/// Apple's table at unicode.org, with its two small phis exchanged: Unicode did that to their shapes
/// afterwards.
#[rustfmt::skip]
const SYMBOL: [char; 224] = [
    '\u{0020}', '\u{0021}', '\u{2200}', '\u{0023}', '\u{2203}', '\u{0025}', '\u{0026}', '\u{220d}',
    '\u{0028}', '\u{0029}', '\u{2217}', '\u{002b}', '\u{002c}', '\u{2212}', '\u{002e}', '\u{002f}',
    '\u{0030}', '\u{0031}', '\u{0032}', '\u{0033}', '\u{0034}', '\u{0035}', '\u{0036}', '\u{0037}',
    '\u{0038}', '\u{0039}', '\u{003a}', '\u{003b}', '\u{003c}', '\u{003d}', '\u{003e}', '\u{003f}',
    '\u{2245}', '\u{0391}', '\u{0392}', '\u{03a7}', '\u{0394}', '\u{0395}', '\u{03a6}', '\u{0393}',
    '\u{0397}', '\u{0399}', '\u{03d1}', '\u{039a}', '\u{039b}', '\u{039c}', '\u{039d}', '\u{039f}',
    '\u{03a0}', '\u{0398}', '\u{03a1}', '\u{03a3}', '\u{03a4}', '\u{03a5}', '\u{03c2}', '\u{03a9}',
    '\u{039e}', '\u{03a8}', '\u{0396}', '\u{005b}', '\u{2234}', '\u{005d}', '\u{22a5}', '\u{005f}',
    '\u{203e}', '\u{03b1}', '\u{03b2}', '\u{03c7}', '\u{03b4}', '\u{03b5}', '\u{03d5}', '\u{03b3}',
    '\u{03b7}', '\u{03b9}', '\u{03c6}', '\u{03ba}', '\u{03bb}', '\u{03bc}', '\u{03bd}', '\u{03bf}',
    '\u{03c0}', '\u{03b8}', '\u{03c1}', '\u{03c3}', '\u{03c4}', '\u{03c5}', '\u{03d6}', '\u{03c9}',
    '\u{03be}', '\u{03c8}', '\u{03b6}', '\u{007b}', '\u{007c}', '\u{007d}', '\u{223c}', '\u{0000}',
    '\u{0000}', '\u{0000}', '\u{0000}', '\u{0000}', '\u{0000}', '\u{0000}', '\u{0000}', '\u{0000}',
    '\u{0000}', '\u{0000}', '\u{0000}', '\u{0000}', '\u{0000}', '\u{0000}', '\u{0000}', '\u{0000}',
    '\u{0000}', '\u{0000}', '\u{0000}', '\u{0000}', '\u{0000}', '\u{0000}', '\u{0000}', '\u{0000}',
    '\u{0000}', '\u{0000}', '\u{0000}', '\u{0000}', '\u{0000}', '\u{0000}', '\u{0000}', '\u{0000}',
    '\u{20ac}', '\u{03d2}', '\u{2032}', '\u{2264}', '\u{2044}', '\u{221e}', '\u{0192}', '\u{2663}',
    '\u{2666}', '\u{2665}', '\u{2660}', '\u{2194}', '\u{2190}', '\u{2191}', '\u{2192}', '\u{2193}',
    '\u{00b0}', '\u{00b1}', '\u{2033}', '\u{2265}', '\u{00d7}', '\u{221d}', '\u{2202}', '\u{2022}',
    '\u{00f7}', '\u{2260}', '\u{2261}', '\u{2248}', '\u{2026}', '\u{23d0}', '\u{23af}', '\u{21b5}',
    '\u{2135}', '\u{2111}', '\u{211c}', '\u{2118}', '\u{2297}', '\u{2295}', '\u{2205}', '\u{2229}',
    '\u{222a}', '\u{2283}', '\u{2287}', '\u{2284}', '\u{2282}', '\u{2286}', '\u{2208}', '\u{2209}',
    '\u{2220}', '\u{2207}', '\u{00ae}', '\u{00a9}', '\u{2122}', '\u{220f}', '\u{221a}', '\u{22c5}',
    '\u{00ac}', '\u{2227}', '\u{2228}', '\u{21d4}', '\u{21d0}', '\u{21d1}', '\u{21d2}', '\u{21d3}',
    '\u{25ca}', '\u{3008}', '\u{00ae}', '\u{00a9}', '\u{2122}', '\u{2211}', '\u{239b}', '\u{239c}',
    '\u{239d}', '\u{23a1}', '\u{23a2}', '\u{23a3}', '\u{23a7}', '\u{23a8}', '\u{23a9}', '\u{23aa}',
    '\u{f8ff}', '\u{3009}', '\u{222b}', '\u{2320}', '\u{23ae}', '\u{2321}', '\u{239e}', '\u{239f}',
    '\u{23a0}', '\u{23a4}', '\u{23a5}', '\u{23a6}', '\u{23ab}', '\u{23ac}', '\u{23ad}', '\u{0000}',
];

/// The same for Zapf Dingbats.
#[rustfmt::skip]
const DINGBATS: [char; 224] = [
    '\u{0020}', '\u{2701}', '\u{2702}', '\u{2703}', '\u{2704}', '\u{260e}', '\u{2706}', '\u{2707}',
    '\u{2708}', '\u{2709}', '\u{261b}', '\u{261e}', '\u{270c}', '\u{270d}', '\u{270e}', '\u{270f}',
    '\u{2710}', '\u{2711}', '\u{2712}', '\u{2713}', '\u{2714}', '\u{2715}', '\u{2716}', '\u{2717}',
    '\u{2718}', '\u{2719}', '\u{271a}', '\u{271b}', '\u{271c}', '\u{271d}', '\u{271e}', '\u{271f}',
    '\u{2720}', '\u{2721}', '\u{2722}', '\u{2723}', '\u{2724}', '\u{2725}', '\u{2726}', '\u{2727}',
    '\u{2605}', '\u{2729}', '\u{272a}', '\u{272b}', '\u{272c}', '\u{272d}', '\u{272e}', '\u{272f}',
    '\u{2730}', '\u{2731}', '\u{2732}', '\u{2733}', '\u{2734}', '\u{2735}', '\u{2736}', '\u{2737}',
    '\u{2738}', '\u{2739}', '\u{273a}', '\u{273b}', '\u{273c}', '\u{273d}', '\u{273e}', '\u{273f}',
    '\u{2740}', '\u{2741}', '\u{2742}', '\u{2743}', '\u{2744}', '\u{2745}', '\u{2746}', '\u{2747}',
    '\u{2748}', '\u{2749}', '\u{274a}', '\u{274b}', '\u{25cf}', '\u{274d}', '\u{25a0}', '\u{274f}',
    '\u{2750}', '\u{2751}', '\u{2752}', '\u{25b2}', '\u{25bc}', '\u{25c6}', '\u{2756}', '\u{25d7}',
    '\u{2758}', '\u{2759}', '\u{275a}', '\u{275b}', '\u{275c}', '\u{275d}', '\u{275e}', '\u{0000}',
    '\u{2768}', '\u{2769}', '\u{276a}', '\u{276b}', '\u{276c}', '\u{276d}', '\u{276e}', '\u{276f}',
    '\u{2770}', '\u{2771}', '\u{2772}', '\u{2773}', '\u{2774}', '\u{2775}', '\u{0000}', '\u{0000}',
    '\u{0000}', '\u{0000}', '\u{0000}', '\u{0000}', '\u{0000}', '\u{0000}', '\u{0000}', '\u{0000}',
    '\u{0000}', '\u{0000}', '\u{0000}', '\u{0000}', '\u{0000}', '\u{0000}', '\u{0000}', '\u{0000}',
    '\u{0000}', '\u{2761}', '\u{2762}', '\u{2763}', '\u{2764}', '\u{2765}', '\u{2766}', '\u{2767}',
    '\u{2663}', '\u{2666}', '\u{2665}', '\u{2660}', '\u{2460}', '\u{2461}', '\u{2462}', '\u{2463}',
    '\u{2464}', '\u{2465}', '\u{2466}', '\u{2467}', '\u{2468}', '\u{2469}', '\u{2776}', '\u{2777}',
    '\u{2778}', '\u{2779}', '\u{277a}', '\u{277b}', '\u{277c}', '\u{277d}', '\u{277e}', '\u{277f}',
    '\u{2780}', '\u{2781}', '\u{2782}', '\u{2783}', '\u{2784}', '\u{2785}', '\u{2786}', '\u{2787}',
    '\u{2788}', '\u{2789}', '\u{278a}', '\u{278b}', '\u{278c}', '\u{278d}', '\u{278e}', '\u{278f}',
    '\u{2790}', '\u{2791}', '\u{2792}', '\u{2793}', '\u{2794}', '\u{2192}', '\u{2194}', '\u{2195}',
    '\u{2798}', '\u{2799}', '\u{279a}', '\u{279b}', '\u{279c}', '\u{279d}', '\u{279e}', '\u{279f}',
    '\u{27a0}', '\u{27a1}', '\u{27a2}', '\u{27a3}', '\u{27a4}', '\u{27a5}', '\u{27a6}', '\u{27a7}',
    '\u{27a8}', '\u{27a9}', '\u{27aa}', '\u{27ab}', '\u{27ac}', '\u{27ad}', '\u{27ae}', '\u{27af}',
    '\u{0000}', '\u{27b1}', '\u{27b2}', '\u{27b3}', '\u{27b4}', '\u{27b5}', '\u{27b6}', '\u{27b7}',
    '\u{27b8}', '\u{27b9}', '\u{27ba}', '\u{27bb}', '\u{27bc}', '\u{27bd}', '\u{27be}', '\u{0000}',
];

/// What Chicago shows for the codes from 0x11 on: the menus' signs, with which manuals wrote ⌘Q.
const CHICAGO: [char; 4] = ['⌘', '✓', '◆', '\u{f8ff}'];

/// The character that a font shows for one of a document's. In Symbol and Zapf Dingbats every code
/// has a sign of its own (SY1): the Mac's `a` in Symbol was an alpha. In Chicago that is so for four codes
/// that are no characters elsewhere. Today's fonts have those signs under their own characters, so text
/// for a screen or a printer goes through here.
pub fn shown_in(font: &str, c: char) -> char {
    if font == "Chicago" {
        return *(c as usize).checked_sub(0x11).and_then(|at| CHICAGO.get(at)).unwrap_or(&c);
    }
    let Some(signs) = signs(font) else { return c };
    let sign = encode_char(c).and_then(|code| signs.get(usize::from(code).checked_sub(0x20)?));
    sign.copied().filter(|&sign| sign != '\0').unwrap_or(c)
}

/// The character that Chicago shows as a sign Mac OS Roman lacks.
pub fn in_chicago(sign: char) -> Option<char> {
    let at = CHICAGO.iter().position(|&s| s == sign && encode_char(s).is_none())?;
    Some(decode_byte(0x11 + at as u8))
}

/// The font that shows a sign Mac OS Roman lacks, and the character that stands for it there.
pub fn sign(c: char) -> Option<(&'static str, char)> {
    [("Symbol", &SYMBOL), ("Zapf Dingbats", &DINGBATS)].into_iter().find_map(|(font, signs)| {
        let at = signs.iter().position(|&s| s == c && s != '\0')?;
        Some((font, decode_byte(0x20 + at as u8)))
    })
}

/// The signs of a font that has its own for every code.
fn signs(font: &str) -> Option<&'static [char; 224]> {
    match font {
        "Symbol" => Some(&SYMBOL),
        "Zapf Dingbats" => Some(&DINGBATS),
        _ => None,
    }
}

/// The character that stands for a sign in Symbol or Zapf Dingbats: the other way round from [`shown_in`].
pub fn letter_of(font: &str, sign: char) -> Option<char> {
    let at = signs(font)?.iter().position(|&s| s == sign && s != '\0')?;
    Some(decode_byte(0x20 + at as u8))
}

/// The byte that stands for a character in a font: Mac OS Roman's, or in Symbol and Zapf Dingbats the one
/// that shows it there. None if there is none.
pub fn code_in(font: &str, c: char) -> Option<u8> {
    encode_char(c).or_else(|| {
        let at = signs(font)?.iter().position(|&s| s == c && s != '\0')?;
        Some(0x20 + at as u8)
    })
}

/// Whether the byte shows `c` in Symbol or Zapf Dingbats.
pub fn is_sign(byte: u8, c: char) -> bool {
    let shown = |signs: &[char; 224]| byte >= 0x20 && signs[usize::from(byte) - 0x20] == c;
    shown(&SYMBOL) || shown(&DINGBATS)
}

/// Encodes a string, replacing characters Mac OS Roman lacks with '?'.
pub fn encode(s: &str) -> Vec<u8> {
    s.chars().map(|c| encode_char(c).unwrap_or(b'?')).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let all: Vec<u8> = (0..=255).collect();
        assert_eq!(encode(&decode(&all)), all);
    }

    #[test]
    fn known_characters() {
        assert_eq!(decode(&[0x8e, 0xd2, 0xd3, 0xa5, 0xc9]), "é“”•…");
        assert_eq!(encode("€"), [0xdb]);
        assert_eq!(encode("→"), b"?");
    }

    #[test]
    fn signs_of_the_symbol_fonts() {
        let shown = |font, text: &str| text.chars().map(|c| shown_in(font, c)).collect::<String>();
        assert_eq!(shown("Symbol", "Symbol 2-1 ≥ £"), "Σψμβολ 2−1 ≥ ≤");
        // The upright phi, which today has the second of these places, and the round one.
        assert_eq!(shown("Symbol", "fj"), "\u{3d5}\u{3c6}");
        assert_eq!(shown("Zapf Dingbats", "4 ln"), "✔ ●■");
        // What Mac OS Roman lacks and codes without a sign stay, and so does every other font.
        assert_eq!(shown("Symbol", "→\t\u{1}ÄŁ"), "→\t\u{1}ÄŁ");
        assert_eq!(shown("Geneva", "Symbol \u{11}"), "Symbol \u{11}");
        assert_eq!(shown("Chicago", "\u{11}Q \u{12}\u{13}\u{14}\u{15}"), "⌘Q ✓◆\u{f8ff}\u{15}");
        assert_eq!(
            ["α", "→", "✔", "Ж", "\0"].map(|s| sign(s.chars().next().unwrap())),
            [Some(("Symbol", 'a')), Some(("Symbol", 'Æ')), Some(("Zapf Dingbats", '4')), None, None]
        );
    }
}
