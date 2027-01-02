//! A handover from one person to another: complete only when the named incoming person has acknowledged every item.
//!
//! An item nobody acknowledged is **unacknowledged**, never handed over. An acknowledgement by anyone but the named incoming
//! person, or by nobody (a blank name), or outside the interval from handover through now, does not count. A handover to oneself is no handover. A list with no items is complete
//! only when the outgoing person **declared** that there is nothing to hand over; an empty list that nobody declared is not.
//! An urgent item that stays unacknowledged past a deadline is counted on its own.

use serde::{Deserialize, Serialize};

/// An acknowledgement.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ack {
    /// Who acknowledged.
    pub by: String,
    /// When, seconds since 1970-01-01T00:00:00Z.
    pub at_unix: i64,
}

/// One item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    /// An identifier for the item. Never the patient's name.
    pub id: String,
    /// Whether it needs a quick response.
    pub urgent: bool,
    /// Its acknowledgement, if any.
    pub acknowledged: Option<Ack>,
}

/// A handover.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Handover {
    /// Handing over.
    pub from: String,
    /// Receiving.
    pub to: String,
    /// The items.
    pub items: Vec<Item>,
    /// The outgoing person said there is nothing to hand over.
    pub declared_empty: bool,
}

/// Where a handover stands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Status {
    /// Items acknowledged by the named incoming person.
    pub acknowledged: usize,
    /// Items not acknowledged, or acknowledged by someone else, by nobody or outside the handover interval.
    pub unacknowledged: usize,
    /// Urgent items unacknowledged and past the deadline.
    pub urgent_overdue: usize,
    /// Problems with the handover itself. When there are any it is not complete.
    pub problems: Vec<String>,
    /// True only when it can be relied on.
    pub complete: bool,
}

fn blank(s: &str) -> bool {
    s.trim().is_empty()
}

/// The status of a handover made at `handed_over_unix`, looked at `now`, with a response deadline in seconds for urgent
/// items. Pure.
#[must_use]
pub fn status(
    h: &Handover,
    handed_over_unix: i64,
    now: i64,
    urgent_deadline_seconds: i64,
) -> Status {
    let mut problems = Vec::new();
    if blank(&h.from) || blank(&h.to) {
        problems.push("the outgoing or the incoming person is not named".to_string());
    } else if h.from.trim().to_lowercase() == h.to.trim().to_lowercase() {
        problems.push("a handover to oneself is no handover".to_string());
    }
    if h.declared_empty && !h.items.is_empty() {
        problems.push("it says there is nothing to hand over, and lists items".to_string());
    }
    if handed_over_unix > now {
        problems.push("the handover is after the current time".to_string());
    }
    let acknowledged_by_to = |i: &Item| {
        i.acknowledged.as_ref().is_some_and(|a| {
            !blank(&a.by)
                && a.by.trim() == h.to.trim()
                && (handed_over_unix..=now).contains(&a.at_unix)
        })
    };
    let acknowledged = h.items.iter().filter(|i| acknowledged_by_to(i)).count();
    let unacknowledged = h.items.iter().filter(|i| !acknowledged_by_to(i)).count();
    let deadline_passed = handed_over_unix
        .checked_add(urgent_deadline_seconds)
        .is_some_and(|deadline| now > deadline);
    let urgent_overdue = if deadline_passed {
        h.items
            .iter()
            .filter(|i| i.urgent && !acknowledged_by_to(i))
            .count()
    } else {
        0
    };
    let nothing_declared = h.items.is_empty() && h.declared_empty;
    let all_acknowledged = !h.items.is_empty() && unacknowledged == 0;
    let complete = problems.is_empty() && (all_acknowledged || nothing_declared);
    Status {
        acknowledged,
        unacknowledged,
        urgent_overdue,
        problems,
        complete,
    }
}
