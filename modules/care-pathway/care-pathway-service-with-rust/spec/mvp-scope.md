# MVP scope

CRUD + Tantivy full-text/fuzzy/phonetic search + matching, with payload validation
(`condition_codes` ICD-10 / ICD-11 / SNOMED CT SCTID Verhoeff;
`identifiers` UUID / DOI shapes; `in_language` BCP-47 syntax;
`src/validation.rs`), OpenAPI 3 +
Swagger UI (`src/openapi.rs`, `controllers/docs.rs`), an audit log +
in-memory event stream on every CRUD/merge (`models/audit_logs.rs`,
`src/streaming.rs`), record merge (`src/merge.rs` + `models/merge_records.rs`,
`POST /merge`), offline PASETO v4.public verification (`src/auth.rs`,
embeds `authentication-verifier`; `/whoami` + audit `actor`), and blanket
`/api/*` auth enforcement (`auth::enforce` + an `after_routes` middleware
in `app.rs`) wired but **off by default** — gated by
`CARE_PATHWAY_REQUIRE_AUTH`. The durable event bus's
Phase-2 outbox/relay landed (`models/event_outbox.rs`, `src/relay.rs`),
default-off via `CARE_PATHWAY_EVENT_TRANSPORT` (`memory` unless set to
`outbox`). **Tantivy full-text/fuzzy/phonetic search** (`src/search/`)
replaces the `ILIKE` name search and backs search-blocked
`check-duplicates` candidates. **Privacy** (`src/privacy.rs`) provides
field masking (`provider_name` / `provider_id`), the always-masked
`/masked` view, and the audited GDPR `/export`, wired to the ABAC `mask`
obligation via `auth::authorize_record` + `auth::care_pathway_resource_attrs`
(`care_setting`, `sensitive_setting` for the mental-health/palliative
special-category settings). A pathway *template* names no patient, so
the masked field set is thin — see `src/privacy.rs`'s module docs for
why, and for the explicit note that the patient-identifying linkage
(`pathway_instances.subject_ref`) is a separate, not-yet-addressed
surface. The durable bus's real broker sink (BUS-3, `FluvioSink` in
`src/relay.rs`, behind this crate's own `fluvio` Cargo feature, off by
default) landed 2026-08-03, ported from case-service's BUS-1 reference —
see `agents/share/event-bus.md (not here)`. **Time-based analysis** (`src/tba.rs` +
`src/controllers/tba.rs`, spec §6.18, T-13) and **cross-service journey
links** (`continues_as`; `src/journey.rs` + `src/controllers/links.rs`,
spec §6.19) landed 2026-08-23 through 2026-08-27 — see the API surface
table above and `agents/share/time-based-analysis.md (not here)` /
`../../spec/time-based-analysis.md` for the full contract. The pathway
analytics suite T-14 builds on TBA. All twelve of this crate's own
backend sub-tasks have landed. T-14 also has a thirteenth,
front-end-only sub-task, T-14l, in the sibling
`care-pathway-ui-with-svelte` crate — out of this crate's own
scope, but also landed (2026-09-11), so T-14 is complete across both
crates. See
`../spec/13-tasks.md` T-14a/T-14m/T-14k/T-14b/T-14c/T-14d/T-14e/T-14f/T-14g/T-14h/T-14i/T-14j
for each one's documented scope deviations from its original spec
text: three landed out of T-14's own suggested build order, since each
needed none of the sibling T-14 sub-tasks ahead of it to be useful
now: **T-14a** (event-log/journey-feature bulk export codecs,
`src/analytics.rs` + `src/controllers/exports.rs`), **T-14m** (the
seeded synthetic journey-cohort generator + `journeys:seed` task,
`src/data/journeys.rs` + `src/tasks/journeys_seed.rs`) — both
2026-09-09 — and, all 2026-09-10, **T-14k** (disclosure control: the
shared `min_cell_count`/`Mode` primitive plus secondary suppression of
stratified marginals, `src/suppression.rs`, wired into
`cohort_time_analysis` and, closing a real gap, `cohort_constraints`),
**T-14b** (the directly-follows process map, pure graph-building
alongside T-14a's codecs in `src/analytics.rs`, suppressed per
node/edge via T-14k's primitive rather than per cohort), and **T-14c**
(journey variants — pathway strings via a `TreatmentPatterns`-derived
transform chain, its own new `src/variants.rs`, frequency/coverage
Pareto folding suppressed variants into a disclosed count rather than
listing them). **T-14d** (also 2026-09-10) landed *in* the suggested
order — the third of the "three derivations" trio right after T-14b
and T-14c: stage anchors + adjacent delays extend `tba::analyze`
directly (`StageAnchor`/`Delay`/`anchored_compliance` in `src/tba.rs`
itself, not a new sibling module); cohort compliance can score a named
two-stage interval instead of the whole clock
(`src/controllers/tba.rs`'s `?from_anchor=&to_anchor=`, or
automatically from a standard's own catalogue-declared anchor —
`cancer_fds_28_days` is the one standard that declares one, every
other standard stays whole-clock); an unreached anchor pair counts as
`Compliance::unreached`, a third verdict never folded into
`within`/`breached`; and T-14a's own reserved `anchors_delays` export
column is wired in the same change, since it is a per-instance
property T-14c's still-unwired `variant` column is not. **T-14e**
(2026-09-10, also in the suggested order — right after T-14d)
extends `src/tba.rs` again: `Observation`/`close_observation`/
`anchor_observation`/`KaplanMeier`/`kaplan_meier` (a censoring-aware
survival estimate over time-to-close, and — reusing T-14d's own
`from_anchor`/`to_anchor` pair — time-to-anchor) plus `LogRank`/
`log_rank` (a two-sample Mantel–Haenszel test, unit-tested but still
with no HTTP surface — see T-14f below for why landing the split
mechanism didn't change that). `?discontinued=event|censor`
(default `event`) selects whether a discontinued closure counts as
the Kaplan–Meier event or a censoring; the whole `survival` block is
withheld under the identical suppression decision as the percentile
detail, never a separate one. **T-14f** (2026-09-11, also in the
suggested order — right after T-14e) is a new file,
[`src/split.rs`](.././src/split.rs) (named `split`, not `rules`, since
`crate::instances` is already aliased `rules` throughout the
controller layer): `Predicate`/`Features`/`Rule`/`partition` for
`?contains=&excludes=` (AND / none-of, over
`stage`/`step`/`event`/`waste`/`outcome`/`setting`/`urgency`, reusing
`analytics::SegmentInput`/`StepInput`/`EventInput` — the same rows
T-14a's event-log codec already loads) and `split_table` — **the first
real caller of T-14k's own `Table`/`decide` primitive**, which had
stood ready but unused since T-14k landed. `?compare=true` reports the
complement side alongside the matched one; a lone small side recruits
its sibling's suppression even when the sibling alone clears the
floor, closing a real gap where a suppressed side's per-stage/per-waste
sums would otherwise be recoverable as `unsplit − complement`. Wired
into `time-analysis` and `constraints` only — `process-map`/`variants`
each have their own differently-shaped suppression and their own
notion of "compare", so wiring the same contract onto them is a
documented follow-up, not attempted here. `log_rank` itself is still
not called by this change: T-14f's split compares sides via the
already-computed cohort/compliance/survival figures, not a curve-vs-curve
log-rank test, which would need raw `Observation`s `Survival` does not
expose — a further, still-open follow-up beyond this change's scope.
**T-14g** (also 2026-09-11, again next in the suggested order) extends
`src/tba.rs` once more, not a new sibling module (a CONSORT step
record is mechanical bookkeeping, not a genuinely separate algorithm):
`AttritionStep`/`ATTRITION_STEP_LABELS`/`ATTRITION_RULE_PARENT`/
`attrition_trail()`/`attrition_rule_branch()`. Both `time-analysis`
and `constraints` gain an `attrition` key — the ordered pipeline steps
(`enrolled_on_pathway` → `status_filter` → `window` →
`degenerate_clock` → `coverage_floor` → `suppression`, plus
`rule_filter`/`matched`/`complement` when T-14f's split is active)
explaining the denominator inside the response. `window` and
`coverage_floor` are honestly disclosed, not invented: no such filter
exists in this crate yet, so both report zero exclusions.
`degenerate_clock` is the one exception worth naming: it discloses the
count of instances whose clock is not strictly forward
**without excluding them** — they stay in
`cohort`/`compliance`/`survival` exactly as they always have, so this
task changes no existing figure, only what is now visible about it.
**T-14h** (also 2026-09-11, again next in the suggested order) is a
new file, `src/data_quality.rs` (not a further `src/tba.rs`
extension — detectors over already-computed figures, not an
elapsed-time computation, the same reasoning T-14c's/T-14f's/T-14k's
own new files followed): `DQ_CODES` (an eight-entry closed vocabulary
matching T-14m's `DEFECT_CODES` name-for-name), eight `has_*`
detectors, `binary_entropy_bits` (Shannon entropy of a per-stage
present/absent Bernoulli variable), and `build_report`. HTTP surface:
`GET /api/care-pathways/{pid}/data-quality`
(`src/controllers/data_quality.rs`, `?status=&from_anchor=&to_anchor=`),
gated like the sibling cohort views — no record-level ABAC, the
blanket guard only. Missingness is reported **per stage** only, not
per field: the spec text names no field list, and inventing one would
be exactly the kind of unstated assumption this crate's discipline
refuses. This is the **first task to actually exercise T-14m's
generator** end to end rather than a hand-built fixture, and doing so
found and fixed two real generator bugs in `src/data/journeys.rs`: a
defect's own injected segment could itself be clipped by the base
instance's untouched random clock (`widen_clock_stop_past`), and
`terminal_without_clock_stop` cleared `closed_on` alongside
`clock_stop_at`, landing on the rarer double-missingness "as of now"
clock fallback rather than its primary "closed_on" one — which
incidentally tripped `coverage_below_floor` on every seed tried,
fixed by setting `closed_on` to the day after the journey's own last
segment activity. `open_segment_past_closure`'s dedicated instance
genuinely also fires `segment_clipped_by_clock` by design, not by
residual bug: an open segment on a terminal instance is clipped once
its effective end is bounded by "as of now" — exactly
`has_segment_clipped_by_clock`'s own stated rule. Accordingly, the
acceptance text's "each code exactly once per defect" is verified
per defect in an isolated one-instance cohort, not across one shared
eight-defect cohort, since several defects are, by construction, also
low-coverage or clock-clipped journeys that no fixed seed can reliably
keep apart at once.
**T-14i** (also 2026-09-11, again next in the suggested order) is a
new file, `src/conformance.rs` (a genuinely separate concern from
`src/tba.rs`, the same reasoning T-14b's/T-14c's/T-14f's/T-14h's own
new files followed — sequence-order comparison, not an elapsed-time
computation): `StepRecord`, `PairVerdict`
(`in_order`/`inverted`/`skipped` — a pair with either endpoint undone
verdicts `skipped`, but still counts against the fixed structural
`declared_pairs` denominator, same as a genuine inversion would),
`conformance()`, `CohortConformance`/`cohort_conformance()` (excludes
instances with fewer than two declared steps from its own denominator
rather than counting them either way). HTTP surface,
`src/controllers/tba.rs`: `load_step_records`/`count_escalation_events`
(per instance) and `load_conformance_inputs` (cohort, bulk, no N+1),
wired into `GET /api/instances/{pid}/time-analysis` (a new
`conformance` key) and `GET /api/care-pathways/{pid}/time-analysis` (a
new cohort `conformance` share, withheld under the identical
suppression decision `survival`/`split` already use) — **not**
`cohort_constraints`, since template conformance is not a
recoverable-time constraint finding. Unlike T-14h, this task does
**not** exercise T-14m's generator: `journeys:seed` has no defect
exercising step order at all, so `tests/requests/conformance.rs`
builds each instance through the real enrolment/step/event endpoints
and only backdates `done_on`/`closed_on` directly on the model — the
one pair of fields those endpoints always stamp at "now"/"today",
which would otherwise make every within-test-run completion order
indistinguishable. Also wires T-14a's own reserved `conformance`
journey-feature export column (`src/analytics.rs`'s
`journey_feature_row`, a third parameter alongside the analysis,
matching T-14d's `anchors_delays` precedent) — a compact scalar
summary, not the per-pair breakdown the dedicated endpoint carries.
**T-14j** (also 2026-09-11, again next in the suggested order — the
last of the twelve) extends `src/instances.rs` itself, not a new
sibling file (a "latest of several optional timestamps, past a
threshold" fold is a small extension of that module's own remit, not
a genuinely separate algorithm the way T-14b's/T-14c's/T-14f's/
T-14h's/T-14i's own new files were): `ACTIVITY_SOURCES`
(five-entry closed vocabulary), `LastActivity`, `last_activity()`
(folds segment start/end, step `done_on`, and event `occurred_at`
into the single most recent, falling back to `enrolled_on` — the
floor every instance has from the moment it exists), `is_stalled()`.
HTTP surface, `src/controllers/instances.rs`: `load_last_activity_inputs`
(bulk, three bounded queries, no N+1) and `stalled()`, wired at
`GET /api/instances/stalled?idle_days=N` (default 60, echoed;
`?idle_days=` falls back to the default on zero/negative/unparseable
input, matching pagination's own convention rather than erroring like
`target_days` does). **Scope decision:** a recorded review is not a
sixth, separate source — `POST .../review` already emits an
`instance_events` row (`kind: "review"`), covered by the generic
`event` source. Like T-14i, its own DB-gated round trip
(`tests/requests/stalled.rs`) builds fixtures directly rather than via
T-14m's generator, and backdates `enrolled_on` directly on the model —
the one field none of the activity-recording endpoints can set to
anything but "now"/"today", which would otherwise make a freshly
enrolled instance's own floor mask a deliberately old segment's
staleness. Every T-14 sub-task is now complete.

**Native (non-FHIR) bulk import/export** (spec §13 T-10, landed
2026-09-12) reuses the existing `bulk_jobs` table and `ArtifactStore`
(`src/bulk/`) FHIR Bulk Data `$export` already carried — one table
serving both, distinguished by `format` (`ndjson` for FHIR;
`jsonl`/`csv`/`tsv` for native), rather than a second migration.
Stable key (`src/bulk/stable_key.rs`): a **deterministic identifier**
(DOI / Wikidata / `GuidelineId` / URI / UUID, tried in that declared
order) → the **provider-scoped `(provider_id, pathway_code)`** pair →
the explicit `pid`. A blank or a placeholder such as `"N/A"` (matcher §8)
is no key. A keyless row runs the same search-blocked
`MatchingEngine::match_care_pathways` duplicate detection
`check-duplicates` uses and — above `Confidence::Medium`'s 0.7 lower
bound — is still **created** (never silently dropped) *and* queued in
a newly added `review_queue` table (`provenance = "import"`; this
crate had none — case's own BLK-5 precedent, not organization's, since
case also started from zero). Every written row goes through
`streaming::create_and_emit`/`update_and_emit`, so a bulk-imported
pathway gets the same event/audit/search-index side effects as one
created interactively. Export defaults to `crate::privacy::mask_pathway`
(masked); the unmasked `full` profile is `Destructive` under ABAC.
Every export is audited (SEC-B8: the audit write gates delivery — a
failed audit write fails the job rather than silently handing back an
unaudited export), even a zero-row one. Three disclosed scope
decisions, each documented in `src/bulk/`'s own module docs: **(1)**
the row's `active` (soft-delete) column round-trips on export but is
never applied on import — there is no bulk reactivate/deactivate
operation; **(2)** `in_language` (`Vec<String>`) is JSON-encoded like
every other array column even though crate spec §9.4's prose groups it
with the "one column each" scalars — read as "one column, whose cell
happens to hold JSON" rather than a contradiction; **(3)** the per-row
upsert takes a SEC-B3 stable-key advisory lock on its own transaction
and writes through `streaming::create_on`/`update_on` on it, so
concurrent imports of one key make one row (closed 2026-11-08). Scope is
**JSONL + CSV + TSV** (no Parquet) — this crate's existing
`ArtifactStore` already supports S3 (unlike organization's/case's
local-only BLK-5 rollout), so native bulk inherits that for free. DB-gated
round trip: `tests/requests/bulk.rs` (idempotent re-import by each
stable-key tier, CSV/JSONL round-trip, keyless dedupe-to-review, masked
vs. full export, zero-row export still audited, `include_soft_deleted`
rejection, unsupported-format `400`, `bulk-jobs` listing).

**CP-T1 (batch `/deduplicate`, landed 2026-09-13)** closes the one
remaining piece of the `review_queue` story T-10 left standing: a
pairwise batch scan over up to `CHECK_DUPLICATES_SCAN_CAP` (1000)
active rows, persisting hits into the *same* stored `review_queue`
T-10's bulk-import pipeline already writes to — `provenance = operator`
for a scan hit vs. `provenance = import` for a keyless bulk-import row,
both routed through the identical `review_queue::upsert` primitive
(`src/controllers/review_queue.rs::deduplicate`). `check-duplicates`'s
own scan cap (`CHECK_DUPLICATES_SCAN_CAP`, dead since spec §13 T-6
moved that endpoint onto search-blocking) is reused here for its
originally-intended purpose rather than left as inert historical
scaffolding. Mirrors organization's/case's own `/deduplicate`
implementation; does not merge anything (confirming a pair is a
separate, manual step). DB-gated round trip:
`tests/requests/review_queue.rs` (scan → list → confirm → `422` on
re-decide → `404` unknown; an unrelated pair below threshold is never
queued).

Still deferred (spec §13): instance-layer masking/authz for
`subject_ref`, and terminology-server code-existence checks.

The published key set
is fetched over HTTP once at boot when `CARE_PATHWAY_PASETO_KEYS_URL` is
set (fetched set wins; warn + env fallback via
`CARE_PATHWAY_PASETO_KEYS` otherwise — the service always boots), **and
then a background loop keeps re-fetching it**
(`CARE_PATHWAY_PASETO_KEYS_REFRESH_SECS`, default 3600), so a rotated
key reaches a running process with no restart; the ABAC policy
(`CARE_PATHWAY_ABAC_POLICY_FILE`) hot-reloads the same way (AU-2,
2026-08-01).

The full **compliance surface** (`src/compliance/`, spec §12) — the
family's reference implementation of
`agents/share/compliance-for-healthcare.md (not here)`
§2 — landed 2026-07-25 through 2026-08-04: a tamper-evident audit hash
chain, keyed HMAC integrity MACs with per-domain HKDF subkeys
(`src/compliance/mac.rs`, embedding the shared `integrity-mac` crate),
MAC'd external-witness chain checkpoints
(`src/compliance/checkpoint.rs` — closes the tail-truncation blind spot
the hash chain alone cannot see), row-level record content hashing,
read/disclosure auditing, GDPR Art. 17 erasure, and a SOUP register +
CycloneDX SBOM + machine-checked requirement→test traceability.
`cargo run -- task integrity_key`/`integrity_resign` generate, check, and
re-sign the MAC key without ever logging it. The mounted **FHIR R5**
surface (`src/fhir/`, `controllers/fhir.rs`, spec §12.3) maps the
stored DTO to `PlanDefinition`, with `$validate`, conditional SMART
discovery, and a durable (worker + artifact-store) Bulk Data `$export`.
Family-wide activation order for the compliance controls (all default
off/inert):
`agents/share/runbooks/integrity-activation.md (not here)`.

Auth pivot done in this crate: the family moved from RS256 JWT + JWKS to
cookie sessions + short-lived PASETO v4.public verified offline against a
published Ed25519 key (RS256/JWKS decommissioned); the
`CARE_PATHWAY_REQUIRE_AUTH` flag and enforcement semantics are unchanged,
only the credential changed. See
agents/share/authentication-sessions.md (not here)
(source of truth); `src/auth.rs` verifies PASETO via the
`authentication-verifier` crate (0.9.0, `from_paseto_keys_*`).
