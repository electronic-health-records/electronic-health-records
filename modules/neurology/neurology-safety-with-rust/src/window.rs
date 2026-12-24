//! A time window for a treatment, from when an illness began. The window is the caller's, with its source.

use serde::{Deserialize, Serialize};

/// What is known of when it began. All times are seconds since 1970-01-01T00:00:00Z.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Began {
    /// Somebody saw it begin.
    pub seen_unix: Option<i64>,
    /// The person was last known to be well.
    pub last_well_unix: Option<i64>,
    /// The person was found like this. Kept to be shown; it never starts the window.
    pub found_unix: Option<i64>,
}

/// Which time was used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum From {
    /// The time it was seen to begin.
    Seen,
    /// The time the person was last known well.
    LastWell,
}

/// The window.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Window {
    /// Open.
    Open {
        /// The seconds left.
        seconds_left: i64,
        /// The time it was counted from.
        from: From,
    },
    /// Closed.
    Closed {
        /// The time it was counted from.
        from: From,
    },
    /// Not known. Never read as open.
    Unknown {
        /// Why.
        reason: String,
    },
}

/// Whether a window of so many seconds is open now. Pure.
#[must_use]
pub fn window(began: &Began, window_seconds: i64, now: i64) -> Window {
    let unknown = |reason: &str| Window::Unknown {
        reason: reason.to_string(),
    };
    if window_seconds <= 0 {
        return unknown("the window cannot be used");
    }
    let (start, from) = match (began.seen_unix, began.last_well_unix) {
        (Some(seen), Some(well)) if well > seen => {
            return unknown("the person was well after it was seen to begin");
        }
        (Some(seen), _) => (seen, From::Seen),
        (None, Some(well)) => (well, From::LastWell),
        (None, None) => {
            return unknown("nobody saw it begin, and nobody knows when the person was last well");
        }
    };
    if began.found_unix.is_some_and(|found| found < start) {
        return unknown("the person was found before that time");
    }
    let Some(gone) = now.checked_sub(start).filter(|gone| *gone >= 0) else {
        return unknown("the time is after now, or cannot be used");
    };
    match window_seconds.checked_sub(gone) {
        Some(seconds_left) if seconds_left > 0 => Window::Open { seconds_left, from },
        _ => Window::Closed { from },
    }
}
