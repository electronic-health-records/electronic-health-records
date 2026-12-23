//! A claim and its life, from draft to closed. An invoice to a patient is a claim on a self-pay cover.

use crate::{
    charge::Charge,
    code::Code,
    date::Date,
    error::{Error, invalid, require_id},
    money::{Currency, Money},
    scrub::{Rules, ScrubContext, ScrubReport, scrub},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Where a claim is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ClaimStatus {
    /// Being written; the only status in which lines may change.
    Draft,
    /// Passed its checks and may be sent. Reached only through [`Claim::mark_ready`].
    Ready,
    /// Sent to the payer.
    Submitted,
    /// The payer, or a clearing house, refused to process it. Nothing was decided about payment.
    Rejected,
    /// The payer is processing it.
    Accepted,
    /// The payer decided to pay nothing.
    Denied,
    /// The payer paid some of it.
    PartlyPaid,
    /// The payer paid it.
    Paid,
    /// The decision is being contested.
    Appealed,
    /// Nothing more will be asked of the payer.
    Closed,
    /// Withdrawn before it was sent.
    Void,
}

impl ClaimStatus {
    /// The statuses that may follow this one.
    #[must_use]
    pub const fn next(self) -> &'static [Self] {
        match self {
            Self::Draft => &[Self::Ready, Self::Void],
            Self::Ready => &[Self::Submitted, Self::Draft, Self::Void],
            Self::Submitted => &[Self::Accepted, Self::Rejected],
            Self::Rejected => &[Self::Draft, Self::Closed],
            Self::Accepted | Self::Appealed => &[Self::Paid, Self::PartlyPaid, Self::Denied],
            Self::Denied | Self::PartlyPaid => &[Self::Appealed, Self::Paid, Self::Closed],
            Self::Paid => &[Self::Closed],
            Self::Closed | Self::Void => &[],
        }
    }
}

/// One step in a claim's life.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClaimEvent {
    /// The status it moved to.
    pub to: ClaimStatus,
    /// The day.
    pub on: Date,
    /// Why, in the caller's words. Keep clinical detail out of it.
    pub reason: Option<String>,
}

/// One service on a claim.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClaimLine {
    /// Unique in the claim.
    pub id: String,
    /// Who it was done for, when the line's source said: it must be the claim's patient. `None` is a line nobody said this
    /// of, one typed by hand for instance, and then nothing checks it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub patient: Option<String>,
    /// The day of the service.
    pub date: Date,
    /// The service.
    pub code: Code,
    /// Its modifiers.
    #[serde(default)]
    pub modifiers: Vec<String>,
    /// How many.
    pub quantity: u32,
    /// Why it was done.
    #[serde(default)]
    pub diagnoses: Vec<Code>,
    /// What is asked for the whole line.
    pub amount: Money,
}

impl From<Charge> for ClaimLine {
    /// The line takes the activity's identifier, and its patient, so that a claim for someone else refuses it.
    fn from(charge: Charge) -> Self {
        let Charge { activity, amount } = charge;
        Self {
            id: activity.id,
            patient: Some(activity.patient),
            date: activity.date,
            code: activity.code,
            modifiers: activity.modifiers,
            quantity: activity.quantity,
            diagnoses: activity.diagnoses,
            amount,
        }
    }
}

/// A request for payment under one cover, in one currency. Its history is only ever added to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "RawClaim")]
pub struct Claim {
    id: String,
    patient: String,
    coverage_id: String,
    currency: Currency,
    lines: Vec<ClaimLine>,
    history: Vec<ClaimEvent>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawClaim {
    id: String,
    patient: String,
    coverage_id: String,
    currency: Currency,
    lines: Vec<ClaimLine>,
    #[serde(default)]
    history: Vec<ClaimEvent>,
}

impl TryFrom<RawClaim> for Claim {
    type Error = Error;
    /// Replays the history, so a stored claim cannot hold a life it could not have had.
    fn try_from(raw: RawClaim) -> Result<Self, Error> {
        let mut claim = Self::new(
            raw.id,
            raw.patient,
            raw.coverage_id,
            raw.currency,
            raw.lines,
        )?;
        raw.history
            .into_iter()
            .try_for_each(|event| claim.push(event))?;
        Ok(claim)
    }
}

fn check_lines(lines: &[ClaimLine], patient: &str, currency: Currency) -> Result<(), Error> {
    let mut seen = BTreeSet::new();
    for line in lines {
        require_id("claim_line.id", &line.id)?;
        if !seen.insert(line.id.as_str()) {
            return Err(invalid("claim_line.id", "must be unique in the claim"));
        }
        if line.patient.as_deref().is_some_and(|who| who != patient) {
            return Err(invalid("claim_line.patient", "must be the claim's patient"));
        }
        if line.quantity == 0 {
            return Err(invalid("claim_line.quantity", "must be at least 1"));
        }
        line.amount.expect_charge(currency, "claim_line.amount")?;
    }
    Ok(())
}

impl Claim {
    /// A draft claim.
    ///
    /// # Errors
    /// [`Error::Invalid`] for an empty identifier, a repeated line identifier, a line made for another patient, a zero
    /// quantity or an amount below zero;
    /// [`Error::CurrencyMismatch`] for a line in another currency.
    pub fn new(
        id: impl Into<String>,
        patient: impl Into<String>,
        coverage_id: impl Into<String>,
        currency: Currency,
        lines: Vec<ClaimLine>,
    ) -> Result<Self, Error> {
        let (id, patient, coverage_id) = (id.into(), patient.into(), coverage_id.into());
        require_id("claim.id", &id)?;
        require_id("claim.patient", &patient)?;
        require_id("claim.coverage_id", &coverage_id)?;
        check_lines(&lines, &patient, currency)?;
        Ok(Self {
            id,
            patient,
            coverage_id,
            currency,
            lines,
            history: Vec::new(),
        })
    }

    /// The identifier.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Who the care was for: an opaque reference.
    #[must_use]
    pub fn patient(&self) -> &str {
        &self.patient
    }

    /// The cover it is made under.
    #[must_use]
    pub fn coverage_id(&self) -> &str {
        &self.coverage_id
    }

    /// The currency of every line.
    #[must_use]
    pub const fn currency(&self) -> Currency {
        self.currency
    }

    /// The services.
    #[must_use]
    pub fn lines(&self) -> &[ClaimLine] {
        &self.lines
    }

    /// Every step so far, oldest first.
    #[must_use]
    pub fn history(&self) -> &[ClaimEvent] {
        &self.history
    }

    /// Where it is now: the last step of its history.
    #[must_use]
    pub fn status(&self) -> ClaimStatus {
        self.history
            .last()
            .map_or(ClaimStatus::Draft, |event| event.to)
    }

    /// The sum of the lines.
    ///
    /// # Errors
    /// [`Error::OutOfRange`].
    pub fn total(&self) -> Result<Money, Error> {
        Money::total(
            self.lines.iter().map(|line| line.amount),
            self.currency,
            "claim_total",
        )
    }

    /// Replaces the lines of a draft.
    ///
    /// # Errors
    /// [`Error::Invalid`] when the claim is not a draft, and as [`Claim::new`].
    pub fn replace_lines(&mut self, lines: Vec<ClaimLine>) -> Result<(), Error> {
        if self.status() != ClaimStatus::Draft {
            return Err(invalid("claim.lines", "may change only in a draft"));
        }
        check_lines(&lines, &self.patient, self.currency)?;
        self.lines = lines;
        Ok(())
    }

    /// Checks a draft and, when nothing blocks it, moves it to [`ClaimStatus::Ready`]. Read the report either way.
    ///
    /// # Errors
    /// [`Error::Transition`] when the claim is not a draft, and as [`scrub`].
    pub fn mark_ready(
        &mut self,
        rules: &Rules,
        context: &ScrubContext<'_>,
    ) -> Result<ScrubReport, Error> {
        let event = ClaimEvent {
            to: ClaimStatus::Ready,
            on: context.on,
            reason: None,
        };
        self.check(&event)?;
        let report = scrub(self, rules, context)?;
        if report.is_clean() {
            self.push(event)?;
        }
        Ok(report)
    }

    /// Records a step other than [`ClaimStatus::Ready`], which only [`Claim::mark_ready`] gives.
    ///
    /// # Errors
    /// [`Error::Transition`] for a step that cannot follow, [`Error::Invalid`] for a date before the last step's.
    pub fn advance(
        &mut self,
        to: ClaimStatus,
        on: Date,
        reason: Option<String>,
    ) -> Result<(), Error> {
        if to == ClaimStatus::Ready {
            return Err(Error::Transition {
                from: self.status(),
                to,
            });
        }
        self.push(ClaimEvent { to, on, reason })
    }

    fn check(&self, event: &ClaimEvent) -> Result<(), Error> {
        let from = self.status();
        if !from.next().contains(&event.to) {
            return Err(Error::Transition { from, to: event.to });
        }
        if self.history.last().is_some_and(|last| event.on < last.on) {
            return Err(invalid(
                "claim_event.on",
                "must not be before the last step",
            ));
        }
        Ok(())
    }

    fn push(&mut self, event: ClaimEvent) -> Result<(), Error> {
        self.check(&event)?;
        self.history.push(event);
        Ok(())
    }
}
