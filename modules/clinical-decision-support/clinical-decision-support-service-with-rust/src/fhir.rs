//! The few things this service reads from FHIR R4 JSON.

use crate::refusal::Refusal;
use clinical_decision_support_engine::allergy::Coding;
use jiff::Timestamp;
use jiff::civil::Date;
use serde_json::Value;

/// The resources of one type in a searchset, or none when the value is null.
///
/// # Errors
///
/// When the value is neither null nor a Bundle: an OperationOutcome, say, means the search failed.
pub fn bundle<'a>(
    value: &'a Value,
    name: &str,
    resource_type: &str,
) -> Result<Vec<&'a Value>, Refusal> {
    if value.is_null() {
        return Ok(Vec::new());
    }
    if !is(value, "Bundle") {
        return Err(Refusal::missing_data(format!("{name} is not a Bundle")));
    }
    Ok(list(value, "entry")
        .filter_map(|e| e.get("resource"))
        .filter(|r| is(r, resource_type))
        .collect())
}

/// Whether the server held results back for another page.
#[must_use]
pub fn is_cut(value: &Value) -> bool {
    list(value, "link").any(|l| text(l, "relation") == Some("next"))
}

/// Whether a value is a resource of this type.
#[must_use]
pub fn is(value: &Value, resource_type: &str) -> bool {
    text(value, "resourceType") == Some(resource_type)
}

/// A text member.
#[must_use]
pub fn text<'a>(value: &'a Value, name: &str) -> Option<&'a str> {
    value.get(name).and_then(Value::as_str)
}

/// The items of an array member; none when it is absent.
pub fn list<'a>(value: &'a Value, name: &str) -> impl Iterator<Item = &'a Value> {
    value
        .get(name)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
}

/// The codings of a CodeableConcept that have both a system and a code.
#[must_use]
pub fn codings(concept: Option<&Value>) -> Vec<Coding> {
    let Some(concept) = concept else {
        return Vec::new();
    };
    list(concept, "coding")
        .filter_map(|c| {
            Some(Coding {
                system: text(c, "system")?.to_owned(),
                code: text(c, "code")?.to_owned(),
            })
        })
        .collect()
}

/// Words for a CodeableConcept: its text, else a display, else a code.
#[must_use]
pub fn words(concept: Option<&Value>) -> Option<&str> {
    let concept = concept?;
    text(concept, "text")
        .or_else(|| list(concept, "coding").find_map(|c| text(c, "display")))
        .or_else(|| list(concept, "coding").find_map(|c| text(c, "code")))
}

/// Whether a resource's reference (its subject or patient) is to this patient, relative or absolute, with or
/// without a version.
#[must_use]
pub fn refers_to(resource: &Value, member: &str, patient_id: &str) -> bool {
    let Some(reference) = resource.get(member).and_then(|r| text(r, "reference")) else {
        return false;
    };
    let reference = reference.split("/_history/").next().unwrap_or(reference);
    let mut parts = reference.rsplit('/');
    parts.next() == Some(patient_id) && parts.next() == Some("Patient")
}

/// When an observation was made. A date with no time, or a time with no zone, is not a time.
#[must_use]
pub fn effective(observation: &Value) -> Option<Timestamp> {
    text(observation, "effectiveDateTime")
        .or_else(|| text(observation, "effectiveInstant"))?
        .parse()
        .ok()
}

/// Completed years, and the youngest the person can be when the birth date has no month or day.
#[must_use]
pub fn youngest_age(birth_date: &str, now: Timestamp) -> Option<u16> {
    let full = match birth_date.len() {
        4 => format!("{birth_date}-12-31"),
        7 => {
            let first: Date = format!("{birth_date}-01").parse().ok()?;
            first.last_of_month().to_string()
        }
        _ => birth_date.to_owned(),
    };
    let born: Date = full.parse().ok()?;
    let today = jiff::tz::TimeZone::UTC.to_datetime(now).date();
    if born > today {
        // A year alone can end after today: the youngest is then 0, unless the whole date is in the future.
        return (birth_date.len() < 10 && today.to_string().starts_with(birth_date)).then_some(0);
    }
    let years = born.until((jiff::Unit::Year, today)).ok()?.get_years();
    u16::try_from(years).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn age(birth: &str) -> Option<u16> {
        youngest_age(birth, "2026-12-20T12:00:00Z".parse().unwrap())
    }

    #[test]
    fn age_turns_on_the_birthday_and_a_partial_date_gives_the_youngest() {
        assert_eq!(age("2010-12-20"), Some(16));
        assert_eq!(age("2010-12-21"), Some(15));
        assert_eq!(age("2010"), Some(15));
        assert_eq!(age("2010-12"), Some(15));
        assert_eq!(age("2010-11"), Some(16));
        assert_eq!(age("2026"), Some(0));
        assert_eq!(age("2027-01-01"), None);
        assert_eq!(age("unknown"), None);
    }

    #[test]
    fn a_reference_must_name_this_patient_exactly() {
        let about = |r: &str| refers_to(&json!({"subject": {"reference": r}}), "subject", "12");
        assert!(about("Patient/12"));
        assert!(about("https://ehr.example/fhir/Patient/12/_history/3"));
        assert!(!about("Patient/112"));
        assert!(!about("Group/12"));
        assert!(!refers_to(&json!({}), "subject", "12"));
    }
}
