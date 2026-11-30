//! Helpers for the advent of code day number.
//!
//! # Day range support
//!
//! The type [`Day`] represent day number for the current Advent Of Code event (defined by the `AOC_YEAR` environnement variable in `.cargo/config.toml`).
//! Since 2025 [the number of day of the Advent Of Code change from 25 to 12](https://adventofcode.com/2025/about#faq_num_days),
//! to represent that the valid range of value for [`Day`] change based on the environment variable `AOC_YEAR`.

use std::error::Error;
use std::fmt::Display;
use std::str::FromStr;

#[cfg(feature = "today")]
use chrono::{Datelike, FixedOffset, Utc};

#[cfg(feature = "today")]
const SERVER_UTC_OFFSET: i32 = -5;

/// The AOC year provided by the environment variable `AOC_YEAR`
/// or [`None`] if the variable is not defined.
const AOC_YEAR: Option<u16> = {
    // CONST-HACK: `Option::map` is not const stable yet.
    match option_env!("AOC_YEAR") {
        Some(year) => Some(match u16::from_str_radix(year, 10) {
            Ok(year) => year,
            Err(_) => {
                panic!("the `AOC_YEAR` env variable was expected to contains a valid integer")
            }
        }),
        None => None,
    }
};

/// A valid day number of advent.
///
/// See [this module docs][self] for more information.
///
/// # Display
/// This value displays as a two digit number.
///
/// ```
/// # use advent_of_code::Day;
/// let day = Day::new(8).unwrap();
/// assert_eq!(day.to_string(), "08")
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Day(u8);

impl Day {
    /// The last day of advent of the current advent of code event.
    ///
    /// See [this module docs][self] for more information.
    pub const LAST: Self = Self(match AOC_YEAR {
        Some(..2025) => 25,
        Some(2025..) => 12,
        None => 12,
    });

    /// Creates a [`Day`] from the provided value if it's in the valid range,
    /// returns [`None`] otherwise.
    pub const fn new(day: u8) -> Option<Self> {
        if day == 0 || day > Self::LAST.0 {
            return None;
        }
        Some(Self(day))
    }

    /// Converts the [`Day`] into an [`u8`].
    pub fn into_inner(self) -> u8 {
        self.0
    }

    /// Returns whether the current day has a part two.
    ///
    /// The last day of each Advent Of Code event don't have a part two.
    pub fn has_part_two(self) -> bool {
        self != Self::LAST
    }
}

#[cfg(feature = "today")]
impl Day {
    /// Returns the current day if it's a Advent Of Code day of [`None`] otherwise.
    ///
    /// See [this module docs][self] for more information.
    pub fn today() -> Option<Self> {
        let offset = FixedOffset::east_opt(SERVER_UTC_OFFSET * 3600)?;
        let today = Utc::now().with_timezone(&offset);
        if today.month() == 12 {
            u8::try_from(today.day()).ok().and_then(Day::new)
        } else {
            None
        }
    }
}

impl Display for Day {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:02}", self.0)
    }
}

impl PartialEq<u8> for Day {
    #[inline]
    fn eq(&self, other: &u8) -> bool {
        self.0.eq(other)
    }
}

impl PartialOrd<u8> for Day {
    #[inline]
    fn partial_cmp(&self, other: &u8) -> Option<std::cmp::Ordering> {
        self.0.partial_cmp(other)
    }
}

impl PartialEq<Day> for u8 {
    #[inline]
    fn eq(&self, other: &Day) -> bool {
        self.eq(&other.0)
    }
}

impl PartialOrd<Day> for u8 {
    #[inline]
    fn partial_cmp(&self, other: &Day) -> Option<std::cmp::Ordering> {
        self.partial_cmp(&other.0)
    }
}

/* -------------------------------------------------------------------------- */

impl FromStr for Day {
    type Err = DayFromStrError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let day = s.parse().map_err(|_| DayFromStrError)?;
        Self::new(day).ok_or(DayFromStrError)
    }
}

/// An error which can be returned when parsing a [`Day`].
#[derive(Debug)]
pub struct DayFromStrError;

impl Error for DayFromStrError {}

impl Display for DayFromStrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "expecting a day number between 1 and {}", Day::LAST.0)
    }
}

/* -------------------------------------------------------------------------- */

/// An iterator that yields every day of advent from the 1st to the 12th (or 25th before 2025).
pub fn all_days() -> AllDays {
    AllDays::new()
}

/// An iterator that yields every day of advent from the 1st to the 12th (or 25th before 2025).
pub struct AllDays {
    current: u8,
}

impl AllDays {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self { current: 1 }
    }
}

impl Iterator for AllDays {
    type Item = Day;

    fn next(&mut self) -> Option<Self::Item> {
        if self.current > Day::LAST {
            return None;
        }
        // NOTE: the iterator starts at 1 and we have verified that the value is not above `Day::LAST`.
        let day = Day(self.current);
        self.current += 1;

        Some(day)
    }
}

/* -------------------------------------------------------------------------- */

/// Creates a [`Day`] value in a const context.
#[macro_export]
macro_rules! day {
    ($day:expr) => {
        const {
            $crate::template::Day::new($day).expect(
                "invalid day number, expecting a value between 1 and 12 (or 25 before 2025)",
            )
        }
    };
}

/* -------------------------------------------------------------------------- */

#[cfg(all(test, feature = "test_lib"))]
mod tests {
    use super::{Day, all_days};

    #[test]
    fn all_days_iterator() {
        let mut iter = all_days();

        assert_eq!(iter.next(), Some(Day(1)));
        assert_eq!(iter.next(), Some(Day(2)));
        assert_eq!(iter.next(), Some(Day(3)));
        assert_eq!(iter.next(), Some(Day(4)));
        assert_eq!(iter.next(), Some(Day(5)));
        assert_eq!(iter.next(), Some(Day(6)));
        assert_eq!(iter.next(), Some(Day(7)));
        assert_eq!(iter.next(), Some(Day(8)));
        assert_eq!(iter.next(), Some(Day(9)));
        assert_eq!(iter.next(), Some(Day(10)));
        assert_eq!(iter.next(), Some(Day(11)));
        assert_eq!(iter.next(), Some(Day(12)));
        if Day::LAST > 12 {
            assert_eq!(iter.next(), Some(Day(13)));
            assert_eq!(iter.next(), Some(Day(14)));
            assert_eq!(iter.next(), Some(Day(15)));
            assert_eq!(iter.next(), Some(Day(16)));
            assert_eq!(iter.next(), Some(Day(17)));
            assert_eq!(iter.next(), Some(Day(18)));
            assert_eq!(iter.next(), Some(Day(19)));
            assert_eq!(iter.next(), Some(Day(20)));
            assert_eq!(iter.next(), Some(Day(21)));
            assert_eq!(iter.next(), Some(Day(22)));
            assert_eq!(iter.next(), Some(Day(23)));
            assert_eq!(iter.next(), Some(Day(24)));
            assert_eq!(iter.next(), Some(Day(25)));
        }
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn has_part_two() {
        assert!(Day(1).has_part_two());
        assert!(Day(Day::LAST.0 - 1).has_part_two());
        assert!(!Day::LAST.has_part_two());
    }
}

/* -------------------------------------------------------------------------- */
