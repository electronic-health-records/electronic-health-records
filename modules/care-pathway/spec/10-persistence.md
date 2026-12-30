## 10. Persistence

PostgreSQL via **sqlx**, with no ORM, owned entirely by the service
crate. Every statement is a compile-time-checked `query!` /
`query_as!` / `query_scalar!` literal in the crate's `src/models/`,
verified against the committed `.sqlx/` data; the schema is the plain
SQL under `migrations/` (one reversible `<version>_<name>.up.sql` /
`.down.sql` pair per migration), run by `sqlx::migrate!`. Family
conventions: `agents/share/postgresql.md (not here)`
and `spec/tech-stack/index.md` §5.

### 10.1 Tables

The `care_pathways` table, created by migration
[`2022010100000001_care_pathways`](../care-pathway-service-with-rust/migrations/2022010100000001_care_pathways.up.sql):

| Column | Type | Notes |
|---|---|---|
| `id` | `bigint` identity | Internal row id |
| `pid` | `uuid`, unique | Public id |
| `name` | `varchar` | Denormalised `data.name` for listing |
| `data` | `jsonb` | Full `CarePathway` payload |
| `active` | `boolean`, default `true` | Registry flag |
| `deleted_at` | `timestamptz`, nullable | Soft delete |
| `updated_at` | `timestamptz` | FHIR `meta.lastUpdated`. A trigger (migration `2026122800000001`) moves it forward when `name`, `data`, `active` or `deleted_at` changes; a re-sign of the integrity columns does not |

The `audit_logs` table, created by migration
[`2022010100000002_audit_logs`](../care-pathway-service-with-rust/migrations/2022010100000002_audit_logs.up.sql)
— one row per CRUD action (T-3):

| Column | Type | Notes |
|---|---|---|
| `id` | `bigint` identity | Internal row id |
| `entity_pid` | `uuid` | The care pathway the entry concerns |
| `action` | `varchar` | `created` / `updated` / `deleted` |
| `actor` | `varchar`, nullable | User / system id — `NULL` until token auth (T-7) |
| `snapshot` | `jsonb`, nullable | The record's `data` at the time of the action |

The `merge_records` table, created by migration
[`2022010100000003_merge_records`](../care-pathway-service-with-rust/migrations/2022010100000003_merge_records.up.sql)
— one row per record-merge (T-8):

| Column | Type | Notes |
|---|---|---|
| `id` | `bigint` identity | Internal row id |
| `main_pid` | `uuid` | The surviving pathway |
| `duplicate_pid` | `uuid` | The merged-away (now soft-deleted) pathway |
| `reason` | `varchar`, nullable | Optional operator-supplied reason |
| `actor` | `varchar`, nullable | Caller `sub` from the bearer token, else `NULL` |
| `transferred` | `jsonb`, nullable | Snapshot of the duplicate's payload at merge time |

On `pathway_instances`, `instance_steps` and `instance_segments`, a trigger
(migration `2026122800000002`) moves `updated_at` forward when the row changes.
The migration first sets it from the audit trail, on the rows the trail shows a
change to.

### 10.2 JSONB rationale

The payload is stored verbatim so that the matcher type remains the
single schema. Adding a field to `CarePathway` is a matcher-crate
change plus a CHANGELOG entry — **no service migration** — because
serde fills missing fields with defaults on read. The trade-off:
querying inside the payload needs JSONB operators (or GIN indexes,
roadmap), and the only relational projections are `pid` and `name`.

### 10.3 Operations

- `auto_migrate` is on in development (`cargo run -- start` migrates).
- Soft delete is application-level (`deleted_at`); all queries filter
  `deleted_at IS NULL`.
- Open question OQ-3: normalise condition codes / interventions into
  side tables once search lands, to enable code-level queries and
  candidate blocking.

#### Open enrolments after a merge or retirement (AD-49, H-006)

The [operator check](../operations/ad-49-open-enrolments.sql) reads one
snapshot of the registry. For each non-deleted enrolment with status
`active` or `on_hold` it checks the pathway by pid, including pathways
retired before AD-6. Report each enrolment on a missing or soft-deleted
pathway. On a live pathway, report each group of two or more open
enrolments for the same person together, including groups created by a
merge. A group calls for review even if no merge was recorded.

Return only the finding, pathway pid and sorted enrolment pids. Do not
expose the person reference, infer a successor or change any record.
The team reviewing the records decides whether the enrolments are intentional.

### 10.4 Bulk import / export — `bulk_jobs`

Async bulk operations (§9.4) add one table, `bulk_jobs`, per the
family-wide schema in
bulk import/export §3 — the
canonical column list lives there and is **not** restated. It tracks each
import/export job (`kind`, `format`, `status`, `params`, the
`rows_total`/`rows_created`/`rows_upserted`/`rows_to_review`/`rows_errored`
counts, `actor`, artifact URLs, and `expires_at` TTL), with
`UNIQUE (entity, kind, idempotency_key)` so a retried submit maps to the
same job. Jobs run on the axa `bg_pg` worker; artifacts (uploaded source,
export output, error report) live in the config-driven artifact store
(`src/bulk/store.rs`), selected by `CARE_PATHWAY_BULK_ARTIFACT_BACKEND`:
`local` (the default — `file://` references confined to
`CARE_PATHWAY_BULK_ARTIFACT_DIR`) or `s3` (any S3-compatible store, behind
the optional `s3` cargo feature, issuing presigned download URLs capped at
one hour). Requesting `s3` from a binary built without the feature is an
error rather than a silent fall back to local disk. See
`agents/share/bulk-import-export.md (not here)`
§12 for the full contract and the reasoning.

**Honest limit.** The S3 backend's key-safety and reference-parsing rules
are unit-tested, but a `put`/`get` round trip through a signed request
needs a live endpoint, which CI does not have. That round trip is covered
by an `#[ignore]`d opt-in test (`s3_round_trip_against_a_live_endpoint`)
runnable against `MinIO`; until someone runs it against a real store, the
S3 path is verified by the compiler and the parsing tests, not by
end-to-end evidence.

Care-pathway-specific notes:

- **Idempotency** is anchored on the §9.4 stable keys (a deterministic
  scheme-scoped identifier, the provider-scoped `(provider_id,
  pathway_code)`, or `pid`): re-submitting a file re-upserts the same rows
  to the same state.
- The matcher's **single schema** holds: the JSONB `data` column is the
  full `CarePathway` payload, so JSONL round-trips losslessly and CSV
  flattens per §9.4 (every repeated / nested field is a JSON-encoded cell);
  no bulk path bypasses the JSONB round-trip invariant (§5.5).

**Lost jobs (`src/bulk/reconcile.rs`).** A worker process
reconciles `bulk_jobs` with `axa_queue` at start and every five minutes, linking
them by the queue row's `name` and `args->>'job_id'`. A `queued` or `running` job
moves to `failed` when no queue row for it is alive and either one has `failed`,
or it has none and has not changed for 15 minutes (the row commits before the job
is queued). Both workers count: `BulkJobWorker` for native jobs and
`BulkExportWorker` for FHIR `$export`. `error` records `lost by the job queue`.
See bulk import/export §3.

**Expired files (AD-53, `src/bulk/retention.rs`).** A job's `expires_at` is fifteen minutes after a FHIR `$export` was asked for and
seven days after a native import or export. A process that runs jobs (one that serves the queue, or any when there is no queue) MUST,
at start and every five minutes, delete the input, output and error-report files of each job that has expired and has ended
(`completed`, `completed_with_errors`, `failed` or `cancelled`), and clear those references. The row stays. A `queued` or
`running` job MUST keep its files. A file the store does not delete keeps its reference, is logged and is tried again.

**A file and its row (ER-6).** A file is stored first and named by the job's row second. When the row is not written, or the job was
cancelled meanwhile, the file is deleted (`take_back` in `src/bulk/worker.rs`). The row is read again before that: a write that came
back as an error may have been made, and then the file stays, as it does when the row cannot be read. What is left is logged. A process
that dies between the two steps leaves its file, which nothing looks for.
`tests/requests/bulk.rs::a_file_that_no_job_names_is_not_left` fails the second step of each of the four writes.

