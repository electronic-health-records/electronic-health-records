//! What do the medicines somebody takes add up to? One that the table does not hold is not known, and never nought.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// The points of one medicine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Points {
    /// The medicine.
    pub medicine: String,
    /// Its points. Nought when the source says that it has none.
    pub points: u32,
}

/// The caller's table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Table {
    /// The document it comes from.
    pub source: String,
    /// The medicines, those with no points too.
    pub medicines: Vec<Points>,
    /// From this many points somebody should look. More than nothing.
    pub many_from: u64,
}

/// What somebody takes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Taken {
    /// Nobody asked.
    NotAsked,
    /// Somebody found that they take none.
    NoMedicine {
        /// Who.
        by: String,
    },
    /// These, bought ones too.
    These(Vec<String>),
}

/// The answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Burden {
    /// Somebody should look.
    Many {
        /// The points of those that the table holds.
        at_least: u64,
        /// The medicines that it does not hold.
        not_in_table: Vec<String>,
    },
    /// Fewer than that, and the table holds every medicine.
    Fewer {
        /// The points.
        points: u64,
    },
    /// Not known. Never read as few.
    Unknown {
        /// The points of those that the table holds, or absent when nothing could be added up.
        at_least: Option<u64>,
        /// The medicines that it does not hold.
        not_in_table: Vec<String>,
    },
}

fn norm(s: &str) -> String {
    s.trim().to_lowercase()
}

/// Add up the points. Pure.
#[must_use]
pub fn burden(taken: &Taken, table: &Table) -> Burden {
    let nothing = || Burden::Unknown {
        at_least: None,
        not_in_table: Vec::new(),
    };
    if says_nothing(&table.source) || table.medicines.is_empty() || table.many_from == 0_u64 {
        return nothing();
    }
    let list = match taken {
        Taken::NoMedicine { by } if !says_nothing(by) => return Burden::Fewer { points: 0_u64 },
        Taken::These(list) if !list.is_empty() => list,
        _ => return nothing(),
    };
    let mut seen: Vec<String> = Vec::new();
    let mut not_in_table = Vec::new();
    let mut sum = Some(0_u64);
    for medicine in list {
        let name = norm(medicine);
        if seen.contains(&name) {
            continue;
        }
        let points = table
            .medicines
            .iter()
            .filter(|p| !says_nothing(medicine) && norm(&p.medicine) == name)
            .map(|p| p.points)
            .max();
        match points {
            Some(p) => sum = sum.and_then(|s| s.checked_add(u64::from(p))),
            None => not_in_table.push(medicine.clone()),
        }
        seen.push(name);
    }
    match sum {
        Some(at_least) if at_least >= table.many_from => Burden::Many {
            at_least,
            not_in_table,
        },
        Some(points) if not_in_table.is_empty() => Burden::Fewer { points },
        at_least => Burden::Unknown {
            at_least,
            not_in_table,
        },
    }
}
