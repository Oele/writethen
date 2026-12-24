//! Prints what WriteThen reads from WriteNow files and, with the lab's metrics, from RTF and MacWrite
//! documents: each paragraph's ruler and runs, and the main text's block heights. For looking at
//! experiment results; `cargo run --example wndump FILE...`. With WNDUMP_PICTURES=FOLDER the pictures of all
//! documents are written there, numbered from 0000.pict.

use writethen_core::document::Break;
use writethen_core::format::Room;
use writethen_core::layout::ScreenMetrics;
use writethen_core::{macwrite, rtf_read, style::StyleSheet, wn, wn2};

/// How many pictures were written.
static COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn main() {
    for path in std::env::args().skip(1) {
        println!("== {path}");
        let data = match std::fs::read(&path) {
            Ok(d) => d,
            Err(e) => {
                println!("   cannot read: {e}");
                continue;
            }
        };
        if let Ok(h) = wn::main_text_heights(&data) {
            println!("   block heights {h:?}");
        }
        let read = if rtf_read::is_rtf(&data) || macwrite::is_macwrite(&data) {
            let lab = std::env::var("WRITETHEN_LAB").expect("WRITETHEN_LAB");
            let metrics = std::fs::read_to_string(format!("{lab}/metrics.txt")).expect("metrics.txt in it");
            let metrics = ScreenMetrics::parse(&metrics);
            let read = rtf_read::read(&data, &[], &metrics).or_else(|| macwrite::read(&data, &metrics));
            read.ok_or("damaged".to_owned())
        } else {
            wn2::read_any(&data).map_err(|e| format!("{e:?}"))
        };
        let doc = match read {
            Ok(d) => d,
            Err(e) => {
                println!("   cannot parse: {e:?}");
                continue;
            }
        };
        story("", &doc.body);
        // The document's own styles, and those of WriteNow's that are not as in a new one.
        let new = StyleSheet::default();
        for n in doc.styles.numbers().filter(|&n| doc.styles.get(n) != new.get(n)) {
            let s = doc.styles.get(n).expect("a style");
            let (c, base) = (&s.chars, s.based_on);
            println!("   style {n} {:?} {:?} based on {base}: {} {}", s.name, s.kind, c.font, c.size);
            if doc.styles.get(n).map(|s| (&s.chars, &s.para)) != new.get(n).map(|s| (&s.chars, &s.para)) {
                println!(
                    "      {c:?}\n      {:?} next {} sets {:x} {:x}",
                    s.para, s.next, s.char_sets, s.para_sets
                );
            }
        }
        println!("   paper {:?}", doc.paper);
        println!("   {:?} pages {:?} {:?}", doc.numbering, doc.header_pages, doc.footer_pages);
        for (kind, stories) in
            [("header", &doc.headers), ("footer", &doc.footers), ("footnote", &doc.footnotes)]
        {
            for (i, s) in stories.iter().enumerate() {
                println!("   {kind} {i}:");
                story("   ", s);
            }
        }
    }
}

/// The room above and below a paragraph, if there is any.
fn room(r: Room) -> String {
    let none = if r.none_between { " none in the same style" } else { "" };
    if r == Room::default() { String::new() } else { format!(" room {} {}{none}", r.above.0, r.below.0) }
}

fn ruler(f: &writethen_core::format::ParaFormat) -> String {
    let tabs: Vec<_> = f.tabs.iter().map(|t| format!("{} {:?}", t.position.0, t.kind)).collect();
    format!(
        "style {} {:?} spacing {:?} left {:?} first {:?} right {:?} tabs [{}]{}",
        f.style,
        f.alignment,
        f.line_spacing,
        f.left_margin,
        f.first_line,
        f.right_margin,
        tabs.join(", "),
        room(f.room),
    )
}

fn story(indent: &str, s: &writethen_core::document::Story) {
    {
        for (i, p) in s.paragraphs.iter().enumerate() {
            if let Some(t) = &p.table_before {
                println!("{indent}   table {:?} {:?}", t.rect, t.format);
                println!("{indent}     ruler {}", ruler(&t.ruler));
                for c in &t.cells {
                    println!(
                        "{indent}     cell {:?} state {} fill {:?} borders {:?}",
                        c.rect, c.format.state, c.format.fill, c.format.borders
                    );
                    story(&format!("{indent}       "), &c.story);
                }
            }
            println!(
                "{indent}   ¶{i} {}{}{}{}",
                ruler(&p.format),
                match p.break_before {
                    Break::None => "",
                    Break::Page => " after a page break",
                    Break::Column => " after a column break",
                },
                if p.keep { " kept" } else { "" },
                p.mark
                    .as_ref()
                    .map_or(String::new(), |m| format!(" mark {} {} style {}", m.font, m.size, m.style))
            );
            let mut at = 0;
            for r in p.runs() {
                let text: String = p.text()[at..at + r.len].chars().take(120).collect();
                let c = &r.format;
                let mut style = Vec::new();
                for (on, name) in [
                    (c.bold, "bold"),
                    (c.italic, "italic"),
                    (c.outline, "outline"),
                    (c.shadow, "shadow"),
                    (c.condense, "condense"),
                    (c.extend, "extend"),
                    (c.strike, "strike"),
                ] {
                    if on {
                        style.push(name);
                    }
                }
                let number = format!("in style {}", c.style);
                if c.style != 0 {
                    style.push(&number);
                }
                println!(
                    "{indent}      {} {} {} {:?} {:?} {:?}  {text:?}",
                    c.font,
                    c.size,
                    style.join("+"),
                    c.underline,
                    c.vertical,
                    c.color
                );
                if let Some(g) = &r.graphic {
                    let (n, shown) = (g.pict().len(), writethen_core::pict::size(g.pict()));
                    println!("{indent}      picture {} by {}, {n} bytes, {shown:?}", g.width(), g.ascent());
                    if let Ok(folder) = std::env::var("WNDUMP_PICTURES") {
                        let count = COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let path = std::path::Path::new(&folder).join(format!("{count:04}.pict"));
                        std::fs::write(&path, g.pict()).expect("a writable WNDUMP_PICTURES");
                        println!("{indent}      in {}", path.display());
                    }
                }
                at += r.len;
            }
        }
    }
}
