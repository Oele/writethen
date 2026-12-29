//! What a text file says: programs write letters in more than one way, and hardly any file tells which it is.

use crate::{code_page, mac_roman};

/// The text of a file that has nothing else in it: UTF-8, UTF-16 with its mark at the start, or a byte for each
/// character, as Notepad and Excel write for Windows and older programs for the Macintosh.
pub fn text_of(data: &[u8]) -> Option<String> {
    let text = match data {
        [0xff, 0xfe, rest @ ..] => wide(rest, u16::from_le_bytes)?,
        [0xfe, 0xff, rest @ ..] => wide(rest, u16::from_be_bytes)?,
        _ if data.iter().any(|&byte| is_control(byte.into())) => return None,
        _ => {
            let data = data.strip_prefix("\u{feff}".as_bytes()).unwrap_or(data);
            std::str::from_utf8(data).map_or_else(|_| narrow(data), str::to_owned)
        }
    };
    (!text.contains(is_control)).then_some(text)
}

/// One that no text has: a tab and the ends of lines and pages are in many.
fn is_control(c: char) -> bool {
    c < ' ' && !matches!(c, '\t' | '\n' | '\x0c' | '\r')
}

fn wide(data: &[u8], unit: fn([u8; 2]) -> u16) -> Option<String> {
    let (pairs, []) = data.as_chunks::<2>() else { return None };
    char::decode_utf16(pairs.iter().map(|&pair| unit(pair))).collect::<Result<_, _>>().ok()
}

/// A byte for each character: the set, that of Windows or of the Macintosh, in which more of them are where they
/// would be in a text. Where that does not tell, only the Macintosh ended lines with a return alone.
fn narrow(data: &[u8]) -> String {
    let windows: String = data.iter().map(|&byte| code_page::decode(1252, byte)).collect();
    // Mac OS 8.5 put the euro sign where the sign for any currency was.
    let mac = mac_roman::decode(data).replace('¤', "€");
    let returns = data.contains(&b'\r') && !data.contains(&b'\n');
    let (of_windows, of_mac) = (fitting(&windows), fitting(&mac));
    if of_mac > of_windows || of_mac == of_windows && returns { mac } else { windows }
}

/// How many characters beyond ASCII fit between the ones beside them.
fn fitting(text: &str) -> usize {
    let after = text.chars().skip(1).chain([' ']);
    let before = [' '].into_iter().chain(text.chars());
    before.zip(text.chars()).zip(after).filter(|&((a, c), b)| !c.is_ascii() && fits(a, c, b)).count()
}

/// Read in the wrong set, é is È or Ž, “ is ì, € is Ä and ’ is Õ or í: a capital behind a small letter, an accent at
/// the wrong end of a word, a letter by itself.
fn fits(before: char, c: char, after: char) -> bool {
    let (behind, ahead) = (before.is_alphabetic(), after.is_alphabetic());
    match c {
        '’' | '–' | '—' | '\u{a0}' | 'à' | 'è' | 'é' => true,
        '‘' | '“' | '„' | '«' => !behind,
        '”' | '»' | '…' => !ahead,
        '€' | '£' | '§' | '°' | '•' | '·' | '©' | '®' | '™' | '½' | '²' => !(behind && ahead),
        'ë' | 'í' | 'ì' | 'ï' | 'ñ' | 'ß' => behind,
        'î' => ahead,
        '¿' | '¡' => !behind && ahead,
        // One of the sets has these where the other has letters of many more languages.
        'Š' | 'š' | 'Ž' | 'ž' | 'Ÿ' | 'Þ' | 'ﬁ' | 'ﬂ' | 'ı' | 'ƒ' | 'π' | 'ª' | 'º' => false,
        _ if c.is_uppercase() => !before.is_lowercase() && (behind || ahead),
        _ => c.is_lowercase() && (behind || ahead),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bytes(page: i32, text: &str) -> Vec<u8> {
        let of_windows = |c| (0..=255).find(|&b| code_page::decode(page, b) == c);
        let byte = |c| if page == code_page::MAC { mac_roman::encode_char(c) } else { of_windows(c) };
        text.chars().map(|c| byte(c).unwrap_or_else(|| panic!("{c} in {page}"))).collect()
    }

    #[test]
    fn whichever_way_it_was_written() {
        let text = "Name\tCity\r\nZoë\t’s-Gravenhage\r\nŁukasz 👍\t“€ 5”\r\n";
        let wide = |mark: [u8; 2], unit: fn(u16) -> [u8; 2]| {
            [mark.to_vec(), text.encode_utf16().flat_map(unit).collect()].concat()
        };
        for data in [
            text.as_bytes().to_vec(),
            format!("\u{feff}{text}").into_bytes(),
            wide([0xff, 0xfe], u16::to_le_bytes),
            wide([0xfe, 0xff], u16::to_be_bytes),
        ] {
            assert_eq!(text_of(&data).as_deref(), Some(text));
        }
        assert_eq!(text_of(b"").as_deref(), Some(""));
        // Neither half a character nor what no text has is taken for one.
        for data in
            [&b"a\0b"[..], b"\xff\xfea", b"\xff\xfea\0\0\0", b"\xff\xfe\0\xd8", b"\xff\xd8\xff\xe0\0\x10JFIF"]
        {
            assert_eq!(text_of(data), None, "{data:?}");
        }
    }

    #[test]
    fn a_byte_for_each_character() {
        for text in [
            "José",
            "Zoë\t€ 1.250",
            "€ 100",
            "het café, de coördinatie en België",
            "’s avonds de auto’s, “zo’n” ding…",
            "“Dear Ann,” he said",
            "Größe, Übermut, Ärger",
            "Straße",
            "Ça va, garçon ? L’été à Nîmes",
            "Muñoz Núñez: ¿qué canción?",
            "blåbær på Ålesund",
            "§ 12 – 20 °C",
        ] {
            for (page, end) in [(1252, "\r\n"), (1252, "\n"), (code_page::MAC, "\r"), (code_page::MAC, "\n")]
            {
                let text = format!("{text}{end}");
                assert_eq!(text_of(&bytes(page, &text)).as_deref(), Some(&*text), "{page}");
            }
        }
        // The same bytes are “don’t” on one and “donít” on the other: the ends of the lines tell.
        assert_eq!(text_of(b"don\x92t\r\n").as_deref(), Some("don’t\r\n"));
        assert_eq!(text_of(b"don\x92t\r").as_deref(), Some("donít\r"));
    }
}
