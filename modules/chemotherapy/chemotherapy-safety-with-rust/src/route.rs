//! May this medicine be given this way? Some that are safe in a vein kill when they are given into the spine.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// The ways that one medicine may be given.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Row {
    /// The medicine.
    pub medicine: String,
    /// The ways that it may be given.
    pub ways: Vec<String>,
}

/// The caller's table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Table {
    /// The document it comes from.
    pub source: String,
    /// The medicines.
    pub rows: Vec<Row>,
}

/// The answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Route {
    /// The table lists this way for this medicine.
    Listed,
    /// The table lists other ways only. Do not give it.
    Never {
        /// The ways that it lists.
        listed: Vec<String>,
    },
    /// Not known. Never read as listed.
    Unknown,
}

fn norm(s: &str) -> String {
    s.trim().to_lowercase()
}

/// May it be given this way? When the table holds a medicine twice, every row has to list the way. Pure.
#[must_use]
pub fn route(medicine: &str, way: &str, table: &Table) -> Route {
    if says_nothing(&table.source) || says_nothing(medicine) || says_nothing(way) {
        return Route::Unknown;
    }
    let rows: Vec<&Row> = table
        .rows
        .iter()
        .filter(|r| norm(&r.medicine) == norm(medicine))
        .collect();
    let empty = |r: &&Row| r.ways.is_empty() || r.ways.iter().any(|w| says_nothing(w));
    if rows.is_empty() || rows.iter().any(empty) {
        return Route::Unknown;
    }
    if rows
        .iter()
        .all(|r| r.ways.iter().any(|w| norm(w) == norm(way)))
    {
        return Route::Listed;
    }
    let mut listed: Vec<String> = Vec::new();
    for w in rows.iter().flat_map(|r| &r.ways) {
        let everywhere = rows
            .iter()
            .all(|r| r.ways.iter().any(|x| norm(x) == norm(w)));
        if everywhere && !listed.iter().any(|l| norm(l) == norm(w)) {
            listed.push(w.clone());
        }
    }
    Route::Never { listed }
}
