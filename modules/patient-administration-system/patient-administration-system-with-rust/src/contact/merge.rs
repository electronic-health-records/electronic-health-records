//! Two merged people's communication profiles become one (FR-265, AD-30).
//!
//! The surviving record used to keep its own profile and drop the other, so a person who had asked for letters only
//! could be sent texts. Here needs are added together, what only one record says is kept, and paper wins over any other
//! preferred channel. Where the two differ and only one answer can be kept, the surviving record's stays, and the other
//! waits in `merge_conflicts` for a person to review with the patient ([`crate::needs_review`]).

use std::collections::BTreeMap;

use jiff::Timestamp;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::db::repositories::audit::{AuditLogRepository, UserContext};
use crate::db::row::RowExt;
use crate::db::sql::{Conn, FromRow, Row, Stmt, Txn};
use crate::{Error, Result};

/// The answers a merge did not keep, by field.
type Conflicts = BTreeMap<String, Vec<Value>>;

#[derive(Debug, Clone, Default, PartialEq)]
struct Mobile {
    number: String,
    verified: Option<(Timestamp, String)>,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
struct Alternate {
    name: Option<String>,
    relationship: Option<String>,
    phone_e164: Option<String>,
    email: Option<String>,
    is_carer: bool,
    is_emergency: bool,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
struct Interpreter {
    kind: String,
    language: Option<String>,
}

/// A profile, with what belongs together kept together.
#[derive(Debug, Clone, Default, PartialEq)]
struct Held {
    mobile: Option<Mobile>,
    alternate: Option<Alternate>,
    channel: Option<String>,
    language: Option<String>,
    interpreter: Option<Interpreter>,
    needs: Vec<String>,
    conflicts: Conflicts,
}

impl FromRow for Held {
    fn from_row(row: &Row) -> Result<Self> {
        let verified = row
            .col::<Option<Timestamp>>("mobile_verified_at")?
            .zip(row.col::<Option<String>>("mobile_verification_method")?);
        let alternate = Alternate {
            name: row.col("alternate_name")?,
            relationship: row.col("alternate_relationship")?,
            phone_e164: row.col("alternate_phone_e164")?,
            email: row.col("alternate_email")?,
            is_carer: row.col("alternate_is_carer")?,
            is_emergency: row.col("alternate_is_emergency")?,
        };
        let named = alternate.name.is_some()
            || alternate.relationship.is_some()
            || alternate.phone_e164.is_some()
            || alternate.email.is_some();
        let interpreter_language: Option<String> = row.col("interpreter_language")?;
        let conflicts = match row.col::<Option<Value>>("merge_conflicts")? {
            None => Conflicts::new(),
            Some(v) => serde_json::from_value(v)
                .map_err(|e| Error::internal(format!("merge_conflicts cannot be read: {e}")))?,
        };
        Ok(Self {
            mobile: row
                .col::<Option<String>>("mobile_e164")?
                .map(|number| Mobile { number, verified }),
            alternate: named.then_some(alternate),
            channel: row.col("preferred_channel")?,
            language: row.col("preferred_language")?,
            interpreter: row
                .col::<Option<String>>("interpreter_kind")?
                .map(|kind| Interpreter {
                    kind,
                    language: interpreter_language,
                }),
            needs: row.col("accessibility_needs")?,
            conflicts,
        })
    }
}

/// The one of two answers to keep: the surviving record's, or the only one there is. A different one is added to `conflicts`.
fn keep<T: PartialEq + serde::Serialize>(
    conflicts: &mut Conflicts,
    field: &str,
    target: Option<T>,
    source: Option<T>,
) -> Option<T> {
    match (target, source) {
        (Some(t), Some(s)) => {
            if t != s {
                not_kept(conflicts, field, json!(s));
            }
            Some(t)
        }
        (t, s) => t.or(s),
    }
}

fn not_kept(conflicts: &mut Conflicts, field: &str, answer: Value) {
    let answers = conflicts.entry(field.to_string()).or_default();
    if !answers.contains(&answer) {
        answers.push(answer);
    }
}

/// One profile from two.
fn merged(target: Held, source: Held) -> Held {
    let mut conflicts = target.conflicts;
    for (field, answers) in source.conflicts {
        for answer in answers {
            not_kept(&mut conflicts, &field, answer);
        }
    }
    let mobile = match (target.mobile, source.mobile) {
        (Some(t), Some(s)) if t.number == s.number => Some(Mobile {
            number: t.number,
            // The later check of the one number.
            verified: match (t.verified, s.verified) {
                (Some(a), Some(b)) => Some(if b.0 > a.0 { b } else { a }),
                (a, b) => a.or(b),
            },
        }),
        (Some(t), Some(s)) => {
            not_kept(&mut conflicts, "mobile_e164", json!(s.number));
            Some(t)
        }
        (t, s) => t.or(s),
    };
    // Paper is the stricter answer, whichever record gave it.
    let (first, second) = if source.channel.as_deref() == Some("print") {
        (source.channel, target.channel)
    } else {
        (target.channel, source.channel)
    };
    let channel = keep(&mut conflicts, "preferred_channel", first, second);
    let mut needs = target.needs;
    for need in source.needs {
        if !needs.contains(&need) {
            needs.push(need);
        }
    }
    Held {
        mobile,
        alternate: keep(
            &mut conflicts,
            "alternate_contact",
            target.alternate,
            source.alternate,
        ),
        channel,
        language: keep(
            &mut conflicts,
            "preferred_language",
            target.language,
            source.language,
        ),
        interpreter: keep(
            &mut conflicts,
            "interpreter",
            target.interpreter,
            source.interpreter,
        ),
        needs,
        conflicts,
    }
}

const FIELDS: &str = "mobile_e164, mobile_verified_at, mobile_verification_method, alternate_name, alternate_relationship, \
    alternate_phone_e164, alternate_email, alternate_is_carer, alternate_is_emergency, preferred_channel, \
    preferred_language, accessibility_needs, interpreter_kind, interpreter_language, merge_conflicts";

/// Make one profile of the two when both people have one, inside the merge's transaction. The needs are then due for
/// review if they changed or an answer was not kept. The audit row names the fields that differed, not what they said.
pub(crate) async fn merge_profiles(
    txn: &Txn,
    source: Uuid,
    target: Uuid,
    ctx: &UserContext,
) -> Result<()> {
    // Both in one order, so two merges that meet cannot wait for each other.
    txn.all(Stmt::new(
        "SELECT person_id FROM patient_communication_profiles WHERE person_id = ANY($1) ORDER BY person_id FOR UPDATE",
        [vec![source, target].into()],
    ))
    .await?;
    let read = async |person: Uuid| {
        txn.one_as::<Held>(Stmt::new(
            format!("SELECT {FIELDS} FROM patient_communication_profiles WHERE person_id = $1"),
            [person.into()],
        ))
        .await
    };
    let (Some(from), Some(into)) = (read(source).await?, read(target).await?) else {
        return Ok(());
    };
    let before = into.clone();
    let after = merged(into, from);
    let review = after.needs != before.needs || after.conflicts != before.conflicts;
    let fields: Vec<&String> = after.conflicts.keys().collect();
    let audited = json!({ "person_id": target, "not_kept": fields, "needs_review": review });
    let (mobile, verified) = match after.mobile {
        Some(m) => (Some(m.number), m.verified),
        None => (None, None),
    };
    let (verified_at, method) = verified.unzip();
    let (interpreter, interpreter_language) = match after.interpreter {
        Some(i) => (Some(i.kind), i.language),
        None => (None, None),
    };
    let alternate = after.alternate;
    let alt = alternate.as_ref();
    let conflicts = (!after.conflicts.is_empty()).then(|| json!(after.conflicts));
    txn.run(Stmt::new(
        "UPDATE patient_communication_profiles SET mobile_e164 = $2, mobile_verified_at = $3, \
           mobile_verification_method = $4, alternate_name = $5, alternate_relationship = $6, alternate_phone_e164 = $7, \
           alternate_email = $8, alternate_is_carer = $9, alternate_is_emergency = $10, preferred_channel = $11, \
           preferred_language = $12, accessibility_needs = $13, interpreter_kind = $14, interpreter_language = $15, \
           merge_conflicts = $16, needs_reviewed_at = CASE WHEN $17 THEN NULL ELSE needs_reviewed_at END, \
           needs_reviewed_by = CASE WHEN $17 THEN NULL ELSE needs_reviewed_by END, updated_at = now(), \
           updated_by = 'person-merge' WHERE person_id = $1",
        [
            target.into(),
            mobile.into(),
            verified_at.into(),
            method.into(),
            alt.and_then(|a| a.name.clone()).into(),
            alt.and_then(|a| a.relationship.clone()).into(),
            alt.and_then(|a| a.phone_e164.clone()).into(),
            alt.and_then(|a| a.email.clone()).into(),
            alt.is_some_and(|a| a.is_carer).into(),
            alt.is_some_and(|a| a.is_emergency).into(),
            after.channel.into(),
            after.language.into(),
            after.needs.into(),
            interpreter.into(),
            interpreter_language.into(),
            conflicts.into(),
            review.into(),
        ],
    ))
    .await?;
    txn.run(Stmt::new(
        "DELETE FROM patient_communication_profiles WHERE person_id = $1",
        [source.into()],
    ))
    .await?;
    AuditLogRepository::log(
        txn,
        "patient_communication_profiles",
        source,
        "upstream_person_merged",
        Some(json!({ "person_id": source })),
        Some(audited),
        ctx,
    )
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(second: i64) -> Timestamp {
        Timestamp::from_second(second).unwrap()
    }

    fn mobile(number: &str, verified: Option<i64>) -> Option<Mobile> {
        Some(Mobile {
            number: number.into(),
            verified: verified.map(|s| (at(s), "staff".into())),
        })
    }

    #[test]
    fn what_one_record_says_and_the_other_does_not_is_kept_and_is_no_conflict() {
        let full = Held {
            mobile: mobile("+447700900111", Some(5)),
            alternate: Some(Alternate {
                name: Some("A".into()),
                relationship: None,
                phone_e164: None,
                email: None,
                is_carer: true,
                is_emergency: false,
            }),
            channel: Some("sms".into()),
            language: Some("cy".into()),
            interpreter: Some(Interpreter {
                kind: "bsl".into(),
                language: None,
            }),
            needs: vec!["audio".into()],
            conflicts: Conflicts::new(),
        };
        assert_eq!(merged(Held::default(), full.clone()), full);
        assert_eq!(merged(full.clone(), Held::default()), full);
        assert_eq!(merged(full.clone(), full.clone()), full);
    }

    #[test]
    fn paper_wins_from_either_side_and_the_other_channel_is_shown() {
        let of = |channel: &str| Held {
            channel: Some(channel.into()),
            ..Held::default()
        };
        for (target, source) in [("print", "sms"), ("sms", "print")] {
            let one = merged(of(target), of(source));
            assert_eq!(one.channel.as_deref(), Some("print"));
            assert_eq!(one.conflicts["preferred_channel"], [json!("sms")]);
        }
    }

    #[test]
    fn one_number_keeps_its_later_check_and_a_second_number_is_not_lost() {
        let of = |number: &str, verified| Held {
            mobile: mobile(number, verified),
            ..Held::default()
        };
        for (a, b) in [
            (Some(5), Some(9)),
            (Some(9), Some(5)),
            (None, Some(9)),
            (Some(9), None),
        ] {
            let one = merged(of("+447700900111", a), of("+447700900111", b));
            assert_eq!(one, of("+447700900111", Some(9)));
        }
        let two = merged(of("+447700900111", None), of("+447700900222", Some(9)));
        assert_eq!(two.mobile, mobile("+447700900111", None));
        assert_eq!(two.conflicts["mobile_e164"], [json!("+447700900222")]);
    }

    #[test]
    fn a_second_merge_adds_to_what_already_waits_and_repeats_nothing() {
        let of = |language: &str, waiting: &[&str]| Held {
            language: Some(language.into()),
            conflicts: if waiting.is_empty() {
                Conflicts::new()
            } else {
                let answers = waiting.iter().map(|w| json!(w)).collect();
                Conflicts::from([("preferred_language".into(), answers)])
            },
            ..Held::default()
        };
        let one = merged(of("cy", &["pl"]), of("fr", &["pl", "ur"]));
        assert_eq!(
            one.conflicts["preferred_language"],
            [json!("pl"), json!("ur"), json!("fr")]
        );
    }
}
