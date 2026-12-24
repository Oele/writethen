//! Files that WriteThen cannot read: what they are, as far as that shows, and what somebody can do who has one.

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
/// The old documents of Microsoft's programs, and the name of the part of them that Word's have.
const OLE: &[u8] = b"\xd0\xcf\x11\xe0";
const WORD_PART: &[u8] = b"W\0o\0r\0d\0D\0o\0c\0u\0m\0e\0n\0t\0";

const KINDS: &[(&[u8], Sign, Told)] = &[
    (ZIP, Holds(b"word/document.xml"), WORD),
    (OLE, Holds(WORD_PART), WORD),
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

const WORD: Told = (
    "“{}” is a document of Word.",
    "In Word, choose Save As and the kind Rich Text Format (.rtf). WriteThen can open the file that this makes.",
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
    "If another program can open it, save it there as RTF or as text. WriteThen can open the file that this makes.",
);

/// Whether a file has nothing but text in it.
fn is_text(data: &[u8]) -> bool {
    data.iter().all(|b| *b >= 32 || matches!(b, 9 | 10 | 12 | 13))
}

/// What to say of a file that is no document WriteThen reads: that, and what to do. Nothing if it is text, which can
/// be taken as it is.
pub fn told(name: &str, data: &[u8], to: Use) -> Option<(String, &'static str)> {
    if is_text(data) && !data.starts_with(b"%PDF-") {
        return None;
    }
    let holds = |part: &[u8]| data.windows(part.len()).any(|w| w == part);
    let kind = KINDS.iter().find(|(start, sign, _)| {
        data.starts_with(start)
            && match sign {
                Start => true,
                Holds(part) => holds(part),
                Named(end) => name.to_lowercase().ends_with(end),
            }
    });
    let (what, more) = match kind.map_or(UNKNOWN, |(.., told)| *told) {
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
        for (name, data, start) in [
            ("a.docx", zip("word/document.xml"), "“a.docx” is a document of Word."),
            ("a.doc", [OLE, b"\0\0", WORD_PART].concat(), "“a.doc” is a document of Word."),
            ("a.xls", [OLE, b"\0\0W\0o\0r\0k\0"].concat(), "WriteThen does not know"),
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
        for text in ["", "Dear Ann,\r\n\tthe menu\u{c}", "BM and GIF8", "%PDFs are files"] {
            assert_eq!(told("a.txt", text.as_bytes(), Use::Open), None, "{text}");
        }
    }
}
