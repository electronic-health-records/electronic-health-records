//! A calendar date. The crate has no clock: the caller says what day it is.

use crate::error::{Error, invalid, out_of_range};
use serde::{Deserialize, Serialize};
use std::fmt;

/// A date in the Gregorian calendar, years 1 to 9999, written `YYYY-MM-DD`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Date {
    // In this order, so that the derived ordering is the calendar's.
    year: u16,
    month: u8,
    day: u8,
}

fn is_leap(year: u16) -> bool {
    year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
}

/// Days in a month, or `None` when there is no such month.
fn days_in(year: u16, month: u8) -> Option<u8> {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => Some(31),
        4 | 6 | 9 | 11 => Some(30),
        2 if is_leap(year) => Some(29),
        2 => Some(28),
        _ => None,
    }
}

impl Date {
    /// A date from its parts.
    ///
    /// # Errors
    /// [`Error::Invalid`] when there is no such day.
    pub fn new(year: u16, month: u8, day: u8) -> Result<Self, Error> {
        let last = days_in(year, month).ok_or_else(|| invalid("date", "no such month"))?;
        if !(1..=9999).contains(&year) || !(1..=last).contains(&day) {
            return Err(invalid("date", "no such day"));
        }
        Ok(Self { year, month, day })
    }

    /// A date from `YYYY-MM-DD`, every digit written.
    ///
    /// # Errors
    /// [`Error::Invalid`] when the text is in another form, or there is no such day.
    pub fn parse(text: &str) -> Result<Self, Error> {
        let malformed = || invalid("date", "must be YYYY-MM-DD");
        let mut parts = text.split('-');
        let (Some(y), Some(m), Some(d), None) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            return Err(malformed());
        };
        let digits = |part: &str, length: usize| {
            part.len() == length && part.bytes().all(|b| b.is_ascii_digit())
        };
        if !(digits(y, 4) && digits(m, 2) && digits(d, 2)) {
            return Err(malformed());
        }
        Self::new(
            y.parse().map_err(|_| malformed())?,
            m.parse().map_err(|_| malformed())?,
            d.parse().map_err(|_| malformed())?,
        )
    }

    /// Days since the last day of the year before year 1.
    fn ordinal(self) -> Option<i64> {
        let before = i64::from(self.year).checked_sub(1)?;
        let leaps = before
            .checked_div(4)?
            .checked_sub(before.checked_div(100)?)?
            .checked_add(before.checked_div(400)?)?;
        let years = before.checked_mul(365)?.checked_add(leaps)?;
        let months = (1..self.month).try_fold(0_i64, |sum, month| {
            sum.checked_add(i64::from(days_in(self.year, month)?))
        })?;
        years.checked_add(months)?.checked_add(i64::from(self.day))
    }

    /// Days from `earlier` to this date; negative when this date is the earlier one.
    ///
    /// # Errors
    /// [`Error::OutOfRange`], which no two valid dates give.
    pub fn days_since(self, earlier: Self) -> Result<i64, Error> {
        self.ordinal()
            .zip(earlier.ordinal())
            .and_then(|(a, b)| a.checked_sub(b))
            .ok_or_else(|| out_of_range("days_since", "subtraction"))
    }

    /// The same day a number of months later, or that month's last day when it is shorter (31 January, then 28 February).
    ///
    /// # Errors
    /// [`Error::OutOfRange`] past the year 9999.
    pub fn months_later(self, months: u32) -> Result<Self, Error> {
        let late = || out_of_range("date", "adding months");
        let index = u32::from(self.year)
            .checked_mul(12)
            .and_then(|n| n.checked_add(u32::from(self.month)))
            .and_then(|n| n.checked_sub(1))
            .and_then(|n| n.checked_add(months))
            .ok_or_else(late)?;
        let year = index
            .checked_div(12)
            .and_then(|y| u16::try_from(y).ok())
            .ok_or_else(late)?;
        let month = index
            .checked_rem(12)
            .and_then(|m| m.checked_add(1))
            .and_then(|m| u8::try_from(m).ok())
            .ok_or_else(late)?;
        let last = days_in(year, month).ok_or_else(late)?;
        Self::new(year, month, self.day.min(last)).map_err(|_| late())
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

impl From<Date> for String {
    fn from(date: Date) -> Self {
        date.to_string()
    }
}

impl TryFrom<String> for Date {
    type Error = Error;
    fn try_from(text: String) -> Result<Self, Error> {
        Self::parse(&text)
    }
}

/// Whether `on` falls in a period whose last day, when there is one, counts.
pub(crate) fn within(on: Date, from: Date, to: Option<Date>) -> bool {
    from <= on && to.is_none_or(|end| on <= end)
}
