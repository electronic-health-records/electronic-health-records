//! Was the position of a feeding tube checked, so that a feed may start?
//!
//! Without a check that still holds, by a method the caller accepts, the position is **not confirmed**. There is no Unknown
//! beside it: not knowing where the tube ends is a reason not to feed. A check made before the tube was placed, or before it may
//! have moved, does not hold.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// Which checks count.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    /// The methods accepted.
    pub methods: Vec<String>,
    /// How long a check holds, in seconds.
    pub holds_seconds: i64,
    /// Where this comes from.
    pub source: String,
}

/// May the tube have moved since it was placed?
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Moved {
    /// Not recorded.
    NotRecorded,
    /// Somebody looked, and there is no sign of it.
    No,
    /// It may have, last at this time, in Unix seconds.
    At(i64),
}

/// A check of the position.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Check {
    /// When, in Unix seconds.
    pub unix: i64,
    /// The method.
    pub method: String,
    /// Who made it.
    pub by: String,
}

/// A feeding tube.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tube {
    /// When it was placed, in Unix seconds.
    pub placed_unix: Option<i64>,
    /// May it have moved?
    pub moved: Moved,
    /// The latest check that found it in the right place.
    pub check: Option<Check>,
}

/// The position.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Position {
    /// Not confirmed: do not feed.
    NotConfirmed {
        /// Why.
        reason: String,
    },
    /// Confirmed, and the check still holds.
    Confirmed {
        /// The first moment at which it no longer does, in Unix seconds.
        until_unix: i64,
    },
}

fn norm(s: &str) -> String {
    s.trim().to_lowercase()
}

fn confirmed_until(tube: &Tube, rule: &Rule, now: i64) -> Result<i64, &'static str> {
    if says_nothing(&rule.source) || rule.holds_seconds <= 0 {
        return Err("the rule has no source, or does not say how long a check holds");
    }
    let placed = tube
        .placed_unix
        .ok_or("when the tube was placed is not recorded")?;
    let check = tube.check.as_ref().ok_or("the position was not checked")?;
    if says_nothing(&check.by) {
        return Err("the check does not say who made it");
    }
    let method = norm(&check.method);
    if method.is_empty() || !rule.methods.iter().any(|m| norm(m) == method) {
        return Err("the method of the check is not one that is accepted");
    }
    if check.unix > now {
        return Err("the check is dated after now");
    }
    if check.unix < placed {
        return Err("the check was made before the tube was placed");
    }
    match tube.moved {
        Moved::NotRecorded => return Err("whether the tube may have moved is not recorded"),
        Moved::At(at) if at >= check.unix => {
            return Err("the tube may have moved since the check");
        }
        Moved::At(_) | Moved::No => {}
    }
    check
        .unix
        .checked_add(rule.holds_seconds)
        .filter(|until| now < *until)
        .ok_or("the check no longer holds")
}

/// Is the position confirmed now? Pure.
#[must_use]
pub fn position(tube: &Tube, rule: &Rule, now: i64) -> Position {
    match confirmed_until(tube, rule, now) {
        Ok(until_unix) => Position::Confirmed { until_unix },
        Err(reason) => Position::NotConfirmed {
            reason: reason.to_string(),
        },
    }
}
