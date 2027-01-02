//! Posting what a payer and a patient paid, and finding what is still owed.

use crate::{
    claim::Claim,
    date::Date,
    denial::{Denial, DeniedLine},
    error::{Error, invalid, require_id},
    money::{Currency, Money},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// What a payer decided about one line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RemittanceLine {
    /// The claim line.
    pub line_id: String,
    /// What the payer pays.
    pub paid: Money,
    /// What the contract says nobody pays.
    pub adjusted: Money,
    /// What the payer says the patient owes: an excess, a deductible or a share.
    pub patient_owes: Money,
    /// The refusal, when there is one.
    pub denial: Option<Denial>,
}

/// A payer's notice of payment for one claim.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Remittance {
    /// The payer's reference. One reference is posted once.
    pub id: String,
    /// The claim.
    pub claim_id: String,
    /// The day.
    pub on: Date,
    /// The lines. A line may be missing: the payer has not decided it.
    pub lines: Vec<RemittanceLine>,
}

/// What a payer took back or reversed on one line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TakebackLine {
    /// The claim line.
    pub line_id: String,
    /// What the payer took back from what it paid.
    pub paid: Money,
    /// What contractual adjustment was reversed.
    pub adjusted: Money,
    /// What patient share was reversed.
    pub patient_owes: Money,
    /// Why, in the payer's words, when given. Keep clinical detail out of it.
    #[serde(default)]
    pub reason: Option<String>,
}

/// A payer taking back money it previously posted on one claim.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Takeback {
    /// The payer's reference. One reference is posted once.
    pub id: String,
    /// The claim.
    pub claim_id: String,
    /// The day.
    pub on: Date,
    /// The lines affected. Must not be empty.
    pub lines: Vec<TakebackLine>,
}

/// Where one line stands. `charged` is always `paid + adjusted + patient_owes + outstanding`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LineBalance {
    /// The claim line.
    pub line_id: String,
    /// What was asked.
    pub charged: Money,
    /// What the payer has paid.
    pub paid: Money,
    /// What the contract wrote off.
    pub adjusted: Money,
    /// What was passed to the patient.
    pub patient_owes: Money,
    /// What nobody has settled. Below zero, the payer has paid too much.
    pub outstanding: Money,
    /// The last refusal and its day, until a notice for the line of that day or later has none.
    pub denial: Option<(Denial, Date)>,
    /// The day of the latest notice that names the line, or `None` while the payer has decided nothing on it.
    pub last_notice: Option<Date>,
    /// Every takeback on the line, in the order posted, with the payer's reason.
    pub taken_back: Vec<LineTakeback>,
}

/// One takeback as it stays on a line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LineTakeback {
    /// The payer's reference.
    pub id: String,
    /// The day.
    pub on: Date,
    /// Why, in the payer's words, when given.
    pub reason: Option<String>,
}

/// What a contract says a line should bring in, from the payer and the patient together.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExpectedPayment {
    /// The claim line.
    pub line_id: String,
    /// The contract's amount.
    pub amount: Money,
}

/// A line that brought in less than the contract says.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Underpayment {
    /// The claim line.
    pub line_id: String,
    /// The contract's amount.
    pub expected: Money,
    /// What the payer allowed: paid, and passed to the patient.
    pub allowed: Money,
    /// The difference.
    pub shortfall: Money,
}

/// Payments held against a contract.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PaymentReview {
    /// Lines below the contract.
    pub underpaid: Vec<Underpayment>,
    /// Lines that could not be judged, because no expected amount was given.
    pub not_judged: Vec<String>,
    /// Lines with an expected amount that no notice has named: the payer has not decided them.
    pub undecided: Vec<String>,
}

/// The money side of one claim. It is built from the claim and the payments, so it is written out and never read back.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Account {
    claim_id: String,
    currency: Currency,
    lines: Vec<LineBalance>,
    patient_paid: Money,
    patient_refunded: Money,
    first_remitted: Option<Date>,
    posted: BTreeSet<String>,
    takebacks: BTreeSet<String>,
    patient_payments: BTreeSet<String>,
    patient_refunds: BTreeSet<String>,
}

impl Account {
    /// Opens an account with everything outstanding.
    #[must_use]
    pub fn open(claim: &Claim) -> Self {
        let zero = Money::zero(claim.currency());
        let lines = claim.lines().iter().map(|line| LineBalance {
            line_id: line.id.clone(),
            charged: line.amount,
            paid: zero,
            adjusted: zero,
            patient_owes: zero,
            outstanding: line.amount,
            denial: None,
            last_notice: None,
            taken_back: Vec::new(),
        });
        Self {
            claim_id: claim.id().to_owned(),
            currency: claim.currency(),
            lines: lines.collect(),
            patient_paid: zero,
            patient_refunded: zero,
            first_remitted: None,
            posted: BTreeSet::new(),
            takebacks: BTreeSet::new(),
            patient_payments: BTreeSet::new(),
            patient_refunds: BTreeSet::new(),
        }
    }

    /// Where each line stands.
    #[must_use]
    pub fn lines(&self) -> &[LineBalance] {
        &self.lines
    }

    /// Posts a payer's notice: all of it, or on any error none of it.
    ///
    /// # Errors
    /// [`Error::Invalid`] for a notice already posted, for another claim, for a line the claim does not have, a line named
    /// twice, or an amount below zero (use [`Account::post_takeback`] to take money back); [`Error::CurrencyMismatch`];
    /// [`Error::OutOfRange`].
    pub fn post(&mut self, remittance: &Remittance) -> Result<(), Error> {
        require_id("remittance.id", &remittance.id)?;
        if remittance.claim_id != self.claim_id {
            return Err(invalid("remittance.claim_id", "is for another claim"));
        }
        if self.posted.contains(&remittance.id) {
            return Err(invalid("remittance.id", "is already posted"));
        }
        let mut lines = self.lines.clone();
        let mut seen = BTreeSet::new();
        for notice in &remittance.lines {
            if !seen.insert(notice.line_id.as_str()) {
                return Err(invalid("remittance_line.line_id", "is named twice"));
            }
            let line = lines
                .iter_mut()
                .find(|line| line.line_id == notice.line_id)
                .ok_or_else(|| invalid("remittance_line.line_id", "is not a line of the claim"))?;
            notice
                .paid
                .expect_charge(self.currency, "remittance_line.paid")?;
            notice
                .adjusted
                .expect_charge(self.currency, "remittance_line.adjusted")?;
            notice
                .patient_owes
                .expect_charge(self.currency, "remittance_line.patient_owes")?;
            line.paid = line.paid.add(notice.paid, "line_paid")?;
            line.adjusted = line.adjusted.add(notice.adjusted, "line_adjusted")?;
            line.patient_owes = line
                .patient_owes
                .add(notice.patient_owes, "line_patient_owes")?;
            line.outstanding = line
                .charged
                .subtract(line.paid, "line_outstanding")?
                .subtract(line.adjusted, "line_outstanding")?
                .subtract(line.patient_owes, "line_outstanding")?;
            // By the notice's own day: one that arrives late does not undo a newer one.
            if line.last_notice.is_none_or(|last| last <= remittance.on) {
                line.denial = notice.denial.clone().map(|denial| (denial, remittance.on));
                line.last_notice = Some(remittance.on);
            }
        }
        self.lines = lines;
        self.first_remitted = Some(
            self.first_remitted
                .map_or(remittance.on, |first| first.min(remittance.on)),
        );
        self.posted.insert(remittance.id.clone());
        Ok(())
    }

    /// Posts a payer's takeback: all of it, or on any error none of it.
    ///
    /// Reduces each named line's `paid`, `adjusted` and `patient_owes` by the amounts taken back and increases
    /// `outstanding` to match, keeping `charged == paid + adjusted + patient_owes + outstanding`.
    ///
    /// # Errors
    /// [`Error::Invalid`] for a takeback already posted, for another claim, with no lines, dated before the claim's first
    /// remittance, for a line the claim does not have, a line named twice, a negative amount, a line that takes back nothing, or an amount above what was posted
    /// on that line; [`Error::CurrencyMismatch`]; [`Error::OutOfRange`].
    pub fn post_takeback(&mut self, takeback: &Takeback) -> Result<(), Error> {
        require_id("takeback.id", &takeback.id)?;
        if takeback.claim_id != self.claim_id {
            return Err(invalid("takeback.claim_id", "is for another claim"));
        }
        if self.takebacks.contains(&takeback.id) {
            return Err(invalid("takeback.id", "is already posted"));
        }
        if takeback.lines.is_empty() {
            return Err(invalid("takeback.lines", "must not be empty"));
        }
        if self.first_remitted.is_some_and(|first| takeback.on < first) {
            return Err(invalid(
                "takeback.on",
                "is before the first remittance on the claim",
            ));
        }
        let mut lines = self.lines.clone();
        let mut seen = BTreeSet::new();
        for notice in &takeback.lines {
            if !seen.insert(notice.line_id.as_str()) {
                return Err(invalid("takeback_line.line_id", "is named twice"));
            }
            let line = lines
                .iter_mut()
                .find(|line| line.line_id == notice.line_id)
                .ok_or_else(|| invalid("takeback_line.line_id", "is not a line of the claim"))?;
            notice
                .paid
                .expect_charge(self.currency, "takeback_line.paid")?;
            notice
                .adjusted
                .expect_charge(self.currency, "takeback_line.adjusted")?;
            notice
                .patient_owes
                .expect_charge(self.currency, "takeback_line.patient_owes")?;
            if notice.paid.minor() == 0
                && notice.adjusted.minor() == 0
                && notice.patient_owes.minor() == 0
            {
                return Err(invalid("takeback_line", "must take back a positive amount"));
            }
            if notice.paid.minor() > line.paid.minor() {
                return Err(invalid(
                    "takeback_line.paid",
                    "exceeds what the payer has paid",
                ));
            }
            if notice.adjusted.minor() > line.adjusted.minor() {
                return Err(invalid(
                    "takeback_line.adjusted",
                    "exceeds what was adjusted",
                ));
            }
            if notice.patient_owes.minor() > line.patient_owes.minor() {
                return Err(invalid(
                    "takeback_line.patient_owes",
                    "exceeds what the patient owes",
                ));
            }
            line.paid = line.paid.subtract(notice.paid, "line_paid")?;
            line.adjusted = line.adjusted.subtract(notice.adjusted, "line_adjusted")?;
            line.patient_owes = line
                .patient_owes
                .subtract(notice.patient_owes, "line_patient_owes")?;
            line.outstanding = line
                .charged
                .subtract(line.paid, "line_outstanding")?
                .subtract(line.adjusted, "line_outstanding")?
                .subtract(line.patient_owes, "line_outstanding")?;
            line.taken_back.push(LineTakeback {
                id: takeback.id.clone(),
                on: takeback.on,
                reason: notice.reason.clone(),
            });
        }
        self.lines = lines;
        self.takebacks.insert(takeback.id.clone());
        Ok(())
    }

    /// Posts a payment from the patient, once per reference.
    ///
    /// # Errors
    /// [`Error::Invalid`] for a reference already posted or an amount below zero; [`Error::CurrencyMismatch`];
    /// [`Error::OutOfRange`].
    pub fn post_patient_payment(&mut self, id: &str, amount: Money) -> Result<(), Error> {
        require_id("patient_payment.id", id)?;
        amount.expect_charge(self.currency, "patient_payment.amount")?;
        if self.patient_payments.contains(id) {
            return Err(invalid("patient_payment.id", "is already posted"));
        }
        self.patient_paid = self.patient_paid.add(amount, "patient_paid")?;
        self.patient_payments.insert(id.to_owned());
        Ok(())
    }

    /// Posts a refund to the patient, once per reference. Never refunds more than the patient has paid.
    ///
    /// # Errors
    /// [`Error::Invalid`] for a blank or already-posted reference, a non-positive amount, or a refund above what the
    /// patient has paid; [`Error::CurrencyMismatch`]; [`Error::OutOfRange`].
    pub fn post_patient_refund(&mut self, id: &str, amount: Money) -> Result<(), Error> {
        require_id("patient_refund.id", id)?;
        amount.expect_currency(self.currency, "patient_refund.amount")?;
        if amount.minor() <= 0 {
            return Err(invalid("patient_refund.amount", "must be positive"));
        }
        if self.patient_refunds.contains(id) {
            return Err(invalid("patient_refund.id", "is already posted"));
        }
        let refunded = self.patient_refunded.add(amount, "patient_refunded")?;
        if refunded.minor() > self.patient_paid.minor() {
            return Err(invalid(
                "patient_refund.amount",
                "exceeds what the patient has paid",
            ));
        }
        self.patient_refunded = refunded;
        self.patient_refunds.insert(id.to_owned());
        Ok(())
    }

    /// Total payments received from the patient before refunds.
    #[must_use]
    pub const fn patient_paid(&self) -> Money {
        self.patient_paid
    }

    /// Total refunded to the patient.
    #[must_use]
    pub const fn patient_refunded(&self) -> Money {
        self.patient_refunded
    }

    /// What the payer has not settled, over all lines.
    ///
    /// # Errors
    /// [`Error::OutOfRange`].
    pub fn outstanding(&self) -> Result<Money, Error> {
        Money::total(
            self.lines.iter().map(|l| l.outstanding),
            self.currency,
            "outstanding",
        )
    }

    /// What the patient still owes, of what the payer passed to them. Below zero, they are in credit.
    ///
    /// # Errors
    /// [`Error::OutOfRange`].
    pub fn patient_balance(&self) -> Result<Money, Error> {
        let net_paid = self
            .patient_paid
            .subtract(self.patient_refunded, "patient_paid")?;
        Money::total(
            self.lines.iter().map(|l| l.patient_owes),
            self.currency,
            "patient_owes",
        )?
        .subtract(net_paid, "patient_balance")
    }

    /// The lines where the payer has paid more than was left to pay.
    pub fn overpaid(&self) -> impl Iterator<Item = &LineBalance> {
        self.lines
            .iter()
            .filter(|line| line.outstanding.is_negative())
    }

    /// The lines whose last notice refused them.
    #[must_use]
    pub fn denied(&self) -> Vec<DeniedLine> {
        let denied = self.lines.iter().filter_map(|line| {
            let (denial, on) = line.denial.as_ref()?;
            Some(DeniedLine {
                claim_id: self.claim_id.clone(),
                line_id: line.line_id.clone(),
                denial: denial.clone(),
                outstanding: line.outstanding,
                denied_on: *on,
            })
        });
        denied.collect()
    }

    /// Compares what the payer allowed with what the contract says. A line with no expected amount is listed as not
    /// judged; it is never taken as right.
    ///
    /// # Errors
    /// [`Error::Invalid`] for an expected amount below zero, for a line the claim does not have, or given twice;
    /// [`Error::CurrencyMismatch`]; [`Error::OutOfRange`].
    pub fn review(&self, expected: &[ExpectedPayment]) -> Result<PaymentReview, Error> {
        let mut seen = BTreeSet::new();
        for payment in expected {
            payment
                .amount
                .expect_charge(self.currency, "expected_payment.amount")?;
            if !self
                .lines
                .iter()
                .any(|line| line.line_id == payment.line_id)
            {
                return Err(invalid(
                    "expected_payment.line_id",
                    "is not a line of the claim",
                ));
            }
            if !seen.insert(payment.line_id.as_str()) {
                return Err(invalid("expected_payment.line_id", "is given twice"));
            }
        }
        let mut review = PaymentReview {
            underpaid: Vec::new(),
            not_judged: Vec::new(),
            undecided: Vec::new(),
        };
        for line in &self.lines {
            let Some(payment) = expected.iter().find(|p| p.line_id == line.line_id) else {
                review.not_judged.push(line.line_id.clone());
                continue;
            };
            if line.last_notice.is_none() {
                review.undecided.push(line.line_id.clone());
                continue;
            }
            let allowed = line.paid.add(line.patient_owes, "allowed")?;
            let shortfall = payment.amount.subtract(allowed, "shortfall")?;
            if shortfall.minor() > 0 {
                review.underpaid.push(Underpayment {
                    line_id: line.line_id.clone(),
                    expected: payment.amount,
                    allowed,
                    shortfall,
                });
            }
        }
        Ok(review)
    }
}
