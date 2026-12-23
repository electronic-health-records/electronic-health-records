//! A time-to-treatment clock. The target (in minutes) is data the caller supplies with its source; none is built in.
//!
//! A clock that cannot be started (no arrival time, an arrival after now, a treatment before the arrival or after now, a target of zero)
//! is **Unknown**. It never reads as met.

use serde::{Deserialize, Serialize};

/// The state of one clock.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Clock {
    /// Cannot be told, and why.
    Unknown {
        /// Why.
        reason: String,
    },
    /// Not yet treated, and still inside the target.
    Running {
        /// Seconds left.
        remaining_seconds: i64,
    },
    /// Not yet treated, and past the target.
    Breached {
        /// Seconds past.
        over_seconds: i64,
    },
    /// Treated inside the target.
    Met,
    /// Treated, but after the target.
    MetLate {
        /// Seconds past.
        over_seconds: i64,
    },
}

fn unknown(reason: &str) -> Clock {
    Clock::Unknown {
        reason: reason.to_string(),
    }
}

/// The state of a clock at `now`. A treatment exactly at the target is Met; a running clock with no time left is Breached
/// only after the target second has passed. All times are seconds since 1970-01-01T00:00:00Z. Pure.
#[must_use]
pub fn status(arrived: Option<i64>, treated: Option<i64>, now: i64, target_minutes: u32) -> Clock {
    let Some(arrived) = arrived else {
        return unknown("there is no arrival time");
    };
    let Some(target_seconds) = i64::from(target_minutes).checked_mul(60).filter(|s| *s > 0) else {
        return unknown("the target is zero or too large");
    };
    let Some(deadline) = arrived.checked_add(target_seconds) else {
        return unknown("the times are too large");
    };
    if now < arrived {
        return unknown("the arrival is after the current time");
    }
    match treated {
        Some(t) if t < arrived => unknown("the treatment is before the arrival"),
        Some(t) if t > now => unknown("the treatment is after the current time"),
        Some(t) => match t.checked_sub(deadline) {
            Some(over) if over > 0 => Clock::MetLate { over_seconds: over },
            Some(_) => Clock::Met,
            None => unknown("the times are too large"),
        },
        None => match now.checked_sub(deadline) {
            Some(over) if over > 0 => Clock::Breached { over_seconds: over },
            Some(_) => {
                deadline
                    .checked_sub(now)
                    .map_or(unknown("the times are too large"), |left| Clock::Running {
                        remaining_seconds: left,
                    })
            }
            None => unknown("the times are too large"),
        },
    }
}
