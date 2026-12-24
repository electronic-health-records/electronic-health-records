//! What a test for a virus says, by the last contact and the window the caller supplies.

use serde::{Deserialize, Serialize};

/// What the laboratory reported.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Reported {
    /// The virus was detected.
    Detected,
    /// It was not.
    NotDetected,
    /// The result is unclear.
    Unclear,
    /// The test failed, or was not done.
    NoResult,
}

/// A test.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Test {
    /// What was reported.
    pub reported: Reported,
    /// Whether its control passed, or absent when nobody recorded it.
    pub control_passed: Option<bool>,
    /// When the sample was taken, seconds since 1970-01-01T00:00:00Z.
    pub taken_unix: i64,
}

/// The last contact with the virus.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Contact {
    /// Somebody established that there was none.
    None,
    /// The last was then.
    LastAt(i64),
    /// It goes on.
    GoesOn,
    /// Nobody knows, or nobody asked.
    NotKnown,
}

/// What the test says.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Meaning {
    /// The virus was found.
    Found,
    /// It was not found, and the test could have found it.
    NotFound,
    /// It was not found, and it was too soon to tell.
    TooSoon {
        /// A sample taken from this time on would count, if there is no further contact.
        again_from_unix: Option<i64>,
    },
    /// The test says nothing.
    Unknown {
        /// Why.
        reason: String,
    },
}

/// What a test says. The window is the least time from contact after which a negative counts. Pure.
#[must_use]
pub fn meaning(test: &Test, contact: Contact, window_seconds: i64) -> Meaning {
    let unknown = |reason: &str| Meaning::Unknown {
        reason: reason.to_string(),
    };
    if test.control_passed != Some(true) {
        return unknown("the control of the test did not pass, or nobody recorded it");
    }
    match test.reported {
        Reported::Detected => return Meaning::Found,
        Reported::Unclear => return unknown("the result is unclear"),
        Reported::NoResult => return unknown("there is no result"),
        Reported::NotDetected => {}
    }
    if window_seconds <= 0 {
        return unknown("the window cannot be used");
    }
    match contact {
        Contact::None => Meaning::NotFound,
        Contact::NotKnown => unknown("nobody knows of the last contact"),
        Contact::GoesOn => Meaning::TooSoon {
            again_from_unix: None,
        },
        Contact::LastAt(last) => match last.checked_add(window_seconds) {
            Some(from) if test.taken_unix >= from => Meaning::NotFound,
            Some(from) => Meaning::TooSoon {
                again_from_unix: Some(from),
            },
            None => unknown("the time of the contact cannot be used"),
        },
    }
}
