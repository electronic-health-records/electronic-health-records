//! Billing over HTTP: an account is opened, charged, invoiced, paid in part and then in full, and closed;
//! what the PAS refuses on the way. Needs PostgreSQL: `cargo test -- --ignored`.
use crate::common;

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use serde_json::{Value, json};
use tower::ServiceExt;
use uuid::Uuid;

async fn call(app: &Router, method: &str, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
    let mut b = Request::builder().method(method).uri(uri);
    let body = match body {
        Some(v) => {
            b = b.header("content-type", "application/json");
            Body::from(v.to_string())
        }
        None => Body::empty(),
    };
    let r = app.clone().oneshot(b.body(body).unwrap()).await.unwrap();
    let st = r.status();
    let bytes = to_bytes(r.into_body(), usize::MAX).await.unwrap();
    (st, serde_json::from_slice(&bytes).unwrap_or_default())
}

fn charge(account: &str, code: &str, amount: &str) -> Value {
    json!({
        "account_id": account, "code": code, "description": "a visit",
        "amount_value": amount, "amount_currency": "GBP",
    })
}

fn pay(invoice: &str, amount: &str, currency: &str) -> Value {
    json!({
        "invoice_id": invoice, "amount_value": amount, "amount_currency": currency,
        "method": "card", "reference": "REF-1",
    })
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL); run with `cargo test -- --ignored`"]
async fn an_account_is_charged_invoiced_paid_and_closed() {
    let s = common::build_state(&common::database_url().unwrap()).await;
    let app = patient_administration_system::api::rest::router(s);
    let person = Uuid::new_v4();

    let (st, _) = call(
        &app,
        "POST",
        "/api/accounts",
        Some(json!({ "person_id": person, "currency": "pounds" })),
    )
    .await;
    assert!(st.is_client_error(), "a currency that is not ISO 4217");
    let (st, v) = call(
        &app,
        "POST",
        "/api/accounts",
        Some(json!({ "person_id": person, "currency": "GBP" })),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "{v}");
    let account = v["data"]["id"].as_str().unwrap().to_string();

    // Charges: a bad amount, a negative one and a code-less one are refused; two good ones are posted.
    for bad in [
        charge(&account, "C1", "lots"),
        charge(&account, "C1", "-1.00"),
        // Pounds have two decimal places, and an amount is never rounded to fit.
        charge(&account, "C1", "10.999"),
    ] {
        let (st, _) = call(&app, "POST", "/api/charges", Some(bad)).await;
        assert!(st.is_client_error());
    }
    let mut ids = Vec::new();
    for (code, amount) in [("C1", "30.00"), ("C2", "20.50")] {
        let (st, v) = call(
            &app,
            "POST",
            "/api/charges",
            Some(charge(&account, code, amount)),
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{v}");
        ids.push(v["data"]["id"].as_str().unwrap().to_string());
    }

    // An invoice needs charges that are the account's.
    let (st, _) = call(
        &app,
        "POST",
        "/api/invoices",
        Some(json!({ "account_id": account, "charge_ids": [Uuid::new_v4()] })),
    )
    .await;
    assert!(st.is_client_error(), "no matching charges");
    let (st, v) = call(
        &app,
        "POST",
        "/api/invoices",
        Some(json!({ "account_id": account, "charge_ids": ids })),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "{v}");
    let invoice = v["data"]["id"].as_str().unwrap().to_string();

    // Paid in part, then the rest; a payment in another currency or on no invoice is refused.
    let (st, v) = call(
        &app,
        "POST",
        "/api/payments",
        Some(pay(&invoice, "10.00", "GBP")),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "{v}");
    let (st, _) = call(
        &app,
        "POST",
        "/api/payments",
        Some(pay(&invoice, "5.00", "USD")),
    )
    .await;
    assert!(st.is_client_error(), "a payment in another currency");
    let (st, _) = call(
        &app,
        "POST",
        "/api/payments",
        Some(pay(&Uuid::new_v4().to_string(), "5.00", "GBP")),
    )
    .await;
    assert!(st.is_client_error(), "no such invoice");
    let (st, _) = call(
        &app,
        "POST",
        "/api/payments",
        Some(pay(&invoice, "40.50", "GBP")),
    )
    .await;
    assert_eq!(st, StatusCode::OK);

    let (st, v) = call(
        &app,
        "POST",
        &format!("/api/accounts/{account}/close"),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "{v}");
    let (st, _) = call(
        &app,
        "POST",
        &format!("/api/accounts/{account}/close"),
        None,
    )
    .await;
    assert!(st.is_client_error(), "closed once");
    let (st, _) = call(
        &app,
        "POST",
        &format!("/api/accounts/{}/close", Uuid::new_v4()),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::NOT_FOUND);
}

/// The repository's by-id reads (used to chain a charge to its account and patient).
#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL); run with `cargo test -- --ignored`"]
async fn a_charge_and_an_account_are_found_by_id_and_unknown_ids_are_none() {
    use patient_administration_system::db::repositories::billing::BillingRepository;
    let s = common::build_state(&common::database_url().unwrap()).await;
    let db = s.db.clone();
    let app = patient_administration_system::api::rest::router(s);
    let (_, v) = call(
        &app,
        "POST",
        "/api/accounts",
        Some(json!({ "person_id": Uuid::new_v4(), "currency": "GBP" })),
    )
    .await;
    let account: Uuid = v["data"]["id"].as_str().unwrap().parse().unwrap();
    let (_, v) = call(
        &app,
        "POST",
        "/api/charges",
        Some(charge(&account.to_string(), "C9", "1.00")),
    )
    .await;
    let charge_id: Uuid = v["data"]["id"].as_str().unwrap().parse().unwrap();

    let found = BillingRepository::find_charge_by_id(&db, charge_id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!((found.id, found.account_id), (charge_id, account));
    let acct = BillingRepository::find_account_by_id(&db, account)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(acct.id, account);
    assert!(
        BillingRepository::find_charge_by_id(&db, Uuid::new_v4())
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        BillingRepository::find_account_by_id(&db, Uuid::new_v4())
            .await
            .unwrap()
            .is_none()
    );
}

async fn visits(
    db: &impl patient_administration_system::db::sql::Conn,
    owner: Uuid,
    deleted: bool,
) -> (Uuid, Uuid) {
    use patient_administration_system::db::sql::Stmt;

    let encounter = Uuid::new_v4();
    let appointment = Uuid::new_v4();
    db.run(Stmt::new(
        "INSERT INTO encounters (id, person_id, class, status, period_start, created_at, \
         updated_at, deleted_at) VALUES ($1, $2, 'outpatient', 'in_progress', now(), now(), \
         now(), CASE WHEN $3 THEN now() END)",
        [encounter.into(), owner.into(), deleted.into()],
    ))
    .await
    .unwrap();
    db.run(Stmt::new(
        "INSERT INTO appointments (id, person_id, start_datetime, end_datetime, status, \
         created_at, updated_at, deleted_at) VALUES ($1, $2, now(), now() + interval '30 minutes', \
         'fulfilled', now(), now(), CASE WHEN $3 THEN now() END)",
        [appointment.into(), owner.into(), deleted.into()],
    ))
    .await
    .unwrap();
    (encounter, appointment)
}

// AD-103, FR-286. Both links are optional. Each supplied link needs an existing
// visit on this account holder's record at the time of posting.
#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL)"]
async fn a_charge_can_link_only_to_the_account_holders_visits() {
    use patient_administration_system::db::sql::{Conn, Stmt};

    let s = common::build_state(&common::database_url().unwrap()).await;
    let app = patient_administration_system::api::rest::router(s.clone());
    let person = Uuid::new_v4();
    let (st, v) = call(
        &app,
        "POST",
        "/api/accounts",
        Some(json!({"person_id":person, "currency":"GBP"})),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "{v}");
    let account = v["data"]["id"].as_str().unwrap();

    let (encounter, appointment) = visits(&s.db, person, false).await;
    let linked = |e: Uuid, a: Uuid| {
        let mut body = charge(account, "AD103", "2.50");
        body["encounter_id"] = json!(e);
        body["appointment_id"] = json!(a);
        body
    };
    let mut details = Vec::new();
    for (e, a) in [
        visits(&s.db, Uuid::new_v4(), false).await,
        visits(&s.db, person, true).await,
        (Uuid::new_v4(), Uuid::new_v4()),
    ] {
        for invalid in [linked(encounter, a), linked(e, appointment)] {
            let (st, v) = call(&app, "POST", "/api/charges", Some(invalid)).await;
            assert_eq!(st, StatusCode::BAD_REQUEST, "{v}");
            assert_eq!(v["code"], "validation");
            details.push(v["detail"].as_str().unwrap().to_owned());
        }
    }
    // No indication of whether a refused visit exists on another person's record.
    assert_eq!(details[..2], details[2..4]);
    assert_eq!(details[..2], details[4..]);
    let posted = async || {
        use patient_administration_system::db::row::RowExt;
        let row = s.db.one(Stmt::new(
            "SELECT (SELECT count(*) FROM charges WHERE account_id = $1::uuid) AS charges, \
                    (SELECT count(*) FROM audit_log WHERE entity_type = 'charge' AND new_value->>'account_id' = $1::text) AS audits, \
                    (SELECT count(*) FROM outbox_events WHERE event_type = 'ChargePosted' AND payload->>'account_id' = $1::text) AS events",
            [Uuid::parse_str(account).unwrap().into()],
        )).await.unwrap().unwrap();
        ["charges", "audits", "events"].map(|name| row.col::<i64>(name).unwrap())
    };
    assert_eq!(posted().await, [0; 3]);
    let (st, v) = call(
        &app,
        "POST",
        "/api/charges",
        Some(linked(encounter, appointment)),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(v["data"]["appointment_id"], json!(appointment));
    assert_eq!(v["data"]["encounter_id"], json!(encounter));
    assert_eq!(posted().await, [1; 3], "one charge, audit entry and event");
}

// AD-103. Emulate rows written before the guard, then run the operator's actual query read-only.
#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL)"]
async fn check_earlier_charge_links_without_changing_them() {
    use patient_administration_system::db::row::RowExt;
    use patient_administration_system::db::sql::{Conn, Stmt, Transact};

    let s = common::build_state(&common::database_url().unwrap()).await;
    let txn = s.db.begin_txn().await.unwrap();
    let person = Uuid::new_v4();
    let account = Uuid::new_v4();
    txn.run(Stmt::new(
        "INSERT INTO accounts (id, person_id, currency, opened_at, created_at, updated_at) \
         VALUES ($1, $2, 'GBP', now(), now(), now())",
        [account.into(), person.into()],
    ))
    .await
    .unwrap();
    let (encounter, appointment) = visits(&txn, person, false).await;
    let (removed, _) = visits(&txn, person, true).await;
    let (_, wrong) = visits(&txn, Uuid::new_v4(), false).await;
    let both = Uuid::new_v4();
    let missing = Uuid::new_v4();
    let valid = Uuid::new_v4();
    let unlinked = Uuid::new_v4();
    for (id, e, a) in [
        (both, Some(removed), Some(wrong)),
        (missing, Some(encounter), Some(Uuid::new_v4())),
        (valid, Some(encounter), Some(appointment)),
        (unlinked, None, None),
    ] {
        txn.run(Stmt::new(
            "INSERT INTO charges (id, account_id, encounter_id, appointment_id, code, description, \
             amount_value, amount_currency, posted_at, created_at) \
             VALUES ($1, $2, $3, $4, 'AD103', 'Synthetic visit', '2.50', 'GBP', now(), now())",
            [id.into(), account.into(), e.into(), a.into()],
        ))
        .await
        .unwrap();
    }
    txn.run(Stmt::text("SET TRANSACTION READ ONLY"))
        .await
        .unwrap();
    let rows = txn
        .all(Stmt::text(include_str!(
            "../../operations/ad-103-charge-links.sql"
        )))
        .await
        .unwrap();
    let mut seen = Vec::new();
    for row in rows {
        let id: Uuid = row.col("charge_id").unwrap();
        if [both, missing, valid, unlinked].contains(&id) {
            seen.push((
                id,
                row.col::<String>("field").unwrap(),
                row.col::<String>("reason").unwrap(),
            ));
        }
    }
    txn.rollback().await.unwrap();
    let mut expected = vec![
        (
            both,
            "appointment_id".to_string(),
            "other_person".to_string(),
        ),
        (both, "encounter_id".to_string(), "deleted".to_string()),
        (missing, "appointment_id".to_string(), "missing".to_string()),
    ];
    expected.sort_unstable();
    assert_eq!(seen, expected);
}
