//! Prints the screen width of a text in a font, from the lab's metrics:
//! `measure FONT SIZE TEXT...` with `WRITETHEN_LAB` set (see harness/fontmetrics).

use writethen_core::format::CharFormat;
use writethen_core::layout::{Metrics, ScreenMetrics};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [font, size, text @ ..] = args.as_slice() else {
        eprintln!("usage: measure FONT SIZE TEXT...");
        std::process::exit(2);
    };
    let lab = std::env::var("WRITETHEN_LAB").expect("WRITETHEN_LAB");
    let metrics = ScreenMetrics::parse(
        &std::fs::read_to_string(std::path::Path::new(&lab).join("metrics.txt")).unwrap(),
    );
    let format = CharFormat {
        font: font.replace('_', " ").into(),
        size: size.parse().unwrap(),
        ..CharFormat::default()
    };
    let (ascent, descent) = metrics.vertical(&format);
    println!("ascent {ascent} descent {descent}");
    for text in text {
        let width: f64 = text.chars().map(|c| metrics.advance(&format, c)).sum();
        let spaces = text.chars().filter(|&c| c == ' ').count();
        println!("{width}\t{} chars\t{spaces} spaces\t{text:?}", text.chars().count());
    }
}
