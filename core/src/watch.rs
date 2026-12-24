//! For the tests and the examples that do random things: what never ends is a failure that says which
//! one it was, and not a program that waits.

use std::io::Write;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// What is being done, since when, and how long the program had worked by then.
type Latest = Mutex<Option<(String, Instant, Option<Duration>)>>;

/// Ends the program, as failed, when one thing takes too long: that much time of a processor, where the
/// system tells it, as a computer with much else to do can let a program wait; or ten times as much by the
/// clock.
pub struct Watch(Arc<Latest>);

/// The time that processors have spent on this program, where Linux tells it.
fn worked() -> Option<Duration> {
    let stat = std::fs::read_to_string("/proc/self/stat").ok()?;
    // The program's name, in brackets, can hold anything. Hundredths of a second, by itself and in the system.
    let mut fields = stat.rsplit_once(')')?.1.split_whitespace().skip(11);
    let mut hundredths = || fields.next()?.parse::<u64>().ok();
    Some(Duration::from_millis(10 * (hundredths()? + hundredths()?)))
}

impl Watch {
    pub fn new(limit: Duration) -> Watch {
        let latest = Arc::new(Latest::default());
        let seen = Arc::downgrade(&latest);
        std::thread::spawn(move || {
            // Until the watch is gone.
            while let Some(latest) = seen.upgrade() {
                if let Some((what, start, before)) = &*latest.lock().unwrap()
                    && start.elapsed() >= limit
                    && (start.elapsed() >= 10 * limit
                        || worked().zip(*before).is_none_or(|(now, before)| now - before >= limit))
                {
                    // Not with `eprintln`, which a test keeps for itself.
                    let _ = writeln!(std::io::stderr(), "endless, longer than {limit:?}: {what}");
                    std::process::exit(1);
                }
                std::thread::sleep(Duration::from_millis(100));
            }
        });
        Watch(latest)
    }

    /// The watch of a test: long enough for a slow computer, with other tests at the same time.
    #[cfg(test)]
    pub fn of_test() -> Watch {
        Watch::new(Duration::from_secs(60))
    }

    /// Now this is being done.
    pub fn on(&self, what: String) {
        self.0.lock().unwrap().replace((what, Instant::now(), worked()));
    }
}
