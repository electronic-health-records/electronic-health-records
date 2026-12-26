//! Is a planned point one to leave alone for this person, as in pregnancy or with a pacemaker? The caller's table says which.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// One line of the caller's table: with this condition, leave this point or technique alone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Row {
    /// The point, or the technique.
    pub point: String,
    /// The condition.
    pub condition: String,
}

/// The caller's table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Table {
    /// The document it comes from.
    pub source: String,
    /// Every condition that has to be asked about.
    pub conditions: Vec<String>,
    /// What to leave alone.
    pub rows: Vec<Row>,
}

/// Whether the person has a condition.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Has {
    /// The condition.
    pub condition: String,
    /// Whether they have it. Absent when nobody asked, or they could not say.
    pub has: Option<bool>,
}

/// The answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Avoid {
    /// Leave these alone.
    Leave {
        /// The rows that apply.
        rows: Vec<Row>,
        /// The conditions that nobody knows about.
        not_known: Vec<String>,
    },
    /// Every condition was asked about, and no row applies. This does not say that the treatment is right.
    NothingAgainst,
    /// Not known. Never read as nothing against it.
    Unknown {
        /// The conditions that nobody knows about. Empty when the plan or the table cannot be used.
        not_known: Vec<String>,
    },
}

fn norm(s: &str) -> String {
    s.trim().to_lowercase()
}

/// Look at a plan. When somebody gave two answers about one condition, "yes" counts. Pure.
#[must_use]
pub fn avoid(planned: &[String], answers: &[Has], table: &Table) -> Avoid {
    // A row about a condition that is not asked about would never apply, and nobody would see it.
    let asked_about = |row: &Row| {
        table
            .conditions
            .iter()
            .any(|c| norm(c) == norm(&row.condition))
    };
    if says_nothing(&table.source)
        || planned.is_empty()
        || planned.iter().any(|p| says_nothing(p))
        || table.conditions.is_empty()
        || table.conditions.iter().any(|c| says_nothing(c))
        || !table
            .rows
            .iter()
            .all(|r| !says_nothing(&r.point) && asked_about(r))
    {
        return Avoid::Unknown {
            not_known: Vec::new(),
        };
    }
    let said = |condition: &str, has: bool| {
        answers
            .iter()
            .any(|a| norm(&a.condition) == norm(condition) && a.has == Some(has))
    };
    let not_known: Vec<String> = table
        .conditions
        .iter()
        .filter(|c| !said(c, true) && !said(c, false))
        .cloned()
        .collect();
    let rows: Vec<Row> = table
        .rows
        .iter()
        .filter(|r| said(&r.condition, true) && planned.iter().any(|p| norm(p) == norm(&r.point)))
        .cloned()
        .collect();
    if !rows.is_empty() {
        Avoid::Leave { rows, not_known }
    } else if not_known.is_empty() {
        Avoid::NothingAgainst
    } else {
        Avoid::Unknown { not_known }
    }
}
