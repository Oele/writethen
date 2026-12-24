//! Converts a WriteNow or MacWrite document to RTF, or with --text to plain text (paragraphs on lines). An
//! RTF file is read and written anew.
//!
//!     cargo run --example wn2rtf -- [--text] FILE.wn

use std::process::ExitCode;

/// Enough to tell which tab stop a tab goes to, most of the time.
struct EvenWidths;

impl writethen_core::layout::Metrics for EvenWidths {
    fn advance(&self, format: &writethen_core::format::CharFormat, _: char) -> f64 {
        f64::from(format.size) / 2.0
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let text = args.iter().any(|a| a == "--text");
    let Some(path) = args.iter().find(|a| !a.starts_with("--")) else {
        eprintln!("usage: wn2rtf [--text] FILE");
        return ExitCode::from(2);
    };
    let data = match std::fs::read(path) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("{path}: {e}");
            return ExitCode::FAILURE;
        }
    };
    let other = writethen_core::rtf_read::read(&data, &[], &EvenWidths);
    let read = match other.or_else(|| writethen_core::macwrite::read(&data, &EvenWidths)) {
        Some(doc) => Ok(doc),
        None => writethen_core::wn2::read_any(&data),
    };
    match read {
        Ok(doc) if text => {
            for p in &doc.body.paragraphs {
                println!("{}", p.text());
            }
            ExitCode::SUCCESS
        }
        Ok(doc) => {
            print!("{}", writethen_core::rtf::to_rtf(&doc, &EvenWidths));
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{path}: {e}");
            ExitCode::FAILURE
        }
    }
}
