//! DB-gated, through the real router (EM-4, H-111): an amount in or out is recorded whole or refused; an empty list and an
//! empty period are `not-recorded` and never zero; an amount that nobody measured makes the period partial; a correction is a
//! new version and one entered in error counts for nothing; the audit trail holds no word or number of it.
//!
//! ```text
//! DB_URL=postgres://loco:loco@localhost:5543/electronic_health_record_test \
//!   cargo test --test main http_fluid:: -- --ignored --test-threads=1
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

fn entry(hour: u32, route: &str, ml: f64) -> Value {
    json!({ "at": format!("2026-02-01T{hour:02}:00:00Z"), "route": route, "volume_ml": ml, "how": "measured",
        "note": "QUOKKA", "status": "recorded" })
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
async fn an_amount_is_recorded_whole_and_a_gap_is_never_a_zero() {
    request_with::<App, _, _>(&settings(), |server, ctx| async move {
        let pid = register(&server, "1980-07-01").await;
        let list = format!("/api/patients/{pid}/fluid-entries");
        let period = |from: &str, to: &str| format!("{list}/balance?from={from}&to={to}");
        let day = period("2026-02-01T08:00:00Z", "2026-02-01T20:00:00Z");
        let read = async |url: &str| {
            let r = server.get(url).await;
            assert_eq!(r.status_code(), StatusCode::OK, "{url}: {}", r.text());
            r.json::<Value>()
        };

        let empty = read(&list).await;
        assert_eq!((&empty["entries"], &empty["summary"]["state"]), (&json!([]), &json!("not-recorded")));
        let none = read(&day).await;
        assert_eq!((&none["state"], &none["balance_ml"]), (&json!("not-recorded"), &Value::Null));
        assert_eq!((&none["intake"]["total_ml"], &none["output"]["total_ml"]), (&Value::Null, &Value::Null));

        // The question is refused when it is not a period, and there is no default.
        for bad in [
            format!("{list}/balance"),
            format!("{list}/balance?from=2026-02-01T08:00:00Z"),
            period("2026-02-01", "2026-02-02"),
            period("2026-02-01T08:00:00Z", "2026-02-01T08:00:00Z"),
        ] {
            assert_eq!(server.get(&bad).await.status_code(), StatusCode::BAD_REQUEST, "{bad}");
        }

        // No amount and no reason; a slipped digit; a time to come; a word that is not one: each refused, nothing kept.
        for (field, value) in [
            ("volume_ml", Value::Null),
            ("volume_ml", json!(200_000)),
            ("at", json!("2999-01-01T00:00:00Z")),
            ("route", json!("other-in-the-ear")),
        ] {
            let mut bad = entry(9, "mouth", 200.5);
            bad[field] = value;
            let r = server.post(&list).json(&json!({ "record": bad })).await;
            assert!(r.status_code().is_client_error(), "{field}: {}", r.text());
        }
        assert_eq!(read(&list).await["entries"], json!([]));

        // What went in, and nothing about what came out: a total, no balance.
        let r = server.post(&list).json(&json!({ "record": entry(9, "mouth", 200.5) })).await;
        assert_eq!(r.status_code(), StatusCode::CREATED, "{}", r.text());
        let id = r.json::<Value>()["id"].as_str().unwrap().to_string();
        assert_eq!(read(&list).await["entries"][0]["record"], entry(9, "mouth", 200.5), "what was sent is what is kept");
        let said = read(&day).await;
        assert_eq!((&said["state"], &said["intake"]["total_ml"], &said["balance_ml"]), (&json!("partial"), &json!(200.5), &Value::Null));

        // A time with an offset is kept in UTC, so it falls in the hour in which it happened.
        let mut urine = entry(0, "urine", 150.2);
        urine["at"] = json!("2026-02-01T12:30:00+01:00");
        let r = server.post(&list).json(&json!({ "record": urine })).await;
        assert_eq!(r.json::<Value>()["record"]["at"], "2026-02-01T11:30:00Z");
        let said = read(&day).await;
        assert_eq!((&said["state"], &said["balance_ml"], &said["completeness"]), (&json!("as-recorded"), &json!(50.3), &json!("whole")));

        // Somebody says that a bag was not measured: the numbers stay, and are partial.
        let gap = json!({ "at": "2026-02-01T13:00:00Z", "route": "urine", "not_measured_because": "WOMBAT leaked", "status": "recorded" });
        assert_eq!(server.post(&list).json(&json!({ "record": gap })).await.status_code(), StatusCode::CREATED);
        let said = read(&day).await;
        assert_eq!((&said["state"], &said["output"]["not_measured"], &said["balance_ml"]), (&json!("partial"), &json!(1), &json!(50.3)));

        // A correction is a new version, and a stale one is refused. Entered in error, it counts for nothing.
        let one = format!("{list}/{id}");
        let change = json!({ "record": entry(9, "mouth", 20.5), "expected_version": 1, "reason": "a slipped digit" });
        assert_eq!(server.put(&one).json(&change).await.status_code(), StatusCode::OK);
        assert_eq!(server.put(&one).json(&change).await.status_code(), StatusCode::CONFLICT);
        assert_eq!(read(&day).await["intake"]["total_ml"], json!(20.5));
        let mut wrong = entry(9, "mouth", 20.5);
        wrong["status"] = json!("entered-in-error");
        let r = server.put(&one).json(&json!({ "record": wrong, "expected_version": 2, "reason": "the wrong person" })).await;
        assert_eq!(r.status_code(), StatusCode::OK, "{}", r.text());
        let said = read(&day).await;
        assert_eq!((&said["intake"]["total_ml"], &said["balance_ml"]), (&Value::Null, &Value::Null));
        assert_eq!(read(&list).await["entries"].as_array().unwrap().len(), 3);

        // The table refuses a change made around the service.
        let changed = sqlx::query("UPDATE fluid_versions SET author = 'x' WHERE fluid_id = $1::uuid")
            .bind(&id)
            .execute(&ctx.pool())
            .await;
        assert!(changed.is_err());

        // The audit trail holds ids, versions and states; never an amount, a note or a reason.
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
        for private in ["QUOKKA", "WOMBAT", "200.5", "150.2", "urine", "wrong person"] {
            assert!(!all.contains(private), "{private}: {all}");
        }
    })
    .await;
}
