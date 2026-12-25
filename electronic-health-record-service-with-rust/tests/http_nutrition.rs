//! DB-gated, through the real router (EM-3): a nutrition assessment is recorded whole or refused; an empty list is
//! `not-recorded`; a change is a new version; what the published criteria say is worked out from each assessment as recorded,
//! names what nobody looked at, and covers no child; a nurse records and does not mark one entered in error; the audit trail
//! holds no word or number of it.
//!
//! ```text
//! DB_URL=postgres://loco:loco@localhost:5543/electronic_health_record_test \
//!   cargo test --test main http_nutrition:: -- --ignored --test-threads=1
//! ```

use axa_test::prelude::request_with;
use axum::http::StatusCode;
use electronic_health_record::app::App;
use electronic_health_record::pool::Pool;
use serde_json::{Value, json};
use sqlx::Row;

fn letters() -> String {
    let mut n = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let mut s = String::new();
    while n > 0 {
        s.push((b'a' + (n % 26) as u8) as char);
        n /= 26;
    }
    s
}

fn settings() -> Vec<(&'static str, &'static str)> {
    let url: &'static str = Box::leak(
        std::env::var("DB_URL")
            .expect("DB_URL must be set for --ignored tests")
            .into_boxed_str(),
    );
    vec![("DB_URL", url), ("EHR_REQUIRE_AUTH", "false")]
}

/// 9.1 percent lost in 91 days, and eating less.
fn assessment() -> Value {
    json!({ "assessed_on": "2026-02-01", "weight_kg": 61.37, "weight_how": "measured", "height_cm": 171.3,
        "earlier": { "kg": 67.5, "on": "2025-11-02", "how": "measured" }, "reference": "general",
        "muscle": "not-reduced", "reduced_intake": "yes", "inflammation": "not-assessed",
        "screening": { "tool": "QUOKKA tool", "result": "WOMBAT two", "found": "at-risk" }, "status": "recorded" })
}

async fn register(server: &axa_test::prelude::TestServer, born: &str) -> String {
    let made = server
        .post("/api/patients")
        .json(&json!({ "patient": { "names": [{ "family": format!("nu{}", letters()), "given": ["G"] }], "birth_date": born },
            "override_reason": "test setup" }))
        .await;
    assert_eq!(made.status_code(), StatusCode::CREATED, "{}", made.text());
    made.json::<Value>()["id"].as_str().unwrap().to_string()
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn an_assessment_is_recorded_whole_and_the_criteria_say_only_what_was_looked_at() {
    request_with::<App, _, _>(&settings(), |server, ctx| async move {
        let pid = register(&server, "1980-05-05").await;
        let list = format!("/api/patients/{pid}/nutrition-assessments");
        let criteria = format!("{list}/criteria");
        let read = async |url: &str| {
            let r = server.get(url).await;
            assert_eq!(r.status_code(), StatusCode::OK, "{url}: {}", r.text());
            r.json::<Value>()
        };

        let empty = read(&list).await;
        assert_eq!((&empty["entries"], &empty["summary"]["state"]), (&json!([]), &json!("not-recorded")));
        let none = read(&criteria).await;
        assert_eq!((&none["assessments"], &none["basis"]), (&json!([]), &json!("each-assessment-as-recorded")));
        assert_eq!((&none["source"]["reviewed_by"], &none["source"]["from_age_years"]), (&Value::Null, &json!(18)));

        // No weight and no reason; a height in metres; a word that is not one: each refused, nothing kept.
        for (field, value) in [("weight_kg", Value::Null), ("height_cm", json!(1.713)), ("muscle", json!("thin"))] {
            let mut bad = assessment();
            bad[field] = value;
            let r = server.post(&list).json(&json!({ "record": bad })).await;
            assert!(r.status_code().is_client_error(), "{field}: {}", r.text());
        }
        assert_eq!(read(&list).await["entries"], json!([]));

        let r = server.post(&list).json(&json!({ "record": assessment() })).await;
        assert_eq!(r.status_code(), StatusCode::CREATED, "{}", r.text());
        let id = r.json::<Value>()["id"].as_str().unwrap().to_string();
        assert_eq!(read(&list).await["entries"][0]["record"], assessment(), "what was sent is what is kept");
        let said = read(&criteria).await["assessments"][0].clone();
        assert_eq!((&said["id"], &said["version"], &said["age_years"]), (&json!(id), &json!(1), &json!(45)));
        assert_eq!((&said["outcome"], &said["stage"]), (&json!("met"), &json!("moderate")));
        assert_eq!((&said["bmi"], &said["low_bmi"], &said["inflammation"]), (&json!(20.91), &json!("no"), &json!("unknown")));
        assert_eq!(said["weight_change"], json!({ "state": "changed", "percent": -9.1, "days": 91, "estimated": false }));

        // Nobody asked how the person was eating after all: a new version, and the answer is unknown and says what is missing.
        let mut less = assessment();
        less["reduced_intake"] = json!("not-assessed");
        let one = format!("{list}/{id}");
        let change = json!({ "record": less, "expected_version": 1, "reason": "it was another person" });
        assert_eq!(server.put(&one).json(&change).await.status_code(), StatusCode::OK);
        assert_eq!(server.put(&one).json(&change).await.status_code(), StatusCode::CONFLICT);
        let said = read(&criteria).await["assessments"][0].clone();
        assert_eq!((&said["outcome"], &said["stage"], &said["version"]), (&json!("unknown"), &Value::Null, &json!(2)));
        assert_eq!(said["missing"], json!(["reduced-intake", "inflammation"]));

        // Entered in error: it stays in the list, and the criteria say nothing of it.
        less["status"] = json!("entered-in-error");
        let r = server
            .put(&one)
            .json(&json!({ "record": less, "expected_version": 2, "reason": "the wrong person" }))
            .await;
        assert_eq!(r.status_code(), StatusCode::OK, "{}", r.text());
        let shown = read(&list).await;
        assert_eq!((shown["entries"].as_array().unwrap().len(), &shown["summary"]["state"]), (1, &json!("not-recorded")));
        assert_eq!(read(&criteria).await["assessments"], json!([]));

        // The table refuses a change made around the service.
        let changed = sqlx::query("UPDATE nutrition_versions SET author = 'x' WHERE nutrition_id = $1::uuid")
            .bind(&id)
            .execute(&ctx.pool())
            .await;
        assert!(changed.is_err());

        // The audit trail holds ids, versions and states; never a weight, a height, the tool or a reason.
        let rows: Vec<String> = sqlx::query("SELECT detail::text AS d FROM audit_events WHERE patient_ref = $1 AND detail IS NOT NULL")
            .bind(format!("Patient/{pid}"))
            .fetch_all(&ctx.pool())
            .await
            .unwrap()
            .iter()
            .map(|r| r.get("d"))
            .collect();
        assert!(rows.len() > 5, "{rows:?}");
        let all = rows.join("\n");
        for private in ["QUOKKA", "WOMBAT", "61.37", "171.3", "at-risk", "wrong person"] {
            assert!(!all.contains(private), "{private}: {all}");
        }
    })
    .await;
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn the_criteria_cover_no_child_and_nobody_whose_birth_date_is_not_known() {
    request_with::<App, _, _>(&settings(), |server, _ctx| async move {
        for (born, outcome, missing) in [
            ("2015-01-01", "not-covered", json!([])),
            ("1980", "unknown", json!(["age"])),
        ] {
            let pid = register(&server, born).await;
            let list = format!("/api/patients/{pid}/nutrition-assessments");
            let r = server
                .post(&list)
                .json(&json!({ "record": assessment() }))
                .await;
            assert_eq!(r.status_code(), StatusCode::CREATED, "{}", r.text());
            let said = server
                .get(&format!("{list}/criteria"))
                .await
                .json::<Value>();
            let said = &said["assessments"][0];
            assert_eq!(
                (&said["outcome"], &said["missing"]),
                (&json!(outcome), &missing),
                "{born}"
            );
            assert_eq!(
                (&said["stage"], &said["weight_loss"]),
                (&Value::Null, &json!("unknown")),
                "{born}"
            );
        }
    })
    .await;
}
