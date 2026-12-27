//! The eight-bit character sets RTF files name besides Mac OS Roman: those of DOS and Windows for
//! alphabets, and those of Windows for Chinese, Japanese and Korean.

use std::sync::LazyLock;

use miniz_oxide::inflate::decompress_to_vec;

/// The characters from 0x80 to 0xff; a byte the set leaves empty is U+FFFD.
const PAGES: [(i32, &str); 12] = [
    (
        437,
        "ÇüéâäàåçêëèïîìÄÅÉæÆôöòûùÿÖÜ¢£¥₧ƒáíóúñÑªº¿⌐¬½¼¡«»░▒▓│┤╡╢╖╕╣║╗╝╜╛┐└┴┬├─┼╞╟╚╔╩╦╠═╬╧╨╤╥╙╘╒╓╫╪┘┌█▄▌▐▀αßΓπΣσµτΦΘΩδ∞φε∩≡±≥≤⌠⌡÷≈°∙·√ⁿ²■\u{a0}",
    ),
    (
        850,
        "ÇüéâäàåçêëèïîìÄÅÉæÆôöòûùÿÖÜø£Ø×ƒáíóúñÑªº¿®¬½¼¡«»░▒▓│┤ÁÂÀ©╣║╗╝¢¥┐└┴┬├─┼ãÃ╚╔╩╦╠═╬¤ðÐÊËÈıÍÎÏ┘┌█▄¦Ì▀ÓßÔÒõÕµþÞÚÛÙýÝ¯´\u{ad}±‗¾¶§÷¸°¨·¹³²■\u{a0}",
    ),
    (
        1250,
        "€�‚�„…†‡�‰Š‹ŚŤŽŹ�‘’“”•–—�™š›śťžź\u{a0}ˇ˘Ł¤Ą¦§¨©Ş«¬\u{ad}®Ż°±˛ł´µ¶·¸ąş»Ľ˝ľżŔÁÂĂÄĹĆÇČÉĘËĚÍÎĎĐŃŇÓÔŐÖ×ŘŮÚŰÜÝŢßŕáâăäĺćçčéęëěíîďđńňóôőö÷řůúűüýţ˙",
    ),
    (
        1251,
        "ЂЃ‚ѓ„…†‡€‰Љ‹ЊЌЋЏђ‘’“”•–—�™љ›њќћџ\u{a0}ЎўЈ¤Ґ¦§Ё©Є«¬\u{ad}®Ї°±Ііґµ¶·ё№є»јЅѕїАБВГДЕЖЗИЙКЛМНОПРСТУФХЦЧШЩЪЫЬЭЮЯабвгдежзийклмнопрстуфхцчшщъыьэюя",
    ),
    (
        1252,
        "€�‚ƒ„…†‡ˆ‰Š‹Œ�Ž��‘’“”•–—˜™š›œ�žŸ\u{a0}¡¢£¤¥¦§¨©ª«¬\u{ad}®¯°±²³´µ¶·¸¹º»¼½¾¿ÀÁÂÃÄÅÆÇÈÉÊËÌÍÎÏÐÑÒÓÔÕÖ×ØÙÚÛÜÝÞßàáâãäåæçèéêëìíîïðñòóôõö÷øùúûüýþÿ",
    ),
    (
        1253,
        "€�‚ƒ„…†‡�‰�‹�����‘’“”•–—�™�›����\u{a0}΅Ά£¤¥¦§¨©�«¬\u{ad}®―°±²³΄µ¶·ΈΉΊ»Ό½ΎΏΐΑΒΓΔΕΖΗΘΙΚΛΜΝΞΟΠΡ�ΣΤΥΦΧΨΩΪΫάέήίΰαβγδεζηθικλμνξοπρςστυφχψωϊϋόύώ�",
    ),
    (
        1254,
        "€�‚ƒ„…†‡ˆ‰Š‹Œ����‘’“”•–—˜™š›œ��Ÿ\u{a0}¡¢£¤¥¦§¨©ª«¬\u{ad}®¯°±²³´µ¶·¸¹º»¼½¾¿ÀÁÂÃÄÅÆÇÈÉÊËÌÍÎÏĞÑÒÓÔÕÖ×ØÙÚÛÜİŞßàáâãäåæçèéêëìíîïğñòóôõö÷øùúûüışÿ",
    ),
    (
        1257,
        "€�‚�„…†‡�‰�‹�¨ˇ¸�‘’“”•–—�™�›�¯˛�\u{a0}�¢£¤�¦§Ø©Ŗ«¬\u{ad}®Æ°±²³´µ¶·ø¹ŗ»¼½¾æĄĮĀĆÄÅĘĒČÉŹĖĢĶĪĻŠŃŅÓŌÕÖ×ŲŁŚŪÜŻŽßąįāćäåęēčéźėģķīļšńņóōõö÷ųłśūüżž˙",
    ),
    (
        874,
        "€����…�����������‘’“”•–—��������\u{a0}กขฃคฅฆงจฉชซฌญฎฏฐฑฒณดตถทธนบปผฝพฟภมยรฤลฦวศษสหฬอฮฯะัาำิีึืฺุู����฿เแโใไๅๆ็่้๊๋์ํ๎๏๐๑๒๓๔๕๖๗๘๙๚๛����",
    ),
    (
        1255,
        "€�‚ƒ„…†‡ˆ‰�‹�����‘’“”•–—˜™�›����\u{a0}¡¢£₪¥¦§¨©×«¬\u{ad}®¯°±²³´µ¶·¸¹÷»¼½¾¿\u{5b0}\u{5b1}\u{5b2}\u{5b3}\u{5b4}\u{5b5}\u{5b6}\u{5b7}\u{5b8}\u{5b9}�\u{5bb}\u{5bc}\u{5bd}\u{5be}\u{5bf}\u{5c0}\u{5c1}\u{5c2}\u{5c3}װױײ׳״�������אבגדהוזחטיךכלםמןנסעףפץצקרשת��\u{200e}\u{200f}�",
    ),
    (
        1256,
        "€پ‚ƒ„…†‡ˆ‰ٹ‹Œچژڈگ‘’“”•–—ک™ڑ›œ\u{200c}\u{200d}ں\u{a0}،¢£¤¥¦§¨©ھ«¬\u{ad}®¯°±²³´µ¶·¸¹؛»¼½¾؟ہءآأؤإئابةتثجحخدذرزسشصض×طظعغـفقكàلâمنهوçèéêëىيîï\u{64b}\u{64c}\u{64d}\u{64e}ô\u{64f}\u{650}÷\u{651}ù\u{652}ûü\u{200e}\u{200f}ے",
    ),
    (
        1258,
        "€�‚ƒ„…†‡ˆ‰�‹Œ����‘’“”•–—˜™�›œ��Ÿ\u{a0}¡¢£¤¥¦§¨©ª«¬\u{ad}®¯°±²³´µ¶·¸¹º»¼½¾¿ÀÁÂĂÄÅÆÇÈÉÊË\u{300}ÍÎÏĐÑ\u{309}ÓÔƠÖ×ØÙÚÛÜƯ\u{303}ßàáâăäåæçèéêë\u{301}íîïđñ\u{323}óôơö÷øùúûüư₫ÿ",
    ),
];

/// The Windows code page of a font's `\fcharset`; None for one of no language, or for one that is
/// not here.
pub fn of_charset(charset: i32) -> Option<i32> {
    Some(match charset {
        77 => MAC,
        78 => 932,
        79 => 949,
        80 => 936,
        81 => 950,
        0 => 1252,
        161 => 1253,
        162 => 1254,
        163 => 1258,
        177 => 1255,
        178 => 1256,
        186 => 1257,
        204 => 1251,
        222 => 874,
        238 => 1250,
        254 => 437,
        255 => 850,
        128 => 932,
        129 => 949,
        134 => 936,
        136 => 950,
        _ => return None,
    })
}

/// Mac OS Roman, as RTF numbers it.
pub const MAC: i32 = 10000;

/// UTF-8, which some programs write for mail.
const UTF_8: i32 = 65001;

/// The sets for Japanese, simplified Chinese, Korean and traditional Chinese, in the order of `PAIRS`.
const OF_PAIRS: [i32; 4] = [932, 936, 949, 950];

/// Their characters of two bytes: code_page/make.py says how they are written.
static PAIRS: LazyLock<Vec<u8>> = LazyLock::new(|| {
    decompress_to_vec(include_bytes!("code_page/pairs.z")).expect("the characters of two bytes")
});

/// How many characters each of them has room for.
const ROOM: usize = (0xfe - 0x81 + 1) * COLUMNS;
const COLUMNS: usize = 0xfe - 0x40 + 1;

/// The set that an RTF file names: those of the Macintosh for these languages are as those of Windows.
pub fn of_number(page: i32) -> i32 {
    match page {
        10001 => 932,
        10002 => 950,
        10003 => 949,
        10008 => 936,
        page => page,
    }
}

/// How many bytes the character has that begins with this one.
pub fn length(page: i32, first: u8) -> usize {
    match (page, first) {
        (932, 0x81..=0x9f | 0xe0..=0xfc) | (936 | 949 | 950, 0x81..=0xfe) | (UTF_8, 0xc2..=0xdf) => 2,
        (UTF_8, 0xe0..=0xef) => 3,
        (UTF_8, 0xf0..=0xf4) => 4,
        _ => 1,
    }
}

/// Whether a byte can be a later one of such a character.
pub fn goes_on(page: i32, byte: u8) -> bool {
    match page {
        UTF_8 => matches!(byte, 0x80..=0xbf),
        page => OF_PAIRS.contains(&page) && matches!(byte, 0x40..=0xfe),
    }
}

/// The character of several bytes.
pub fn decode_all(page: i32, bytes: &[u8]) -> char {
    let find = || {
        if page == UTF_8 {
            return std::str::from_utf8(bytes).ok()?.chars().next();
        }
        let set = OF_PAIRS.iter().position(|p| *p == page)?;
        let &[first, second] = bytes else { return None };
        let row = usize::from(first.checked_sub(0x81)?);
        let at = 2 * ROOM * set + row * COLUMNS + usize::from(second.checked_sub(0x40)?);
        let code = u16::from_be_bytes([*PAIRS.get(at)?, *PAIRS.get(at + ROOM)?]);
        char::from_u32(code.into()).filter(|&c| c != '\0')
    };
    find().unwrap_or(char::REPLACEMENT_CHARACTER)
}

/// The character of a byte: in a set that is not here, as in the one for western Europe.
pub fn decode(page: i32, byte: u8) -> char {
    if byte < 0x80 {
        return char::from(byte);
    }
    if page == 932 && matches!(byte, 0xa1..=0xdf) {
        // Half as wide as the others.
        return char::from_u32(0xff61 - 0xa1 + u32::from(byte)).unwrap_or(char::REPLACEMENT_CHARACTER);
    }
    if page == UTF_8 || OF_PAIRS.contains(&page) {
        return char::REPLACEMENT_CHARACTER;
    }
    if page == MAC {
        return crate::mac_roman::decode(&[byte]).chars().next().unwrap_or(char::REPLACEMENT_CHARACTER);
    }
    let find = |page: i32| PAGES.iter().find(|(p, _)| *p == page);
    let (_, chars) = find(page).or_else(|| find(1252)).expect("a page for western Europe");
    chars.chars().nth(usize::from(byte - 0x80)).unwrap_or(char::REPLACEMENT_CHARACTER)
}

/// The signs that Wingdings has for its codes from 0x20 on, 16 in a row; `\0` for the ornaments that Unicode
/// has hardly a font for.
const WINGDINGS: [&str; 14] = [
    " ✏✂✁👓🔔📖🕯☎✆✉✉📪📫📬📭",
    "📁📂📄📄📄🗄⌛⌨🖱🖲💻💾💾💾✇✍",
    "✍✌👌👍👎☜☞☝☟✋☺😐☹💣☠🏳",
    "🏳✈☼💧❄✝✞✝✠✡☪☯ॐ☸♈♉",
    "♊♋♌♍♎♏♐♑♒♓&&●❍■□",
    "❐❑❒◆◆◆❖◆⌧⍓⌘❀✿❝❞\0",
    "⓪①②③④⑤⑥⑦⑧⑨⑩⓿❶❷❸❹",
    "❺❻❼❽❾❿\0\0\0\0\0\0\0\0·•",
    "\0○⭘◉◉◎○▪◻▴✦★✶✴✹✵",
    "⌖⌖⟡⌑\0✪✰🕐🕑🕒🕓🕔🕕🕖🕗🕘",
    "🕙🕚🕛\0\0\0\0\0\0\0\0\0\0\0\0\0",
    "\0\0\0\0\0⌫⌦⮘➢⮙⮛⮈⮊⮉⮋←",
    "→↑↓↖↗↙↘←→↑↓↖↗↙↘⇦",
    "⇨⇧⇩⬄⇳⬁⬀⬃⬂▭▫✘✔☒☑\0",
];

/// WordPerfect's fonts have the characters of one of its sets each, in its order, from 0x21 on: these are the ones
/// that real documents use, or that stand between them; `\0` for others. Its quotation marks and dashes are in the
/// first.
const WORD_PERFECT: [(&str, &str); 4] = [
    ("WP TypographicSymbols", "•○■•*¶§¡¿«»£¥₧ƒªº½¼¢²ⁿ®©¤¾³‛’‘‟”“–—‹›○□†‡™℠℞●◦■▪□▫‒ﬀﬃﬄﬁﬂ…\0\0\0\0\0‚„⅓⅔⅛⅜⅝⅞"),
    ("WP MathA", "−±≤≥∝\0\0\0÷\0\0\0\0≈≡∈∩\0∑∞¬→←↑↓↔\0▸◂▴▾\0\0\0•Å°µ"),
    ("WP Greek Century", "ΑαΒβ\0\0ΓγΔδΕεΖζΗηΘθ"),
    ("WP IconicSymbolsA", "♥♦♣♠♂♀\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0□"),
];

/// Whether a font has signs for its codes though the file does not say so.
pub fn is_of_signs(font: &str) -> bool {
    font == "Webdings" || font.starts_with("Wingdings")
}

/// The sign that one of Word's or WordPerfect's fonts of signs has for a code, if it is one that people use as a
/// sign rather than as an ornament. Symbol's are in `mac_roman`.
pub fn sign_in(font: &str, code: u8) -> Option<char> {
    let some: &[(u8, char)] = match font {
        "Wingdings" => {
            let row = WINGDINGS.get(usize::from(code / 16).checked_sub(2)?)?;
            let sign = row.chars().nth(usize::from(code % 16));
            return sign.filter(|&c| c != '\0');
        }
        "Wingdings 2" => {
            &[(b'O', '✗'), (b'P', '✓'), (b'Q', '☒'), (b'R', '☑'), (b'S', '☒'), (0x97, '●'), (0xa3, '□')]
        }
        "Wingdings 3" => &[
            (b'p', '▲'),
            (b'q', '▼'),
            (b'r', '△'),
            (b's', '▽'),
            (b't', '◀'),
            (b'u', '▶'),
            (b'v', '◁'),
            (b'w', '▷'),
            (b'}', '▶'),
        ],
        "Webdings" => &[
            (b'3', '◀'),
            (b'4', '▶'),
            (b'5', '▲'),
            (b'6', '▼'),
            (b'a', '✔'),
            (b'c', '□'),
            (b'g', '■'),
            (b'n', '●'),
            (b'r', '✖'),
        ],
        // A box to tick, and an arrow to where one goes on.
        "WP IconicSymbolsA" if code >= 0x80 => &[(0x91, '□'), (0x93, '□'), (0xba, '→')],
        _ => {
            let (_, signs) = WORD_PERFECT.iter().find(|(name, _)| *name == font)?;
            let sign = signs.chars().nth(usize::from(code).checked_sub(0x21)?);
            return sign.filter(|&c| c != '\0');
        }
    };
    some.iter().find(|(own, _)| *own == code).map(|(_, sign)| *sign)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_page_is_whole() {
        for (page, chars) in PAGES {
            assert_eq!(chars.chars().count(), 128, "{page}");
        }
        assert_eq!(
            [(1252, 0x93), (1251, 0xcf), (437, 0x82), (MAC, 0x8e), (1250, 0x8a)].map(|(p, b)| decode(p, b)),
            ['“', 'П', 'é', 'é', 'Š']
        );
        assert_eq!((decode(9999, 0x80), decode(1252, 0x81), decode(1253, b'a')), ('€', '\u{fffd}', 'a'));
        assert!(WINGDINGS.iter().all(|row| row.chars().count() == 16));
        assert_eq!(
            [b'J', 0x6c, 0xa7, 0xd8, 0xe0, 0xfe].map(|c| sign_in("Wingdings", c).unwrap()),
            ['☺', '●', '▪', '➢', '→', '☑']
        );
        assert_eq!((sign_in("Wingdings", 0xff), sign_in("Wingdings 2", b'P')), (None, Some('✓')));
    }

    #[test]
    fn characters_of_several_bytes() {
        assert_eq!(
            [(932, 0x82), (932, 0xb1), (1252, 0x82), (UTF_8, 0xf0)].map(|(p, b)| length(p, b)),
            [2, 1, 1, 4]
        );
        assert_eq!(PAIRS.len(), OF_PAIRS.len() * 2 * ROOM);
        let of = |page: i32, bytes: &[u8]| decode_all(page, bytes);
        assert_eq!(
            [of(932, &[0x82, 0xa0]), of(936, &[0xd6, 0xd0]), of(949, &[0xc7, 0xd1]), of(950, &[0xa4, 0xa4])],
            ['あ', '中', '한', '中']
        );
        assert_eq!((of(UTF_8, "é".as_bytes()), of(UTF_8, "👍".as_bytes())), ('é', '👍'));
        let none = [
            of(932, &[0xfc, 0xfc]),
            of(UTF_8, &[0xed, 0xa0, 0x80]),
            of(1252, &[0x82, 0xa0]),
            decode(936, 0xff),
        ];
        assert_eq!(none, [char::REPLACEMENT_CHARACTER; 4]);
        assert_eq!(decode(932, 0xb1), 'ｱ');
    }
}
