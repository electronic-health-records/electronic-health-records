//! Request-level integration tests for the native bulk import/export API
//! (`agents/share/bulk-import-export.md`; crate spec §9.4/§13 T-10).
//!
//! These boot the real axa app against the `test` environment config, so
//! they require a reachable PostgreSQL instance and are `#[ignore]`d
//! (family convention; run with `cargo test -- --ignored`).
//!
//! `config/test.yaml` sets `workers.mode: ForegroundBlocking`, so
//! `BulkJobWorker::perform_later` runs the job **synchronously** inside
//! the `POST .../import|export` handler — by the time the request
//! returns `202`, the job has already reached its terminal status. No
//! polling is needed; the very next `GET .../{id}` observes the result.

use axa_test::prelude::*;
use care_pathway_matcher::{CarePathway, IdentifierScheme, PathwayIdentifier};
use care_pathway_service::app::App;
use care_pathway_service::bulk::{csv, jsonl};
use serde_json::json;
use serial_test::serial;

use axum_test::multipart::{MultipartForm, Part};

/// A valid DOI used across these tests as the tier-1 stable key.
const VALID_DOI: &str = "10.1000/xyz123";

/// Submit a multipart import: `file` = the encoded bytes, `format` =
/// the wire format token. Returns the parsed `{job_id}` response body.
async fn submit_import(
    request: &axum_test::TestServer,
    bytes: Vec<u8>,
    format: &str,
) -> serde_json::Value {
    let form = MultipartForm::new().add_text("format", format).add_part(
        "file",
        Part::bytes(bytes)
            .file_name(format!("import.{format}"))
            .mime_type("application/octet-stream"),
    );
    let response = request
        .post("/api/care-pathways/import")
        .multipart(form)
        .await;
    assert_eq!(
        response.status_code(),
        202,
        "import submit should be accepted"
    );
    response.json()
}

/// Submit an export request body and return the parsed `{job_id}`
/// response.
async fn submit_export(
    request: &axum_test::TestServer,
    body: &serde_json::Value,
) -> serde_json::Value {
    let response = request.post("/api/care-pathways/export").json(body).await;
    assert_eq!(
        response.status_code(),
        202,
        "export submit should be accepted"
    );
    response.json()
}

/// Fetch an import job's status view.
async fn import_status(request: &axum_test::TestServer, job_id: &str) -> serde_json::Value {
    request
        .get(&format!("/api/care-pathways/import/{job_id}"))
        .await
        .json()
}

/// Fetch an export job's status view.
async fn export_status(request: &axum_test::TestServer, job_id: &str) -> serde_json::Value {
    request
        .get(&format!("/api/care-pathways/export/{job_id}"))
        .await
        .json()
}

/// Read the bytes an export job wrote, by following its `download_url`
/// (a `file://` reference — the local-only artifact store in
/// `config/test.yaml`, so this is a direct filesystem read rather than
/// an HTTP fetch).
fn read_artifact(download_url: &str) -> Vec<u8> {
    let path = download_url
        .strip_prefix("file://")
        .expect("local store always returns a file:// reference");
    std::fs::read(path).expect("read export artifact")
}

/// JSONL import: a fresh DOI-keyed pathway creates once, and re-importing
/// the **identical** file upserts in place rather than duplicating it
/// (§9.4 stable-key idempotency, tier 1: a deterministic identifier).
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (config/test.yaml); run with: cargo test -- --ignored"]
async fn jsonl_import_creates_then_reimport_upserts_by_doi() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let pathway = CarePathway {
            identifiers: vec![PathwayIdentifier {
                scheme: IdentifierScheme::Doi,
                value: VALID_DOI.to_string(),
            }],
            ..CarePathway::new("Acme Reimport Pathway")
        };
        let bytes = jsonl::encode(&[(None, None, pathway)]).unwrap();

        // First import: one create.
        let accepted = submit_import(&request, bytes.clone(), "jsonl").await;
        let job_id = accepted["job_id"].as_str().expect("job_id");
        let status = import_status(&request, job_id).await;
        assert_eq!(status["status"], "completed", "status: {status:?}");
        assert_eq!(status["rows_total"], 1);
        assert_eq!(status["rows_created"], 1);
        assert_eq!(status["rows_upserted"], 0);

        // Re-import the identical file: upsert, not a second create.
        let accepted2 = submit_import(&request, bytes, "jsonl").await;
        let job_id2 = accepted2["job_id"].as_str().expect("job_id");
        let status2 = import_status(&request, job_id2).await;
        assert_eq!(status2["status"], "completed", "status: {status2:?}");
        assert_eq!(status2["rows_created"], 0, "re-import creates nothing");
        assert_eq!(status2["rows_upserted"], 1, "re-import upserts in place");

        // Ground truth: exactly one pathway carries this name.
        let hits: serde_json::Value = request
            .get("/api/care-pathways/search?q=Acme%20Reimport%20Pathway")
            .await
            .json();
        assert_eq!(
            hits.as_array().unwrap().len(),
            1,
            "the stable key must not have produced a duplicate row"
        );
    })
    .await;
}

/// JSONL export: a created care pathway round-trips through the export
/// pipeline and encoded bytes.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (config/test.yaml); run with: cargo test -- --ignored"]
async fn jsonl_export_round_trips_a_created_pathway() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let created: serde_json::Value = request
            .post("/api/care-pathways")
            .json(&json!({"name": "Jsonl Export Pathway"}))
            .await
            .json();
        let pid = created["pid"].as_str().expect("pid").to_string();

        let accepted = submit_export(
            &request,
            &json!({"format": "jsonl", "q": "Jsonl Export Pathway", "masking_profile": "full"}),
        )
        .await;
        let job_id = accepted["job_id"].as_str().expect("job_id");
        let status = export_status(&request, job_id).await;
        assert_eq!(status["status"], "completed", "status: {status:?}");
        assert!(status["rows_total"].as_i64().unwrap() >= 1);

        let bytes = read_artifact(status["download_url"].as_str().expect("download_url"));
        let lines = jsonl::split_lines(&bytes).unwrap();
        let found = lines.iter().map(|l| jsonl::parse_line(l).unwrap()).any(
            |(_, exported_pid, _active, pathway)| {
                exported_pid.map(|p| p.to_string()) == Some(pid.clone())
                    && pathway.name == "Jsonl Export Pathway"
            },
        );
        assert!(found, "the created pathway must appear in the export");
    })
    .await;
}

/// CSV round trip: import a CSV-encoded pathway (keyed by
/// `(provider_id, pathway_code)`, tier 2), then export it back out as CSV
/// and confirm it round-trips.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (config/test.yaml); run with: cargo test -- --ignored"]
async fn csv_import_and_export_round_trip() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let pathway = CarePathway {
            provider_id: Some("nhs-trust-csv".to_string()),
            pathway_code: Some("CSV-01".to_string()),
            ..CarePathway::new("Csv Roundtrip Pathway")
        };
        let bytes = csv::encode(&[(None, None, pathway)], b',').unwrap();

        let accepted = submit_import(&request, bytes, "csv").await;
        let job_id = accepted["job_id"].as_str().expect("job_id");
        let status = import_status(&request, job_id).await;
        assert_eq!(status["status"], "completed", "status: {status:?}");
        assert_eq!(status["rows_created"], 1, "errors: {status:?}");

        let export_accepted = submit_export(
            &request,
            &json!({"format": "csv", "q": "Csv Roundtrip Pathway", "masking_profile": "full"}),
        )
        .await;
        let export_job_id = export_accepted["job_id"].as_str().expect("job_id");
        let export_status_view = export_status(&request, export_job_id).await;
        assert_eq!(export_status_view["status"], "completed");

        let bytes = read_artifact(
            export_status_view["download_url"]
                .as_str()
                .expect("download_url"),
        );
        let rows = csv::decode(&bytes, b',').unwrap();
        assert!(
            rows.iter().any(
                |r| r.as_ref().is_ok_and(|(_, _, _active, pathway)| pathway.name
                    == "Csv Roundtrip Pathway"
                    && pathway.pathway_code.as_deref() == Some("CSV-01"))
            ),
            "the imported pathway must round-trip through the CSV export"
        );
    })
    .await;
}

/// A keyless import row (no deterministic identifier, no provider-scoped
/// pathway code, no explicit pid) whose name exactly matches an existing
/// pathway is **still created** (a bulk load must never silently drop
/// legitimate data) **and** queued in the stored review queue with
/// `provenance = "import"` (§6).
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (config/test.yaml); run with: cargo test -- --ignored"]
async fn keyless_row_with_a_likely_duplicate_creates_and_queues_for_review() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        // A unique name (per test run) so this run's blocking candidates
        // are exactly the records this test creates.
        let name = format!(
            "KeylessDup {}",
            &uuid::Uuid::new_v4().simple().to_string()[..8]
        );

        let existing: serde_json::Value = request
            .post("/api/care-pathways")
            .json(&json!({"name": name}))
            .await
            .json();
        let existing_pid = existing["pid"].as_str().expect("pid").to_string();

        // The keyless row: identical name, no identifiers, no
        // provider-scoped code, no pid.
        let incoming = CarePathway::new(name.clone());
        let bytes = jsonl::encode(&[(None, None, incoming)]).unwrap();

        let accepted = submit_import(&request, bytes, "jsonl").await;
        let job_id = accepted["job_id"].as_str().expect("job_id");
        let status = import_status(&request, job_id).await;
        assert_eq!(status["status"], "completed", "status: {status:?}");
        assert_eq!(status["rows_total"], 1);
        assert_eq!(status["rows_errored"], 0, "errors: {status:?}");
        assert_eq!(
            status["rows_created"], 1,
            "the row is created, not withheld"
        );
        assert_eq!(
            status["rows_to_review"], 1,
            "the likely duplicate is queued for review"
        );

        let queued: serde_json::Value = request
            .get("/api/care-pathways/review-queue?status=pending")
            .await
            .json();
        let items = queued["items"].as_array().expect("items array");
        let pair = items
            .iter()
            .find(|i| i["pathway_id_a"] == existing_pid || i["pathway_id_b"] == existing_pid)
            .expect("a pending pair references the existing pathway");
        assert_eq!(pair["provenance"], "import");
        assert_eq!(pair["detection_method"], "import_duplicate_detection");
        assert!(
            pair["match_score"].as_f64().unwrap() >= 0.7,
            "queued pair: {pair:?}"
        );
        // The import path stores the pair's match evidence too
        // (match-evidence.md §10 step 4): a name-only agreement is
        // consistent, not proven, and stays pending.
        assert_eq!(
            pair["evidence"]["strength"], "consistent",
            "queued pair: {pair:?}"
        );
        assert!(pair["evidence"]["weight_bits"].is_number());
    })
    .await;
}

/// Export masking (§8): the default (masked) profile redacts
/// `provider_name`/`provider_id`; the privileged `full` profile leaves
/// them intact. Every export writes an audit row (SEC-B8), even the
/// masked default.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (config/test.yaml); run with: cargo test -- --ignored"]
async fn export_masks_by_default_and_full_is_unmasked_and_is_audited() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let name = format!(
            "MaskedExport {}",
            &uuid::Uuid::new_v4().simple().to_string()[..8]
        );
        let created: serde_json::Value = request
            .post("/api/care-pathways")
            .json(&json!({
                "name": name,
                "provider_id": "nhs-trust-masked",
                "provider_name": "Example NHS Trust",
            }))
            .await
            .json();
        let pid = created["pid"].as_str().expect("pid").to_string();

        // Default (masked) export.
        let accepted = submit_export(&request, &json!({"format": "jsonl", "q": name})).await;
        let job_id = accepted["job_id"].as_str().expect("job_id").to_string();
        let status = export_status(&request, &job_id).await;
        assert_eq!(status["status"], "completed", "status: {status:?}");
        let bytes = read_artifact(status["download_url"].as_str().expect("download_url"));
        let masked = jsonl::split_lines(&bytes)
            .unwrap()
            .iter()
            .map(|l| jsonl::parse_line(l).unwrap())
            .find(|(_, exported_pid, _active, _)| {
                exported_pid.map(|p| p.to_string()) == Some(pid.clone())
            })
            .expect("exported record present")
            .3;
        assert_ne!(
            masked.provider_name.as_deref(),
            Some("Example NHS Trust"),
            "default export masks the provider name"
        );

        // Full (privileged) export — no auth enforcement in this test
        // env, so `authorize_record` is a no-op and this needs no token.
        let full_accepted = submit_export(
            &request,
            &json!({"format": "jsonl", "q": name, "masking_profile": "full"}),
        )
        .await;
        let full_job_id = full_accepted["job_id"]
            .as_str()
            .expect("job_id")
            .to_string();
        let full_status = export_status(&request, &full_job_id).await;
        let full_bytes = read_artifact(full_status["download_url"].as_str().expect("download_url"));
        let unmasked = jsonl::split_lines(&full_bytes)
            .unwrap()
            .iter()
            .map(|l| jsonl::parse_line(l).unwrap())
            .find(|(_, exported_pid, _active, _)| {
                exported_pid.map(|p| p.to_string()) == Some(pid.clone())
            })
            .expect("exported record present")
            .3;
        assert_eq!(
            unmasked.provider_name.as_deref(),
            Some("Example NHS Trust"),
            "full export leaves the provider name unmasked"
        );

        // The audit row is written, keyed by the export job id.
        let audit: serde_json::Value = request
            .get(&format!("/api/care-pathways/{job_id}/audit"))
            .await
            .json();
        let entries = audit.as_array().expect("audit array");
        assert!(
            entries.iter().any(|e| e["action"] == "bulk_exported"),
            "audit: {entries:?}"
        );
    })
    .await;
}

/// A zero-row export still writes an audit record (SEC-B8: audited even
/// with nothing to disclose).
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (config/test.yaml); run with: cargo test -- --ignored"]
async fn zero_row_export_is_still_audited() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let q = format!("NoSuchPathway{}", uuid::Uuid::new_v4().simple());
        let accepted = submit_export(&request, &json!({"format": "jsonl", "q": q})).await;
        let job_id = accepted["job_id"].as_str().expect("job_id").to_string();
        let status = export_status(&request, &job_id).await;
        assert_eq!(status["status"], "completed", "status: {status:?}");
        assert_eq!(status["rows_total"], 0);

        let audit: serde_json::Value = request
            .get(&format!("/api/care-pathways/{job_id}/audit"))
            .await
            .json();
        let entries = audit.as_array().expect("audit array");
        assert!(
            entries.iter().any(|e| e["action"] == "bulk_exported"),
            "a zero-row export must still be audited: {entries:?}"
        );
    })
    .await;
}

/// `include_soft_deleted=true` is rejected at the handler — before a job
/// is ever created — rather than leaking or silently ignoring the flag
/// (deferred).
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (config/test.yaml); run with: cargo test -- --ignored"]
async fn export_rejects_include_soft_deleted() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let response = request
            .post("/api/care-pathways/export")
            .json(&json!({"include_soft_deleted": true}))
            .await;
        assert_eq!(response.status_code(), 400);
    })
    .await;
}

/// An unsupported format token is `400` on both import and export,
/// before any job is enqueued.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (config/test.yaml); run with: cargo test -- --ignored"]
async fn unsupported_format_is_400() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let response = request
            .post("/api/care-pathways/export")
            .json(&json!({"format": "parquet"}))
            .await;
        assert_eq!(
            response.status_code(),
            400,
            "Parquet is out of scope for this rollout"
        );

        let form = MultipartForm::new()
            .add_text("format", "parquet")
            .add_part("file", Part::bytes(b"irrelevant".to_vec()));
        let response = request
            .post("/api/care-pathways/import")
            .multipart(form)
            .await;
        assert_eq!(response.status_code(), 400);
    })
    .await;
}

/// `GET .../bulk-jobs` lists recent jobs, newest first, across both
/// kinds (and, since the table is shared, across native-bulk and FHIR
/// Bulk Data jobs too).
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (config/test.yaml); run with: cargo test -- --ignored"]
async fn bulk_jobs_lists_recent_jobs() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let pathway = CarePathway::new("Bulk Jobs List Pathway");
        let bytes = jsonl::encode(&[(None, None, pathway)]).unwrap();
        let accepted = submit_import(&request, bytes, "jsonl").await;
        let job_id = accepted["job_id"].as_str().expect("job_id").to_string();

        let jobs: serde_json::Value = request.get("/api/care-pathways/bulk-jobs").await.json();
        let jobs = jobs.as_array().expect("jobs array");
        assert!(
            jobs.iter().any(|j| j["id"] == job_id),
            "the submitted job must appear in the recent list"
        );

        // Filtered by kind, the import job is still visible.
        let imports: serde_json::Value = request
            .get("/api/care-pathways/bulk-jobs?kind=import")
            .await
            .json();
        assert!(
            imports
                .as_array()
                .expect("jobs array")
                .iter()
                .any(|j| j["id"] == job_id)
        );
    })
    .await;
}

/// Pins that the import route has its own body limit. The service-wide limit is
/// 2 MB, and a file over it must still reach the import rather than being
/// refused at the door with a `413`.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (config/test.yaml); run with: cargo test -- --ignored"]
async fn an_import_over_the_default_body_limit_is_accepted() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        submit_import(&request, vec![b'\n'; 3_000_000], "jsonl").await;
    })
    .await;
}

/// AD-48 (c): when an import could not be started, its job kept the
/// idempotency key, and a retry was answered `202` with a job that never
/// runs. The trigger stands in for a store or a database that fails.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (config/test.yaml); run with: cargo test -- --ignored"]
async fn a_retry_after_an_import_that_never_started_starts_a_new_one() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let bytes =
            jsonl::encode(&[(None, None, CarePathway::new("Acme Retried Pathway"))]).unwrap();
        let send = || async {
            let form = MultipartForm::new().add_text("format", "jsonl").add_part(
                "file",
                Part::bytes(bytes.clone())
                    .file_name("import.jsonl")
                    .mime_type("application/octet-stream"),
            );
            request
                .post("/api/care-pathways/import")
                .add_header("Idempotency-Key", "retry-me")
                .multipart(form)
                .await
        };
        for statement in [
            "CREATE FUNCTION refuse_input() RETURNS trigger LANGUAGE plpgsql AS \
             $$ BEGIN RAISE EXCEPTION 'the store is down'; END $$",
            "CREATE TRIGGER refuse_input BEFORE UPDATE OF input_url ON bulk_jobs \
             FOR EACH ROW EXECUTE FUNCTION refuse_input()",
        ] {
            sqlx::query(statement).execute(&ctx.db).await.unwrap();
        }
        let refused = send().await;
        for statement in [
            "DROP TRIGGER refuse_input ON bulk_jobs",
            "DROP FUNCTION refuse_input()",
        ] {
            sqlx::query(statement).execute(&ctx.db).await.unwrap();
        }
        assert_eq!(refused.status_code(), 500);

        let again = send().await;
        assert_eq!(again.status_code(), 202);
        let body: serde_json::Value = again.json();
        let job_id = body["job_id"].as_str().unwrap();
        let status = import_status(&request, job_id).await;
        assert_eq!(status["status"], "completed", "{status}");
        assert_eq!(status["rows_created"], 1, "{status}");

        // The first job says that it failed, and a third send is the second job.
        let failed: i64 =
            sqlx::query_scalar("SELECT count(*) FROM bulk_jobs WHERE status = 'failed'")
                .fetch_one(&ctx.db)
                .await
                .unwrap();
        assert_eq!(failed, 1);
        assert_eq!(send().await.json::<serde_json::Value>()["job_id"], job_id);
    })
    .await;
}

/// The files the local store holds for a job, whichever kind it is.
fn stored_files(job_id: uuid::Uuid) -> Vec<String> {
    let base = std::env::var("CARE_PATHWAY_BULK_ARTIFACT_DIR").map_or_else(
        |_| std::env::temp_dir().join("care-pathway-bulk-artifacts"),
        std::path::PathBuf::from,
    );
    let mut found = Vec::new();
    for kind in ["jobs", "exports"] {
        let dir = base.join(kind).join(job_id.to_string());
        if dir.exists() {
            for entry in std::fs::read_dir(dir).unwrap() {
                found.push(entry.unwrap().file_name().into_string().unwrap());
            }
        }
    }
    found.sort();
    found
}

/// The files that the job's row names.
async fn named_files(db: &sqlx::PgPool, job_id: uuid::Uuid) -> Vec<String> {
    let job = care_pathway_service::models::bulk_jobs::Model::find_by_id(db, job_id)
        .await
        .unwrap()
        .expect("the job's row");
    let mut named: Vec<String> = [job.input_url, job.result_url, job.error_report_url]
        .into_iter()
        .flatten()
        .map(|url| url.rsplit('/').next().unwrap().to_string())
        .collect();
    named.sort();
    named
}

/// ER-6: a file is written before its job's row names it. When the row
/// cannot be written, or the job was cancelled meanwhile, the file is deleted:
/// what is stored for a job is what its row names. The triggers stand in for a
/// database that fails, and for a person who cancels while the file is written.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (config/test.yaml); run with: cargo test -- --ignored"]
async fn a_file_that_no_job_names_is_not_left() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let refuse = |column: &str| {
            format!(
                "CREATE TRIGGER second_step BEFORE UPDATE ON bulk_jobs FOR EACH ROW \
                 WHEN (NEW.{column} IS DISTINCT FROM OLD.{column}) EXECUTE FUNCTION second_step_refused()"
            )
        };
        let cancel = "CREATE TRIGGER second_step AFTER INSERT ON audit_logs FOR EACH ROW \
                      WHEN (NEW.action = 'bulk_exported') EXECUTE FUNCTION second_step_cancelled()";
        for function in [
            "CREATE FUNCTION second_step_refused() RETURNS trigger LANGUAGE plpgsql AS \
             $$ BEGIN RAISE EXCEPTION 'the database is down'; END $$",
            "CREATE FUNCTION second_step_cancelled() RETURNS trigger LANGUAGE plpgsql AS \
             $$ BEGIN UPDATE bulk_jobs SET status = 'cancelled' WHERE id = NEW.entity_pid; RETURN NULL; END $$",
        ] {
            sqlx::query(function).execute(&ctx.db).await.unwrap();
        }
        let good = jsonl::encode(&[(None, None, CarePathway::new("Acme Kept Pathway"))]).unwrap();
        // (what, the trigger and its table, the call, the files left, the job's status)
        let cases = [
            ("an upload", Some((refuse("input_url"), "bulk_jobs")), "import", vec![], "failed"),
            ("an error report", Some((refuse("error_report_url"), "bulk_jobs")), "bad import", vec!["input.jsonl"], "failed"),
            ("an export", Some((refuse("result_url"), "bulk_jobs")), "export", vec![], "failed"),
            ("a cancelled export", Some((cancel.to_string(), "audit_logs")), "export", vec![], "cancelled"),
            ("a FHIR export", Some((refuse("result_url"), "bulk_jobs")), "fhir", vec![], "failed"),
            // The controls: with nothing in the way, each file is kept.
            ("a kept upload and report", None, "bad import", vec!["errors.csv", "input.jsonl"], "completed_with_errors"),
            ("a kept export", None, "export", vec!["export.jsonl"], "completed"),
            ("a kept FHIR export", None, "fhir", vec!["PlanDefinition.ndjson"], "completed"),
        ];
        for (what, trigger, call, expected, status) in cases {
            if let Some((create, _)) = &trigger {
                sqlx::query(sqlx::AssertSqlSafe(create.clone())).execute(&ctx.db).await.unwrap();
            }
            let bytes = if call == "import" { good.clone() } else { b"{ not a row\n".to_vec() };
            let import = MultipartForm::new().add_text("format", "jsonl").add_part(
                "file",
                Part::bytes(bytes).file_name("import.jsonl").mime_type("application/octet-stream"),
            );
            match call {
                "export" => request.post("/api/care-pathways/export").json(&json!({"format": "jsonl"})).await,
                "fhir" => request.get("/fhir/$export").await,
                _ => request.post("/api/care-pathways/import").multipart(import).await,
            };
            if let Some((_, table)) = &trigger {
                sqlx::query(sqlx::AssertSqlSafe(format!("DROP TRIGGER second_step ON {table}")))
                    .execute(&ctx.db)
                    .await
                    .unwrap();
            }
            let (id, now): (uuid::Uuid, String) =
                sqlx::query_as("SELECT id, status FROM bulk_jobs ORDER BY created_at DESC LIMIT 1")
                    .fetch_one(&ctx.db)
                    .await
                    .unwrap();
            assert_eq!(now, status, "{what}");
            assert_eq!(stored_files(id), expected, "{what}: the files stored");
            assert_eq!(named_files(&ctx.db, id).await, expected, "{what}: the files its row names");
        }
        for function in ["second_step_refused", "second_step_cancelled"] {
            sqlx::query(sqlx::AssertSqlSafe(format!("DROP FUNCTION {function}()")))
                .execute(&ctx.db)
                .await
                .unwrap();
        }
    })
    .await;
}

/// Rows that hold a word such as "N/A" where an identifier or a code goes
/// are different pathways. Read as a key, the word made each row overwrite
/// the pathway of the row before it.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (config/test.yaml); run with: cargo test -- --ignored"]
async fn rows_with_a_placeholder_for_a_key_do_not_overwrite_each_other() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let guideline = |name: &str| CarePathway {
            identifiers: vec![PathwayIdentifier {
                scheme: IdentifierScheme::GuidelineId,
                value: "N/A".to_string(),
            }],
            ..CarePathway::new(name)
        };
        let coded = |name: &str| CarePathway {
            provider_id: Some("trust-1".to_string()),
            pathway_code: Some("-".to_string()),
            ..CarePathway::new(name)
        };
        let rows = [
            guideline("Stroke Rehabilitation"),
            guideline("Paediatric Asthma"),
            coded("Hip Replacement"),
            coded("Antenatal Booking"),
        ];
        let rows: Vec<_> = rows.into_iter().map(|p| (None, None, p)).collect();
        let accepted = submit_import(&request, jsonl::encode(&rows).unwrap(), "jsonl").await;
        let status = import_status(&request, accepted["job_id"].as_str().expect("job_id")).await;
        assert_eq!(status["status"], "completed", "{status}");
        assert_eq!(status["rows_created"], 4, "{status}");
        assert_eq!(status["rows_upserted"], 0, "{status}");
        let names: Vec<String> = sqlx::query_scalar(
            "SELECT data ->> 'name' FROM care_pathways WHERE deleted_at IS NULL ORDER BY 1",
        )
        .fetch_all(&ctx.db)
        .await
        .unwrap();
        assert_eq!(
            names,
            [
                "Antenatal Booking",
                "Hip Replacement",
                "Paediatric Asthma",
                "Stroke Rehabilitation"
            ]
        );
    })
    .await;
}
