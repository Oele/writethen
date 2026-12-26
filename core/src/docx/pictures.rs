//! Pictures in a .docx: a file for each, and where it stands in the text (ECMA-376 part 1, 20.4 and 20.2).

use std::collections::HashMap;
use std::fmt::Write;
use std::sync::Arc;

use super::{Relations, escape};
use crate::graphic::Graphic;
use crate::rtf::Pngs;

/// The vocabulary of what WriteThen puts beside a picture that Word shows: the QuickDraw picture it is.
pub(crate) const ORIGINAL: &str = "urn:writethen:original";
/// What a point is in the measure of drawings.
pub(crate) const POINT: f64 = 12_700.0;

/// The files of the pictures in a document, each once.
pub(super) struct Media<'a> {
    png: Pngs<'a>,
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
    pub(super) fn new(png: Pngs<'a>) -> Media<'a> {
        Media { png, files: Vec::new(), known: HashMap::new(), count: 0, unseen: 0 }
    }

    /// The endings of the files, each with its type.
    pub(super) fn types(&self) -> Vec<(&'static str, &'static str)> {
        let all = [("jpeg", "image/jpeg"), ("pict", "image/x-pict"), ("png", "image/png")];
        all.into_iter().filter(|(ending, _)| self.files.iter().any(|(_, e, _)| e == ending)).collect()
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
        let (shown, original) = known.unwrap_or_else(|| {
            let files = if let Some(jpeg) = crate::pict::jpeg_in(&pict) {
                (self.add("jpeg", jpeg.into()), None)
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
                write!(
                    blip,
                    "><a:extLst><a:ext uri=\"{{5B7D2C1E-8F34-4A96-9C0B-6E1D3F7A2B58}}\">\
                     <o:original xmlns:o=\"{ORIGINAL}\" r:embed=\"{id}\"/></a:ext></a:extLst></a:blip>"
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
