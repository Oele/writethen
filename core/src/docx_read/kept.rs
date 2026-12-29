//! What a file has beside its text and goes back into it (`of_word.rs`).

use std::sync::Arc;

use super::styles::Styles;
use super::{Package, Walker, lists};
use crate::document::Document;
use crate::docx::xml::{Event, Ns, Xml};
use crate::docx::{compat_setting, margins};
use crate::of_word::{Lines, Page, Properties, Settings, WordFile};
use crate::rtf_read::Reader;

/// Characters of a property, and how many of them somebody can have named.
const LONGEST: usize = 100_000;
const MOST: usize = 2000;
/// Each place of a paragraph is looked for among these.
const MOST_PLACES: usize = 300;
/// No tab stops but those that the paragraphs have, as WriteThen writes it.
const NO_TABS: i32 = 30_000;

impl WordFile {
    pub(super) fn of(walker: &Walker, lists: lists::Lists, document: &Document) -> WordFile {
        let (r, styles) = (&walker.names.r, &walker.styles);
        let number = |n: i32| {
            let number = r.number_of(Some(n), false);
            document.styles.get(number).map(|style| (number, style.name.clone()))
        };
        let items = styles.items.iter().filter_map(|(&n, item)| {
            let (number, name) = number(n)?;
            Some((number, name, (item.list.clone()?, item.level.unwrap_or(0))))
        });
        let page = walker.sections[0].page;
        let between = if page.columns > 1 { page.gap / 2 } else { i32::MAX };
        // What binds the pages at the right is told apart there, and written beside the margin again.
        let outer = page.outer.filter(|_| r.ours && page.columns <= 1).unwrap_or(0);
        let of_page = [page.left.min(between), (page.right - outer).max(0).min(between)];
        let keeps = r.keeps_of_styles.iter().filter(|(_, keeps)| **keeps != [false; 3]);
        let keeps = keeps.filter_map(|(&n, &keeps)| Some((n, document.styles.get(n)?.name.clone(), keeps)));
        let unseen = styles.unseen.iter().filter_map(|(&n, unseen)| {
            let (number, name) = number(n)?;
            Some((number, name, Arc::clone(unseen)))
        });
        let names_in_file = styles.names.iter().filter_map(|(&(character, n), in_file)| {
            let number = r.number_of(Some(n), character);
            let style = document.styles.get(number)?;
            Some((number, style.name.clone(), Arc::clone(in_file)))
        });
        let mut names_in_file: Vec<_> = names_in_file.collect();
        names_in_file.sort_unstable_by_key(|(number, ..)| *number);
        WordFile {
            lists,
            items: items.collect(),
            style_ids: names(styles, number),
            names: names_in_file,
            language: Some(walker.names.full_language.clone()).filter(|l| !l.is_empty()),
            margins: Some((of_page, margins(document))),
            page: Page {
                size: page.size,
                margins: (page.like_word || !r.ours).then_some([
                    [page.top.unwrap_or(1440), page.bottom.unwrap_or(1440)],
                    [page.header, page.footer],
                ]),
                trays: page.trays,
                grid: page.grid,
            },
            default_tab: Some(r.default_tab).filter(|&tab| (100..NO_TABS).contains(&tab)),
            widow_control: styles.widow_control,
            places: places(r),
            lines: lines(r, r.number_of(Some(styles.normal), false)),
            keeps: keeps.collect(),
            unseen: unseen.collect(),
            fonts: walker.package.looks_of_fonts(),
            pictures: walker.pictures.made_of.clone(),
            settings: settings(&walker.package.settings),
            properties: properties(walker.package),
        }
    }
}

fn places(r: &Reader) -> Vec<i32> {
    let mut places: Vec<_> = r.places.iter().collect();
    places.sort_by_key(|(_, often)| std::cmp::Reverse(**often));
    places.into_iter().take(MOST_PLACES).map(|(&at, _)| at).collect()
}

fn lines(r: &Reader, normal: u8) -> Vec<(u8, Lines)> {
    // A document has none that is less than one line, so only a style can say of itself that it had one. A point at least
    // is what each line has.
    let is_told = |lines: &Lines| match lines {
        Lines::Times(n) => *n > 240,
        Lines::Twips(n) => !(0..=22).contains(n),
    };
    let mut of_text: Vec<_> = r.lines_of_text.iter().filter(|(lines, _)| is_told(lines)).collect();
    of_text.sort_by_key(|(_, often)| std::cmp::Reverse(**often));
    // Without a word on it there is one line. WriteThen says that in points, but for a document that came from Word.
    let in_lines = of_text.iter().any(|(lines, _)| matches!(lines, Lines::Times(_)));
    let is_said = r.lines_of_styles.contains_key(&normal);
    let one = (!r.ours || in_lines || !is_said).then_some((0, Lines::Times(240)));
    let of_styles = r.lines_of_styles.iter().map(|(&n, &lines)| (n, lines));
    of_styles.chain(of_text.into_iter().take(MOST).map(|(&lines, _)| (0, lines))).chain(one).collect()
}

/// The names in the file of the paragraph styles.
fn names(styles: &Styles, number: impl Fn(i32) -> Option<(u8, String)>) -> Vec<(u8, String)> {
    let mut names: Vec<_> =
        styles.paragraph.iter().filter_map(|(id, &n)| Some((number(n)?.0, id.clone()))).collect();
    names.sort_unstable();
    names
}

/// The settings that say how the text is written on and set, in the order of the standard.
pub(super) fn settings(text: &str) -> Settings {
    const FIRST: [&str; 3] = ["writeProtection", "removePersonalInformation", "removeDateAndTime"];
    const BEFORE: [&str; 4] =
        ["trackRevisions", "doNotTrackMoves", "doNotTrackFormatting", "documentProtection"];
    const BEHIND: [&str; 4] =
        ["autoHyphenation", "consecutiveHyphenLimit", "hyphenationZone", "doNotHyphenateCaps"];
    // What a document of an older Word says of lines and signs. Tables and page breaks have it in them here.
    const COMPAT: [&str; 30] = [
        "noTabHangInd",
        "noLeading",
        "spaceForUL",
        "noColumnBalance",
        "balanceSingleByteDoubleByteWidth",
        "noExtraLineSpacing",
        "doNotLeaveBackslashAlone",
        "ulTrailSpace",
        "doNotExpandShiftReturn",
        "spacingInWholePoints",
        "suppressBottomSpacing",
        "suppressTopSpacing",
        "suppressSpacingAtTopOfPage",
        "suppressSpBfAfterPgBrk",
        "usePrinterMetrics",
        "doNotSuppressParagraphBorders",
        "wrapTrailSpaces",
        "footnoteLayoutLikeWW8",
        "forgetLastTabAlignment",
        "adjustLineHeightInTable",
        "noSpaceRaiseLower",
        "doNotUseHTMLParagraphAutoSpacing",
        "useWord97LineBreakRules",
        "applyBreakingRules",
        "doNotWrapTextWithPunct",
        "doNotUseEastAsianBreakRules",
        "useFELayout",
        "doNotUseIndentAsNumberingTabStop",
        "useAltKinsokuLineBreakRules",
        "useAnsiKerningPairs",
    ];
    // Without the second one, no letters that are one sign.
    const NEWER: [&str; 5] = [
        "overrideTableStyleFontSizeAndJustification",
        "enableOpenTypeFeatures",
        "doNotFlipMirrorIndents",
        "useWord2013TrackBottomHyphenation",
        "allowHyphenationAtTrackBottom",
    ];
    let mut settings = Settings { mode: Some(0), ..Settings::default() };
    let mut xml = Xml::new(text);
    while let Some(event) = xml.next() {
        let Event::Start(e) = event else { continue };
        // There are no fields to fill in any more that it could be about.
        if e.ns != Ns::W || e.get("edit") == Some("forms") {
            continue;
        }
        if e.name == "compatSetting" && e.get("name") == Some("compatibilityMode") && settings.mode == Some(0)
        {
            settings.mode = Some(e.val().and_then(|mode| mode.parse().ok()).unwrap_or(0));
        }
        if let (Some(name), Some(says @ ("0" | "1"))) = (e.get("name"), e.val())
            && e.name == "compatSetting"
            && NEWER.contains(&name)
            && !settings.newer.contains(&format!("\"{name}\""))
        {
            settings.newer.push_str(&compat_setting(name, says));
        }
        let places = [
            (&FIRST[..], &mut settings.first),
            (&BEFORE, &mut settings.before),
            (&BEHIND, &mut settings.behind),
            (&COMPAT, &mut settings.compat),
        ];
        for (names, out) in places {
            // Each is there once.
            if names.contains(&e.name) && !out.contains(&format!("<w:{}", e.name)) {
                lists::element(&e, &[], out);
            }
        }
    }
    settings
}

fn properties(package: &Package) -> Properties {
    const CORE: [(&str, &str); 11] = [
        ("title", "dc:title"),
        ("subject", "dc:subject"),
        ("creator", "dc:creator"),
        ("keywords", "cp:keywords"),
        ("description", "dc:description"),
        ("category", "cp:category"),
        ("contentStatus", "cp:contentStatus"),
        ("identifier", "dc:identifier"),
        ("language", "dc:language"),
        ("version", "cp:version"),
        ("created", "dcterms:created"),
    ];
    const COMPANY: [(&str, &str); 2] = [("Manager", "Manager"), ("Company", "Company")];
    let mut properties = Properties {
        core: said(&package.properties[0], &CORE),
        company: said(&package.properties[1], &COMPANY),
        own: Vec::new(),
        labels: Vec::new(),
    };
    let mut xml = Xml::new(&package.properties[3]);
    while let Some(event) = xml.next() {
        let Event::Start(e) = event else { continue };
        if e.name == "label" && properties.labels.len() < MOST {
            let of = |name| Some((name, e.get(name).or(e.get_in(Ns::None, name))?.to_owned()));
            properties.labels.push(
                ["id", "enabled", "method", "siteId", "contentBits", "removed"]
                    .into_iter()
                    .filter_map(of)
                    .collect(),
            );
        }
    }
    let mut name = None;
    let mut xml = Xml::new(&package.properties[2]);
    while let Some(event) = xml.next() {
        let Event::Start(e) = event else { continue };
        if e.name == "property" {
            name = e.get("name").or(e.get_in(Ns::None, "name")).map(str::to_owned);
        } else if e.name != "Properties"
            && let Some(name) = name.take().filter(|_| properties.own.len() < MOST)
        {
            let kind = e.name.to_owned();
            let simple =
                matches!(kind.as_str(), "lpwstr" | "lpstr" | "i4" | "int" | "r8" | "bool" | "filetime");
            let text = super::text_of(&mut xml);
            if simple && text.len() < LONGEST {
                properties.own.push((name, kind, text));
            }
        }
    }
    properties
}

/// What a part says under each of these names.
fn said(text: &str, names: &[(&str, &'static str)]) -> Vec<(&'static str, String)> {
    let mut out: Vec<(&'static str, String)> = Vec::new();
    let mut xml = Xml::new(text);
    while let Some(event) = xml.next() {
        let Event::Start(e) = event else { continue };
        let Some(&(_, name)) = names.iter().find(|(name, _)| *name == e.name) else { continue };
        let text = super::text_of(&mut xml);
        if !text.trim().is_empty() && text.len() < LONGEST && !out.iter().any(|(n, _)| *n == name) {
            out.push((name, text));
        }
    }
    out
}
