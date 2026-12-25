//! WriteThen for Linux and Windows: the web page in windows of its own, with what a page in a browser
//! cannot do well. What the system does in its own way is in a folder with the system's name.

// Without a black window for what it prints. The tests are to be read.
#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]

mod ask;
mod files;
mod kept;
mod page;
mod places;
mod recover;
mod selftest;
#[cfg(target_os = "linux")]
#[path = "linux/mod.rs"]
mod system;
#[cfg(windows)]
#[path = "windows/mod.rs"]
mod system;
mod window;
mod words;

use std::path::PathBuf;
use std::process::ExitCode;

const HELP: &str = "Usage: writethen [FILE]...
A word processor that aims to behave like WriteNow, for its documents, Word, RTF and text files.

  --selftest FOLDER   tries the program out, with pictures and files in the folder
  --version           tells the version";

fn main() -> ExitCode {
    system::prepare();
    let arguments: Vec<_> = std::env::args_os().skip(1).collect();
    match arguments.first().and_then(|first| first.to_str()) {
        Some("--help" | "-h") => println!("{HELP}"),
        Some("--version") => println!("WriteThen {}", version()),
        Some("--selftest") => {
            let Some(folder) = arguments.get(1) else {
                eprintln!("{HELP}");
                return ExitCode::from(2);
            };
            return system::selftest(PathBuf::from(folder));
        }
        _ => return system::run(arguments.into_iter().map(PathBuf::from).collect()),
    }
    ExitCode::SUCCESS
}

/// The number a build was given, and what the page says of itself.
fn version() -> String {
    let (page, _) = page::file("version.js").unwrap_or_default();
    let page = String::from_utf8_lossy(page);
    let told: Vec<_> = page.split('"').skip(1).step_by(2).collect();
    format!("{} ({})", option_env!("WRITETHEN_VERSION").unwrap_or(env!("CARGO_PKG_VERSION")), told.join(", "))
}
