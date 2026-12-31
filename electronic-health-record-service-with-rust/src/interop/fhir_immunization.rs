//! The service's vaccinations as FHIR R4 `Immunization` (crate `fhir`, R4 model), one direction only (RC-5).
//!
//! A dose given is `completed`, one not given `not-done` with its reason, one entered in error `entered-in-error`. That
//! somebody established that there was none before is no immunization, and is not returned. The vaccine goes out as its words:
//! no code system's licence has been checked. What it is against goes out as a note, because R4 carries it only beside a dose
//! number, which is not recorded. `primarySource` is true only for what the person who gave it wrote here. Where a person
//! stands in a schedule is not returned: it is worked out, not recorded.

use crate::entries_store::Stored;
use crate::vaccination::{Evidence, Outcome, Status, VaccinationRecord};
use fhir::r4::resources::Resource;
use fhir::r4::validate::Validate;
use serde_json::{Value, json};

/// The status, or `None` for an entry that is no immunization.
fn status(r: &VaccinationRecord) -> Option<&'static str> {
    match (r.outcome, r.status) {
        (Outcome::NoneBefore, _) => None,
        (_, Status::EnteredInError) => Some("entered-in-error"),
        (Outcome::Given, Status::Recorded) => Some("completed"),
        (Outcome::NotGiven, Status::Recorded) => Some("not-done"),
    }
}

fn note(r: &VaccinationRecord) -> String {
    let against: Vec<&str> = r.against.iter().map(|d| d.as_str()).collect();
    let mut note = format!("Against: {}", against.join(", "));
    match r.evidence {
        Evidence::GivenHere => {}
        Evidence::SeenInARecord => note.push_str("; copied from a record made elsewhere"),
        Evidence::Reported => note.push_str("; reported, and no record was seen"),
    }
    if let Some(why) = &r.batch_not_recorded_because {
        note.push_str(&format!("; batch not recorded: {why}"));
    }
    if r.expired_when_given() == Some(true) {
        note.push_str("; the vial had expired on the day it was given");
    }
    // The recorded words always go too: `doseQuantity` is a reading of them, and only of the plain ones.
    if let Some(dose) = &r.dose {
        note.push_str(&format!("; dose: {dose}"));
    }
    note
}

/// One vaccination as an `Immunization`, checked against the FHIR model; `None` for an entry that is no immunization.
///
/// # Errors
///
/// When the FHIR model refuses the result.
pub fn to_fhir(stored: &Stored<VaccinationRecord>, patient: &str) -> Result<Option<Value>, String> {
    let r = &stored.record;
    let Some(status) = status(r) else {
        return Ok(None);
    };
    let mut out = json!({
        "resourceType": "Immunization",
        "id": stored.id,
        "meta": { "versionId": stored.version.to_string() },
        "status": status,
        "vaccineCode": { "text": r.vaccine },
        "patient": { "reference": format!("Patient/{patient}") },
        "recorded": stored.recorded_at,
        "primarySource": r.evidence == Evidence::GivenHere,
        "note": [{ "text": note(r) }],
    });
    match (&r.on, &r.on_not_known_because) {
        (Some(day), _) => crate::json::set(&mut out, "occurrenceDateTime", json!(day)),
        (None, why) => crate::json::set(
            &mut out,
            "occurrenceString",
            json!(format!(
                "day not known: {}",
                why.as_deref().unwrap_or("no reason recorded")
            )),
        ),
    }
    if let Some(because) = &r.because {
        crate::json::set(&mut out, "statusReason", json!({ "text": because }));
    }
    if let Some(batch) = &r.batch {
        crate::json::set(&mut out, "lotNumber", json!(batch));
    }
    if let Some(expires) = &r.expires {
        crate::json::set(&mut out, "expirationDate", json!(expires));
    }
    if let Some(site) = &r.site {
        crate::json::set(&mut out, "site", json!({ "text": site }));
    }
    if let Some(route) = &r.route {
        crate::json::set(&mut out, "route", json!({ "text": route }));
    }
    if let Some(dose) = &r.dose
        && let Some((amount, unit)) = crate::decimal::parse_quantity_text(dose)
    {
        let num = amount
            .to_json_number()
            .ok_or_else(|| format!("unreadable dose {amount}"))?;
        let mut qty = json!({ "value": Value::Number(num) });
        if let Some(unit) = unit {
            crate::json::set(&mut qty, "unit", json!(unit));
        }
        crate::json::set(&mut out, "doseQuantity", qty);
    }
    let resource: Resource = serde_json::from_value(out.clone()).map_err(|e| e.to_string())?;
    let issues = resource.validate();
    if issues.is_empty() {
        Ok(Some(out))
    } else {
        Err(format!("the FHIR model rejects the result: {issues:?}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stored(record: Value) -> Stored<VaccinationRecord> {
        Stored {
            id: "55555555-5555-4555-8555-555555555555".into(),
            patient_id: "p".into(),
            version: 2,
            author: "a".into(),
            recorded_at: "2026-12-24T09:00:00.000000Z".into(),
            reason: None,
            labels: Vec::new(),
            record: serde_json::from_value(record).unwrap(),
        }
    }

    fn dose() -> Value {
        json!({ "outcome": "given", "vaccine": "a polio vaccine", "against": ["polio", "tetanus"], "on": "2026-02-01",
            "evidence": "given-here", "batch": "AB12", "expires": "2026-01", "site": "left thigh",
            "route": "into the muscle", "status": "recorded" })
    }

    #[test]
    fn a_dose_given_is_completed_with_its_batch_and_what_it_is_against() {
        let j = to_fhir(&stored(dose()), "P1").unwrap().unwrap();
        assert_eq!(j["status"], "completed");
        assert_eq!(j["vaccineCode"]["text"], "a polio vaccine");
        assert_eq!(j["patient"]["reference"], "Patient/P1");
        assert_eq!(j["occurrenceDateTime"], "2026-02-01");
        assert_eq!(
            (&j["lotNumber"], &j["primarySource"]),
            (&json!("AB12"), &json!(true))
        );
        let note = j["note"][0]["text"].as_str().unwrap();
        assert!(note.starts_with("Against: polio, tetanus"), "{note}");
        assert!(note.contains("had expired"), "{note}");
    }

    #[test]
    fn not_given_is_not_done_in_error_says_so_and_none_before_is_no_immunization() {
        let refused = json!({ "outcome": "not-given", "vaccine": "v", "against": ["polio"], "on": "2026-02-01",
            "evidence": "given-here", "because": "a fever", "status": "recorded" });
        let j = to_fhir(&stored(refused), "P1").unwrap().unwrap();
        assert_eq!(
            (&j["status"], &j["statusReason"]["text"]),
            (&json!("not-done"), &json!("a fever"))
        );
        let mut wrong = dose();
        wrong["status"] = json!("entered-in-error");
        assert_eq!(
            to_fhir(&stored(wrong), "P1").unwrap().unwrap()["status"],
            "entered-in-error"
        );
        let none = json!({ "outcome": "none-before", "on": "2026-02-01", "evidence": "reported", "because": "asked",
            "status": "recorded" });
        assert_eq!(to_fhir(&stored(none), "P1").unwrap(), None);
    }

    #[test]
    fn a_dose_only_reported_with_no_day_says_both() {
        let told = json!({ "outcome": "given", "vaccine": "v", "against": ["not-known"], "evidence": "reported",
            "on_not_known_because": "the card is lost", "status": "recorded" });
        let j = to_fhir(&stored(told), "P1").unwrap().unwrap();
        assert_eq!(j["occurrenceString"], "day not known: the card is lost");
        assert_eq!(j["primarySource"], false);
        assert!(
            j["note"][0]["text"]
                .as_str()
                .unwrap()
                .contains("no record was seen")
        );
    }

    #[test]
    fn a_dose_of_0_50_keeps_its_trailing_zero_in_fhir_r4_and_prose_goes_to_note() {
        let mut with_unit = dose();
        with_unit["dose"] = json!("0.50 mL");
        let j = to_fhir(&stored(with_unit), "P1").unwrap().unwrap();
        let text = serde_json::to_string(&j).unwrap();
        assert!(text.contains("\"value\":0.50"), "{text}");
        assert_eq!(j["doseQuantity"]["unit"], "mL");

        let mut bare = dose();
        bare["dose"] = json!("0.50");
        let j_bare = to_fhir(&stored(bare), "P1").unwrap().unwrap();
        let text_bare = serde_json::to_string(&j_bare).unwrap();
        assert!(text_bare.contains("\"value\":0.50"), "{text_bare}");
        assert!(j_bare["doseQuantity"].get("unit").is_none());

        let mut prose = dose();
        prose["dose"] = json!("half a vial");
        let j_prose = to_fhir(&stored(prose), "P1").unwrap().unwrap();
        assert!(j_prose.get("doseQuantity").is_none());
        assert!(
            j_prose["note"][0]["text"]
                .as_str()
                .unwrap()
                .contains("dose: half a vial")
        );
    }

    #[test]
    fn a_dose_that_is_not_one_amount_and_unit_gives_no_quantity_and_the_note_always_keeps_the_words()
     {
        for text in [
            "1 000 IU",
            "0.5 - 1.0 mL",
            "1 of 2",
            "1 / 2 vial",
            "0.50 mL",
        ] {
            let mut row = dose();
            row["dose"] = json!(text);
            let j = to_fhir(&stored(row), "P1").unwrap().unwrap();
            assert_eq!(
                j.get("doseQuantity").is_some(),
                text == "0.50 mL",
                "{text}: {j}"
            );
            let note = j["note"][0]["text"].as_str().unwrap();
            assert!(note.contains(&format!("dose: {text}")), "{text}: {note}");
        }
    }
}
