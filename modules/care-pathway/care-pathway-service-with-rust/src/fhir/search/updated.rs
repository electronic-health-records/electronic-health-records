//! A FHIR date search against an instant. Parse the period once per bound,
//! then compare every candidate at the precision the caller supplied.

use crate::time::{Stamp, days};
use jiff::{SignedDuration, civil::Date};

#[derive(Debug)]
enum Comparison {
    Within,
    Outside,
    Before,
    After,
    From,
    Through,
}

#[derive(Debug)]
pub(super) struct Updated {
    comparison: Comparison,
    start: Stamp,
    width: SignedDuration,
}

impl Updated {
    pub(super) fn parse(text: &str) -> Option<Self> {
        let (comparison, value) = match text.split_at_checked(2)? {
            ("eq", rest) => (Comparison::Within, rest),
            ("ne", rest) => (Comparison::Outside, rest),
            ("lt" | "eb", rest) => (Comparison::Before, rest),
            ("gt" | "sa", rest) => (Comparison::After, rest),
            ("ge", rest) => (Comparison::From, rest),
            ("le", rest) => (Comparison::Through, rest),
            _ => (Comparison::Within, text),
        };
        let (start, width) = period(value)?;
        Some(Self {
            comparison,
            start,
            width,
        })
    }

    pub(super) fn matches(&self, updated: Stamp) -> bool {
        // Use elapsed time so even the last representable second needs no
        // out-of-range upper endpoint.
        let before = updated < self.start;
        let after = updated - self.start >= self.width;
        match self.comparison {
            Comparison::Within => !before && !after,
            Comparison::Outside => before || after,
            Comparison::Before => before,
            Comparison::After => after,
            Comparison::From => !before,
            Comparison::Through => !after,
        }
    }
}

fn period(value: &str) -> Option<(Stamp, SignedDuration)> {
    let (date, time) = match value.split_once('T') {
        Some((date, time)) if date.len() == 10 => (date, Some(time)),
        Some(_) => return None,
        None => (value, None),
    };
    let full = match date.len() {
        4 => format!("{date}-01-01"),
        7 => format!("{date}-01"),
        10 => date.to_owned(),
        _ => return None,
    };
    let first: Date = full.parse().ok()?;
    if first.year() <= 0 || first.to_string() != full {
        return None;
    }
    if let Some(time) = time {
        return Some((value.parse().ok()?, time_width(time)?));
    }
    let count = match date.len() {
        4 => i64::from(first.days_in_year()),
        7 => i64::from(first.days_in_month()),
        _ => 1,
    };
    Some((format!("{full}T00:00:00Z").parse().ok()?, days(count)))
}

// Jiff checks the instant. Restrict the spelling to a clock with minutes,
// optional seconds and fraction, and a mandatory Z or numeric offset.
fn time_width(time: &str) -> Option<SignedDuration> {
    let clock = if let Some(clock) = time.strip_suffix('Z') {
        clock
    } else {
        let (clock, offset) = time.split_once(['+', '-'])?;
        let (hour, minute) = offset.split_once(':')?;
        if !two_digits(hour) || !two_digits(minute) || offset > "14:00" {
            return None;
        }
        clock
    };
    let (hour, rest) = clock.split_once(':')?;
    let (minute, seconds) = rest.split_at_checked(2)?;
    if !two_digits(hour) || !two_digits(minute) {
        return None;
    }
    if seconds.is_empty() {
        return Some(SignedDuration::from_mins(1));
    }
    let (second, fraction) = seconds.strip_prefix(':')?.split_at_checked(2)?;
    if !two_digits(second) || second >= "60" {
        return None;
    }
    if fraction.is_empty() {
        return Some(SignedDuration::from_secs(1));
    }
    let digits = fraction.strip_prefix('.')?;
    if !(1..=9).contains(&digits.len()) || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let exponent = 9_u32.checked_sub(u32::try_from(digits.len()).ok()?)?;
    Some(SignedDuration::from_nanos(10_i64.checked_pow(exponent)?))
}

fn two_digits(text: &str) -> bool {
    text.len() == 2 && text.bytes().all(|b| b.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefixes_compare_against_the_whole_period() {
        let instants = [
            "2024-01-31T23:59:59.999999Z",
            "2024-02-01T00:00:00Z",
            "2024-02-29T23:59:59.999999Z",
            "2024-03-01T00:00:00Z",
        ]
        .map(|v| v.parse::<Stamp>().unwrap());
        for (prefix, expected) in [
            ("", [false, true, true, false]),
            ("eq", [false, true, true, false]),
            ("ne", [true, false, false, true]),
            ("lt", [true, false, false, false]),
            ("eb", [true, false, false, false]),
            ("gt", [false, false, false, true]),
            ("sa", [false, false, false, true]),
            ("ge", [false, true, true, true]),
            ("le", [true, true, true, false]),
        ] {
            let bound = Updated::parse(&format!("{prefix}2024-02")).unwrap();
            assert_eq!(instants.map(|t| bound.matches(t)), expected, "{prefix}");
        }
    }

    #[test]
    fn precision_and_offsets_control_the_exclusive_end() {
        for (input, end) in [
            ("2024", "2025-01-01T00:00:00Z"),
            ("2024-02-29", "2024-03-01T00:00:00Z"),
            ("2024-02-29T23:59Z", "2024-03-01T00:00:00Z"),
            ("2024-02-29T18:59:59-05:00", "2024-03-01T00:00:00Z"),
            ("2024-03-01T01:00:00.01+01:00", "2024-03-01T00:00:00.02Z"),
            (
                "2024-03-01T00:00:00.000000001Z",
                "2024-03-01T00:00:00.000000002Z",
            ),
        ] {
            let bound = Updated::parse(input).unwrap();
            let end = end.parse::<Stamp>().unwrap();
            assert!(
                bound.matches(end - SignedDuration::from_nanos(1)),
                "{input}"
            );
            assert!(!bound.matches(end), "{input}");
        }
    }

    #[test]
    fn invalid_dates_and_unsupported_forms_do_not_widen_a_search() {
        for value in [
            "",
            "gt",
            "eqé",
            "aé",
            "0000",
            "2025-13",
            "2025-02-29",
            "2024-01-01,2024-02-01",
            "ap2024",
            "20240101",
            "2024-01T12:00Z",
            "2024-01-01T12Z",
            "2024-01-01T12:00",
            "2024-01-01T24:00Z",
            "2024-01-01T12:00:00.1234567890Z",
            "2024-01-01T12:00:00+14:01",
            "2024-01-01T12:00:60Z",
            "2024-01-01T12:00:00Z[UTC]",
        ] {
            assert!(Updated::parse(value).is_none(), "{value}");
        }
    }
}
