//! The endpoints. Each is a `POST` because it carries a body; none changes anything on the server.

use axa::{
    Error, Result,
    error::ErrorDetail,
    extract::Json,
    prelude::{Routes, post},
};
use axum::http::StatusCode;
use rcm::{
    Account, Activity, Aging, Authorization, Capture, Claim, ClaimStatus, Coverage, Currency, Date,
    DeniedLine, ExpectedPayment, LineBalance, Money, PaymentPlan, PaymentReview, PriceList,
    Receivable, Remittance, Rules, ScrubContext, ScrubReport, Takeback,
};
use revenue_cycle_management as rcm;
use serde::{Deserialize, Serialize};

/// The routes, under `/api`. There is no version in a path (`spec/09-api-surface.md`).
#[must_use]
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api")
        .add("/captures", post(capture))
        .add("/claims/check", post(check_claim))
        .add("/claims/advance", post(advance_claim))
        .add("/accounts", post(account))
        .add("/receivables/age", post(age))
        .add("/measures", post(measures))
        .add("/payment-plans", post(payment_plan))
}

/// The library's refusal as a `422` problem. Its messages name a field and a reason, never a value from a body.
fn refused(error: rcm::Error) -> Error {
    let code = match error {
        rcm::Error::OutOfRange { .. } => "out_of_range",
        rcm::Error::CurrencyMismatch { .. } => "currency_mismatch",
        rcm::Error::Invalid { .. } => "invalid",
        rcm::Error::Transition { .. } => "transition",
        _ => "refused",
    };
    Error::CustomError(
        StatusCode::UNPROCESSABLE_ENTITY,
        ErrorDetail::new(code, error.to_string()),
    )
}

/// Activities and the prices to charge them at.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CaptureRequest {
    activities: Vec<Activity>,
    price_list: PriceList,
}

async fn capture(Json(body): Json<CaptureRequest>) -> Result<Json<Capture>> {
    rcm::capture(&body.activities, &body.price_list)
        .map(Json)
        .map_err(refused)
}

/// A claim with what a reader would otherwise have to work out.
#[derive(Debug, Serialize)]
pub struct ClaimView {
    status: ClaimStatus,
    /// The statuses `/api/claims/advance` would accept now. `ready` is never one: only a check gives it.
    next: Vec<ClaimStatus>,
    total: Money,
    /// Send this back as it is.
    claim: Claim,
}

impl ClaimView {
    fn new(claim: Claim) -> Result<Self> {
        let status = claim.status();
        Ok(Self {
            status,
            next: status
                .next()
                .iter()
                .copied()
                .filter(|next| *next != ClaimStatus::Ready)
                .collect(),
            total: claim.total().map_err(refused)?,
            claim,
        })
    }
}

/// A draft claim and what to check it against.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CheckRequest {
    claim: Claim,
    coverage: Coverage,
    #[serde(default)]
    authorizations: Vec<Authorization>,
    #[serde(default)]
    rules: Rules,
    on: Date,
}

/// The claim, ready if nothing blocked it, and every finding.
#[derive(Debug, Serialize)]
pub struct CheckResponse {
    #[serde(flatten)]
    view: ClaimView,
    clean: bool,
    report: ScrubReport,
}

async fn check_claim(Json(body): Json<CheckRequest>) -> Result<Json<CheckResponse>> {
    let mut claim = body.claim;
    let context = ScrubContext {
        coverage: &body.coverage,
        authorizations: &body.authorizations,
        on: body.on,
    };
    let report = claim.mark_ready(&body.rules, &context).map_err(refused)?;
    Ok(Json(CheckResponse {
        view: ClaimView::new(claim)?,
        clean: report.is_clean(),
        report,
    }))
}

/// One step for a claim.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AdvanceRequest {
    claim: Claim,
    to: ClaimStatus,
    on: Date,
    #[serde(default)]
    reason: Option<String>,
}

async fn advance_claim(Json(body): Json<AdvanceRequest>) -> Result<Json<ClaimView>> {
    let mut claim = body.claim;
    claim
        .advance(body.to, body.on, body.reason)
        .map_err(refused)?;
    ClaimView::new(claim).map(Json)
}

/// A payment from the patient.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PatientPayment {
    id: String,
    amount: Money,
}

/// A claim and everything paid, taken back or refunded on it, oldest first.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AccountRequest {
    claim: Claim,
    #[serde(default)]
    remittances: Vec<Remittance>,
    #[serde(default)]
    takebacks: Vec<Takeback>,
    #[serde(default)]
    patient_payments: Vec<PatientPayment>,
    #[serde(default)]
    patient_refunds: Vec<PatientPayment>,
    #[serde(default)]
    expected: Vec<ExpectedPayment>,
}

/// Where the money on a claim stands.
#[derive(Debug, Serialize)]
pub struct AccountResponse {
    lines: Vec<LineBalance>,
    outstanding: Money,
    patient_balance: Money,
    /// The lines the payer paid too much on.
    overpaid: Vec<String>,
    denied: Vec<DeniedLine>,
    review: PaymentReview,
}

async fn account(Json(body): Json<AccountRequest>) -> Result<Json<AccountResponse>> {
    let mut account = Account::open(&body.claim);
    for remittance in &body.remittances {
        account.post(remittance).map_err(refused)?;
    }
    for takeback in &body.takebacks {
        account.post_takeback(takeback).map_err(refused)?;
    }
    for payment in &body.patient_payments {
        account
            .post_patient_payment(&payment.id, payment.amount)
            .map_err(refused)?;
    }
    for refund in &body.patient_refunds {
        account
            .post_patient_refund(&refund.id, refund.amount)
            .map_err(refused)?;
    }
    let mut denied = account.denied();
    rcm::worklist(&mut denied);
    Ok(Json(AccountResponse {
        outstanding: account.outstanding().map_err(refused)?,
        patient_balance: account.patient_balance().map_err(refused)?,
        overpaid: account.overpaid().map(|l| l.line_id.clone()).collect(),
        review: account.review(&body.expected).map_err(refused)?,
        lines: account.lines().to_vec(),
        denied,
    }))
}

/// Balances in one currency, and the day to age them on.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AgeRequest {
    receivables: Vec<Receivable>,
    currency: Currency,
    on: Date,
}

async fn age(Json(body): Json<AgeRequest>) -> Result<Json<Aging>> {
    rcm::age(&body.receivables, body.currency, body.on)
        .map(Json)
        .map_err(refused)
}

/// The counts and amounts of one period.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MeasuresRequest {
    accepted_first_time: u32,
    sent: u32,
    owed: Money,
    charged: Money,
    period_days: u32,
}

/// Two measures. `null` says there was nothing to measure, which is not zero.
#[derive(Debug, Serialize)]
pub struct MeasuresResponse {
    /// Hundredths of one per cent.
    clean_claim_rate: Option<u32>,
    /// Tenths of a day.
    days_in_receivables: Option<u64>,
}

async fn measures(Json(body): Json<MeasuresRequest>) -> Result<Json<MeasuresResponse>> {
    Ok(Json(MeasuresResponse {
        clean_claim_rate: rcm::clean_claim_rate(body.accepted_first_time, body.sent)
            .map_err(refused)?,
        days_in_receivables: rcm::days_in_receivables(body.owed, body.charged, body.period_days)
            .map_err(refused)?,
    }))
}

/// A balance to split.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanRequest {
    balance: Money,
    count: u32,
    first_due: Date,
}

async fn payment_plan(Json(body): Json<PlanRequest>) -> Result<Json<PaymentPlan>> {
    PaymentPlan::monthly(body.balance, body.count, body.first_due)
        .map(Json)
        .map_err(refused)
}
