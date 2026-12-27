//! DB-gated (EH-18): every versioned record that a route changes with `expected_version` refuses a stale or skipped
//! one, and when many writers race on one version, one is stored and the rest are refused, leaving versions 1 to n
//! with no gap and no repeat. The census at the end holds the cases, and the named exemptions, to the served routes.

use axa_test::prelude::request_with;
use axum::http::StatusCode;
use electronic_health_record::app::App;
use electronic_health_record::clock;
use electronic_health_record::pool::Pool;
use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, PgPool, Row};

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

/// The routes that change a record by a version and have no case here yet, so the gap is written down. Adding a label
/// to an entry is not among them: it takes no expected version.
const NOT_COVERED: &[&str] = &[
    "/api/patients/{id}/assessments/{assessment_id}/entered-in-error",
    "/api/patients/{id}/referrals/{referral_id}/suspicion/outcome/entered-in-error",
    "/api/patients/{id}/results/{result_id}/sign-off",
    "/api/tokens/{token_id}/description",
    "/api/tokens/{token_id}/revoke",
    "/api/tasks/{task_id}/close",
    "/api/referrals/{referral_id}/acknowledge",
    "/api/referral-queue/{id}/clear",
    "/api/break-glass/reviews/{id}",
    "/api/patients/{id}/photo/withdraw",
];

/// Each route that changes an entry under a patient has a case above, or is named as not covered.
#[test]
fn every_route_that_changes_an_entry_has_a_case_or_is_named() {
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
        ];
        if !covered.contains(&shape)
            && !NOT_COVERED.contains(path)
            && !apart.contains(&shape.as_str())
            && !apart.contains(path)
        {
            missing.push((*path).to_string());
        }
    }
    assert!(missing.is_empty(), "{missing:#?}");
}
