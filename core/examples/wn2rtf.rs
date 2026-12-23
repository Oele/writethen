//! Converts a WriteNow document to RTF, or with --text to plain text (paragraphs on lines).
//!
//!     cargo run --example wn2rtf -- [--text] FILE.wn

use std::process::ExitCode;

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
    match writethen_core::wn2::read_any(&data) {
        Ok(doc) if text => {
            for p in &doc.body.paragraphs {
                println!("{}", p.text());
            }
            ExitCode::SUCCESS
        }
        Ok(doc) => {
            print!("{}", writethen_core::rtf::to_rtf(&doc));
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{path}: {e}");
            ExitCode::FAILURE
        }
    }
}
