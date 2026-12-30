//! Whether the person in front of a member of staff is a patient they treat, without showing whose record it is (DR-20,
//! H-107, H-108).
//!
//! A patient who refuses that their identity is shown is found by no search, and staff may still write in their record
//! (OQ-DR14). The writer has to be sure of the patient without being shown who it is, so the patient says who they are: the
//! writer sends the family name, the given name, the birth date and a number, and the answer is `match` with the
//! record's id, or `no_match`.
//!
//! - All four must agree, on exactly one record. Nothing is scored and nothing is likely. The given name may be any of
//!   those on record, because many people use a middle name (GN-6). A record merged into another
//!   leads to the one that survives.
//! - `match` is said only to somebody who treats that patient now. No clinical entry can be written without a care
//!   relationship, so nobody loses a write by it, and somebody who guesses learns nothing.
//! - `no_match` is one answer for every other case, and never says which part differed.
//! - Both are audited: a match on the patient's record, where the patient sees it; the other with no patient and none of
//!   what was sent.
//!
//! The answer is the same whether or not the patient refuses: a caller who may see the patient finds them by a search too.

use super::common::{Access, audit_resource, purpose_of, time_now};
use crate::{
    api_error::ApiError,
    audit::Action,
    auth::{self, Agent},
    clock, links, patients_store as store,
    policy::{self, Purpose, Subject},
    pool::Pool as _,
    relationships,
};
use axa::prelude::*;
use axum::{
    Extension, Json,
    http::HeaderMap,
    response::{IntoResponse, Response},
};
use electronic_health_record_matcher::{
    Identifier, Patient,
    normalize::{fold_name, transliterate},
};
use serde::Deserialize;
use std::collections::BTreeSet;

/// Who the patient says they are.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Said {
    /// The family name.
    pub family: String,
    /// The given name: any of them, or several in their order.
    pub given: String,
    /// The birth date, `YYYY-MM-DD`.
    pub birth_date: String,
    /// The number, as `system|value`.
    pub identifier: String,
}

/// Why there was no match. For the audit trail only: the caller is never told.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Unmatched {
    /// Nobody holds the number.
    Nobody,
    /// Somebody does, and the name or the birth date is another.
    Differs,
    /// More than one record agrees.
    Several,
    /// One record agrees, and the caller does not treat that patient now.
    NotTreating,
}

impl Unmatched {
    /// The word in the audit row.
    fn code(self) -> &'static str {
        match self {
            Unmatched::Nobody => "nobody",
            Unmatched::Differs => "differs",
            Unmatched::Several => "several",
            Unmatched::NotTreating => "not_treating",
        }
    }
}

/// Whether two spellings are one name: without regard to case or to how a letter with an accent is written (`Zoë` and
/// `Zoe`, `Müller` and `Mueller`). A name with no letters is no name.
fn same_name(a: &str, b: &str) -> bool {
    let (a, b) = (fold_name(a), fold_name(b));
    !a.is_empty() && (a == b || transliterate(&a) == transliterate(&b))
}

/// Whether the given name said is one on record, or several of them in their order (GN-6). Many people use a middle name,
/// and nobody may have recorded that they do.
fn given_agrees(on_record: &[String], said: &str) -> bool {
    let on_record = fold_name(&on_record.join(" "));
    let said = fold_name(said);
    let mut left = on_record.split(' ');
    !said.is_empty() && said.split(' ').all(|s| left.any(|r| same_name(r, s)))
}

/// Whether `patient` has the birth date and one name with both the family and the given name.
fn agrees(patient: &Patient, said: &Said) -> bool {
    is_exactly(patient, &said.family, &said.given, &said.birth_date)
}

/// Whether `patient` has this whole birth date and one name with both this family and this given name, each of them whole:
/// not the start of a name, and not a year alone. A search is as exact as this before it says that it left somebody out
/// (FH-15).
pub(super) fn is_exactly(patient: &Patient, family: &str, given: &str, birth_date: &str) -> bool {
    clock::parse_day(birth_date.trim()).is_some()
        && patient.birth_date.as_deref() == Some(birth_date.trim())
        && patient.names.iter().any(|name| {
            name.family.as_deref().is_some_and(|f| same_name(f, family))
                && given_agrees(&name.given, given)
        })
}

/// The one record in `agreeing`, or why there is none. `held` is whether anybody holds the number.
fn the_one(agreeing: BTreeSet<String>, held: bool) -> Result<String, Unmatched> {
    let mut ids = agreeing.into_iter();
    match (ids.next(), ids.next()) {
        (Some(one), None) => Ok(one),
        (Some(_), Some(_)) => Err(Unmatched::Several),
        (None, _) if held => Err(Unmatched::Differs),
        (None, _) => Err(Unmatched::Nobody),
    }
}

/// `POST /api/patients/confirm`: whether what the patient says is one record that the caller treats. See the module.
///
/// # Errors
///
/// 400 for a part that is missing or cannot be read, 403 for a purpose other than treatment (said before anything is
/// looked up, as is a role that records nothing), 500 for a failed look or audit write.
async fn confirm_service(
    ctx: &AppContext,
    agent: &Agent,
    subject: &Subject,
    headers: &HeaderMap,
    said: &Said,
) -> Result<Option<String>, ApiError> {
    let pool = ctx.pool();
    let purpose = purpose_of(headers)?;
    if auth::authentication_enforced() && purpose != Purpose::Treatment {
        let detail = serde_json::json!({ "operation": "Patient/$confirm", "denied": "purpose" });
        audit_resource(&pool, agent, access(4, purpose, None), detail).await?;
        return Err(ApiError::forbidden());
    }
    let number = said
        .identifier
        .split_once('|')
        .map(|(system, value)| (system.trim(), value.trim()))
        .filter(|(system, value)| !system.is_empty() && !value.is_empty())
        .map(|(system, value)| Identifier {
            system: system.to_string(),
            value: value.to_string(),
        });
    let (Some(number), false, false, true) = (
        number,
        said.family.trim().is_empty(),
        said.given.trim().is_empty(),
        clock::parse_day(said.birth_date.trim()).is_some(),
    ) else {
        return Err(ApiError::bad_request(
            "give the family name, the given name, the birth date as YYYY-MM-DD and a number as system|value",
        ));
    };
    let held = store::holders_with_merged(&pool, &[&number])
        .await
        .map_err(|e| ApiError::from(&e))?;
    // A record merged into another stands for the one that survives, where the entries go.
    let mut agreeing = BTreeSet::new();
    for one in held.iter().filter(|s| agrees(&s.patient, said)) {
        let into = links::merged_into(&pool, &one.id)
            .await
            .map_err(|e| ApiError::from(&e))?;
        agreeing.insert(into.unwrap_or_else(|| one.id.clone()));
    }
    let found = match the_one(agreeing, !held.is_empty()) {
        Ok(one) if treats(&pool, agent, subject, purpose, &one).await? => Ok(one),
        Ok(_) => Err(Unmatched::NotTreating),
        Err(why) => Err(why),
    };
    let detail = match &found {
        Ok(_) => serde_json::json!({ "operation": "Patient/$confirm", "result": "match" }),
        Err(why) => {
            serde_json::json!({ "operation": "Patient/$confirm", "result": "no_match", "why": why.code() })
        }
    };
    let patient = found.as_deref().ok();
    audit_resource(&pool, agent, access(0, purpose, patient), detail).await?;
    Ok(found.ok())
}

/// The access of the audit row.
fn access(outcome: i16, purpose: Purpose, patient_id: Option<&str>) -> Access<'_> {
    Access {
        action: Action::Execute,
        outcome,
        purpose,
        resource: "Patient",
        patient_id,
    }
}

/// Whether the caller may record a clinical entry for this patient now: the decision that the entry itself gets.
async fn treats(
    db: &sqlx::PgPool,
    agent: &Agent,
    subject: &Subject,
    purpose: Purpose,
    patient: &str,
) -> Result<bool, ApiError> {
    if !auth::authentication_enforced() {
        return Ok(true);
    }
    let relationship = relationships::lookup(db, patient, &agent.0, time_now(), None, purpose)
        .await
        .map_err(|e| ApiError::from(&e))?;
    Ok(relationship.treating()
        && policy::evaluate(&policy::Request {
            subject: subject.clone(),
            resource: policy::Resource::Observation,
            action: policy::Action::Create,
            labels: std::collections::BTreeSet::new(),
            relationship,
            purpose,
            consent: policy::Consent::NotRecorded,
            break_glass: None,
            now: time_now(),
        })
        .allowed())
}

/// The route's answer: `{"result": "match", "id": …}` or `{"result": "no_match"}`. A match has the site's time zone too, which a
/// form needs to read a typed time in and which otherwise comes with the patient, whom the caller may not read.
pub(super) async fn confirm(
    State(ctx): State<AppContext>,
    Extension(agent): Extension<Agent>,
    Extension(subject): Extension<Subject>,
    headers: HeaderMap,
    Json(said): Json<Said>,
) -> Response {
    match confirm_service(&ctx, &agent, &subject, &headers, &said).await {
        Ok(Some(id)) => Json(serde_json::json!({
            "result": "match",
            "id": id,
            "site_time_zone": crate::site::time_zone(),
            "site_time_zone_set": crate::site::time_zone_set(),
        }))
        .into_response(),
        Ok(None) => Json(serde_json::json!({ "result": "no_match" })).into_response(),
        Err(e) => e.into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use electronic_health_record_matcher::HumanName;

    fn said(family: &str, given: &str, born: &str) -> Said {
        Said {
            family: family.into(),
            given: given.into(),
            birth_date: born.into(),
            identifier: "s|1".into(),
        }
    }

    #[test]
    fn every_part_must_agree() {
        let patient = Patient {
            names: vec![HumanName {
                family: Some("Müller".into()),
                given: vec!["Zoë".into(), "Ann".into()],
                goes_by: None,
                no_middle_name: false,
            }],
            birth_date: Some("1980-03-14".into()),
            ..Default::default()
        };
        for (family, given, born, expected) in [
            ("Müller", "Zoë", "1980-03-14", true),
            ("MUELLER", "zoe", "1980-03-14", true),
            ("Müller", "Zoë Ann", "1980-03-14", true),
            ("Müller", "Ann", "1980-03-14", true),
            ("Müller", "Anne", "1980-03-14", false),
            ("Müller", "Ann Zoë", "1980-03-14", false),
            ("Müller", "Zoë Lee", "1980-03-14", false),
            ("Miller", "Zoë", "1980-03-14", false),
            ("Müller", "Zoë", "1980-03-15", false),
            ("Müller", "Z", "1980-03-14", false),
            ("-", "Zoë", "1980-03-14", false),
            ("Müller", "-", "1980-03-14", false),
        ] {
            assert_eq!(
                agrees(&patient, &said(family, given, born)),
                expected,
                "{family} {given} {born}"
            );
        }
        assert!(!agrees(&Patient::default(), &said("-", "-", "")));
    }

    /// GN-6: a person says the name they use, and nobody may have recorded which one that is.
    #[test]
    fn any_given_name_on_record_agrees_and_several_in_their_order() {
        let mut patient = Patient {
            names: vec![HumanName {
                family: Some("Smith".into()),
                given: vec!["James".into(), "Mary Ann".into(), "René".into()],
                goes_by: None,
                no_middle_name: false,
            }],
            birth_date: Some("1980-03-14".into()),
            ..Default::default()
        };
        for goes_by in [None, Some("René".to_string())] {
            patient.names[0].goes_by = goes_by;
            for (given, expected) in [
                ("James", true),
                ("rene", true),
                ("Mary Ann", true),
                // One word of a name of two: a feed kept several middle names as one until 2026-12-25.
                ("Ann", true),
                ("James René", true),
                ("James Mary Ann René", true),
                // Another order, a name said twice, one that is not on record, an initial.
                ("René James", false),
                ("James James", false),
                ("James Robert", false),
                ("R", false),
                ("Smith", false),
            ] {
                assert_eq!(
                    agrees(&patient, &said("Smith", given, "1980-03-14")),
                    expected,
                    "{given}"
                );
            }
        }
    }

    #[test]
    fn exactly_one_record_is_a_match() {
        let ids = |ids: &[&str]| {
            ids.iter()
                .map(|i| (*i).to_string())
                .collect::<BTreeSet<_>>()
        };
        assert_eq!(the_one(ids(&["a"]), true), Ok("a".to_string()));
        assert_eq!(the_one(ids(&["a", "b"]), true), Err(Unmatched::Several));
        assert_eq!(the_one(ids(&[]), true), Err(Unmatched::Differs));
        assert_eq!(the_one(ids(&[]), false), Err(Unmatched::Nobody));
    }
}
