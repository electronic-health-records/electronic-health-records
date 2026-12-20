//! Claim scrubbing: finding what a payer would refuse, before the claim is sent.
//!
//! The rules are data the caller supplies, per payer. A finding asks a person to look at the record again. It must never
//! be used to add a code that the record does not support.

use crate::{
    claim::{Claim, ClaimLine},
    code::Code,
    coverage::{Authorization, Coverage, Eligibility, IneligibleReason, MissingEvidence, Payer},
    date::Date,
    error::{Error, out_of_range},
};
use serde::{Deserialize, Serialize};

/// Two services a payer treats as one when they are done on one day.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BundledPair {
    /// The service that includes the other.
    pub comprehensive: Code,
    /// The service that is included.
    pub component: Code,
    /// Modifiers on the component that say it was separate.
    #[serde(default)]
    pub unless_modifiers: Vec<String>,
}

/// A service that needs one of several modifiers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModifierRule {
    /// The service.
    pub code: Code,
    /// Any one of these is enough.
    pub one_of: Vec<String>,
}

/// One payer's rules. The default has none, and then only the checks that need no rule are made.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Rules {
    /// Whether each line needs a diagnosis.
    pub diagnosis_required: bool,
    /// Services that need a modifier.
    pub modifiers: Vec<ModifierRule>,
    /// Services that are paid as one.
    pub bundled: Vec<BundledPair>,
    /// Services that need agreement in advance.
    pub authorization_required: Vec<Code>,
    /// Days after the service within which a claim must be sent, or `None` when the payer sets no limit.
    pub filing_limit_days: Option<u32>,
}

/// What a claim is checked against.
#[derive(Debug, Clone, Copy)]
pub struct ScrubContext<'a> {
    /// The cover the claim is made under.
    pub coverage: &'a Coverage,
    /// The payer's agreements in advance, with the units that are left on each.
    pub authorizations: &'a [Authorization],
    /// Today.
    pub on: Date,
}

/// Whether a finding stops the claim.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Severity {
    /// It stops the claim.
    Blocks,
    /// A person should look; the claim may go.
    Warns,
}

/// What was found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[non_exhaustive]
pub enum FindingKind {
    /// The claim has no lines.
    NoLines,
    /// The claim names another cover than the one given.
    OtherCoverage,
    /// The cover is another person's.
    OtherPatient,
    /// The person was not covered on the day.
    NotEligible(IneligibleReason),
    /// Whether the person was covered is not known.
    EligibilityUnknown(Vec<MissingEvidence>),
    /// The service is dated after today.
    FutureService,
    /// The payer's time limit has passed.
    FiledLate,
    /// No diagnosis, and the payer needs one.
    MissingDiagnosis,
    /// None of the modifiers the payer needs.
    MissingModifier,
    /// The service is included in the line named.
    IncludedIn(String),
    /// No agreement in advance, and the payer needs one.
    MissingAuthorization,
    /// There is an agreement, with too few units left.
    AuthorizationUsedUp,
    /// The same service, day and modifiers as the line named.
    SameAs(String),
    /// Nothing is asked for this line.
    NothingCharged,
}

impl FindingKind {
    /// Whether it stops the claim. Two like lines, or a free one, may be right.
    #[must_use]
    pub const fn severity(&self) -> Severity {
        match self {
            Self::SameAs(_) | Self::NothingCharged => Severity::Warns,
            _ => Severity::Blocks,
        }
    }
}

/// One finding, on one line or on the whole claim.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Finding {
    /// The line, or `None` for the claim.
    pub line_id: Option<String>,
    /// What was found.
    pub kind: FindingKind,
}

/// Everything found in one claim: first the claim's own findings, then each line's, in order.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScrubReport {
    /// The findings.
    pub findings: Vec<Finding>,
}

impl ScrubReport {
    /// Whether nothing blocks the claim. There may still be warnings.
    #[must_use]
    pub fn is_clean(&self) -> bool {
        self.findings
            .iter()
            .all(|finding| finding.kind.severity() == Severity::Warns)
    }
}

fn shares_any(have: &[String], wanted: &[String]) -> bool {
    have.iter().any(|modifier| wanted.contains(modifier))
}

/// The same modifiers, in any order.
fn same_modifiers(a: &[String], b: &[String]) -> bool {
    a.len() == b.len() && a.iter().all(|m| b.contains(m)) && b.iter().all(|m| a.contains(m))
}

fn whole_claim(claim: &Claim, coverage: &Coverage) -> Vec<FindingKind> {
    let mut found = Vec::new();
    if claim.lines().is_empty() {
        found.push(FindingKind::NoLines);
    }
    if claim.coverage_id() != coverage.id {
        found.push(FindingKind::OtherCoverage);
    }
    if claim.patient() != coverage.patient {
        found.push(FindingKind::OtherPatient);
    }
    found
}

/// Takes the line's units from the first agreement that has enough. One line never draws on two.
fn use_authorization(
    line: &ClaimLine,
    coverage_id: &str,
    left: &mut [(&Authorization, u32)],
) -> Option<FindingKind> {
    let mut allowed = false;
    for (authorization, units) in left.iter_mut() {
        if !authorization.allows(coverage_id, &line.code, line.date) {
            continue;
        }
        allowed = true;
        if let Some(rest) = units.checked_sub(line.quantity) {
            *units = rest;
            return None;
        }
    }
    Some(if allowed {
        FindingKind::AuthorizationUsedUp
    } else {
        FindingKind::MissingAuthorization
    })
}

/// Checks a claim against one payer's rules. It changes nothing, and gives the same report for the same input.
///
/// # Errors
/// [`Error::OutOfRange`], which no valid dates give.
pub fn scrub(
    claim: &Claim,
    rules: &Rules,
    context: &ScrubContext<'_>,
) -> Result<ScrubReport, Error> {
    let coverage = context.coverage;
    let mut findings: Vec<Finding> = whole_claim(claim, coverage)
        .into_iter()
        .map(|kind| Finding {
            line_id: None,
            kind,
        })
        .collect();
    let mut left: Vec<(&Authorization, u32)> = context
        .authorizations
        .iter()
        .map(|a| (a, a.units))
        .collect();

    for (index, line) in claim.lines().iter().enumerate() {
        let mut found = Vec::new();
        match coverage.eligibility(line.date) {
            Eligibility::Eligible => {}
            Eligibility::NotEligible(reason) => found.push(FindingKind::NotEligible(reason)),
            Eligibility::Unknown(missing) => found.push(FindingKind::EligibilityUnknown(missing)),
        }
        let age = context.on.days_since(line.date)?;
        if age < 0 {
            found.push(FindingKind::FutureService);
        }
        if rules
            .filing_limit_days
            .is_some_and(|limit| age > i64::from(limit))
        {
            found.push(FindingKind::FiledLate);
        }
        if rules.diagnosis_required && line.diagnoses.is_empty() {
            found.push(FindingKind::MissingDiagnosis);
        }
        if rules
            .modifiers
            .iter()
            .any(|rule| rule.code == line.code && !shares_any(&line.modifiers, &rule.one_of))
        {
            found.push(FindingKind::MissingModifier);
        }
        for pair in rules
            .bundled
            .iter()
            .filter(|pair| pair.component == line.code)
        {
            let whole = claim.lines().iter().find(|other| {
                other.id != line.id && other.code == pair.comprehensive && other.date == line.date
            });
            if let Some(whole) = whole
                && !shares_any(&line.modifiers, &pair.unless_modifiers)
            {
                found.push(FindingKind::IncludedIn(whole.id.clone()));
            }
        }
        if coverage.payer != Payer::SelfPay && rules.authorization_required.contains(&line.code) {
            found.extend(use_authorization(line, &coverage.id, &mut left));
        }
        let earlier = claim
            .lines()
            .get(..index)
            .ok_or_else(|| out_of_range("claim_line", "index"))?;
        if let Some(twin) = earlier.iter().find(|other| {
            other.code == line.code
                && other.date == line.date
                && same_modifiers(&other.modifiers, &line.modifiers)
        }) {
            found.push(FindingKind::SameAs(twin.id.clone()));
        }
        if line.amount.minor() == 0 {
            found.push(FindingKind::NothingCharged);
        }
        findings.extend(found.into_iter().map(|kind| Finding {
            line_id: Some(line.id.clone()),
            kind,
        }));
    }
    Ok(ScrubReport { findings })
}
