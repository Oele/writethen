//! Prints what WriteThen reads from WriteNow files: each paragraph's ruler and runs, and the
//! main text's block heights. For looking at experiment results; `cargo run --example wndump
//! FILE...`.

use writethen_core::document::Break;
use writethen_core::{style::StyleSheet, wn};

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
        match wn::main_text_heights(&data) {
            Ok(h) => println!("   block heights {h:?}"),
            Err(e) => println!("   block heights: {e:?}"),
        }
        let doc = match wn::read(&data) {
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
        }
        println!("   paper {:?}", doc.paper);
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

fn story(indent: &str, s: &writethen_core::document::Story) {
    {
        for (i, p) in s.paragraphs.iter().enumerate() {
            if let Some(t) = &p.table_before {
                println!("{indent}   table {:?} {:?}", t.rect, t.format);
                for c in &t.cells {
                    println!(
                        "{indent}     cell {:?} state {} fill {:?} borders {:?}",
                        c.rect, c.format.state, c.format.fill, c.format.borders
                    );
                    story(&format!("{indent}       "), &c.story);
                }
            }
            let f = &p.format;
            println!(
                "{indent}   ¶{i} style {} {:?} spacing {:?} left {:?} first {:?} right {:?} tabs [{}]{}{}{}",
                f.style,
                f.alignment,
                f.line_spacing,
                f.left_margin,
                f.first_line,
                f.right_margin,
                f.tabs
                    .iter()
                    .map(|t| format!("{} {:?}", t.position.0, t.kind))
                    .collect::<Vec<_>>()
                    .join(", "),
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
                let text: String = p.text()[at..at + r.len].chars().take(80).collect();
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
                }
                at += r.len;
            }
        }
    }
}
