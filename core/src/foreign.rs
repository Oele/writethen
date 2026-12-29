//! Files that WriteThen cannot read: what they are, as far as that shows, and what somebody can do who has one.

use crate::docx_read::{self, Refusal};
use crate::text_file::text_of;
use crate::wn2;

/// Where the file was to go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Use {
    Open,
    /// Into the text, as a document or a picture.
    Insert,
    /// As the data of a merge, or for its styles.
    Other,
}

/// What is said of a file: a sentence with its name for `{}`, and what to do.
type Told = (&'static str, &'static str);

/// What a file of a kind has, besides how it starts.
enum Sign {
    Start,
    /// This anywhere in it.
    Holds(&'static [u8]),
    /// This at the end of its name.
    Named(&'static str),
}
use Sign::{Holds, Named, Start};

const ZIP: &[u8] = b"PK\x03\x04";

const KINDS: &[(&[u8], Sign, Told)] = &[
    (ZIP, Named(".docx"), DAMAGED_WORD),
    (ZIP, Named(".pages"), PAGES),
    (ZIP, Holds(b"mimetypeapplication/vnd.oasis.opendocument.text"), OPEN_DOCUMENT),
    (b"%PDF", Start, PDF),
    (b"WriteNow", Start, DAMAGED),
    (b"\x89PNG", Start, PICTURE),
    (b"\xff\xd8\xff", Start, PICTURE),
    (b"GIF8", Start, PICTURE),
    (b"BM", Start, PICTURE),
    (b"II*\0", Start, PICTURE),
    (b"MM\0*", Start, PICTURE),
    (b"RIFF", Holds(b"WEBPVP8"), PICTURE),
    (b"\0\0\0", Holds(b"ftypheic"), PICTURE),
    (b"\0\0\0", Holds(b"ftypmif1"), PICTURE),
    (b"\0\0\0", Holds(b"ftypavif"), PICTURE),
];

const LOCKED: Told = (
    "“{}” has a password, and WriteThen cannot open it.",
    "Take the password away in the program that it was made with, and save it there.",
);
const OLD_WORD: Told = (
    "“{}” is a document of an old Word (.doc).",
    "In Word, choose Save As and the kind Word Document (.docx). WriteThen can open the file that this makes.",
);
const DAMAGED_WORD: Told = (
    "“{}” is a document of Word that cannot be read. It may be damaged.",
    "Look for another copy of it, in a backup for instance.",
);
const PAGES: Told = (
    "“{}” is a document of Pages.",
    "In Pages, choose Export To and RTF in the menu File. WriteThen can open the file that this makes.",
);
const OPEN_DOCUMENT: Told = (
    "“{}” is a document of LibreOffice, or of a program like it.",
    "In LibreOffice, choose Save As and the type Rich Text Format (.rtf). WriteThen can open the file that this makes.",
);
const PDF: Told = (
    "“{}” is a PDF, which is made to be read and printed, and not to be changed.",
    "Open the document that it was made from, if you have that. Or select the text where you read the PDF, copy it, and paste it here.",
);
const DAMAGED: Told = (
    "“{}” is a document of WriteNow or WriteThen that cannot be read. It may be damaged.",
    "Look for another copy of it, in a backup for instance.",
);
const PICTURE: Told =
    ("“{}” is a picture.", "To put it in a text, choose Insert Document/Graphic… in the menu File.");
const STRANGE_PICTURE: Told = (
    "“{}” is a kind of picture that WriteThen cannot read here.",
    "Open it in a program for pictures, and save it there as PNG or JPEG.",
);
const UNKNOWN: Told = (
    "WriteThen does not know what kind of file “{}” is.",
    "If another program can open it, save it there as Word (.docx), RTF or text. WriteThen can open the file that this makes.",
);

/// What to say of a file that is no document WriteThen reads: that, and what to do. Nothing if it is text, which
/// [`text_of`] gives.
pub fn told(name: &str, data: &[u8], to: Use) -> Option<(String, &'static str)> {
    if text_of(data).is_some() && !data.starts_with(b"%PDF-") {
        return None;
    }
    let holds = |part: &[u8]| data.windows(part.len()).any(|w| w == part);
    let of_word = match docx_read::refusal(data) {
        Some(Refusal::Locked) => Some(LOCKED),
        Some(Refusal::OldWord) => Some(OLD_WORD),
        Some(Refusal::Damaged) => Some(DAMAGED_WORD),
        Some(Refusal::NoText) | None => None,
    };
    let older = || wn2::is_old(data).then_some(DAMAGED);
    let kind = || {
        let found = KINDS.iter().find(|(start, sign, _)| {
            data.starts_with(start)
                && match sign {
                    Start => true,
                    Holds(part) => holds(part),
                    Named(end) => name.to_lowercase().ends_with(end),
                }
        });
        found.map(|(.., told)| *told)
    };
    let (what, more) = match of_word.or_else(older).or_else(kind).unwrap_or(UNKNOWN) {
        PICTURE if to == Use::Insert => STRANGE_PICTURE,
        PICTURE if to == Use::Other => (PICTURE.0, ""),
        told => told,
    };
    Some((what.replace("{}", name), more))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_file_is() {
        let zip = |part: &str| [ZIP, b"\x14\0\0\0", part.as_bytes(), b"\0\x01"].concat();
        // The name of what is in it, at the start of an entry of 128 bytes.
        let ole = |part: &str| {
            let name: Vec<u8> = part.encode_utf16().flat_map(u16::to_le_bytes).collect();
            [&b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1"[..], &[0; 504], &name, &[0; 128]].concat()
        };
        for (name, data, start) in [
            ("a.docx", zip("word/document.xml"), "“a.docx” is a document of Word that cannot be read."),
            ("a.doc", ole("WordDocument"), "“a.doc” is a document of an old Word (.doc)."),
            ("b.docx", ole("EncryptedPackage"), "“b.docx” has a password"),
            ("a.xls", ole("Workbook"), "WriteThen does not know"),
            ("A.Pages", zip("Index/Document.iwa"), "“A.Pages” is a document of Pages."),
            ("a.numbers", zip("Index/Document.iwa"), "WriteThen does not know"),
            (
                "a.odt",
                zip("mimetypeapplication/vnd.oasis.opendocument.text"),
                "“a.odt” is a document of LibreOffice",
            ),
            ("a.pdf", b"%PDF-1.4\nplain\n".to_vec(), "“a.pdf” is a PDF"),
            ("a.wn", b"WriteNow\0\x01".to_vec(), "“a.wn” is a document of WriteNow"),
            ("a.jpg", b"\xff\xd8\xff\xe0\0\x10JFIF".to_vec(), "“a.jpg” is a picture."),
            ("a.heic", b"\0\0\0\x24ftypheic\0".to_vec(), "“a.heic” is a picture."),
            ("noise", vec![0, 1, 2], "WriteThen does not know what kind of file “noise” is."),
        ] {
            let (said, more) = told(name, &data, Use::Open).expect(name);
            assert!(said.starts_with(start) && !more.is_empty(), "{name}: {said}");
        }
        let png = b"\x89PNG\r\n\x1a\n";
        assert!(told("a.png", png, Use::Insert).unwrap().1.contains("JPEG"));
        assert_eq!(told("a.png", png, Use::Other), Some(("“a.png” is a picture.".to_owned(), "")));
        // One of WriteNow 2.2 with a wrong byte, which still shows what it is.
        let older = wn2::write(&crate::document::Document::from_text("Dear Ann", false)).unwrap();
        let damaged = (8..older.len()).find_map(|at| {
            let mut data = older.clone();
            data[at] ^= 0xff;
            (wn2::is_old(&data) && wn2::read(&data).is_err()).then_some(data)
        });
        assert!(told("letter", &damaged.unwrap(), Use::Open).unwrap().0.contains("damaged"));
        for text in ["", "Dear Ann,\r\n\tthe menu\u{c}", "BM and GIF8", "%PDFs are files"] {
            assert_eq!(told("a.txt", text.as_bytes(), Use::Open), None, "{text}");
        }
    }
}
