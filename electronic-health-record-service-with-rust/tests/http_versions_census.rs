//! DB-gated (EH-18): every versioned record that a route changes with `expected_version` refuses a stale or skipped
//! one, and when many writers race on one version, one is stored and the rest are refused, leaving versions 1 to n
//! with no gap and no repeat. A change that is made once (a sign-off, a review, a clearance, a merge) is raced the
//! same way. The census at the end holds the cases to the served routes.

use authentication_verifier::test_idp::{AUDIENCE, REALM, TestIdp};
use axa_test::prelude::request_with;
use axum::http::{HeaderName, HeaderValue, StatusCode};
use electronic_health_record::app::App;
use electronic_health_record::pool::Pool;
use electronic_health_record::task_rules::Event;
use electronic_health_record::tasks_store::Source;
use electronic_health_record::{clock, feed_queue, task_rules, tasks_store};
use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, PgPool, Row};
use std::collections::{BTreeMap, BTreeSet};

fn settings() -> Vec<(&'static str, &'static str)> {
    // Leaked on purpose: a test process is short, and `request_with` wants settings that outlive the call.
    let url: &'static str = Box::leak(
        std::env::var("DB_URL")
            .expect("DB_URL must be set for --ignored tests")
            .into_boxed_str(),
    );
    // More than one connection, so that the racing writers really are in the database together.
    vec![
        ("DB_URL", url),
        ("EHR_REQUIRE_AUTH", "false"),
        ("DB_MAX_CONNECTIONS", "8"),
        // A place where a refusal may be declined, so that there is a declined one to step.
        ("EHR_DISCLOSURE_RULES_FILE", considered()),
    ]
}

fn considered() -> &'static str {
    let path = std::env::temp_dir().join(format!("ehr-versions-{}.toml", std::process::id()));
    std::fs::write(
        &path,
        "[pack]\nid = \"t\"\nplace = \"Test\"\nlaw_as_of = \"2026-11-27\"\n[[rule]]\nkey = \"strength\"\nvalue = \"considered\"\nsource = \"test\"\n",
    )
    .unwrap();
    Box::leak(path.to_string_lossy().into_owned().into_boxed_str())
}

/// How a case changes its entry.
#[derive(Clone, Copy, PartialEq)]
enum How {
    /// `PUT` to the entry, with the record, the expected version and a reason.
    Put,
    /// A referral's next step. With login off the caller is the referrer, whose one step here is to ask for a
    /// cancellation, so the writers race on the first change.
    Event,
    /// An adjustment's review, which repeats.
    Review,
}

struct Case {
    /// The list's path under the patient.
    path: &'static str,
    table: &'static str,
    id_column: &'static str,
    how: How,
    /// The body that records one entry.
    body: Value,
}

fn cases() -> Vec<Case> {
    let case = |path, table, id_column, body: Value| Case {
        path,
        table,
        id_column,
        how: match path {
            "referrals" => How::Event,
            "adjustments" => How::Review,
            _ => How::Put,
        },
        body,
    };
    let entry = |record: Value| json!({ "record": record, "reason": "r" });
    let an_hour_ago =
        clock::rfc3339_offset(jiff::Timestamp::now() - jiff::SignedDuration::from_hours(1));
    vec![
        case(
            "allergies",
            "allergy_versions",
            "allergy_id",
            json!({ "allergy": { "substance": "penicillin", "category": "medication", "criticality": "high",
                "reaction": "rash", "onset": "2020", "status": "active" }, "reason": "r" }),
        ),
        case(
            "problems",
            "problem_versions",
            "problem_id",
            entry(json!({ "title": "Asthma", "certainty": "confirmed", "status": "active" })),
        ),
        case(
            "relative-history",
            "relative_history_versions",
            "entry_id",
            entry(
                json!({ "genetic": "half-sibling", "line": "maternal", "environment": "never", "sex": "female",
                "member": 2, "condition": "Asthma", "presence": "present", "onset_age": 12, "source": "patient",
                "status": "recorded" }),
            ),
        ),
        case(
            "vaccinations",
            "vaccination_versions",
            "vaccination_id",
            entry(
                json!({ "outcome": "given", "vaccine": "a polio vaccine", "against": ["polio"],
                "on": "2026-02-01", "evidence": "seen-in-a-record", "status": "recorded" }),
            ),
        ),
        case(
            "nutrition-assessments",
            "nutrition_versions",
            "nutrition_id",
            entry(
                json!({ "assessed_on": "2026-02-01", "weight_kg": 60.5, "weight_how": "measured",
                "height_not_known_because": "in bed", "muscle": "not-assessed", "reduced_intake": "yes",
                "inflammation": "not-assessed", "status": "recorded" }),
            ),
        ),
        case(
            "fluid-entries",
            "fluid_versions",
            "fluid_id",
            entry(
                json!({ "at": "2026-02-01T08:00:00Z", "since": "2026-02-01T02:00:00Z", "route": "urine",
                "volume_ml": 250.5, "how": "estimated", "status": "recorded" }),
            ),
        ),
        case(
            "compatibility-typing",
            "typing_versions",
            "typing_id",
            entry(
                json!({ "finding": { "kind": "hla", "locus": "DRB1", "alleles": ["15:01", "04:01"],
                    "release": "3.60.0" }, "laboratory": "Histocompatibility laboratory", "sample": "S1",
                "collected_at": "2026-11-20T09:00:00Z", "status": "reported" }),
            ),
        ),
        case(
            "treatment-refusals",
            "treatment_refusal_versions",
            "refusal_id",
            json!({ "refusal": { "kind": "spoken-now", "treatment": "blood products", "if_life_at_risk": "not-stated",
                "form": { "written": "no", "signed": "no", "witnessed": "no", "seen": "not-seen" },
                "said_by": "patient", "identity": "certain", "state": "stands" } }),
        ),
        case(
            "implants",
            "implant_versions",
            "implant_id",
            json!({ "implant": { "device": "QUOKKA pacemaker", "site": "left chest", "implanted_on": "2024-03-14",
                "mri": "conditional", "mri_conditions": "1.5 T only", "source": "implant card" } }),
        ),
        case(
            "adjustments",
            "adjustment_versions",
            "adjustment_id",
            json!({ "code": "interpreter-spoken", "note": "Polish", "review_by": "2099-01-01", "reason": "r" }),
        ),
        case(
            "observations",
            "observation_versions",
            "observation_id",
            json!({ "observation": { "code": "8867-4", "value": 70.0, "unit": "/min",
                "effective_at": an_hour_ago, "status": "final" } }),
        ),
        case(
            "results",
            "result_versions",
            "result_id",
            json!({ "result": { "test": "Serum potassium", "value": "5.9", "unit": "mmol/L",
                "reference_range": "3.5-5.3", "interpretation": "abnormal", "status": "final",
                "issued": "2026-11-09T09:00:00Z", "performer": "Pathology" } }),
        ),
        case(
            "consents",
            "consent_versions",
            "consent_id",
            json!({ "consent": { "kind": "general", "status": "active", "provisions": [{ "effect": "permit" }] } }),
        ),
        case(
            "relationships",
            "relationship_versions",
            "relationship_id",
            json!({ "relationship": { "subject": "0c4f1e2a-0000-4000-8000-0000000000c2", "kind": "care-team",
                "status": "active" } }),
        ),
        case(
            "referrals",
            "referral_versions",
            "referral_id",
            json!({ "referral": { "recipient": "Cardiology outpatients", "reason": "chest pain",
                "question": "Is this cardiac?", "priority": "urgent" } }),
        ),
    ]
}

/// The request that changes the entry, expecting it to be at `expected`.
fn change(case: &Case, list: &str, entry: &str, expected: i64) -> (&'static str, String, Value) {
    match case.how {
        How::Put => {
            let mut body = case.body.clone();
            body["expected_version"] = json!(expected);
            body["reason"] = json!("changed");
            // A final result is changed only as amended or corrected.
            if case.path == "results" {
                body["result"]["status"] = json!("corrected");
            }
            ("PUT", format!("{list}/{entry}"), body)
        }
        How::Review => (
            "PUT",
            format!("{list}/{entry}"),
            json!({ "action": "review", "expected_version": expected, "review_by": "2099-02-01", "reason": "r" }),
        ),
        How::Event => (
            "POST",
            format!("{list}/{entry}/events"),
            json!({ "event": "request-cancel", "expected_version": expected, "note": "no longer needed" }),
        ),
    }
}

/// With the record at `current`: a stale version (someone else has written since) and a skipped one (it does not
/// exist yet) are refused, and of six writers who expect `current` at once, one is stored.
async fn race<F>(name: &str, send: &F, current: i64, refusal: StatusCode, wrong: &mut Vec<String>)
where
    F: AsyncFn(i64) -> (StatusCode, String),
{
    for expected in [current - 1, 7] {
        let refused = send(expected).await;
        if refused.0 != refusal {
            wrong.push(format!("{name} expecting {expected}: {refused:?}"));
        }
    }
    let (a, b, c, d, e, f) = tokio::join!(
        send(current),
        send(current),
        send(current),
        send(current),
        send(current),
        send(current)
    );
    let answers = [a, b, c, d, e, f];
    let stored = answers.iter().filter(|x| x.0.is_success()).count();
    let other = |x: &(StatusCode, String)| !x.0.is_success() && x.0 != refusal;
    if stored != 1 || answers.iter().any(other) {
        wrong.push(format!("{name} racing: {answers:?}"));
    }
}

async fn versions(db: &PgPool, table: &str, id_column: &str, entry: &str) -> Vec<i32> {
    sqlx::query(AssertSqlSafe(format!(
        "SELECT version FROM {table} WHERE {id_column} = $1::uuid ORDER BY version"
    )))
    .bind(entry)
    .fetch_all(db)
    .await
    .unwrap_or_else(|e| panic!("{table}: {e}"))
    .iter()
    .map(|r| r.try_get("version").unwrap())
    .collect()
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn a_stale_or_skipped_version_is_refused_and_racing_writers_leave_no_gap_and_no_repeat() {
    request_with::<App, _, _>(&settings(), |server, ctx| async move {
        let db = ctx.pool();
        let family = format!(
            "Raced{}",
            uuid::Uuid::new_v4()
                .simple()
                .to_string()
                .chars()
                .map(|c| char::from(b'a' + c.to_digit(16).unwrap_or(0) as u8))
                .collect::<String>()
        );
        let made = server
            .post("/api/patients")
            .json(
                &json!({ "patient": { "names": [{ "family": family, "given": [] }] },
                "override_reason": "test setup" }),
            )
            .await;
        assert_eq!(made.status_code(), StatusCode::CREATED, "{}", made.text());
        let patient = made.json::<Value>()["id"].as_str().unwrap().to_string();
        let mut wrong: Vec<String> = Vec::new();

        for case in cases() {
            let list = format!("/api/patients/{patient}/{}", case.path);
            let made = server.post(&list).json(&case.body).await;
            assert_eq!(
                made.status_code(),
                StatusCode::CREATED,
                "{}: {}",
                case.path,
                made.text()
            );
            let entry = made.json::<Value>()["id"].as_str().unwrap().to_string();
            let send = async |expected: i64| {
                let (method, url, body) = change(&case, &list, &entry, expected);
                let r = if method == "PUT" {
                    server.put(&url).json(&body).await
                } else {
                    server.post(&url).json(&body).await
                };
                (r.status_code(), r.text())
            };

            // The version the writers race on: the one an entry has after a first change, or, for a step that can be
            // taken once, the one it starts with.
            let current = if case.how == How::Event { 1 } else { 2 };
            if current == 2 {
                let first = send(1).await;
                assert!(first.0.is_success(), "{}: {first:?}", case.path);
            }
            race(case.path, &send, current, StatusCode::CONFLICT, &mut wrong).await;
            let kept = versions(&db, case.table, case.id_column, &entry).await;
            let expected: Vec<i32> = (1..=i32::try_from(current).unwrap() + 1).collect();
            if kept != expected {
                wrong.push(format!("{} versions: {kept:?}", case.path));
            }
        }

        // The patient record itself: identity, which everything else hangs on.
        let url = format!("/api/patients/{patient}");
        let send = async |expected: i64| {
            let r = server
                .put(&url)
                .json(&json!({ "patient": { "names": [{ "family": family, "given": ["Ann"] }] },
                    "expected_version": expected, "reason": "r" }))
                .await;
            (r.status_code(), r.text())
        };
        race("patient", &send, 1, StatusCode::CONFLICT, &mut wrong).await;
        let kept = versions(&db, "patient_versions", "patient_id", &patient).await;
        if kept != [1, 2] {
            wrong.push(format!("patient versions: {kept:?}"));
        }

        // The "no known allergies" statement, for someone with no allergy recorded.
        let made = server
            .post("/api/patients")
            .json(&json!({ "patient": { "names": [{ "family": format!("{family}none"), "given": [] }] },
                "override_reason": "test setup" }))
            .await;
        assert_eq!(made.status_code(), StatusCode::CREATED, "{}", made.text());
        let other = made.json::<Value>()["id"].as_str().unwrap().to_string();
        let url = format!("/api/patients/{other}/allergy-statement");
        let send = async |expected: i64| {
            let r = server
                .put(&url)
                .json(&json!({ "none_known": true, "expected_version": expected, "reason": "asked" }))
                .await;
            (r.status_code(), r.text())
        };
        let first = send(0).await;
        assert!(first.0.is_success(), "allergy statement: {first:?}");
        race("allergy statement", &send, 1, StatusCode::CONFLICT, &mut wrong).await;
        let kept = versions(&db, "allergy_assertion_versions", "patient_id", &other).await;
        if kept != [1, 2] {
            wrong.push(format!("allergy statement versions: {kept:?}"));
        }

        // The hazard register, which belongs to no patient.
        let made = server
            .post("/api/hazards")
            .json(&json!({ "title": "t", "severity": 4, "likelihood": 2 }))
            .await;
        assert_eq!(made.status_code(), StatusCode::CREATED, "{}", made.text());
        let hazard = made.json::<Value>()["id"].as_str().unwrap().to_string();
        let url = format!("/api/hazards/{hazard}");
        let send = async |expected: i64| {
            let r = server
                .put(&url)
                .json(&json!({ "expected_version": expected, "event": "control", "text": "a check" }))
                .await;
            (r.status_code(), r.text())
        };
        race("hazard", &send, 1, StatusCode::CONFLICT, &mut wrong).await;
        let kept = versions(&db, "hazard_versions", "hazard_id", &hazard).await;
        if kept != [1, 2] {
            wrong.push(format!("hazard versions: {kept:?}"));
        }

        // Who speaks for the person: one entry each.
        let url = format!("/api/patients/{patient}/speakers");
        let speaker = json!({ "role": "parent", "name": "a parent", "paper": "original",
            "seen_by": "ward clerk", "views": [{ "about": "blood", "says": "agrees" }] });
        let made = server.post(&url).json(&json!({ "speaker": speaker })).await;
        assert_eq!(made.status_code(), StatusCode::CREATED, "{}", made.text());
        let entry = made.json::<Value>()["id"].as_str().unwrap().to_string();
        let one = format!("{url}/{entry}");
        let send = async |expected: i64| {
            let r = server
                .put(&one)
                .json(&json!({ "speaker": speaker, "expected_version": expected }))
                .await;
            (r.status_code(), r.text())
        };
        race("speaker", &send, 1, StatusCode::CONFLICT, &mut wrong).await;
        let kept = versions(&db, "speaker_versions", "speaker_id", &entry).await;
        if kept != [1, 2] {
            wrong.push(format!("speaker versions: {kept:?}"));
        }

        // The photograph, whose version is the record's own and is asked for in the address.
        let url = format!("/api/patients/{patient}/photo");
        let send = async |expected: i64| {
            let png = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 1, 2, 3];
            let r = server
                .put(&format!("{url}?expected_version={expected}&reason=r"))
                .content_type("image/png")
                .bytes(png.to_vec().into())
                .await;
            (r.status_code(), r.text())
        };
        let first = send(0).await;
        assert!(first.0.is_success(), "photo: {first:?}");
        race("photo", &send, 1, StatusCode::CONFLICT, &mut wrong).await;
        let kept = versions(&db, "patient_photos", "patient_id", &patient).await;
        if kept != [1, 2] {
            wrong.push(format!("photo versions: {kept:?}"));
        }

        // A request to amend the record, decided once.
        let observed = server
            .post(&format!("/api/patients/{patient}/observations"))
            .json(&json!({ "observation": { "code": "8867-4", "value": 71.0, "unit": "/min",
                "effective_at": "2026-10-26T09:30:00Z", "status": "final" }, "reason": "r" }))
            .await;
        assert_eq!(observed.status_code(), StatusCode::CREATED, "{}", observed.text());
        let target = observed.json::<Value>()["id"].clone();
        let url = format!("/api/patients/{patient}/amendments");
        let made = server
            .post(&url)
            .json(&json!({ "kind": "Observation", "target_id": target, "version": 1, "text": "not mine" }))
            .await;
        assert_eq!(made.status_code(), StatusCode::CREATED, "{}", made.text());
        let entry = made.json::<Value>()["id"].as_str().unwrap().to_string();
        let one = format!("{url}/{entry}");
        let send = async |expected: i64| {
            let r = server
                .put(&one)
                .json(&json!({ "expected_version": expected, "step": "withdraw" }))
                .await;
            (r.status_code(), r.text())
        };
        race("amendment", &send, 1, StatusCode::CONFLICT, &mut wrong).await;
        let kept = versions(&db, "amendment_versions", "amendment_id", &entry).await;
        if kept != [1, 2] {
            wrong.push(format!("amendment versions: {kept:?}"));
        }

        // A watch-list entry, ended once.
        let url = format!("/api/patients/{patient}/watch-list");
        let made = server.post(&url).json(&json!({ "entry": { "reason": "r" } })).await;
        assert_eq!(made.status_code(), StatusCode::CREATED, "{}", made.text());
        let entry = made.json::<Value>()["id"].as_str().unwrap().to_string();
        let one = format!("{url}/{entry}");
        let send = async |expected: i64| {
            let r = server
                .put(&one)
                .json(&json!({ "expected_version": expected, "end_reason": "no longer" }))
                .await;
            (r.status_code(), r.text())
        };
        race("watch list", &send, 1, StatusCode::CONFLICT, &mut wrong).await;
        let kept = versions(&db, "watch_entry_versions", "entry_id", &entry).await;
        if kept != [1, 2] {
            wrong.push(format!("watch list versions: {kept:?}"));
        }

        // What is suspected on a referral.
        let made = server
            .post(&format!("/api/patients/{patient}/referrals"))
            .json(&json!({ "referral": { "recipient": "Colorectal clinic", "reason": "bleeding",
                "question": "please assess", "priority": "urgent" } }))
            .await;
        assert_eq!(made.status_code(), StatusCode::CREATED, "{}", made.text());
        let referral = made.json::<Value>()["id"].as_str().unwrap().to_string();
        let url = format!("/api/patients/{patient}/referrals/{referral}/suspicion");
        let suspicion = json!({ "condition": "Suspected cancer", "point_of_suspicion": "2026-11-09T09:30:00Z",
            "source": "clinician", "by": "Dr Gwen Hughes",
            "grounds": { "kind": "criterion", "detail": "unexplained bleeding" }, "patient_told": "not-told",
            "pathway": "suspected-cancer-wales", "pathway_version": 1 });
        let made = server.post(&url).json(&json!({ "suspicion": suspicion })).await;
        assert_eq!(made.status_code(), StatusCode::CREATED, "{}", made.text());
        // Each writer says something different: a change that changes nothing is refused for that alone.
        let writers = std::sync::atomic::AtomicU32::new(0);
        let send = async |expected: i64| {
            let n = writers.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let mut changed = suspicion.clone();
            changed["condition"] = json!(format!("Suspected cancer, wording {n}"));
            let r = server
                .put(&url)
                .json(&json!({ "suspicion": changed, "expected_version": expected, "reason": "r" }))
                .await;
            (r.status_code(), r.text())
        };
        race("suspicion", &send, 1, StatusCode::CONFLICT, &mut wrong).await;
        let kept = versions(&db, "referral_suspicion_versions", "referral_id", &referral).await;
        if kept != [1, 2] {
            wrong.push(format!("suspicion versions: {kept:?}"));
        }

        // Records that are stepped by a route of their own, each stepped once.
        let consent = server
            .post(&format!("/api/patients/{patient}/consents"))
            .json(&json!({ "consent": { "kind": "general", "status": "active",
                "provisions": [{ "effect": "deny", "purposes": ["research"] }] } }))
            .await;
        assert_eq!(consent.status_code(), StatusCode::CREATED, "{}", consent.text());
        let consent = consent.json::<Value>()["id"].clone();
        let in_error = json!({ "reason": "written on the wrong record" });
        let stepped = [
            (
                "asking-now",
                "asking_now_versions",
                "record_id",
                json!({ "asked": { "offered": "admission",
                    "explained": { "risks": "yes", "benefits": "yes", "alternatives": "not-known" },
                    "refused": "to stay", "told_may_change_mind": "yes", "in_private": "no",
                    "leaving_against_advice": false, "written": "yes", "signed": "no", "witnessed": "no",
                    "at": "2026-11-26T09:00:00Z", "by": "Dr A" } }),
                "entered-in-error",
                in_error.clone(),
            ),
            (
                "decision-ability",
                "decision_ability_versions",
                "judgement_id",
                json!({ "judgement": { "about": "a treatment", "at": "2026-11-26T09:00:00Z", "conscious": "yes",
                    "communicates": "speaks", "decides": "can", "help_given": ["time"], "because": "explained back",
                    "by": "Dr A" } }),
                "entered-in-error",
                in_error.clone(),
            ),
            (
                "declined-refusals",
                "declined_refusal_versions",
                "decline_id",
                json!({ "consent_id": consent, "declined": { "by": "Dr F", "ground": "risk-to-another",
                    "because": "someone at risk", "told_at": "2026-11-27T09:00:00Z", "told_how": "in person",
                    "complain_to": "the privacy officer" } }),
                "entered-in-error",
                in_error.clone(),
            ),
            (
                "disclosures",
                "disclosure_versions",
                "disclosure_id",
                json!({ "disclosure": { "what": "a summary", "to": "the police", "why": "a serious crime",
                    "basis": "public-interest", "compelled": false, "decided_by": "Dr F",
                    "disclosed_at": "2026-12-03T09:00:00Z", "told": "not-yet",
                    "not_told_because": "it would prejudice the investigation", "review_on": "2027-03-01" } }),
                "told",
                json!({ "told_at": "2026-12-04T09:00:00Z" }),
            ),
            (
                "disclosures",
                "disclosure_versions",
                "disclosure_id",
                json!({ "disclosure": { "what": "a letter", "to": "the coroner", "why": "an inquest",
                    "basis": "court-order", "compelled": true, "decided_by": "Dr F",
                    "disclosed_at": "2026-12-01T09:00:00Z", "told": "yes", "told_at": "2026-12-02T09:00:00Z" } }),
                "entered-in-error",
                in_error,
            ),
        ];
        for (path, table, id_column, body, step, ask) in stepped {
            let list = format!("/api/patients/{patient}/{path}");
            let made = server.post(&list).json(&body).await;
            assert_eq!(made.status_code(), StatusCode::CREATED, "{path}: {}", made.text());
            let entry = made.json::<Value>()["id"].as_str().unwrap().to_string();
            let url = format!("{list}/{entry}/{step}");
            let send = async |expected: i64| {
                let mut ask = ask.clone();
                ask["expected_version"] = json!(expected);
                let r = server.post(&url).json(&ask).await;
                (r.status_code(), r.text())
            };
            race(path, &send, 1, StatusCode::CONFLICT, &mut wrong).await;
            let kept = versions(&db, table, id_column, &entry).await;
            if kept != [1, 2] {
                wrong.push(format!("{path} {step} versions: {kept:?}"));
            }
        }

        // A statement that someone has died, stepped once. Last: it is about a person of its own.
        let url = format!("/api/patients/{other}/death/assertions");
        let made = server
            .post(&url)
            .json(&json!({ "source": "family-member",
                "occurred": { "kind": "not-known", "reason": "not given" }, "reason": "r" }))
            .await;
        assert_eq!(made.status_code(), StatusCode::CREATED, "{}", made.text());
        let entry = made.json::<Value>()["id"].as_str().unwrap().to_string();
        let one = format!("{url}/{entry}");
        let send = async |expected: i64| {
            let r = server
                .put(&one)
                .json(&json!({ "expected_version": expected, "to": "withdrawn-in-error", "reason": "r" }))
                .await;
            (r.status_code(), r.text())
        };
        race("death assertion", &send, 1, StatusCode::CONFLICT, &mut wrong).await;
        let kept = versions(&db, "death_assertion_versions", "assertion_id", &entry).await;
        if kept != [1, 2] {
            wrong.push(format!("death assertion versions: {kept:?}"));
        }

        // The patient again, through FHIR, where the version expected is in If-Match.
        let url = format!("/fhir/R4/Patient/{patient}");
        let resource = server.get(&url).await;
        assert_eq!(resource.status_code(), StatusCode::OK, "{}", resource.text());
        let resource = resource.json::<Value>();
        let send = async |expected: i64| {
            let r = server
                .put(&url)
                .add_header("if-match", format!("W/\"{expected}\""))
                .content_type("application/fhir+json")
                .bytes(resource.to_string().into_bytes().into())
                .await;
            (r.status_code(), r.text())
        };
        race("FHIR patient", &send, 2, StatusCode::PRECONDITION_FAILED, &mut wrong).await;
        let kept = versions(&db, "patient_versions", "patient_id", &patient).await;
        if kept != [1, 2, 3] {
            wrong.push(format!("FHIR patient versions: {kept:?}"));
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    })
    .await;
}

fn bearer(token: &str) -> (HeaderName, HeaderValue) {
    (
        HeaderName::from_static("authorization"),
        HeaderValue::from_str(&format!("Bearer {token}")).unwrap(),
    )
}

/// Six writers at once: one is stored and each of the others is answered with one of `refusals`.
async fn once<F>(name: &str, send: F, refusals: &[StatusCode], wrong: &mut Vec<String>)
where
    F: AsyncFn() -> (StatusCode, String),
{
    let (a, b, c, d, e, f) = tokio::join!(send(), send(), send(), send(), send(), send());
    let answers = [a, b, c, d, e, f];
    let stored = answers.iter().filter(|x| x.0.is_success()).count();
    let other = |x: &(StatusCode, String)| !x.0.is_success() && !refusals.contains(&x.0);
    if stored != 1 || answers.iter().any(other) {
        wrong.push(format!("{name} racing: {answers:?}"));
    }
}

async fn count(db: &PgPool, table: &str, column: &str, id: &str) -> i64 {
    sqlx::query(AssertSqlSafe(format!(
        "SELECT count(*)::bigint AS n FROM {table} WHERE {column}::text = $1"
    )))
    .bind(id)
    .fetch_one(db)
    .await
    .unwrap_or_else(|e| panic!("{table}: {e}"))
    .get("n")
}

/// The changes that need somebody signed in: a team's role, an owner, a second person. Each refuses a stale or
/// skipped version where it takes one, and of six writers at once one is stored.
#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn the_changes_made_by_a_signed_in_person_are_made_once() {
    const CLINICIAN: &str = "0c4f1e2a-0000-4000-8000-0000000018c1";
    const NURSE: &str = "0c4f1e2a-0000-4000-8000-0000000018e1";
    let idp = TestIdp::start().await;
    let roles = [
        "clinical-admin",
        "clinician",
        "nurse",
        "integrator",
        "auditor",
    ];
    let map: Value = roles
        .iter()
        .map(|r| ((*r).to_string(), json!({ "role": [r] })))
        .collect();
    let role_map = map.to_string();
    let mut settings = settings();
    settings.retain(|(k, _)| *k != "EHR_REQUIRE_AUTH");
    let (url, realm, audiences) = (idp.base_url.clone(), REALM, AUDIENCE);
    settings.extend([
        ("EHR_REQUIRE_AUTH", "true"),
        ("EHR_KEYCLOAK_URL", &*Box::leak(url.into_boxed_str())),
        ("EHR_KEYCLOAK_REALM", realm),
        ("EHR_KEYCLOAK_AUDIENCES", audiences),
        (
            "EHR_KEYCLOAK_ROLE_MAP",
            &*Box::leak(role_map.into_boxed_str()),
        ),
    ]);
    let token = |role: &str, sub: &str| {
        bearer(&idp.token(|c| {
            c["realm_access"] = json!({ "roles": [role] });
            c["sub"] = json!(sub);
        }))
    };
    let admin = token("clinical-admin", "0c4f1e2a-0000-4000-8000-0000000018a1");
    let clinician = token("clinician", CLINICIAN);
    let stranger = token("clinician", "0c4f1e2a-0000-4000-8000-0000000018c2");
    let nurse = token("nurse", NURSE);
    let integrator = token("integrator", "0c4f1e2a-0000-4000-8000-0000000018d1");
    let auditor = token("auditor", "0c4f1e2a-0000-4000-8000-0000000018f1");

    request_with::<App, _, _>(&settings, |server, ctx| async move {
        let db = ctx.pool();
        let mut wrong: Vec<String> = Vec::new();
        let post = async |who: &(HeaderName, HeaderValue), url: &str, body: Value| {
            let r = server
                .post(url)
                .add_header(who.0.clone(), who.1.clone())
                .json(&body)
                .await;
            (r.status_code(), r.text())
        };
        let made = async |who: &(HeaderName, HeaderValue), url: &str, body: Value| {
            let (status, text) = post(who, url, body).await;
            assert!(status.is_success(), "{url}: {status} {text}");
            serde_json::from_str::<Value>(&text).unwrap()
        };
        let id_of = |v: &Value| v["id"].as_str().unwrap_or_else(|| panic!("{v}")).to_string();
        let tag = uuid::Uuid::new_v4().simple().to_string();
        let letters: String = tag
            .chars()
            .map(|c| char::from(b'a' + c.to_digit(16).unwrap_or(0) as u8))
            .collect();
        let person = async |family: String| {
            let v = made(
                &admin,
                "/api/patients",
                json!({ "patient": { "names": [{ "family": family, "given": [] }] },
                    "override_reason": "test setup" }),
            )
            .await;
            id_of(&v)
        };
        let patient = person(format!("Signed{letters}")).await;
        for subject in [CLINICIAN, NURSE] {
            made(
                &admin,
                &format!("/api/patients/{patient}/relationships"),
                json!({ "relationship": { "subject": subject, "kind": "care-team", "status": "active" },
                    "reason": "test" }),
            )
            .await;
        }
        let base = format!("/api/patients/{patient}");

        // An assessment entered in error.
        let done = made(
            &nurse,
            &format!("{base}/assessments"),
            json!({ "assessment": { "form": "skin-check", "form_version": 1, "answers": [
                { "question": "intact", "value": true }, { "question": "redness", "value": false }] } }),
        )
        .await;
        let id = id_of(&done);
        let url = format!("{base}/assessments/{id}/entered-in-error");
        let send = async |expected: i64| {
            post(&clinician, &url, json!({ "expected_version": expected, "reason": "r" })).await
        };
        race("assessment", &send, 1, StatusCode::CONFLICT, &mut wrong).await;
        let kept = versions(&db, "assessment_versions", "assessment_id", &id).await;
        if kept != [1, 2] {
            wrong.push(format!("assessment versions: {kept:?}"));
        }

        // A result signed: signing twice is one signature, so each writer is answered with it.
        let filed = made(
            &clinician,
            &format!("{base}/results"),
            json!({ "result": { "test": "Serum potassium", "value": "5.9", "unit": "mmol/L",
                "status": "final", "issued": "2026-11-09T09:00:00Z", "performer": "Pathology" } }),
        )
        .await;
        let id = id_of(&filed);
        let url = format!("{base}/results/{id}/sign-off");
        for expected in [0, 7] {
            let refused = post(&clinician, &url, json!({ "version": expected })).await;
            if refused.0 != StatusCode::CONFLICT {
                wrong.push(format!("sign-off of version {expected}: {refused:?}"));
            }
        }
        let sign = async || post(&clinician, &url, json!({ "version": 1 })).await;
        let (a, b, c, d, e, f) = tokio::join!(sign(), sign(), sign(), sign(), sign(), sign());
        let answers = [a, b, c, d, e, f];
        let new = answers.iter().filter(|x| x.0 == StatusCode::CREATED).count();
        if new != 1 || answers.iter().any(|x| !x.0.is_success()) {
            wrong.push(format!("sign-off racing: {answers:?}"));
        }
        if count(&db, "result_signoffs", "result_id", &id).await != 1 {
            wrong.push("sign-off: more than one signature".into());
        }

        // An API token described, then revoked.
        let issued = made(
            &admin,
            "/api/tokens",
            json!({ "name": format!("raced-{tag}"), "scopes": ["referral-queue:create"],
                "expires_in_days": 1 }),
        )
        .await;
        let id = issued["id"]
            .as_str()
            .or_else(|| issued["token_id"].as_str())
            .unwrap_or_else(|| panic!("{issued}"))
            .to_string();
        let url = format!("/api/tokens/{id}/description");
        let writers = std::sync::atomic::AtomicU32::new(0);
        let send = async |expected: i64| {
            let n = writers.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            post(
                &admin,
                &url,
                json!({ "expected_version": expected, "description": format!("wording {n}") }),
            )
            .await
        };
        race("token description", &send, 1, StatusCode::CONFLICT, &mut wrong).await;
        let url = format!("/api/tokens/{id}/revoke");
        let stale = post(&admin, &url, json!({ "expected_version": 1, "reason": "r" })).await;
        if stale.0 != StatusCode::CONFLICT {
            wrong.push(format!("revoke expecting 1: {stale:?}"));
        }
        once(
            "token revoke",
            async || post(&admin, &url, json!({ "expected_version": 2, "reason": "r" })).await,
            // A loser that reads after the winner is told that the token is revoked.
            &[StatusCode::CONFLICT, StatusCode::UNPROCESSABLE_ENTITY],
            &mut wrong,
        )
        .await;
        let kept = versions(&db, "api_token_versions", "token_id", &id).await;
        if kept != [1, 2, 3] {
            wrong.push(format!("token versions: {kept:?}"));
        }

        // A team's task closed.
        let rules = task_rules::parse(
            r#"
[[rule]]
id = "raced-review"
version = 1
title = "Review the result"
approved_by = "A Clinician"
approved_on = "2026-11-18"
event = "result-filed"
[rule.source]
author = "test"
evidence = "not-known"
evidence_on = "not-known"
population = "test"
limits = "not-known"
predictive = "no"
[rule.task]
team = "clinician"
title = "Review the result"
due_working_days = 1
late_reminder = "skip"
"#,
            "test",
        )
        .unwrap();
        let mut conn = db.acquire().await.unwrap();
        let task = tasks_store::create_from_event(
            &mut conn,
            &rules,
            Event::ResultFiled,
            &BTreeMap::new(),
            &patient,
            &Source { kind: "result".into(), id: format!("raced-{tag}"), version: None },
            jiff::civil::date(2026, 11, 18),
            &BTreeSet::new(),
        )
        .await
        .unwrap()
        .remove(0);
        drop(conn);
        let url = format!("/api/tasks/{}/close", task.id);
        let close = |expected: i64| json!({ "expected_version": expected, "status": "done", "reason": "r" });
        for expected in [0, 7] {
            let refused = post(&clinician, &url, close(expected)).await;
            if refused.0 != StatusCode::CONFLICT {
                wrong.push(format!("task close expecting {expected}: {refused:?}"));
            }
        }
        once(
            "task close",
            async || post(&clinician, &url, close(1)).await,
            &[StatusCode::CONFLICT, StatusCode::UNPROCESSABLE_ENTITY],
            &mut wrong,
        )
        .await;
        let kept = versions(&db, "task_versions", "task_id", &task.id).await;
        if kept != [1, 2] {
            wrong.push(format!("task versions: {kept:?}"));
        }

        // The photograph withdrawn.
        let photo = format!("{base}/photo");
        let png = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 1, 2, 3];
        let put = server
            .put(&format!("{photo}?expected_version=0&reason=r"))
            .add_header(admin.0.clone(), admin.1.clone())
            .content_type("image/png")
            .bytes(png.to_vec().into())
            .await;
        assert!(put.status_code().is_success(), "{}", put.text());
        let send = async |expected: i64| {
            let url = format!("{photo}/withdraw?expected_version={expected}&reason=r");
            post(&admin, &url, Value::Null).await
        };
        race("photo withdraw", &send, 1, StatusCode::CONFLICT, &mut wrong).await;
        let kept = versions(&db, "patient_photos", "patient_id", &patient).await;
        if kept != [1, 2] {
            wrong.push(format!("photo withdraw versions: {kept:?}"));
        }

        // A referral the recipient declined, seen by its sender; a message nobody could match, cleared.
        let sent = made(
            &clinician,
            &format!("{base}/referrals"),
            json!({ "referral": { "recipient": "Colorectal clinic", "reason": "bleeding",
                "question": "please assess", "priority": "urgent" } }),
        )
        .await;
        let referral = id_of(&sent);
        made(
            &integrator,
            "/api/referral-messages",
            json!({ "referral_ref": referral, "event": "decline", "note": "n", "message": "m" }),
        )
        .await;
        let url = format!("/api/referrals/{referral}/acknowledge");
        for expected in [1, 7] {
            let refused = post(&clinician, &url, json!({ "version": expected })).await;
            if refused.0 != StatusCode::CONFLICT {
                wrong.push(format!("acknowledge of version {expected}: {refused:?}"));
            }
        }
        once(
            "acknowledge",
            async || post(&clinician, &url, json!({ "version": 2 })).await,
            &[StatusCode::CONFLICT],
            &mut wrong,
        )
        .await;
        if count(&db, "referral_acknowledgements", "referral_id", &referral).await != 1 {
            wrong.push("acknowledge: not one row".into());
        }
        let queued = made(
            &integrator,
            "/api/referral-messages",
            json!({ "event": "outcome", "note": "n", "message": format!("unmatched {tag}") }),
        )
        .await;
        let id = queued["queue_id"].as_str().unwrap().to_string();
        let url = format!("/api/referral-queue/{id}/clear");
        once(
            "queue clear",
            async || post(&admin, &url, json!({ "how": "dismissed", "reason": "r" })).await,
            &[StatusCode::CONFLICT],
            &mut wrong,
        )
        .await;
        if count(&db, "referral_unmatched_clearances", "unmatched_id", &id).await != 1 {
            wrong.push("queue clear: not one row".into());
        }

        // What is suspected, ended; and the ending marked entered in error.
        let suspicion = format!("{base}/referrals/{referral}/suspicion");
        made(
            &clinician,
            &suspicion,
            json!({ "suspicion": { "condition": "Suspected cancer",
                "point_of_suspicion": "2026-11-09T09:30:00Z", "source": "clinician", "by": "Dr G",
                "grounds": { "kind": "criterion", "detail": "unexplained bleeding" },
                "patient_told": "not-told", "pathway": "suspected-cancer-wales", "pathway_version": 1 } }),
        )
        .await;
        let url = format!("{suspicion}/outcome");
        let end = |expected: i64| {
            json!({ "outcome": { "kind": "ruled-out", "by": "Dr B", "detail": "normal colonoscopy" },
                "expected_version": expected })
        };
        for expected in [0, 7] {
            let refused = post(&clinician, &url, end(expected)).await;
            if refused.0 != StatusCode::CONFLICT {
                wrong.push(format!("outcome expecting {expected}: {refused:?}"));
            }
        }
        once(
            "outcome",
            async || post(&clinician, &url, end(1)).await,
            &[StatusCode::CONFLICT, StatusCode::UNPROCESSABLE_ENTITY],
            &mut wrong,
        )
        .await;
        if count(&db, "referral_suspicion_outcomes", "referral_id", &referral).await != 1 {
            wrong.push("outcome: not one row".into());
        }
        let url = format!("{suspicion}/outcome/entered-in-error");
        for seq in [0, 7] {
            let refused = post(&clinician, &url, json!({ "seq": seq, "reason": "r" })).await;
            if refused.0 != StatusCode::CONFLICT {
                wrong.push(format!("outcome in error, seq {seq}: {refused:?}"));
            }
        }
        once(
            "outcome in error",
            async || post(&clinician, &url, json!({ "seq": 1, "reason": "r" })).await,
            &[StatusCode::CONFLICT],
            &mut wrong,
        )
        .await;
        if count(&db, "referral_suspicion_outcome_errors", "referral_id", &referral).await != 1 {
            wrong.push("outcome in error: not one row".into());
        }

        // An emergency grant reviewed by someone else.
        let grant = made(
            &stranger,
            &format!("{base}/break-glass"),
            json!({ "reason": "collapsed", "emergency": { "threat": "life", "time_to_harm": "minutes",
                "can_be_asked": "no" } }),
        )
        .await;
        let id = id_of(&grant);
        let url = format!("/api/break-glass/reviews/{id}");
        let review = async || {
            let r = server
                .post(&url)
                .add_header(auditor.0.clone(), auditor.1.clone())
                .add_header(
                    HeaderName::from_static("x-purpose-of-use"),
                    HeaderValue::from_static("audit"),
                )
                .json(&json!({ "outcome": "appropriate", "note": "n" }))
                .await;
            (r.status_code(), r.text())
        };
        once(
            "break-glass review",
            review,
            &[StatusCode::CONFLICT],
            &mut wrong,
        )
        .await;
        if count(&db, "break_glass_reviews", "grant_id", &id).await != 1 {
            wrong.push("break-glass review: not one row".into());
        }

        // A refused feed message closed.
        let control = format!("raced-{tag}");
        let refused = feed_queue::record(
            &db,
            feed_queue::New {
                agent: "raced-feed",
                peer: None,
                event: "A08",
                control_id: &control,
                kind: feed_queue::Kind::Conflict,
                reasons: &["r".to_string()],
                message: &control,
            },
        )
        .await
        .unwrap();
        let url = format!("/api/feed/refusals/{}/resolve", refused.id);
        once(
            "feed refusal resolve",
            async || post(&admin, &url, json!({ "outcome": "dismissed", "reason": "r" })).await,
            &[StatusCode::CONFLICT],
            &mut wrong,
        )
        .await;
        if count(&db, "feed_refusal_resolutions", "refusal_id", &refused.id).await != 1 {
            wrong.push("feed refusal: not one row".into());
        }

        // Two records joined, and parted again. There is no version to send: a second join or parting is refused.
        let source = person(format!("Doubled{letters}")).await;
        let ask = json!({ "source": source, "reason": "r" });
        for step in ["merge", "unmerge"] {
            let url = format!("{base}/{step}");
            once(
                step,
                async || post(&admin, &url, ask.clone()).await,
                &[StatusCode::CONFLICT, StatusCode::UNPROCESSABLE_ENTITY],
                &mut wrong,
            )
            .await;
        }
        let kept: Vec<i32> = sqlx::query(
            "SELECT version FROM patient_link_versions WHERE source_patient_id = $1::uuid ORDER BY version",
        )
        .bind(&source)
        .fetch_all(&db)
        .await
        .unwrap()
        .iter()
        .map(|r| r.get("version"))
        .collect();
        if kept != [1, 2] {
            wrong.push(format!("link versions: {kept:?}"));
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    })
    .await;
}

/// Each route that changes an entry has a case above.
#[test]
fn every_route_that_changes_an_entry_has_a_case() {
    let covered: Vec<String> = cases()
        .iter()
        .map(|c| match c.how {
            How::Event => format!("/api/patients/{{id}}/{}/{{}}/events", c.path),
            _ => format!("/api/patients/{{id}}/{}/{{}}", c.path),
        })
        .collect();
    let mut missing = Vec::new();
    for (method, path, ..) in electronic_health_record::routes::TABLE {
        let step = [
            "/events",
            "/entered-in-error",
            "/told",
            "/sign-off",
            "/description",
            "/revoke",
            "/close",
            "/acknowledge",
            "/clear",
            "/withdraw",
            "/reviews/{id}",
            "/outcome",
            "/resolve",
            "/merge",
            "/unmerge",
        ]
        .iter()
        .any(|end| path.ends_with(end));
        let changes = *method == "PUT" || (*method == "POST" && step);
        if !changes {
            continue;
        }
        // The last parameter is the entry's id, whatever the route calls it.
        let shape = path
            .split('/')
            .enumerate()
            .map(|(n, part)| {
                if n > 3 && part.starts_with('{') {
                    "{}"
                } else {
                    part
                }
            })
            .collect::<Vec<_>>()
            .join("/");
        // Raced above, outside the list cases.
        let apart = [
            "/api/patients/{id}",
            "/api/patients/{id}/allergy-statement",
            "/api/patients/{id}/speakers/{}",
            "/api/patients/{id}/photo",
            "/api/patients/{id}/amendments/{}",
            "/api/patients/{id}/watch-list/{}",
            "/api/patients/{id}/referrals/{}/suspicion",
            "/api/patients/{id}/death/assertions/{}",
            "/api/hazards/{hazard_id}",
            "/fhir/R4/Patient/{id}",
            "/api/patients/{id}/asking-now/{}/entered-in-error",
            "/api/patients/{id}/decision-ability/{}/entered-in-error",
            "/api/patients/{id}/declined-refusals/{}/entered-in-error",
            "/api/patients/{id}/disclosures/{}/told",
            "/api/patients/{id}/disclosures/{}/entered-in-error",
            // Raced by somebody signed in.
            "/api/patients/{id}/assessments/{}/entered-in-error",
            "/api/patients/{id}/referrals/{}/suspicion/outcome",
            "/api/patients/{id}/referrals/{}/suspicion/outcome/entered-in-error",
            "/api/patients/{id}/results/{}/sign-off",
            "/api/tokens/{token_id}/description",
            "/api/tokens/{token_id}/revoke",
            "/api/tasks/{task_id}/close",
            "/api/referrals/{referral_id}/acknowledge",
            "/api/referral-queue/{id}/clear",
            "/api/break-glass/reviews/{id}",
            "/api/patients/{id}/photo/withdraw",
            "/api/feed/refusals/{id}/resolve",
            "/api/patients/{id}/merge",
            "/api/patients/{id}/unmerge",
        ];
        if !covered.contains(&shape) && !apart.contains(&shape.as_str()) && !apart.contains(path) {
            missing.push((*path).to_string());
        }
    }
    assert!(missing.is_empty(), "{missing:#?}");
}
