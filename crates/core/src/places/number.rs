//! The text form of the numbers of the places (08b, "The text form"):
//! the rounding to one decimal, the rounding up of the size of the
//! picture, and the text of a rounded value.

use std::fmt;

/// A number of the places, rounded to one decimal: an integer number of
/// tenths (08b). Its text form is the one of 08b.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Decimal {
    tenths: i64,
}

impl Decimal {
    /// The value rounded to one decimal: r = round(v × 10), where a value
    /// exactly halfway goes up, also for a negative value (08b).
    #[must_use]
    pub fn of(value: f64) -> Self {
        Decimal {
            tenths: round_half_up(value * 10.0),
        }
    }

    /// The value of a number of tenths.
    #[must_use]
    pub const fn from_tenths(tenths: i64) -> Self {
        Decimal { tenths }
    }

    /// The number of tenths, r of 08b.
    #[must_use]
    pub const fn tenths(self) -> i64 {
        self.tenths
    }

    /// The value as a floating-point number: r / 10.
    #[must_use]
    pub fn value(self) -> f64 {
        // A number of tenths of a picture is far below 2^53.
        #[allow(clippy::cast_precision_loss)]
        let tenths = self.tenths as f64;
        tenths / 10.0
    }

    /// True when the value has no tenths: its text has no `.`.
    #[must_use]
    pub const fn is_whole(self) -> bool {
        self.tenths.rem_euclid(10) == 0
    }
}

impl fmt::Display for Decimal {
    /// `0`; else a `-` for a negative value, the integer part, and `.` and
    /// the one digit when it is not 0 (08b).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let r = self.tenths;
        if r < 0 {
            f.write_str("-")?;
        }
        let size = r.unsigned_abs();
        write!(f, "{}", size / 10)?;
        let digit = size % 10;
        if digit != 0 {
            write!(f, ".{digit}")?;
        }
        Ok(())
    }
}

/// round(x) of 08b: floor(x) when x − floor(x) < 0.5, else floor(x) + 1.
/// A value out of the range of `i64` saturates (it never happens for a
/// picture).
fn round_half_up(value: f64) -> i64 {
    let floor = value.floor();
    let rounded = if value - floor < 0.5 {
        floor
    } else {
        floor + 1.0
    };
    #[allow(clippy::cast_possible_truncation)]
    let rounded = rounded as i64;
    rounded
}

/// The width or the height of the picture: the smallest integer that is
/// not less than the value (08b). A negative value gives 0.
#[must_use]
pub fn round_up(value: f64) -> u64 {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let up = value.ceil().max(0.0) as u64;
    up
}
