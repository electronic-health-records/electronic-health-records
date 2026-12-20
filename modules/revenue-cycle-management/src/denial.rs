//! Denied lines, and the order to work them in.

use crate::{
    date::Date,
    error::{Error, out_of_range},
    money::Money,
};
use serde::{Deserialize, Serialize};

/// Why a payer refused, in broad groups. Mapping a payer's own codes to these is the caller's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DenialCategory {
    /// The person was not covered.
    Eligibility,
    /// Agreement in advance was missing or did not fit.
    Authorization,
    /// A code, a modifier or a bundle.
    Coding,
    /// Something was not sent.
    MissingInformation,
    /// The payer has it already.
    Duplicate,
    /// Sent too late.
    FiledLate,
    /// The payer says the care was not needed.
    MedicalNecessity,
    /// The cover does not include the service.
    NotCovered,
    /// Anything else.
    Other,
}

/// A payer's refusal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Denial {
    /// The group.
    pub category: DenialCategory,
    /// The payer's own code, as sent.
    pub payer_code: Option<String>,
}

/// A refused line that nobody has resolved yet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeniedLine {
    /// The claim.
    pub claim_id: String,
    /// The line.
    pub line_id: String,
    /// The refusal.
    pub denial: Denial,
    /// What is still outstanding on the line.
    pub outstanding: Money,
    /// The day of the refusal.
    pub denied_on: Date,
}

impl DeniedLine {
    /// Days left to appeal, when the payer allows `appeal_days` from the refusal. Negative once it is too late.
    ///
    /// # Errors
    /// [`Error::OutOfRange`], which no valid dates give.
    pub fn days_left(&self, appeal_days: u32, on: Date) -> Result<i64, Error> {
        i64::from(appeal_days)
            .checked_sub(on.days_since(self.denied_on)?)
            .ok_or_else(|| out_of_range("days_left", "subtraction"))
    }
}

/// Sorts refused lines for work: the oldest refusal first, because its time to appeal ends first under one payer's limit,
/// then by claim and line. Amounts do not rank, since they may be in different currencies.
pub fn worklist(lines: &mut [DeniedLine]) {
    lines.sort_by(|a, b| {
        (a.denied_on, &a.claim_id, &a.line_id).cmp(&(b.denied_on, &b.claim_id, &b.line_id))
    });
}
