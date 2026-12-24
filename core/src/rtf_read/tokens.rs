//! RTF's groups, control words and characters.

/// What an RTF file is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Token<'a> {
    Open,
    Close,
    /// A control word and its number.
    Word(&'a str, Option<i32>),
    /// A backslash and a character that is no letter.
    Symbol(u8),
    /// A character of the text, by itself or as `\'` and two digits.
    Byte(u8),
    /// What `\bin` announces.
    Data(&'a [u8]),
}

pub(super) struct Tokens<'a> {
    data: &'a [u8],
    at: usize,
}

impl<'a> Tokens<'a> {
    pub(super) fn new(data: &'a [u8]) -> Tokens<'a> {
        Tokens { data, at: 0 }
    }

    /// Takes the bytes that `wanted` accepts.
    fn take(&mut self, wanted: impl Fn(u8) -> bool) -> &'a [u8] {
        let rest = &self.data[self.at..];
        let len = rest.iter().position(|&b| !wanted(b)).unwrap_or(rest.len());
        self.at += len;
        &rest[..len]
    }

    fn after_backslash(&mut self) -> Option<Token<'a>> {
        let first = *self.data.get(self.at)?;
        if first == b'\'' {
            self.at += 1;
            let digits = self.data.get(self.at..self.at + 2);
            let digits = digits.filter(|d| d.iter().all(u8::is_ascii_hexdigit));
            // Without two digits it stands for nothing.
            let Some(digits) = digits.and_then(|d| std::str::from_utf8(d).ok()) else {
                return Some(Token::Symbol(b'\''));
            };
            self.at += 2;
            return Some(Token::Byte(u8::from_str_radix(digits, 16).unwrap_or(0)));
        }
        if !first.is_ascii_alphabetic() {
            self.at += 1;
            return Some(Token::Symbol(first));
        }
        let word = std::str::from_utf8(self.take(|b| b.is_ascii_alphabetic())).unwrap_or("");
        let negative = self.data.get(self.at) == Some(&b'-')
            && self.data.get(self.at + 1).is_some_and(u8::is_ascii_digit);
        self.at += usize::from(negative);
        let digits = self.take(|b| b.is_ascii_digit());
        let value = digits.iter().fold(0i32, |n, d| n.saturating_mul(10).saturating_add(i32::from(d - b'0')));
        let number = (!digits.is_empty()).then_some(if negative { -value } else { value });
        if self.data.get(self.at) == Some(&b' ') {
            self.at += 1;
        }
        if word == "bin" {
            let len = usize::try_from(number.unwrap_or(0)).unwrap_or(0).min(self.data.len() - self.at);
            let data = &self.data[self.at..self.at + len];
            self.at += len;
            return Some(Token::Data(data));
        }
        Some(Token::Word(word, number))
    }
}

impl<'a> Iterator for Tokens<'a> {
    type Item = Token<'a>;

    fn next(&mut self) -> Option<Token<'a>> {
        self.take(|b| matches!(b, b'\r' | b'\n' | 0));
        let b = *self.data.get(self.at)?;
        self.at += 1;
        match b {
            b'{' => Some(Token::Open),
            b'}' => Some(Token::Close),
            b'\\' => self.after_backslash(),
            b => Some(Token::Byte(b)),
        }
    }
}

/// The name of the program that wrote the file, which some write before the text and LibreOffice after
/// the style sheet.
pub(super) fn generator(data: &[u8]) -> &[u8] {
    let word = b"\\generator ";
    let at = data.windows(word.len()).position(|w| w == word);
    at.map_or(&[], |at| &data[at + word.len()..])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens() {
        let read = |s: &'static str| Tokens::new(s.as_bytes()).collect::<Vec<_>>();
        use Token::*;
        assert_eq!(
            read("{\\b0 a\\par\r\nb\\'e9\\~\\li-20\\tx}"),
            [
                Open,
                Word("b", Some(0)),
                Byte(b'a'),
                Word("par", None),
                Byte(b'b'),
                Byte(0xe9),
                Symbol(b'~'),
                Word("li", Some(-20)),
                Word("tx", None),
                Close
            ]
        );
        assert_eq!(read("\\bin3 }}}{"), [Data(b"}}}"), Open]);
        assert_eq!(read("\\bin99 ab"), [Data(b"ab")]);
        assert_eq!(read("\\'g\\"), [Symbol(b'\''), Byte(b'g')]);
        assert_eq!(read("\\fs99999999999999-"), [Word("fs", Some(i32::MAX)), Byte(b'-')]);
    }
}
