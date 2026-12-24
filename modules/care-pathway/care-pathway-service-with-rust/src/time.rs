//! Instants and dates: `jiff` underneath, written on the wire exactly as this service has always written them.
//!
//! JSON writes an instant in UTC with `Z`; [`Stamp::to_rfc3339`] (FHIR, exports, job manifests) writes `+00:00`.
//! Both show 0, 3, 6 or 9 fraction digits, whichever is the shortest that loses nothing. `jiff`'s own text trims
//! trailing zeros, so neither form may be left to it. `tests/wire_time.rs` pins the text.
//!
//! The newtypes also carry the Postgres mappings (`timestamptz` and `date`), through `jiff-sqlx`.
//!
//! `jiff` covers the years -9999 to 9999, and its instants end on 9999-12-30. A value outside that fails to parse
//! or decode with an error; arithmetic past either end gives that end ([`days`] and the `+` and `-` below name it).

use std::fmt;
use std::ops::{Add, AddAssign, Sub};
use std::str::FromStr;

use jiff::{SignedDuration, Timestamp, civil, tz::TimeZone};
use jiff_sqlx::ToSqlx as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error as _};
use sqlx::encode::IsNull;
use sqlx::error::BoxDynError;
use sqlx::postgres::{PgArgumentBuffer, PgTypeInfo, PgValueRef, Postgres};

const EPOCH_DAY: civil::Date = civil::date(1970, 1, 1);

/// `n` days of 24 hours. More than a duration can hold gives the longest or shortest duration.
#[must_use]
pub const fn days(n: i64) -> SignedDuration {
    match n.checked_mul(86_400) {
        Some(secs) => SignedDuration::from_secs(secs),
        None if n < 0 => SignedDuration::MIN,
        None => SignedDuration::MAX,
    }
}

/// An instant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Stamp(Timestamp);

impl Stamp {
    /// The last instant there is.
    pub const MAX: Self = Self(Timestamp::MAX);

    /// The present instant, at the clock's own precision.
    #[must_use]
    pub fn now() -> Self {
        Self(Timestamp::now())
    }

    /// The present instant truncated to microseconds, which is what Postgres keeps: a value that is hashed on write
    /// must be the one read back.
    #[must_use]
    pub fn now_micros() -> Self {
        let now = Self::now();
        Timestamp::from_microsecond(now.timestamp_micros()).map_or(now, Self)
    }

    /// Microseconds since the Unix epoch, rounded down.
    #[must_use]
    pub fn timestamp_micros(self) -> i64 {
        let micros = self.0.as_nanosecond().div_euclid(1_000);
        // `jiff`'s range is far inside an `i64` of microseconds.
        i64::try_from(micros).unwrap_or(i64::MAX)
    }

    /// Milliseconds since the Unix epoch, rounded down.
    #[must_use]
    pub fn timestamp_millis(self) -> i64 {
        self.timestamp_micros().div_euclid(1_000)
    }

    /// Whole seconds since the Unix epoch, rounded down.
    #[must_use]
    pub fn timestamp(self) -> i64 {
        self.timestamp_micros().div_euclid(1_000_000)
    }

    /// The instant `ms` milliseconds after the Unix epoch, or `None` outside the range.
    #[must_use]
    pub fn from_timestamp_millis(ms: i64) -> Option<Self> {
        Timestamp::from_millisecond(ms).ok().map(Self)
    }

    /// The instant `micros` microseconds after the Unix epoch, or `None` outside the range.
    #[must_use]
    pub fn from_timestamp_micros(micros: i64) -> Option<Self> {
        Timestamp::from_microsecond(micros).ok().map(Self)
    }

    /// RFC 3339 with a `Z` and exactly three fraction digits (the event-log export).
    #[must_use]
    pub fn to_rfc3339_millis_z(self) -> String {
        format!("{:.3}", self.0)
    }

    /// The UTC date of this instant.
    #[must_use]
    pub fn date_naive(self) -> Day {
        Day(TimeZone::UTC.to_datetime(self.0).date())
    }

    fn fraction_digits(self) -> usize {
        let nanos = self.0.subsec_nanosecond();
        if nanos == 0 {
            0
        } else if nanos % 1_000_000 == 0 {
            3
        } else if nanos % 1_000 == 0 {
            6
        } else {
            9
        }
    }

    /// RFC 3339 with a `Z`: the JSON form.
    #[must_use]
    pub fn to_rfc3339_z(self) -> String {
        format!("{:.*}", self.fraction_digits(), self.0)
    }

    /// RFC 3339 with `+00:00`.
    #[must_use]
    pub fn to_rfc3339(self) -> String {
        let mut text = self.to_rfc3339_z();
        if text.ends_with('Z') {
            text.pop();
            text.push_str("+00:00");
        }
        text
    }
}

impl FromStr for Stamp {
    type Err = jiff::Error;

    /// Any offset is accepted; the instant is kept and the offset is not.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        text.parse().map(Self)
    }
}

impl Serialize for Stamp {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_rfc3339_z())
    }
}

impl<'de> Deserialize<'de> for Stamp {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer)?
            .parse()
            .map_err(D::Error::custom)
    }
}

impl Add<SignedDuration> for Stamp {
    type Output = Self;

    fn add(self, by: SignedDuration) -> Self {
        let end = if by.is_negative() {
            Timestamp::MIN
        } else {
            Timestamp::MAX
        };
        Self(self.0.checked_add(by).unwrap_or(end))
    }
}

impl Sub<SignedDuration> for Stamp {
    type Output = Self;

    fn sub(self, by: SignedDuration) -> Self {
        let end = if by.is_negative() {
            Timestamp::MAX
        } else {
            Timestamp::MIN
        };
        Self(self.0.checked_sub(by).unwrap_or(end))
    }
}

impl Sub for Stamp {
    type Output = SignedDuration;

    fn sub(self, earlier: Self) -> SignedDuration {
        self.0.duration_since(earlier.0)
    }
}

/// A calendar date.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Day(civil::Date);

impl Day {
    /// The date, or `None` if there is no such day.
    #[must_use]
    pub fn from_ymd_opt(year: i32, month: u32, day: u32) -> Option<Self> {
        let year = i16::try_from(year).ok()?;
        let month = i8::try_from(month).ok()?;
        let day = i8::try_from(day).ok()?;
        civil::Date::new(year, month, day).ok().map(Self)
    }

    /// The year.
    #[must_use]
    pub fn year(self) -> i16 {
        self.0.year()
    }

    /// The month, 1 to 12.
    #[must_use]
    pub fn month(self) -> i8 {
        self.0.month()
    }

    /// Whole days from `earlier` to this date; negative if `earlier` is later.
    #[must_use]
    pub fn days_since(self, earlier: Self) -> i64 {
        self.0.duration_since(earlier.0).as_secs() / 86_400
    }

    /// Midnight UTC at the start of this date, in milliseconds since the Unix epoch.
    #[must_use]
    pub fn midnight_millis(self) -> i64 {
        self.0
            .duration_since(EPOCH_DAY)
            .as_secs()
            .checked_mul(1_000)
            // Not reached: `jiff`'s range is far inside an `i64` of milliseconds.
            .unwrap_or(i64::MAX)
    }

    /// Midnight UTC at the start of this date, or `None` for the last days of the year 9999.
    #[must_use]
    pub fn midnight_utc(self) -> Option<Stamp> {
        Stamp::from_timestamp_millis(self.midnight_millis())
    }
}

impl FromStr for Day {
    type Err = jiff::Error;

    /// `YYYY-MM-DD` only.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        civil::Date::strptime("%Y-%m-%d", text).map(Self)
    }
}

impl fmt::Display for Day {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

impl Serialize for Day {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Day {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer)?
            .parse()
            .map_err(D::Error::custom)
    }
}

/// Whole days only: a part of a day in `by` is dropped. Past either end of the calendar gives that end.
impl Add<SignedDuration> for Day {
    type Output = Self;

    fn add(self, by: SignedDuration) -> Self {
        let end = if by.is_negative() {
            civil::Date::MIN
        } else {
            civil::Date::MAX
        };
        Self(self.0.checked_add(by).unwrap_or(end))
    }
}

impl AddAssign<SignedDuration> for Day {
    fn add_assign(&mut self, by: SignedDuration) {
        *self = *self + by;
    }
}

/// Whole days only: a part of a day in `by` is dropped. Past either end of the calendar gives that end.
impl Sub<SignedDuration> for Day {
    type Output = Self;

    fn sub(self, by: SignedDuration) -> Self {
        let end = if by.is_negative() {
            civil::Date::MAX
        } else {
            civil::Date::MIN
        };
        Self(self.0.checked_sub(by).unwrap_or(end))
    }
}

macro_rules! postgres_mapping {
    ($ours:ty, $theirs:ty, $wrap:expr) => {
        impl sqlx::Type<Postgres> for $ours {
            fn type_info() -> PgTypeInfo {
                <$theirs as sqlx::Type<Postgres>>::type_info()
            }
        }

        impl sqlx::Encode<'_, Postgres> for $ours {
            fn encode_by_ref(&self, buf: &mut PgArgumentBuffer) -> Result<IsNull, BoxDynError> {
                sqlx::Encode::<Postgres>::encode_by_ref(&self.0.to_sqlx(), buf)
            }
        }

        impl<'r> sqlx::Decode<'r, Postgres> for $ours {
            fn decode(value: PgValueRef<'r>) -> Result<Self, BoxDynError> {
                let decoded = <$theirs as sqlx::Decode<Postgres>>::decode(value)?;
                Ok($wrap(decoded.to_jiff()))
            }
        }
    };
}

postgres_mapping!(Stamp, jiff_sqlx::Timestamp, Stamp);
postgres_mapping!(Day, jiff_sqlx::Date, Day);

#[cfg(test)]
mod tests {
    use super::*;

    /// Past either end, the end is given: a retention window longer than the calendar keeps everything, never panics.
    #[test]
    fn arithmetic_past_an_end_gives_that_end() {
        assert_eq!(days(2), SignedDuration::from_hours(48));
        assert_eq!(days(i64::MAX), SignedDuration::MAX);
        assert_eq!(days(i64::MIN), SignedDuration::MIN);

        let day: Day = "2026-12-24".parse().expect("a date");
        assert_eq!((day + days(8)).to_string(), "2027-01-01");
        assert_eq!((day - days(24)).to_string(), "2026-11-30");
        assert_eq!(day + days(i64::MAX), Day(civil::Date::MAX));
        assert_eq!(day - days(i64::MAX), Day(civil::Date::MIN));
        assert_eq!(day + days(i64::MIN), Day(civil::Date::MIN));
        assert_eq!(day - days(i64::MIN), Day(civil::Date::MAX));
    }

    #[test]
    fn midnight_is_exact_at_both_ends_of_the_calendar() {
        let epoch: Day = "1970-01-02".parse().expect("a date");
        assert_eq!(epoch.midnight_millis(), 86_400_000);
        for end in [civil::Date::MIN, civil::Date::MAX] {
            assert_eq!(Day(end).midnight_millis() % 86_400_000, 0);
        }
    }
}
