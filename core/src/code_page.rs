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

/// The sign that one of Word's fonts of signs has for a code, if it is one that people use as a sign rather
/// than as an ornament. Symbol's are in `mac_roman`.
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
        _ => return None,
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
        assert!(begins_pair(932, 0x82) && !begins_pair(932, 0xb1) && !begins_pair(1252, 0x82));
    }
}
