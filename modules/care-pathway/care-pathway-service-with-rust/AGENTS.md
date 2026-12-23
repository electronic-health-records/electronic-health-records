# AGENTS.md — Care Pathway Service

> **In this repository** (copied from another repository, 2026-12-21): some things this document names are not here: the shared `agents/share/*` documents, the authentication entity, the link graph and the sibling entities. [What is present, and what the service does without the rest](../spec/this-repository.md).

Entry point for AI coding agents working in the `care-pathway-service`
crate: a registry of **clinical care-pathway** records.

## Specification Driven Development

**The `spec/` directory is the source of truth.** 
- Before doing anything read all files inside the `spec/` directory using your file-reading tools.
- Treat all files inside `spec/` as strict requirements. Where any file disagrees with the spec, the spec wins: fix the file, or change the spec on purpose and bring the other files into line in the same commit. 
- Do not improvise structure, style, or citation practice.

## What this is

A **axa** service for care-pathway records: CRUD + matching,
embedding the canonical [`care-pathway-matcher`](../care-pathway-matcher-with-rust).
The API DTO **is** `care_pathway_matcher::CarePathway` — stored verbatim
(JSONB) and matched with the same type, so there is no separate model or
adapter to drift.

| Question | Answer |
|---|---|
| Framework | axa (`AppContext`/CLI, axa config) on Axum; **sqlx** for persistence, no ORM. |
| SQL | Every statement is a `query!` / `query_as!` / `query_scalar!` literal in `src/models/`, checked against the committed `.sqlx/` (build with `SQLX_OFFLINE=true`; regenerate with `cargo sqlx prepare -- --all-targets` against a migrated database). No `QueryBuilder`, `AssertSqlSafe` or `raw_sql`. |
| Build / test | `cargo build` · `cargo test` (DB-free: `tests/matching.rs` + controller 422 pin) · `cargo test -- --ignored` (request tests, need Postgres). |
| Run | `cargo run -- start` (needs Postgres). |
| Persistence | One `care_pathways` table: `pid`, `name`, `data` (JSONB CarePathway), `active`, soft-delete. |

## API surface

API URLs are version-free; select the version with the `Accepts-version` header (default `1.0`) — see `agents/share/api-versioning.md (not here)`.

| Method | Path | Purpose |
|---|---|---|
| POST | `/api/care-pathways` | Create (body: `CarePathway`; blank `name` → `422`) → `{pid, name}` |
| GET | `/api/care-pathways` | List active (capped 100) |
| GET | `/api/care-pathways/search?q=` | Tantivy full-text search (`?fuzzy=true`, `?phonetic=true`) |
| GET | `/api/care-pathways/{pid}` | Fetch the stored `CarePathway` (record-level ABAC; a `mask`-obligation allow returns the redacted view) |
| GET | `/api/care-pathways/{pid}/masked` | The masked view: provider name / provider id redacted |
| GET | `/api/care-pathways/{pid}/export` | GDPR right-of-access export (audited as a disclosure; masked when the policy says so) |
| PUT | `/api/care-pathways/{pid}` | Replace payload |
| DELETE | `/api/care-pathways/{pid}` | Soft-delete |
| POST | `/api/care-pathways/match` | Rank a `{query, candidates}` set |
| POST | `/api/care-pathways/check-duplicates` | Match a query against stored pathways |
| POST | `/api/care-pathways/deduplicate` | **Batch scan** (CP-T1): pairwise-score up to `CHECK_DUPLICATES_SCAN_CAP` active rows, persist hits to the review queue (`provenance=operator`) with match `evidence`; `automerged` only when score ≥ `auto_merge_threshold` **and** evidence `proven` (spec §6.21); destructive under ABAC |
| POST | `/api/care-pathways/merge` | Merge a duplicate into a survivor (`422` equal pids, `404` unknown) |
| GET | `/api/care-pathways/merges/recent` | Merge-history records |
| GET | `/api/care-pathways/whoami` | Verified bearer-token claims (`401` without one) |
| POST | `/api/care-pathways/import` | **Native bulk import** (§13 T-10): multipart JSONL/CSV/TSV upload → `202 {job_id}`; destructive under ABAC |
| GET | `/api/care-pathways/import/{id}` | Import job status + counts + `errors_url` |
| POST | `/api/care-pathways/export` | **Native bulk export**: `{format, q, limit, offset, masking_profile, include_soft_deleted}` → `202 {job_id}`; the unmasked `full` profile is destructive under ABAC |
| GET | `/api/care-pathways/export/{id}` | Export job status + `download_url` |
| GET | `/api/care-pathways/bulk-jobs` | The caller's recent bulk jobs (native + FHIR Bulk Data — one shared table), newest first; `?kind=&status=` |
| GET | `/api/care-pathways/review-queue` | Stored duplicate-review queue: pairs a keyless bulk-import row queues (`provenance=import`) |
| POST | `/api/care-pathways/review-queue/{id}/decision` | Decide a pending review item (`confirmed`/`rejected`; first-writer-wins) |
| GET | `/api/care-pathways/audit/recent` · `/{pid}/audit` | Audit-log query |
| GET | `/api/care-pathways/events/recent` | In-memory event stream |
| GET | `/api/care-pathways/insights/{directory,coverage,variants,providers,languages}` | Registry lenses: setting/specialty facets, condition-coverage gaps, cross-provider variants, provider directory, language coverage |
| POST/GET | `/api/care-pathways/{pid}/instances` · `/{pid}/cohort` | Enrol a `person:` URN on a pathway; the chronic cohort view |
| — | `/api/instances/{pid}` (+ `/status` `/review` `/urgency` `/team` `/events` `/steps/{s}/complete`) | Instance lifecycle, review cadence, urgency, care team, steps |
| GET | `/api/instances/{caseload,overdue-reviews,stalled,care-team-load}` | Derived operational views; `stalled` (T-14j): `?idle_days=` (default 60), aging-WIP journeys by last recorded activity |
| POST/GET | `/api/instances/{pid}/segments` (+ `/segments/{seg}/close`, `/clock`) | **Time-based analysis**: record a journey segment (VA / NNVA / UNVA + stage + waste), close a running one, set the pathway clock (no pause, by design) |
| GET | `/api/instances/{pid}/{time-analysis,timeline}` | Per-journey TBA: value-adding ratio, coverage, gaps, handoffs, per-stage anchors + adjacent delays (T-14d), conformance to the enrolled template (T-14i); and the segment/gap wall |
| GET | `/api/care-pathways/{pid}/{time-analysis,constraints}` | Cohort TBA: nearest-rank lead-time percentiles vs an NHS access standard, optionally anchored between two named stages (T-14d: `?from_anchor=&to_anchor=`, or automatic from a standard's own declared anchor, e.g. `cancer_fds_28_days`); censoring-aware Kaplan–Meier survival for time-to-close and time-to-anchor (T-14e: `?discontinued=event\|censor`); ranked constraints; both endpoints splittable by a rule (T-14f: `?contains=&excludes=&compare=` over `stage`/`step`/`event`/`waste`/`outcome`/`setting`/`urgency`); both also carry a CONSORT-style `attrition` trail (T-14g) explaining the denominator; `time-analysis` also carries a template-conformance fully-conformant cohort share (T-14i, not `constraints` — a documented scope decision). All suppress below `min_cell_count` (T-14k; `?mode=withhold\|remove`), and a rule-split's own cross-side protection reuses the same primitive |
| GET | `/api/care-pathways/{pid}/export/{event-log,journey-features}` | **Bulk export codecs** (T-14a): `?format=csv\|jsonl&status=`; `event_log` (bupaR/PM4Py shape) and `journey_features` (one row per instance); gated `Destructive`, audited as a disclosure; never a `subject_ref` or a person/actor URN |
| GET | `/api/care-pathways/{pid}/process-map` | **Directly-follows process map** (T-14b): `?level=stage\|step&status=&mode=`; nodes/edges with instance/occurrence counts + median(+p90) gaps; self-loops kept, `start`/`end` pseudo-nodes; suppressed per node/edge (T-14k), not per cohort |
| GET | `/api/care-pathways/{pid}/variants` | **Journey variants** (T-14c): pathway strings via a named/defaulted/echoed parameter chain (era filter/collapse/combine/filter-mode/truncate); frequency/coverage Pareto + per-position duration lines; suppressed variants folded into `suppressed_instances`, shares renormalised |
| GET | `/api/care-pathways/{pid}/data-quality` | **Journey data-quality and missingness report** (T-14h): `?status=&from_anchor=&to_anchor=`; eight-code closed vocabulary (no segments / open segment past closure / terminal without clock stop / step done before enrolled / steps out of order / segment clipped by clock / coverage below floor / anchors unreached) plus per-stage missingness + entropy; the report is the finding, it never imputes |
| GET | `/api/instances/{flow,time-standards}` | Little's Law flow (λ/μ/ρ/κ/τ) and the access-standard catalogue |
| GET | `/api/instances/{pid}/journey` | **Stitched journey**: follows `continues_as` across services, each leg fetched under the *caller's* credential; combined figures withheld unless every leg resolved |
| POST/GET/DELETE | `/api/instances/{pid}/links` (+ `/{id}`) · `GET /api/instances/links` | **Cross-service journey links**: the `continues_as` edge from a pathway instance into the next episode (another instance, a `patient_flow_stay`, or a `case`); high-sensitivity governance, audited; a denial is reported as `404` so it cannot disclose the journey's existence; the bulk pull is the aggregator's reconciliation source and is a privileged read |
| GET | `/api-docs/openapi.json` · `/swagger-ui` | OpenAPI 3 doc + Swagger UI |
| GET | `/metrics.prom` | Prometheus metrics (text-exposition; root path, public under auth enforcement) |

Plus axa's default `/_health/live`, `/_health/ready`, `/_health/startup`. Every CRUD action writes an
`audit_logs` row and publishes a `created`/`updated`/`deleted` event.
`GET /api/care-pathways` and `GET /api/care-pathways/search` are paged
by `?limit=` and a signed `?cursor=`, with `Link: rel="next"` and no
total; cursors are signed with `CURSOR_KEY`.

This crate is also the family's **reference implementation** of the
compliance controls in
`agents/share/compliance-for-healthcare.md (not here)`
§2 (spec §12) — a full `/api/compliance/*` surface (posture, SBOM, audit
hash-chain verify, row-integrity verify, MAC'd external-witness
checkpoints) plus a mounted FHIR R5 `PlanDefinition` surface (spec
§12.3). See [README.md](./README.md) for both endpoint tables in full;
the tables above cover only the native `/api/care-pathways` surface.

## MVP scope

What is in and out of the first version: [spec/mvp-scope.md](spec/mvp-scope.md). Read it before adding a feature.

## Golden rules

1. **Spec-first.** Update `spec/index.md` with behavioural changes.
2. **Controller-style.** Endpoints are axa controllers in `app.rs`; new
   tables are plain-SQL `migrations/<version>_<name>.up.sql` / `.down.sql`
   pairs, run by `sqlx::migrate!`; every statement lives in `src/models/`.
3. **Reuse the matcher type.** Do not fork a `CarePathway` DTO.
4. **Auth** comes from the central
   authentication-service:
   cookie sessions + offline PASETO v4.public verification.

## Layout

```
src/
├── app.rs                 `App` functions (routes, workers, truncate, key/policy-refresh spawn)
├── bin/main.rs             axa CLI entrypoint
├── bin/sbom.rs             `cargo run --bin sbom` — SBOM to stdout, no server boot
├── controllers/
│   ├── care_pathways.rs   CRUD + match + check-duplicates + merge + masked/export + audit/events/disclosures + erase + whoami
│   ├── compliance.rs      posture, SBOM, audit-chain verify, record verify, checkpoint take/verify
│   ├── fhir.rs             mounted FHIR R5 PlanDefinition CRUD/search + $validate + SMART + $export
│   ├── insights.rs         directory/coverage/variants/providers/languages registry lenses
│   ├── instances.rs        instance lifecycle/review/urgency/team/steps/outcomes + caseload/overdue/care-team-load
│   ├── tba.rs              time-based analysis: segment + clock recording, per-instance and cohort views (optionally anchored, T-14d; rule-splittable, T-14f), constraints (also rule-splittable), flow, T-14b process-map, T-14c variants, T-14i conformance loaders (load_step_records/count_escalation_events/load_conformance_inputs, pub(crate), reused by controllers/exports.rs)
│   ├── exports.rs           T-14a: event_log / journey_features bulk export HTTP surface (loads + renders; pure shaping is in src/analytics.rs; its care_setting_string helper is pub(crate), reused by tba.rs's T-14f split for setting: predicates; wires T-14i's conformance column via tba.rs's load_conformance_inputs)
│   ├── data_quality.rs      T-14h: journey data-quality and missingness report HTTP surface (loads segments/steps, reuses tba.rs's resolve_anchor_pair_raw; pure detectors are in src/data_quality.rs)
│   ├── docs.rs             OpenAPI JSON + Swagger UI
│   ├── review_queue.rs      T-10 + CP-T1: POST deduplicate (batch pairwise scan, provenance=operator) + GET review-queue + POST review-queue/{id}/decision (list/decide crate::models::review_queue rows; the bulk-import pipeline is the other writer, provenance=import)
│   └── metrics.rs          root /metrics.prom Prometheus endpoint
├── compliance/
│   ├── mod.rs              posture assembly, data-protection declarations, safety class
│   ├── audit_chain.rs      SHA-256 tamper-evident hash chain over audit_logs
│   ├── mac.rs               keyed HMAC integrity MAC (embeds shared integrity-mac crate, per-domain HKDF subkeys)
│   ├── checkpoint.rs        MAC'd external-witness chain checkpoints (tail-truncation blind spot)
│   ├── record_integrity.rs  row-level content_hash over care_pathways
│   ├── disclosure.rs        purpose-of-use vocabulary + read/disclosure auditing (HIPAA §164.528)
│   ├── erasure.rs           GDPR Art. 17 erasure against the immutable chain
│   ├── soup.rs               SOUP register + CycloneDX SBOM (embeds compliance/soup.tsv + Cargo.lock at compile time)
│   └── bulk.rs               FHIR Bulk Data $export in-process shape (job orchestration lives in bulk/ + workers/)
├── fhir/
│   ├── mod.rs               to/from PlanDefinition conversions
│   ├── profile.rs           family-local StructureDefinition profile + terminology validation
│   ├── resources.rs         resource structs, OperationOutcome, Bundle
│   └── search.rs             FHIR search-param parsing → searchset Bundle
├── bulk/                    T-10: native bulk import/export, sharing the bulk_jobs table + ArtifactStore FHIR $export already used
│   ├── mod.rs               BulkKind/BulkFormat/MaskingProfile + shared constants (MAX_IMPORT_BYTES/ROWS, IMPORT_REVIEW_THRESHOLD)
│   ├── columns.rs            the wire "bulk row" shape (pid + active + every CarePathway field) + CSV column set
│   ├── csv.rs                 CSV/TSV codec (§9.4 flattening)
│   ├── jsonl.rs               JSONL codec (lossless reference)
│   ├── stable_key.rs          identifier → provider+pathway_code → pid priority chain
│   ├── error_report.rs        the per-row import error report
│   ├── pipeline.rs            process_import_job/process_export_job — the testable core
│   ├── worker.rs               the axa BackgroundWorker draining native bulk_jobs rows
│   ├── handlers.rs             POST/GET import, POST/GET export, GET bulk-jobs
│   └── store.rs              ArtifactStore trait + local-filesystem/S3 backends (shared with FHIR $export)
├── workers/
│   └── bulk_export.rs        bg_pg worker materialising FHIR $export NDJSON off the request path
├── tasks/
│   ├── search.rs             `cargo run -- task` Tantivy reindex + boot-time reindex-if-empty
│   ├── integrity_key.rs      generate/check/report the MAC root key (never logs the key)
│   ├── integrity_resign.rs   re-sign existing rows after a MAC key rotation
│   └── journeys_seed.rs      T-14m: `journeys:seed` — persists what src/data/journeys.rs generates
├── metrics.rs             process-wide Prometheus registry (CRUD/merge counters + http_requests_total)
├── auth.rs                offline PASETO v4.public verification (AuthUser/MaybeAuthUser) + ABAC, both reloadable (ReloadableVerifier/ReloadablePolicy — AU-2 key/policy hot-reload)
├── instances.rs            pure instance lifecycle state machine (active↔on_hold→terminal) + T-14j stalled-journey detection (ACTIVITY_SOURCES/LastActivity/last_activity()/is_stalled())
├── analytics.rs            T-14a event_log/journey_features codecs (anchors_delays column wired by T-14d, conformance column wired by T-14i) + T-14b directly-follows process map, pure, DB-free
├── data/
│   └── journeys.rs          T-14m: pure, DB-free synthetic journey-cohort generator (SplitMix64, deterministic)
├── data_quality.rs         T-14h: journey data-quality and missingness detectors (DQ_CODES, has_*, binary_entropy_bits, build_report), pure, DB-free
├── conformance.rs          T-14i: conformance to the enrolled template — StepRecord/PairVerdict/conformance()/CohortConformance/cohort_conformance(), pure, DB-free
├── suppression.rs          T-14k: disclosure control — min_cell_count/Mode + secondary suppression of stratified marginals, DB-free (first real caller: T-14f's split_table)
├── split.rs                T-14f: rule-based cohort splits — Predicate/Features/Rule/partition/split_table, pure, DB-free
├── tba.rs                 pure time-based analysis: interval union/subtract, the four-bucket
│                          clock partition, gaps, handoffs, nearest-rank percentiles, the NHS
│                          access-standard catalogue (each entry's own optional anchor pair,
│                          T-14d), cohort rollup, constraint ranking, Little's Law, stage
│                          anchors + adjacent delays + anchored compliance (T-14d), and a
│                          censoring-aware Kaplan-Meier survival estimator + a two-sample
│                          log-rank test (T-14e), and a CONSORT-style cohort attrition
│                          record (T-14g). No I/O; `as_of` is a parameter, so it is
│                          deterministic. `src/controllers/tba.rs` (not this file) adds
│                          conformance-to-template loaders (T-14i, `src/conformance.rs`)
├── merge.rs               pure record-merge logic (merge_pathways)
├── openapi.rs             hand-written OpenAPI 3 document
├── privacy.rs             field masking (provider name/id) + GDPR export envelope
├── relay.rs               durable-bus Phase 3 outbox relay (poll/ack loop) + FluvioSink (BUS-3, `fluvio` feature)
├── search/                Tantivy full-text/fuzzy/phonetic index (index.rs schema + mod.rs engine)
├── streaming.rs           CRUD/merge event stream — Phase 1 durable-bus
│                          envelope (Envelope) + EventPublisher seam +
│                          InMemoryPublisher; frozen EventView projection
├── validation.rs          name + condition-code (ICD/SNOMED) + input-size-cap checks → 422
├── variants.rs             T-14c: pure journey-variant (pathway string) transform pipeline + cohort Pareto, DB-free
├── models/
│   ├── care_pathways.rs   CRUD helpers over the stored payload (sets content_hash on every write)
│   ├── audit_logs.rs      audit-trail record/query helpers (chains under pg_advisory_xact_lock)
│   ├── merge_records.rs   merge-history record/query helpers
│   ├── event_outbox.rs    durable-bus Phase 2: OutboxInsert::from_envelope mapping + enqueue (tx-generic) + relay poll/ack
│   ├── bulk_jobs.rs        queued→running→terminal job lifecycle, shared by FHIR $export and native bulk import/export (submit/submit_with_ttl, set_input_url, finish_import, complete, fail)
│   ├── review_queue.rs      T-10: the duplicate-review queue — upsert/list/decide
│   ├── entity_links.rs      continues_as outbound edges (upsert/list/withdraw/reconcile pull)
│   ├── pathway_instances.rs the instance layer's root (enrol, lifecycle, clock, cohorts)
│   ├── instance_{steps,team,events,measures,segments}.rs  the per-instance tables
│   └── mod.rs               ModelError/ModelResult, MIGRATOR, delete_all_rows (db truncate)
migrations/               16 plain-SQL up/down pairs, 2022010100000001_care_pathways … 2026091200000016_review_queue
.sqlx/                    compile-time query data for the `query!` macros (committed)
config/                   development/production/test yaml
compose.fluvio.yaml        opt-in local Fluvio broker (`fluvio` feature, BUS-3; not part of CI)
tests/fluvio_relay.rs       `fluvio`-feature-gated, #[ignore]d live-broker round-trip test
compliance/                crate-root IEC 62304 evidence: lifecycle.md, soup.tsv, traceability.tsv
tests/main.rs              one program for the integration tests that can share a process (a module per file)
tests/outbox.rs            one program for those that need the `outbox` transport; other separate programs are in Cargo.toml
tests/otlp_export.rs       the service's OTLP wiring proved over a real HTTP request, in-process collector, no database
tests/otlp_collector/      the in-process OTLP/gRPC collector tests/otlp_export.rs uses
```

## OpenTelemetry OTLP export

Export comes from `axa::opentelemetry`, axa's `opentelemetry` feature, since
2026-11-07. The crate's own `src/observability.rs`, a port of
organization-service's, is gone. `App::init_logger` starts it and installs
axa's logger with its layers, `App::with_telemetry` layers its middleware
(the `http.server.request.duration` metric and a `traceparent` response
header) inside axa's standard stack, outermost of the service's own layers
so a `401` or `403` is measured, and `App::on_shutdown` sends what is
queued. Spans are axa's per-request `http-request` span and whatever the
code opens inside it. `App::after_routes` is this crate's only
router-construction surface, so the middleware is layered once there.

| Variable | Meaning |
|---|---|
| `OTLP_ENDPOINT` | Collector URL. **Unset or blank means export is off**, where the old module exported to `http://localhost:4317` by default |
| `OTLP_SERVICE_NAME` | Replaces `care-pathway-service` |
| `OTLP_ALLOW_INSECURE` | `true` allows plain `http` to a host other than this one. Without it such an endpoint stops the service at boot, because spans carry what the logs do |

The variables are deliberately unprefixed, unlike `CARE_PATHWAY_*`.

`tests/otlp_export.rs`, with the in-process collector in
`tests/otlp_collector/`, proves the wiring in a normal `cargo test`: a
request through `App::with_telemetry` and `axa::middleware::apply` reaches
the collector as a span and a metric, and its `traceparent` names the
exported trace. axa tests its own pipeline. None of this needs a database.

The SOUP register (`compliance/soup.tsv`) no longer lists the
`opentelemetry*` and `tracing-opentelemetry` crates; the `axa` row covers
export now.

## Container image

`Containerfile` (multi-stage, Debian 13 slim runtime) builds this crate's
production image. **The build context is `modules/care-pathway`**, not
this directory: this crate's sibling path dependencies
(`integrity-mac`, `authentication-verifier`, `care-pathway-matcher`,
`entity-ref`) live there, beside it:

```sh
# from the repository root
podman build -f modules/care-pathway/care-pathway-service-with-rust/Containerfile \
  -t care-pathway-service modules/care-pathway
```

Verified end-to-end (2026-08-03): builds clean, boots against a real
Postgres, and `GET /_health/live` returns `200`. This exercise found and
fixed two real bugs: (1) `src/compliance/soup.rs` embeds the IEC 62304
SOUP register via a relative `include_str!` from `compliance/soup.tsv`
at the crate root — the Dockerfile now copies that directory
explicitly. (2) `config/production.yaml`'s `mailer.smtp.auth.user`/
`password` used an unquoted Tera `{{ get_env(name="…", default="") }}`
call, which renders as YAML `null` (not `""`) when the env var is
unset — axa's `SmtpAuth` fields are `String`, not `Option<String>`, so
this failed config parsing at boot with "invalid type: unit value,
expected a string". This crate's `.gitignore` also excluded
`config/production.yaml` entirely (a scaffold default nobody had
removed), which is why the SMTP bug had never been caught — the file
never left this machine, so no other checkout could exercise it. Both
are fixed (the file is now tracked; see the `.gitignore` for the
reasoning). See `modules/care-pathway/.containerignore` (excludes
every crate's `target/`, or the build context would try to copy
hundreds of GB of build artifacts). The wired multi-service
`examples/compose/` stacks (DEP-1) that build on this are not yet
written.

**Re-verified 2026-09-07** for
`agents/share/runbooks/first-deployment.md (not here)`'s
T-28o exercise (run against project-portfolio-management-service, then
rolled here), which found two more real defects the 2026-08-03 pass had
not: (3) the same dead axa JWT `auth:` block as portfolio's — a
`JWT_SECRET` env-var lookup with no `default` crashed a fresh container
with the var unset, for a value this crate reads nowhere (`axa` is
built without the `auth` feature; PASETO, never JWT). axa's
`Config.auth` is `Option<Auth>`, so the fix is deleting the block, not
defaulting it. (4) The Dockerfile never `COPY`'d the `entity-ref`
sibling path dependency at all — added 2026-08-24 for the
`continues_as` journey-link write side, **after** this Dockerfile's
2026-08-03 verification, so the two silently diverged: `cargo build
--release --bin care-pathway-service` failed with "failed to read
/app/link/entity-ref-with-rust/Cargo.toml". Both fixed and
re-verified against a real container + real Postgres.
