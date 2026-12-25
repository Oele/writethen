//! The document as text, RTF and .docx, for Save As (X1, spec/export.md, docs/docx.md).

use super::{Session, clipboard::private};
use crate::document::{Paragraph, special};
use crate::layout::{Line, Metrics};
use crate::print::{Home, Part};
use crate::{docx, rtf};

impl<M: Metrics> Session<M> {
    /// The main text with a line feed between paragraphs, a table's cells with tabs between
    /// them and a line for each row. With `line_breaks`, a line feed after each line too.
    pub fn export_text(&self, line_breaks: bool) -> String {
        let main = self.main_now();
        let body = line_breaks.then(|| self.layout_of(Part::Body));
        let mut out = String::new();
        for (p, paragraph) in main.paragraphs.iter().enumerate() {
            if p > 0 {
                out.push('\n');
            }
            let mut left = None;
            for (c, cell) in paragraph.table_before.iter().flat_map(|t| &t.cells).enumerate() {
                match left.replace(cell.rect.left) {
                    None => {}
                    Some(before) => out.push(if before < cell.rect.left { '\t' } else { '\n' }),
                }
                let lines = line_breaks.then(|| self.layout_of(Part::Cell(Home::Body, p, c)));
                for (i, paragraph) in cell.story.paragraphs.iter().enumerate() {
                    if i > 0 {
                        out.push('\n');
                    }
                    plain(paragraph, lines.as_ref().map(|l| &l.paragraphs[i][..]), &mut out);
                }
            }
            if left.is_some() {
                out.push('\n');
            }
            plain(paragraph, body.as_ref().map(|l| &l.paragraphs[p][..]), &mut out);
        }
        out
    }

    /// The document as RTF, with the PNG files that `png` has of its pictures.
    pub fn export_rtf(&self, png: rtf::Pngs) -> String {
        rtf::to_rtf_with(&self.document(), &self.metrics, png)
    }

    /// The same as Word's .docx.
    pub fn export_docx(&self, png: rtf::Pngs) -> docx::Written {
        docx::to_docx_with(&self.document(), &self.metrics, None, png)
    }
}

/// A paragraph's text without its markers, fields and pictures, in one line or in `lines`.
fn plain(paragraph: &Paragraph, lines: Option<&[Line]>, out: &mut String) {
    let text = paragraph.text();
    let whole = std::iter::once(0..text.len());
    let ranges: Vec<_> =
        lines.map_or_else(|| whole.collect(), |l| l.iter().map(|l| l.range.clone()).collect());
    for (i, range) in ranges.into_iter().enumerate() {
        if i > 0 {
            out.push('\n');
        }
        let kept = |&c: &char| !(special::is_marker(c) || private(c));
        out.extend(text[range].chars().filter(kept));
    }
}
