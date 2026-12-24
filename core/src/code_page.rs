//! The eight-bit character sets RTF files name besides Mac OS Roman: those of DOS and Windows for
//! the alphabets that read from left to right.

/// The characters from 0x80 to 0xff; a byte the set leaves empty is U+FFFD.
const PAGES: [(i32, &str); 8] = [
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
];

/// The Windows code page of a font's `\fcharset`; None for one of no language, or for one that is
/// not here.
pub fn of_charset(charset: i32) -> Option<i32> {
    Some(match charset {
        77 => MAC,
        0 => 1252,
        161 => 1253,
        162 => 1254,
        186 => 1257,
        204 => 1251,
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

/// Whether a byte begins a character of two in one of the sets for Chinese, Japanese and Korean,
/// which are not here.
pub fn begins_pair(page: i32, byte: u8) -> bool {
    match page {
        932 => matches!(byte, 0x81..=0x9f | 0xe0..=0xfc),
        936 | 949 | 950 => matches!(byte, 0x81..=0xfe),
        _ => false,
    }
}

/// The character of a byte: in a set that is not here, as in the one for western Europe.
pub fn decode(page: i32, byte: u8) -> char {
    if byte < 0x80 {
        return char::from(byte);
    }
    if page == MAC {
        return crate::mac_roman::decode(&[byte]).chars().next().unwrap_or(char::REPLACEMENT_CHARACTER);
    }
    let find = |page: i32| PAGES.iter().find(|(p, _)| *p == page);
    let (_, chars) = find(page).or_else(|| find(1252)).expect("a page for western Europe");
    chars.chars().nth(usize::from(byte - 0x80)).unwrap_or(char::REPLACEMENT_CHARACTER)
}

/// The sign that Wingdings has for a code, of those that stand before the items of lists; a bullet for
/// the others. Other fonts of signs are too different to tell.
pub fn wingding(code: u8) -> char {
    match code {
        0x6c => '●',
        0x6e => '■',
        0xa7 => '■',
        0x6f | 0xa8 => '❏',
        0x71 => '❑',
        0x75 | 0x77 | 0x74 => '◆',
        0x76 => '❖',
        0xab | 0xb6 => '★',
        0xd8 => '➢',
        0xdf | 0xe7 => '←',
        0xe0 | 0xe8 | 0xf0 => '→',
        0xe1 => '↑',
        0xe2 => '↓',
        0xfb => '✘',
        0xfc => '✔',
        _ => '•',
    }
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
        assert!(begins_pair(932, 0x82) && !begins_pair(932, 0xb1) && !begins_pair(1252, 0x82));
    }
}
