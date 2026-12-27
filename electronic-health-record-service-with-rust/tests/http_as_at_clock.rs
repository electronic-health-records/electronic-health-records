//! DB-gated (EH-19, H-068): a read of the record as at a time, when two versions carry one instant or the later
//! version carries an earlier time, as after the database's clock steps back. The later version is shown.
//!
//! The times are planted: each entry's latest version is copied as the next version with a chosen time, which the
//! append-only triggers allow. Every list that has an as-at route is read, and the census at the end holds the
//! cases to the routes the service serves.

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
    vec![("DB_URL", url), ("EHR_REQUIRE_AUTH", "false")]
}

/// One list with an as-at route: its path, its version table, the table's id column, and a body that records one
/// entry.
struct Case {
    path: &'static str,
    table: &'static str,
    id_column: &'static str,
    body: Value,
}

fn cases() -> Vec<Case> {
    let case = |path, table, id_column, body| Case {
        path,
        table,
        id_column,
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
            "referrals",
            "referral_versions",
            "referral_id",
            json!({ "referral": { "recipient": "Cardiology outpatients", "reason": "chest pain",
                "question": "Is this cardiac?", "priority": "urgent" } }),
        ),
    ]
}

/// Copy the latest version of the patient's entry as the next version, `seconds` after that version's time (before it
/// when negative).
async fn plant(db: &PgPool, case: &Case, patient: &str, seconds: f64) {
    let (table, id) = (case.table, case.id_column);
    let sql = format!(
        "INSERT INTO {table} SELECT (jsonb_populate_record(NULL::{table}, to_jsonb(v) || jsonb_build_object( \
         'version', v.version + 1, 'recorded_at', v.recorded_at + make_interval(secs => $1)))).* \
         FROM {table} v WHERE v.patient_id = $2::uuid ORDER BY v.{id}, v.version DESC LIMIT 1"
    );
    let done = sqlx::query(AssertSqlSafe(sql))
        .bind(seconds)
        .bind(patient)
        .execute(db)
        .await
        .unwrap_or_else(|e| panic!("{table}: {e}"));
    assert_eq!(done.rows_affected(), 1, "{table}");
}

/// The version shown for the entry `id`, wherever it sits in the answer.
fn version_shown(answer: &Value, id: &str) -> Option<i64> {
    match answer {
        Value::Object(map) => map
            .get("version")
            .and_then(Value::as_i64)
            .filter(|_| map.values().any(|v| v.as_str() == Some(id)))
            .or_else(|| map.values().find_map(|v| version_shown(v, id))),
        Value::Array(list) => list.iter().find_map(|v| version_shown(v, id)),
        _ => None,
    }
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn of_equal_or_earlier_times_the_later_version_is_the_one_shown_as_at_a_time() {
    request_with::<App, _, _>(&settings(), |server, ctx| async move {
        let db = ctx.pool();
        let family = format!(
            "Stepped{}",
            uuid::Uuid::new_v4()
                .simple()
                .to_string()
                .chars()
                .map(|c| char::from(b'a' + c.to_digit(16).unwrap_or(0) as u8))
                .collect::<String>()
        );
        let made = server
            .post("/api/patients")
            .json(&json!({ "patient": { "names": [{ "family": family, "given": [] }] },
                "override_reason": "test setup" }))
            .await;
        assert_eq!(made.status_code(), StatusCode::CREATED, "{}", made.text());
        let patient = made.json::<Value>()["id"].as_str().unwrap().to_string();

        for case in cases() {
            let list = format!("/api/patients/{patient}/{}", case.path);
            let made = server.post(&list).json(&case.body).await;
            assert_eq!(made.status_code(), StatusCode::CREATED, "{}: {}", case.path, made.text());
            let entry = made.json::<Value>()["id"].as_str().unwrap().to_string();
            // Version 1's time, as the database has it.
            let first: String = sqlx::query(AssertSqlSafe(format!(
                "SELECT to_char(recorded_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.US\"Z\"') AS t \
                 FROM {} WHERE patient_id = $1::uuid",
                case.table
            )))
            .bind(&patient)
            .fetch_one(&db)
            .await
            .unwrap_or_else(|e| panic!("{}: {e}", case.table))
            .try_get("t")
            .unwrap();
            // The database's clock wrote it and the service's clock says what is in the future; where the database's
            // is a little ahead (HO-3, spec/as-at), wait until the service's has passed the time.
            let written = clock::parse_rfc3339(&first).unwrap();
            for _ in 0..500 {
                if jiff::Timestamp::now() > written {
                    break;
                }
                tokio::time::sleep(std::time::Duration::from_millis(10)).await;
            }
            let shown = async |time: &str| {
                let r = server.get(&format!("{list}/as-at?time={time}")).await;
                assert_eq!(r.status_code(), StatusCode::OK, "{}: {time}: {}", case.path, r.text());
                version_shown(&r.json::<Value>(), &entry)
            };
            assert_eq!(shown(&first).await, Some(1), "{}: one version", case.path);

            // The same instant.
            plant(&db, &case, &patient, 0.0).await;
            assert_eq!(shown(&first).await, Some(2), "{}: equal times", case.path);

            // A clock that stepped back an hour: the later version still wins at the earlier version's time,
            // and it is what there was at its own.
            plant(&db, &case, &patient, -3600.0).await;
            assert_eq!(shown(&first).await, Some(3), "{}: an earlier time", case.path);
            let stepped = clock::rfc3339_micros(
                clock::parse_rfc3339(&first).unwrap() - jiff::SignedDuration::from_mins(30),
            );
            assert_eq!(shown(&stepped).await, Some(3), "{}: between the two", case.path);
        }
    })
    .await;
}

/// Each as-at route under a patient has a case above.
#[test]
fn every_as_at_route_has_a_case() {
    let mut served: Vec<&str> = electronic_health_record::routes::TABLE
        .iter()
        .filter_map(|(_, path, ..)| {
            path.strip_prefix("/api/patients/{id}/")
                .and_then(|p| p.strip_suffix("/as-at"))
        })
        .collect();
    served.sort_unstable();
    let mut covered: Vec<&str> = cases().iter().map(|c| c.path).collect();
    covered.sort_unstable();
    assert_eq!(served, covered);
}
