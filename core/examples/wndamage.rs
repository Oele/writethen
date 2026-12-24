//! wndamage ROUNDS FILE...: reads each file ROUNDS times with a few bytes changed, or cut
//! short (with 0, once as it is), and says where the core panicked. A damaged file may be
//! refused or read wrongly, but must never bring a program down or keep it busy for seconds.
//! What is read is also laid out, printed and written, and its pictures are drawn. A file may
//! also be a QuickDraw picture, as a document has them, as a PICT file or as one in MacBinary.
//! With WNDAMAGE_KEEP=FILE the bytes of each round are kept there, so that the last one can be
//! looked at.

use std::collections::BTreeMap;
use std::panic;
use std::sync::Mutex;

use writethen_core::layout::ScreenMetrics;
use writethen_core::session::Session;

/// The round being run and when it began, for the watch on endless ones.
static LATEST: Mutex<Option<(String, std::time::Instant)>> = Mutex::new(None);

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
    // A round that takes longer than two seconds is as bad as a panic: say which, and stop.
    std::thread::spawn(|| {
        loop {
            std::thread::sleep(std::time::Duration::from_millis(200));
            if let Some((round, start)) = &*LATEST.lock().unwrap()
                && start.elapsed().as_secs() >= 2
            {
                println!("endless: {round}");
                std::process::exit(1);
            }
        }
    });
    let mut numbers = Numbers(0x9e37_79b9_7f4a_7c15);
    let (mut read, mut refused) = (0, 0);
    let mut slowest = (std::time::Duration::ZERO, String::new());
    let mut panics: BTreeMap<String, (usize, String)> = BTreeMap::new();
    for file in args {
        let data = std::fs::read(&file).expect("readable file");
        if data.is_empty() {
            continue;
        }
        for round in 0..rounds.max(1) {
            let mut bad = data.clone();
            if rounds == 0 {
                // As it is.
            } else if round % 8 == 0 {
                bad.truncate(numbers.next(data.len()));
            } else {
                for _ in 0..=numbers.next(4) {
                    let at = numbers.next(bad.len());
                    bad[at] = match numbers.next(4) {
                        0 => 0,
                        1 => 0xff,
                        2 => bad[at] ^ 1 << numbers.next(8),
                        _ => numbers.next(256) as u8,
                    };
                }
            }
            if let Ok(keep) = std::env::var("WNDAMAGE_KEEP") {
                std::fs::write(keep, &bad).expect("a writable WNDAMAGE_KEEP");
            }
            let start = std::time::Instant::now();
            LATEST.lock().unwrap().replace((format!("{file} round {round}"), start));
            let outcome = panic::catch_unwind(panic::AssertUnwindSafe(|| {
                let picture = [0, 512, 640].into_iter().filter_map(|at| bad.get(at..));
                if picture.filter_map(|p| writethen_core::pict::layers(p, &metrics)).count() > 0 {
                    return true;
                }
                let doc = writethen_core::macwrite::read(&bad, &metrics);
                let doc = doc.or_else(|| writethen_core::wn2::read_any(&bad).ok());
                let Some(doc) = doc else { return false };
                for run in doc.body.paragraphs.iter().flat_map(|p| p.runs()) {
                    let pict = run.graphic.as_ref().map(|g| g.pict());
                    let _ = pict.and_then(|p| writethen_core::pict::layers(p, &metrics));
                }
                let session = Session::open(doc, &metrics);
                let _ = session.view();
                let _ = writethen_core::print::print(&session.document(), &metrics);
                let _ = writethen_core::wn_write::write(&session.document(), &metrics);
                let _ = writethen_core::wn2::write(&session.document());
                let written = writethen_core::macwrite::write(&session.document(), &metrics);
                let _ = written.map(|copy| {
                    (copy.said(), writethen_core::macwrite::read(&copy.bytes, &metrics).expect("MacWrite"))
                });
                true
            }));
            slowest = slowest.max((start.elapsed(), format!("{file} round {round}")));
            match outcome {
                Ok(true) => read += 1,
                Ok(false) => refused += 1,
                Err(_) => {
                    let place = PLACE.lock().unwrap().clone();
                    let key = place.split("  ").next().unwrap_or_default().to_owned();
                    panics.entry(key).or_insert((0, format!("{file} round {round}: {place}"))).0 += 1;
                }
            }
        }
    }
    println!("{read} read, {refused} refused, {} panics", panics.values().map(|p| p.0).sum::<usize>());
    println!("the slowest: {:?}, {}", slowest.0, slowest.1);
    for (place, (count, first)) in panics {
        println!("{count:6} {place}\n       {}", first.chars().take(260).collect::<String>());
    }
}
