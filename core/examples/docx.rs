//! Reads .docx files and prints their text, a line for each paragraph, for comparing it with other programs'.
//!
//! cargo run --release --example docx -- FILE.docx…      prints the text
//! cargo run --release --example docx -- -q FILE.docx…   prints a line for each file: what was left out
//! cargo run --release --example docx -- -o DIR FILE…    writes each as .docx again, also WriteNow's documents

use std::time::Instant;

use writethen_core::document::{Document, Story, special};
use writethen_core::format::CharFormat;
use writethen_core::layout::Metrics;
use writethen_core::rtf_read::Image;
use writethen_core::{docx, docx_read, wn2};

/// Every character is half as wide as it is high.
struct Even;

impl Metrics for Even {
    fn advance(&self, format: &CharFormat, _: char) -> f64 {
        f64::from(format.size) / 2.0
    }
}

fn print(story: &Story) {
    for p in &story.paragraphs {
        p.table_before.iter().flat_map(|t| &t.cells).for_each(|c| print(&c.story));
        println!("{}", p.text().chars().filter(|&c| !special::is_private(c)).collect::<String>());
    }
}

fn whole(doc: &Document) {
    print(&doc.body);
    for story in doc.headers.iter().chain(&doc.footers).chain(&doc.footnotes) {
        print(story);
    }
}

/// Reads a file and writes it to a folder.
fn again(file: &str, folder: &str) {
    let data = std::fs::read(file).expect("a file");
    let name = file.rsplit('/').next().unwrap_or(file);
    let doc = match wn2::read_any(&data) {
        Ok(doc) => doc,
        Err(_) => match docx_read::read(&data, &[], &Even) {
            Ok(read) => read.document,
            Err(error) => return println!("{file}: {error:?}"),
        },
    };
    let written = docx::to_docx(&doc, &Even, Some("en-US"));
    std::fs::write(format!("{folder}/{name}.docx"), written).expect("a folder");
}

fn main() {
    let files: Vec<String> = std::env::args().skip(1).collect();
    if let [option, folder, files @ ..] = files.as_slice()
        && option == "-o"
    {
        return files.iter().for_each(|file| again(file, folder));
    }
    let quiet = files.first().is_some_and(|a| a == "-q");
    for file in files.iter().skip(usize::from(quiet)) {
        let data = std::fs::read(file).expect("a file");
        let start = Instant::now();
        // A grey one for each picture that a shell would decode.
        let grey = Image { width: 2, height: 2, rgba: vec![0x80; 16] };
        let wanted: Vec<_> = docx_read::images(&data).iter().flatten().map(|w| w.graphic(&grey)).collect();
        let read = docx_read::read(&data, &wanted, &Even);
        let time = start.elapsed().as_millis();
        match read {
            Ok(read) if quiet => {
                println!(
                    "{file}: {} paragraphs, {} tables, {} pictures, {} notes, {time} ms, {:?}",
                    read.document.body.paragraphs.len(),
                    read.document.body.paragraphs.iter().filter(|p| p.table_before.is_some()).count(),
                    read.document.pictures().len(),
                    read.document.footnotes.len(),
                    read.left_out
                )
            }
            Ok(read) => whole(&read.document),
            Err(error) => println!("{file}: {error:?}"),
        }
    }
}
