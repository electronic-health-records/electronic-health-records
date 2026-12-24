//! Golden pins of every time format this service writes: API JSON, `to_rfc3339` text (FHIR, exports), dates, and the
//! microsecond integers the audit chain and record digests bind. Written against `chrono` before the move to `jiff`;
//! a change here is a wire or stored-format change, and stored MACs may stop verifying. The rows are built from JSON
//! so that these tests do not name the date-time types.

use care_pathway_service::compliance::{audit_chain, record_integrity};
use care_pathway_service::models::{
    audit_logs, bulk_jobs, care_pathways, entity_links, event_outbox, instance_events,
    instance_measures, instance_segments, instance_steps, instance_team, merge_records,
    pathway_instances,
};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use uuid::Uuid;

/// A zero, millisecond and microsecond fraction, each with the text it must be written as.
const INSTANTS: [(&str, &str); 5] = [
    ("2026-01-02T03:04:05+00:00", "2026-01-02T03:04:05Z"),
    ("2026-01-02T03:04:05.006Z", "2026-01-02T03:04:05.006Z"),
    (
        "2026-01-02T03:04:05.000007+00:00",
        "2026-01-02T03:04:05.000007Z",
    ),
    (
        "2026-01-02T03:04:05.120000+00:00",
        "2026-01-02T03:04:05.120Z",
    ),
    (
        "2026-01-02T03:04:05.123400+00:00",
        "2026-01-02T03:04:05.123400Z",
    ),
];

/// Read `input` as `T`, write it back, and check every time and date field.
fn round_trip<T: Serialize + DeserializeOwned>(mut input: Value, times: &[&str], dates: &[&str]) {
    for (given, written) in INSTANTS {
        for field in times {
            input[*field] = json!(given);
        }
        for field in dates {
            input[*field] = json!("2026-02-03");
        }
        let row: T = serde_json::from_value(input.clone()).expect("row");
        let out = serde_json::to_value(&row).expect("json");
        for field in times {
            assert_eq!(out[*field], json!(written), "{field}");
        }
        for field in dates {
            assert_eq!(out[*field], json!("2026-02-03"), "{field}");
        }
    }
}

fn audit_row(created_at: &str) -> audit_logs::Model {
    serde_json::from_value(json!({
        "created_at": created_at, "updated_at": created_at, "id": 1, "entity_pid": Uuid::nil(),
        "action": "created", "actor": "alice", "snapshot": {"name": "p"}, "prev_hash": null,
        "prev_hash_sha3": null, "hash": null, "hash_sha3": null, "mac": null, "context": null,
        "disclosure": false, "redacted_at": null,
    }))
    .expect("audit row")
}

#[test]
fn row_timestamps_and_dates_are_written_as_before() {
    let pid = Uuid::nil();
    round_trip::<audit_logs::Model>(
        serde_json::to_value(audit_row(INSTANTS[0].0)).expect("json"),
        &["created_at", "updated_at", "redacted_at"],
        &[],
    );
    round_trip::<bulk_jobs::Model>(
        json!({"id": pid, "kind": "k", "entity": "e", "format": "jsonl", "status": "s",
            "params": {}, "rows_processed": 0, "rows_created": 0, "rows_upserted": 0,
            "rows_to_review": 0, "rows_errored": 0}),
        &["created_at", "updated_at", "expires_at"],
        &[],
    );
    round_trip::<care_pathways::Model>(
        json!({"id": 1, "pid": pid, "name": "n", "data": {}, "active": true}),
        &["created_at", "updated_at", "deleted_at"],
        &[],
    );
    round_trip::<entity_links::Model>(
        json!({"id": pid, "from_pid": pid, "kind": "k", "to_ref": "r", "provenance": "p"}),
        &["created_at", "updated_at", "deleted_at"],
        &["valid_from", "valid_to"],
    );
    round_trip::<event_outbox::Model>(
        json!({"id": 1, "event_id": pid, "entity": "e", "entity_pid": pid, "kind": "k",
            "schema_version": 1, "payload": {}}),
        &["created_at", "updated_at", "occurred_at", "published_at"],
        &[],
    );
    round_trip::<instance_events::Model>(
        json!({"id": 1, "pid": pid, "instance_pid": pid, "kind": "k"}),
        &["created_at", "updated_at", "occurred_at"],
        &[],
    );
    round_trip::<instance_measures::Model>(
        json!({"id": 1, "pid": pid, "instance_pid": pid, "name": "n"}),
        &["created_at", "updated_at"],
        &["recorded_on"],
    );
    round_trip::<instance_segments::Model>(
        json!({"id": 1, "pid": pid, "instance_pid": pid, "label": "l", "stage": "s",
            "category": "c", "position": 0}),
        &["created_at", "updated_at", "started_at", "ended_at"],
        &[],
    );
    round_trip::<instance_steps::Model>(
        json!({"id": 1, "pid": pid, "instance_pid": pid, "label": "l", "done": true,
            "position": 0}),
        &["created_at", "updated_at"],
        &["done_on"],
    );
    round_trip::<instance_team::Model>(
        json!({"id": 1, "pid": pid, "instance_pid": pid, "member_ref": "m", "role": "r"}),
        &["created_at", "updated_at"],
        &[],
    );
    round_trip::<merge_records::Model>(
        json!({"id": 1, "main_pid": pid, "duplicate_pid": pid}),
        &["created_at", "updated_at"],
        &[],
    );
    round_trip::<pathway_instances::Model>(
        json!({"id": 1, "pid": pid, "pathway_pid": pid, "subject_ref": "s", "status": "s",
            "urgency": "u"}),
        &[
            "created_at",
            "updated_at",
            "clock_start_at",
            "clock_stop_at",
            "deleted_at",
        ],
        &["enrolled_on", "next_review_on", "closed_on"],
    );
}

#[test]
fn rfc3339_text_is_written_as_before() {
    for (given, written) in INSTANTS {
        let written = written.replace('Z', "+00:00");
        assert_eq!(audit_row(given).created_at.to_rfc3339(), written);
    }
}

#[test]
fn digests_over_timestamps_are_unchanged() {
    let mut got = Vec::new();
    for (given, _) in &INSTANTS[..3] {
        let row = audit_row(given);
        got.push(row.created_at.timestamp_micros().to_string());
        got.push(audit_chain::row_hash(&audit_chain::ChainInput {
            prev_hash: None,
            entity_pid: row.entity_pid,
            action: &row.action,
            actor: row.actor.as_deref(),
            created_at_micros: row.created_at.timestamp_micros(),
            snapshot: row.snapshot.as_ref(),
            context: None,
            disclosure: false,
        }));
        got.push(
            record_integrity::digests(&record_integrity::RecordInput {
                pid: row.entity_pid,
                name: "n",
                data: &json!({}),
                active: false,
                deleted_at_micros: Some(row.created_at.timestamp_micros()),
            })
            .sha256,
        );
    }
    assert_eq!(got, GOLDEN);
}

const GOLDEN: [&str; 9] = [
    "1767323045000000",
    "5adf209bee2b51858e99b6ab6930764e7231b8fcb75f1b75df33ebe6dc50aa01",
    "40af80460238524989ff58a4d10cb92448cd1252c4128d173dcfa63acc6d349d",
    "1767323045006000",
    "853226d98085dc72a1f15813ac6baf66cd005029184c91aa180887af2a34a581",
    "c664c655ccc28b6ed74363265f3810b4857ed345170af80a8513de318978267f",
    "1767323045000007",
    "f24b6a5578f0ae817979c2bd1a669fda7ab3e7e13f284ccf1954d94f66cf1aa8",
    "7f92ba1616829fe8aeebb4dc02f2254256435fa5a37ebaea9d0b218326274578",
];
