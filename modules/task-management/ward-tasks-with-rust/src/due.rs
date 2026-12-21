//! Is a task late? A task with no due time is **not** on time: it is unknown. The count of overdue tasks is then only a floor.
//!
//! As in the project-portfolio-management service, "overdue" is a count that is never zero by default: when some tasks
//! have no due time, the figure says how many could be overdue and nobody knows.

use serde::{Deserialize, Serialize};

/// The state of one task's deadline.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Due {
    /// Finished. Lateness is not judged here.
    Done,
    /// Not finished and no due time was set: not known to be on time.
    NoDueTime,
    /// Past its due time.
    Overdue {
        /// Seconds past.
        by_seconds: i64,
    },
    /// Due within the warning window (due exactly now is here, not overdue).
    DueSoon {
        /// Seconds left.
        in_seconds: i64,
    },
    /// Due later than the warning window.
    OnTime {
        /// Seconds left.
        in_seconds: i64,
    },
    /// Cannot be told, and why.
    Unknown {
        /// Why.
        reason: String,
    },
}

fn unknown(reason: &str) -> Due {
    Due::Unknown {
        reason: reason.to_string(),
    }
}

/// The deadline state of a task at `now`. `soon_seconds` is the warning window. Times are seconds since
/// 1970-01-01T00:00:00Z. Pure.
#[must_use]
pub fn due(done: bool, due_unix: Option<i64>, now: i64, soon_seconds: i64) -> Due {
    if done {
        return Due::Done;
    }
    if soon_seconds < 0 {
        return unknown("the warning window is negative");
    }
    let Some(due_at) = due_unix else {
        return Due::NoDueTime;
    };
    let Some(left) = due_at.checked_sub(now) else {
        return unknown("the times cannot be compared");
    };
    if left < 0 {
        return left
            .checked_neg()
            .map_or(unknown("the times cannot be compared"), |by_seconds| {
                Due::Overdue { by_seconds }
            });
    }
    if left <= soon_seconds {
        Due::DueSoon { in_seconds: left }
    } else {
        Due::OnTime { in_seconds: left }
    }
}

/// Counts over many tasks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Summary {
    /// Finished.
    pub done: usize,
    /// Known to be overdue.
    pub overdue: usize,
    /// Due within the window.
    pub due_soon: usize,
    /// Known to be on time.
    pub on_time: usize,
    /// Not finished with no due time.
    pub no_due_time: usize,
    /// Could not be told.
    pub unknown: usize,
    /// How many more tasks could be overdue than `overdue` says: those with no due time or an unknown state.
    pub could_also_be_overdue: usize,
}

/// Summarise tasks given as (done, due time). Pure.
#[must_use]
pub fn summarise(tasks: &[(bool, Option<i64>)], now: i64, soon_seconds: i64) -> Summary {
    let states: Vec<Due> = tasks
        .iter()
        .map(|(done, at)| due(*done, *at, now, soon_seconds))
        .collect();
    let count = |f: fn(&Due) -> bool| states.iter().filter(|d| f(d)).count();
    let no_due_time = count(|d| matches!(d, Due::NoDueTime));
    let unknown = count(|d| matches!(d, Due::Unknown { .. }));
    Summary {
        done: count(|d| matches!(d, Due::Done)),
        overdue: count(|d| matches!(d, Due::Overdue { .. })),
        due_soon: count(|d| matches!(d, Due::DueSoon { .. })),
        on_time: count(|d| matches!(d, Due::OnTime { .. })),
        no_due_time,
        unknown,
        could_also_be_overdue: count(|d| matches!(d, Due::NoDueTime | Due::Unknown { .. })),
    }
}
