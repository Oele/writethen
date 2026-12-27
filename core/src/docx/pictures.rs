//! Pictures in a .docx: a file for each, and where it stands in the text (ECMA-376 part 1, 20.4 and 20.2).

use std::collections::HashMap;
use std::fmt::Write;
use std::sync::Arc;

use super::{Relations, escape};
use crate::document::Document;
use crate::graphic::Graphic;
use crate::of_word::MadeOf;
use crate::rtf::Pngs;

/// The vocabulary of what WriteThen puts beside a picture that Word shows: the QuickDraw picture it is.
pub(crate) const ORIGINAL: &str = "urn:writethen:original";
/// What a point is in the measure of drawings.
pub(crate) const POINT: f64 = 12_700.0;

/// The endings of picture files, with their types.
const KINDS: [(&str, &str); 7] = [
    ("bmp", "image/bmp"),
    ("gif", "image/gif"),
    ("jpeg", "image/jpeg"),
    ("pict", "image/x-pict"),
    ("png", "image/png"),
    ("tiff", "image/tiff"),
    ("webp", "image/webp"),
];

/// The ending for a file of an image, which its first bytes tell; None if it is none of those that a shell decodes.
pub(crate) fn ending(file: &[u8]) -> Option<&'static str> {
    match file {
        [0x89, b'P', b'N', b'G', ..] => Some("png"),
        [0xff, 0xd8, ..] => Some("jpeg"),
        [b'G', b'I', b'F', b'8', ..] => Some("gif"),
        [b'B', b'M', ..] => Some("bmp"),
        [b'I', b'I', b'*', 0, ..] | [b'M', b'M', 0, b'*', ..] => Some("tiff"),
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => Some("webp"),
        _ => None,
    }
}

/// The files of the pictures in a document, each once.
pub(super) struct Media<'a> {
    png: Pngs<'a>,
    /// The files that pictures were made of: [`crate::of_word::WordFile::pictures`].
    made_of: &'a [MadeOf],
    /// Nothing is to be decoded where the file is read, so each picture is beside the file that it was made of.
    whole: bool,
    /// Each with its name, its ending and its bytes.
    files: Vec<(String, &'static str, Arc<[u8]>)>,
    /// The pictures' files by where their bytes are: the one to show, and the original if that is another.
    known: HashMap<*const u8, (usize, Option<usize>)>,
    /// How many pictures there have been.
    count: usize,
    /// And how many of them only WriteThen can show.
    pub(super) unseen: usize,
}

impl<'a> Media<'a> {
    pub(super) fn new(doc: &'a Document, png: Pngs<'a>, whole: bool) -> Media<'a> {
        let made_of = doc.word.as_ref().map_or(&[][..], |word| &word.pictures);
        Media { png, made_of, whole, files: Vec::new(), known: HashMap::new(), count: 0, unseen: 0 }
    }

    /// The endings of the files, each with its type.
    pub(super) fn types(&self) -> Vec<(&'static str, &'static str)> {
        KINDS.into_iter().filter(|(ending, _)| self.files.iter().any(|(_, e, _)| e == ending)).collect()
    }

    pub(super) fn files(&self) -> impl Iterator<Item = (&str, &[u8])> {
        self.files.iter().map(|(name, _, data)| (name.as_str(), &data[..]))
    }

    fn add(&mut self, ending: &'static str, data: Arc<[u8]>) -> usize {
        self.files.push((format!("media/image{}.{ending}", self.files.len() + 1), ending, data));
        self.files.len() - 1
    }

    /// The `w:drawing` of a picture, for a part with these relations.
    pub(super) fn drawing(
        &mut self,
        graphic: &Graphic,
        description: Option<&str>,
        relations: &mut Relations,
    ) -> String {
        let pict = graphic.shared_pict();
        let known = self.known.get(&pict.as_ptr()).copied();
        let made_of = self.made_of.iter().find(|(made, _)| Arc::ptr_eq(made, &pict)).map(|(_, file)| file);
        let made_of = made_of.and_then(|file| Some((ending(file)?, file)));
        let (shown, original) = known.unwrap_or_else(|| {
            let files = if let Some(jpeg) = crate::pict::jpeg_in(&pict) {
                (self.add("jpeg", jpeg.into()), None)
            } else if let Some((ending, file)) = made_of {
                let shown = self.add(ending, Arc::clone(file));
                (shown, self.whole.then(|| self.add("pict", Arc::clone(&pict))))
            } else if let Some(png) = (self.png)(graphic) {
                (self.add("png", png), Some(self.add("pict", Arc::clone(&pict))))
            } else {
                (self.add("pict", Arc::clone(&pict)), None)
            };
            self.known.insert(pict.as_ptr(), files);
            files
        });
        self.count += 1;
        self.unseen += usize::from(self.files[shown].1 == "pict");
        let n = self.count;

        let ([top, left, bottom, right], frame) = (graphic.picture(), graphic.frame());
        let [width, height] = [frame[3] - frame[1], frame[2] - frame[0]].map(|side| side.max(1.0) * POINT);
        let size = format!("cx=\"{width}\" cy=\"{height}\"");
        let shown = relations.add("image", &self.files[shown].0);
        let mut blip = format!("<a:blip r:embed=\"{shown}\"");
        match original {
            Some(original) => {
                let id = relations.add("image", &self.files[original].0);
                let made = if made_of.is_some() { " made=\"1\"" } else { "" };
                write!(
                    blip,
                    "><a:extLst><a:ext uri=\"{{5B7D2C1E-8F34-4A96-9C0B-6E1D3F7A2B58}}\">\
                     <o:original xmlns:o=\"{ORIGINAL}\" r:embed=\"{id}\"{made}/></a:ext></a:extLst></a:blip>"
                )
                .unwrap();
            }
            None => blip.push_str("/>"),
        }
        // What is cut off at each side, in thousandths of a percent.
        let part = |n: f64, of: f64| if of > 0.0 { (n / of * 100_000.0).round() } else { 0.0 };
        let crops = [
            ("l", part(frame[1] - left, right - left)),
            ("t", part(frame[0] - top, bottom - top)),
            ("r", part(right - frame[3], right - left)),
            ("b", part(bottom - frame[2], bottom - top)),
        ];
        if crops.iter().any(|(_, crop)| *crop != 0.0) {
            blip.push_str("<a:srcRect");
            for (side, crop) in crops.iter().filter(|(_, crop)| *crop != 0.0) {
                write!(blip, " {side}=\"{crop}\"").unwrap();
            }
            blip.push_str("/>");
        }
        let mut about = String::new();
        if let Some(description) = description {
            about.push_str(" descr=\"");
            escape(description, &mut about);
            about.push('"');
        }
        const A: &str = "http://schemas.openxmlformats.org/drawingml/2006/main";
        const PICTURE: &str = "http://schemas.openxmlformats.org/drawingml/2006/picture";
        format!(
            "<w:drawing><wp:inline distT=\"0\" distB=\"0\" distL=\"0\" distR=\"0\"><wp:extent {size}/>\
             <wp:docPr id=\"{n}\" name=\"Picture {n}\"{about}/><wp:cNvGraphicFramePr><a:graphicFrameLocks xmlns:a=\"{A}\" \
             noChangeAspect=\"1\"/></wp:cNvGraphicFramePr><a:graphic xmlns:a=\"{A}\"><a:graphicData uri=\"{PICTURE}\">\
             <pic:pic xmlns:pic=\"{PICTURE}\"><pic:nvPicPr><pic:cNvPr id=\"{n}\" name=\"Picture {n}\"/>\
             <pic:cNvPicPr/></pic:nvPicPr><pic:blipFill>{blip}<a:stretch><a:fillRect/></a:stretch></pic:blipFill>\
             <pic:spPr><a:xfrm><a:off x=\"0\" y=\"0\"/><a:ext {size}/></a:xfrm><a:prstGeom prst=\"rect\"><a:avLst/>\
             </a:prstGeom></pic:spPr></pic:pic></a:graphicData></a:graphic></wp:inline></w:drawing>"
        )
    }
}
