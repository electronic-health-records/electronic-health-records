//! Healthcare revenue cycle management, from a recorded activity to a settled balance.
//!
//! Pure library: no IO, no clock, no randomness, no floating point. The caller passes every date, price and payer rule
//! in, so one core serves an insurer claim, a self-pay invoice and a commissioner's activity return, in any currency.
//!
//! | Step | Module |
//! |---|---|
//! | Is the person covered on the day? | [`coverage`] |
//! | Turn activities into priced charges, and list what could not be priced | [`charge`] |
//! | Check a claim against payer rules before it goes out | [`mod@scrub`] |
//! | Follow a claim from draft to closed | [`claim`] |
//! | Post payments, find underpayments and denials | [`remittance`], [`denial`] |
//! | Age what is owed, and measure the cycle | [`receivables`] |
//! | Split a balance into instalments | [`plan`] |
//!
//! Missing evidence is reported as missing, never read as zero or as agreement: an activity with no price is listed, not
//! charged at nothing, and unknown eligibility blocks a claim.
//!
//! No code set, price list or payer rule is included, and nothing here is validated for real billing.

#![deny(missing_docs)]
#![forbid(unsafe_code)]
// spec/rust-checked-arithmetic (RCA-ENF-1): production code only; unit tests may use plain operators (RCA-SCOPE-4).
#![cfg_attr(
    not(test),
    deny(
        clippy::arithmetic_side_effects,
        clippy::integer_division,
        clippy::modulo_arithmetic,
        clippy::default_numeric_fallback,
        clippy::as_conversions,
        clippy::cast_lossless,
        clippy::cast_possible_truncation,
        clippy::cast_possible_wrap,
        clippy::cast_precision_loss,
        clippy::cast_sign_loss,
        clippy::checked_conversions,
        clippy::float_arithmetic,
        clippy::string_slice,
        clippy::indexing_slicing,
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::allow_attributes,
        clippy::allow_attributes_without_reason,
    )
)]

pub mod charge;
pub mod claim;
pub mod code;
pub mod coverage;
pub mod date;
pub mod denial;
pub mod error;
pub mod money;
pub mod plan;
pub mod receivables;
pub mod remittance;
pub mod scrub;

pub use charge::{
    Activity, Capture, Charge, Price, PriceList, Uncaptured, UncapturedReason, capture,
};
pub use claim::{Claim, ClaimEvent, ClaimLine, ClaimStatus};
pub use code::{Code, CodeSystem};
pub use coverage::{
    Authorization, Coverage, CoverageStatus, Eligibility, IneligibleReason, MissingEvidence, Payer,
};
pub use date::Date;
pub use denial::{Denial, DenialCategory, DeniedLine, worklist};
pub use error::Error;
pub use money::{Currency, Money};
pub use plan::{Instalment, PaymentPlan};
pub use receivables::{Aging, Receivable, age, clean_claim_rate, days_in_receivables};
pub use remittance::{
    Account, ExpectedPayment, LineBalance, LineTakeback, PaymentReview, Remittance, RemittanceLine,
    Takeback, TakebackLine, Underpayment,
};
pub use scrub::{
    BundledPair, Finding, FindingKind, ModifierRule, Rules, ScrubContext, ScrubReport, Severity,
    scrub,
};

/// Runs the README's example as a test, so it cannot fall behind the code.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
