//! Replays a harness log (the actions `harness/m` writes with M_LOG set) in a new WriteThen
//! session and writes the document as a WriteNow file: `cargo run --example wnreplay LOG OUT`.
//! Needs $WRITETHEN_LAB for the lab's screen font metrics, which place the clicks.

use writethen_core::layout::ScreenMetrics;
use writethen_core::session::Session;
use writethen_core::wn_write;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [log, output] = args.as_slice() else {
        eprintln!("usage: wnreplay LOG OUT");
        std::process::exit(2);
    };
    let Some(metrics) = std::env::var("WRITETHEN_LAB")
        .ok()
        .and_then(|lab| std::fs::read_to_string(std::path::Path::new(&lab).join("metrics.txt")).ok())
        .map(|text| ScreenMetrics::parse(&text))
    else {
        eprintln!("wnreplay needs $WRITETHEN_LAB with metrics.txt");
        std::process::exit(2);
    };
    let log = std::fs::read_to_string(log).unwrap_or_else(|e| {
        eprintln!("cannot read {log}: {e}");
        std::process::exit(1);
    });
    let mut session = Session::new(&metrics);
    for line in log.lines().filter(|l| !l.is_empty()) {
        if let Err(e) = session.apply(line) {
            eprintln!("{line}: {e}");
            std::process::exit(1);
        }
    }
    if let Err(e) = std::fs::write(output, wn_write::write(&session.document(), &metrics)) {
        eprintln!("cannot write {output}: {e}");
        std::process::exit(1);
    }
}
