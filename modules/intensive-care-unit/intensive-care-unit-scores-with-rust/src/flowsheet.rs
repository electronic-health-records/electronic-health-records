//! A device reading is not a charted value.
//!
//! A bedside monitor, ventilator or infusion pump streams values every few seconds. A nurse-validated entry in the
//! flowsheet is a different record: someone looked at it and vouched for it. Mixing them lets an artefact (a pulled
//! sensor, a disconnected line) be read as the patient's state. This module keeps the two apart: only a validated reading
//! is charted, and a raw one is never promoted.
//!
//! Times are whole seconds since the Unix epoch, given by the caller. No clock is read here.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Where a reading came from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Provenance {
    /// Straight from a device, not looked at by a person.
    RawDevice,
    /// A person looked at it and vouched for it.
    Validated {
        /// Who; never empty.
        by: String,
    },
}

/// One reading.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Reading {
    /// Seconds since the Unix epoch.
    pub unix_seconds: i64,
    /// The value, in the unit the parameter is kept in.
    pub value: f64,
    /// Raw or validated.
    pub provenance: Provenance,
}

impl Reading {
    /// Whether a person vouched for it: a validation with a name.
    #[must_use]
    pub fn is_validated(&self) -> bool {
        matches!(&self.provenance, Provenance::Validated { by } if !says_nothing(by))
    }
}

/// The hour a time falls in, as whole hours since the epoch. Absent only if the arithmetic cannot be done.
#[must_use]
pub fn hour_of(unix_seconds: i64) -> Option<i64> {
    unix_seconds.checked_div_euclid(3600)
}

/// The charted value for each hour: the latest **validated** reading in that hour. A raw reading is never charted, and an
/// hour with none validated is absent from the answer, not filled in.
#[must_use]
pub fn charted_by_hour(readings: &[Reading]) -> BTreeMap<i64, Reading> {
    let mut out: BTreeMap<i64, Reading> = BTreeMap::new();
    for r in readings
        .iter()
        .filter(|r| r.is_validated() && r.value.is_finite())
    {
        let Some(hour) = hour_of(r.unix_seconds) else {
            continue;
        };
        let later = out
            .get(&hour)
            .is_none_or(|kept| r.unix_seconds >= kept.unix_seconds);
        if later {
            out.insert(hour, r.clone());
        }
    }
    out
}
