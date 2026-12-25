//! Everything against giving one unit of blood to one patient now.
//!
//! It is a list and not a verdict. An empty list means that nothing known is against it. What to do in an emergency, when a
//! group cannot be confirmed in time, is for a person and is not here.

use crate::blank::says_nothing;
use crate::group::Group;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// A unit of blood.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Unit {
    /// Its number.
    pub number: String,
    /// Its group, in the same words as the patient's.
    pub group: String,
    /// It may be used until this time, seconds since 1970-01-01T00:00:00Z.
    pub use_until_unix: i64,
    /// The patient it is reserved for, if any.
    pub reserved_for: Option<String>,
    /// What was done to it, or what it is free of.
    pub properties: BTreeSet<String>,
}

/// The patient at the bedside.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Patient {
    /// The patient's identifier in the order for blood.
    pub id: String,
    /// The identifier read from the wristband, or absent when nobody read it.
    pub wristband: Option<String>,
    /// Their group.
    pub group: Group,
    /// The properties their blood must have, or absent when nobody established that.
    pub needs: Option<BTreeSet<String>>,
}

/// One thing against it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Against {
    /// Nobody read the wristband.
    WristbandNotRead,
    /// The wristband is not this patient's.
    WristbandDiffers,
    /// The patient's group is not confirmed.
    GroupNotConfirmed,
    /// The caller's table does not allow this unit's group for the patient's.
    GroupNotAllowed,
    /// The unit has no number.
    NoNumber,
    /// It is reserved for nobody.
    NotReserved,
    /// It is reserved for somebody else.
    ReservedForAnother,
    /// It is past its time.
    OutOfDate,
    /// Nobody established what the patient needs.
    NeedsNotKnown,
    /// It lacks something the patient needs.
    Lacks {
        /// What.
        property: String,
    },
}

/// What a text says, or nothing when it is blank or a word for nothing.
fn said(text: Option<&str>) -> Option<&str> {
    text.map(str::trim).filter(|t| !says_nothing(t))
}

/// Everything against giving a unit now. The table says, for each group of a patient, the groups of unit that are allowed,
/// and is the caller's. Pure.
#[must_use]
pub fn against(
    unit: &Unit,
    patient: &Patient,
    allowed: &BTreeMap<String, BTreeSet<String>>,
    now: i64,
) -> Vec<Against> {
    let mut out = Vec::new();
    let id = patient.id.trim();
    match said(patient.wristband.as_deref()) {
        None => out.push(Against::WristbandNotRead),
        Some(read) if read != id => out.push(Against::WristbandDiffers),
        Some(_) => {}
    }
    if let Group::Confirmed { group } = &patient.group {
        if !allowed
            .get(group)
            .is_some_and(|groups| groups.contains(&unit.group))
        {
            out.push(Against::GroupNotAllowed);
        }
    } else {
        out.push(Against::GroupNotConfirmed);
    }
    if says_nothing(&unit.number) {
        out.push(Against::NoNumber);
    }
    match said(unit.reserved_for.as_deref()) {
        None => out.push(Against::NotReserved),
        Some(other) if other != id => out.push(Against::ReservedForAnother),
        Some(_) => {}
    }
    if now >= unit.use_until_unix {
        out.push(Against::OutOfDate);
    }
    match &patient.needs {
        None => out.push(Against::NeedsNotKnown),
        Some(needs) => {
            for property in needs.difference(&unit.properties) {
                out.push(Against::Lacks {
                    property: property.clone(),
                });
            }
        }
    }
    out
}
