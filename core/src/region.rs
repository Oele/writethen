//! The paper people write on in a region, what they measure with, and a new document for it. WriteNow has US Letter
//! and an inch of margin for everybody.

use crate::document::{Document, Paper};
use crate::format::{ParaFormat, Tab};
use crate::ruler::Scale;
use crate::units::Twips;

/// What Unicode's CLDR (48, supplemental measurement data) says of a region.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Region {
    /// US Letter instead of A4.
    pub letter: bool,
    pub centimetres: bool,
}

/// The regions with US Letter, and those with inches.
const LETTER: [&str; 14] =
    ["BZ", "CA", "CL", "CO", "CR", "GT", "MX", "NI", "PA", "PH", "PR", "SV", "US", "VE"];
const INCHES: [&str; 2] = ["LR", "US"];

impl Region {
    /// That of WriteNow.
    pub const US: Region = Region { letter: true, centimetres: false };

    /// The one with a code of two letters, as in "NL". One that is not known has what most have.
    pub fn of(code: &str) -> Region {
        let code = code.to_ascii_uppercase();
        Region { letter: LETTER.contains(&&*code), centimetres: !INCHES.contains(&&*code) }
    }

    pub fn paper(self) -> Paper {
        if self.letter { Paper::LETTER } else { Paper::of_size(595.0, 842.0, 100).expect("A4") }
    }

    /// Where a margin of an inch or 2.5 cm has its mark on the ruler, and the tabs of a new document.
    fn ruler(self, format: &mut ParaFormat) {
        let scale = Scale { reduction: 100, centimetres: self.centimetres };
        let width = self.paper().width;
        let at = |n: f64| Twips::points(scale.snap(n * scale.number()) as i32);
        let margin = if self.centimetres { 2.5 } else { 1.0 };
        let right = scale.snap(width.as_points() - margin * scale.number()) as i32;
        (format.left_margin, format.first_line) = (at(margin), at(margin));
        format.right_margin = width - Twips::points(right);
        if self.centimetres {
            // Half an inch, an inch and five inches further than the margin, as near as is round.
            for (tab, n) in format.tabs.iter_mut().zip([4.0, 5.0, 15.0]) {
                *tab = Tab { position: at(n), ..*tab };
            }
        }
    }
}

impl Document {
    /// A new, empty document for a region: its paper, and margins of an inch or 2.5 cm.
    pub fn for_region(region: Region) -> Document {
        let mut doc = Document { paper: region.paper(), ..Document::default() };
        let usual = ParaFormat::default();
        let styles = doc.styles.0.iter_mut().flatten().filter_map(|style| style.para.as_mut());
        // Not the style of a table's cells, whose margins are those of the cell.
        for format in styles.chain(doc.body.rulers_mut()).filter(|f| f.left_margin == usual.left_margin) {
            region.ruler(format);
        }
        doc
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::ScreenMetrics;
    use crate::place::WindowPlace;
    use crate::session::Session;
    use crate::style;

    #[test]
    fn regions() {
        assert_eq!(Region::of("US"), Region::US);
        assert_eq!(Region::of("mx"), Region { letter: true, centimetres: true });
        for code in ["NL", "GB", "DE", "JP", "BR", ""] {
            assert_eq!(Region::of(code), Region { letter: false, centimetres: true }, "{code}");
        }
        assert_eq!(Region::of("LR"), Region { letter: false, centimetres: false });
    }

    /// WriteNow's own new document where people have Letter and inches; elsewhere the text is as wide as the paper
    /// leaves between equal margins, and what belongs to it follows.
    #[test]
    fn new_documents() {
        assert_eq!(Document::for_region(Region::US), Document::default());
        for (code, width, left, right) in
            [("NL", 595, 70, 71), ("CA", 612, 70, 71), ("LR", 595, 72, 73), ("US", 612, 72, 72)]
        {
            let doc = Document::for_region(Region::of(code));
            assert_eq!(doc.paper.width, Twips::points(width), "{code}");
            let body = doc.styles.get(style::BODY).and_then(|s| s.para.clone()).unwrap();
            assert_eq!(doc.body.paragraphs[0].format, body, "{code}");
            for n in [style::BODY, style::HEADER, style::FOOTER, style::FOOTNOTE] {
                let ruler = doc.styles.get(n).and_then(|s| s.para.clone()).unwrap();
                let sides = [ruler.left_margin, ruler.first_line, ruler.right_margin];
                assert_eq!(sides, [left, left, right].map(Twips::points), "{code} {n}");
                assert_eq!(ruler.tabs, body.tabs, "{code} {n}");
            }
            let cell = doc.styles.get(style::TABLE).and_then(|s| s.para.clone()).unwrap();
            assert_eq!(cell.left_margin, Twips::points(4), "{code}");
        }
        let tabs = |code| Document::for_region(Region::of(code)).body.paragraphs[0].format.tabs.clone();
        assert_eq!(
            tabs("NL").iter().map(|t| t.position.as_points()).collect::<Vec<_>>(),
            [113.0, 141.0, 425.0]
        );
        assert_eq!(tabs("LR"), ParaFormat::default().tabs);
    }

    /// A text file gets the paper, the font and the ruler of the user's default document, and none of its words.
    #[test]
    fn a_text_file_like_the_default_document() {
        let mut s = Session::open(Document::for_region(Region::of("NL")), ScreenMetrics::default());
        s.insert_header_footer(false);
        s.type_text("Ann Smith");
        s.key("shift+Return").unwrap();
        let mut like = s.document();
        for p in &mut like.body.paragraphs {
            p.change_format_on(0, |f| crate::format::CharFormat { size: 14, ..f.clone() });
            p.format.line_spacing = crate::format::LineSpacing::Fixed(Twips::points(20));
        }
        like.paper.columns = 2;
        let at = WindowPlace::start(&like.paper);
        let text = Document::from_text("One\nTwo", false);
        let got = Session::open_text_like(like.clone(), &at, text, ScreenMetrics::default()).document();
        assert_eq!(got.body.text(), "One\rTwo");
        assert_eq!((got.paper.width, got.paper.columns, &got.styles), (Twips::points(595), 2, &like.styles));
        for p in &got.body.paragraphs {
            assert_eq!(p.format, like.body.paragraphs[0].format);
            assert_eq!(p.format_at(1).size, 14);
        }
        assert!(got.headers.is_empty() && got.footers.is_empty());
    }
}
