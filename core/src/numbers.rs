//! Numbers as people type them.

/// What was typed in a field for a number, or None if that is something else. A comma is the decimal sign there as
/// a full stop is, in every language: nobody types thousands in such a field, and "2,5" may never become 25.
pub fn typed(text: &str) -> Option<f64> {
    let text = text.trim().replace(',', ".");
    let digits = text.strip_prefix(['+', '-']).unwrap_or(&text);
    // Rust itself reads more: "1e3" and "inf".
    if !digits.chars().all(|c| c.is_ascii_digit() || c == '.') {
        return None;
    }
    text.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_comma_is_a_decimal_sign() {
        for (text, number) in [
            ("2,5", 2.5),
            ("2.5", 2.5),
            (" 12 ", 12.0),
            ("0,25", 0.25),
            (",5", 0.5),
            ("3,", 3.0),
            ("-1,5", -1.5),
            ("+4", 4.0),
            ("1,234", 1.234),
            ("007", 7.0),
        ] {
            assert_eq!(typed(text), Some(number), "{text}");
        }
    }

    #[test]
    fn what_is_no_number() {
        for text in [
            "", " ", ",", ".", "-", "2,5,1", "1.234,50", "1,234.50", "2 5", "1e3", "inf", "nan", "0x10",
            "12a", "½", "--1", "1-",
        ] {
            assert_eq!(typed(text), None, "{text}");
        }
    }
}
