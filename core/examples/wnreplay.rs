//! Replays a harness log (harness/m's M_LOG) in WriteThen and writes the document as a WriteNow
//! file: `cargo run --example wnreplay LOG OUT [IN]`, in a new document or in IN. A line `insert NAME` (with a tab) puts the
//! picture NAME from the lab's shared folder G1 in the text, a PICT file as experiment G1 makes
//! them; `room ABOVE BELOW [none]` gives the selected paragraphs that much room in points, and none between those
//! of the same style; `newstyle NAME` opens the dialog of a new paragraph style; `insertdoc NAME` the document NAME from sources/I1 (no text files). Text is measured with the lab's screen fonts ($WRITETHEN_LAB/metrics.txt).

use writethen_core::format::SomeRoom;
use writethen_core::graphic::Graphic;
use writethen_core::layout::ScreenMetrics;
use writethen_core::ruler::{Change, DragKey};
use writethen_core::units::Twips;
use writethen_core::{pict, session::Session, wn, wn_write};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (log, out, source) = match args.as_slice() {
        [log, out] => (log, out, None),
        [log, out, source] => (log, out, Some(source)),
        _ => {
            eprintln!("usage: wnreplay LOG OUT [IN]");
            std::process::exit(2);
        }
    };
    let lab = std::path::PathBuf::from(std::env::var("WRITETHEN_LAB").expect("WRITETHEN_LAB"));
    let metrics = std::fs::read_to_string(lab.join("metrics.txt")).expect("the lab's metrics.txt");
    let metrics = ScreenMetrics::parse(&metrics);
    let mut session = match source {
        Some(path) => {
            let file = std::fs::read(path).expect("the document");
            Session::open(wn::read(&file).expect("a WriteNow document"), metrics)
        }
        None => Session::new(metrics),
    };
    for line in std::fs::read_to_string(log).expect("the log").lines() {
        if let Some(name) = line.strip_prefix("insert\t") {
            // A PICT file starts with 512 bytes that are not part of the picture.
            let file = std::fs::read(lab.join("shared/G1").join(name)).expect("the picture");
            let picture = file[512..].to_vec();
            let (width, height) = pict::size(&picture).expect("a PICT");
            session.insert_graphic(Graphic::new(width as u16, height as u16, picture));
        } else if let Some(name) = line.strip_prefix("insertdoc\t") {
            let file = std::fs::read(lab.join("sources/I1").join(name)).expect("the document");
            session.insert_document(wn::read(&file).expect("a WriteNow document"));
        } else if let Some(name) = line.strip_prefix("newstyle\t") {
            session.new_paragraph_style();
            session.name_style(name);
        } else if let Some(room) = line.strip_prefix("room\t") {
            let mut points =
                room.split(' ').map_while(|n| n.parse().ok()).map(|n: f64| Some(Twips((n * 20.0) as i32)));
            let (above, below) = (points.next().flatten(), points.next().flatten());
            let none_between = Some(room.ends_with("none"));
            let change = Change::Room(SomeRoom { above, below, none_between });
            session.change_ruler(change, DragKey::None);
        } else if let Err(e) = session.apply(line) {
            eprintln!("cannot replay {line}: {e}");
            std::process::exit(1);
        }
    }
    session.release();
    let document = session.document();
    std::fs::write(out, wn_write::write(&document, session.metrics())).expect("written");
}
