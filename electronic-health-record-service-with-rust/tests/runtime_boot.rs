//! QA-16: two apps booted in one program from settings they are given, with no process environment between
//! them. `EHR_METRICS` is read on each request (`controllers/metrics.rs`), so one app serves `/metrics` and the
//! other answers `404`, while both run at once.
//!
//! ```text
//! DB_URL=postgres://loco:loco@localhost:5543/electronic_health_record_test \
//!   cargo test --test main runtime_boot:: -- --ignored --test-threads=1
//! ```

use axa::boot::TestApp;
use axa_test::prelude::request_with;
use axum::http::StatusCode;
use electronic_health_record::app::App;

/// The settings every app here needs: the database from the process, which names where a test database is, and
/// login off. The process's environment is read, never written.
fn base() -> Vec<(&'static str, String)> {
    vec![
        (
            "DB_URL",
            std::env::var("DB_URL").expect("DB_URL names the test database"),
        ),
        ("EHR_REQUIRE_AUTH", "false".to_string()),
    ]
}

fn with(extra: &[(&'static str, &str)]) -> Vec<(&'static str, String)> {
    let mut all = base();
    all.extend(extra.iter().map(|(k, v)| (*k, (*v).to_string())));
    all
}

fn borrowed<'a>(pairs: &'a [(&'static str, String)]) -> Vec<(&'static str, &'a str)> {
    pairs.iter().map(|(k, v)| (*k, v.as_str())).collect()
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn each_app_reads_the_settings_it_was_given() {
    let on = with(&[("EHR_METRICS", "1")]);
    let off = base();
    let (on_pairs, off_pairs) = (borrowed(&on), borrowed(&off));
    tokio::join!(
        request_with::<App, _, _>(&on_pairs, |server, _| async move {
            let status = server.get("/metrics").await.status_code();
            assert_eq!(
                status,
                StatusCode::OK,
                "the app given EHR_METRICS=1 serves them"
            );
        }),
        request_with::<App, _, _>(&off_pairs, |server, _| async move {
            let status = server.get("/metrics").await.status_code();
            assert_eq!(
                status,
                StatusCode::NOT_FOUND,
                "the app not given it does not"
            );
        }),
    );
}

/// A setting that can never do what it asks stops the start (audit of 2026-12-31, finding 22): a key address that
/// cannot be fetched from would be retried for ever, and `EHR_METRICS=yes` left the metrics off with nothing said.
#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn a_setting_that_can_never_work_stops_the_start() {
    for (name, value) in [
        ("EHR_METRICS", "yes"),
        ("EHR_PASETO_KEYS_URL", "ftp//typo"),
        ("EHR_PASETO_KEYS_URL", "ftp://keys.example.org/keys"),
    ] {
        let mut extra = vec![(name, value)];
        if name == "EHR_PASETO_KEYS_URL" {
            extra.push(("EHR_REQUIRE_AUTH", "true"));
        }
        let pairs: std::collections::BTreeMap<_, _> = with(&extra).into_iter().collect();
        let lookup: axa::boot::Lookup =
            std::sync::Arc::new(move |asked: &str| pairs.get(asked).cloned());
        let Err(refused) = App::boot_test_with(lookup).await else {
            panic!("{name}={value} started");
        };
        assert!(refused.to_string().contains(name), "{name}: {refused}");
    }
}
