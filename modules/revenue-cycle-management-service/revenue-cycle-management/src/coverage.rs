//! Who pays, and whether they do on a given day.

use crate::{
    code::Code,
    date::{Date, within},
};
use serde::{Deserialize, Serialize};

/// Who is asked to pay.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Payer {
    /// The patient, or someone for them.
    SelfPay,
    /// An insurer, public or private, by the caller's identifier.
    Insurer(String),
    /// A body that commissions care for a population, by the caller's identifier.
    Commissioner(String),
}

/// What the payer last said about the cover.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CoverageStatus {
    /// In force.
    Active,
    /// Paused by the payer.
    Suspended,
    /// Ended by either side.
    Cancelled,
}

/// One person's cover with one payer. The person is an opaque reference.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Coverage {
    /// The caller's identifier for this cover.
    pub id: String,
    /// Who is covered.
    pub patient: String,
    /// Who pays.
    pub payer: Payer,
    /// What the payer said, or `None` when nobody has asked.
    pub status: Option<CoverageStatus>,
    /// The first day, or `None` when it is not known.
    pub valid_from: Option<Date>,
    /// The last day, or `None` when the cover has no end date.
    pub valid_to: Option<Date>,
}

/// Why a person is not covered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum IneligibleReason {
    /// The payer suspended the cover.
    Suspended,
    /// The cover was cancelled.
    Cancelled,
    /// The day is before the first day.
    NotStarted,
    /// The day is after the last day.
    Ended,
}

/// What would have to be known to decide.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MissingEvidence {
    /// The payer's status.
    Status,
    /// The first day of cover.
    ValidFrom,
}

/// The answer to "is this person covered on this day?". It is the caller's evidence read back, not a promise to pay.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Eligibility {
    /// Yes.
    Eligible,
    /// No, and why.
    NotEligible(IneligibleReason),
    /// It cannot be said, and what is missing. Never treat this as yes.
    Unknown(Vec<MissingEvidence>),
}

impl Coverage {
    /// Whether this cover is in force on a day. Known evidence against it outranks missing evidence. Self-pay needs none.
    #[must_use]
    pub fn eligibility(&self, on: Date) -> Eligibility {
        if self.payer == Payer::SelfPay {
            return Eligibility::Eligible;
        }
        let against = match self.status {
            Some(CoverageStatus::Suspended) => Some(IneligibleReason::Suspended),
            Some(CoverageStatus::Cancelled) => Some(IneligibleReason::Cancelled),
            _ if self.valid_from.is_some_and(|from| on < from) => {
                Some(IneligibleReason::NotStarted)
            }
            _ if self.valid_to.is_some_and(|to| to < on) => Some(IneligibleReason::Ended),
            _ => None,
        };
        if let Some(reason) = against {
            return Eligibility::NotEligible(reason);
        }
        let mut missing = Vec::new();
        if self.status.is_none() {
            missing.push(MissingEvidence::Status);
        }
        if self.valid_from.is_none() {
            missing.push(MissingEvidence::ValidFrom);
        }
        if missing.is_empty() {
            Eligibility::Eligible
        } else {
            Eligibility::Unknown(missing)
        }
    }
}

/// A payer's agreement in advance to pay for a service.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Authorization {
    /// The payer's reference.
    pub reference: String,
    /// The cover it was given under.
    pub coverage_id: String,
    /// What it allows.
    pub code: Code,
    /// How many.
    pub units: u32,
    /// The first day it holds.
    pub valid_from: Date,
    /// The last day, or `None` when it has no end date.
    pub valid_to: Option<Date>,
}

impl Authorization {
    /// Whether it allows this service under this cover on this day. Units are counted by [`crate::scrub()`].
    #[must_use]
    pub fn allows(&self, coverage_id: &str, code: &Code, on: Date) -> bool {
        self.coverage_id == coverage_id
            && self.code == *code
            && within(on, self.valid_from, self.valid_to)
    }
}
