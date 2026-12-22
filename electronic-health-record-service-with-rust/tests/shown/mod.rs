//! Shared by the tests of the lists across patients (EHDS-1): whoever is on a list has that in their own access log.

use serde_json::Value;
use sqlx::PgPool;
use std::collections::BTreeSet;

/// Every patient id in `answer`, wherever it is.
fn patients(answer: &Value, out: &mut BTreeSet<String>) {
    match answer {
        Value::Object(o) => {
            if let Some(id) = o.get("patient_id").and_then(Value::as_str) {
                out.insert(id.to_lowercase());
            }
            o.values().for_each(|v| patients(v, out));
        }
        Value::Array(a) => a.iter().for_each(|v| patients(v, out)),
        _ => {}
    }
}

/// How many rows of `patient`'s log say they were on the list `listed_by`. The rows call it `Patient`, never the list's
/// own name, which the patient could read.
pub async fn times(db: &PgPool, patient: &str, listed_by: &str) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM audit_events WHERE lower(patient_ref) = lower($1) AND action = 'R' AND outcome = 0
            AND resource_ref = 'Patient' AND detail->>'listed_by' = $2",
    )
    .bind(format!("Patient/{patient}"))
    .bind(listed_by)
    .fetch_one(db)
    .await
    .unwrap()
}

/// Every patient in `answer`, the list `listed_by` just read, has it in their log; `expected` is one of them.
pub async fn assert_logged(db: &PgPool, answer: &Value, listed_by: &str, expected: &str) {
    let mut ids = BTreeSet::new();
    patients(answer, &mut ids);
    assert!(
        ids.contains(&expected.to_lowercase()),
        "{expected} is not on {listed_by}: {answer}"
    );
    for id in ids {
        assert!(
            times(db, &id, listed_by).await > 0,
            "{id} was shown by {listed_by} and their log does not say so"
        );
    }
}
