//! The date and time that Format ▸ Insert Date/Time… inserts and its markers show (MK1). The
//! shell sets the session's clock; the core keeps no time of its own.

/// A local date and time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clock {
    pub year: u16,
    /// 1 to 12.
    pub month: u8,
    pub day: u8,
    /// 0 to 23.
    pub hour: u8,
    pub minute: u8,
}

impl Default for Clock {
    fn default() -> Self {
        Clock { year: 2000, month: 1, day: 1, hour: 0, minute: 0 }
    }
}

const DAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const MONTHS: [&str; 12] =
    ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

impl Clock {
    /// The date as WriteNow wrote it with the System's U.S. settings: "Wed, Dec 23, 2026"
    /// (MK1, one date).
    pub fn date_text(&self) -> String {
        let month = MONTHS[usize::from(self.month.clamp(1, 12)) - 1];
        format!("{}, {month} {}, {}", DAYS[self.weekday()], self.day, self.year)
    }

    /// The time as WriteNow wrote it: "7:27 AM" (MK1, one time). Noon and midnight as 12 PM
    /// and 12 AM are untested.
    pub fn time_text(&self) -> String {
        let hour = match self.hour % 12 {
            0 => 12,
            h => h,
        };
        let half = if self.hour < 12 { "AM" } else { "PM" };
        format!("{hour}:{:02} {half}", self.minute)
    }

    /// The day of the week, 0 for Sunday (Sakamoto's method).
    fn weekday(&self) -> usize {
        const T: [u16; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
        let m = usize::from(self.month.clamp(1, 12));
        let y = if m < 3 { self.year - 1 } else { self.year };
        usize::from((y + y / 4 - y / 100 + y / 400 + T[m - 1] + u16::from(self.day)) % 7)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texts() {
        let c = Clock { year: 2026, month: 12, day: 23, hour: 7, minute: 27 };
        assert_eq!(c.date_text(), "Wed, Dec 23, 2026");
        assert_eq!(c.time_text(), "7:27 AM");
        let c = Clock { year: 2000, month: 1, day: 1, hour: 0, minute: 5 };
        assert_eq!(c.date_text(), "Sat, Jan 1, 2000");
        assert_eq!(c.time_text(), "12:05 AM");
        assert_eq!(Clock { hour: 13, ..c }.time_text(), "1:05 PM");
    }
}
