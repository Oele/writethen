//! Try a Docmeleon reader with the native file reader of WriteThen.

use std::env;
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::Path;
use std::process::ExitCode;

use docmeleon::core::{How, Place, What};
use docmeleon::{Limits, Losses, wordperfect, writenow};
use tempfile::NamedTempFile;
use writethen_core::document::{Document, special};
use writethen_core::wn;

fn report(stage: &str, losses: &Losses) {
    for loss in losses.iter() {
        let change = match loss.how {
            How::Dropped => "dropped",
            How::Replaced => "replaced",
            How::Approximated => "approximated",
        };
        let place = match loss.first {
            Place::Byte(n) => format!("byte offset {n}"),
            Place::Paragraph(n) => format!("paragraph {}", n + 1),
            Place::Document => "document".to_owned(),
        };
        eprintln!("{stage}: {:?} {change}, count {}, first at {place}", loss.what, loss.count);
    }
}

fn read_source(source: &Path, limit: u64) -> io::Result<Vec<u8>> {
    let file = File::open(source)?;
    let metadata = file.metadata()?;
    if !metadata.is_file() {
        return Err(io::Error::other("expected a regular document file"));
    }
    if metadata.len() > limit {
        return Err(io::Error::other("document exceeds the input size limit"));
    }
    let mut bytes = Vec::new();
    file.take(limit + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > limit {
        return Err(io::Error::other("document exceeds the input size limit"));
    }
    Ok(bytes)
}

fn write_copy(target: &Path, bytes: &[u8]) -> io::Result<()> {
    let directory = target.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let mut file = NamedTempFile::new_in(directory)?;
    file.write_all(bytes)?;
    file.as_file().sync_all()?;
    file.persist_noclobber(target)?;
    Ok(())
}

// Even a file with an empty body can have a table, a note, or something visible in its header.
fn has_content(doc: &Document) -> bool {
    let stories = std::iter::once(&doc.body).chain(&doc.headers).chain(&doc.footers).chain(&doc.footnotes);
    stories.flat_map(|story| &story.paragraphs).any(|p| {
        p.table_before.is_some()
            || p.text().chars().any(|c| !c.is_whitespace() && !matches!(c, special::HEADER | special::FOOTER))
    })
}

fn convert(source: &Path, target: &Path) -> Result<(), String> {
    let limits = Limits::default();
    let bytes =
        read_source(source, limits.memory).map_err(|e| format!("reading {}: {e}", source.display()))?;
    let (document, losses) =
        wordperfect::open(&bytes, &limits).map_err(|e| format!("reading WordPerfect 5: {e}"))?;
    drop(bytes);
    report("Reading WordPerfect 5", &losses);
    let (copy, losses) = writenow::save(&document, writenow::Version::New, &limits)
        .map_err(|e| format!("writing WriteNow 4: {e}"))?;
    drop(document);
    report("Writing WriteNow 4", &losses);
    let opened = wn::read(&copy).map_err(|e| format!("opening the copy with WriteThen: {e}"))?;
    if losses.iter().any(|loss| loss.what == What::Picture && loss.how == How::Dropped)
        && !has_content(&opened)
    {
        return Err("the picture was lost and the WriteThen copy would be empty".into());
    }
    write_copy(target, &copy).map_err(|e| format!("creating {}: {e}", target.display()))
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [source, target] = args.as_slice() else {
        eprintln!("Usage: wp5-to-writethen INPUT NEW-COPY.wn");
        return ExitCode::from(2);
    };
    match convert(Path::new(source), Path::new(target)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
