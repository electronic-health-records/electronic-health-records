//! FHIR R4 `Patient` <-> the service's identity record (crate `fhir`, R4 model).
//!
//! The identity record is deliberately thin (names, birth date, sex, identifiers, postcode,
//! contact points), so the mapping is lossy in one direction. Writing FHIR from a stored record
//! loses nothing; reading FHIR into one **drops** whatever the record has no place for (marital
//! status, photo, extensions, a full address line...). [`FromFhir::dropped`] names every top-level
//! element that was dropped, so a caller can refuse or log instead of silently discarding.

use crate::death::Answer;
use crate::patients_store::Stored;
use electronic_health_record_matcher::{
    Address, AdministrativeSex, BirthKind, HumanName, Identifier, MultipleBirth, Patient, Telecom,
};
use fhir::r4::resources::Resource;
use fhir::r4::validate::Validate;
use serde_json::{Value, json};

/// The elements of a FHIR `Patient` that map to the identity record. Everything else is dropped.
const MAPPED: &[&str] = &[
    "resourceType",
    "id",
    "meta",
    "identifier",
    "name",
    "gender",
    "birthDate",
    "address",
    "telecom",
    "multipleBirthBoolean",
    "_multipleBirthBoolean",
    "multipleBirthInteger",
    "_multipleBirthInteger",
];

/// HL7's own extension on `Patient.multipleBirth[x]`: how many babies there were, "the 4 in '3 of 4'".
pub const MULTIPLE_BIRTH_TOTAL: &str =
    "http://hl7.org/fhir/StructureDefinition/patient-multipleBirthTotal";

/// HL7's own extension on a part of a name: what kind of part it is.
pub const NAME_PART_QUALIFIER: &str =
    "http://hl7.org/fhir/StructureDefinition/iso21090-EN-qualifier";
/// Its code for "which of the various name parts is used when interacting with the person" ("Call me").
const CALL_ME: &str = "CL";

/// `_given` for a name whose holder goes by one of the given names (GN-1): FHIR's list beside `given`, with nothing at
/// each place but that one's.
fn called_marks(name: &HumanName) -> Option<Value> {
    let called = name.goes_by.as_ref()?;
    let at = name.given.iter().position(|g| g == called)?;
    let mark = json!({ "extension": [{ "url": NAME_PART_QUALIFIER, "valueCode": CALL_ME }] });
    Some(
        (0..name.given.len())
            .map(|i| if i == at { mark.clone() } else { Value::Null })
            .collect(),
    )
}

/// The given names of a FHIR name, and those of them marked as the one the person is called by.
fn read_given(name: &Value) -> (Vec<String>, Vec<String>) {
    let list = |key: &str| {
        name.get(key)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
    };
    let marks = list("_given").chain(std::iter::repeat(&Value::Null));
    let mut given = Vec::new();
    let mut called = Vec::new();
    for (value, beside) in list("given").zip(marks) {
        let Some(text) = value.as_str() else { continue };
        let is_called = beside
            .get("extension")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .any(|e| {
                e.get("url").and_then(Value::as_str) == Some(NAME_PART_QUALIFIER)
                    && e.get("valueCode").and_then(Value::as_str) == Some(CALL_ME)
            });
        if is_called {
            called.push(text.to_string());
        }
        given.push(text.to_string());
    }
    (given, called)
}

/// Put a multiple birth into a FHIR `Patient`: the order as the integer, or else yes or no as the boolean, with the number of
/// babies, where it is known, in [`MULTIPLE_BIRTH_TOTAL`] beside it.
fn write_multiple_birth(map: &mut serde_json::Map<String, Value>, birth: MultipleBirth) {
    let several = birth.kind != BirthKind::Single;
    let element = match birth.order {
        Some(order) => {
            map.insert("multipleBirthInteger".into(), json!(order));
            "_multipleBirthInteger"
        }
        None => {
            map.insert("multipleBirthBoolean".into(), json!(several));
            "_multipleBirthBoolean"
        }
    };
    if let (true, Some(total)) = (several, birth.kind.count()) {
        map.insert(
            element.into(),
            json!({ "extension": [{ "url": MULTIPLE_BIRTH_TOTAL, "valuePositiveInt": total }] }),
        );
    }
}

/// A multiple birth as a FHIR `Patient` gives it, and whether a number of babies had no place in the record (more than nine).
///
/// # Errors
///
/// The reason, when the parts contradict each other or the order is not a number that an order can be.
fn read_multiple_birth(raw: &Value) -> Result<(Option<MultipleBirth>, bool), String> {
    let total = ["_multipleBirthInteger", "_multipleBirthBoolean"]
        .iter()
        .filter_map(|e| raw.get(*e)?.get("extension")?.as_array())
        .flatten()
        .find(|e| e.get("url").and_then(Value::as_str) == Some(MULTIPLE_BIRTH_TOTAL))
        .and_then(|e| e.get("valuePositiveInt")?.as_u64());
    let kind = match total {
        None => None,
        Some(n) => Some(
            u32::try_from(n)
                .ok()
                .and_then(BirthKind::of)
                .ok_or("the total of a multiple birth is not a number of babies")?,
        ),
    };
    let lost = kind == Some(BirthKind::Multiple);
    if let Some(order) = raw.get("multipleBirthInteger") {
        let order = order
            .as_u64()
            .and_then(|n| u8::try_from(n).ok())
            .filter(|n| *n > 0)
            .ok_or("multipleBirthInteger is not a birth order")?;
        let kind = kind.unwrap_or(BirthKind::Multiple);
        // The first of one is a single birth, and has no order.
        let order = (kind != BirthKind::Single || order > 1).then_some(order);
        return Ok((Some(MultipleBirth { kind, order }), lost));
    }
    let kind = match (
        raw.get("multipleBirthBoolean").and_then(Value::as_bool),
        kind,
    ) {
        (None, _) => return Ok((None, false)),
        (Some(false), None | Some(BirthKind::Single)) => BirthKind::Single,
        (Some(true), None) => BirthKind::Multiple,
        (Some(true), Some(kind)) if kind != BirthKind::Single => kind,
        _ => return Err("multipleBirthBoolean and its total contradict each other".into()),
    };
    Ok((Some(MultipleBirth { kind, order: None }), lost))
}

/// A FHIR patient read into the identity record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FromFhir {
    /// The identity record. Its `id` is never taken from the FHIR resource: the server assigns it.
    pub patient: Patient,
    /// Top-level FHIR elements that had no place in the record and were dropped.
    pub dropped: Vec<String>,
}

/// A FHIR resource that could not be read as a patient.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unreadable(pub Vec<String>);

/// The `meta.tag` system that marks a drill or test record.
pub const DRILL_TAG_SYSTEM: &str = "urn:ehr:record-kind";

/// The `meta.tag` code, in [`DRILL_TAG_SYSTEM`], that marks a temporary identity (TT-1). Read as well
/// as written, so a read, change and write through FHIR keeps it.
pub const TEMPORARY_IDENTITY_TAG: &str = "temporary-identity";
/// The tag on a patient with a report of death that no person has confirmed.
pub const DEATH_REPORTED_TAG: &str = "death-reported";

/// What `Patient.deceased[x]` holds for an answer: `(element, value)`, or `None`. Only a death a person
/// has confirmed is sent here, because any other system takes `deceased[x]` as a fact. A date goes in
/// `deceasedDateTime`; with no date, or dates that disagree, `deceasedBoolean` says only that the person
/// has died (never both, as FHIR requires). An unconfirmed report is a tag: see [`with_death`].
#[must_use]
pub fn deceased_element(answer: &Answer) -> Option<(&'static str, Value)> {
    match answer {
        Answer::Asserted {
            confirmed: true,
            occurred: Some(at),
            dates_differ: false,
            ..
        } => Some(("deceasedDateTime", json!(at))),
        Answer::Asserted {
            confirmed: true, ..
        } => Some(("deceasedBoolean", json!(true))),
        _ => None,
    }
}

/// Add a patient's death answer to their FHIR JSON: `deceased[x]` for a confirmed death, a `meta.tag`
/// for a report that holds contact and is not confirmed, and nothing when no assertion stands, as an
/// absent `deceased[x]` says nothing either way. The result is checked against the typed R4 model.
///
/// # Errors
///
/// A message when the typed model refuses the result.
pub fn with_death(mut patient: Value, answer: &Answer) -> Result<Value, String> {
    if let Some((element, value)) = deceased_element(answer) {
        crate::json::set(&mut patient, element, value);
    } else if answer.holds_contact() {
        let tag = json!({
            "system": DRILL_TAG_SYSTEM,
            "code": DEATH_REPORTED_TAG,
            "display": "DEATH REPORTED - NOT CONFIRMED - HOLD CONTACT",
        });
        match patient
            .get_mut("meta")
            .and_then(|meta| meta.get_mut("tag"))
            .and_then(Value::as_array_mut)
        {
            Some(tags) => tags.push(tag),
            None => crate::json::set_at(&mut patient, &["meta", "tag"], json!([tag])),
        }
    }
    serde_json::from_value::<Resource>(patient.clone()).map_err(|e| e.to_string())?;
    Ok(patient)
}

/// The stored record as a FHIR R4 `Patient` (a `Resource::Patient`, so it serializes with its
/// `resourceType`), with `meta.versionId` set to the record version. The
/// result is parsed through the typed R4 model, so it is known to be shaped as R4 requires.
///
/// # Errors
///
/// A message when the typed model refuses the result (a bug here, or a value the model rejects).
pub fn to_fhir(stored: &Stored) -> Result<Resource, String> {
    let p = &stored.patient;
    let mut out = json!({
        "resourceType": "Patient",
        "id": stored.id,
        "meta": { "versionId": stored.version.to_string() },
    });
    let mut tags = Vec::new();
    if stored.drill {
        // A drill or test record says so in the resource itself (EC-10).
        tags.push(json!({
            "system": DRILL_TAG_SYSTEM,
            "code": "drill",
            "display": "DRILL - NOT A REAL PATIENT",
        }));
    }
    if p.temporary_identity {
        // So does a temporary identity, for any reader that is not the banner (TT-1).
        tags.push(json!({
            "system": DRILL_TAG_SYSTEM,
            "code": TEMPORARY_IDENTITY_TAG,
            "display": "TEMPORARY IDENTITY - NAME AND BIRTH DATE ARE NOT CONFIRMED",
        }));
    }
    if !tags.is_empty() {
        crate::json::set_at(&mut out, &["meta", "tag"], Value::Array(tags));
    }
    let map = out.as_object_mut().ok_or("not an object")?;
    if !p.identifiers.is_empty() {
        map.insert(
            "identifier".into(),
            p.identifiers
                .iter()
                .map(|i| json!({ "system": as_uri(&i.system), "value": i.value }))
                .collect(),
        );
    }
    if !p.names.is_empty() {
        map.insert(
            "name".into(),
            p.names
                .iter()
                .map(|n| {
                    let mut name = serde_json::Map::new();
                    if let Some(f) = &n.family {
                        name.insert("family".into(), json!(f));
                    }
                    if !n.given.is_empty() {
                        name.insert("given".into(), json!(n.given));
                    }
                    if let Some(marks) = called_marks(n) {
                        name.insert("_given".into(), marks);
                    }
                    Value::Object(name)
                })
                .collect(),
        );
    }
    if let Some(sex) = p.sex {
        map.insert(
            "gender".into(),
            serde_json::to_value(sex).map_err(|e| e.to_string())?,
        );
    }
    if let Some(d) = &p.birth_date {
        map.insert("birthDate".into(), json!(d));
    }
    if let Some(birth) = p.multiple_birth {
        write_multiple_birth(map, birth);
    }
    if !p.addresses.is_empty() {
        map.insert(
            "address".into(),
            p.addresses
                .iter()
                .map(|a| match &a.postal_code {
                    Some(code) => json!({ "postalCode": code }),
                    None => json!({}),
                })
                .collect(),
        );
    }
    if !p.telecom.is_empty() {
        map.insert(
            "telecom".into(),
            p.telecom
                .iter()
                .map(|t| json!({ "system": contact_system(&t.system), "value": t.value }))
                .collect(),
        );
    }
    let resource: Resource = serde_json::from_value(out).map_err(|e| e.to_string())?;
    let issues = resource.validate();
    if issues.is_empty() {
        Ok(resource)
    } else {
        Err(format!("the FHIR model rejects the result: {issues:?}"))
    }
}

/// A stored identifier system as a FHIR `uri`, which may hold no space: the JSON route does not require one.
fn as_uri(system: &str) -> String {
    system.split_whitespace().collect::<Vec<_>>().join("%20")
}

/// A stored contact system as one of FHIR's `ContactPoint.system` codes. The JSON route accepts any word, and an
/// unknown one is `other`: refusing to write it would stop the whole record, and any bundle holding it, being read.
fn contact_system(system: &str) -> &'static str {
    ["phone", "fax", "email", "pager", "url", "sms"]
        .into_iter()
        .find(|code| system.eq_ignore_ascii_case(code))
        .unwrap_or("other")
}

/// How deeply a resource's objects and arrays may nest. A `Patient` needs fewer than ten. Each level of the typed model
/// takes stack, and a few dozen resources contained in one another took a whole worker's and ended the process (EH-23).
pub const MAX_JSON_DEPTH: usize = 32;

/// Whether no object or array in `value` lies more than `left` deep. It goes no further down than that.
fn nests_within(value: &Value, left: usize) -> bool {
    let inner = left.checked_sub(1);
    match value {
        Value::Array(items) => inner.is_some_and(|n| items.iter().all(|v| nests_within(v, n))),
        Value::Object(map) => inner.is_some_and(|n| map.values().all(|v| nests_within(v, n))),
        _ => true,
    }
}

/// Why the typed model did not read `raw`: the element, and what was expected of it. What the resource held is not said
/// (EH-22): the reader's own message quotes it, and it may be a name or a number. The resource is read again, as a
/// `Patient`, to learn where it failed: the path holds only the model's own element names and list positions.
fn unfit(raw: &Value) -> String {
    let Err(e) = serde_path_to_error::deserialize::<_, fhir::r4::resources::Patient>(raw.clone())
    else {
        return "the resource does not fit the FHIR R4 Patient model".to_string();
    };
    let at = e.path().to_string();
    let why = match e.inner().to_string().rsplit_once(", expected ") {
        Some((_, expected)) => format!("a value of the wrong kind, expected {expected}"),
        None => "does not fit the FHIR R4 Patient model".to_string(),
    };
    format!("{at}: {why}")
}

/// `message` without the parts it quotes, which the FHIR model's checks use for the value that failed (EH-22).
fn without_quoted(message: &str) -> String {
    let mut out = String::new();
    let (mut quoted, mut escaped) = (false, false);
    for c in message.chars() {
        if quoted {
            match c {
                _ if escaped => escaped = false,
                '\\' => escaped = true,
                '"' => quoted = false,
                _ => {}
            }
        } else if c == '"' {
            quoted = true;
        } else if !(c == ' ' && out.ends_with(' ')) {
            out.push(c);
        }
    }
    out.trim_end_matches([' ', ':']).to_string()
}

/// Read FHIR R4 `Patient` JSON into the identity record.
///
/// The text is parsed through the typed R4 model first, so a malformed resource, a wrong
/// `resourceType` or a value of the wrong type is refused rather than half-read.
///
/// # Errors
///
/// [`Unreadable`], listing every problem found.
pub fn from_fhir_json(text: &str) -> Result<FromFhir, Unreadable> {
    let raw: Value = serde_json::from_str(text).map_err(|e| Unreadable(vec![e.to_string()]))?;
    if raw.get("resourceType").and_then(Value::as_str) != Some("Patient") {
        return Err(Unreadable(vec!["resourceType must be \"Patient\"".into()]));
    }
    if !nests_within(&raw, MAX_JSON_DEPTH) {
        return Err(Unreadable(vec![format!(
            "the resource is nested more than {MAX_JSON_DEPTH} deep"
        )]));
    }
    let typed: Resource =
        serde_json::from_value(raw.clone()).map_err(|_| Unreadable(vec![unfit(&raw)]))?;
    let issues = typed.validate();
    if !issues.is_empty() {
        return Err(Unreadable(
            issues
                .iter()
                .map(|i| format!("{}: {}", i.path, without_quoted(&i.message)))
                .collect(),
        ));
    }
    let mut problems = Vec::new();
    let text_of = |v: &Value, key: &str| v.get(key).and_then(Value::as_str).map(str::to_string);

    let mut names = Vec::new();
    for (name, number) in raw
        .get("name")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .zip(1_usize..)
    {
        let (given, goes_by) = read_given(name);
        if goes_by.len() > 1 {
            problems.push(format!(
                "name {number} marks more than one given name as the one the person is called by"
            ));
        }
        names.push(HumanName {
            family: text_of(name, "family"),
            given,
            goes_by: goes_by.into_iter().next(),
            no_middle_name: false,
        });
    }

    let mut identifiers = Vec::new();
    for (id, number) in raw
        .get("identifier")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .zip(1_usize..)
    {
        match (text_of(id, "system"), text_of(id, "value")) {
            (Some(system), Some(value)) => identifiers.push(Identifier { system, value }),
            _ => problems.push(format!("identifier {number} needs a system and a value")),
        }
    }

    let sex = match raw.get("gender").and_then(Value::as_str) {
        None => None,
        Some("male") => Some(AdministrativeSex::Male),
        Some("female") => Some(AdministrativeSex::Female),
        Some("other") => Some(AdministrativeSex::Other),
        Some("unknown") => Some(AdministrativeSex::Unknown),
        Some(_) => {
            problems.push("gender is not male, female, other or unknown".to_string());
            None
        }
    };

    let addresses = raw
        .get("address")
        .and_then(Value::as_array)
        .map_or_else(Vec::new, |a| {
            a.iter()
                .map(|x| Address {
                    postal_code: text_of(x, "postalCode"),
                })
                .collect()
        });

    let mut telecom = Vec::new();
    for (t, number) in raw
        .get("telecom")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .zip(1_usize..)
    {
        match (text_of(t, "system"), text_of(t, "value")) {
            (Some(system), Some(value)) => telecom.push(Telecom { system, value }),
            _ => problems.push(format!("telecom {number} needs a system and a value")),
        }
    }

    let (multiple_birth, total_lost) = match read_multiple_birth(&raw) {
        Ok(read) => read,
        Err(problem) => {
            problems.push(problem);
            (None, false)
        }
    };

    if !problems.is_empty() {
        return Err(Unreadable(problems));
    }
    let mut dropped = raw.as_object().map_or_else(Vec::new, |o| {
        o.keys()
            .filter(|k| !MAPPED.contains(&k.as_str()))
            .cloned()
            .collect()
    });
    if total_lost {
        dropped.push("patient-multipleBirthTotal".into());
    }
    // The record cannot say a value is a former one, and stored without that it reads as current.
    for element in ["name", "identifier", "address", "telecom"] {
        let entries = raw.get(element).and_then(Value::as_array);
        if entries
            .into_iter()
            .flatten()
            .any(|e| e.get("use").and_then(Value::as_str) == Some("old"))
        {
            dropped.push(format!("{element}.use old"));
        }
    }
    let temporary_identity = raw
        .pointer("/meta/tag")
        .and_then(Value::as_array)
        .is_some_and(|tags| {
            tags.iter().any(|t| {
                t.get("system").and_then(Value::as_str) == Some(DRILL_TAG_SYSTEM)
                    && t.get("code").and_then(Value::as_str) == Some(TEMPORARY_IDENTITY_TAG)
            })
        });
    Ok(FromFhir {
        patient: Patient {
            death_date: None,
            id: None,
            names,
            birth_date: text_of(&raw, "birthDate"),
            sex,
            identifiers,
            addresses,
            telecom,
            temporary_identity,
            multiple_birth,
        },
        dropped,
    })
}

/// FHIR's match grade for a matcher decision (`Patient/$match`, ID-6): `certain` only where the matcher would allow
/// an automatic link (which this service never makes), `possible` where a person must decide.
#[must_use]
pub fn match_grade(decision: electronic_health_record_matcher::Decision) -> &'static str {
    match decision {
        electronic_health_record_matcher::Decision::AutoLink => "certain",
        electronic_health_record_matcher::Decision::Review => "possible",
        electronic_health_record_matcher::Decision::NonMatch => "certainly-not",
    }
}

/// A `$match` entry's `Bundle.entry.search`: mode `match`, the matcher's score and the `match-grade` extension.
#[must_use]
pub fn match_search(result: &electronic_health_record_matcher::MatchResult) -> serde_json::Value {
    serde_json::json!({
        "extension": [{
            "url": "http://hl7.org/fhir/StructureDefinition/match-grade",
            "valueCode": match_grade(result.decision),
        }],
        "mode": "match",
        "score": result.score,
    })
}

/// Carry "no middle name" (GN-4) over from the stored record to a name that is otherwise the same: FHIR has no place
/// for it, so a resource sent back as it was read would remove it.
pub fn keep_no_middle_name(sent: &mut Patient, stored: &Patient) {
    for name in &mut sent.names {
        name.no_middle_name = stored.names.iter().any(|old| {
            old.no_middle_name
                && old.family == name.family
                && old.given == name.given
                && old.goes_by == name.goes_by
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use electronic_health_record_matcher::NATIONAL_NUMBER_SYSTEM;

    fn stored() -> Stored {
        Stored {
            drill: false,
            id: "11111111-1111-4111-8111-111111111111".into(),
            version: 3,
            author: "a".into(),
            patient: Patient {
                death_date: None,
                multiple_birth: None,
                id: Some("11111111-1111-4111-8111-111111111111".into()),
                names: vec![
                    HumanName {
                        family: Some("Smith".into()),
                        given: vec!["Ann".into(), "Marie".into()],
                        goes_by: None,
                        no_middle_name: false,
                    },
                    HumanName {
                        family: Some("Jones".into()),
                        given: vec![],
                        goes_by: None,
                        no_middle_name: false,
                    },
                ],
                birth_date: Some("1980-03".into()),
                sex: Some(AdministrativeSex::Female),
                identifiers: vec![Identifier {
                    system: NATIONAL_NUMBER_SYSTEM.into(),
                    value: "9434765919".into(),
                }],
                addresses: vec![Address {
                    postal_code: Some("AB1 2CD".into()),
                }],
                temporary_identity: false,
                telecom: vec![Telecom {
                    system: "phone".into(),
                    value: "01632 960001".into(),
                }],
            },
        }
    }

    /// The JSON route accepts any contact system and an identifier system with spaces in it. Neither may stop the
    /// record being read, or fail the whole bundle it is in.
    #[test]
    fn a_contact_or_identifier_system_fhir_does_not_have_still_reads() {
        let mut s = stored();
        s.patient.telecom = vec![
            Telecom {
                system: "mobile".into(),
                value: "07700 900001".into(),
            },
            Telecom {
                system: "Email".into(),
                value: "a@example.org".into(),
            },
        ];
        s.patient.identifiers = vec![Identifier {
            system: " urn:x local ".into(),
            value: "7".into(),
        }];
        let json = serde_json::to_value(to_fhir(&s).unwrap()).unwrap();
        assert_eq!(
            json["telecom"][0],
            json!({ "system": "other", "value": "07700 900001" })
        );
        assert_eq!(json["telecom"][1]["system"], "email");
        assert_eq!(json["identifier"][0]["system"], "urn:x%20local");
    }

    #[test]
    fn a_stored_record_becomes_a_valid_r4_patient_with_its_version() {
        let fhir = to_fhir(&stored()).unwrap();
        let json = serde_json::to_value(&fhir).unwrap();
        assert_eq!(json["resourceType"], "Patient");
        assert_eq!(json["id"], "11111111-1111-4111-8111-111111111111");
        assert_eq!(json["meta"]["versionId"], "3");
        assert_eq!(json["gender"], "female");
        assert_eq!(json["birthDate"], "1980-03");
        assert_eq!(json["name"][0]["given"], json!(["Ann", "Marie"]));
        assert_eq!(json["name"][1]["family"], "Jones");
        assert_eq!(json["identifier"][0]["system"], NATIONAL_NUMBER_SYSTEM);
        assert_eq!(json["address"][0]["postalCode"], "AB1 2CD");
    }

    #[test]
    fn what_is_written_reads_back_the_same_without_the_server_id() {
        let s = stored();
        let text = serde_json::to_string(&to_fhir(&s).unwrap()).unwrap();
        let back = from_fhir_json(&text).unwrap();
        let mut expected = s.patient.clone();
        expected.id = None;
        assert_eq!(back.patient, expected);
        assert!(back.dropped.is_empty(), "{:?}", back.dropped);
    }

    #[test]
    fn a_temporary_identity_carries_a_tag_that_survives_a_read_and_write() {
        let text = |s: &Stored| serde_json::to_string(&to_fhir(s).unwrap()).unwrap();
        let mut s = stored();
        assert!(!text(&s).contains(TEMPORARY_IDENTITY_TAG));
        s.patient.temporary_identity = true;
        s.drill = true;
        let text = text(&s);
        let json: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(json["meta"]["tag"][0]["code"], "drill");
        assert_eq!(json["meta"]["tag"][1]["code"], TEMPORARY_IDENTITY_TAG);
        assert!(from_fhir_json(&text).unwrap().patient.temporary_identity);
    }

    #[test]
    fn every_multiple_birth_survives_a_write_and_a_read() {
        let mut cases = vec![(BirthKind::Single, None)];
        for kind in BirthKind::ALL
            .into_iter()
            .filter(|k| *k != BirthKind::Single)
        {
            cases.extend([(kind, None), (kind, Some(1)), (kind, Some(2))]);
        }
        for (kind, order) in cases {
            let birth = Some(MultipleBirth { kind, order });
            let mut s = stored();
            s.patient.multiple_birth = birth;
            let text = serde_json::to_string(&to_fhir(&s).unwrap()).unwrap();
            let back = from_fhir_json(&text).unwrap();
            assert_eq!(back.patient.multiple_birth, birth, "{text}");
            assert!(back.dropped.is_empty(), "{:?}", back.dropped);
        }
        // The words of the standard: the second of two.
        let mut s = stored();
        s.patient.multiple_birth = Some(MultipleBirth {
            kind: BirthKind::Twin,
            order: Some(2),
        });
        let json = serde_json::to_value(to_fhir(&s).unwrap()).unwrap();
        assert_eq!(json["multipleBirthInteger"], 2);
        assert_eq!(
            json["_multipleBirthInteger"]["extension"][0],
            json!({ "url": MULTIPLE_BIRTH_TOTAL, "valuePositiveInt": 2 })
        );
        assert!(json.get("multipleBirthBoolean").is_none());
        // Nobody recorded it: neither element, which is not the same as false.
        let json = serde_json::to_value(to_fhir(&stored()).unwrap()).unwrap();
        assert!(!json.to_string().contains("multipleBirth"), "{json}");
    }

    #[test]
    fn a_multiple_birth_from_another_system_is_read_or_refused_and_never_guessed() {
        let read =
            |elements: &str| from_fhir_json(&format!(r#"{{"resourceType":"Patient",{elements}}}"#));
        let total = |element: &str, n: u32| {
            format!(
                r#""{element}":{{"extension":[{{"url":"{MULTIPLE_BIRTH_TOTAL}","valuePositiveInt":{n}}}]}}"#
            )
        };
        for (elements, kind, order) in [
            (
                r#""multipleBirthBoolean":true"#.to_string(),
                BirthKind::Multiple,
                None,
            ),
            (
                r#""multipleBirthBoolean":false"#.to_string(),
                BirthKind::Single,
                None,
            ),
            (
                r#""multipleBirthInteger":2"#.to_string(),
                BirthKind::Multiple,
                Some(2),
            ),
            (
                format!(
                    r#""multipleBirthInteger":1,{}"#,
                    total("_multipleBirthInteger", 1)
                ),
                BirthKind::Single,
                None,
            ),
        ] {
            let got = read(&elements).unwrap().patient.multiple_birth;
            assert_eq!(got, Some(MultipleBirth { kind, order }), "{elements}");
        }
        // More than nine: the order is kept, and what has no place in the record is named.
        let ten = read(&format!(
            r#""multipleBirthInteger":10,{}"#,
            total("_multipleBirthInteger", 10)
        ))
        .unwrap();
        assert_eq!(ten.patient.multiple_birth.unwrap().order, Some(10));
        assert_eq!(ten.dropped, ["patient-multipleBirthTotal"]);
        for refused in [
            r#""multipleBirthInteger":0"#.to_string(),
            r#""multipleBirthInteger":300"#.to_string(),
            format!(
                r#""multipleBirthBoolean":false,{}"#,
                total("_multipleBirthBoolean", 2)
            ),
            format!(
                r#""multipleBirthBoolean":true,{}"#,
                total("_multipleBirthBoolean", 1)
            ),
        ] {
            assert!(read(&refused).is_err(), "{refused}");
        }
    }

    #[test]
    fn a_tag_from_another_system_does_not_make_a_temporary_identity() {
        let text = r#"{"resourceType":"Patient","meta":{"tag":[
            {"system":"urn:other","code":"temporary-identity"}]}}"#;
        assert!(!from_fhir_json(text).unwrap().patient.temporary_identity);
    }

    #[test]
    fn a_drill_record_carries_a_tag_and_a_real_one_does_not() {
        let mut s = stored();
        assert!(
            serde_json::to_value(to_fhir(&s).unwrap()).unwrap()["meta"]
                .get("tag")
                .is_none()
        );
        s.drill = true;
        let json = serde_json::to_value(to_fhir(&s).unwrap()).unwrap();
        assert_eq!(json["meta"]["tag"][0]["system"], DRILL_TAG_SYSTEM);
        assert_eq!(json["meta"]["tag"][0]["code"], "drill");
        assert_eq!(json["meta"]["versionId"], "3");
    }

    #[test]
    fn a_sparse_record_omits_what_it_lacks_instead_of_writing_nulls() {
        let s = Stored {
            patient: Patient {
                names: vec![HumanName {
                    family: Some("Solo".into()),
                    given: vec![],
                    goes_by: None,
                    no_middle_name: false,
                }],
                ..Default::default()
            },
            ..stored()
        };
        let json = serde_json::to_value(to_fhir(&s).unwrap()).unwrap();
        for absent in ["gender", "birthDate", "identifier", "address", "telecom"] {
            assert!(
                json.get(absent).is_none(),
                "{absent} should be absent: {json}"
            );
        }
    }

    #[test]
    fn elements_with_no_place_in_the_record_are_named_not_hidden() {
        let text = r#"{"resourceType":"Patient","active":true,"maritalStatus":{"text":"M"},
            "photo":[{"contentType":"image/png"}],"name":[{"family":"Chalmers","given":["Peter"]}],
            "birthDate":"1974-12-25","gender":"male"}"#;
        let r = from_fhir_json(text).unwrap();
        assert_eq!(r.patient.names[0].family.as_deref(), Some("Chalmers"));
        assert_eq!(r.patient.sex, Some(AdministrativeSex::Male));
        let mut dropped = r.dropped.clone();
        dropped.sort();
        assert_eq!(dropped, ["active", "maritalStatus", "photo"]);
    }

    #[test]
    fn a_client_chosen_id_is_ignored() {
        let r = from_fhir_json(r#"{"resourceType":"Patient","id":"mine","name":[{"family":"X"}]}"#)
            .unwrap();
        assert_eq!(r.patient.id, None);
        assert!(!r.dropped.contains(&"id".to_string()));
    }

    /// EH-22: the FHIR model's checks quote the value that failed; the quotation is left out.
    #[test]
    fn a_quoted_value_is_left_out_of_a_reason() {
        assert_eq!(
            without_quoted(r#"code "Ann \"A\" Jones" is not in the required value set"#),
            "code is not in the required value set"
        );
        assert_eq!(
            without_quoted(r#"invalid FHIR id: "9434765919""#),
            "invalid FHIR id"
        );
        assert_eq!(without_quoted("must not be empty"), "must not be empty");
    }

    #[test]
    fn unreadable_input_is_refused_with_reasons() {
        let cases = [
            ("not json", "expected"),
            (r#"{"resourceType":"Observation"}"#, "resourceType"),
            (
                r#"{"resourceType":"Patient","identifier":[{"value":"1"}]}"#,
                "identifier 1",
            ),
            (
                r#"{"resourceType":"Patient","telecom":[{"system":"phone"}]}"#,
                "telecom 1",
            ),
            (
                r#"{"resourceType":"Patient","name":"Smith"}"#,
                "name: a value of the wrong kind, expected a sequence",
            ),
            (
                r#"{"resourceType":"Patient","name":[{"given":[1]}]}"#,
                "name[0].given[0]: a value of the wrong kind",
            ),
            (r#"{"resourceType":"Patient","gender":"Smith"}"#, "gender"),
        ];
        for (text, expect) in cases {
            let err = from_fhir_json(text).unwrap_err();
            assert!(
                err.0
                    .iter()
                    .any(|m| m.to_lowercase().contains(&expect.to_lowercase())),
                "{text}: {err:?}"
            );
        }
    }

    fn asserted(confirmed: bool, occurred: Option<&str>, dates_differ: bool) -> Answer {
        use crate::death::Status;
        Answer::Asserted {
            status: if confirmed {
                Status::Verified
            } else {
                Status::Reported
            },
            confirmed,
            occurred: occurred.map(str::to_string),
            dates_differ,
        }
    }

    #[test]
    fn only_a_confirmed_death_is_sent_as_deceased() {
        let patient = || serde_json::to_value(to_fhir(&stored()).unwrap()).unwrap();
        // Nothing stands: nothing is said, either way.
        let none = with_death(patient(), &Answer::NotKnownToHaveDied).unwrap();
        assert_eq!(none, patient());
        // A report holds contact, but no other system may read it as a fact.
        let reported = with_death(patient(), &asserted(false, Some("2026-11-01"), false)).unwrap();
        assert!(reported.get("deceasedDateTime").is_none());
        assert!(reported.get("deceasedBoolean").is_none());
        assert_eq!(reported["meta"]["tag"][0]["code"], DEATH_REPORTED_TAG);
        // Confirmed, with a date as given, partial dates included.
        for at in ["2026", "2026-11", "2026-11-01", "2026-11-01T09:00:00Z"] {
            let dated = with_death(patient(), &asserted(true, Some(at), false)).unwrap();
            assert_eq!(dated["deceasedDateTime"], at);
            assert!(dated.get("deceasedBoolean").is_none());
        }
        // Confirmed with no date, or dates that disagree: that the person has died, and no date.
        for answer in [
            asserted(true, None, false),
            asserted(true, Some("2026-11-01"), true),
        ] {
            let bare = with_death(patient(), &answer).unwrap();
            assert_eq!(bare["deceasedBoolean"], true);
            assert!(bare.get("deceasedDateTime").is_none());
        }
    }
    #[test]
    fn a_name_address_or_given_of_the_wrong_shape_is_refused_not_read_as_empty() {
        for text in [
            r#"{"resourceType":"Patient","name":"x"}"#,
            r#"{"resourceType":"Patient","address":{"postalCode":"1"}}"#,
            r#"{"resourceType":"Patient","name":[{"family":"A","given":"b"}]}"#,
            r#"{"resourceType":"Patient","name":[{"family":"A","given":["b",3]}]}"#,
        ] {
            assert!(from_fhir_json(text).is_err(), "{text}");
        }
    }

    #[test]
    fn the_given_name_gone_by_is_marked_beside_it_and_read_back() {
        let mut one = stored();
        one.patient.names[0].given = vec!["James".into(), "Robert".into(), "Lee".into()];
        let plain: Value = serde_json::to_value(to_fhir(&one).unwrap()).unwrap();
        assert!(plain["name"][0].get("_given").is_none(), "{plain}");
        one.patient.names[0].goes_by = Some("Robert".into());
        let json: Value = serde_json::to_value(to_fhir(&one).unwrap()).unwrap();
        assert_eq!(
            json["name"][0]["_given"],
            json!([null, { "extension": [{ "url": NAME_PART_QUALIFIER, "valueCode": "CL" }] }, null])
        );
        let back = from_fhir_json(&json.to_string()).unwrap();
        assert_eq!(back.patient.names, one.patient.names);
        assert_eq!(back.patient.names[0].middle(), ["Robert", "Lee"]);
    }

    #[test]
    fn a_mark_that_says_something_else_is_not_a_name_gone_by_and_two_are_refused() {
        let with = |marks: Value| {
            from_fhir_json(
                &json!({ "resourceType": "Patient", "name": [{
                    "family": "Smith", "given": ["James", "Robert"], "_given": marks }] })
                .to_string(),
            )
            .map(|read| read.patient.names[0].goes_by.clone())
        };
        let mark = |code: &str| json!({ "extension": [{ "url": NAME_PART_QUALIFIER, "valueCode": code }] });
        assert_eq!(
            with(json!([null, mark("CL")])).unwrap().as_deref(),
            Some("Robert")
        );
        assert_eq!(with(json!([mark("CL")])).unwrap().as_deref(), Some("James"));
        assert_eq!(with(json!([null, mark("MID")])).unwrap(), None);
        let refused = with(json!([mark("CL"), mark("CL")])).unwrap_err();
        assert!(refused.0[0].contains("more than one"), "{refused:?}");
    }
}
