//! The decision support services offered as CDS Hooks.

use crate::cards::{Card, Response, escape};
use crate::fhir::{bundle, codings, is, is_cut, list, refers_to, text, words, youngest_age};
use crate::hooks::{Request, ServiceInfo};
use crate::refusal::Refusal;
use crate::vitals::{PregnancyUnknown, Scored, assess, standing_codes, vital_codes};
use clinical_decision_support_engine::news2::{self, Risk};
use clinical_decision_support_engine::{Indicator, allergy};
use jiff::Timestamp;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fmt::Write as _;

/// Identifier of the NEWS2 service.
pub const NEWS2: &str = "news2-patient-view";
/// Identifier of the allergy service.
pub const ALLERGY: &str = "allergy-same-code-order-sign";

/// The discovery document's entries.
#[must_use]
pub fn all() -> Vec<ServiceInfo> {
    vec![
        ServiceInfo {
            hook: "patient-view",
            title: "NEWS2 (not for clinical use)",
            description: "Scores the newest set of vital signs with the National Early Warning Score 2 and explains \
                each parameter. An incomplete set gives no score.",
            id: NEWS2,
            prefetch: BTreeMap::from([
                ("patient", "Patient/{{context.patientId}}".to_owned()),
                (
                    "observations",
                    format!(
                        "Observation?patient={{{{context.patientId}}}}&code={}&_sort=-date&_count=100",
                        vital_codes()
                    ),
                ),
                (
                    "standing",
                    format!(
                        "Observation?patient={{{{context.patientId}}}}&code={}&_sort=-date&_count=100",
                        standing_codes()
                    ),
                ),
            ]),
            usage_requirements: "Needs all three prefetch results. No card means that no vital sign was supplied, not \
                that the patient is well.",
        },
        ServiceInfo {
            hook: "order-sign",
            title: "Order has the same code as a recorded allergy (not for clinical use)",
            description: "Warns when a draft medication order carries exactly the same code as a recorded allergy. \
                It knows nothing of ingredients, classes or cross-sensitivity.",
            id: ALLERGY,
            prefetch: BTreeMap::from([(
                "allergies",
                "AllergyIntolerance?patient={{context.patientId}}&_count=500".to_owned(),
            )]),
            usage_requirements: "Needs the prefetch result. No card does not mean that an order is safe.",
        },
    ]
}

/// Run a service.
///
/// # Errors
///
/// When there is no such service, the request is wrong, the data was not supplied, or it is about another patient.
pub fn call(id: &str, request: &Request, now: Timestamp) -> Result<Response, Refusal> {
    let service = all()
        .into_iter()
        .find(|s| s.id == id)
        .ok_or_else(|| Refusal::not_found("there is no decision support service with this id"))?;
    if request.hook != service.hook {
        return Err(Refusal::bad_request(format!(
            "this service answers the hook {}",
            service.hook
        )));
    }
    request.context_text("userId")?;
    let patient = request.context_text("patientId")?;
    let cards = if id == NEWS2 {
        news2(request, patient, now)?
    } else {
        same_code(request, patient)?
    };
    Ok(Response { cards })
}

fn news2(request: &Request, patient_id: &str, now: Timestamp) -> Result<Vec<Card>, Refusal> {
    let patient = request.prefetched("patient")?;
    if !is(patient, "Patient") {
        return Err(Refusal::missing_data("prefetch.patient is not a Patient"));
    }
    if text(patient, "id") != Some(patient_id) {
        return Err(Refusal::other_patient("prefetch.patient"));
    }
    let supplied = request.prefetched("observations")?;
    let mut observations = bundle(supplied, "prefetch.observations", "Observation")?;
    // Without this the scale would be taken for 1 and nobody for pregnant, so its absence is refused (AD-5).
    let supplied_standing = request.prefetched("standing")?;
    let standing = bundle(supplied_standing, "prefetch.standing", "Observation")?;
    let none = observations.is_empty();
    observations.extend(standing);
    if !observations
        .iter()
        .all(|o| refers_to(o, "subject", patient_id))
    {
        return Err(Refusal::other_patient("an observation"));
    }
    if none {
        return Ok(Vec::new());
    }
    let age = text(patient, "birthDate").and_then(|b| youngest_age(b, now));
    let mut scored = assess(&observations, age, is_cut(supplied_standing), now);
    if scored.news2.not_applicable.is_none() {
        if is_cut(supplied) {
            scored
                .news2
                .cautions
                .push("The record has more observations than were supplied.".into());
        }
        if is_cut(supplied_standing) {
            scored.news2.cautions.push(
                "The record has more entries for SpO2 scale and pregnancy than were supplied."
                    .into(),
            );
        }
    }
    Ok(vec![news2_card(&scored)])
}

/// How loud each risk is. An engineer's choice, not reviewed by a clinician (hazard H-003).
fn loudness(risk: Option<Risk>) -> Indicator {
    match risk {
        Some(Risk::High) => Indicator::Critical,
        Some(Risk::Medium | Risk::LowMedium) => Indicator::Warning,
        Some(Risk::Low) | None => Indicator::Info,
    }
}

/// The risk and the response as chart 2 words them.
fn chart_2(risk: Risk) -> (&'static str, &'static str) {
    match risk {
        Risk::Low => ("low", "Ward-based response"),
        Risk::LowMedium => ("low–medium", "Urgent ward-based response"),
        Risk::Medium => ("medium", "Key threshold for urgent response"),
        Risk::High => ("high", "Urgent or emergency response"),
    }
}

fn news2_card(scored: &Scored) -> Card {
    let r = &scored.news2;
    let source = news2::source();
    if let Some(why) = &r.not_applicable {
        return Card::new(
            Indicator::Info,
            &format!("NEWS2 was not calculated. {why}"),
            why,
            &source,
        );
    }
    let count = r.parameters.iter().filter(|p| p.score.is_some()).count();
    let mut detail = String::new();
    let summary = match (r.total, r.risk) {
        (Some(total), Some(risk)) => {
            let (name, response) = chart_2(risk);
            detail.push_str(&format!("Chart 2 response: {response}.\n\n"));
            format!("NEWS2 is {total}: {name} clinical risk")
        }
        _ => {
            let pregnancy = || "pregnancy not known".to_owned();
            let (why, known) = match scored.pregnancy_unknown {
                Some(PregnancyUnknown::Unsupplied) => (
                    "not all records were supplied, and one may say that the person is pregnant",
                    pregnancy(),
                ),
                Some(PregnancyUnknown::Unreadable) => (
                    "a pregnancy record cannot be read (no usable time, two answers at once, or not a yes or no)",
                    pregnancy(),
                ),
                None => ("not every parameter could be used", format!("{count} of 7")),
            };
            detail.push_str(&format!("There is no score, because {why}.\n\n"));
            match (r.at_least, r.risk_at_least) {
                (Some(floor), Some(risk)) if risk > Risk::Low => {
                    format!(
                        "NEWS2 is incomplete ({known}) but at least {floor}: {} risk or more",
                        chart_2(risk).0
                    )
                }
                _ if scored.pregnancy_unknown.is_some() => {
                    format!("NEWS2 is incomplete ({known}), so there is no score")
                }
                _ => format!(
                    "NEWS2 is incomplete: {count} of 7 parameters could be used, so there is no score"
                ),
            }
        }
    };
    if let Some(taken) = scored.taken {
        detail.push_str(&format!("Newest reading: {taken} (UTC).\n\n"));
    }
    detail.push_str("| Parameter | Score | Note |\n|---|---|---|\n");
    for p in &r.parameters {
        let value = p
            .score
            .map_or_else(|| "not scored".to_owned(), |s| s.to_string());
        // Writing to a String cannot fail.
        let _ = writeln!(
            detail,
            "| {} | {value} | {} |",
            p.parameter,
            p.note.as_deref().unwrap_or("")
        );
    }
    for caution in &r.cautions {
        let _ = write!(detail, "\n- {caution}");
    }
    Card::new(loudness(r.risk_at_least), &summary, &detail, &source)
}

/// True when one of the codes of this member is one of these.
fn has(a: &Value, member: &str, codes: &[&str]) -> bool {
    codings(a.get(member))
        .iter()
        .any(|c| codes.contains(&c.code.as_str()))
}

/// An allergy that still stands: not refuted, not entered in error, not inactive or resolved.
fn stands(a: &Value) -> bool {
    !has(a, "verificationStatus", &["refuted", "entered-in-error"])
        && !has(a, "clinicalStatus", &["inactive", "resolved"])
}

/// The codes of a concept that name a substance: not a blank one, nor one that says "unknown".
fn comparable(concept: Option<&Value>) -> Vec<allergy::Coding> {
    let mut codes = codings(concept);
    codes.retain(allergy::Coding::is_comparable);
    codes
}

fn same_code(request: &Request, patient_id: &str) -> Result<Vec<Card>, Refusal> {
    let drafts = request
        .context
        .get("draftOrders")
        .filter(|d| is(d, "Bundle"))
        .ok_or_else(|| {
            Refusal::bad_request("context.draftOrders is required and must be a Bundle")
        })?;
    let orders = bundle(drafts, "context.draftOrders", "MedicationRequest")?;
    let supplied = request.prefetched("allergies")?;
    if is_cut(supplied) {
        return Err(Refusal::missing_data(
            "prefetch.allergies is only part of the list",
        ));
    }
    let recorded = bundle(supplied, "prefetch.allergies", "AllergyIntolerance")?;
    if !orders.iter().all(|o| refers_to(o, "subject", patient_id)) {
        return Err(Refusal::other_patient("a draft order"));
    }
    if !recorded.iter().all(|a| refers_to(a, "patient", patient_id)) {
        return Err(Refusal::other_patient("an allergy"));
    }
    if orders.is_empty() {
        return Ok(Vec::new());
    }
    let source = allergy::source();
    let allergies: Vec<_> = recorded
        .iter()
        .filter(|a| stands(a))
        .map(|a| {
            // A drug is often named only as what the reaction was to.
            let substances = list(a, "reaction")
                .flat_map(|r| list(r, "substance"))
                .chain(list(a, "reaction").filter_map(|r| r.get("substance")));
            let mut codes = comparable(a.get("code"));
            codes.extend(substances.flat_map(|s| comparable(Some(s))));
            codes
        })
        .collect();
    // An entry made in error, on the wrong patient say, establishes nothing. One that was refuted or has resolved does: somebody asked.
    if recorded
        .iter()
        .all(|a| has(a, "verificationStatus", &["entered-in-error"]))
    {
        let detail = if recorded.is_empty() {
            "Nobody has recorded an allergy, or that there is none. Ask before signing."
        } else {
            "The only entries were made in error, so nobody has recorded an allergy, or that there is none. Ask before signing."
        };
        return Ok(vec![Card::new(
            Indicator::Warning,
            "No allergy status is recorded for this patient",
            detail,
            &source,
        )]);
    }
    let mut cards = Vec::new();
    for order in &orders {
        let concept = order.get("medicationCodeableConcept");
        let name = words(concept).unwrap_or("an order with no name");
        let codes = comparable(concept);
        if codes.is_empty() {
            let detail = format!(
                "{} has no code, so it was not compared with the recorded allergies.",
                escape(name)
            );
            cards.push(Card::new(
                Indicator::Info,
                &format!("Not checked against allergies: {name}"),
                &detail,
                &source,
            ));
        } else if let allergy::Outcome::SameCode { coding } = allergy::check(&codes, &allergies) {
            let detail = format!(
                "The order {} has the same code as a recorded allergy: {} in {}.",
                escape(name),
                escape(&coding.code),
                escape(&coding.system)
            );
            let summary = format!("Recorded allergy to what is being ordered: {name}");
            cards.push(Card::new(Indicator::Critical, &summary, &detail, &source));
        }
    }
    let uncoded = allergies.iter().filter(|a| a.is_empty()).count();
    if uncoded > 0 {
        let summary =
            format!("Recorded allergies with no code, not compared with the order: {uncoded}");
        let detail = "Read the allergy list: an allergy written as text cannot be compared.";
        cards.push(Card::new(Indicator::Info, &summary, detail, &source));
    }
    Ok(cards)
}
