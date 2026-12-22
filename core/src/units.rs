//! Lengths.

use std::fmt;
use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub, SubAssign};

/// A length in twips, twentieths of a point: 1440 to the inch.
///
/// WriteNow measures in points and stores ruler positions in quarter points; both convert to
/// twips exactly. RTF uses twips too.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Twips(pub i32);

impl Twips {
    pub const ZERO: Twips = Twips(0);
    pub const PER_POINT: i32 = 20;
    pub const PER_INCH: i32 = 1440;

    pub const fn points(n: i32) -> Twips {
        Twips(n * Self::PER_POINT)
    }

    pub const fn quarter_points(n: i32) -> Twips {
        Twips(n * Self::PER_POINT / 4)
    }

    pub const fn inches(n: i32) -> Twips {
        Twips(n * Self::PER_INCH)
    }

    /// Sixteenths of an inch.
    pub const fn sixteenths(n: i32) -> Twips {
        Twips(n * Self::PER_INCH / 16)
    }

    pub fn as_points(self) -> f64 {
        f64::from(self.0) / f64::from(Self::PER_POINT)
    }

    pub fn as_inches(self) -> f64 {
        f64::from(self.0) / f64::from(Self::PER_INCH)
    }
}

impl Add for Twips {
    type Output = Twips;
    fn add(self, rhs: Twips) -> Twips {
        Twips(self.0 + rhs.0)
    }
}

impl Sub for Twips {
    type Output = Twips;
    fn sub(self, rhs: Twips) -> Twips {
        Twips(self.0 - rhs.0)
    }
}

impl AddAssign for Twips {
    fn add_assign(&mut self, rhs: Twips) {
        self.0 += rhs.0;
    }
}

impl SubAssign for Twips {
    fn sub_assign(&mut self, rhs: Twips) {
        self.0 -= rhs.0;
    }
}

impl Neg for Twips {
    type Output = Twips;
    fn neg(self) -> Twips {
        Twips(-self.0)
    }
}

impl Mul<i32> for Twips {
    type Output = Twips;
    fn mul(self, rhs: i32) -> Twips {
        Twips(self.0 * rhs)
    }
}

impl Div<i32> for Twips {
    type Output = Twips;
    fn div(self, rhs: i32) -> Twips {
        Twips(self.0 / rhs)
    }
}

impl fmt::Display for Twips {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}in", self.as_inches())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conversions_are_exact() {
        assert_eq!(Twips::inches(1), Twips::points(72));
        assert_eq!(Twips::quarter_points(432), Twips::inches(3) / 2);
        assert_eq!(Twips::sixteenths(8), Twips::inches(1) / 2);
    }
}
