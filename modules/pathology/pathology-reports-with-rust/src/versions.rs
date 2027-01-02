//! The version of a report that counts, and who has read only an older one.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// One version.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Version {
    /// Its identifier.
    pub id: String,
    /// The version it replaces. The first has none.
    pub replaces: Option<String>,
    /// When it was issued, seconds since 1970-01-01T00:00:00Z.
    pub issued_unix: i64,
    /// True when this version takes the report back.
    pub withdraws: bool,
}

/// Somebody read a version.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Reading {
    /// Which.
    pub version: String,
    /// Who.
    pub by: String,
}

/// Which version counts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Current {
    /// This one.
    Is {
        /// Its identifier.
        id: String,
        /// True when it takes the report back.
        withdrawn: bool,
    },
    /// Not known. The newest is not a safe guess.
    Unknown {
        /// Why.
        reason: String,
    },
}

/// Somebody who does not know the version that counts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Behind {
    /// Who.
    pub by: String,
    /// The newest version they read.
    pub read: String,
}

/// The versions from the first to the one that counts.
fn line(versions: &[Version]) -> Result<Vec<&Version>, &'static str> {
    if versions.iter().any(|v| v.id.trim().is_empty()) {
        return Err("a version has no identifier");
    }
    let mut firsts = versions.iter().filter(|v| v.replaces.is_none());
    let (Some(first), None) = (firsts.next(), firsts.next()) else {
        return Err("there is not exactly one first version");
    };
    let mut line = vec![first];
    let mut last = first;
    loop {
        let mut next = versions
            .iter()
            .filter(|v| v.replaces.as_ref() == Some(&last.id));
        let Some(newer) = next.next() else { break };
        if next.next().is_some() {
            return Err("two versions replace the same one");
        }
        if newer.issued_unix < last.issued_unix {
            return Err("a version is older than the one it replaces");
        }
        if line.iter().any(|v| v.id == newer.id) {
            return Err("an identifier is used twice");
        }
        line.push(newer);
        last = newer;
    }
    if line.len() == versions.len() {
        Ok(line)
    } else {
        Err("a version is not joined to the others")
    }
}

/// The version that counts. Pure.
#[must_use]
pub fn current(versions: &[Version]) -> Current {
    match line(versions).and_then(|l| l.last().copied().ok_or("there is no version")) {
        Ok(v) => Current::Is {
            id: v.id.clone(),
            withdrawn: v.withdraws,
        },
        Err(why) => Current::Unknown {
            reason: why.to_string(),
        },
    }
}

/// Everybody who read a version and not the one that counts, once each, in the order they first read. Pure.
///
/// # Errors
/// The reason when nobody can say which version counts, or a reading names no person or no version that is there.
pub fn behind(versions: &[Version], readings: &[Reading]) -> Result<Vec<Behind>, String> {
    let line = line(versions).map_err(ToString::to_string)?;
    let place = |r: &Reading| line.iter().position(|v| v.id == r.version);
    if readings
        .iter()
        .any(|r| says_nothing(&r.by) || place(r).is_none())
    {
        return Err("a reading names no person or no version that is there".to_string());
    }
    let mut out: Vec<Behind> = Vec::new();
    for reading in readings {
        let who = reading.by.trim();
        if out.iter().any(|b| b.by == who) {
            continue;
        }
        let newest = readings
            .iter()
            .filter(|r| r.by.trim() == who)
            .filter_map(place)
            .max();
        if let Some(read) = newest.and_then(|i| line.get(i))
            && line.last().is_some_and(|last| last.id != read.id)
        {
            out.push(Behind {
                by: who.to_string(),
                read: read.id.clone(),
            });
        }
    }
    Ok(out)
}
