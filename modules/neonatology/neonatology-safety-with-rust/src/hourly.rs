//! Is a result above a limit that depends on the age in hours? Every hour at which the baby may have been born counts.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// When a baby was born, seconds since 1970-01-01T00:00:00Z.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Born {
    /// Then.
    At(i64),
    /// Not before the first and not after the second, as when only the day is known.
    Between(i64, i64),
    /// Nobody knows.
    NotKnown,
}

/// One line of the caller's table.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Line {
    /// From this age, in seconds.
    pub from_seconds: i64,
    /// Up to this age and not at it, in seconds.
    pub to_seconds: i64,
    /// The limit. More than nothing.
    pub limit: f64,
}

/// The caller's table, for one test and one kind of baby.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Table {
    /// The document it comes from.
    pub source: String,
    /// The unit of its limits.
    pub unit: String,
    /// Its lines, each beginning where the one before it ends.
    pub lines: Vec<Line>,
}

/// One result.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Sample {
    /// The result.
    pub value: f64,
    /// Its unit.
    pub unit: String,
    /// When it was taken, seconds since 1970-01-01T00:00:00Z.
    pub taken_unix: i64,
}

/// The answer.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Result {
    /// At or above every limit that may hold.
    AtOrAbove {
        /// The lowest of them.
        limit: f64,
    },
    /// Below every limit that may hold.
    Below {
        /// The lowest of them.
        limit: f64,
    },
    /// Not known. Never read as below.
    Unknown {
        /// Why.
        why: Why,
    },
}

/// Why it is not known.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Why {
    /// The table has no source, a gap, an overlap or a limit that cannot be.
    Table,
    /// The unit is another, or is not written.
    Unit,
    /// The result cannot be right.
    Value,
    /// Nobody knows when the baby was born, or it was after the sample.
    Birth,
    /// The table does not cover the age.
    AgeNotCovered,
    /// The answer depends on the hour of birth.
    HourMatters,
}

fn whole(table: &Table) -> bool {
    let each = table
        .lines
        .iter()
        .all(|l| l.from_seconds < l.to_seconds && l.limit.is_finite() && l.limit > 0.0_f64);
    let joined = table
        .lines
        .iter()
        .zip(table.lines.iter().skip(1))
        .all(|(a, b)| a.to_seconds == b.from_seconds);
    !says_nothing(&table.source) && each && joined
}

/// Compare a result with the limit for the age at which it was taken. Pure.
#[must_use]
pub fn compare(sample: &Sample, born: Born, table: &Table) -> Result {
    let unknown = |why| Result::Unknown { why };
    if !whole(table) {
        return unknown(Why::Table);
    }
    if says_nothing(&table.unit) || table.unit.trim() != sample.unit.trim() {
        return unknown(Why::Unit);
    }
    if !(sample.value.is_finite() && sample.value >= 0.0_f64) {
        return unknown(Why::Value);
    }
    let (first, last) = match born {
        Born::At(at) => (at, at),
        Born::Between(first, last) => (first, last),
        Born::NotKnown => return unknown(Why::Birth),
    };
    if first > last || last > sample.taken_unix {
        return unknown(Why::Birth);
    }
    let ages = sample
        .taken_unix
        .checked_sub(last)
        .zip(sample.taken_unix.checked_sub(first));
    let Some((youngest, oldest)) = ages else {
        return unknown(Why::AgeNotCovered);
    };
    let holds = |age: i64| {
        table
            .lines
            .iter()
            .any(|l| l.from_seconds <= age && age < l.to_seconds)
    };
    if !holds(youngest) || !holds(oldest) {
        return unknown(Why::AgeNotCovered);
    }
    let limits = || {
        table
            .lines
            .iter()
            .filter(|l| l.from_seconds <= oldest && youngest < l.to_seconds)
            .map(|l| l.limit)
    };
    let limit = limits().fold(f64::INFINITY, f64::min);
    if limits().all(|l| sample.value >= l) {
        Result::AtOrAbove { limit }
    } else if sample.value < limit {
        Result::Below { limit }
    } else {
        unknown(Why::HourMatters)
    }
}
