//! wndamage ROUNDS FILE...: reads each file ROUNDS times with a few bytes changed, or cut
//! short, or with something no document should have, such as styles based on each other in a
//! ring (with 0, once as it is), and says where the core panicked. A damaged file may be
//! refused or read wrongly, but must never bring a program down or keep it busy for seconds:
//! a round that takes more than ten, or than WNDAMAGE_SECONDS, is told and ends it. What is
//! read is shown, its styles are used and changed, it is printed and written, and its pictures
//! are drawn. A file may also be RTF or a QuickDraw picture, as a document has them, as a PICT
//! file or as one in MacBinary. `wndamage N+1 FILE` does round N again, as the last one. With
//! WNDAMAGE_KEEP=FILE the bytes of each round are kept there, so that the last one can be looked
//! at. Ends with an error when anything went wrong.

use std::collections::BTreeMap;
use std::panic;
use std::sync::Mutex;
use std::time::Duration;

use strange::{strange_files, use_all};
use writethen_core::layout::ScreenMetrics;
use writethen_core::{
    document, docx, docx_read, format, layout, macwrite, preview, print, rtf, rtf_read, session, units,
    whole, wn_write, wn2,
};

#[path = "../src/strange.rs"]
mod strange;
#[path = "../src/watch.rs"]
mod watch;

/// Where the last panic happened, for the count.
static PLACE: Mutex<String> = Mutex::new(String::new());

/// A small generator of the same numbers every run (xorshift).
struct Numbers(u64);

impl Numbers {
    fn next(&mut self, below: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % below.max(1) as u64) as usize
    }
}

/// Cut short, or with a few bytes changed; with no round as it is.
fn damaged(mut data: Vec<u8>, round: Option<usize>, numbers: &mut Numbers) -> Vec<u8> {
    match round {
        None => {}
        Some(round) if round % 8 == 0 => data.truncate(numbers.next(data.len())),
        Some(_) => {
            for _ in 0..=numbers.next(4) {
                let at = numbers.next(data.len());
                data[at] = match numbers.next(4) {
                    0 => 0,
                    1 => 0xff,
                    2 => data[at] ^ 1 << numbers.next(8),
                    _ => numbers.next(256) as u8,
                };
            }
        }
    }
    data
}

fn main() {
    let mut args = std::env::args().skip(1);
    let rounds: usize = args.next().and_then(|n| n.parse().ok()).expect("wndamage ROUNDS FILE...");
    let metrics = std::env::var("WRITETHEN_LAB")
        .ok()
        .and_then(|lab| std::fs::read_to_string(std::path::Path::new(&lab).join("metrics.txt")).ok());
    let metrics = ScreenMetrics::parse(&metrics.expect("metrics.txt in $WRITETHEN_LAB"));
    panic::set_hook(Box::new(|info| {
        let place = info.location().map(|l| format!("{}:{}", l.file(), l.line())).unwrap_or_default();
        *PLACE.lock().unwrap() = format!("{place}  {info}").replace('\n', " ");
    }));
    let seconds = std::env::var("WNDAMAGE_SECONDS").ok().and_then(|n| n.parse().ok()).unwrap_or(10);
    let watch = watch::Watch::new(Duration::from_secs(seconds));
    let (mut read, mut refused) = (0, 0);
    let mut slowest = (Duration::ZERO, String::new());
    let mut panics: BTreeMap<String, (usize, String)> = BTreeMap::new();
    for file in args {
        let data = std::fs::read(&file).expect("readable file");
        if data.is_empty() {
            continue;
        }
        for round in 0..rounds.max(1) {
            // Others for each file and round, and the same ones the next time.
            let sum =
                data.iter().fold(round as u64 + 1, |sum, &b| sum.wrapping_mul(31).wrapping_add(b.into()));
            let mut numbers = Numbers(sum.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
            // What is wrong with it, if it is not only a few bytes.
            let mut what = "";
            let name = format!("{file} round {round}");
            let start = std::time::Instant::now();
            watch.on(name.clone());
            let outcome = panic::catch_unwind(panic::AssertUnwindSafe(|| {
                let strange =
                    if rounds > 0 && round % 8 == 1 { strange::read(&data, &metrics) } else { None };
                let bad = if let Some(doc) = strange {
                    let (strange, mut made) = strange_files(doc, &metrics, &mut |n| numbers.next(n));
                    what = strange;
                    made.swap_remove(numbers.next(made.len())).1
                } else {
                    damaged(data.clone(), if rounds == 0 { None } else { Some(round) }, &mut numbers)
                };
                if let Ok(keep) = std::env::var("WNDAMAGE_KEEP") {
                    std::fs::write(keep, &bad).expect("a writable WNDAMAGE_KEEP");
                }
                let picture = [0, 512, 640].into_iter().filter_map(|at| bad.get(at..));
                if picture.filter_map(|p| writethen_core::pict::layers(p, &metrics)).count() > 0 {
                    return true;
                }
                let Some(doc) = strange::read(&bad, &metrics) else { return false };
                for run in doc.body.paragraphs.iter().flat_map(|p| p.runs()) {
                    let pict = run.graphic.as_ref().map(|g| g.pict());
                    let _ = pict.and_then(|p| writethen_core::pict::layers(p, &metrics));
                }
                use_all(doc, &metrics, &mut |n| numbers.next(n));
                true
            }));
            slowest = slowest.max((start.elapsed(), format!("{name} {what}")));
            match outcome {
                Ok(true) => read += 1,
                Ok(false) => refused += 1,
                Err(_) => {
                    let place = PLACE.lock().unwrap().clone();
                    let key = place.split("  ").next().unwrap_or_default().to_owned();
                    panics.entry(key).or_insert((0, format!("{name} {what}: {place}"))).0 += 1;
                }
            }
        }
    }
    println!("{read} read, {refused} refused, {} panics", panics.values().map(|p| p.0).sum::<usize>());
    println!("the slowest: {:?}, {}", slowest.0, slowest.1);
    for (place, (count, first)) in &panics {
        println!("{count:6} {place}\n       {}", first.chars().take(260).collect::<String>());
    }
    if !panics.is_empty() {
        std::process::exit(1);
    }
}
