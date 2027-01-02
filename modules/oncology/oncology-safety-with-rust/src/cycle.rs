//! May a cycle of treatment start? What is known to stop it, and what is not known, against a protocol the caller supplies.
//!
//! The answer lists stops and unknowns apart, and a cycle is clear only when there is neither. Clear means that nothing
//! recorded is against it. It is not advice to treat: a person decides.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// One check before a cycle, such as a blood count.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Check {
    /// What was checked, by the name the protocol uses.
    pub name: String,
    /// The value.
    pub value: f64,
    /// Its unit.
    pub unit: String,
    /// When it was taken, seconds since 1970-01-01T00:00:00Z.
    pub taken_unix: i64,
}

/// What the protocol asks of one check.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Limit {
    /// The check.
    pub name: String,
    /// The unit of the limits.
    pub unit: String,
    /// The lowest value that is allowed, if there is one.
    pub lowest: Option<f64>,
    /// The highest value that is allowed, if there is one.
    pub highest: Option<f64>,
    /// How old the check may be, in seconds.
    pub max_age_seconds: i64,
}

/// A protocol, as the caller supplies it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Protocol {
    /// Its name.
    pub name: String,
    /// Where it comes from.
    pub source: String,
    /// The least time from the start of one cycle to the start of the next, in seconds.
    pub least_seconds_between_cycles: i64,
    /// The checks it asks for.
    pub limits: Vec<Limit>,
}

/// The cycle before this one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Previous {
    /// This is the first.
    None,
    /// It started then.
    StartedAt(i64),
    /// Nobody knows.
    NotKnown,
}

/// One thing found.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Finding {
    /// The check, or the part of the protocol.
    pub about: String,
    /// What is wrong with it.
    pub why: String,
}

/// What is known against starting.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Readiness {
    /// Known to be against it.
    pub stops: Vec<Finding>,
    /// Not known. Never read as in favour.
    pub unknown: Vec<Finding>,
}

impl Readiness {
    /// True only when nothing is against it and nothing is unknown.
    #[must_use]
    pub const fn is_clear(&self) -> bool {
        self.stops.is_empty() && self.unknown.is_empty()
    }
}

fn finding(about: &str, why: &str) -> Finding {
    Finding {
        about: about.to_string(),
        why: why.to_string(),
    }
}

fn unusable(protocol: &Protocol) -> Option<&'static str> {
    if says_nothing(&protocol.source) {
        return Some("the protocol does not say where it comes from");
    }
    if protocol.least_seconds_between_cycles <= 0 {
        return Some("the protocol has no usable time between cycles");
    }
    if protocol.limits.is_empty() {
        return Some("the protocol asks for no check");
    }
    let bad = protocol.limits.iter().any(|l| {
        let given: Vec<f64> = [l.lowest, l.highest].into_iter().flatten().collect();
        l.name.trim().is_empty()
            || l.max_age_seconds <= 0
            || given.is_empty()
            || given.iter().any(|v| !v.is_finite())
            || given.windows(2).any(|w| w.first() > w.get(1))
    });
    bad.then_some("a limit of the protocol has no name, no age or no usable value")
}

enum Outcome {
    Pass,
    Stop(&'static str),
    Unknown(&'static str),
}

fn judge(limit: &Limit, checks: &[Check], now: i64) -> Outcome {
    let of_it: Vec<&Check> = checks
        .iter()
        .filter(|c| crate::same_name(&c.name, &limit.name))
        .collect();
    let Some(check) = of_it.iter().max_by_key(|c| c.taken_unix) else {
        return Outcome::Unknown("it was not checked");
    };
    let newest = check.taken_unix;
    if newest > now {
        return Outcome::Unknown("it is dated after now");
    }
    if now
        .checked_sub(newest)
        .is_none_or(|age| age > limit.max_age_seconds)
    {
        return Outcome::Unknown("the newest check is too old");
    }
    if of_it
        .iter()
        .filter(|c| c.taken_unix == newest)
        .any(|c| c.value.total_cmp(&check.value).is_ne() || c.unit.trim() != check.unit.trim())
    {
        return Outcome::Unknown("two checks of one time do not agree");
    }
    if check.unit.trim() != limit.unit.trim() {
        return Outcome::Unknown("the unit is not the protocol's: nothing was converted");
    }
    if !check.value.is_finite() {
        return Outcome::Unknown("the value is not a number");
    }
    if limit.lowest.is_some_and(|l| check.value < l) {
        return Outcome::Stop("it is below the protocol's limit");
    }
    if limit.highest.is_some_and(|h| check.value > h) {
        return Outcome::Stop("it is above the protocol's limit");
    }
    Outcome::Pass
}

/// What is known against starting a cycle now. Pure.
#[must_use]
pub fn readiness(
    protocol: &Protocol,
    previous: &Previous,
    checks: &[Check],
    now: i64,
) -> Readiness {
    let mut stops = Vec::new();
    let mut unknown = Vec::new();
    if let Some(why) = unusable(protocol) {
        unknown.push(finding("protocol", why));
        return Readiness { stops, unknown };
    }
    match previous {
        Previous::None => {}
        Previous::NotKnown => {
            unknown.push(finding("previous cycle", "nobody recorded when it started"))
        }
        Previous::StartedAt(at) => match now.checked_sub(*at) {
            Some(since) if since < 0 => {
                unknown.push(finding("previous cycle", "it starts after now"))
            }
            Some(since) if since < protocol.least_seconds_between_cycles => {
                stops.push(finding("previous cycle", "it was too short a time ago"));
            }
            Some(_) => {}
            None => unknown.push(finding("previous cycle", "the times cannot be compared")),
        },
    }
    for limit in &protocol.limits {
        match judge(limit, checks, now) {
            Outcome::Pass => {}
            Outcome::Stop(why) => stops.push(finding(&limit.name, why)),
            Outcome::Unknown(why) => unknown.push(finding(&limit.name, why)),
        }
    }
    Readiness { stops, unknown }
}
