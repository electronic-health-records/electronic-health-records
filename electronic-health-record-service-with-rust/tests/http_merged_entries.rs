//! DB-gated, through the real router with login off (AD-21, H-020, H-090): after A is merged into B, an entry made on A is
//! changed from B's chart, as B lists it; the change stays on A, and the audit row is about B, the chart that was opened,
//! naming A in its detail (AG-6). For each kind of record that has its own list and its own steps.
//! Not covered: allergies, vital signs, results, referrals and adjustments, whose own tests cover a merge.
//!
//! ```text
//! DB_URL=postgres://loco:loco@localhost:5543/electronic_health_record_test \
//!   cargo test --test main http_merged_entries:: -- --ignored --test-threads=1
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

/// One kind of entry: what is posted to its list, and the step taken on it later.
struct Kind {
    resource: &'static str,
    path: &'static str,
    made: Value,
    /// `PUT` on the entry, or `POST` to this part of it.
    step: Option<&'static str>,
    change: Value,
}

fn kinds(consent: &str) -> Vec<Kind> {
    let in_error = || json!({ "expected_version": 1, "reason": "the wrong patient" });
    let implant = json!({ "device": "pacemaker", "udi": "(01)00643169001763", "site": "left chest",
        "implanted_on": "2024-03-14", "mri": "conditional", "mri_conditions": "1.5 T only", "source": "implant card" });
    let speaker = json!({ "role": "parent", "name": "Parent A", "paper": "original", "seen_by": "ward clerk, today",
        "views": [{ "about": "whether to give blood", "says": "agrees" }] });
    let refusal = |state: &str| {
        let mut r = json!({ "kind": "spoken-now", "treatment": "blood products", "if_life_at_risk": "not-stated",
            "form": { "written": "no", "signed": "no", "witnessed": "no", "seen": "not-seen" },
            "said_by": "patient", "identity": "certain", "state": state });
        if state == "doubted" {
            r["doubt"] = json!("said in pain");
        }
        r
    };
    let kind = |resource, path, made, step, change| Kind {
        resource,
        path,
        made,
        step,
        change,
    };
    vec![
        kind(
            "Disclosure",
            "disclosures",
            json!({ "disclosure": { "what": "letters", "to": "the police", "why": "a serious crime",
                "basis": "public-interest", "compelled": false, "decided_by": "Dr F", "disclosed_at": "2026-12-03T09:00:00Z",
                "told": "not-yet", "not_told_because": "it would prejudice the investigation", "review_on": "2027-03-01" } }),
            Some("told"),
            json!({ "expected_version": 1, "told_at": "2026-12-05T09:00:00Z" }),
        ),
        kind(
            "DeclinedRefusal",
            "declined-refusals",
            json!({ "consent_id": consent, "declined": { "by": "Dr F", "ground": "risk-to-another", "because": "at risk",
                "told_at": "2026-11-27T09:00:00Z", "told_how": "in person", "complain_to": "the privacy officer" } }),
            Some("entered-in-error"),
            in_error(),
        ),
        kind(
            "DecisionAbility",
            "decision-ability",
            json!({ "judgement": { "about": "whether to accept blood", "at": "2026-11-26T09:00:00Z", "conscious": "yes",
                "communicates": "speaks", "decides": "can", "help_given": ["time"], "because": "explained it back", "by": "Dr A" } }),
            Some("entered-in-error"),
            in_error(),
        ),
        kind(
            "AskingNow",
            "asking-now",
            json!({ "asked": { "offered": "admission",
                "explained": { "risks": "yes", "benefits": "yes", "alternatives": "not-known", "helped_by": "an interpreter" },
                "refused": "to stay", "accepted": "a blood test", "told_may_change_mind": "yes", "in_private": "no",
                "with_whom": "their partner", "leaving_against_advice": false, "written": "yes", "signed": "no",
                "witnessed": "no", "at": "2026-11-26T09:00:00Z", "by": "Dr A" } }),
            Some("entered-in-error"),
            in_error(),
        ),
        kind(
            "Implant",
            "implants",
            json!({ "implant": implant }),
            None,
            json!({ "implant": implant, "expected_version": 1, "state": "entered-in-error", "reason": "duplicate" }),
        ),
        kind(
            "Speakers",
            "speakers",
            json!({ "speaker": speaker }),
            None,
            json!({ "speaker": speaker, "expected_version": 1, "state": "entered-in-error", "reason": "duplicate" }),
        ),
        kind(
            "TreatmentRefusal",
            "treatment-refusals",
            json!({ "refusal": refusal("stands") }),
            None,
            json!({ "refusal": refusal("doubted"), "expected_version": 1 }),
        ),
        kind(
            "WatchList",
            "watch-list",
            json!({ "entry": { "reason": "recheck sodium" } }),
            None,
            json!({ "expected_version": 1, "end_reason": "sodium normal" }),
        ),
    ]
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn an_entry_that_came_with_a_merge_is_changed_from_the_chart_that_shows_it_and_logged_there()
{
    let url: &'static str = Box::leak(
        std::env::var("DB_URL")
            .expect("DB_URL must be set for --ignored tests")
            .into_boxed_str(),
    );
    let pack = std::env::temp_dir().join(format!("ehr-ad21-{}.toml", std::process::id()));
    std::fs::write(
        &pack,
        "[pack]\nid = \"t\"\nplace = \"Test\"\nlaw_as_of = \"2026-11-27\"\n[[rule]]\nkey = \"strength\"\nvalue = \"considered\"\nsource = \"test\"\n",
    )
    .unwrap();
    let pack: &'static str = Box::leak(pack.to_string_lossy().into_owned().into_boxed_str());
    let settings = vec![
        ("DB_URL", url),
        ("EHR_REQUIRE_AUTH", "false"),
        ("EHR_DISCLOSURE_RULES_FILE", pack),
    ];
    request_with::<App, _, _>(&settings, |server, ctx| async move {
        let family = format!("me{}", letters());
        let mut pair = Vec::new();
        for _ in 0..2 {
            let made = server
                .post("/api/patients")
                .json(&json!({ "patient": { "names": [{ "family": family, "given": ["Sam"] }], "birth_date": "1975-06-01" },
                    "override_reason": "test setup" }))
                .await;
            assert_eq!(made.status_code(), StatusCode::CREATED, "{}", made.text());
            pair.push(made.json::<Value>()["id"].as_str().unwrap().to_string());
        }
        let (kept, old) = (&pair[0], &pair[1]);
        let consent = server
            .post(&format!("/api/patients/{old}/consents"))
            .json(&json!({ "consent": { "kind": "general", "status": "active",
                "provisions": [{ "effect": "deny", "purposes": ["research"] }] } }))
            .await;
        assert_eq!(consent.status_code(), StatusCode::CREATED, "{}", consent.text());
        let consent = consent.json::<Value>()["id"].as_str().unwrap().to_string();

        let kinds = kinds(&consent);
        let mut ids = Vec::new();
        for k in &kinds {
            let made = server.post(&format!("/api/patients/{old}/{}", k.path)).json(&k.made).await;
            assert_eq!(made.status_code(), StatusCode::CREATED, "{}: {}", k.resource, made.text());
            ids.push(made.json::<Value>()["id"].as_str().unwrap().to_string());
        }
        let refusal = &ids[kinds.iter().position(|k| k.resource == "TreatmentRefusal").unwrap()];
        let merged = server
            .post(&format!("/api/patients/{kept}/merge"))
            .json(&json!({ "source": old, "reason": "same person", "refusals_seen": [refusal] }))
            .await;
        assert_eq!(merged.status_code(), StatusCode::CREATED, "{}", merged.text());

        for (k, id) in kinds.iter().zip(&ids) {
            let what = k.resource;
            let entry = format!("/api/patients/{kept}/{}/{id}", k.path);
            let done = match k.step {
                Some(step) => server.post(&format!("{entry}/{step}")).json(&k.change).await,
                None => server.put(&entry).json(&k.change).await,
            };
            assert_eq!(done.status_code(), StatusCode::OK, "{what}: {}", done.text());
            let done = done.json::<Value>();
            assert_eq!(done["patient_id"], json!(old), "{what}: it stays on the record it was made on");
            assert_eq!(done["version"], 2, "{what}");

            let rows = sqlx::query(
                "SELECT patient_ref, detail FROM audit_events_all
                 WHERE resource_ref = $1 AND action = 'U' AND outcome = 0 AND patient_ref = ANY($2)",
            )
            .bind(what)
            .bind(vec![format!("Patient/{kept}"), format!("Patient/{old}")])
            .fetch_all(&ctx.pool())
            .await
            .unwrap();
            let rows: Vec<(String, Value)> = rows
                .iter()
                .map(|r| (r.get("patient_ref"), r.get::<Value, _>("detail")["records"].clone()))
                .collect();
            assert_eq!(rows, vec![(format!("Patient/{kept}"), json!([old]))], "{what}");
        }

        // And an entry of a record that is not merged in is still not there.
        let other = server
            .post("/api/patients")
            .json(&json!({ "patient": { "names": [{ "family": format!("mo{}", letters()), "given": ["Kim"] }], "birth_date": "1981-02-03" },
                "override_reason": "test setup" }))
            .await
            .json::<Value>()["id"]
            .as_str()
            .unwrap()
            .to_string();
        for (k, id) in kinds.iter().zip(&ids).take(2) {
            let step = k.step.unwrap();
            let r = server
                .post(&format!("/api/patients/{other}/{}/{id}/{step}", k.path))
                .json(&json!({ "expected_version": 2, "reason": "x", "told_at": "2026-12-05T09:00:00Z" }))
                .await;
            assert_eq!(r.status_code(), StatusCode::NOT_FOUND, "{}: {}", k.resource, r.text());
        }
    })
    .await;
}
