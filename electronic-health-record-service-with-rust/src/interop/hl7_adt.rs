//! HL7 v2 patient-administration feeds (ADT) and their acknowledgements (`er7-core` as `er7` and `hl7`).
//!
//! Real ADT feeds are rarely conformant, so the patient is read **leniently** with `er7` (a
//! missing optional segment or a local `Z` segment does not stop a registration), and the
//! dictionary check from `hl7::v2` is reported as `warnings` rather than as a refusal. What *does*
//! refuse a message is the identity rules the rest of the service already applies
//! (`patients_store::validate`): a patient with no family name or a bad national health number is not
//! registered because a feed said so. Nor is one with a control character in a name, number, address or contact.
//!
//! The reply is an `ACK` built by `hl7::v2`: `AA` accepted, `AE` the message was understood but
//! its patient is unacceptable, `AR` the message type is not one this adapter handles.
//!
//! Not here: a network listener (MLLP, OR-3), storing the patient, matching it to an existing one,
//! or any segment other than `MSH`, `EVN` and `PID`.

// RCA-ENF-3: this module is converted, so the arithmetic lints are denied here; the rest of the crate follows.
#![deny(
    clippy::arithmetic_side_effects,
    clippy::default_numeric_fallback,
    clippy::integer_division,
    clippy::modulo_arithmetic,
    clippy::as_conversions,
    clippy::string_slice
)]

use crate::dates::is_placeholder;
use crate::death::Occurred;
use crate::patients_store;
use electronic_health_record_matcher::{
    Address, AdministrativeSex, BirthKind, HumanName, Identifier, MultipleBirth,
    NATIONAL_NUMBER_SYSTEM, Patient, Telecom,
};

/// The identifier types (PID-3.5, HL7 table 0203) read as a number of one patient, unless the site lists others
/// (`EHR_MLLP_PATIENT_ID_TYPES`). A visit or account number read as one finds, and renames, whoever holds the same
/// digits as a record number (AD-1). An identifier with no type is read as well: nothing marks what it is.
pub const PATIENT_ID_TYPES: &[&str] = &["MR", "MRN", "PI", "PT", "PN", "PE", "NI"];

/// Types that are never a patient's number, whatever a site lists: a visit and an account.
pub const NEVER_PATIENT_ID_TYPES: &[&str] = &["VN", "AN"];

/// The types that are a record number. These are stored as `urn:hl7v2:{authority}`; any other carries its type too,
/// so that equal digits of two kinds are two identifiers.
const RECORD_NUMBER_TYPES: &[&str] = &["", "MR", "MRN"];

/// ADT events that register or update a patient: admit, register, update, add person.
pub const HANDLED_EVENTS: &[&str] = &["A01", "A04", "A08", "A28", "A31"];

/// A patient read from an ADT message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Inbound {
    /// The trigger event, such as `A01`.
    pub event: String,
    /// MSH-10, which the acknowledgement echoes.
    pub control_id: String,
    /// The identity record. The first name is the one the patient goes by now, where the message gives it.
    pub patient: Patient,
    /// Every name in the message is of a type that is not the one the patient goes by now (a maiden name, an alias), so none
    /// of them corrects the name on record.
    pub no_current_name: bool,
    /// A part of the first name was sent as `""`, HL7's explicit "this has no value", which is not the same as leaving it
    /// out: it may ask for a name on record to be taken away (AC-5). In `patient` the two look the same.
    pub name_part_cleared: bool,
    /// The message reports a death (PID-29, PID-30), and when. This is a report, never a fact.
    pub death: Option<Occurred>,
    /// Things worth knowing that did not stop the message: dictionary findings, identifiers that
    /// were skipped.
    pub warnings: Vec<String>,
    /// When the sender says the event happened (EVN-2), or else when it built the message (MSH-7), read by
    /// [`message_time`]; `None` when neither is a usable time. The feed uses it so that a late message never undoes
    /// a newer one (IH-5).
    pub message_time: Option<jiff::Timestamp>,
}

/// Seconds in an hour and in a minute, for an offset.
const SECONDS_PER_HOUR: i32 = 3600;
const SECONDS_PER_MINUTE: i32 = 60;

/// An HL7 v2 `DTM` to at least the minute (`YYYYMMDDHHMM[SS[.S…]][+/-ZZZZ]`) as a UTC time. A time with no offset is
/// read as UTC: one sender's times compare with each other, which is all the feed asks of them. Anything shorter
/// than a minute, or not a real time, is `None`.
#[must_use]
pub fn message_time(ts: &str) -> Option<jiff::Timestamp> {
    let ts = ts.trim();
    let (main, offset) = match ts.find(['+', '-']) {
        Some(i) => {
            let (main, offset) = ts.split_at_checked(i)?;
            (main, Some(offset))
        }
        None => (ts, None),
    };
    let main = main.split('.').next()?;
    if is_placeholder(main) {
        return None;
    }
    if !main.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let full = match main.len() {
        12 => format!("{main}00"),
        14 => main.to_string(),
        _ => return None,
    };
    let naive = jiff::civil::DateTime::strptime("%Y%m%d%H%M%S", &full).ok()?;
    let seconds = match offset {
        None => 0_i32,
        Some(o) => {
            let (sign, digits) = o.split_at_checked(1)?;
            if digits.len() != 4 || !digits.chars().all(|c| c.is_ascii_digit()) {
                return None;
            }
            let (hours, minutes) = digits.split_at_checked(2)?;
            let hours: i32 = hours.parse().ok()?;
            let minutes: i32 = minutes.parse().ok()?;
            if hours > 14_i32 || minutes > 59_i32 {
                return None;
            }
            let s = hours
                .checked_mul(SECONDS_PER_HOUR)?
                .checked_add(minutes.checked_mul(SECONDS_PER_MINUTE)?)?;
            if sign == "-" { s.checked_neg()? } else { s }
        }
    };
    jiff::tz::Offset::from_seconds(seconds)
        .ok()?
        .to_timestamp(naive)
        .ok()
}

/// The reason for text that is not an HL7 v2 message: fixed, because the parser's own error quotes the text (IH-4).
pub const NOT_HL7: &str = "not an HL7 v2 message: it does not start with a readable MSH segment";

/// A finding about a message with every quoted value taken out (IH-4): the path and the reason stay, the value goes.
/// The HL7 dictionary's findings quote the field they are about (`PID[1]-7[1].1: "…" is not a valid DTM value`), and a
/// field holds patient data, so no finding leaves the reader with one. An unclosed quote withholds the rest.
#[must_use]
pub fn withhold_values(finding: &str) -> String {
    let mut out = String::with_capacity(finding.len());
    let mut quoted = false;
    for c in finding.chars() {
        if c == '"' {
            if !quoted {
                out.push_str("(value withheld)");
            }
            quoted = !quoted;
        } else if !quoted {
            out.push(c);
        }
    }
    out
}

/// Why a message was not accepted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rejection {
    /// Not an HL7 v2 message at all (no usable `MSH`). There is nothing to acknowledge.
    NotHl7(String),
    /// A message type this adapter does not handle. Acknowledged `AR`.
    Unsupported(String),
    /// A handled message whose patient is unacceptable. Acknowledged `AE`.
    Invalid(Vec<String>),
    /// Refused and kept for a person, so the sender should not send it again (IH-1): acknowledged `AR`, the reasons
    /// in `MSA-3`. The reader never returns this; the feed does, once the message is stored.
    Kept(Vec<String>),
}

/// The administrative sex an HL7 code names: `M`, `F`, `O`; and `U`, `A` or `N` (unknown, ambiguous, not applicable) all
/// become unknown, because none is a usable answer. Any other code is `None`.
fn sex(code: &str) -> Option<AdministrativeSex> {
    match code.trim().to_ascii_uppercase().as_str() {
        "M" => Some(AdministrativeSex::Male),
        "F" => Some(AdministrativeSex::Female),
        "O" => Some(AdministrativeSex::Other),
        // Unknown, ambiguous and not-applicable all say "no usable answer".
        "U" | "A" | "N" => Some(AdministrativeSex::Unknown),
        _ => None,
    }
}

/// Whether `rest` is what HL7 allows after a date and time: a fraction of a second, an offset from UTC, or both.
fn is_fraction_or_offset(rest: &str) -> bool {
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let (fraction, offset) = match rest.find(['+', '-']) {
        Some(at) => rest.split_at(at),
        None => (rest, ""),
    };
    let fraction_ok = fraction.is_empty() || fraction.strip_prefix('.').is_some_and(digits);
    let offset_ok = offset.is_empty() || offset.get(1..).is_some_and(|o| o.len() == 4 && digits(o));
    fraction_ok && offset_ok
}

/// `YYYY`, `YYYYMM` or `YYYYMMDD`, with a time, a fraction or an offset after it ignored, as ISO 8601. A placeholder (the
/// year 0000) is no date (ER-12), and so is a date written any other way, such as `1980-03-14`: reading its first digits
/// would keep the year and lose the rest without a word.
fn birth_date(ts: &str) -> Option<String> {
    if is_placeholder(ts) {
        return None;
    }
    let digits: String = ts.chars().take_while(char::is_ascii_digit).collect();
    let rest = ts.trim_end().get(digits.len()..).unwrap_or("");
    if !rest.is_empty() && (digits.len() < 8 || !is_fraction_or_offset(rest)) {
        return None;
    }
    // The digits are ASCII, so `get` finds each part; `?` is for the compiler.
    let year = digits.get(..4)?;
    match digits.len() {
        4 => Some(digits),
        6 => Some(format!("{year}-{}", digits.get(4..6)?)),
        n if n >= 8 => Some(format!(
            "{year}-{}-{}",
            digits.get(4..6)?,
            digits.get(6..8)?
        )),
        _ => None,
    }
}

/// Why a message that reports a death could not be recorded. Date-free: it reaches the audit log.
pub const DEATH_NOT_APPLIED: &str = "this message reports a death, which was not recorded: nothing was applied, and a person must act on it";

/// Why a message is refused when it holds a NUL, as itself or as HL7's `\X00\`: the database keeps no text with one, so
/// it could never be applied however often it was sent (EAD-11).
pub const HOLDS_NUL: &str =
    "the message holds a NUL character, which cannot be stored: the sender must correct it";

/// Why a report from a feed has no date, when the date it gave could not be used.
pub const UNREADABLE_DEATH_DATE: &str = "the message gave a date that could not be read";

/// The same, when the date could be read and is after today at the site (EAD-8).
pub const FUTURE_DEATH_DATE: &str = "the message gave a date in the future";

/// The same, when the date it gave is a placeholder (the year 0000, ER-12) and PID-30 says that the patient has died.
pub const PLACEHOLDER_DEATH_DATE: &str = "the message gave a placeholder and not a date";

/// The warning for a birth date that is a placeholder (ER-12).
pub const PLACEHOLDER_BIRTH_DATE_LEFT_OUT: &str =
    "PID-7 is a placeholder (the year 0000) and not a date; birth date left blank";

/// The warning for a date of death that is a placeholder, with nothing else that reports a death (ER-12).
pub const PLACEHOLDER_IS_NO_DEATH: &str = "PID-29 is a placeholder (the year 0000) and not a date, and PID-30 does not say that the patient has died; no death was reported";

/// Whether PID-29 (date of death) or PID-30 (death indicator) reports a death. Any date counts, even
/// beside an indicator of `N`, as any report does (OQ-BV1). `""` is HL7's explicit null, not a report, and nor is a
/// placeholder: a system with no date of death can send one for everybody who is alive (ER-12).
fn reports_a_death(date: &str, indicator: &str) -> bool {
    let given = |s: &str| !s.trim().is_empty() && s.trim() != "\"\"" && !is_placeholder(s);
    given(date) || indicator.trim().eq_ignore_ascii_case("Y")
}

/// Whether a message reports a death, for one that is refused before a patient is read from it. The fields are read as far
/// as they can be: a message that cannot be applied still says what it reported (H-046).
#[must_use]
pub fn says_a_death(text: &str) -> bool {
    er7::parse(text).is_ok_and(|message| {
        reports_a_death(&get(&message, "PID-29.1"), &get(&message, "PID-30.1"))
    })
}

/// When the death happened, as far as PID-29 says. A date that cannot be read is not a reason to lose
/// the report, so it becomes a date not known. A date that cannot be stored is left to the caller.
fn death_occurred(date: &str) -> Occurred {
    let date = date.trim();
    if date.is_empty() || date == "\"\"" {
        return Occurred::NotKnown {
            reason: "the message gave no date".into(),
        };
    }
    if is_placeholder(date) {
        return Occurred::NotKnown {
            reason: PLACEHOLDER_DEATH_DATE.into(),
        };
    }
    match birth_date(date) {
        Some(at) => Occurred::Known { at },
        None => Occurred::NotKnown {
            reason: UNREADABLE_DEATH_DATE.into(),
        },
    }
}

/// The most repetitions of one field that are read. A message with more says so in its warnings.
const MAX_REPETITIONS: usize = 20;

/// The repetitions of a field that hold at least one of the `probes` components, up to [`MAX_REPETITIONS`]. A sender may
/// leave one empty, the first included, and those after it still count (AD-44).
fn repetitions(message: &er7::Message, field: &str, probes: &[&str]) -> Vec<usize> {
    (1..=MAX_REPETITIONS)
        .filter(|n| {
            probes.iter().any(|p| {
                message
                    .query(&format!("{field}[{n}]{p}"))
                    .ok()
                    .flatten()
                    .is_some_and(|v| !v.is_empty())
            })
        })
        .collect()
}

/// The number in repetition `n` of PID-13: XTN.1 as older versions write it, else XTN.12 (unformatted), else the
/// country code, area code and local number (XTN.5 to XTN.7) that newer versions send apart.
fn phone_number(message: &er7::Message, n: usize) -> String {
    let part = |c: u8| get(message, &format!("PID-13[{n}].{c}"));
    let whole = [part(1), part(12)].into_iter().find(|v| !v.is_empty());
    whole.unwrap_or_else(|| {
        let local = part(7);
        if local.is_empty() {
            return local;
        }
        let country = part(5);
        let country = if country.is_empty() {
            country
        } else {
            format!("+{}", country.trim_start_matches('+'))
        };
        [country, part(6), local]
            .into_iter()
            .filter(|v| !v.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
    })
}

/// The trimmed text at an HL7 path in a message, or an empty string when the path is absent or unreadable.
fn get(message: &er7::Message, path: &str) -> String {
    message
        .query(path)
        .ok()
        .flatten()
        .map_or_else(String::new, |v| v.trim().to_string())
}

/// Why a message with a control character in the patient's details is refused. Time-free and with no value, like every reason.
pub const CONTROL_CHARACTER: &str = "a name, number, address or contact holds a control character (a NUL, say), which cannot be right and may be impossible to store";

/// Why a message is refused when a character of the patient's details did not survive the way here: it holds U+FFFD, or an
/// escape (`\XFC\`) whose bytes are not UTF-8, which the parser replaces with one. Applied, it would put a broken name
/// over a right one (FH-11). With no value, like every reason.
pub const LOST_CHARACTER: &str = "a character in a name, number, address or contact could not be read, so nothing was applied: the sender must send it whole";

/// What HL7 sends for "this has no value", as against leaving the field out.
const CLEARED: &str = "\"\"";

/// Whether the message sends [`CLEARED`] at a path. [`get`] reads it as empty, the same as a part left out.
fn is_cleared(message: &er7::Message, path: &str) -> bool {
    path.parse::<er7::Path>()
        .is_ok_and(|p| message.query_path_raw(&p).iter().any(|v| v == CLEARED))
}

/// Whether anything read into the patient holds a character of a kind. A sender can write one as an escape (`\X00\`), so
/// looking at the message's own bytes is not enough.
fn holds_a(patient: &Patient, kind: fn(char) -> bool) -> bool {
    let names = patient
        .names
        .iter()
        .flat_map(|n| n.family.iter().chain(&n.given));
    let identifiers = patient
        .identifiers
        .iter()
        .flat_map(|i| [&i.system, &i.value]);
    let addresses = patient
        .addresses
        .iter()
        .filter_map(|a| a.postal_code.as_ref());
    let telecom = patient.telecom.iter().flat_map(|t| [&t.system, &t.value]);
    names
        .chain(identifiers)
        .chain(addresses)
        .chain(telecom)
        .any(|v| v.chars().any(kind))
}

/// The name types (PID-5.7, HL7 table 0200) that say a name is not the one the patient goes by now: an alias, a name at
/// birth, a bad name, a maiden name, a nickname, one no longer used, a partner's name and a pseudonym. Any other type, and
/// none, may be the name now; HL7 asks for the legal name first, and not every sender does so (AD-44).
const FORMER_OR_OTHER_NAMES: &[&str] = &["A", "B", "BAD", "M", "N", "NOUSE", "P", "S"];

/// What senders write in PID-3 for somebody who has no number yet, in capitals and without spaces or signs. English only.
const NO_NUMBER: &[&str] = &[
    "ANONYMOUS",
    "NA",
    "NEW",
    "NIL",
    "NONE",
    "NOTAPPLICABLE",
    "NOTAVAILABLE",
    "NOTKNOWN",
    "NOTRECORDED",
    "NULL",
    "PENDING",
    "TBA",
    "TBC",
    "TBD",
    "TEMP",
    "UNIDENTIFIED",
    "UNK",
    "UNKNOWN",
];

/// Whether a sender's number is nobody's: a word for "no number", zeros only, or nothing but signs. Two people sent with
/// the same one are not one person (H-021).
fn names_nobody(value: &str) -> bool {
    let said: String = value
        .chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_uppercase)
        .collect();
    said.chars().all(|c| c == '0') || NO_NUMBER.contains(&said.as_str())
}

/// Whether an identifier of this type (in capitals, empty when none was sent) is taken for a patient's number.
fn read_as_a_patients_number(kind: &str, site: &[String]) -> bool {
    if kind.is_empty() {
        return true;
    }
    if NEVER_PATIENT_ID_TYPES.contains(&kind) {
        return false;
    }
    if site.is_empty() {
        PATIENT_ID_TYPES.contains(&kind)
    } else {
        site.iter().any(|t| t == kind)
    }
}

/// Read the patient from an ADT message.
///
/// # Errors
///
/// [`Rejection`], saying which acknowledgement (if any) is owed.
pub fn patient_from_adt(text: &str) -> Result<Inbound, Rejection> {
    patient_from_adt_with(text, &[])
}

/// [`patient_from_adt`], with the site's list of identifier types in place of [`PATIENT_ID_TYPES`] when it is not empty.
///
/// # Errors
///
/// [`Rejection`], saying which acknowledgement (if any) is owed.
pub fn patient_from_adt_with(
    text: &str,
    patient_id_types: &[String],
) -> Result<Inbound, Rejection> {
    // The reader's own error names what it found first, which is the sender's text: only a fixed reason leaves here.
    let message = er7::parse(text).map_err(|_| Rejection::NotHl7(NOT_HL7.to_string()))?;
    let msg_type = get(&message, "MSH-9.1");
    let event = get(&message, "MSH-9.2");
    if msg_type != "ADT" || !HANDLED_EVENTS.contains(&event.as_str()) {
        let mut why = format!(
            "message type {msg_type}^{event} is not handled (ADT^{})",
            HANDLED_EVENTS.join(", ")
        );
        // An A03 discharge for a death lands here: the death is not left unsaid (H-046).
        if reports_a_death(&get(&message, "PID-29.1"), &get(&message, "PID-30.1")) {
            why = format!("{why}; {DEATH_NOT_APPLIED}");
        }
        return Err(Rejection::Unsupported(why));
    }
    let mut warnings = Vec::new();
    // The dictionary's findings are advice here, but the HL7 layer must read the message: the acknowledgement is built
    // from that reading, so a message it cannot read would be stored and still answered `AE`, telling the sender it
    // failed. It is refused instead, before anything is stored. From hl7 0.6 this includes a message with no MSH-12
    // (version ID), which used to be read as v2.5.
    match hl7::v2::parse(text) {
        Ok(m) => warnings.extend(m.validate().iter().map(|f| withhold_values(&f.to_string()))),
        Err(e) => {
            let mut problems = vec![withhold_values(&format!("hl7 v2: {e}"))];
            if reports_a_death(&get(&message, "PID-29.1"), &get(&message, "PID-30.1")) {
                problems.push(DEATH_NOT_APPLIED.to_string());
            }
            return Err(Rejection::Invalid(problems));
        }
    }
    if message.segment_at("PID", 1).is_none() {
        return Err(Rejection::Invalid(vec!["no PID segment".into()]));
    }

    for (field, number) in [("PID-3", 3), ("PID-5", 5), ("PID-11", 11), ("PID-13", 13)] {
        let sent = message
            .segment_at("PID", 1)
            .and_then(|s| s.field(number))
            .map_or(0, |f| f.repetitions.len());
        if sent > MAX_REPETITIONS {
            warnings.push(format!(
                "{field} has {sent} repetitions; those after {MAX_REPETITIONS} were not read"
            ));
        }
    }

    let named = repetitions(&message, "PID-5", &[".1", ".2"]);
    // The name now comes first, however the sender orders them; the rest keep the sender's order.
    let (current, others): (Vec<usize>, Vec<usize>) = named.into_iter().partition(|n| {
        let kind = get(&message, &format!("PID-5[{n}].7")).to_ascii_uppercase();
        !FORMER_OR_OTHER_NAMES.contains(&kind.as_str())
    });
    let no_current_name = current.is_empty() && !others.is_empty();
    if no_current_name {
        warnings.push("PID-5 gives only names of a former or other type".to_string());
    }
    // Cleared in the name now, or in a repetition before it that holds nothing else.
    let name_part_cleared = (1..=current.first().copied().unwrap_or(MAX_REPETITIONS))
        .filter(|n| !others.contains(n))
        .any(|n| {
            [".1", ".2", ".3"]
                .iter()
                .any(|c| is_cleared(&message, &format!("PID-5[{n}]{c}")))
        });
    let mut names = Vec::new();
    for n in current.into_iter().chain(others) {
        // PID-5.3 is "second and further given names": each one is a name of its own.
        let first = get(&message, &format!("PID-5[{n}].2"));
        let further = get(&message, &format!("PID-5[{n}].3"));
        let given: Vec<String> = Some(first)
            .filter(|g| !g.is_empty())
            .into_iter()
            .chain(further.split_whitespace().map(str::to_string))
            .collect();
        // PID-5.15, "called by": the given name the person uses (GN-1). Another name is not one this record can hold.
        let called = get(&message, &format!("PID-5[{n}].15"));
        let goes_by = given
            .iter()
            .find(|g| g.to_lowercase() == called.trim().to_lowercase())
            .cloned();
        if goes_by.is_none() && !called.trim().is_empty() {
            warnings.push(format!(
                "PID-5 repetition {n}: called by a name that is not one of the given names, not read"
            ));
        }
        names.push(HumanName {
            family: Some(get(&message, &format!("PID-5[{n}].1.1"))).filter(|f| !f.is_empty()),
            given,
            goes_by,
            no_middle_name: false,
        });
    }

    let mut identifiers = Vec::new();
    for n in repetitions(&message, "PID-3", &[".1"]) {
        let value = get(&message, &format!("PID-3[{n}].1"));
        // The namespace, or where a sender gives none, the universal ID: either names who issued the number.
        let mut authority = get(&message, &format!("PID-3[{n}].4.1"));
        if authority.is_empty() {
            authority = get(&message, &format!("PID-3[{n}].4.2"));
        }
        let kind = get(&message, &format!("PID-3[{n}].5"))
            .trim()
            .to_ascii_uppercase();
        // `NH` and `NHS` are the type code and assigning authority that senders put on this number:
        // message data.
        if kind == "NH" || authority.eq_ignore_ascii_case("NHS") {
            identifiers.push(Identifier {
                system: NATIONAL_NUMBER_SYSTEM.into(),
                value: value.chars().filter(|c| !c.is_whitespace()).collect(),
            });
        } else if authority.is_empty() {
            // An identifier with no assigning authority cannot be told apart from another
            // system's; inventing a system for it would be a guess.
            warnings.push(format!(
                "PID-3 repetition {n}: no assigning authority, skipped"
            ));
        } else if names_nobody(&value) {
            warnings.push(format!(
                "PID-3 repetition {n}: a word or a zero in place of a number, skipped"
            ));
        } else if !read_as_a_patients_number(&kind, patient_id_types) {
            warnings.push(format!(
                "PID-3 repetition {n}: a type that is not read as a patient's number, skipped"
            ));
        } else {
            let system = if RECORD_NUMBER_TYPES.contains(&kind.as_str()) {
                format!("urn:hl7v2:{authority}")
            } else {
                format!("urn:hl7v2:{authority}:{kind}")
            };
            identifiers.push(Identifier { system, value });
        }
    }

    let mut telecom = Vec::new();
    for n in repetitions(&message, "PID-13", &[".1", ".4", ".7", ".12"]) {
        let email = get(&message, &format!("PID-13[{n}].4"));
        let number = phone_number(&message, n);
        if !number.is_empty() && number != email {
            telecom.push(Telecom {
                system: "phone".into(),
                value: number,
            });
        }
        if !email.is_empty() {
            telecom.push(Telecom {
                system: "email".into(),
                value: email,
            });
        }
    }

    // The first address sent, which is not the first repetition when that one is empty.
    let postal = repetitions(&message, "PID-11", &[".1", ".3", ".5"])
        .first()
        .map_or_else(String::new, |n| get(&message, &format!("PID-11[{n}].5")));
    let raw_sex = get(&message, "PID-8.1");
    let raw_birth = get(&message, "PID-7.1");
    let patient = Patient {
        death_date: None,
        id: None,
        names,
        birth_date: birth_date(&raw_birth),
        sex: sex(&raw_sex),
        identifiers,
        addresses: if postal.is_empty() {
            vec![]
        } else {
            vec![Address {
                postal_code: Some(postal),
            }]
        },
        telecom,
        // Only a person says that an identity is temporary: a message never does (TT-1).
        temporary_identity: false,
        multiple_birth: multiple_birth(
            &get(&message, "PID-24"),
            &get(&message, "PID-25"),
            &mut warnings,
        ),
    };
    if is_placeholder(&raw_birth) {
        warnings.push(PLACEHOLDER_BIRTH_DATE_LEFT_OUT.to_string());
    } else if !raw_birth.is_empty() && patient.birth_date.is_none() {
        warnings.push("PID-7 is not a date; birth date left blank".to_string());
    }
    if !raw_sex.is_empty() && patient.sex.is_none() {
        warnings.push("PID-8 is not a known sex code; left blank".to_string());
    }
    let mut problems = patients_store::validate(&patient);
    if holds_a(&patient, |c| c == char::REPLACEMENT_CHARACTER) {
        problems.push(LOST_CHARACTER.to_string());
    }
    if holds_a(&patient, char::is_control) {
        problems.push(CONTROL_CHARACTER.to_string());
    }
    let death = reports_a_death(&get(&message, "PID-29.1"), &get(&message, "PID-30.1"))
        .then(|| death_occurred(&get(&message, "PID-29.1")));
    if death.is_none() && is_placeholder(&get(&message, "PID-29.1")) {
        warnings.push(PLACEHOLDER_IS_NO_DEATH.to_string());
    }
    if !problems.is_empty() {
        if death.is_some() {
            problems.push(DEATH_NOT_APPLIED.to_string());
        }
        return Err(Rejection::Invalid(problems));
    }
    let message_time =
        message_time(&get(&message, "EVN-2.1")).or_else(|| message_time(&get(&message, "MSH-7.1")));
    Ok(Inbound {
        no_current_name,
        name_part_cleared,
        message_time,
        event,
        control_id: get(&message, "MSH-10"),
        patient,
        death,
        warnings,
    })
}

/// A multiple birth, from PID-24 (yes or no) and PID-25 (which baby), as HL7's own mapping to FHIR reads them (MB-1). v2 has no
/// field for the number of babies, so the kind is never more than [`BirthKind::Multiple`].
///
/// Two answers are not taken. `N` is no evidence of a single birth: a system can send it for everybody. And a first baby is
/// a baby of several only where PID-24 says so, because a system can number a baby born alone.
fn multiple_birth(
    indicator: &str,
    order: &str,
    warnings: &mut Vec<String>,
) -> Option<MultipleBirth> {
    let (indicator, order) = (indicator.trim(), order.trim());
    let said_yes = indicator.eq_ignore_ascii_case("Y");
    let number = order.parse::<u8>().ok().filter(|n| *n > 0);
    if !order.is_empty() && number.is_none() {
        warnings.push("PID-25 is not a birth order; left blank".to_string());
    }
    let several = |order| {
        Some(MultipleBirth {
            kind: BirthKind::Multiple,
            order,
        })
    };
    match number {
        _ if said_yes => several(number),
        Some(n) if n > 1 && indicator.is_empty() => several(number),
        Some(_) => {
            warnings.push(
                "PID-25 gives a birth order and PID-24 does not say that it was a multiple birth; left blank"
                    .to_string(),
            );
            None
        }
        None => None,
    }
}

/// The `ACK` for a message, as ER7 text with `\r` between segments, or `None` when the input was
/// not a message and so has no sender to answer. `control_id` and `timestamp` (`YYYYMMDDHHMMSS`)
/// are the acknowledgement's own, supplied by the caller so this stays deterministic.
#[must_use]
pub fn acknowledgement(
    text: &str,
    outcome: &Result<Inbound, Rejection>,
    control_id: &str,
    timestamp: &str,
) -> Option<String> {
    let (code, note) = match outcome {
        Ok(_) => ("AA", None),
        Err(Rejection::NotHl7(why)) => ("AE", Some(why.clone())),
        Err(Rejection::Unsupported(why)) => ("AR", Some(why.clone())),
        Err(Rejection::Invalid(problems)) => ("AE", Some(problems.join("; "))),
        Err(Rejection::Kept(reasons)) => ("AR", Some(reasons.join("; "))),
    };
    let note = note.map(|n| msa_text(&n));
    let Ok(original) = hl7::v2::parse(text) else {
        // A frame that starts as an MSH but does not read: answer `AE`, echoing its MSH-10 when it can be found, so the
        // sender can match the answer (IH-2). Anything else has no sender to answer.
        // The outcome's code, so a refusal kept for a person is still `AR` ("do not resend"); never `AA` for a message
        // the HL7 layer cannot read.
        let code = if code == "AA" { "AE" } else { code };
        return generic_nak(
            text,
            code,
            note.as_deref().unwrap_or(NOT_HL7),
            control_id,
            timestamp,
        );
    };
    // The builder reports, rather than panics on, a header it cannot write; that is answered as a build failure is below.
    let Ok(mut ack) = hl7::v2::builder::acknowledge(&original, code, control_id, timestamp) else {
        return generic_nak(text, "AE", NOT_HL7, control_id, timestamp);
    };
    // A message with no processing id is answered as production, `P`, as HL7 requires one in an ACK (IH-2).
    let processing = original.get("MSH-11.1").ok().flatten();
    let processing = processing.as_deref().unwrap_or("");
    if processing.is_empty() {
        ack = ack.processing_id("P");
    }
    if let Some(note) = note {
        ack = ack.set("MSA-3", &note);
    }
    ack.build()
        .ok()
        .map(|m| m.to_er7())
        .or_else(|| generic_nak(text, "AE", NOT_HL7, control_id, timestamp))
}

/// The longest `MSA-3` text sent (IH-2): HL7 v2.5 gives the field 80 characters and senders commonly allow more; the hub
/// this follows sends 199. Longer text is cut at a character boundary (OQ-IH5).
pub const MSA_TEXT_MAX: usize = 199;

/// `MSA-3` text: one line (every line break and tab a space, runs of spaces one), at most [`MSA_TEXT_MAX`] characters.
#[must_use]
pub fn msa_text(note: &str) -> String {
    let one_line = note
        .split(['\r', '\n', '\t', ' '])
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    one_line.chars().take(MSA_TEXT_MAX).collect()
}

/// HL7 v2's escapes for the standard delimiters, so text cannot break the message it is put in.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\E\\"),
            '|' => out.push_str("\\F\\"),
            '^' => out.push_str("\\S\\"),
            '&' => out.push_str("\\T\\"),
            '~' => out.push_str("\\R\\"),
            '\r' | '\n' => out.push(' '),
            c => out.push(c),
        }
    }
    out
}

/// An `AE` built by hand for a frame that starts with `MSH` and a separator but cannot be read: MSH-10 echoed when present
/// (cut to 199 characters and escaped), MSH-11 copied when it is `P`, `T` or `D` and `P` otherwise. `None` when the
/// text does not start as an MSH segment.
fn generic_nak(
    text: &str,
    code: &str,
    note: &str,
    control_id: &str,
    timestamp: &str,
) -> Option<String> {
    let first = text.split(['\r', '\n']).next()?;
    let sep = first.strip_prefix("MSH")?.chars().next()?;
    if sep.is_alphanumeric() || sep.is_whitespace() {
        return None;
    }
    let fields: Vec<&str> = first.split(sep).collect();
    let control: String = fields
        .get(9)
        .copied()
        .unwrap_or("")
        .chars()
        .take(199)
        .collect();
    let processing = fields
        .get(10)
        .and_then(|f| f.chars().next())
        .filter(|c| matches!(c, 'P' | 'T' | 'D'))
        .unwrap_or('P');
    Some(format!(
        "MSH|^~\\&|||||{}||ACK|{}|{processing}|2.5\rMSA|{}|{}|{}",
        escape(timestamp),
        escape(control_id),
        escape(code),
        escape(&control),
        escape(&msa_text(note))
    ))
}
#[cfg(test)]
mod tests {
    #[test]
    fn a_time_with_a_malformed_or_out_of_range_offset_is_no_time_and_the_edges_are_times() {
        let at = |s: &str| message_time(s).map(|t| t.to_string());
        assert_eq!(
            at("20260101120000+1400").as_deref(),
            Some("2025-12-31T22:00:00Z")
        );
        assert_eq!(
            at("20260101120000-1400").as_deref(),
            Some("2026-01-02T02:00:00Z")
        );
        assert_eq!(
            at("20260101120000-0000").as_deref(),
            Some("2026-01-01T12:00:00Z")
        );
        assert_eq!(
            at("20260101120000+0959").as_deref(),
            Some("2026-01-01T02:01:00Z")
        );
        for bad in [
            "20260101120000+1500",
            "20260101120000+0960",
            "20260101120000+",
            "20260101120000+14",
            "20260101120000+010",
            "20260101120000+01000",
            "20260101120000+\u{0663}\u{0664}00",
            "2026010112",
            "\u{00e9}20260101120000",
        ] {
            assert_eq!(at(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn a_birth_date_of_five_or_seven_digits_is_none_and_longer_ones_are_cut_to_the_day() {
        // A date written some other way is no date: it is never cut down to its year.
        for other in [
            "1980-03-14",
            "1980/03/14",
            "14.03.1980",
            "1980 03 14",
            "1980-0314",
            "198003-14",
        ] {
            assert_eq!(birth_date(other), None, "{other:?}");
        }
        for timed in [
            "19800314+0100",
            "198003141230-0500",
            "19800314123000.0000+0100",
        ] {
            assert_eq!(
                birth_date(timed).as_deref(),
                Some("1980-03-14"),
                "{timed:?}"
            );
        }
        assert_eq!(birth_date("1980").as_deref(), Some("1980"));
        assert_eq!(birth_date("198003").as_deref(), Some("1980-03"));
        assert_eq!(birth_date("19800314123000").as_deref(), Some("1980-03-14"));
        for bad in ["", "198", "19803", "1980031", "x1980"] {
            assert_eq!(birth_date(bad), None, "{bad:?}");
        }
    }

    use super::*;

    const ADT: &str = "MSH|^~\\&|REG|CLINIC|EHR|HOSP|20261021090000||ADT^A28^ADT_A05|MSG1|P|2.5\r\
        EVN|A28|20261021090000\r\
        PID|1||9434765919^^^NHS^NH~M-1^^^LOCAL||SMITH^ANN^MARIE~JONES^ANN||19800314|F|||1 HIGH ST^^LEEDS^^LS1 4AB||01632 960001~^^^ann@example.org\r\
        ZXX|local segment";

    #[test]
    fn a_message_time_is_read_to_the_minute_with_or_without_an_offset() {
        let t = |s: &str| message_time(s).map(crate::clock::rfc3339_offset);
        assert_eq!(
            t("202611170930").as_deref(),
            Some("2026-11-17T09:30:00+00:00")
        );
        assert_eq!(
            t("20261117093015").as_deref(),
            Some("2026-11-17T09:30:15+00:00")
        );
        assert_eq!(
            t("20261117093015.1234").as_deref(),
            Some("2026-11-17T09:30:15+00:00")
        );
        assert_eq!(
            t("20261117093015+0100").as_deref(),
            Some("2026-11-17T08:30:15+00:00")
        );
        assert_eq!(
            t("20261117093015.5-0500").as_deref(),
            Some("2026-11-17T14:30:15+00:00")
        );
        for bad in [
            "",
            "2026",
            "20261117",
            "2026111709",
            "20261317093000",
            "20261117096000",
            "x0261117093000",
            "20261117093000+1",
            "20261117093000+2500",
        ] {
            assert_eq!(t(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn the_event_time_is_preferred_to_the_message_time() {
        let read = patient_from_adt(ADT).unwrap();
        assert_eq!(
            read.message_time
                .map(crate::clock::rfc3339_offset)
                .as_deref(),
            Some("2026-10-21T09:00:00+00:00")
        );
        let later_evn = ADT.replace("EVN|A28|20261021090000", "EVN|A28|20261021100000");
        let read = patient_from_adt(&later_evn).unwrap();
        assert_eq!(
            read.message_time
                .map(crate::clock::rfc3339_offset)
                .as_deref(),
            Some("2026-10-21T10:00:00+00:00")
        );
        let no_evn = ADT
            .replace("EVN|A28|20261021090000\r", "")
            .replace("|20261021090000||", "|||");
        assert_eq!(patient_from_adt(&no_evn).unwrap().message_time, None);
    }

    fn msa(ack: &str) -> Vec<String> {
        let line = ack.split('\r').find(|l| l.starts_with("MSA|")).unwrap();
        line.split('|').map(str::to_string).collect()
    }
    fn msh11(ack: &str) -> String {
        ack.split('\r')
            .next()
            .unwrap()
            .split('|')
            .nth(10)
            .unwrap_or("")
            .to_string()
    }

    #[test]
    fn an_acknowledgement_copies_the_processing_id_and_defaults_it_to_production() {
        // IH-2: a test message is never acknowledged as production.
        let ok = |text: &str| {
            acknowledgement(text, &patient_from_adt(text), "ACK1", "20261117090000").unwrap()
        };
        assert_eq!(msh11(&ok(ADT)), "P");
        assert_eq!(msh11(&ok(&ADT.replace("|MSG1|P|2.5", "|MSG1|T|2.5"))), "T");
        assert_eq!(msh11(&ok(&ADT.replace("|MSG1|P|2.5", "|MSG1||2.5"))), "P");
        assert_eq!(msa(&ok(ADT))[1..3], ["AA".to_string(), "MSG1".to_string()]);
    }

    #[test]
    fn msa_3_is_one_line_escaped_and_capped() {
        let long = format!("line one\r\nline\ttwo | a^b~c&d\\e {}", "x".repeat(400));
        let ack = acknowledgement(
            ADT,
            &Err(Rejection::Invalid(vec![long])),
            "ACK1",
            "20261117090000",
        )
        .unwrap();
        // The answer still reads as HL7, with the same two segments.
        let parsed = hl7::v2::parse(&ack).unwrap();
        assert_eq!(
            ack.split('\r').filter(|l| !l.is_empty()).count(),
            2,
            "{ack:?}"
        );
        let text = parsed.get("MSA-3").unwrap();
        let text = text.as_deref().unwrap_or("");
        assert!(
            text.starts_with("line one line two | a^b~c&d\\e x"),
            "{text:?}"
        );
        assert_eq!(text.chars().count(), MSA_TEXT_MAX);
        assert_eq!(msa_text("  a \r\n\r\n b\t\tc  "), "a b c");
    }

    #[test]
    fn an_msh_frame_that_does_not_read_gets_an_ae_with_its_control_id() {
        // IH-2: the sender can match the answer; the text is escaped, and what is not an MSH at all gets nothing.
        let broken = "MSH|^~\\&|A|B|C|D|20261117||ADT^A28|C9^9|T|2.5\rPID|\u{1}";
        let ack = acknowledgement(
            broken,
            &Err(Rejection::NotHl7(NOT_HL7.into())),
            "ACK1",
            "20261117090000",
        );
        if let Some(ack) = ack {
            let m = msa(&ack);
            assert_eq!(m[1], "AE", "{ack:?}");
            assert!(m[2].starts_with('C'), "the control id is echoed: {ack:?}");
            assert!(
                !ack.contains("9^9"),
                "a delimiter in MSH-10 is escaped: {ack:?}"
            );
            assert_eq!(msh11(&ack), "T");
        }
        let nak = generic_nak(
            "MSH|^~\\&|A|B|C|D|t||ADT^A28|C9|X|2.5",
            "AE",
            NOT_HL7,
            "ACK1",
            "20261117090000",
        )
        .unwrap();
        assert_eq!(
            nak,
            "MSH|^~\\&|||||20261117090000||ACK|ACK1|P|2.5\rMSA|AE|C9|not an HL7 v2 message: it does not start with a readable MSH segment"
        );
        assert!(generic_nak("hello", "AE", NOT_HL7, "1", "t").is_none());
        assert!(generic_nak("MSHA|B", "AE", NOT_HL7, "1", "t").is_none());
        let escaped = generic_nak("MSH|^~\\&||||||||id|with^caret", "AE", "a|b", "1", "t").unwrap();
        assert!(escaped.ends_with("MSA|AE|id|a\\F\\b"), "{escaped:?}");
    }

    #[test]
    fn a_finding_keeps_its_path_and_reason_and_loses_its_value() {
        assert_eq!(
            withhold_values(r#"error: PID[1]-7[1].1: "19801399" is not a valid DTM value"#),
            "error: PID[1]-7[1].1: (value withheld) is not a valid DTM value"
        );
        assert_eq!(withhold_values("no value here"), "no value here");
        assert_eq!(
            withhold_values(r#"a "b" c "d" e"#),
            "a (value withheld) c (value withheld) e"
        );
        assert_eq!(
            withhold_values(r#"cut "open to the end"#),
            "cut (value withheld)"
        );
    }

    #[test]
    fn an_admit_becomes_an_identity_record() {
        let i = patient_from_adt(ADT).unwrap();
        assert_eq!((i.event.as_str(), i.control_id.as_str()), ("A28", "MSG1"));
        let p = &i.patient;
        assert_eq!(p.names[0].family.as_deref(), Some("SMITH"));
        assert_eq!(p.names[0].given, ["ANN", "MARIE"]);
        assert_eq!(p.names[1].family.as_deref(), Some("JONES"));
        assert_eq!(p.birth_date.as_deref(), Some("1980-03-14"));
        assert_eq!(p.sex, Some(AdministrativeSex::Female));
        assert_eq!(
            p.identifiers,
            [
                Identifier {
                    system: NATIONAL_NUMBER_SYSTEM.into(),
                    value: "9434765919".into()
                },
                Identifier {
                    system: "urn:hl7v2:LOCAL".into(),
                    value: "M-1".into()
                },
            ]
        );
        assert_eq!(p.addresses[0].postal_code.as_deref(), Some("LS1 4AB"));
        assert_eq!(p.telecom.len(), 2);
        assert_eq!(
            p.telecom[0],
            Telecom {
                system: "phone".into(),
                value: "01632 960001".into()
            }
        );
        assert_eq!(
            p.telecom[1],
            Telecom {
                system: "email".into(),
                value: "ann@example.org".into()
            }
        );
        assert_eq!(p.id, None);
    }

    /// PID-5.1 has parts of its own (surname, own prefix, own surname): the first is the surname.
    #[test]
    fn a_family_name_sent_in_parts_is_its_surname() {
        let text = ADT.replace("SMITH", "van der Berg&van der&Berg");
        let read = patient_from_adt(&text).unwrap();
        assert_eq!(
            read.patient.names[0].family.as_deref(),
            Some("van der Berg")
        );
    }

    /// A date may carry how precise it is (`^D`) and a code its words: neither is lost, and a message's time still
    /// orders it.
    #[test]
    fn a_date_or_code_with_a_second_component_is_still_read() {
        let i = with_dates("19800314^D", "20260101^D", "Y^Yes");
        assert_eq!(i.patient.birth_date.as_deref(), Some("1980-03-14"));
        assert_eq!(i.death, Some(death_occurred("20260101")));
        let text = ADT.replace("|F|", "|F^Female|");
        assert_eq!(
            patient_from_adt(&text).unwrap().patient.sex,
            patient_from_adt(ADT).unwrap().patient.sex
        );
        let timed = patient_from_adt(ADT).unwrap();
        let mut lines: Vec<String> = ADT.split('\r').map(str::to_string).collect();
        for line in &mut lines {
            let mut fields: Vec<String> = line.split('|').map(str::to_string).collect();
            let at = match fields[0].as_str() {
                "MSH" => 6,
                "EVN" => 2,
                _ => continue,
            };
            if let Some(f) = fields.get_mut(at).filter(|f| !f.is_empty()) {
                f.push_str("^S");
            }
            *line = fields.join("|");
        }
        let read = patient_from_adt(&lines.join("\r")).unwrap();
        assert!(timed.message_time.is_some());
        assert_eq!(read.message_time, timed.message_time);
    }

    #[test]
    fn a_local_z_segment_does_not_stop_the_message() {
        assert!(patient_from_adt(ADT).is_ok());
    }

    #[test]
    fn dates_may_be_partial_and_carry_a_time() {
        assert_eq!(birth_date("1980"), Some("1980".into()));
        assert_eq!(birth_date("198003"), Some("1980-03".into()));
        assert_eq!(birth_date("19800314"), Some("1980-03-14".into()));
        assert_eq!(birth_date("198003141230+0100"), Some("1980-03-14".into()));
        assert_eq!(birth_date("80"), None);
        assert_eq!(birth_date(""), None);
    }

    /// `ADT` with these in PID-7, PID-29 and PID-30.
    fn with_dates(born: &str, died: &str, dead: &str) -> Inbound {
        let pid = |s: &str| s.replace("||19800314|F|", &format!("||{born}|F|"));
        let tail = format!("example.org{}{died}|{dead}\r", "|".repeat(16));
        let text = pid(ADT).replace("example.org\r", &tail);
        patient_from_adt(&text).unwrap()
    }

    #[test]
    fn a_placeholder_birth_date_is_absent_with_its_own_warning_and_the_rest_is_read() {
        for placeholder in ["00000000", "0000", "000001", "00000101", "0000-00-00"] {
            let i = with_dates(placeholder, "", "");
            assert_eq!(i.patient.birth_date, None, "{placeholder}");
            assert_eq!(i.patient.names[0].family.as_deref(), Some("SMITH"));
            assert!(
                i.warnings
                    .iter()
                    .any(|w| w == PLACEHOLDER_BIRTH_DATE_LEFT_OUT),
                "{placeholder}: {:?}",
                i.warnings
            );
            assert!(i.warnings.iter().all(|w| !w.contains("is not a date;")));
        }
        // No other date is a placeholder.
        for (sent, read) in [("19000101", "1900-01-01"), ("19700101", "1970-01-01")] {
            let i = with_dates(sent, "", "");
            assert_eq!(i.patient.birth_date.as_deref(), Some(read));
            assert!(i.warnings.iter().all(|w| !w.contains("PID-7")));
        }
    }

    #[test]
    fn a_placeholder_date_of_death_reports_no_death_unless_the_indicator_does() {
        for placeholder in ["00000000", "0000", "00000000000000", "0000-00-00"] {
            for dead in ["", "N", "\"\""] {
                let i = with_dates("19800314", placeholder, dead);
                assert_eq!(i.death, None, "{placeholder} {dead}");
                assert!(i.warnings.iter().any(|w| w == PLACEHOLDER_IS_NO_DEATH));
            }
            let i = with_dates("19800314", placeholder, "Y");
            assert_eq!(
                i.death,
                Some(Occurred::NotKnown {
                    reason: PLACEHOLDER_DEATH_DATE.into()
                })
            );
            assert!(i.warnings.iter().all(|w| w != PLACEHOLDER_IS_NO_DEATH));
        }
        // Any other date still reports one, whatever the indicator says (OQ-BV1).
        for (sent, read) in [("19000101", "1900-01-01"), ("19700101", "1970-01-01")] {
            assert_eq!(
                with_dates("", sent, "N").death,
                Some(Occurred::Known { at: read.into() })
            );
        }
    }

    #[test]
    fn a_placeholder_message_time_is_no_time_and_the_next_one_is_read() {
        assert_eq!(message_time("00000101120000"), None);
        assert_eq!(message_time("00000000000000"), None);
        let text = ADT.replace("EVN|A28|20261021090000", "EVN|A28|00000101000000");
        assert_eq!(
            patient_from_adt(&text).unwrap().message_time,
            message_time("20261021090000")
        );
    }

    #[test]
    fn pid_8_distinguishes_other_unknown_and_an_unrecognised_code() {
        use AdministrativeSex::{Female, Male, Other, Unknown};
        for (sent, expected) in [
            ("M", Some(Male)),
            ("F", Some(Female)),
            ("O", Some(Other)),
            ("U", Some(Unknown)),
            ("A", Some(Unknown)),
            ("N", Some(Unknown)),
            ("X", None),
            ("", None),
        ] {
            let text = ADT.replace("19800314|F", &format!("19800314|{sent}"));
            let inbound = patient_from_adt(&text).unwrap();
            assert_eq!(inbound.patient.sex, expected, "{sent}");
            assert_eq!(
                inbound.warnings.iter().any(|w| w.contains("PID-8")),
                sent == "X",
                "{sent}"
            );
        }
    }

    #[test]
    fn a_bad_date_or_sex_is_left_blank_with_a_warning_not_guessed() {
        let text = ADT.replace("19800314|F", "March|X");
        let i = patient_from_adt(&text).unwrap();
        assert_eq!(i.patient.birth_date, None);
        assert_eq!(i.patient.sex, None);
        assert!(
            i.warnings.iter().any(|w| w.contains("PID-7")),
            "{:?}",
            i.warnings
        );
        assert!(
            i.warnings.iter().any(|w| w.contains("PID-8")),
            "{:?}",
            i.warnings
        );
    }

    #[test]
    fn an_authority_given_only_as_a_universal_id_is_an_authority() {
        let text = ADT.replace("M-1^^^LOCAL", "M-1^^^&1.2.840.1&ISO");
        let i = patient_from_adt(&text).unwrap();
        assert!(
            i.patient
                .identifiers
                .iter()
                .any(|x| x.system == "urn:hl7v2:1.2.840.1" && x.value == "M-1"),
            "{:?}",
            i.patient.identifiers
        );
    }

    #[test]
    fn a_phone_number_in_the_newer_components_is_read_beside_any_email() {
        let phones = |pid13: &str| {
            let mut segments: Vec<String> = ADT.split('\r').map(str::to_string).collect();
            for s in &mut segments {
                if s.starts_with("PID|") {
                    let mut f: Vec<&str> = s.split('|').collect();
                    f.resize(f.len().max(14), "");
                    f[13] = pid13;
                    *s = f.join("|");
                }
            }
            let read = patient_from_adt(&segments.join("\r")).unwrap();
            read.patient
                .telecom
                .into_iter()
                .map(|t| format!("{}={}", t.system, t.value))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            phones("^PRN^PH^^^^^^^^^+44 20 7946 0000"),
            ["phone=+44 20 7946 0000"]
        );
        assert_eq!(phones("^PRN^PH^^44^20^79460000"), ["phone=+44 20 79460000"]);
        assert_eq!(
            phones("020 7946 0000^PRN^PH^ann@example.org"),
            ["phone=020 7946 0000", "email=ann@example.org"]
        );
        // Some senders put the address in the first component too: it is one address, not a number.
        assert_eq!(
            phones("ann@example.org^NET^Internet^ann@example.org"),
            ["email=ann@example.org"]
        );
    }

    #[test]
    fn an_identifier_without_an_authority_is_skipped_with_a_warning() {
        let text = ADT.replace("M-1^^^LOCAL", "M-1");
        let i = patient_from_adt(&text).unwrap();
        assert_eq!(i.patient.identifiers.len(), 1);
        assert!(
            i.warnings
                .iter()
                .any(|w| w.contains("no assigning authority"))
        );
    }

    /// Whoever adds a word here adds it to the check for the records it may have mixed.
    #[test]
    fn the_data_check_looks_for_every_word() {
        let check = include_str!("../../../operations/data-checks/h-021-words-for-numbers.sql");
        for word in NO_NUMBER {
            assert!(check.contains(&format!("'{word}'")), "{word}");
        }
    }

    #[test]
    fn only_a_patients_number_is_read_as_one() {
        let read = |pid3: &str, site: &[&str]| {
            let site: Vec<String> = site.iter().map(|t| (*t).to_string()).collect();
            let text = ADT.replace("9434765919^^^NHS^NH~M-1^^^LOCAL", pid3);
            let i = patient_from_adt_with(&text, &site).unwrap();
            let skipped = i
                .warnings
                .iter()
                .filter(|w| w.contains("not read as a patient's number"))
                .count();
            let kept: Vec<String> = i
                .patient
                .identifiers
                .iter()
                .map(|x| format!("{}|{}", x.system, x.value))
                .collect();
            (kept, skipped)
        };
        // A record number, however it is marked, is stored as it always was.
        for pid3 in ["7^^^HOSP", "7^^^HOSP^MR", "7^^^HOSP^mr", "7^^^HOSP^MRN"] {
            assert_eq!(
                read(pid3, &[]),
                (vec!["urn:hl7v2:HOSP|7".to_string()], 0),
                "{pid3}"
            );
        }
        // Another number of the patient's carries its type, so equal digits are two identifiers.
        assert_eq!(
            read("7^^^HOSP^MR~7^^^HOSP^PI", &[]),
            (
                vec![
                    "urn:hl7v2:HOSP|7".to_string(),
                    "urn:hl7v2:HOSP:PI|7".to_string()
                ],
                0
            )
        );
        // A visit, an account, a subscriber's number and a code nobody listed are not read.
        for kind in ["VN", "AN", "MB", "MC", "vn", "XYZ"] {
            assert_eq!(
                read(&format!("7^^^HOSP^{kind}"), &[]),
                (vec![], 1),
                "{kind}"
            );
        }
        // The site's list replaces the ordinary one, and cannot bring in a visit or an account.
        assert_eq!(read("7^^^HOSP^XYZ", &["XYZ"]).0, ["urn:hl7v2:HOSP:XYZ|7"]);
        assert_eq!(read("7^^^HOSP^PI", &["XYZ"]), (vec![], 1));
        assert_eq!(read("7^^^HOSP^VN~8^^^HOSP^AN", &["VN", "AN"]), (vec![], 2));
        // No type, and the national number, do not depend on the list.
        assert_eq!(read("7^^^HOSP", &["XYZ"]).1, 0);
        for pid3 in [
            "9434765919^^^NHS^nh",
            "943 476 5919^^^nhs",
            "943 476 5919^^^^nh",
        ] {
            assert_eq!(
                read(pid3, &["XYZ"]),
                (vec![format!("{NATIONAL_NUMBER_SYSTEM}|9434765919")], 0),
                "{pid3}"
            );
        }
    }

    #[test]
    fn a_word_in_place_of_a_number_is_skipped_with_a_warning() {
        let read = |value: &str| {
            let text = ADT.replace("M-1^^^LOCAL", &format!("{value}^^^LOCAL"));
            let i = patient_from_adt(&text).unwrap();
            let said = i
                .warnings
                .iter()
                .any(|w| w.contains("in place of a number"));
            (i.patient.identifiers.len(), said)
        };
        for word in [
            "UNKNOWN",
            "unknown",
            "Unk.",
            "N/A",
            "Not known",
            "T.B.C.",
            "none",
            "pending",
            "0",
            "000000",
            "0-0",
            "-",
            "?",
        ] {
            assert_eq!(read(word), (1, true), "{word}");
        }
        for number in ["M-1", "NA-1", "10", "0001", "UNKNOWN1", "NEWMAN"] {
            assert_eq!(read(number), (2, false), "{number}");
        }
    }

    #[test]
    fn an_empty_repetition_does_not_hide_the_ones_after_it() {
        let whole = patient_from_adt(ADT).unwrap();
        for (from, to) in [
            ("9434765919^^^NHS^NH~M-1", "~9434765919^^^NHS^NH~M-1"),
            ("9434765919^^^NHS^NH~M-1", "9434765919^^^NHS^NH~~M-1"),
            (
                "9434765919^^^NHS^NH~M-1",
                "^^^LOCAL^MR~9434765919^^^NHS^NH~M-1",
            ),
            ("SMITH^ANN^MARIE", "~SMITH^ANN^MARIE"),
            ("SMITH^ANN^MARIE~", "SMITH^ANN^MARIE~~"),
            ("1 HIGH ST", "~1 HIGH ST"),
            ("01632 960001~", "~01632 960001~~"),
        ] {
            let text = ADT.replace(from, to);
            assert_ne!(text, ADT, "{from} is not in the message");
            let read = patient_from_adt(&text).unwrap();
            assert_eq!(read.patient, whole.patient, "{to}");
            assert!(!read.name_part_cleared, "{to}");
        }
        // A part cleared in the first name that was sent, wherever it stands.
        let text = ADT.replace("SMITH^ANN^MARIE", "~SMITH^ANN^\"\"");
        assert!(patient_from_adt(&text).unwrap().name_part_cleared);
    }

    #[test]
    fn the_name_now_comes_first_whatever_order_the_sender_uses() {
        let families = |pid5: &str| {
            let read = patient_from_adt(&ADT.replace("SMITH^ANN^MARIE~JONES^ANN", pid5)).unwrap();
            let names: Vec<String> = read
                .patient
                .names
                .iter()
                .filter_map(|n| n.family.clone())
                .collect();
            (names.join(" "), read.no_current_name)
        };
        for (pid5, names, none_now) in [
            ("JONES^ANN^^^^^M~SMITH^ANN^^^^^L", "SMITH JONES", false),
            ("JONES^ANN^^^^^m~SMITH^ANN", "SMITH JONES", false),
            (
                "JONES^ANN^^^^^A~OLD^ANN^^^^^B~SMITH^ANN^^^^^D",
                "SMITH JONES OLD",
                false,
            ),
            // Two that may both be the name now, or no types at all: the sender's order stands.
            ("SMITH^ANN^^^^^L~JONES^ANN^^^^^D", "SMITH JONES", false),
            ("SMITH^ANN~JONES^ANN", "SMITH JONES", false),
            ("SMITH^ANN^^^^^ZZ~JONES^ANN^^^^^L", "SMITH JONES", false),
            ("JONES^ANN^^^^^M", "JONES", true),
        ] {
            assert_eq!(families(pid5), (names.to_string(), none_now), "{pid5}");
        }
        for (pid5, cleared) in [
            ("JONES^\"\"^^^^^M~SMITH^ANN^^^^^L", false),
            ("JONES^ANN^^^^^M~SMITH^\"\"^^^^^L", true),
            ("\"\"~JONES^ANN^^^^^M", true),
            ("\"\"~SMITH^ANN", true),
        ] {
            let read = patient_from_adt(&ADT.replace("SMITH^ANN^MARIE~JONES^ANN", pid5)).unwrap();
            assert_eq!(read.name_part_cleared, cleared, "{pid5}");
        }
    }

    #[test]
    fn repetitions_past_the_most_that_are_read_are_said_and_not_dropped_unseen() {
        let many = |n: usize| {
            let numbers: Vec<String> = (1..=n).map(|i| format!("M-{i}^^^LOCAL")).collect();
            let text = ADT.replace("9434765919^^^NHS^NH~M-1^^^LOCAL", &numbers.join("~"));
            let read = patient_from_adt(&text).unwrap();
            let said = read.warnings.iter().any(|w| w.contains("PID-3 has"));
            (read.patient.identifiers.len(), said)
        };
        assert_eq!(many(MAX_REPETITIONS), (MAX_REPETITIONS, false));
        assert_eq!(many(21), (MAX_REPETITIONS, true));
    }

    #[test]
    fn escape_sequences_in_a_name_are_decoded() {
        let text = ADT.replace("SMITH^ANN^MARIE", "O'BRIEN \\T\\ SONS^ANN");
        let i = patient_from_adt(&text).unwrap();
        assert_eq!(i.patient.names[0].family.as_deref(), Some("O'BRIEN & SONS"));
    }

    #[test]
    fn a_control_character_written_as_an_escape_is_refused_not_passed_on() {
        // PostgreSQL cannot hold a NUL in text, so such a message was answered "please retry" for ever (AD-14).
        for (from, to) in [
            ("SMITH^ANN^MARIE", "SM\\X00\\ITH^ANN^MARIE"),
            ("SMITH^ANN^MARIE", "SMITH^A\\X07\\NN^MARIE"),
            ("9434765919", "94347\\X00\\65919"),
        ] {
            let text = ADT.replace(from, to);
            assert_ne!(text, ADT);
            match patient_from_adt(&text) {
                Err(Rejection::Invalid(why)) => {
                    assert!(why.contains(&CONTROL_CHARACTER.to_string()), "{why:?}");
                }
                other => panic!("{to}: {other:?}"),
            }
        }
    }

    #[test]
    fn a_character_that_was_lost_on_the_way_is_refused_not_stored() {
        // FH-11: `\XFC\` is a byte of the sender's own set, which the parser reads as UTF-8 and so replaces.
        for to in ["M\\XFC\\LLER^ANN", "M\u{fffd}LLER^ANN", "SMITH^REN\\XE9\\E"] {
            match patient_from_adt(&ADT.replace("SMITH^ANN^MARIE", to)) {
                Err(Rejection::Invalid(why)) => {
                    assert!(why.contains(&LOST_CHARACTER.to_string()), "{why:?}");
                }
                other => panic!("{to}: {other:?}"),
            }
        }
        // The same escape in UTF-8 is whole.
        let i = patient_from_adt(&ADT.replace("SMITH^ANN^MARIE", "M\\XC3BC\\LLER^ANN")).unwrap();
        assert_eq!(i.patient.names[0].family.as_deref(), Some("M\u{fc}LLER"));
    }

    #[test]
    fn the_services_identity_rules_still_apply() {
        // A bad national health number.
        let bad_number = ADT.replace("9434765919", "9434765910");
        assert!(
            matches!(patient_from_adt(&bad_number), Err(Rejection::Invalid(p)) if p.iter().any(|m| m.contains("modulus 11")))
        );
        // No family name.
        let nameless = ADT.replace("SMITH^ANN^MARIE~JONES^ANN", "");
        assert!(matches!(
            patient_from_adt(&nameless),
            Err(Rejection::Invalid(_))
        ));
        // No PID.
        let no_pid = "MSH|^~\\&|REG|C|EHR|H|20261021||ADT^A01|M2|P|2.5\rEVN|A01";
        assert_eq!(
            patient_from_adt(no_pid),
            Err(Rejection::Invalid(vec!["no PID segment".into()]))
        );
    }

    #[test]
    fn a_message_the_hl7_reader_cannot_read_is_refused_and_answered_ae_with_nothing_stored() {
        // hl7 0.6 no longer reads a message with no MSH-12 as v2.5. With that reading only advice, such a message would
        // be stored and answered `AE`.
        let unversioned = ADT.replace("|MSG1|P|2.5\r", "|MSG1|P|\r");
        assert_ne!(unversioned, ADT);
        let outcome = patient_from_adt(&unversioned);
        assert_eq!(
            outcome,
            Err(Rejection::Invalid(vec![
                "hl7 v2: MSH-12 (version ID) is missing or empty".into()
            ]))
        );
        let ack = acknowledgement(&unversioned, &outcome, "ACK9", "20261213000000").unwrap();
        assert!(ack.contains("MSA|AE|MSG1|"), "{ack}");
        // Kept for a person, it is `AR` ("do not resend"), though the reply is built by hand; never `AA`.
        let kept = Err(Rejection::Kept(vec!["kept".into()]));
        let ack = acknowledgement(&unversioned, &kept, "ACK9", "20261213000000").unwrap();
        assert!(ack.contains("MSA|AR|MSG1|"), "{ack}");
        let ack = acknowledgement(
            &unversioned,
            &Ok(patient_from_adt(ADT).unwrap()),
            "ACK9",
            "t",
        )
        .unwrap();
        assert!(ack.contains("MSA|AE|MSG1|"), "{ack}");
        // A release the reader does not know is refused too, and the value the sender wrote is not repeated.
        let odd = ADT.replace("|MSG1|P|2.5\r", "|MSG1|P|2.5beta\r");
        match patient_from_adt(&odd) {
            Err(Rejection::Invalid(why)) => {
                assert_eq!(why.len(), 1);
                assert!(why[0].contains("MSH-12"), "{why:?}");
                assert!(!why[0].contains("2.5beta"), "{why:?}");
            }
            other => panic!("{other:?}"),
        }
        // The same message with its version is still accepted.
        assert!(patient_from_adt(ADT).is_ok());
    }

    #[test]
    fn other_message_types_and_events_are_unsupported_and_garbage_is_not_hl7() {
        let oru = "MSH|^~\\&|LAB|L|EHR|H|20261021||ORU^R01|M3|P|2.5\rPID|1||1^^^X||A^B";
        assert!(matches!(
            patient_from_adt(oru),
            Err(Rejection::Unsupported(_))
        ));
        let discharge = ADT.replace("ADT^A28^ADT_A05", "ADT^A03");
        assert!(matches!(
            patient_from_adt(&discharge),
            Err(Rejection::Unsupported(_))
        ));
        assert!(matches!(
            patient_from_adt("hello"),
            Err(Rejection::NotHl7(_))
        ));
        assert!(matches!(patient_from_adt(""), Err(Rejection::NotHl7(_))));
    }

    #[test]
    fn each_outcome_gets_the_right_acknowledgement() {
        let ts = "20261021090001";
        let ok = patient_from_adt(ADT);
        let ack = acknowledgement(ADT, &ok, "ACK1", ts).unwrap();
        let parsed = er7::parse(&ack).unwrap();
        assert_eq!(parsed.query("MSA-1").unwrap().as_deref(), Some("AA"));
        assert_eq!(parsed.query("MSA-2").unwrap().as_deref(), Some("MSG1"));
        // The answer goes back where it came from.
        assert_eq!(parsed.query("MSH-5.1").unwrap().as_deref(), Some("REG"));
        assert_eq!(parsed.query("MSH-9.1").unwrap().as_deref(), Some("ACK"));

        let bad = ADT.replace("9434765919", "9434765910");
        let ack = acknowledgement(&bad, &patient_from_adt(&bad), "ACK2", ts).unwrap();
        let parsed = er7::parse(&ack).unwrap();
        assert_eq!(parsed.query("MSA-1").unwrap().as_deref(), Some("AE"));
        assert!(
            parsed
                .query("MSA-3")
                .unwrap()
                .unwrap()
                .contains("modulus 11")
        );

        let oru = "MSH|^~\\&|LAB|L|EHR|H|20261021||ORU^R01|M3|P|2.5\rPID|1";
        let ack = acknowledgement(oru, &patient_from_adt(oru), "ACK3", ts).unwrap();
        assert_eq!(
            er7::parse(&ack).unwrap().query("MSA-1").unwrap().as_deref(),
            Some("AR")
        );

        assert_eq!(
            acknowledgement("hello", &patient_from_adt("hello"), "ACK4", ts),
            None
        );
    }

    #[test]
    fn a_multiple_birth_is_read_only_where_the_message_says_so() {
        let several = |order| {
            Some(MultipleBirth {
                kind: BirthKind::Multiple,
                order,
            })
        };
        for (indicator, order, expected, warned) in [
            ("Y", "2", several(Some(2)), false),
            ("Y", "1", several(Some(1)), false),
            ("Y", "", several(None), false),
            ("", "3", several(Some(3)), false),
            // A baby born alone can be sent as the first, and N for everybody: neither says anything here.
            ("", "1", None, true),
            ("N", "", None, false),
            ("N", "1", None, true),
            ("N", "2", None, true),
            ("Y", "0", several(None), true),
            ("", "second", None, true),
            ("", "", None, false),
        ] {
            let mut warnings = Vec::new();
            let got = multiple_birth(indicator, order, &mut warnings);
            assert_eq!(got, expected, "{indicator:?} {order:?}");
            assert_eq!(
                !warnings.is_empty(),
                warned,
                "{indicator:?} {order:?} {warnings:?}"
            );
        }
        // In a whole message, where PID-13 is the last field that the example has.
        let twin = ADT.replace("^^^ann@example.org", "^^^ann@example.org|||||||||||Y|2");
        let read = patient_from_adt(&twin).unwrap();
        assert_eq!(read.patient.multiple_birth, several(Some(2)));
        assert_eq!(patient_from_adt(ADT).unwrap().patient.multiple_birth, None);
    }

    /// H-046. The early refusal path sees the message before a patient can be read.
    #[test]
    fn a_refused_message_is_checked_for_a_death_even_without_a_name() {
        let nameless = ADT.replace("SMITH^ANN^MARIE~JONES^ANN", "");
        let pipes = "|".repeat(16); // from PID-13 to PID-29
        for (date, indicator, reported) in [
            ("20261104", "N", true),
            ("", "Y", true),
            ("00000000", "Y", true),
            ("00000000", "N", false),
            ("\"\"", "", false),
            ("", "N", false),
        ] {
            let text = nameless.replace(
                "example.org\r",
                &format!("example.org{pipes}{date}|{indicator}\r"),
            );
            assert!(patient_from_adt(&text).is_err());
            assert_eq!(says_a_death(&text), reported, "{date:?} {indicator:?}");
        }
    }

    #[test]
    fn a_death_in_pid_29_or_30_is_read_as_a_report() {
        let message = |tail: &str| {
            format!(
                "MSH|^~\\&|REG|CLINIC|EHR|HOSP|20261021090000||ADT^A08^ADT_A01|C1|P|2.5\rEVN|A08|20261021090000\rPID|1||M1^^^LOCAL||Smith^Ann||19800314|F{tail}\r"
            )
        };
        let pipes = "|".repeat(21);
        let on = |at: &str| Occurred::Known { at: at.into() };
        let none = |reason: &str| Occurred::NotKnown {
            reason: reason.into(),
        };
        for (tail, death) in [
            (format!("{pipes}20261104"), on("2026-11-04")),
            (format!("{pipes}20261104|Y"), on("2026-11-04")),
            (format!("{pipes}20261104|N"), on("2026-11-04")),
            (format!("{pipes}202611"), on("2026-11")),
            (format!("{pipes}202611040930"), on("2026-11-04")),
            (format!("{pipes}|Y"), none("the message gave no date")),
            (format!("{pipes}soon|Y"), none(UNREADABLE_DEATH_DATE)),
        ] {
            assert_eq!(
                patient_from_adt(&message(&tail)).unwrap().death,
                Some(death)
            );
        }
        for tail in [
            String::new(),
            format!("{pipes}|N"),
            format!("{pipes}\"\"|\"\""),
        ] {
            assert_eq!(patient_from_adt(&message(&tail)).unwrap().death, None);
        }
        // A message that cannot be applied still says that it reported a death.
        let nameless = message(&format!("{pipes}20261104")).replace("Smith^Ann", "");
        match patient_from_adt(&nameless) {
            Err(Rejection::Invalid(why)) => assert!(why.contains(&DEATH_NOT_APPLIED.to_string())),
            other => panic!("{other:?}"),
        }
        // An event that is not handled, such as a discharge, says so too.
        let discharge = message(&format!("{pipes}20261104")).replace("ADT^A08", "ADT^A03");
        match patient_from_adt(&discharge) {
            Err(Rejection::Unsupported(why)) => assert!(why.contains(DEATH_NOT_APPLIED)),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn called_by_is_read_when_it_is_one_of_the_given_names() {
        let read = |name: &str| {
            let read = patient_from_adt(&ADT.replace("SMITH^ANN^MARIE~JONES^ANN", name)).unwrap();
            (read.patient.names[0].clone(), read.warnings)
        };
        // PID-5.3 holds every further given name; PID-5.15 is the one the person uses.
        let (name, warnings) = read("SMITH^JAMES^ROBERT LEE^^^^L^^^^^^^^Robert");
        assert_eq!(name.given, ["JAMES", "ROBERT", "LEE"]);
        assert_eq!(name.goes_by.as_deref(), Some("ROBERT"));
        assert!(!warnings.iter().any(|w| w.contains("called by")));
        // Left out, or taken away: nothing is said.
        for none in ["SMITH^JAMES^ROBERT", "SMITH^JAMES^ROBERT^^^^L^^^^^^^^\"\""] {
            let (name, warnings) = read(none);
            assert_eq!(name.goes_by, None, "{none}");
            assert!(!warnings.iter().any(|w| w.contains("called by")), "{none}");
        }
        // A nickname is not a given name: not read, and said without the name.
        let (name, warnings) = read("SMITH^JAMES^ROBERT^^^^L^^^^^^^^BOB");
        assert_eq!(name.goes_by, None);
        assert!(
            warnings
                .iter()
                .any(|w| w.contains("called by") && !w.contains("BOB")),
            "{warnings:?}"
        );
    }
}
