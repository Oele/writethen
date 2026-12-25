//! Which menu items are dimmed, and what is ticked, in each state (spec/menus.md, "Dimmed items"; M5).

use super::{Part, Session, TableItem, ViewKind};
use crate::layout::Metrics;

impl<M: Metrics> Session<M> {
    /// The titles of the menu items that WriteNow dims as things are, for the shells, which give their
    /// items these titles. A dimmed item's key does nothing either. Undo, Save and Revert are not in it:
    /// they have calls of their own.
    pub fn dimmed(&self) -> Vec<&'static str> {
        let (view, pieces) = (self.view_kind, self.pieces().is_some());
        let some = pieces || !self.selection.is_empty() || self.chosen_cells() > 1;
        let table = self.table_item();
        let in_cell = matches!(self.target, Part::Cell(..));
        let document = view == ViewKind::Document;
        let mut off = Vec::new();
        let mut dim = |when: bool, items: &[&'static str]| {
            if when {
                off.extend_from_slice(items);
            }
        };
        dim(
            !document,
            &["Page Setup…", "Print Preview", "Merge…", "Merge Helper", "Save As Default Document…"],
        );
        dim(!some || pieces, &["Cut", "Clear"]);
        dim(!some, &["Copy", "Change Case…"]);
        dim(pieces, &["Paste"]);
        dim(!document, &["Insert New Header", "Insert New Footer", "Insert New Footnote"]);
        dim(pieces || table == TableItem::ToText, &["Insert Table…", "Text to Table…"]);
        dim(table != TableItem::ToText, &["Table to Text"]);
        dim(
            !document || in_cell,
            &["Page Break", "Column Break", "Keep on Same Page", "Allow to Cross Page"],
        );
        dim(self.copied_ruler.is_none(), &["Paste Ruler"]);
        dim(self.copied_chars.is_none(), &["Paste Font-Size-Style"]);
        let empty = |kind| self.homes_of(kind).is_empty();
        dim(empty(ViewKind::HeaderFooter), &["Header/Footer View"]);
        dim(empty(ViewKind::Footnotes), &["Footnote View"]);
        dim(!document, &["Go to Page…"]);
        off
    }
}

#[cfg(test)]
mod tests {
    use crate::layout::ScreenMetrics;
    use crate::session::Session;

    const VIEW: [&str; 8] = [
        "Page Setup…",
        "Print Preview",
        "Merge…",
        "Merge Helper",
        "Save As Default Document…",
        "Insert New Header",
        "Insert New Footer",
        "Insert New Footnote",
    ];
    const UNSELECTED: [&str; 4] = ["Cut", "Clear", "Copy", "Change Case…"];
    const INSERT: [&str; 2] = ["Insert Table…", "Text to Table…"];
    const BREAKS: [&str; 4] = ["Page Break", "Column Break", "Keep on Same Page", "Allow to Cross Page"];
    const COPIED: [&str; 2] = ["Paste Ruler", "Paste Font-Size-Style"];
    const VIEWS: [&str; 2] = ["Header/Footer View", "Footnote View"];

    /// What M5's photographs of each state's menus show dimmed.
    fn states() -> Vec<(&'static str, Vec<&'static str>)> {
        let page = &["Go to Page…"][..];
        let (text, headers, notes) =
            (&["Table to Text"][..], &["Header/Footer View"][..], &["Footnote View"][..]);
        let several = &["Cut", "Clear", "Paste"][..];
        [
            ("text", &[&UNSELECTED[..], text, &COPIED, &VIEWS][..]),
            ("selected", &[text, &COPIED, &VIEWS]),
            ("mixed", &[text, &COPIED, &VIEWS]),
            ("mixedback", &[text, &COPIED, &VIEWS]),
            ("head", &[&VIEW, &UNSELECTED, text, &BREAKS, &COPIED, notes, page]),
            ("headsel", &[&VIEW, text, &BREAKS, &COPIED, notes, page]),
            ("note", &[&VIEW, &UNSELECTED, text, &BREAKS, &COPIED, headers, page]),
            ("notesel", &[&VIEW, text, &BREAKS, &COPIED, headers, page]),
            ("notesall", &[&VIEW, several, &INSERT, text, &BREAKS, &COPIED, headers, page]),
            ("cell", &[&UNSELECTED, &INSERT, &BREAKS, &COPIED, &VIEWS]),
            ("cellsel", &[&INSERT, &BREAKS, &COPIED, &VIEWS]),
            ("cells", &[&INSERT, &BREAKS, &COPIED, &VIEWS]),
            ("headcell", &[&VIEW, &UNSELECTED, &INSERT, &BREAKS, &COPIED, notes, page]),
            ("docnote", &[&UNSELECTED, text, &COPIED]),
            ("line", &[&UNSELECTED, text, &COPIED, &VIEWS]),
            ("copied", &[&UNSELECTED, text, &VIEWS]),
        ]
        .map(|(state, items)| (state, items.concat()))
        .to_vec()
    }

    #[test]
    fn lab_replay_menu_states() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        for (state, mut want) in states() {
            let Ok(log) = std::fs::read_to_string(lab.join(format!("docs/M5/{state}.log"))) else { continue };
            let mut s = Session::new(&metrics);
            for line in log.lines() {
                // The Size menu, clicked two pixels from where the other experiments do.
                let line = line.replace("menu\t295", "menu\t293");
                s.apply(&line).unwrap_or_else(|e| panic!("{state}: {e}"));
            }
            let mut got = s.dimmed();
            got.sort_unstable();
            want.sort_unstable();
            assert_eq!(got, want, "{state}");
        }
    }
}
