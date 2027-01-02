//! Temporary devices, such as stents and catheters: each stays on the list until somebody records that it came out.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// A device came out.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Removed {
    /// When, seconds since 1970-01-01T00:00:00Z.
    pub at_unix: i64,
    /// Who recorded it.
    pub by: String,
}

/// A temporary device.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Device {
    /// Its identifier.
    pub id: String,
    /// What it is, and where.
    pub what: String,
    /// When it was put in, or absent when nobody knows.
    pub put_in_unix: Option<i64>,
    /// When it must be out, or absent when nobody planned it.
    pub out_by_unix: Option<i64>,
    /// Its removal, if it came out.
    pub removed: Option<Removed>,
}

/// Where a device stands. The order is that of the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Standing {
    /// It should be out by now.
    Overdue {
        /// When it should have been out.
        since_unix: i64,
    },
    /// It is in, as far as anybody knows, and there is no usable plan or record. Never read as in time.
    NotPlanned,
    /// It is in, and there is time.
    InTime {
        /// When it must be out.
        out_by_unix: i64,
    },
    /// It is out.
    Out,
}

/// Where a device stands now. Pure.
#[must_use]
pub fn standing(device: &Device, now: i64) -> Standing {
    if let Some(removed) = &device.removed
        && !says_nothing(&removed.by)
        && removed.at_unix <= now
        && device
            .put_in_unix
            .is_none_or(|put_in| removed.at_unix >= put_in)
    {
        return Standing::Out;
    }
    match (device.put_in_unix, device.out_by_unix) {
        (_, Some(out_by)) if now > out_by => Standing::Overdue { since_unix: out_by },
        (Some(put_in), Some(out_by_unix)) if put_in <= now && put_in < out_by_unix => {
            Standing::InTime { out_by_unix }
        }
        _ => Standing::NotPlanned,
    }
}

/// Every device that is not known to be out, the most pressing first. Pure.
#[must_use]
pub fn still_in(devices: &[Device], now: i64) -> Vec<(Standing, &Device)> {
    let mut list: Vec<(Standing, &Device)> = devices
        .iter()
        .map(|d| (standing(d, now), d))
        .filter(|(s, _)| *s != Standing::Out)
        .collect();
    list.sort_by(|(a, x), (b, y)| a.cmp(b).then_with(|| x.id.cmp(&y.id)));
    list
}
