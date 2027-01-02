# Changelog

Each entry says what was not done or not verified. Per-crate changelogs hold the detail. Ended months have files of their own:
[November 2026](CHANGELOG-2026-11.md), [October 2026](CHANGELOG-2026-10.md). When a month ends, run `python3 scripts/split-changelog.py`
and add its link here.

## 2027-01-02 — Dependabot updates: Lily Design System packages, tokio and the nextest installer

- **Changed:** in all six web UIs, `@lilydesignsystem/svelte-headless` 0.26.0 (patient administration 0.27.1) and, where used, `themes` 0.18.0 and `picker-bar` 0.13.1; in patient administration also `svelte-calendar` 0.9.2, `svelte-data-grid` 0.13.1, `svelte-gantt-chart` 0.11.1, `svelte-kanban-board` 0.10.2, `@sveltia/i18n` 1.7.0, `svelte` 5.63.1 and `typescript-eslint` 8.79.0.
- **Changed:** `tokio` 1.55.1 in the care pathway's authentication verifier, and `taiki-e/install-action` v2.91.12 in CI and the release workflow.
- **Not done or not verified:** the pages were not looked at by eye after the theme and component updates; they are checked by the unit and browser tests only.

## 2027-01-02 — A moved file no longer skips the jobs that read it where it was

- **Fixed:** CI, `ci-local.sh`, the pre-push hook and the clinical-impact check listed changed files with rename detection on, so a moved file appeared only under its new name. Moving a file that a job reads into a documentation path skipped that job, and `ci-ok` passed.
- **Not done or not verified:** past pushes were not searched for a job skipped this way; the nightly run covers everything.

## 2027-01-02 — A busy client is no longer told that its sign-in failed (H-049)

- **Fixed:** with the lockout on, an ordinary rate-limit refusal was answered "too many failed sign-ins from this address", counted in `ehr_lockouts_total` (which raises the password-guessing alert) and audited as a lockout that never happened. It now says "too many requests" and only the rate-limit row is written.
- **Not done or not verified:** false `lockout` rows already in an audit trail cannot be removed; one beside a `rate-limit` row at the same moment is likely false. Tested with the two layers and no database.

## 2027-01-02 — An escaped patient id no longer skips the check on a replayed write

- **Fixed:** with `Idempotency-Key`, a patient id written with a percent escape (`%2D` for `-`) was not recognised when the kept answer was replayed: it was given without deciding access again, and the audit row named no patient. The id is now read as the route reads it.
- **Not done or not verified:** stored audit rows of such replays still name no patient; they were not looked for. Only the caller who made the first request could get the answer.

## 2027-01-02 — The audit check and the restore drill no longer report the wrong thing

- **Fixed:** `audit-verify-check.sh` with a setting missing exited 1 or 2, which mean tampering and a key not held. It is now 3, no verdict. An intact answer that could not be written to the log exited 0; it is now 3, and the sample unit makes the log directory.
- **Fixed:** the restore drill passed with an empty or wrong source database. A source with no `patient_versions` or `audit_events` table now fails before the dump.
- **Fixed:** the drill put the auditor's token on `curl`'s command line, and `--keep-dump` wrote over a file that was there, keeping its permissions. The token now goes on standard input, and an existing file is refused.
- **Not done or not verified:** the database passwords in the drill's URLs are still visible in a process list. The sample units have not been run under systemd. The drill's token change is checked by reading the script, not by a run against a service.

## 2027-01-02 — A misspelled key in a consent or an allergy is refused, not dropped (H-006, H-018)

- **Fixed:** `{"effect":"permit","actor":["nurse"]}` (for `actors`) was accepted as a permit for every role, and `until` (for `end`) as a consent with no end. A misspelled `criticality` on an allergy was lost with a 201. Both routes now answer 422.
- **Changed, for integrators:** a client that sends extra keys to these routes is now refused.
- **Not done or not verified:** consents and allergies already stored with a value lost this way cannot be told from ones written as meant, and were not looked for. Other write routes still ignore unknown keys.

## 2027-01-02 — Four FHIR faults: a failed read, a drill record made real, a former name made current, a lost filter (H-002, H-012, H-033)

- **Fixed:** a contact system such as `mobile`, accepted by the JSON route, made the FHIR read of that patient, and any bundle holding them, answer 500. It is now written `other`.
- **Fixed:** a drill record read from FHIR and created again became a real patient. That create is now refused.
- **Fixed:** a former name, number or address (`use: old`) was stored as a current one. It is now refused.
- **Fixed:** a repeated search parameter kept only the last value, so `patient=A&patient=B` on `AuditEvent` showed only B's trail. It is now refused.
- **Not done or not verified:** other nested elements (`address.line`, `name.use` other than `old`) are still dropped without saying; whether they should be refused is a decision. The JSON route still accepts any contact system. Drill records already created through FHIR are not searched for.

## 2027-01-02 — The record's mobile apps keep "not viewable" in a search answer (H-002)

- **Fixed:** both cores dropped `not_viewable`, so a search naming a patient whose record may not be shown read as an empty list, "found nobody", which invites a second record. `SearchOutcome` now carries it.
- **Not done or not verified:** there is no search screen yet, so nothing shows it, and no words for it were added. A screen must also not say nobody was found while a next page remains (CQ-49).

## 2027-01-02 — The daily audit check needs the service's own answer

- **Fixed:** `scripts/audit-verify-check.sh` took any HTTP 200 as an intact audit chain, so a proxy or maintenance page answering 200 raised no alarm. It now needs `"intact": true`, and exits 3 (no verdict) without it. A scheduler that copied the script must take the new copy.
- **Fixed:** the restore drill started the service with the deployment's `DB_URL_FILE` beside `DB_URL`, which it refuses, so a good restore reported a failed chain check. The runbook's drill commands now wait for the scratch database.
- **Not done or not verified:** neither was run against a deployment. The first push failed CI: the new test case needed `curl`, which the pinned database image does not have; it now brings stand-ins.
## 2027-01-02 — The billing pages say which field the service refused

- A badly shaped code was refused with only "The request body does not fit this route". The message now adds the claim line and field the service points at.
- Not done or verified: the browser tests do not cover a real refusal of this kind.

## 2027-01-02 — The intensive care forms refuse all-zero running rates and list RASS in order

- A SOFA form saying a catecholamine was running with every rate at 0 was scored as none (ICU H-010). The CAM-ICU list of RASS levels started at 0 and put -5 to -1 after +4 (ICU H-012).
- Not done or verified: no person has used the screens; no clinician has reviewed the change.

## 2027-01-02 — Take the minimatch fix in four module UIs (HO-22)

- Move `minimatch` from 11.0.21 to 11.0.31 (GHSA-p9q2-3w37-w9wr, moderate) in the lockfiles of the clinical decision support, intensive care, patient administration and revenue cycle UIs, with the lockfile changes of pull requests 50 to 53. It is a development dependency of the lint tools. 11.0.33 was not taken: it was under two days old.
- Verified in each: frozen install, lint, `svelte-check`, unit tests and `pnpm audit`. Not run locally: browser tests. The other open dependency pull requests are untouched.

## 2027-01-02 — The intensive care About page says when the safety officer cannot be read

- When the service answered for the tables and not for the site, the page left the Clinical Safety Officer line out. It now says that it could not be read.
- Verified by a render test. Not done / not verified: not seen in a browser with a failing service.

## 2027-01-02 — Mutation tests run with cargo-nextest

`scripts/mutants.sh` and a hand-typed `cargo mutants` run the tests with cargo-nextest, in the patient administration copy too, which kills a test that a mutant makes hang, even one that ignores `SIGTERM`. Install `cargo-nextest` to run them. **Not done / not verified** — no full mutation run: a sample of each crate only. Nextest runs no documentation tests.

## 2027-01-02 — The SOFA form no longer drops a typed catecholamine rate (ICU H-010)

- With "None running" or "Not recorded" chosen, a rate typed below was discarded. With "None running", a norepinephrine rate of 0.5 was scored as no catecholamine (cardiovascular 0 where 4 was due). The form now stops, names the field and keeps what was typed. A number too large to hold is also refused; it was sent as not recorded.
- Verified: unit tests, lint, `svelte-check` and the UI's browser tests. Not done / not verified: no browser test of the new message, and no clinician has reviewed it. H-010 is not accepted or closed.

## 2026-12-31 — Add idle processor and database transaction budget to load harness (FH-8)

- Add `idle` budget (`max_cpu_percent: 5`, `max_db_tx_per_second: 2`) to [budgets.json](scripts/load/budgets.json), pure idle sampling/evaluation helpers (`parsePsCpuSeconds`, `summariseIdle`, `checkIdleBudget`) in [lib.mjs](scripts/load/lib.mjs), and `--profile idle` (plus `--idle-seconds`, `--service-pid`, `--db-url`, `--psql`) in [run.mjs](scripts/load/run.mjs) failing closed on missing or backwards counters (`ER-7`).
- Wire [run-local.sh](scripts/load/run-local.sh) to pass the service PID, scratch database URL, and `psql` path to `run.mjs` and skip the 5 Hz wait sampler on `--profile idle` so the sampler does not inflate idle database transactions; document the profile and budgets in [spec/performance-testing.md](spec/performance-testing.md), add unit and end-to-end tests in [test_load.mjs](scripts/load/test_load.mjs), tick `FH-8` in [tasks.md](tasks.md), and regenerate [spec/14-implementation-status.md](spec/14-implementation-status.md).
- Verified `docs-load-harness.sh` (`test_load.mjs` passing under budget and failing above CPU budget, above DB tx/s budget, and when unmeasured) and docs/status/link gates. Not measured: not yet run live against a compiled release service binary and PostgreSQL 19 scratch database.

## 2026-12-31 — Correct the translated skill pages and discussion posts too

- The audit's correction that the status page holds counts, and that each project's specification says what is built, had reached only the English files. The 27 translations of the skill and 126 translated discussion post drafts now say it.
- Not done / not verified: the new sentences are machine-written and no speaker has reviewed them. Anything already posted to GitHub Discussions from these drafts was not changed.

## 2026-12-31 — Take the stubs out of the real-stack browser tests

- The sign-in tests against a real Keycloak and API imported the same `test` as the stubbed browser tests, so from that day's change to the stubs, stubs answered their calls. 19 of them failed in the nightly run, and the tutorial commands after them did not run. The wait for hydration is now in `tests/e2e/hydrated.ts`, which those tests import, and a unit test fails if they import the stubs again.
- Not done / not verified: the real-stack tests were not run after this change (port 8081 on this machine was in use by another stack), and they run only nightly or by hand, not on a push.

## 2026-12-31 — Give the Redis script its image again

- Removing the unused Redis from `compose.yaml` (audit finding 36) left `scripts/podman-redis.sh` with no image to read, so the live session tests failed in hosted CI. It now takes the pinned image from the service's `compose.test.yaml`, and `scripts/test_check_image_pins.py` fails when a script asks a compose file for an image it does not name.
- Not done / not verified: the local smoke gates do not run the live Redis tests, so this fault passed them. It was run by hand.

## 2026-12-31 — Correct the smaller documentation claims (audit finding 36)

- "FHIR R4 as both data model and API" is gone from the [README](README.md), `llms.txt`, [RFC.md](RFC.md) and [purpose and vision](spec/01-purpose-and-vision.md): the record is kept in its own tables and part of it is answered as FHIR. The vision still names FHIR as the target for both; [the domain model](spec/05-domain-model.md) says what is built.
- [SECURITY.md](SECURITY.md) lists `/_dependencies` among the unauthenticated paths. The README and FAQ say the compose stack starts a cache that nothing in it reads.
- [BENCHMARKS.md](BENCHMARKS.md) no longer cites a soak waits file that does not exist or says the nightly has not run, and gives the soak's p95 window by window, the worst (33.66 ms) included.
- The [service specification](electronic-health-record-service-with-rust/spec/index.md) called the metrics both built and not built, and counted three counters. [The requirements trace](spec/requirements-trace.md) now names tests for FR-1.5 and FR-9.7 and says what each lacks; "three lists" for labels is now six.
- [check-doc-claims.py](scripts/check-doc-claims.py) also holds SECURITY.md's list of unauthenticated paths against `openapi.json`, and the FHIR sentence.
- Not done / not verified: `compose.yaml` still passes `SMTP_*` settings that nothing reads and still runs the unused cache; the comment at the top of `metrics.rs` still says there are no labels. The benchmarks were not run again, and the traced tests were not run for this change. Translated pages were not changed.

## 2026-12-31 — Say where "what is built" is written, and stop denying features that exist (audit finding 17)

- The [README](README.md), [AGENTS.md](AGENTS.md), [SECURITY.md](SECURITY.md), `llms.txt`, the tutorials, the agent skills and other pages sent readers to [spec/14-implementation-status.md](spec/14-implementation-status.md) for what is built. That page holds counts. They now point at each project's specification.
- Correct sentences that denied what exists: the root [spec index](spec/index.md) ("No code exists yet"), `llms.txt` ("nothing stores a referral yet"), [protected information](spec/access-control/protected-information.md) and [access control](spec/access-control/index.md) (masking, consent, break-the-glass), [functional suitability](docs/functional-suitability/index.md) ("No clinical record exists yet", and a sentence attributed to the requirements that they do not contain), and the label rows of the suicide-watch, trauma and analytics pages.
- [check-doc-claims.py](scripts/check-doc-claims.py) now fails on a sentence that sends a reader to the counts for what is built, and on each of those denials while what it denies is in the tree.
- Not done / not verified: only the English pages were corrected. The translated agent skills and discussion templates still name the counts page. The corrected pages were not re-read for every other stale statement, and no clinician or data protection officer read them.

## 2026-12-31 — Stop the API surface page calling served routes "planned" (audit finding 16)

- [spec/09-api-surface.md](spec/09-api-surface.md) marked `/api/patients`, `/api/patients/{id}`, the FHIR R4 types and `Patient/$match` as planned. They are served. The rows now say what `openapi.json` serves, `/fhir/R5/Immunization` is listed, and the paths that need no token name `/_dependencies` and `/metrics` beside the health probes.
- [check-doc-claims.py](scripts/check-doc-claims.py) now compares that page with `openapi.json`; it failed on all of this before the change.
- Not done / not verified: the other rows' descriptions were not re-read against the handlers, and `/api` paths that no row names are not looked for (the page lists a selection; `openapi.json` is the full list).

## 2026-12-31 — Draw the two unbuilt paths in the README diagram as dashed (audit finding 15)

- The [README](README.md) diagram drew the phone apps calling the API, and the database feeding the outbox, as solid lines, which its own legend reads as built and tested. Neither app has an HTTP client, and nothing calls `outbox::enqueue`. Both lines are now dashed and say why.
- Add [check-doc-claims.py](scripts/check-doc-claims.py) with [its tests](scripts/test_check_doc_claims.py) to the `docs-links` gate ([spec/local-ci.md](spec/local-ci.md)): it failed on both lines before the change.
- Not done / not verified: nothing was built in the apps or the outbox. The check reads only these two edges; the diagram's other solid lines were not checked by it.

## 2026-12-31 — Sign-out removes the cookie when the session store is down (H-025)

- If Redis did not answer, sign-out failed with an error and left the session cookie in the browser. The cookie is now removed whatever happens, and the answer says that the session, and the sign-in at the identity provider, may remain.
- Update the [UI specification](electronic-health-record-ui-with-svelte/spec/index.md) and `H-025` in [hazard-log.csv](governance/clinical-safety/hazard-log.csv).
- Not done: the session is not ended later when the store comes back; the sentence is English only; tried with a failing store in a unit test only, not with a real Redis or browser.

## 2026-12-31 — Do not let a flood of sign-ins stop the next one (H-116)

- With sessions in memory, 10,000 unfinished sign-ins, which anyone can start, made every new one fail, saying the identity provider was not reachable. A full list now drops its oldest attempt. A failure of the session store is now said as itself (503) and not as the provider's (502). Sessions are still refused at their cap.
- Update the [UI specification](electronic-health-record-ui-with-svelte/spec/index.md) and add `H-116` (`open`) in [hazard-log.csv](governance/clinical-safety/hazard-log.csv).
- Not done: no limit by address; a fast enough flood can still drop an attempt that somebody is in the middle of; the new error sentence is English only, like the one beside it; not load-tested.

## 2026-12-31 — Stop the "stubbed" browser tests calling whatever listens on port 1241

- The Playwright configuration set no `EHR_API_URL`, so every call a test had not stubbed went through the proxy to `http://localhost:1241`: 4,695 calls over 221 tests in one theme, counted with the port closed. Both preview servers now point at a closed port; unstubbed reads of an empty chart are answered by [default-stubs.ts](electronic-health-record-ui-with-svelte/tests/e2e/default-stubs.ts), and any other unstubbed call fails the test.
- Nine tests had passed only because a section failed to load (a loose label matched one field while the other forms were missing, or a warning came from a call nobody stubbed). Their selectors and stubs are now explicit; none was removed or loosened.
- Not done: the calls made by a test's own `request` fixture are not watched (they meet the closed port); the default answers are written by hand and nothing checks them against the service's OpenAPI document; the Keycloak and phone-width configurations were not run.

## 2026-12-31 — Make the sign-in state test fail when the state check is gone

- The test that "refuses a state mismatch" passed with the check deleted: its stub answered with a wrong nonce, so the later nonce check threw the same error type. The stub now answers with the attempt's own nonce, the test expects "state mismatch" and that no code reaches the provider, and the provider-error case is checked the same way. Shown by deleting each check in turn ([auth.test.ts](electronic-health-record-ui-with-svelte/tests/unit/auth.test.ts)).
- Test only; the product code was right and is unchanged. Not done: no other sign-in test was mutated.

## 2026-12-31 — Put back the whole of a draft after an idle sign-out, or say what is missing (AD-51, H-115)

- A field with neither `id` nor `name` (36 checkboxes and radio buttons) was left out of the draft without a word, so a refusal of treatment ticked "may be another person's" could be saved as certain. Each now has an `id`, and a census test keeps it so.
- What cannot be put back (a form that is closed again, an option not offered, a value the field will not take) is now listed on the page and kept until the person deletes the list. Putting back stops at the first key or pointer press. An unchosen radio button is no longer sent a `change`, which made Svelte choose it.
- Update the [UI specification](electronic-health-record-ui-with-svelte/spec/index.md), the privacy page's line about `ehr.draft`, `H-025`, and add `H-115` (`open`) in [hazard-log.csv](governance/clinical-safety/hazard-log.csv).
- Not done / not verified: no run in a real browser or with a live sign-in; no clinician has reviewed it; the new words are machine-written and unreviewed in every language but English.

## 2026-12-31 — Patient administration: say which checks run (audit finding 34)

- The module's README, specification, security policy, conformance evidence and operating pages described a hosted CI of its own, including browser accessibility checks, a FHIR validator run, a restore drill and releases. GitHub ignores workflows in a nested `.github/`, so none of that runs. The README now lists what the root CI runs for the module and what it does not, and the other pages say so or link there.
- Not done: no missing suite was wired into CI (AC-16), the nested workflow files are left in place, and specification requirements written about them were annotated, not rewritten. Other pages in the module may still say "CI" about a check; the README's list is the accurate one. Documentation only.

## 2026-12-31 — Patient administration: one unreadable no-show assessment no longer stops the pass (audit finding 26, PAS H-10)

- The daily pass stopped at the first appointment it could not assess, so every later one kept an old score and the call list was not refreshed, every hour. It now logs each failure, assesses the rest, refreshes the call list, and then returns the first error, so the job is still recorded as failed.
- Not done: a stored assessment that does not read back is not repaired, and stays first in the queue on every pass. No ordinary way of making one was found. Synthetic records only; scoring is off by default.

## 2026-12-31 — Patient administration: keep the outbox and the audit panel for administrators (audit finding 8, PAS H-36)

- A verified read-only or write token could read the event outbox, whose rows can name a person and a suspected condition, and the latest audit entries on the dashboard. Everything under `/api/admin` now needs `access=admin` or the service token, by prefix, and so do `/dashboard`, `/dashboard/audit` and the audit of one patient or practitioner.
- A caller that used a write token for dead-letter replay or skip, or opened the dashboard without the administrator attribute, now gets 403.
- Not done: the staff suspicion routes still show suspicions by design, the separate operator front-end has no roles and still shows its audit panel, and no deployment or Clinical Safety Officer checked the new row.

## 2026-12-31 — Patient administration: the settings start-up test checks all five subsystems (audit finding 27)

- The test set `PAS_WORKING_DAYS`, which is not a setting, and checked two of the five names, so three checks could be deleted with it green. It now uses `PAS_NON_WORKING_DAYS` and asserts all five. Deleting the suspicion profile, triage target or calendar check makes it fail.
- Test only: no behaviour changed.

## 2026-12-31 — Read the code after a test item in the arithmetic gate (audit of 31 December, finding 31)

- Both copies of `check-checked-arithmetic.py` stopped reading a file at its first `#[cfg(test)]`, so whatever followed a test item was never checked. Each now cuts only the test item itself, reading braces in strings and comments as text; [test_check_checked_arithmetic.py](scripts/test_check_checked_arithmetic.py), in `service-checked-arithmetic`, holds both to it (22 failures before).
- It then found three things, now fixed: a `saturating_add` in the care pathway search (an overflowing page is now an error), an `unwrap_or_default` in patient administration's work queue, and an unreadable request-id header logged as if absent (it is now logged as unreadable).
- Not done / not verified: `fmt` and `clippy` passed on both crates; their tests were not run. The gate reads text, not Rust's syntax tree. No hazard row changed: nothing a clinician sees differs.

## 2026-12-31 — Lint the care pathway UI with ESLint (audit of 31 December, finding 33)

- The care pathway UI's `lint` only checked format. It now runs ESLint with the config and versions the other UIs use, and the nine errors that found are fixed, none excepted: five unkeyed `each` blocks, two `Map`s changed after being made, a needless mustache and a rethrown error that dropped its cause.
- [test_ui_lint.py](scripts/test_ui_lint.py), in `docs-gates`, fails when a UI's `lint` does not run ESLint; it named this one before the change. The lockfile gains 106 packages and moves no version.
- Not done / not verified: the lint, type check, unit tests and a build ran; the browser tests did not. `svelte-check` still warns of 16 deprecations.

## 2026-12-31 — Run the tests that read a document when it changes (audit of 31 December, finding 10)

- A change to a feature file the service executes, the HL7 samples page, or a document a module's tests read was classed as documents only: no test job ran and `ci-ok` was green. [ci-changes.sh](scripts/ci-changes.sh) now runs the reading project for `spec/features/`, the samples page, nine patient administration documents and pages, a care pathway crate's README, and the vaccinations and nutrition READMEs that `crate_pages` reads (the last two, and `operations/`, were not in the report).
- The census in `test_ci_changes.sh` scanned three projects and only outside each one. It now uses [ci-test-reads.py](scripts/ci-test-reads.py) over every project; with the old rules it failed on each of the files above.
- Not done / not verified: the census reads literal paths and a named directory's own documents, so a path built at run time or a walk of a whole tree is still left to the nightly run. No run on GitHub.

## 2026-12-31 — Pass the service's settings through compose.yaml (audit of 31 December, finding 23)

- [compose.yaml](compose.yaml) listed only some of the service's `EHR_*` settings, so the other 44 (the MLLP listener, Keycloak, packs, rate limits, the second factor and the rules files among them) set in the shell were dropped without a word. Each is now passed on when set, and absent otherwise.
- `check-compose-settings.py` compares the file with `setting_names.rs` in both directions; only `EHR_REQUIRE_AUTH` and `EHR_ALLOW_UNKEYED_AUDIT`, which the stack fixes, are listed as not passed. It named the missing settings before the change. No hazard row changed: this file runs a local stack with made-up data.
- Not done / not verified: the stack was not started with any of them; a setting that names a file still needs that file mounted, which compose does not do; the MLLP port is not published.

## 2026-12-31 — Take the unused Redis and SMTP settings out of compose.yaml (audit of 31 December, finding 36)

- [compose.yaml](compose.yaml) passed four `SMTP_*` settings that nothing reads, ran a Redis that nothing was given the address of, and sent readers to a status page of counts for what is built. All three are gone; its header says how to give the UI a Redis of your own, and names the service specification. The README, FAQ, data-flow note and skill page no longer say the stack has a cache.
- `check-compose-settings.py` now also fails on a name handed to the service or UI that neither reads, and on a service with no published port that no other service names; it reported the four names and Redis before the change.
- Not done / not verified: the stack was not built or started after the change (`podman compose config` accepts it). The standalone `scripts/podman-redis.sh`, the test compose file and the example deployment keep their Redis; `compose.test.yaml` says itself that its one can go.

## 2026-12-31 — Pass the UI's settings through compose.yaml (audit of 31 December, finding 9)

- The `ui` service of [compose.yaml](compose.yaml) listed only `EHR_API_URL`, so sign-in settings in the shell were dropped without a word, and against an API that requires a token the UI could show only public pages. It now passes on every setting of the UI's `src/env.ts` when the shell sets it, and its header says what signing in needs.
- [check-compose-settings.py](scripts/check-compose-settings.py), in `docs-containers`, fails when a UI setting is read and not passed on; it named eleven before the change. H-025 records that compose sets neither cookie setting by itself.
- Not done / not verified: the file still signs nobody in by itself, and no sign-in through this stack was run. Its `keycloak` profile is plain http on the host's loopback, which the UI container cannot reach; making that work needs an https issuer in the stack and is for a maintainer to decide. `scripts/try-it.sh` remains the way to try the whole system.

## 2026-12-31 — Block known exploited vulnerabilities from a pinned CISA list (audit of 31 December, finding 12)

- The image check read a `KEV` field that Trivy never writes, and only after dropping everything below HIGH, so its rule against known exploited vulnerabilities could not fire on a scan. [check-image-vulns.py](scripts/check-image-vulns.py) now blocks a finding of any severity, excepted or not, whose CVE id is in [known-exploited-cves.txt](governance/known-exploited-cves.txt): CISA's catalogue of 30 December (1,882 ids), refreshed by [refresh-known-exploited.py](scripts/refresh-known-exploited.py). A missing or cut-off list fails the check.
- Its self-test covers MEDIUM, LOW, unknown severity, an excepted HIGH and a match by vendor id. A change to the list or to the exceptions now runs both image builds in CI, and the release checklist says to refresh the list before a tag.
- Not done / not verified: nothing refreshes the list by itself, and its age warns and does not fail. The kept scan of the UI image (32 findings) still passes; no service image scan was at hand, so CI's next container job may block on a listed finding in it.

## 2026-12-31 — Fail the CI step that picks jobs when it cannot answer (audit of 31 December, finding 32)

- The `changes` step of [ci.yml](.github/workflows/ci.yml) runs under `set -euo pipefail` and fails unless all five flags are `true` or `false`. A failed `git diff` had set every flag to `false`, and a classifier that failed or said nothing left them empty; `ci-ok` accepts the skipped jobs.
- [test_ci_which_jobs.py](scripts/test_ci_which_jobs.py), in `docs-ci-changes`, runs the step's own script as GitHub does; three of its five cases failed before the change. The step's entry in `check-gates.py` follows its new first line.
- Not verified: the step has not yet run on GitHub with this change.

## 2026-12-31 — A change of access policy withdraws exports built before it (audit finding 30, care pathway H-003)

- A finished, masked export was checked against its asker's token only. The access policy is reloaded while the service runs, so a new rule that denied one of its pathways left the file downloadable. Each export job now keeps a digest of the policy in force, and is served only while it matches. This covers the native export and FHIR `$export`.
- Any policy change withdraws every earlier export, whether or not it touches the file, and so do exports asked for before this change: ask again.
- Not done / not verified: the digest is taken when the export is asked for, so a policy changed and changed back while the file is built is not noticed; the file itself stays on disk until it expires; a copy already downloaded is out of reach.

## 2026-12-31 — A takeback cannot predate the payment, and keeps its reason (audit finding 29, revenue cycle)

- A takeback dated before the claim's first remittance was accepted, and the payer's reason was dropped, so a line could go back to outstanding with nothing to say why. It is now refused, and each line lists its takebacks with their days and reasons (`taken_back`).
- Not done / not verified: a takeback still does not make a line denied, which is for billing review (RV-2); the UI shows no takebacks; a new public field is a breaking change for a release of the library, not yet versioned or published; no billing professional has reviewed this.

## 2026-12-31 — The care pathway comments say the key set is re-fetched (audit finding 35)

- Two comments in `auth.rs` and one spec passage said the PASETO key set is fetched once and that a refresh loop is future work. `spawn_key_refresh` has run since AU-2; they now say so.
- Not done / not verified: a documentation change only; no behaviour changed and no test was added.

## 2026-12-31 — A care pathway pair that is only advised for merging is not called merged (audit finding 6, care pathway H-010)

- The batch scan stores `automerged` for a pair it advises merging. Nothing merges it, but the screen called it "Auto-merged", left it out of the default list and offered no decision, and the service refused one with `422`.
- The screen says "Merge advised, not merged", the list opens on the pairs that still need a decision (the new `status=undecided`: `pending` and `automerged`), and `POST …/review-queue/{id}/decision` accepts either. The first decision still stands. The two changed queries have new offline query files.
- Add care pathway hazard H-010 (`controlled-unreviewed`).
- Not done / not verified: confirming a pair still does not merge it; no clinician or speaker has reviewed the wording, and every non-English string is machine-written; of the service's database tests only the review queue's were run, and the two offline query files were edited by hand, not regenerated with `cargo sqlx prepare`.

## 2026-12-31 — A medicine with no name is unchecked, not clear (audit finding 28, pharmacy H-002)

- The interaction check dropped a blank entry from the medication list and did not say so, so a list with an unnamed medicine could come back with nothing found and nothing unchecked. It is now listed in `unchecked`, once, as an empty string, and a blank name in the knowledge base matches no blank medicine.
- Not done / not verified: nothing calls the crate yet, so no screen shows it; a caller has to word the empty string as "a medicine with no name"; no pharmacist or clinician has reviewed this.

## 2026-12-31 — A key address or `EHR_METRICS` word that can never work stops the start (audit finding 22)

- `EHR_PASETO_KEYS_URL=ftp//typo` started and was retried for ever, and `EHR_METRICS=yes` meant off with nothing said. A key address that is not `http` or `https` with a host, and a metrics word other than `1`, `true`, `0`, `false`, `no`, `off` or blank, are now start errors ([auth.rs](electronic-health-record-service-with-rust/src/auth.rs), [metrics.rs](electronic-health-record-service-with-rust/src/metrics.rs)). A deployment that set another word will no longer start.
- Red first: the new boot test in `tests/runtime_boot.rs` started for each before the fix for it.
- Not done: an address that is well formed but wrong is still retried as before; `electronic-health-record check` does not check either setting. No hazard row: neither changes what a clinician sees once the service runs.

## 2026-12-31 — Refused token and export-job calls leave an audit row (audit finding 20, H-010)

- Revoking or describing a token that is not there (or at a version it has left), and asking for an export job or its file that is not the caller's own, answered 404 or 409 and left no row ([api_tokens.rs](electronic-health-record-service-with-rust/src/controllers/api_tokens.rs), [audit.rs](electronic-health-record-service-with-rust/src/controllers/audit.rs)).
- Red first: the four routes were added to `tests/audit_attribution.rs`, and the first of them left no row.
- Not done: a version conflict on a token was not tested on its own, nor another auditor's job with login on; no census finds the next route that forgets.

## 2026-12-31 — An HL7 list setting of only commas stops the start, and the log says what a client CA does (audit findings 19 and 21, H-021)

- `EHR_MLLP_TLS_CLIENT_NAMES`, `_SENDING_APPLICATIONS`, `_VERSIONS`, `_EVENTS` or `_PATIENT_ID_TYPES` set to `,` gave an empty list, which turns the check off. Each is now a start error. With a client CA and no names the log said the CA was missing; it now says any certificate from it is taken ([mllp.rs](electronic-health-record-service-with-rust/src/mllp.rs)). `mllp::Config` has a new public field, `client_ca`.
- Red first: both tests failed before the change.
- Not done: two tests in `tests/mllp_feed.rs` (the log capture one and the queue one) failed in runs with two test threads and passed alone and with one thread; they were not changed.

## 2026-12-31 — A FHIR update no longer removes "no middle name" (audit finding 18, H-002)

- FHIR has no place for `no_middle_name`, so a resource sent back as it was read removed it. A FHIR `PUT` now keeps it on a name sent with the same family, given names and called-by name; a changed name does not keep it ([fhir.rs](electronic-health-record-service-with-rust/src/controllers/fhir.rs)).
- Red first: the new HTTP test read it as gone after an unchanged `PUT`.
- Not done: FHIR still neither shows nor sets it; the R5 and HL7 v2 paths were not looked at; versions that already lost it are not repaired.

## 2026-12-31 — Removed the unused `Ratio` type and narrowed the `f64` claim (audit finding 13)

- Nothing but its own tests used `decimal::Ratio`, so "no ratio passes through `f64`" was not true of the ratios the record works out: `percent` and `bmi` (`nutrition.rs`) and the mean in `derived_average.rs` are `f64`. The type is removed from the domain crate, and the census test and the service spec now claim only recorded values and FHIR quantities.
- No red test: this removes dead code and narrows a claim. A public type has gone from `electronic-health-record-domain`, which needs a version decision before it is next published.
- Not done: no derived figure was changed to exact arithmetic; the EH-25 wording in `tasks.md` is unchanged here.

## 2026-12-31 — A mistyped `EHR_REQUIRE_AUTH` stops the service (audit finding 7, H-005)

- A value that was neither a yes nor a no was ignored, so in `development`, `test` or `container-dev` `EHR_REQUIRE_AUTH=ture` left login off with nothing said. It is now an error at start, and a warning is logged whenever login is off ([auth.rs](electronic-health-record-service-with-rust/src/auth.rs)). A blank value still counts as unset.
- Red first: the new test got `Ok` before the change.
- Not done: the defaults are unchanged; the warning was not read from a running service; `electronic-health-record check` does not check this setting, only a start does.

## 2026-12-31 — One vaccine no longer turns every other disease from unknown to overdue (audit finding 5, H-109)

- A single influenza dose made seven other diseases, polio among them, "overdue" since the first birthday. A disease with no dose of its own is now `unknown` (`nothing-recorded`) unless somebody recorded `none-before` ([vaccination.rs](electronic-health-record-service-with-rust/electronic-health-record-domain/src/vaccination.rs)).
- Red first: the new domain test gave `Overdue` before the change. One assertion in `tests/http_vaccinations.rs` expected rotavirus to be `due` with no rotavirus entry and no `none-before`; it now expects `unknown`.
- **For a clinician:** whether a disease with no entry should stay unknown, and whether a dose only reported should count as somebody having looked (it does).
- Not done: the schedule rules library in `modules/vaccinations` is unchanged, so another caller of it must make the same choice; the screen says "nothing is recorded" for such a disease, with no new wording; not clinically reviewed.

## 2026-12-31 — A free-text dose no longer becomes a wrong FHIR quantity (audit finding 4, H-109)

- `1 000 IU` went out as 1 (unit "000 IU"), and `0.5 - 1.0 mL`, `1 of 2` and `1 / 2 vial` as 0.5 or 1, with nothing in the note. A `doseQuantity` is now given only for one plain amount with at most one word of unit, and the recorded words are always in `note` ([decimal.rs](electronic-health-record-service-with-rust/electronic-health-record-domain/src/decimal.rs), [fhir_immunization.rs](electronic-health-record-service-with-rust/src/interop/fhir_immunization.rs)); R5 is converted from the same resource.
- Red first: both new tests failed before the change.
- Not done: a unit of two words (`international units`, `mL IM`) now gives no quantity, only the note; the unit is not checked against UCUM; a system that already received a wrong quantity is not told.

## 2026-12-31 — The patient's access log no longer shows what they were not told (audit finding 2, H-090, H-054)

- EHDS-4 named the kind of data in every row, so "staff created, outside disclosures" beside an empty disclosure list told a patient or proxy that something was being withheld. The log, in the answer and the CSV, now leaves out what somebody else created or changed about a disclosure not told (or entered in error), and about a suspicion that does not say the patient was told ([audit.rs](electronic-health-record-service-with-rust/src/audit.rs)). The rows appear, at their own times, once the patient is told. The audit trail itself is unchanged.
- Red first: both tests failed with the filter taken out.
- Chosen over labelling such rows "record", which would now be said of these rows alone and so would give them away. **For the maintainer and a Clinical Safety Officer:** whether the log may be incomplete in this way.
- Not done: nothing is withheld for held test results, because holding a result (PP-1) is not built, so FH-4 stays open; a suspicion carried to a replacement and told there leaves the old referral's rows out; rows of reading are still shown.

## 2026-12-31 — One compare request can no longer break the audit chain (audit finding 1, H-009)

- A detail number that PostgreSQL writes back in another form (an exponent such as `1e-7`, or a negative zero) is now refused before anything is written ([audit.rs](electronic-health-record-service-with-rust/src/audit.rs)). A matcher score is recorded as fixed-place text in `detail.score` (compare) and `detail.match_score` (merge and unmerge), so those two are now strings in the trail.
- Red first: both new tests in [audit_chain.rs](electronic-health-record-service-with-rust/tests/audit_chain.rs) reported a broken chain before the change. Existing digests are unchanged.
- Not done: a chain already broken this way stays broken and verification stops at that row; no limit was put on the length of a name; the keyed and login-on path over HTTP was not driven, only `compare_audited`, which the route calls.

## 2026-12-30 — Name the kind of data accessed in every patient access-log entry (EHDS-4, H-009)

- Add `what_for_resource` and `ALL_WHAT` in [me.rs](electronic-health-record-service-with-rust/src/controllers/me.rs) so `GET /api/me/patients/{id}/access-log` (both JSON and CSV) names the specific kind of data accessed for all 42 `policy::Resource` variants and every audited sub-resource (such as `Patient/photo` -> `"photograph"`, `PatientLink` -> `"record links"`, `AllergyIntolerance` -> `"allergies"`, `DiagnosticReport` -> `"test results"`, `AccessLog` -> `"access log"`), falling back to `"record"` only for unlabelled or unknown rows.
- Add census tests `every_policy_resource_has_a_specific_access_log_name` and `every_audited_resource_literal_in_src_has_an_access_log_name` in [me.rs](electronic-health-record-service-with-rust/src/controllers/me.rs), wire `ALL_WHAT` and `"printed"` into `AccessLogEntry` in [openapi.rs](electronic-health-record-service-with-rust/src/openapi.rs), and bless `openapi.json` with `EHR_BLESS=break` (**breaking** for any client switching exhaustively on `AccessLogEntry.what` or `AccessLogEntry.did`; the clinician UI falls back to displaying unknown strings verbatim).
- Add all 36 new `accessLogWhat` keys across `src/lib/strings.ts` and all 26 non-English UI locale files (non-English translations are machine-written and unreviewed), add an OpenAPI-to-UI parity test in [access-log.test.ts](electronic-health-record-ui-with-svelte/tests/unit/access-log.test.ts), update [service spec](electronic-health-record-service-with-rust/spec/index.md), [EHDS spec](spec/ehds/index.md), `H-009` in [hazard-log.csv](governance/clinical-safety/hazard-log.csv) (status kept `controlled-unreviewed`), tick `EHDS-4` in [tasks.md](tasks.md), and regenerate status and safety measures.
- Not done / not verified: no clinician, patient representative, or native speaker has reviewed the English or machine-written translated wording; EHDS Annex II 3.2 priority categories and data origin remain `NA-12`; PostgreSQL and Playwright suites run in GitHub CI rather than locally.

## 2026-12-30 — Add payer takebacks and patient refunds to revenue cycle management (RV-4)

- Add `Takeback`, `TakebackLine`, `Account::post_takeback`, `Account::post_patient_refund`, `Account::patient_paid`, and `Account::patient_refunded` in [remittance.rs](modules/revenue-cycle-management-service/revenue-cycle-management/src/remittance.rs) (re-exported in [lib.rs](modules/revenue-cycle-management-service/revenue-cycle-management/src/lib.rs)) as entries of their own (`RCM-33`), enforcing idempotency per reference, atomicity, non-negative line totals, and `RCM-30` (`charged == paid + adjusted + patient_owes + outstanding`) on every line after each operation.
- Expose optional `takebacks` and `patient_refunds` fields on `POST /api/accounts` in [api.rs](modules/revenue-cycle-management-service/revenue-cycle-management-service-with-rust/src/api.rs), update the library and service specs and library changelog, add library and service tests (`payments::takebacks_and_refunds_keep_every_line_balanced`, `api::a_claim_goes_from_check_to_payment_with_nothing_kept_between`), tick `RV-4` in [tasks.md](tasks.md), and regenerate [spec/14-implementation-status.md](spec/14-implementation-status.md).
- Verified `rcm-fmt`, `rcm-clippy`, `rcm-test` (41 tests + doctest, 98.18% line coverage, 99.60% on `remittance.rs`), `rcm-doc`, `rcm-service-fmt`, `rcm-service-clippy`, `rcm-service-test` (8 tests), `rcm-service-doc`, and docs checks. Not done / not verified: no billing professional has reviewed the rules (`RV-2`); the RCM UI does not yet expose takeback or refund inputs; no real billing data has been processed; the crate version remains `0.2.0` until a release is cut.

## 2026-12-30 — Measure service test timings and optimise toml and er7-core in test profile (ER-9)

- Profile `electronic-health-record-service-with-rust` with `cargo test --workspace --locked --no-run --timings` and three warm runs of `cargo nextest run --workspace --locked --no-fail-fast` (1,236 tests, direct runner). Add `[profile.test.package.toml]` and `[profile.test.package.er7-core]` `opt-level = 3` in [Cargo.toml](electronic-health-record-service-with-rust/Cargo.toml), lowering the median of three warm runs from `16.339s` to `15.018s` (`-8.1%`, cutting `outside_input` TOML/HL7 fuzzing tests by ~75% without recompiling `fhir-r4`/`fhir-r5`); dropped `serde_json` after measuring 56 rebuilt crates for `0.12s` saved.
- Record all timings and rejected overrides in [spec/local-ci.md](spec/local-ci.md), tick `ER-9` in [tasks.md](tasks.md), and regenerate [spec/14-implementation-status.md](spec/14-implementation-status.md).
- Not measured: hosted Linux CI cold builds and PostgreSQL-gated test suites.

## 2026-12-30 — Verify and close CQ-47 (identity edits and HL7 feed preserve unchanged identifiers)

- Tick `CQ-47` in [tasks.md](tasks.md) after confirming all acceptance criteria are covered (`patient.test.ts`, `patients.spec.ts`, `e2e-keycloak/signin.spec.ts`, `adt_feed.rs::a_second_identifier_of_a_system_never_overwrites_the_first`, and `data_check_lost_national_numbers.rs`), with residual items tracked in `H-085`; regenerate [spec/14-implementation-status.md](spec/14-implementation-status.md).
- Documentation/task hygiene only; no code changed. Residual items remain open in `H-085` (FHIR/JSON `PUT` replaces the identifier list with what the client sends; single-number loss is not listed by the data check; no clinician or CSO has reviewed `H-085`).

## 2026-12-30 — Verify and close CQ-57 (release tags published only after checks)

- Tick `CQ-57` in [tasks.md](tasks.md) after confirming `release.yml` ran end-to-end on GitHub for `v0.2.0` (run `48555245401`) and `v0.5.0` (run `52113951705`, all 9 jobs passing), pushing by digest, smoke-testing, attesting, requiring `ci-ok`, and tagging afterwards; regenerate [spec/14-implementation-status.md](spec/14-implementation-status.md).
- Documentation/task hygiene only; no workflow or code changed. A deliberate post-build failure was exercised against a local registry rather than on a public GitHub tag.

## 2026-12-30 — Document crates.io Trusted Publishing and npm provenance assessment (EH-29)

- Add [docs/security/trusted-publishing.md](docs/security/trusted-publishing.md) assessing crates.io OIDC Trusted Publishing (applicable to all 7 published crates from GitHub Actions/GitLab CI, with step-by-step setup and multi-crate ordering caveats) and npm Trusted Publishing / `--provenance` (not needed today since all 6 UIs are `"private": true` container apps, with steps documented if a public package is ever extracted). Linked from [operations/release/checklist.md](operations/release/checklist.md) and [docs/security/index.md](docs/security/index.md), and ticked `EH-29` in [tasks.md](tasks.md).
- Documentation only; no workflow, GitHub Environment, or registry setting was changed, and nothing was published.

## 2026-12-30 — Record explicit "No middle name" and show it in duplicate comparisons (GN-4)

- Add `HumanName::no_middle_name` (`bool`, omitted from JSON when `false`) and `HumanName::middle_name_is_consistent()` to `electronic-health-record-matcher` (`0.15.0`, breaking for field-by-field `HumanName` literals), adding no score weight while preserving `ExtraGivenName` review when compared against a record with middle names.
- Validate `no_middle_name` in [patients_store.rs](electronic-health-record-service-with-rust/src/patients_store.rs) (`422` `middle_name_and_no_middle_name`, `DQ-58`), update [adt_feed.rs](electronic-health-record-service-with-rust/src/adt_feed.rs) to clear `no_middle_name` if a feed adds middle names and otherwise preserve it, update [openapi.rs](electronic-health-record-service-with-rust/src/openapi.rs), `openapi.json`, [data_dictionary.tsv](electronic-health-record-service-with-rust/src/data_dictionary.tsv), and [rules.csv](spec/data-quality/rules.csv).
- Add the "No middle name" checkbox to clinician UI registration ([PatientFields.svelte](electronic-health-record-ui-with-svelte/src/lib/PatientFields.svelte)) and identity edit ([IdentityEditor.svelte](electronic-health-record-ui-with-svelte/src/lib/IdentityEditor.svelte), [identity-draft.ts](electronic-health-record-ui-with-svelte/src/lib/identity-draft.ts)), display "No middle name" in possible-duplicate comparisons ([patient.ts](electronic-health-record-ui-with-svelte/src/lib/patient.ts) `comparisonRows`), and add `noMiddleName` / `middleNameAndNoMiddleName` across all 27 UI locale files (non-English translations are machine-written and unreviewed). Updated [names.md](spec/patient-identity/names.md), [matcher spec](electronic-health-record-matcher-with-rust/spec/index.md), [AGENTS.md](AGENTS.md), and ticked `GN-4` in [tasks.md](tasks.md).
- Verified `cargo fmt`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, matcher and service unit/census tests, rustdoc, UI lint, `svelte-check --tsgo`, `check:tests`, full Vitest suite with coverage, and docs/version/dictionary gates. Not done / not verified: FHIR R4/R5, HL7 v2 input parsing, and mobile apps do not carry or display `no_middle_name` yet; matcher `0.15.0` is not yet published to crates.io (`HO-17`); PostgreSQL and Playwright suites run in GitHub CI rather than locally; no clinician or speaker reviewed the wording.

## 2026-12-30 — Draft feature-by-feature MHRA medical device qualification worksheet (UR-5)

- Add [medical-device-assessment.md](governance/clinical-safety/medical-device-assessment.md) setting out the MHRA stand-alone software qualification questions and current repository facts for the core EPR baseline and all seven features in [uk-roadmap.md](spec/adoption/uk-roadmap.md), with every manufacturer verdict and basis column left blank (for `OQ-6` / `OQ-UR2`). Linked from `uk-roadmap.md` (also updating fluid balance from "no screen" to "API and UI screen"), `intended-use.md`, `dtac-answers.md`, and `16-open-questions.md`; ticked `UR-5` in [tasks.md](tasks.md).
- Documentation only; no code changed. Not done / not verified: the full MHRA PDF could not be downloaded directly (compiled from published excerpts/summaries, so the manufacturer must verify against the live MHRA PDF before relying on it); no manufacturer, regulatory adviser, or Clinical Safety Officer has reviewed or completed any verdict.

## 2026-12-30 — Ensure masked entries leak nothing via summaries, derived endpoints, links, or audit trails (EH-21, H-072, H-073)

- Update [controllers/fhir.rs](electronic-health-record-service-with-rust/src/controllers/fhir.rs) so `condition_bundle` and `immunization_bundle` never emit "No problem has been recorded here" or "No vaccination is returned" when `list.incomplete().is_some()`, emitting only the `incomplete` warning instead.
- Wrap [VaccinationSchedule](electronic-health-record-service-with-rust/src/controllers/vaccinations.rs) and [NutritionCriteria](electronic-health-record-service-with-rust/src/controllers/nutrition.rs) with `list.say_whether_whole(...)` (matching `FluidBalance`) and add `completeness`/`withheld` to their schemas in [openapi.rs](electronic-health-record-service-with-rust/src/openapi.rs) and `openapi.json`.
- Add unit tests in `controllers/fhir.rs` and Postgres HTTP tests in [http_entry_labels.rs](electronic-health-record-service-with-rust/tests/http_entry_labels.rs) verifying masked entries leak nothing through summaries, derived endpoints, `due_to` links in JSON and FHIR R4/R5 (`condition-dueTo`, `CAUSE_NOT_SHOWN`, `CAUSE_RULED_OUT`), or `audit_events` before and after labelling and updates. Updated [spec/access-control/masking.md](spec/access-control/masking.md) (binding future `EH-11` feeder content to the same rule), [hazard-log.csv](governance/clinical-safety/hazard-log.csv) (`H-072`, `H-073` kept `open`), and ticked `EH-21` in [tasks.md](tasks.md).
- Verified `cargo fmt`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, service unit/census tests, rustdoc, OpenAPI regeneration, and docs gates. Not done / not verified: `EH-11` feeder provenance is not yet built (rule is specified only); PostgreSQL integration tests run in GitHub CI rather than locally; no clinician or Clinical Safety Officer has reviewed `H-072` or `H-073`.

## 2026-12-30 — Verify and close CQ-35 (patient page split and component/server unit tests)

- Verify that `PhotoSection.svelte` and `IdentityEditor.svelte` are split out of `src/routes/patients/[id]/+page.svelte` and all five component/server test suites (`hooks-server.test.ts`, `proxy-handler.test.ts`, `patient-banner.test.ts`, `photo-section.test.ts`, `patient-page.test.ts`) exist and pass. Tick `CQ-35` in [tasks.md](tasks.md) and regenerate [spec/14-implementation-status.md](spec/14-implementation-status.md).
- Documentation/task hygiene only; no application code changed. Deliberate mutation checks were not re-executed on `photo-section.test.ts` and `patient-page.test.ts`.

## 2026-12-30 — Verify and close CQ-70 (Lily RecordEditor on patient identity form)

- Verify that `IdentityEditor.svelte` and `identity-draft.ts` already meet `CQ-70` (using `@lilydesignsystem/svelte-record-editor` in-page on `/patients/[id]`, preserving untouched fields, keeping unsaved typing across background reads, updating `H-016` and `H-085`, and covered by `tests/unit/patient.test.ts`, `tests/unit/patient-page.test.ts`, and `tests/e2e/patients.spec.ts`). Tick `CQ-70` in [tasks.md](tasks.md) and regenerate [spec/14-implementation-status.md](spec/14-implementation-status.md).
- Documentation/task hygiene only; no application code changed. No clinician or Clinical Safety Officer has reviewed `H-016` or `H-085`.

## 2026-12-30 — Upgrade thiserror to 2.0.27 across all Rust workspaces and close HO-19

- Update `thiserror` and `thiserror-impl` from `2.0.24` to `2.0.27` across all 14 Rust `Cargo.lock` files (now past Cargo's 2-day publish-age cooldown). Tick `HO-19` in [tasks.md](tasks.md) and regenerate [spec/14-implementation-status.md](spec/14-implementation-status.md).
- Not taken: `fhir` `5.2.0` remains blocked upstream by the `libsqlite3-sys` native-links conflict between `fhir-sqlite-store` `0.8.0` and `sqlx-sqlite` `0.9.1`.
- Verified workspace compilation across updated Rust manifests, `scripts/check-versions.py`, `scripts/generate-status.sh --check`, and `pre-push` smoke gates. Database integration tests and container builds were not run locally; GitHub CI covers them.

## 2026-12-30 — Update privacy-row counts in UI Playwright smoke test for ehr.draft (AD-51)

- Update [smoke.spec.ts](electronic-health-record-ui-with-svelte/tests/e2e/smoke.spec.ts) to expect `ehr.draft` in the privacy notice table (`5` rows by default, `6` with `EHR_THEME_COOKIE` enabled), matching the `ehr.draft` entry added by `AD-51`.
- Verified Prettier, ESLint, `check:tests`, and Playwright `tests/e2e/smoke.spec.ts`. Full Playwright suite runs in GitHub CI.

## 2026-12-30 — Preserve recorded decimal precision through store, REST, FHIR R4/R5, UI and print (EH-25, H-034, H-109)

- Add [decimal.rs](electronic-health-record-service-with-rust/electronic-health-record-domain/src/decimal.rs) (`Decimal`, `DecimalRange`, `Ratio`, `parse_quantity_text`) to `electronic-health-record-domain` so recorded clinical decimals (such as `5.10` and `0.50`) keep their exact lexical trailing zeros via `serde_json`'s `arbitrary_precision` and ratios compare by exact integer cross-multiplication without passing through `f64`.
- Update [observations_store.rs](electronic-health-record-service-with-rust/src/observations_store.rs), [fhir_observation.rs](electronic-health-record-service-with-rust/src/interop/fhir_observation.rs), [fhir_immunization.rs](electronic-health-record-service-with-rust/src/interop/fhir_immunization.rs) (exporting numeric vaccination `dose` as `doseQuantity` and prose in `note`), and [fhir_r5.rs](electronic-health-record-service-with-rust/src/controllers/fhir_r5.rs) (mounting `GET /fhir/R5/Immunization` with `recorded` preserved in `meta.lastUpdated`, updating `routes.rs`, `label_census.rs`, `audit_coverage.rs`, and `fhir_validator.rs`). Added `fhir_census::no_ratio_or_fhir_quantity_passes_through_f64` and end-to-end `5.10`/`0.50` assertions in `http_observations.rs`, `http_results.rs`, and `http_vaccinations.rs`.
- Update clinician UI [api.ts](electronic-health-record-ui-with-svelte/src/lib/api.ts), [vitals.ts](electronic-health-record-ui-with-svelte/src/lib/vitals.ts), and [VitalsSection.svelte](electronic-health-record-ui-with-svelte/src/lib/VitalsSection.svelte) to preserve exact decimal spelling when sending (`JSON.rawJSON`), reading (`JSON.parse` reviver source context), displaying, correcting, retracting, and printing, with unit and component tests in [decimal-precision.test.ts](electronic-health-record-ui-with-svelte/tests/unit/decimal-precision.test.ts). Updated service and UI specs, [hazard-log.csv](governance/clinical-safety/hazard-log.csv) (`H-034`, `H-109`), and ticked `EH-25`.
- Verified `cargo fmt`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, Rust unit/census tests, rustdoc, UI lint, `svelte-check --tsgo`, `check:tests`, full Vitest suite with coverage, and docs gates. Not done / not verified: lab `results` have no FHIR route yet; derived calculations (`derived_average`, `nutrition`, `fluid`) and standalone modules still use `f64` where noted; PostgreSQL integration tests and the external HL7 FHIR validator run in GitHub CI rather than locally; browsers without ES2025 `JSON.rawJSON` / reviver `context.source` fall back to JS `number`; no clinician or Clinical Safety Officer reviewed the hazard rows.

## 2026-12-30 — Keep unsaved typing across idle sign-out for the same person only (AD-51, H-025)

- Add [idle-draft.ts](electronic-health-record-ui-with-svelte/src/lib/idle-draft.ts) and wire it into [+layout.svelte](electronic-health-record-ui-with-svelte/src/routes/+layout.svelte), [+layout.server.ts](electronic-health-record-ui-with-svelte/src/routes/+layout.server.ts), and [typed.ts](electronic-health-record-ui-with-svelte/src/lib/typed.ts) so modified non-password/non-file fields are saved in tab-only `sessionStorage` (`ehr.draft`, 30-minute TTL) bound to the user's immutable subject and exact URL path when the idle limit hides the page. Signing back in as the same person on that page restores the fields once and clears the draft; any other user signing in, explicit sign-out, navigation to another page, expiry, or closing the tab clears it immediately. Listed `ehr.draft` in [privacy.ts](electronic-health-record-ui-with-svelte/src/lib/privacy.ts) and all 27 locale string files (non-English translations are machine-written and unreviewed), updated [UI spec](electronic-health-record-ui-with-svelte/spec/index.md) and [hazard-log.csv](governance/clinical-safety/hazard-log.csv) (`H-025`, kept `controlled-unreviewed`), and ticked `AD-51`.
- Verified Prettier, ESLint, `svelte-check --tsgo`, `check:tests`, full Vitest suite (including `idle-draft.test.ts`, `privacy.test.ts`, `i18n.test.ts`), and `docs-hazard-log`. Not verified: live Keycloak redirect round-trip in a browser, and no clinician or CSO reviewed the wording or residual risk.

## 2026-12-30 — Fix Rust 1.101 clippy lints and AD-53 export authz test in care-pathway

- Replace six `bool::then` float-division closures flagged by Rust 1.101 `clippy::unnecessary_lazy_evaluations` in `care-pathway-service-with-rust` (`src/data_quality.rs`, `src/screening.rs`, `src/tba.rs`).
- Update `an_export_holds_what_its_caller_may_read_and_is_theirs_alone` in [payload_reads_authz.rs](modules/care-pathway/care-pathway-service-with-rust/tests/payload_reads_authz.rs) to assert `404` on both `masked` and `full` exports when the owner's attributes change after submission (`AD-53`, `AD-7`) and `200` on a refreshed token with unchanged attributes.
- Verified `sh scripts/gates/cpw-rust-clippy.sh` and `cargo fmt --check` locally; PostgreSQL 19 integration tests run in GitHub CI.

## 2026-12-29 — List module UI pnpm-workspace.yaml files in ci-changes.sh (DEP-2)

- Update [scripts/ci-changes.sh](scripts/ci-changes.sh) so changes to any of the five module UI `pnpm-workspace.yaml` files (now read by the clinician UI's `audit-ignore-expiry.test.ts` since `1d7abff23`) trigger `ui` and `docs` gates, fixing `docs-ci-changes` in CI.
- Verified with `sh scripts/gates/docs-ci-changes.sh` (`all ci-changes checks passed`). No application code changed.

## 2026-12-29 — Specify import safety rules before building any importer (ER-4)

- Add `## Import safety rules (ER-4)` to [spec/data-exchange/index.md](spec/data-exchange/index.md) requiring non-baseline target refusal, real source column inventory comparison with named unmapped-column refusal, independent verifier expectations, zero side effects on failure (including PostgreSQL sequences), and allow-listed report output only. Ticked `ER-4` and regenerated status.
- Specification only. No importer or verifier code was built or run.

## 2026-12-29 — Reject care-pathway export access after caller permissions change (AD-53, AD-7)

- Update `access::may_use_job` in [care-pathway-service-with-rust/src/controllers/access.rs](modules/care-pathway/care-pathway-service-with-rust/src/controllers/access.rs) to compare the caller's current policy-relevant claims (`sub`, `email`, and normalized ABAC `attrs`) against `job.params["caller"]` on every export job (masked or unmasked, native or FHIR), failing closed on any removed grant, added restriction, changed email, or missing snapshot while allowing routine token refreshes. Updated [care-pathway spec](modules/care-pathway/care-pathway-service-with-rust/spec/index.md), ticked `AD-53`, and regenerated status.
- Verified `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`, and library unit tests in `care-pathway-service-with-rust`. PostgreSQL integration tests for care-pathway were not run locally; CI covers them.

## 2026-12-29 — Enforce audit-ignore expiry across all six UI workspaces (DEP-2)

- Extend [audit-ignore-expiry.test.ts](electronic-health-record-ui-with-svelte/tests/unit/audit-ignore-expiry.test.ts) to check `auditConfig.ignoreGhsas` review dates across all six UI `pnpm-workspace.yaml` files (including the RCM UI's `GHSA-fc5q-39xc-vjpf`), and update `DEP-2` in [tasks.md](tasks.md).
- Verified Prettier, ESLint, `svelte-check --tsgo`, and Vitest unit test. `picomatch` latest on npm is still `4.0.7`, so `DEP-2` stays open.

## 2026-12-29 — Show late_entry on summary, as-at, amendment and ended-adjustment lines (CA-9, H-103)

- Include `late_entry` (when it happened and why it was entered later) in `allergyLine` (patient summary, as-at view, amendment target lines), `refusalText` (as-at view), ended adjustments in `AdjustmentsSection.svelte`, and adjustments on `/patients/[id]/as-at`, passing the site time zone where available. Updated [UI spec](electronic-health-record-ui-with-svelte/spec/index.md), [hazard-log.csv](governance/clinical-safety/hazard-log.csv) (`H-103`, status kept `controlled-unreviewed`), unit tests in `late-entry.test.ts`, and ticked `CA-9`.
- Verified Prettier, ESLint, `svelte-check --tsgo`, `check:tests`, Vitest unit suite, and `docs-hazard-log`. Playwright browser tests were not run locally; no clinician or Clinical Safety Officer reviewed the wording or hazard rating.

## 2026-12-29 — Finalize not-adopted note for self-hosted GitHub runners (LC-13)

- Finalize the "Not adopted" paragraph for self-hosted GitHub runners on the public repository in [spec/local-ci.md](spec/local-ci.md), tick `LC-13`, and regenerate status.
- Documentation only. No CI runner or workflow changed.

## 2026-12-29 — Record written GPL licence boundary rule (ER-1)

- Add the written GPL licence boundary rule to [AGENTS.md](AGENTS.md) and [CONTRIBUTING.md](CONTRIBUTING.md) (ideas and findings from a GPL project may be read and written up; its code, schema, recordings and test data are never copied here), tick `ER-1`, and regenerate status.
- Documentation only. No code, schema, or automated licence scanner changed.

## 2026-12-29 — Upgrade axa 0.32.0, axa-test 0.23.0 and tokio 1.55.1 across all six services (HO-19)

- Upgrade `axa` `0.31.1 -> 0.32.0` (with `axa-postgres-job-queue` `0.8.1 -> 0.8.2`), `axa-test` `0.22.1 -> 0.23.0`, and `tokio` `1.55.0 -> 1.55.1` across all six Rust service workspaces under Cargo's 2-day publish-age policy and Rust `1.99` MSRV.
- Verified `cargo clippy` (with `-D warnings`) across all six services, `scripts/check-versions.py`, and `docs-crypto-providers`. Database integration tests and container builds were not run locally; CI covers them. `thiserror` 2.0.27 remains inside the 2-day cooldown until `2026-12-30T04:19Z` and `fhir` 5.2.0 remains blocked by the `libsqlite3-sys` native-links conflict.

## 2026-12-29 — Align release workflows and PAS Rust builder image with 1.101.0 (HO-19)

- Follow up on `8ba0f794d` (Rust 1.101.0, MSRV 1.99) by updating `.github/workflows/release.yml`, `modules/patient-administration-system/.github/workflows/release.yml`, `governance/container-supply-chain.csv` (`IMG-01`), the two PAS Rust `Containerfile`s (`sha256:80ef3a39...`), and `spec/benchmark.md` from `1.100.1`.
- Verified `scripts/check-versions.py` and `scripts/gates/docs-containers.sh`. No release workflow or container build was triggered locally.

## 2026-12-29 — Also clear RUSTC_WORKSPACE_WRAPPER in local CI (LC-27)

- Export empty `RUSTC_WORKSPACE_WRAPPER` and unset `CARGO_BUILD_RUSTC_WRAPPER` and `CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER` in [scripts/ci-local.sh](scripts/ci-local.sh) unless `EHR_CI_KEEP_CACHE=1` is set, closing the `build.rustc-workspace-wrapper` fallback alongside `RUSTC_WRAPPER`. Updated [spec/local-ci.md](spec/local-ci.md) and [scripts/test_ci_local.sh](scripts/test_ci_local.sh).
- Verified with `sh scripts/test_ci_local.sh`. No user Cargo configuration was changed; other compiler caches were not tested.

## 2026-12-29 — Run Svelte type checks on TypeScript 7.1.2 side-by-side (AD-94)

- Install TypeScript 7.1.2 as `@typescript/native` (`npm:typescript@^7.1.2`) with `@sveltejs/ts-content-mapper` `^0.2.2`, add `contentMappers` to each `tsconfig.json`, and switch `check` to `svelte-check --tsgo` across all six Svelte UIs. Keep `typescript` `^6.0.3` side-by-side for `typescript-eslint` (upstream `#10940`) and `openapi-typescript`, with no publish-age waivers needed.
- Fix the `CalendarViewMode` type import collision in the PAS UI (`calendar-labels.ts`, `appointments/+page.svelte`) and untyped SVAR `Grid`/`Kanban` component prop typing in the Care Pathway UI (`Dashboard.svelte`, `board/+page.svelte`) exposed by TS 7 checking.
- Verified Prettier, ESLint, `svelte-check --tsgo`, `check:tests` (where configured), and Vitest unit suites across all six UIs. Playwright browser suites were not run locally; CI covers them.

## 2026-12-29 — Align mutation-testing notes with completed HO-20 run

- Update the stale note in [mutation-testing.md](docs/maintainability/mutation-testing.md) and the earlier `HO-20` entry in the [service changelog](electronic-health-record-service-with-rust/CHANGELOG.md) so both point to the completed 1,458-mutant service run recorded above them.
- Documentation only. No mutation run was repeated and no code or test changed.

## 2026-12-29 — Find patient and proxy links left on merged records (AD-52, H-020)

- The [read-only check](operations/data-checks/ad-52-access-after-merge.sql) lists the old and surviving patient IDs and the missing relationship kind. It omits account IDs.
- Synthetic data only. No site check, clinical review, automatic reminder or change to anyone’s access.

## 2026-12-29 — Find records beyond the merge limit (CQ-50, H-008, H-020)

- The [manual check](operations/data-checks/cq-50-overlong-merges.sql) lists each patient ID whose lookup would cross a seventeenth active merge. This includes cycles and excludes shorter branches of the same group.
- Synthetic records only. No site data check, automatic repair, change to service behaviour or clinical review.

## 2026-12-29 — Stop the UI during an active response (EAD-34)

- Replace two fixed delays in the [shutdown test](electronic-health-record-ui-with-svelte/tests/unit/container-server.test.ts). The response body is held until the stop signal. A temporary server that exited immediately failed the test.
- The five-second assertion and the production server are unchanged. No Podman stop or live traffic test.

## 2026-12-29 — Correct the 0.6.0 trainer exercises (TO-9, H-018, H-021, H-044, H-059)

- Align the [lessons](operations/release/trainer-notes-0.6.0.md) with the roles allowed to record allergies, review feed messages, read team tasks and follow up referrals. Check that task 201 appears and the team's hidden count stays separate.
- Tested English screens with synthetic responses and the service separately with PostgreSQL. No permissions changed. No live teaching deployment, trainer review or clinical validation.

## 2026-12-29 — Concurrent reviews and patient merges (AD-43, H-008, H-020, H-024)

- Test which verdict stands and whether access continues when the first reviewer commits or rolls back. Check opposite merges with a real database wait. The [mutation follow-up](docs/maintainability/mutation-testing.md#concurrent-reviews-and-library-checks-2026-12-29-ad-43) confirms ten more catches.
- Synthetic data only. No change to clinical decisions or access rules. No clinical review, HTTP concurrency test or full mutation rerun.

## 2026-12-29 — Honour the local compiler cache setting (LC-27)

- An unset `RUSTC_WRAPPER` let Cargo load a configured wrapper. Local CI now sets it to an empty string by default and keeps the existing opt-in.
- Tested both settings in the local runner and reproduced the fallback in a temporary offline crate. No change to the user's Cargo settings. Other build caches were not tested.

## 2026-12-29 — Check the actual package versions before release (SF-5)

- Read the API crate version and the top-level UI version from the manifests. A workspace or nested version could hide a mismatch. The [manual release guide](operations/release/by-hand.md) uses the same check.
- Tested locally with fixture manifests and the workflow's version step. No release was triggered and no image was published.

## 2026-12-29 — Verify CI and release evidence (CQ-20, SF-5, SF-9)

- [CI on `ef84faace`](https://github.com/electronic-health-records/electronic-health-records/actions/runs/52403232774) passed 31 jobs including [Docs](https://github.com/electronic-health-records/electronic-health-records/actions/runs/52403232774/job/162096964953) and [ci-ok](https://github.com/electronic-health-records/electronic-health-records/actions/runs/52403232774/job/162105956293). Eight conditional jobs were skipped.
- Confirmed the action pins in both workflows and the [v0.5.0 release run](https://github.com/electronic-health-records/electronic-health-records/actions/runs/52113951705). No new tag, release or workflow run was requested for this check.

## 2026-12-28 — Finish the service mutation review (HO-20, H-008, H-024)

- [List every miss and timeout](docs/maintainability/mutation-testing.md#service-results-2026-12-28-ho-20) from the 1,458 changes. Test access log fields, review verdicts and the 500-character limit. The audit date test now prepares its own schema on an empty database.
- No change to audit or emergency access decisions. Synthetic records only. No clinical review. The repeat covered selected library changes and did not run database tests against mutated code.

## 2026-12-28 — Check the merge clash report (HO-20, H-020)

- [Review 46 merge misses](docs/maintainability/mutation-testing.md#merge-and-unmerge-ho-20). Test the birth order rule and report pagination. Correct the API description of the existing report, including when a page has a continuation.
- Synthetic records only. No change to merge decisions, access or stored records. No clinical review or repeat mutation run.

## 2026-12-28 — Check HL7 identifiers, warnings and log masking (HO-20, H-021)

- [Three more mutation misses](docs/maintainability/mutation-testing.md#three-more-hl7-misses-ho-20) prompted tests of a national number with either marker alone, an absent sex code and malformed segment IDs.
- Synthetic messages only. No production behaviour change or clinical review. The ongoing run uses the earlier tests.

## 2026-12-28 — Classify the voice receipt in the schema check (AD-102, FND-105)

- The patient administration check now accounts for the [localised message](modules/patient-administration-system/spec/10-persistence.md#voice-receipts-ad-102-fr-139) stored for playback. The action has its own column.
- No change to stored data or call handling. No live carrier test.

## 2026-12-28 — Read a death report on a refused HL7 message (HO-20, H-046)

- Check that the early refusal path recognises a report even without a patient name and distinguishes a placeholder from a report. Cover the administrative sex codes and their warnings. Correct the [feed description](spec/bereavement/death-assertion.md#reports-from-a-feed).
- Synthetic messages only. Feed handling is unchanged. No clinical review. The ongoing mutation run uses the earlier tests.

## 2026-12-28 — Check audit search boundaries (HO-20, AU-2)

- Correct the API table for the existing audit search. [Review 15 mutation misses](docs/maintainability/mutation-testing.md#audit-search-and-export-ho-20) and test date precision, filter errors and the extra row used to detect another page.
- No change to search or export behaviour. The original mutation run is still in progress and does not include the new tests.

## 2026-12-28 — Retry a completed voice reminder action (AD-102, H-043, H-062)

- A carrier can identify a key press and [recover its original spoken answer](modules/patient-administration-system/operations/runbook.md#retry-voice-presses-ad-102) before the link expires. The link claim and appointment change now commit with the receipt. This also makes reply-link claims atomic for callers without a press ID.
- PAS migration 109 is required. No replay for unidentified presses, expired links or earlier actions without a receipt. No live carrier test, clinical review or repair of earlier deliveries.

## 2026-12-28 — Test the reasons reported by audit verification (HO-20)

- A service unit test covers the three distinct reasons for a broken row and the three outcomes without a break. The [first five misses](docs/maintainability/mutation-testing.md#first-audit-results-2026-12-28) are accounted for.
- No change to verification or clinical behaviour. The full mutation run is still in progress and uses the earlier tests.

## 2026-12-28 — Check earlier merges for stranded follow-ups (AD-99, H-020, PAS H-35)

- A [read-only report](modules/patient-administration-system/operations/ad-99-follow-ups.sql) separates evidence of a merge from requests naming a different person from their episode. It includes closed episodes and handled requests.
- Synthetic records only. No automatic correction or clinical review. Merges without a local audit pair or a request mismatch still need upstream history.

## 2026-12-28 — Build only the library tests used for service mutation testing (HO-20)

- The build step now takes the same `--lib` argument as the test step. A temporary crate with a deliberately unbuildable integration target reproduced the fault and caught its one library mutation after the fix.
- The service run is still outstanding. No change to regular CI test selection or to the separate domain run.

## 2026-12-28 — Review earlier patient administration merges and group cancellations (AD-49)

- Two [read-only reports](operations/data-checks/README.md#patient-administration) flag communication choices left behind after a merge and group appointments to check against cancellation requests (H-020, H-062, PAS H-28 and H-25).
- Synthetic records only. No automatic correction, live data check or clinical review. Some merges left no audit pair and some cancellations left no receipt. Those need upstream evidence.

## 2026-12-28 — Refreshing a team's tasks across pages (AD-24, H-059)

- A refusal on a later page now removes the entire list. When a later page fails to load during a refresh, staff keep the previous list and see its original read time with a warning.
- Browser tests use synthetic responses. No live service or clinical review. Who handles tasks hidden by consent remains open (OQ-AD3).

## 2026-12-28 — Versions set for service and clinician UI 0.6.0, domain 0.6.1; not yet released (HO-17)

- **Nothing is tagged or published.** What the release will hold: [service](electronic-health-record-service-with-rust/CHANGELOG.md), [clinician UI](electronic-health-record-ui-with-svelte/CHANGELOG.md), [trainer notes](operations/release/trainer-notes-0.6.0.md). The service library is not source-compatible with 0.5.0; the domain crate is compatible with 0.6.0. The matcher stays at 0.14.0 (only a test was added). Rust stays at 1.100.1: no 1.101.0 container image exists yet.
- Not done / not verified: the trainer notes were written without opening the screens. No clinical review.

## 2026-12-28 — Mutation testing of the whole domain crate, and the script that runs it (QI-25)

- `sh scripts/mutants.sh domain` tests every file of the record's domain crate: 2,374 mutants, 5 missed. Tests were
  written for rules no test held, among them the approval of a pathway and of a form, the pack loader's checks, and
  many longest-value limits. No fault was found in the code.
- **Fixed:** `scripts/mutants.sh service` failed before testing anything, and `--in-diff` found nothing to test.
- Not done / not verified: the service's own examined files have not been run again; three missed mutants change
  nothing observable, one is known, and one (an IHI vector written two ways is refused) is left undecided. Not a CI
  gate. No clinician has read the rules these tests hold.

## 2026-12-28 — A team's task list can be read past 200 (AD-24, H-059)

- **Fixed:** a team with more than 200 open tasks could see only the 200 due first. The list now says where the next
  page starts, `GET /api/tasks?team=&after=` reads it, and the team's page has "Show more results".
- Closing a task between pages does not make the next page skip one. After a close the page reads as many pages again.
- Not done / not verified: a task raised while you page, with an earlier due day, shows only on reading again. Each page
  read is one more audit entry, with a row for each patient listed. Who handles tasks hidden for a patient's refusal is
  still not decided (OQ-AD3). No clinician has tried it.

## 2026-12-28 — The two fuzz workspaces with lock files have a supply-chain policy (CQ-23 in part)

- The record matcher's and the record service's `fuzz` workspaces have a `deny.toml`, so `cargo deny` in CI now checks
  their advisories, licences and sources. Both pass. Each allows the NCSA licence for `libfuzzer-sys` only; the service's
  carries the one advisory ignore the service does, with the same expiry date.
- A committed `Cargo.lock` with no `deny.toml` beside it now fails the document gates.
- Not checked: three other fuzz workspaces (care pathway's two and patient administration's) commit no lock file.

## 2026-12-28 — List what two older feed faults may have left (AD-49 in part, H-021)

- Two new read-only [data checks](operations/data-checks/README.md) list patients the HL7 feed registered with no number,
  and family names still shown because a message put them there, which may be a maiden name.
- Both list more than the fault: the messages and the name types were not kept, so a sender with no number and a real
  change of name appear too. A person decides. Tested on made-up rows; no real database was checked.

## 2026-12-28 — The HL7 feed no longer reads a visit number as a patient number (AD-1 in part, H-021)

- **Clinical safety fault, fixed for new messages.** Every identifier in PID-3 was read as the same kind of number, so a
  visit number equal to another patient's record number found that patient, and could rename them and add an address and
  telephone to them. Now only a patient's numbers are read: see [the HL7 guide](operations/hl7/README.md#what-a-message-does).
- **Changes what matches.** A record number (`MR`, `MRN` or no type) is stored as before. A number of another kind is
  stored with its type in the name, so one stored earlier from such a type (`PI`, say) no longer matches: the message
  waits for a person if the matcher thinks the patient may exist, and otherwise registers a second record. A sender with
  local type codes must list them in `EHR_MLLP_PATIENT_ID_TYPES` before upgrading.
- Not done: numbers already stored kept no type, so a visit or account number among them cannot be told apart, can still be
  matched, and nothing lists them; what to do about stored identifiers is an open decision. A visit number sent with no type
  is still read. Tried with made-up messages only, against no real sender.

## 2026-12-28 — A register of each time the two-day publish wait was waived (EH-28)

- [The register](docs/security/publish-age-waivers.md) lists the standing and one-off waivers, with who allowed each and
  whether the other locked versions were compared. A check in the docs gate and the pre-push check fails when a pnpm
  exemption is not listed, or a changelog uses an override spelling on a date with no row.
- It shows gaps: many entries did not record the comparison, a few do not say who allowed the waiver, and one refresh did
  let in four packages under a day old (put back the same day, except in the clinician UI).
- Not done: the older rows come from the changelogs' words, and no lock file was re-read. A waiver given on a command
  line and written nowhere is not caught, and nothing checks the age of a locked package.

## 2026-12-28 — A version written in a document is checked against its manifest (EH-27)

- `scripts/check-versions.py`, in the docs gate and the pre-push check, fails when a sentence that states a current version
  disagrees with the manifest. It found six such statements, all out of date: two install snippets for the vendored
  `authentication-verifier` (0.8, now 0.10), and patient administration's guides and front-end spec (0.51.0 and 0.1.0).
- Also corrected, by hand: the clinical risk management plan said "service version 0.4.0" (now 0.5.0, and checked); that
  vendored README said `Cargo.toml` was still 0.8.0; a patient administration build example labelled the image 0.45.0 (it
  now reads the version from the manifest; the new command was not run).
- Not done: only the wordings listed in [the local CI specification](spec/local-ci.md) are read. Versions of dependencies,
  of Node and of standards are not. The risk plan's list of what the service holds was not checked again against 0.5.0.

## 2026-12-28 — Check patient administration messages after rendering (H-34)

- Tests check all five built-in messages in every supported language, including moved appointments without a reply link. The [review checklist](modules/patient-administration-system/governance/translation-review.md#check-the-reply-instructions-h-34) distinguishes Welsh reply words from the other defaults.
- Synthetic tests only. No changes to patient-facing text or delivery. Fluent review and clinical assessment remain outstanding.

## 2026-12-28 — Save an inbound text and its action together (AD-102, H-043)

- **Clinical impact.** If saving the text fails, patient administration rolls back appointment changes, call tasks, consent changes and rebooking offers. [Retry with the original carrier and ID](modules/patient-administration-system/operations/runbook.md#retry-inbound-texts-ad-102), including for STOP. A committed text returns its original answer.
- Synthetic tests only. No changes to voice retries, reconciliation of earlier deliveries, clinical validation, live carrier testing or deployment.

## 2026-12-28 — Check visit links and dates before posting charges (AD-103)

- Patient administration rejects missing, deleted or mismatched visits. An unreadable transaction date now rejects the whole HL7 charge message. A blank date still uses the posting time.
- **Clinical impact.** The shared PAS parser now treats a second sign in a time offset as unreadable. A new booking with such a start is refused. The ADT events in FR-281 use receipt time and flag it in the acknowledgement (H-012, PAS H-01).
- Synthetic tests only. No clinical validation. The [read-only check](modules/patient-administration-system/operations/runbook.md#check-charge-links-ad-103) flags earlier links for review. No historical repair, live feed verification or deployment.

## 2026-12-28 — CI builds and tests the patient administration apps (EH-30, AC-16 in part)

- **Added:** four gates for the module's iOS and Android patient apps, run in the two mobile jobs when an app, the web message catalogues or the Lily pin changes. No exception is left in the gate coverage list.
- **Checked:** both apps passed as they stood (14 Swift tests, 19 Kotlin tests, both builds, Android lint); no app code changed. The Android Gradle wrapper now pins its distribution's checksum, as the record's app does.
- **Not done / not verified:** the Simulator accessibility audit, a coverage floor for the Android tests and Dependabot for that directory. Nothing was run on a device.

## 2026-12-28 — A check that every crate and app is in a gate (EH-26)

- **Added:** `scripts/check-gate-coverage.py`, in the `docs-gates` gate: a new crate, fuzz crate, web package or app that no gate runs now fails CI.
- **Found:** the two patient administration phone apps (Swift and Kotlin) are built and tested by no CI job. They are excepted by name and filed as EH-30; nothing was changed in them, and they were not built or run here.
- **Not done / not verified:** database, browser and coverage gates are not counted, and the check does not prove that a CI job's condition lets a gate run for a given change.

## 2026-12-28 — Every changing route is raced (EH-18)

- **Tests only:** the routes that were left (sign-off, reviews, clearances, task and token steps, merge and unmerge) now have stale-version and six-writers-at-once cases. All held, so nothing in the service changed.
- **Not done / not verified:** writers with no route of their own (rules raising tasks, reminder runs) are not raced, and no database constraint stops a gap in version numbers; the store's check does.

## 2026-12-28 — An audit digest is accepted only as written (EH-24, H-009)

- **Fixed:** a keyed audit row whose digest had been rewritten in upper case still verified. It is now reported as broken. A digest with no scheme (`k1:<hex>`), which was read as this scheme's and was never written here, is refused too. The search-cursor key setting no longer takes `+f` as a byte.
- **Before upgrading:** if anything other than this service ever wrote audit rows with such a digest, `GET /api/audit/verify` will now name the first of them.
- **Already strict, checked:** API tokens, link tokens, search cursors, the sign-in token's base64 and hazard evidence hashes.
- **Not done / not verified:** the MAC library still reads both cases; this service checks the spelling before it asks. The audit export key and the MAC keys still take hex in either case, being settings. No existing deployment's trail was verified against this.

## 2026-12-28 — A refusal no longer repeats what was sent (EH-22, H-005)

- **Clinical impact.** Error sentences shown to staff no longer quote the value that was refused ("period: the start is not a real YYYY-MM-DD date"); they name the field, or its place in a list. A FHIR refusal names the element and drops the value. An integration that matched on the old sentences needs looking at.
- **Why:** a refused value may be a patient's name or number, and an error travels into the caller's logs.
- **Checked:** a marker in every query value, path segment, header and body value of every served route; no refusal holds it. Before the change, 14 groups of routes and fields did.
- **Not done / not verified:** the probe puts one bad value in at a time, so a check behind two valid choices was found by reading the code, not by the probe; names of unsupported parameters and elements are still shown, cut to 64 characters; what the service's own logs hold was not looked at; the new sentences are not translated, as the old ones were not.

## 2026-12-28 — A deeply nested FHIR Patient can no longer end the service (EH-23, H-060)

- **Fixed:** a FHIR `Patient` with some dozens of resources contained in one another, about 1.5 KB, overflowed the stack and ended the whole process. Seen in a debug build; a release build survived the deepest nesting the JSON reader allows, with less than twice the stack it needed. Nesting deeper than 32 is now a 422 before the typed model reads it.
- **Checked:** nesting bombs and multi-byte, cut-off and invalid text against the FHIR, HL7 and rules-file readers, and against every served route; no route answered 5xx. The limits are now in spec/09-api-surface.md.
- **Not done / not verified:** only signed-out (login off) routes were swept, so what a token holds was not; the answers of the terminology and sign-in servers are not covered; an error that echoes a value is EH-22, not looked at here.

## 2026-12-28 — Keep both patient-initiated follow-ups after a merge (AD-99, H-020)

- **Clinical impact.** Patient administration now moves both episodes and their requests to the surviving record. If both episodes were active for the same service, staff see the incoming one immediately on the review list and in the booking queue. The merge leaves both windows intact and makes no discharge or extension decision.
- **Limits.** Synthetic tests only. [Migration 108](modules/patient-administration-system/operations/runbook.md#follow-up-after-a-person-merge-ad-99) leaves earlier merges for separate review. No deployment, clinical validation or speaker review of the new labels.

## 2026-12-28 — A broken access policy no longer opens the care pathway registry (AD-35, care pathway H-003)

- **Changed:** a half-written or unreadable access policy was replaced within 15 seconds by the built-in one, which lets every signed-in user read everything unmasked. Now the rules in force stay and an error is logged, and the service does not start on such a policy. This reverses a choice recorded on 2026-08-01, on the advice of the audit.
- **Check before upgrading:** a care pathway deployment whose policy was already broken will not start.
- **Checked:** unit tests, the module's database tests, and the built service started on a broken file, and on a good one that was then broken and mended.
- **Not done / not verified:** nothing alerts on the error, and a policy that parses but says the wrong thing is still applied.

## 2026-12-28 — Two draft pathways gain what their source says (AD-105, H-053)

- **Added (changes what a clinician is offered):** version 2 of two suspicion pathways. England's cancer pathway has an **immediate** referral, same day and priority stat, beside the two bands it had. Sleep apnoea takes two more reasons for faster assessment: before major surgery, and non-arteritic anterior ischaemic optic neuropathy. New suspicions are raised under version 2; a stored one keeps version 1 and its screen says a newer one exists.
- **Not done / not verified:** **no clinician has approved either**, and both show as drafts, as every built-in pathway does. NICE's pages and a republished copy refuse automated reading, so none was read: the additions come from the audit of 25 December and search summaries, and the optic neuropathy reason from the audit alone. A target is a whole day, so "within a few hours" is overdue only from the next day. Band and reason texts are English only, as the rest of the catalogue is.

## 2026-12-28 — Tests for nine matcher rules that nothing checked (CQ-30)

- **Added:** eight tests, for what a mutation run of the matcher showed no test noticing. The first: two records with the same initial score a part match, not the same given name. The second run missed only the five changes no test can see ([mutation testing](docs/maintainability/mutation-testing.md)). No fault was found in the code, and nothing that runs changed.
- **Corrected:** CQ-25's list of missing checks was out of date (see `tasks.md`).
- **Not done / not verified:** the mutation run of the service and the domain crate, which takes hours.

## 2026-12-28 — Keep long incoming texts visible to booking staff (AD-100, H-012, PAS H-08)

- Patient administration keeps up to 4,096 characters and flags incomplete or uncertain copies for staff review. The API reports the same flag on retries. A NUL in a text can no longer lead to a cancellation followed by a failed save. See the [migration 107 and review steps](modules/patient-administration-system/operations/runbook.md#incomplete-inbound-texts-ad-100).
- Earlier lost text cannot be recovered. The action and receipt still commit separately (AD-102). Tests used synthetic data only. No live carrier, clinical review or deployment was involved.

## 2026-12-28 — The curve25519 advisory exception says what is true now (CQ-45)

- **Changed:** the reason for ignoring RUSTSEC-2026-0620 in four `deny.toml` files. It said that 4.x had no fixed release; 4.1.4 fixes it and every lock already holds it. The exception stays, because the advisory database still counts 4.1.4 as affected. No dependency changed.
- **Also checked:** the holds on the Android Gradle plugin and on `er7-core` still stand (see CQ-45 in `tasks.md`).
- **Not done / not verified:** the fix in 4.1.4 was taken from its changelog; its code was not reviewed, and nothing was built for an AVX-512 machine.

## 2026-12-28 — Keep carrier message IDs separate (AD-101, H-043, PAS H-08)

- A second carrier's `STOP` or appointment reply could be mistaken for a retry. Patient administration now checks the carrier and message ID together. A valid reply previously blocked by another carrier can now change the appointment or route a request to staff.
- Follow the [upgrade steps](modules/patient-administration-system/operations/runbook.md#carrier-message-ids-ad-101) for migration 106. Earlier refused messages cannot be recovered from the database. Tests used synthetic data only. No live carrier or clinical review was involved.

## 2026-12-28 — Review recurring appointment times (AD-49, H-012, PAS H-26)

- The [PAS series check](modules/patient-administration-system/operations/runbook.md#check-recurring-visits-ad-49-fr-268-h-26) compares saved visits with the current recurrence rules in the clinic's time zone. It lists differences for review. Tests used synthetic bookings only. No appointments were corrected.

## 2026-12-28 — A withdrawn result cannot be chosen as a suspicion's grounds (AD-55, H-054)

- **Fixed:** a result marked entered in error could be cited as the grounds for a suspicion, including a heart failure band that rests on the measurement. Choosing one is now refused with 422.
- **Not done / not verified:** a suspicion whose cited result is withdrawn afterwards keeps it, and nothing on screen says so. Stored suspicions were not looked at. Not reviewed by a clinician or a Clinical Safety Officer.

## 2026-12-28 — Undoing a merge gives a carried suspicion back (AD-98, H-054)

- **Fixed:** where a redirected referral was replaced while two records were merged, and the merge was then undone, the record the referral was on could not change or end its suspicion, it left the sender's worklist, and no new replacement could be sent. A carry now counts only while both records are on one chart.
- **Also:** no message naming the copy left on the other record reaches that patient.
- **Upgrade:** migration `20261228000069` adds a function and a view; no stored row changes. Run the [AD-57 data check](operations/data-checks/ad-57-carried-suspicions.sql) again: it now lists these pairs.
- **Not done / not verified:** the other record still shows the copy until a person withdraws it, and undoing a merge does not warn of it. Provisional with AD-57: not reviewed by a Clinical Safety Officer or a clinician.

## 2026-12-28 — More ways of saying "no allergies" are refused as an active allergy (AD-104, H-018)

- **Fixed:** "No known drug allergies (NKDA)", "No known medication allergies", "No known food allergy", "NKFA" and "Denies allergies" were still accepted as an active allergy, and so were SNOMED CT's codes for no known drug, food and environmental allergy. All are now refused, with the code for no known animal allergy.
- **Changed, for somebody who writes through the API:** a substance that begins "no known" or "nil known", or holds `NKA`, `NKDA` or `NKFA` as a word, is now refused. An entry already stored can still be ended or marked entered in error, and [the data check](operations/data-checks/ad-61-allergies-that-say-none.sql) lists these too: run it again.
- **Not done / not verified:** English only. Other phrasings ("patient reports no allergies") still pass. The codes were taken from a published value set, not from a SNOMED CT release. Not reviewed by a clinician.

## 2026-12-27 — A referral-sent target counts from the first referral (AD-55, H-054)

- **Fixed:** a suspicion first recorded on a replacement for a redirected referral counted a `referral-sent` target (England's draft cancer pathway) from the replacement, so the due date shown was later than it should be. Only a suspicion copied across was counted from the first referral.
- **Changed:** due dates are worked out when read, so some already recorded now show an earlier date, and may show as overdue.
- **Not done / not verified:** not reviewed by a clinician or a Clinical Safety Officer; the pathway is still an unapproved draft. A new suspicion can still be recorded on a redirected referral that has already been replaced (see AD-55 in `tasks.md`).

## 2026-12-27 — A referral marked as seen and still open comes back (AD-55, H-044)

- **Fixed:** a referral waiting on information, with a missed appointment or deferred left every list once its sender pressed "Mark as seen", and nothing timed it. It now returns as `still-open` once quiet for its priority's period.
- **Changed, and it can break a caller:** `GET /api/referrals/worklist` can answer the new `why` value `still-open`. A screen that does not know it shows the whole list as failed to load.
- **Not done / not verified:** a priority with no period in `EHR_REFERRAL_TIMEOUTS` still never returns, and there is no default period. Referrals already marked as seen return as soon as their period has passed. Which period applies to each state is assumed (OQ-PC5). Not reviewed by a clinician or a Clinical Safety Officer; the other languages are machine-written.

## 2026-12-27 — A referral note has one length limit on every step (AD-55)

- **Fixed:** accepting, booking, recording a missed appointment, confirming a cancellation and resuming took a note of any length. The 2,000-character limit now applies to every step's note.
- **Not done / not verified:** notes already stored were not looked at.

## 2026-12-27 — The arm64 image's packages are listed and scanned (HO-15)

- **Changed:** the release reads the image's packages and checks them for known vulnerabilities once for amd64 and once for arm64. The release will attach `electronic-health-record-image-amd64.cdx.json` and `-arm64.cdx.json` in place of the one file. `check-image-sbom.py --arch` fails a list whose packages are another platform's.
- **Not done / not verified:** no tag has been released this way.

## 2026-12-27 — A team is told how many of its tasks are hidden (AD-24, H-059)

- **Changed:** a patient's refusal of disclosure is applied to a team's task list before the limit of 200, so hidden tasks no longer push visible ones off it. `GET /api/tasks` answers `hidden_by_consent`, and the tasks page gives the number and says that those records cannot be viewed for legal reasons. An empty list with hidden tasks no longer says that there are none.
- **Not done / not verified:** no role is named to handle the hidden tasks (OQ-AD3), so nobody is told which they are. The list still has no next page. The wording is not reviewed, and the other languages are machine-written. Not reviewed by a Clinical Safety Officer. Not timed with a large task list.

## 2026-12-27 — Release images are built on a machine of each architecture

- **Changed:** the release builds and starts the API image on an amd64 runner and on an arm64 runner, then joins the two under one digest, as `electronic-patient-record` does. Before, arm64 was compiled under emulation on the amd64 runner, which took hours, and that image was never started. Run by hand, the workflow is a rehearsal that publishes nothing.
- **Not done / not verified:** no tag has been released this way. The arm64 image's packages are not listed or scanned. `v0.5.0` was built the old way, from the workflow as it was at its tag.

## 2026-12-27 — Check for hidden or repeated pathway enrolments (AD-49, H-020, care pathway H-006)

- The [read-only check](modules/care-pathway/operations/ad-49-open-enrolments.sql) lists open enrolments on unavailable pathways and repeated open enrolments on a live pathway. It runs on the standalone registry. No records were corrected or clinically reviewed.

## 2026-12-27 — Reach later care pathway reviews (AD-53, H-005, care pathway H-003)

- The review screen now offers **Load more** even when every pair on the current page was filtered out. It hides the pair details if a decision returns 404. Browser tests use synthetic responses. Permission changes are detected on a subsequent request.

## 2026-12-27 — Restrict duplicate review to readable pathways (AD-53, care pathway H-003)

- With sign-in enforced, the standalone care pathway registry now checks both pathways before showing a review pair, accepting a decision or returning its audit entry. Batch scans skip denied records. Synthetic PostgreSQL tests cover paging, decisions and retirement. Sign-in remains off by default. No clinical workflow was validated.

## 2026-12-27 — Review overlapping clinician appointments (AD-49, PAS H-33)

- The [PAS report](modules/patient-administration-system/operations/ad-49-double-bookings.sql) lists each overlapping pair once, including earlier series and bookings on different schedules. The [runbook](modules/patient-administration-system/operations/runbook.md) describes the review.
- Tested with synthetic appointments on PostgreSQL 19. No records were corrected. The report cannot reconstruct earlier appointment times or detect conflicts within one schedule.

## 2026-12-27 — Service and clinician UI 0.5.0

- Prepared matcher 0.14.0, domain 0.6.0 and service and UI 0.5.0, with [notes for trainers](operations/release/trainer-notes-0.5.0.md). The standalone care pathway matcher moves to 0.2.0 for its changed public types. The Keycloak TLS test no longer prints captured request bytes on failure.
- No new record service migrations since 0.4.0. The scaffold has no clinical sign-off, verified production deployment or reviewed translations.

## 2026-12-27 — Dependency refresh (H-012, supersedes #48)

- Updated the service to HL7 0.11 with one ER7 parser, SNOMED 0.68 with concept ID checks and Base64 0.23.1. Refreshed Rust lockfiles and Lily components across six UIs. The maintainer requested this refresh without the Cargo and pnpm age delays. The exception covers the 0.5.0 refresh and publication through 2026-12-27 only. The normal policy remains in place.
- TypeScript stays on 6.0.3 to satisfy the linter peer requirement. No external feed, clinical validation or translation review was performed.

## 2026-12-27 — Check availability before offering appointment times (AD-8, AD-48, PAS H-24, H-33)

- **Fixed** — Patient administration could propose an unavailable appointment or report no availability when a later slot was free. IHE `$find`, rebooking and referral searches now check the schedule owner before limiting results.
- **Limits** — Synthetic tests only. A slot can still be taken after a search. No past bookings were corrected, and the raw slot list is unchanged.

## 2026-12-27 — Free slots during recorded absences (AD-49, FR-267, PAS H-24)

- **Added** — The [patient administration report](modules/patient-administration-system/operations/ad-49-free-slots.sql) lists free slots during recorded clinician or room absences for rota review.
- **Limits** — Synthetic data only. No deployment was checked. The report cannot detect unrecorded leave or double bookings and changes no records.

## 2026-12-27 — Stale, skipped and racing changes, ten more records

- **Added:** `http_versions_census.rs` (EH-18) now covers 28 records: also speakers, the photograph, amendment requests, the watch list, a referral's suspicion, death assertions, asking-now records, decision-ability judgements, declined refusals and disclosures, and the patient through FHIR. All passed; no behaviour changed. The census now also fails for a new `POST` step such as `/entered-in-error` with no case.
- **Fixed:** a code comment said a stale `If-Match` on `PUT /fhir/R4/Patient/{id}` is a 409; it is a 412, as FHIR asks.
- **Not done / not verified:** risk assessments, ending a suspicion, sign-off, referral acknowledgement and the queue, tasks, tokens, break-glass reviews and withdrawing a photograph are not covered, so EH-18 stays open.

## 2026-12-27 — Stale, skipped and racing changes, across 18 records

- **Added:** `tests/http_versions_census.rs` (EH-18): for the patient record, the allergy statement, the hazard register and 15 lists, a stale or skipped `expected_version` is refused with 409, and of six writers racing on one version exactly one is stored, leaving no gap or repeat. All passed; no behaviour changed. With one store's version check removed, the test fails with a gap, which the database alone would accept.
- **Not done / not verified:** speakers, a referral's suspicion, the watch list, FHIR Patient, death assertions, amendments, the photograph, and records changed by other verbs are not covered, so EH-18 stays open. The race is six requests in one process, not load.

## 2026-12-27 — A clock that steps back, and the record as at a past time

- **Added:** a test (`http_as_at_clock.rs`) that every list's as-at read shows the later of two versions when both carry one time or the later one carries an earlier time, and that each as-at route has a case. The queries already did this; no behaviour changed. The rule is written in `spec/as-at` and in H-068, and EH-19 is ticked.
- **Seen while testing:** on this machine the database clock ran a fraction of a millisecond ahead of the service's, so a read asked for the instant of a write just made was refused as in the future. That is the limit already recorded (HO-3).
- **Not done / not verified:** the test does not cover the allergy statement, sign-offs or merges. No clinician or Clinical Safety Officer has reviewed the rule.

## 2026-12-27 — H-035, H-044 and H-061 name more of their tests

- **Changed:** `hazard-log.csv`: the three name the tests behind their "tested" claims, which were found and held. With this, each hazard whose controls say "tested" has been looked at once for a test to back it.
- **Not done / not verified:** the looking followed the word "tested" only; claims worded otherwise were not audited, and a named test does not prove every sentence of a control. No status, rating or control changed. The named tests were not re-run here; CI runs them.

## 2026-12-27 — Two more "tested" claims that had no test

- **Added:** two database tests for claims in H-038. The relay does not start when an outbox guard is turned off or dropped. When the death or consent lookup fails, nothing is sent or refused, and the event goes once the lookup works again. Both claims held.
- **Changed:** `hazard-log.csv`: H-037, H-038 and H-042 name the tests behind their claims. No status, rating or control changed.
- **Not done / not verified:** the named tests do not prove every sentence of each control; the HL7 validator's check in H-037 runs in its own CI job. Other hazards that say "tested" were not all audited.

## 2026-12-27 — Check sequence settings and restart values after a restore (H-086)

- **Fixed** — The drill could report identical sequences even though the next insert would get a different ID. It now compares sequence settings, stored values and call flags without allocating IDs. The drill role needs read access to the sequences.
- **Limits** — Tested on synthetic PostgreSQL 19 databases. No live deployment, witnessed recovery or keyed audit-chain drill was attempted. This does not test point-in-time recovery.

## 2026-12-27 — Keep identity confirmation with the details checked (H-108)

- **Fixed (clinical, H-108)** — On `/patients/add`, an old identity or access check could open forms for the previous details after an edit. Staff can now check corrected details immediately. A late response cannot open forms, restore a warning or show a link for the previous check. Choosing another patient also discards pending list answers, even on a return to the same record.
- **Limits** — Requests already sent may still complete. Permissions and matching rules are unchanged. Tested with synthetic responses only, without a live record service or clinical validation.

## 2026-12-27 — Keep a patient comparison with the pair submitted (H-001)

- **Fixed (clinical, H-001)** — Editing either identity or comparing again clears the old score, decision, conflicts and notices. Late answers cannot replace a newer comparison. A missing similarity no longer breaks the table, and a measured zero still reads 0.00.
- **Limits** — Requests already sent may still run. No change to the matcher or automatic linking rules. Tested with synthetic responses only, without a live service or clinical validation.

## 2026-12-27 — Keep a duplicate override with the registration it explains (H-002)

- **Fixed (clinical, H-002)** — The reason for registering anyway could carry over to a different duplicate review. Editing the registration or checking it again clears the old comparison, chart links and override reason. A late duplicate response cannot restore them.
- **Limits** — An earlier request can still save a record. The page still reports an uncertain save and keeps its retry key. No change to matching or service rules. Tested with synthetic responses only, without a live service or clinical validation.

## 2026-12-27 — Keep patient search results with the terms that produced them (H-002)

- **Fixed (clinical, H-002)** — Repeating an incomplete search could say “No patient matches” while waiting for the answer. Editing a search field or starting a fresh search now clears old matches, chart links and notices. Late replies cannot restore them. Asking for the next page still keeps the current matches.
- **Limits** — Requests already sent can still run. No change to matching or access rules. Tested with synthetic responses, without a live record service or clinical validation.

## 2026-12-27 — Retire the retry key after a confirmed allergy or referral (H-043, H-107)

- **Fixed (clinical, H-043, H-107)** — When a retry confirmed a save but the reader could no longer see the entry, the allergy and referral forms kept the completed draft and its key. The next entry could then be refused. Both forms now clear on confirmation and give the next entry a fresh key. A refusal without confirmation or a lost answer keeps the draft and key.
- **Limits** — No change to permissions or service behaviour. Tested with synthetic responses only, without a live record service or clinical validation.

## 2026-12-27 — A dependency from somewhere unknown now fails

- **Changed:** 58 `deny.toml` files only warned about an unknown registry or a git source, and one said nothing; all 61 now deny both (CQ-23). `cargo deny check sources` passed for all 61 as they were.
- **Added:** `scripts/check-deny-sources.py` and its tests, in the `docs-gates` gate, so a new module cannot bring the warning back.
- **Not done / not verified:** CQ-23 stays open for one pnpm version. The two `fuzz` workspaces have no `deny.toml`, so cargo-deny does not look at them. Licences, advisories and bans were not re-run here.

## 2026-12-27 — CI runs the database cases of the backup drill test

- **Added:** the gate `service-backup-drill-db`, in CI's `api-db` job and `ci-local.sh --full`. It runs the drill's test inside the pinned PostgreSQL image and fails if the database cases are skipped. Until now CI checked only the arguments and the runbook, having no PostgreSQL 19 tools (H-086, residual updated).
- **Not done / not verified:** the cases use small synthetic tables, not the service's schema. The drill has still not been run on a deployment or witnessed.

## 2026-12-27 — Nine hazards now name their tests

- **Changed:** `hazard-log.csv`: H-036, H-039, H-040, H-041, H-049, H-051, H-060, H-086 and H-102 name the tests that back their controls, so renaming or deleting one fails the check. No status, rating or control changed.
- **Added:** two database tests for claims that no test covered. With login off, nobody can retire a hazard (H-036 said this was tested). A registration with one name too many is refused by the served route and stored nowhere (H-060). Each fails with its guard removed.
- **Found:** CI skips the database cases of the backup and restore drill test, for want of Postgres 19 (H-086, now said in its residual).
- **Not done / not verified:** no control was judged by the Clinical Safety Officer. The named tests do not prove every sentence of each control. H-026 to H-032, H-063 to H-065, H-099 and H-104 name no test because what they describe is not built.

## 2026-12-27 — Eighteen design tasks that were written and never ticked

- **Changed:** `tasks.md`: VC-1, VC-5, VC-7 to VC-10, VC-12, SW-5, VW-5, VW-6, DX-1, DX-7, DX-8, HM-1, HM-4, MT-2, TO-7 and PC-9 are ticked, each after reading the text its acceptance line asks for. CA-1 and CA-3 carry the note PC-9 asked for. OR-1, OR-4, CA-3 and EM-2 carry the note PC-5 asked for; PC-5 stays open, since its proposal is not confirmed.
- **Not done / not verified:** nothing was built or reviewed; a tick means the design exists. Other open tasks with text already written were not all checked against it.

## 2026-12-27 — What a patient would meet if a third-party part failed (UR-4)

- **Added:** `governance/clinical-safety/third-party-parts.csv`, 53 lines: for each service, platform, published source and direct dependency of the record, what it is used for, what would happen if it were wrong or away, and the hazards it bears on. The docs job now fails when a direct dependency of the service, the matcher or the web screens has no line. **Adding a dependency now means adding its line.**
- **Not done / not verified:** judged by nobody. The effects were reasoned from how each part is used, not tried. Indirect dependencies, the phone apps and the standalone modules are not covered. DCB0129 2.5.1 is "part", and 2.5.2 (in a safety case report) stays "none".

## 2026-12-27 — A draft statement of intended use (UR-1)

- **Added:** `governance/clinical-safety/intended-use.md`, one page for a manufacturer to change: the software is not for use in the care of anyone today; a proposed use, settings and users for a first release; eight uses it must not be put to; and that which patients it is for is not decided. The risk management plan, the DTAC answers, the DCB0129 gap table (4.2.2 now "part") and OQ-UR2 point to it. The plan's service version was out of date and is now 0.4.0.
- **Not done / not verified:** nobody has signed it or read it. It makes no claim about whether the software is a medical device. Its list of excluded uses is the author's, not a study of misuse.

## 2026-12-27 — A patient's access log that stopped short no longer looks complete (CQ-44, H-013)

- **Fixed (H-013):** on *My record*, when *Show older entries* failed the button disappeared and the message appeared above the list, so the log read as complete and the older entries could not be asked for again. The entries shown now stay, the button stays, and the failure is said under it.
- **Not done / not verified:** the words are the general failure sentence. No patient has read it.

## 2026-12-27 — Say beside the button that more search results did not come (CQ-44, H-002)

- **Fixed (clinical, H-002):** when *Show more results* failed, a general sentence appeared at the top of the page, which can be far out of sight, and it stayed after a retry had worked. The search's own words ("this does not mean that the person has no record here") now stand under the button and go when it is pressed again. No new words to translate.
- **Not done / not verified:** no clinician has read it. Only patient search was looked at; other lists with a "show more" were not.

## 2026-12-27 — The home page no longer says there is no clinical record (CQ-79, H-056)

- **Fixed:** the home page said "No clinical record exists yet", which has been untrue for some time. It now says the record is still being built, is not validated for clinical use, and that neither what it shows nor what it leaves out is to be relied on.
- **Not done / not verified:** machine-written in every language but English and read by no speaker. No clinician has read it.

## 2026-12-27 — Head the banner's refusals line as recorded only when one is (CQ-43, H-076)

- **Fixed (clinical, H-076):** when refusals of treatment could not be read, could not be viewed, were all withdrawn or were none, the patient banner still headed the line "Refusal of treatment recorded", so it read as if there were one. Those states are now headed "Refusals of treatment". A death check that got no answer has a row of its own, not a narrow column.
- **Not done / not verified:** no clinician has read the heading. The heading used instead was already translated, by machine. Looked at in Chromium only, at one width, in English. Not checked in the phone apps.

## 2026-12-27 — Say when the server is slow to answer (VC-4, H-102)

- **Added (clinical):** when a request has had no answer for 5 seconds, the web screens show: "The server is slow to answer. This page is still waiting, so do not take anything missing from it as not recorded." It goes when the answer, or the failure, comes. Before, a page could sit looking empty for 30 seconds.
- **Not done / not verified:** no clinician has read the words or judged the 5 seconds. Machine-written in every language but English. Not in the phone apps, and not while the page itself is loading. Whether each screen avoids showing an empty list while it waits was not checked one by one.

## 2026-12-27 — Keep both sign-off presses on the same result version (H-050)

- **Fixed (clinical, H-050)** — A corrected result could inherit an open confirmation from the previous version. Changing patient or rechecking access now clears the old list and confirmation. A late reply cannot announce a signature or trigger a read on the new chart.
- **Limits** — A request already sent can still complete at the service. Sign-off rules and permissions are unchanged. Tests used synthetic responses only, with no clinical validation.

## 2026-12-27 — A page, made from the code, of what the server does and who may ask (VC-3)

- **Added (not clinical behaviour; no hazard changed):** [conformance](spec/conformance.md): the resources and interactions of the R4 and R5 capability statements, and, for each kind of record, the roles that may ever read, change, retract or export it. A service test keeps it equal to the code.
- **Read it with its limit:** it is the check by role only. A role named there may still be refused a particular patient's record.
- **Not done / not verified:** the FHIR statements are not validated and claim no conformance; nobody has reviewed the permission table; the freshness check is in the service tests, not the documentation job.

## 2026-12-27 — Proposed criteria for an acceptable clinical risk (UR-2)

- **Proposed (not clinical behaviour; no hazard changed):** [the criteria](governance/clinical-safety/risk-criteria.md): what each severity and likelihood means, the 5 by 5 matrix, and what each level of risk would oblige. Before controls, the log's ratings put 33 of 111 hazards at level 4, 70 at level 3, 8 at level 2 and none at 5.
- **Where it is from:** NHS England's example, taken from two publications that reproduce it and agree. The guidance itself was **not read**: its site refused the request.
- **Not done / not verified:** no Clinical Safety Officer has read it, so no risk is judged acceptable. The log gives what is left after controls no rating, so the criteria cannot yet be applied to it. No rating was changed, though by these meanings one death is severity 4 and the 34 hazards rated 5 may not all fit.

## 2026-12-27 — Point the patient administration mutation exclusions at the moved line

- **Fixed (build, not clinical):** `main` failed the patient administration tests since the no-show pass moved to batches (AD-79): `.cargo/mutants.toml` still left out a mutant at a line that was gone. It now leaves out the three changes to the comparison that only decides whether a warning is logged.
- **Not done / not verified:** the weekly mutation job was not run.

## 2026-12-27 — Keep vaccination drafts through an access recheck (H-109)

- **Fixed (clinical, H-109)** — A new vaccination on the same chart keeps its draft, retry key and uncertain-save warning when access to another list changes. Answers stay with the same schedule and questions. If selected questions are unavailable, staff can wait or deselect them before saving. Changing patient or losing permission to record clears the draft.
- **Limits** — A recheck still closes corrections and error marks. A full page reload loses unsaved work. No change to clinical rules or service permissions. Tests used synthetic data only, with no clinical validation.

## 2026-12-27 — Follow-up to the engineering audit

- **Patient administration (AD-74 to AD-79, AD-85)** — No-show approvals and scores now depend on the effective weights. The hourly job reports failures and works through stale bookings. Evaluation separates earlier predictions and live periods from the comparison group. Before enabling scoring again, see [the upgrade notes](modules/patient-administration-system/operations/runbook.md).
- **Measurement (AD-81, AD-84, AD-87)** — The chart workload follows the two stages of the current UI. Use `chart-eight` for the earlier workload. Missing memory counters fail the low-resource run. Wait reports distinguish missing, partial and idle samples.
- **Tooling (AD-86, AD-89, AD-90)** — Offline checks validate the reminder interval. Task commands are rejected before connecting. Rule libraries share a checked inventory and local copies of common settings. An import comparison runs the same patient-page tests against two revisions.
- **Limits** — No capacity benchmark, model approval or clinical validation was performed. Historical records cannot supply information that was never recorded. The [rule library review](docs/audits/2026-12-27-rule-libraries.md) tested one guard per library. Patient flow now checks the explanation for an invalid age limit. No patient-flow rule changed.

## 2026-12-27 — A way to report a safety concern, and a log for them (UR-3)

- **Added (not clinical behaviour; no hazard changed):** [safety concerns](governance/clinical-safety/safety-concerns.md), a draft: how to report that the software did or could harm a patient, privately and without patient data, who does what, and that **nobody is on call**. A log, empty, with a check: the documentation job fails on a missing part, an unknown hazard id, or something shaped like an email address or a health number, and the sign-off job on a removed row.
- **The DCB0129 gap table** now counts 4 requirements held, 25 in part and 32 with nothing (2, 21 and 38 before).
- **Not done / not verified:** no concern has gone through it, not even as an exercise. No Clinical Safety Officer has read it. The reply targets are the security policy's, proposed and agreed by nobody. The check cannot recognise a person's name, or show that a person closed a concern. The new step in the sign-off job has not run on GitHub at the time of writing.

## 2026-12-27 — A name in another language puts a possible duplicate before a person (GN-8, H-001, H-002)

- **Asked for by the maintainer, and changed (clinical):** David and Dafydd, and 240 other pairs of given names, now count as alike when two records are compared. Such a pair can be offered at registration or before a merge where it was not, and the person is told "the given names may be one name in different languages", with the languages.
- **It never links records by itself.** Every check before an automatic link uses the names as spelled, and the name on record is not changed.
- **The list:** Welsh, Irish, French, German, Spanish, Italian, Portuguese and Polish forms of common English names, chosen by the author from Wikidata (CC0). About half were already spelled alike enough to agree.
- **Not done / not verified:** no speaker of these languages has read the list, which the task needs before it is done, so GN-8 stays open. The new sentence is machine-written in every language but English. How many more pairs a real register would show was not measured. No clinical review.

## 2026-12-27 — Keep a new nutrition assessment through an access recheck (H-110)

- **Fixed (clinical, H-110)** — When access to another list changes, a new nutrition assessment on the same chart keeps its values, retry key and any warning that the save outcome is unknown. Switching patient or losing permission to record clears it. A late reply to a discarded form cannot erase a new entry.
- **Limits** — Corrections and error marks still close on recheck. The service’s permissions and assessment rules are unchanged. Tests use synthetic responses only. No clinical validation.

## 2026-12-27 — Reject invalid load timings before contacting the service

- **Fixed (OS-5)** — The load CLI rejects a zero soak window, which could otherwise repeat forever. Zero durations, rates and repeat counts also return usage status 2, as do fractional or unsafe repeat counts. Zero warm-up and zero baseline tolerance remain valid.
- **Limits** — A local fake service checked that rejected settings sent no requests. No long soak or capacity study was run.

## 2026-12-27 — Keep a new fluid entry during a chart access check (AD-92, H-111)

- **Fixed** — Losing access to another list could silently erase an unsaved fluid amount. The chart now hides the form during the check and restores the new entry for the same patient when recording is still allowed.
- **Limits** — Drafts stay in memory only. Access rules are unchanged. Tests used synthetic data and there was no clinical validation.

## 2026-12-27 — Load tests check every recorded failure against the active budget

- **Fixed (OS-5)** — The load harness uses total failures and requests across repeats or windows. Rounding can no longer hide a failure or an excess over the mixed workload’s 1% limit. A missing scenario budget fails the run. Stress uses the same latency setting to stop and to judge the run.
- **Limits** — Tests used synthetic responses and a local fake service. No capacity measurement was made, and historical results have not been recalculated.

## 2026-12-26 — Both HL7 feeds read character sets by one rule (FH-13, H-012)

- **Decided by the maintainer, and changed (clinical), patient administration:** a message that names an ISO 8859 set and also reads as UTF-8 is refused with an `AE`. It was read as UTF-8, so PÓŁTORAK in `8859/2` was stored as PӣTORAK. So is UTF-8 text that names ASCII or a set that is not read.
- **Changed, the record's feed:** the curly apostrophe of a Windows sender that says `8859/1` is read, so O’Neill no longer waits for a person.
- **Check before upgrading patient administration:** a sender of UTF-8 whose MSH-18 says `8859/1` has every message with an accent refused until its MSH-18 is corrected. The other Windows characters in `8859/1`, such as a long dash or `Š`, are refused too: they were read, but DOS and Mac letters have the same bytes.
- **Not done / not verified:** names stored wrongly before are not looked for. No real sender was tried. No clinical review.

## 2026-12-26 — A referrer may ask to cancel after an appointment is booked (PC-10, H-106)

- **Decided by the maintainer, and changed (clinical):** the sender of a referral may ask to cancel it after an appointment is booked or missed. It is still only a request: the service confirms it, or answers with an outcome. After an interim report, when care has begun, it cannot be asked.
- **Added:** while a cancellation waits, the chart says that the patient may still be seen and that any appointment stands.
- **Not done / not verified:** nothing tells the patient, and nothing frees the appointment: the service has to. The new sentence in 26 languages is machine-written and no speaker has reviewed it. No clinical review.

## 2026-12-26 — Refresh death reports with the chart warning (H-046)

- **Fixed (H-046)** — The chart checks death reports alongside the banner every visible minute and on return to the tab. A new warning hides the old claim that there are no reports. A failed check marks retained rows as stale, and a refusal clears them. A draft stays in place, but staff must review a changed report before acting on it.
- **Limits** — The two reads can still see different points in time. Service permissions and clinical rules are unchanged. Tests used synthetic responses only, with no clinical validation.

## 2026-12-26 — A search says that it left somebody out, on an exact match only (FH-15, H-107)

- **Changed (clinical):** staff whose search names exactly a patient who refuses disclosure are told that a record that matches exists and cannot be viewed for legal reasons. Exactly is by a patient number, or by a whole family name, a given name and a whole birth date. It holds for the search page, `/api`, FHIR and `$match`. Until now the answer was that nobody matched, which was untrue and could lead to a second record.
- A looser search still leaves the patient out without a word, so that typing a common name does not tell who is a patient here. A program, a patient and a proxy are told nothing. Each telling is on the patient's own audit trail.
- **Not done / not verified:** no notice does not mean that nobody was left out, and only the documents say so. Two people can share a name and a birth date, so the notice may be about somebody else. The phone apps have no search screen. The new sentence in 26 languages is machine-written and no speaker has reviewed it. No clinical, privacy or legal review.

## 2026-12-26 — Keep an emergency access notice on the chart that requested it (H-016)

- **Fixed (H-016)** — A delayed emergency access reply could put a success notice on another patient's chart and start fresh reads there. The form now discards the reply if it has closed or the patient has changed.
- **Scope** — Synthetic tests cover navigation, returning to the same patient, leaving the page and a timely grant. The server's access rules are unchanged. No live grants or clinical validation were involved.

## 2026-12-26 — A refusal is not shown to the staff it is against (FH-14, H-107)

- **Decided by the maintainer:** clinicians and nurses do not see a refusal of disclosure that applies to them in the patient's list of consents.
- **Changed (clinical):** as soon as a consent refuses a clinician or a nurse anything, the whole list answers them 403 `not_viewable`, "cannot be viewed for legal reasons", and the access page says so of that part. The purpose they give does not matter. The patient sees the list, and so does a clinical administrator, who can withdraw a refusal. The audit trail names the consents that decided.
- **Decided, not built:** a search says that it left somebody out, on an exact match only (FH-15); text from a hospital that could be read two ways waits for a person, in both feeds (FH-13); a referrer may ask to cancel after an appointment is booked (PC-10); names that are the same in two languages, such as David and Dafydd, are offered for review and never linked for it (GN-8).
- **Not done / not verified:** a nurse who wants to talk with the patient about their choice has to go through an administrator. A clinician who could read the list yesterday and cannot today may guess why. A clinician can still read a refusal that the site did not accept (FH-18). No Clinical Safety Officer, Caldicott guardian or lawyer has reviewed it.

## 2026-12-26 — A check that lists deaths reported from zeros (ER-12, H-046)

- **Added:** a read-only [data check](operations/data-checks/README.md) that lists the reports of a death an HL7 feed made with a date it could not read, and that still stand. Before today's fix, zeros sent for a living patient made one. Those that a person has confirmed come first, because they lock the patient and their proxy out.
- **Not done / not verified:** the report does not keep what the message said, so one made from another unreadable date is listed too, and may be true: a clinician decides each. No real database has been checked, and nothing runs the check by itself.

## 2026-12-26 — List multiple active beds for one person (AD-49, PAS H-27)

- **Added** — A read-only PostgreSQL check groups active bed assignments by person across encounters.
  The test uses synthetic admissions and excludes released beds after readmission.
- **Limits** — No records were corrected. The check cannot tell which bed is occupied, find a person
  under different IDs or prevent two admissions surviving a merge. No clinical review took place.

## 2026-12-26 — A date of zeros is a missing date, and not a death (ER-12, H-021, H-046)

- **Decided by the maintainer:** placeholder dates are `0000-*` and no others. 1 January 1900, 1 January 1970 and 31 December 9999 are the dates they say. It is in the spec ([5.3.3](spec/05-domain-model.md)).
- **Fixed (clinical):** a system that sent zeros as the date of death of a living patient put a report of their death on the record and held contact with them. Zeros now report nothing, unless the message also says that the patient has died; then it is a death on a day that is not known. The fault was reproduced on the old code.
- **Changed:** in an HL7 message zeros for a birth date (`00000000`, any date in the year 0000) are a missing date: the field is left blank with a warning and the rest of the message is used. Until now the whole message was refused. A real date on record is never taken away.
- **Changed:** the shared functions that read a day and a time no longer take the year 0000 as a real year. The API and FHIR refuse such a date, as they do any date that is not one.
- **Not done / not verified:** a report of a death already made from zeros stays until a clinician withdraws it, and nothing lists them. A sender that knows of a death but not the day, and sends only zeros, reports nothing: the warning is counted and not shown to anybody. The patient administration system and the modules read dates with their own code, which was not looked at. No real sender was tried, and there has been no clinical review.

## 2026-12-26 — Count ignored Rust tests within each reported total

- **Fixed** — The generated status table now shows ignored tests as part of each total. The care pathway count
  includes the two ignored tests outside its service. The table no longer assumes every ignored test needs a database.
- **Checked** — The generator checks a synthetic service and matcher together, including ignored tests in both.
  This counts source attributes only. No application tests were run for this reporting change.

## 2026-12-26 — A cancellation answered with an outcome reaches the sender (PC-4, H-106)

- **Tested:** when a service has already seen a patient whose referral the sender asked to cancel, the outcome is on the sender's worklist at once as a reply, never as a cancellation, and the cancellation can no longer be confirmed. **No fault was found, and nothing that the service does has changed.** PC-4 is ticked: the rest was built on 2026-12-19.
- **Found, not changed:** once an appointment is booked, the sender cannot ask to cancel in the record at all, and the screen does not say what to do instead. That follows the source's table; whether to allow it is a question for the maintainer (OQ-PC7), and it is in the hazard's residual risk.
- **Not done / not verified:** no clinical review. A priority with no waiting period never times out, and a colleague who covers for the sender sees nothing.

## 2026-12-26 — Verify the outbox upgrade on PostgreSQL 19 (OS-3, H-038)

- **Tested** — A held event keeps its recheck time across migration 68. The tests also verify the rebuilt index, the 24-hour recheck limit, heartbeat timing and the requirement for a recorded erasure before blanking a payload.
- **Scope** — Synthetic records in disposable databases only. No change to the migration or delivery rules. No real recipient or production deployment was tested.

## 2026-12-26 — The five module UIs install in CI again: four same-day packages put back

- **Fixed:** the dependency refresh below locked four packages published less than a day before (`fast-deep-equal` 3.1.5, `lru-cache` 11.6.8, `minimatch` 11.0.27, `uri-js-replace` 1.0.4). The refresh skipped the cooldown with a flag on one machine's install, so pnpm in CI refused the lockfiles and no UI check ran. In the UIs of revenue cycle management, clinical decision support, intensive care, care pathway and patient administration they are back at versions from before the refresh (3.1.3, 11.6.4, 11.0.21, 1.0.3). The clinician UI keeps the newer ones, under the dated exception in its `pnpm-workspace.yaml`. All are development tools; none is in what is shipped. The rest of the refresh stands, and the cooldown rule was not changed.
- **Checked:** each of the five installs from its lockfile with the rule on, and passes lint (where it has one), type checks, unit tests and a build. Migration `20261226000068_axa_outbox_0_6.sql`, which the refresh had not run on a database, ran on PostgreSQL 19 and the outbox database tests pass.
- **Not done / not verified:** browser tests were left to CI. Nothing yet stops a lockfile that CI will refuse from being pushed: the hooks do not check the age of a locked package.

## 2026-12-26 — Release v0.4.0 (domain 0.5.0, service and UI 0.4.0)

- **Released:** `electronic-health-record-domain` `0.5.0`, `electronic-health-record` `0.4.0`, and `electronic-health-record-ui-with-svelte` `0.4.0` (aligned `vaccination-safety` and `nutrition-safety` workspace requirements to `0.1.1`; matcher `0.13.0` and `revenue-cycle-management` `0.2.0` had no unpublished `src/` changes). Blessed `openapi.json` and `tests/released_migrations.rs` (`FH-6`) for `0.4.0`.
- **Not done / not verified:** see per-crate changelogs; crates.io publication skips the 2-day cooldown at the maintainer's request. No Homebrew or Winget packages are configured for this repository.

## 2026-12-26 — Make the service TLS tests portable across LibreSSL and OpenSSL

- **Fixed** — Ten tests failed on macOS with the system `openssl` command. The shared certificate fixture now requests the named P-256 curve and SHA-256 signatures explicitly. The database-free TLS tests passed with LibreSSL 3.3.6 and OpenSSL 3. No production code changed and no external peer was tested.
## 2026-12-26 — Rootless Podman FROM scratch runtimes and supply-chain gates (PD-1 to PD-6)

- **Added:** [`spec/containerization-with-podman/project.md`](spec/containerization-with-podman/project.md), [`governance/container-supply-chain.csv`](governance/container-supply-chain.csv), [`governance/container-vuln-exceptions.csv`](governance/container-vuln-exceptions.csv) (`CV-01`: unfixed Debian 13 `libc6` `CVE-2026-146838`, expires `2027-06-25`), [`operations/containers/base-images.sh`](operations/containers/base-images.sh), `scripts/build-minimal-rootfs.sh`, `scripts/check-image-vulns.py`, `scripts/scan-container-image.sh`, `scripts/oci-release-archive.sh`, `scripts/cache-container-inputs.sh`, `scripts/test-container-independence.sh`, `scripts/check-containers.py`, and gates `docs-containers` and `container-scan` (110 canonical gates in `scripts/ci-local.sh`).
- **Changed:** API and UI `Containerfile`s now assemble minimal Debian 13 `FROM scratch` runtimes with no shells, package managers, or setuid/setgid bits (UI carries only `/usr/local/bin/node`), explicit numeric non-root `USER`, exec-form commands, and offline `--build-context offline=...` support. Module and test Containerfiles use numeric non-root `USER` and exec-form `HEALTHCHECK`/`ENTRYPOINT`. Renamed `modules/care-pathway/ci/fluvio/Dockerfile` to `Containerfile`. Replaced `registry:2` with `ghcr.io/project-zot/zot-minimal:v2.1.15`, switched `promtool` to `quay.io/prometheus/prometheus:v3.16.0`, switched release builds to `--format oci`, and pinned CI `services: postgres: image:` entries by digest. Added `EHR_*_FILE` secret loading to `electronic-health-record-ui-with-svelte/container-server.mjs` and dropped the `sh -ec` wrapper from `operations/example-deployment/compose.yaml`. Added resource limits (`pids_limit`, `mem_limit`, `cpus`) and loopback bindings to compose files. Extended `scripts/smoke-image.sh` with `/_health/ready`, `SIGTERM` exit `0`, resource limits, and `--ui` mode.
- **Verified locally (`linux/arm64`):** UI `FROM scratch` build (`430 MB`, Debian 13.8, 7 system packages, Node `v26.15.1` only), Trivy scan via GHCR DB (269 SBOM components, 268 packages scanned, 0 fixable HIGH/CRITICAL, 1 excepted `CV-01`), `smoke-image.sh --ui` (read-only, UID `1000`, `EHR_*_FILE`, `SIGTERM` exit `0`), `test-container-independence.sh --ui` (offline `--network=none` build, SSH-signed OCI archive with 7 verified blobs, reload, smoke test), `docs-containers.sh`, `docs-gates.sh`, `test_ci_local.sh` (110 canonical gates), `test_release.sh`, `test_example_deployment.sh`, `container-server.test.ts` (4/4), and `setting_names::tests` (8/8).
- **Not done / not verified:** full offline API container build (`--all`) and clean-VM firewall test blocking Docker/Google domains were not run; weekly rescan workflow of already-published images is not yet added; `operations/containers/base-images.sh` requires `mmdebstrap` and `buildah` (not installed on this macOS host); remaining Docker Hub and Google upstream dependencies are flagged in `governance/container-supply-chain.csv`. Temporary `minimumReleaseAgeExclude` entries (`fast-deep-equal@3.1.5`, `lru-cache@11.6.8`, `minimatch@11.0.27`) were added to `electronic-health-record-ui-with-svelte/pnpm-workspace.yaml` so `pnpm` 11 accepts Stage 1's maintainer-approved same-day updates (remove after `2026-12-27`).

## 2026-12-26 — Upgrade axa to 0.31.1 and refresh dependencies

- **Changed:** upgraded `axa` from `0.27.0` to `0.31.0` (locked `0.31.1`), `axa-test` from `0.18.0` to `0.22.0` (locked `0.22.1`), the Patient Administration System's direct `axa-*` dependencies (`axa-postgres-sqlx` 0.2.5, `axa-problem` 0.2.2, `axa-request-rate-limit` 0.3.9, `axa-environment` 0.2.2, `axa-cursor-pagination` 0.1.7), and `rust-version` from `1.98` to `1.99` across all five services (API, revenue cycle management, clinical decision support, intensive care unit, care pathway, and Patient Administration System).
- **Added:** migration `electronic-health-record-service-with-rust/migrations/20261226000068_axa_outbox_0_6.sql` bringing `axa_outbox_owed_line`, `axa_outbox_payloads_guard()` (`SET search_path = pg_catalog`), `axa_outbox_owed_guard()` (24-hour hold bound), and `axa_outbox_leases_guard()` (`clock_timestamp()`) in line with `axa-transactional-outbox` 0.6.0.
- **Changed:** updated `modules/care-pathway/care-pathway-service-with-rust/tests/import_timeout.rs` to expect `504` instead of `408` for write request timeouts under `axa` 0.29+.
- **Changed:** refreshed all 63 tracked `Cargo.lock` files and all 6 SvelteKit UI `pnpm-lock.yaml` files (keeping `typescript` at `^6.0.3` and existing `.github/dependabot.yml` ignore pins), and updated pinned container digests for Dependabot PRs #40–#46 (`redis:8-alpine`, `keycloak:26.8.4-2`, `ubuntu:26.04`).
- **Cooldown exception (`docs/security/policy.md` §5 & §9):** the maintainer explicitly asked to skip the 2-day release-age cooldown for this upgrade, so Cargo ran with `--config 'registry.global-min-publish-age="0 seconds"'` and pnpm with `--config.minimum-release-age=0` (pulling `axa` 0.31.1 and same-day releases).
- **Not done / not verified:** migration `20261226000068_axa_outbox_0_6.sql` was verified against `axa::outbox::SETUP_STATEMENTS` by unit test, not executed against a live PostgreSQL instance locally. Standalone UIs for care pathway (16), intensive care unit (1), and revenue cycle management (4) show Svelte 5.63 deprecation warnings (`use:`, `{@const}`) with zero errors; Patient Administration System UI reports one peer-dependency notice for `typescript`. All 65 smoke gates in `sh scripts/ci-local.sh --changed` passed (`mobile-kotlin-test` ran with Homebrew OpenJDK 21 via `JAVA_HOME`).

## 2026-12-26 — Care pathway searches respect the requested dates (AD-53 in part, care pathway H-003)

- The standalone registry advertised `_lastUpdated` but ignored it. FHIR searches now use the update time shown on each pathway, including for repeated bounds. Invalid dates return 400. Text searches still examine at most 1,000 index hits. No clinical review or external interoperability test was performed.

## 2026-12-26 — A changed preference holds on every way out (VC-6)

- **Added (tests only, H-006):** the census of refusals now withdraws a patient's refusal, makes it again and withdraws it again, and reads every route and search each time. A message waiting in the outbox follows the refusal as it stands when it is sent. **No fault was found, and nothing that the service does has changed.**
- **Added:** proof that no route gives anybody a patient for the purpose of research, so an opt-out from research has nothing to stop yet. The first route that does fails the test until it asks about the opt-out.
- **Not done / not verified:** England's own opt-out service is not asked. Whether counts of patients should honour an opt-out is open (OQ-RD5). The reminders of the patient administration system were not looked at.

## 2026-12-26 — The check of the audit trail says what is wrong with a row (EH-20)

- **Changed (H-009):** when the chain is broken, `GET /api/audit/verify` says whether the row was changed, was made without the key, or holds half a digest. A chain that is keyed only in part never verified; that is now tested against the database, both ways round.
- **Fixed:** a service with no key read half a digest as one made with a key it did not hold, a 424 and "not evidence of tampering". It is a 409.
- **Changed:** the 424 said that a missing key is not evidence of tampering, whatever name the row gave. Whoever can write to the database can write any name, so the answer and the [runbook](operations/audit/verify-daily.md) now say to treat a name that the site never used as tampering.
- **Not done / not verified:** the service keeps no list of the key names it has used, so a person must judge that. Tried on made-up rows only.

## 2026-12-26 — The audit key can be changed without every earlier row reading as altered (FH-17)

- **Fixed (H-009):** the setting that names the audit key, `EHR_INTEGRITY_MAC_KEY_ID`, was documented and read by nothing. After the key was changed, the new one signed under the old one's name, and the check reported every earlier row as altered, which the [runbook](operations/audit/verify-daily.md) says to treat as a security incident. The name is used now, and former keys verify the rows they signed.
- **Added:** the service refuses to start with a key name used twice or a former key that is not whole; both were passed over in silence. The runbook says how to change the key.
- **If you had set `EHR_INTEGRITY_MAC_KEY_ID`:** your rows were signed as `k1` all the same. Add `k1:<the same key>` to `EHR_INTEGRITY_MAC_KEYS_RETIRED`, or they cannot be checked.
- **Not done / not verified:** a key changed with no new name and without listing the old one is still accepted, since the settings alone do not show it. The steps were not tried on a running deployment. A trail whose key was already changed under one name holds rows of two keys as `k1`, and no setting makes both verify.

## 2026-12-26 — Production does not start without an audit key (FH-12)

- **Changed (H-009), decided by the maintainer:** without a key, whoever can write to the database can change the audit trail and nothing shows. That was a warning in a log; now `start` and `check` refuse, in every environment but development and test. A key that is too short, a placeholder, or in a file that cannot be read is refused too.
- **To accept it by name:** `EHR_ALLOW_UNKEYED_AUDIT=true`, as `DB_ALLOW_INSECURE` is for the database connection. The local `compose.yaml` and the load and unsafe-case scripts set it; the example deployment has a key, a test fails if it takes the exemption, and its own check now asks that the API refuses without one. The release script that starts the image makes a key for its run.
- **A deployment that already ran without a key must set the exemption, and not a key:** its earlier audit rows would not verify under one, and there is no way yet to say where a key began (FH-16).
- **Not done / not verified:** no screen shows that the exemption is in use; the log and the answer of `GET /api/audit/verify` say that the chain has no key. An unusable key in development is still only a warning.

## 2026-12-26 — Reject unknown SOFA fields (AD-25 in part, ICU H-001)

- **Changed** — The standalone intensive care service used to discard misspelt measurements and could still return a total. `POST /api/sofa` now returns 422 without a score for any unknown field, including one inside `vasopressors`. Clients sending extra keys must remove them.
- **Still open** — Omitted or null urine output can still give a total. The scoring rule is unchanged and awaits a clinician and the Clinical Safety Officer (OQ-AD4).

## 2026-12-26 — Staff are told that a record exists and cannot be viewed, and not that the patient refused (OQ-FH2)

- **Decided by the maintainer, and in the [specification](spec/patient-refusal-of-disclosure-of-records/index.md#what-staff-are-told):** when a patient has refused disclosure, staff are told that the record exists but cannot be viewed for legal reasons. They are not told that the patient refused.
- **Changed (API, clinical, H-107):** a read that only a refusal closes answers staff with a 403 that says so, with `code: not_viewable`; it said "forbidden". FHIR says the same. **The `withheld` of a cut answer to a write is now `legal-reasons`**, where it was `refusal-of-disclosure`: a program that reads that word must change. A patient, a proxy, an auditor and an integration get what they got. The audit row keeps the true reason.
- **Changed (screens, H-107):** the sections of the patient page, the summary, the emergency sheet and the banner say "This part of the record cannot be viewed for legal reasons. There may be something in it." Some said that the patient had refused, some that the reader's role did not allow it, which was untrue, and some said nothing. The banner now also says it of refusals of treatment, where it was silent.
- **Not done / not verified:** staff who know the system can still work the reason out: emergency access is not offered, and these words are used for nothing else. Clinicians and nurses can read the refusal in the list of consents (FH-14). A search leaves the patient out and says nothing (FH-15). The words in 26 languages are machine-written and no speaker has reviewed them. No Clinical Safety Officer, Caldicott guardian or lawyer has reviewed the decision.

## 2026-12-26 — Check four more decimal limits before rounding (AD-71)

- **Fixed** Dermatology, kinesiology, physiology and geriatrics use one decimal comparison for growth, differences between sides and falls on standing. A limit is inclusive. Tests cover exact changes and the nearest smaller ones.
- **Not verified** No clinical validation or review of the caller's limits. The record does not use these modules. Copying one of these four crates separately now requires the shared source file `modules/decimal_difference.rs`.

## 2026-12-26 — Ten more modules of pure rules, for therapies

- **Added:** ten small libraries on the terms of the specialty modules: no clinical content, and what nobody asked, counted or measured is Unknown.
  - [`modules/physical-therapy`](modules/physical-therapy/README.md) (`physical-therapy-safety`): the warning signs asked about before treatment, and whether there is enough help to move somebody.
  - [`modules/hormone-therapy`](modules/hormone-therapy/README.md) (`hormone-therapy-safety`): whether a hormone that must not be taken alone has its companion, and whether a blood sample was taken at the right time.
  - [`modules/occupational-therapy`](modules/occupational-therapy/README.md) (`occupational-therapy-safety`): whether the equipment that somebody needs at home is there before they go, and whether a splint may stay on.
  - [`modules/speech-therapy`](modules/speech-therapy/README.md) (`speech-therapy-safety`): what a trial of swallowing showed, and whether somebody's yes and no can be relied on.
  - [`modules/respiratory-therapy`](modules/respiratory-therapy/README.md) (`respiratory-therapy-safety`): oxygen saturation against the range prescribed for this person, and whether an oxygen cylinder lasts the journey.
  - [`modules/cognitive-behaviour-therapy`](modules/cognitive-behaviour-therapy/README.md) (`cognitive-behaviour-therapy-safety`): whether somebody was asked about harming themselves and what came of it, and sessions missed in a row.
  - [`modules/chemotherapy`](modules/chemotherapy/README.md) (`chemotherapy-safety`): an ordered dose against the one worked out from weight or body surface, and whether a medicine may be given this way.
  - [`modules/radiotherapy`](modules/radiotherapy/README.md) (`radiotherapy-safety`): whether the next treatment of a course may be given, and radiation that a part of the body has had before.
  - [`modules/immunotherapy`](modules/immunotherapy/README.md) (`immunotherapy-safety`): whether a new symptom can come from immunotherapy months ago, and whether somebody may leave after an injection.
  - [`modules/acupuncture`](modules/acupuncture/README.md) (`acupuncture-safety`): whether every needle that went in came out, and points to leave alone for this person.
- **Beside what was there:** each holds rules that no other module has. Chemotherapy stands beside oncology (cycles, lifetime doses), physical therapy beside kinesiology (joints, restrictions), hormone therapy beside endocrinology (sugar, steroids), immunotherapy beside immunology (allergy labels, weakened defences), cognitive behaviour therapy beside psychology (scores), speech therapy beside nutrition (what may be served). Each specification says so.
- **Safety:** thirty new hazards, none accepted or closed. The two that weigh most are a session where nobody asked about self-harm, and a yes that nobody took on.
- **Checked:** 403 deliberate faults, 379 caught by a test, 21 that do not compile, 3 missed that change no answer.
- **Not done / not verified:** no source was read, no clinician has reviewed any rule, and the record does not call them. The caller supplies every threshold, time, dose and table. Medicines, conditions and parts of the body are matched by name, not by meaning. There is no service, UI or storage. The acupuncture module says nothing about whether acupuncture works. The new line in the 27 translations of the skill is machine-written and no speaker has reviewed it.

## 2026-12-26 — The API can refuse a sign-in that had no second factor (UR-6)

- **Added (clinical, H-005, H-008):** `EHR_SECOND_FACTOR` names what a Keycloak token must say about how the person signed in, such as `amr=otp`. One that does not say it is refused with a 403 that says to sign out and sign in again with the code (`code: second_factor_required`), and the refusal is an audit row. **Off by default.** It stops the service starting with login off, without Keycloak, or with a value that a password alone meets. Integration tokens are not asked.
- **Added (UI):** the screens say so too, where they would have said that the role does not allow it. One new sentence in 27 languages, machine-written but for English and read by no speaker.
- **Changed (example deployment):** it is on. The realm writes what each step was, and a realm that stops asking for a code now lets nobody in. **A new person signs in twice:** setting up a device asks for no code, so that first sign-in is refused.
- **Not done / not verified:** the service believes what the realm writes. Not tried: a passkey, a sign-in service other than Keycloak 26.8.3, the phone apps' wording (they do not sign in yet). The development realm does not set it. A section of a page that fails by itself can still say "not shown to you". Nobody has reviewed whether it should be on by default.

## 2026-12-26 — A stored file and the row that names it go together (ER-6)

- **Checked:** the record writes no file. Exports and photographs are rows, stored with what names them in one transaction; a test now fails that second step for an export and finds no file, and another fails when the service's code writes a file.
- **Fixed (privacy, care pathway):** an upload, an export or an error report was left in the store, with no job that names it, when its job's row could not be written or the job was cancelled meanwhile. The file is now deleted.
- **Not done / not verified:** files left before this are not looked for, and a process that dies between the two steps still leaves one. The files of a finished job are never deleted (AD-53). Deleting from an S3 store was compiled and not run. The files hold pathways and no patient's care, so no hazard changed.

## 2026-12-26 — Tests that walk a list no longer pass anything over in silence (ER-7)

- **Changed (tests only):** a file in `spec/features/` or `operations/hl7/samples/` that is misnamed, or that the page beside it does not list, fails by name. A `Scenario Outline:` at the top of a feature file was read as part of the description, and its steps were never run; it is refused.
- **Changed (tests only):** the FHIR validator tests want a "Success" for each file they send, and name what they leave out of R5. The hostile-input tests of the service and of patient administration refuse a mistyped seed or length, where they used to take another; patient administration's fails on a route that it cannot read. The care pathway's trace check names a file it cannot read.
- **Changed:** `scripts/load/run.mjs` fails a run with no steps, a step that has no measurement in the run or its baseline, and a comparison with no step in common. The last two used to count as no slower.
- **Not done / not verified:** no test had passed anything over: every suite found what its list says. The load harness was tested with its own tests and not with a load run. Patient administration's browser test also refuses a mistyped `CHAOS_SEED` now; it needs a Keycloak and was not run. No behaviour of a service changed, so no hazard changed.

## 2026-12-26 — Determine the blood loss level before rounding (AD-70)

- **Fixed (obstetrics H-001, H-003)** The standalone obstetrics library sums known losses and estimates separately in decimal. The level no longer depends on entry order or display rounding.
- **Rust API change** `Lost.at_least_ml` and `Lost.estimated_ml` now use `Option<f64>`. Missing totals are null with `amount_error` explaining why. Ordinary numeric JSON is unchanged. A recorded zero remains zero.
- **Not verified** Synthetic inputs only. No clinical review or integration with the record. The calculation cannot recover precision already lost by a caller.

## 2026-12-26 — A patient or proxy cannot tell a record they may not see from none (FH-5)

- **Fixed (privacy):** a patient or a proxy who asked for a FHIR `Condition` or `Device` by its id was answered 403 when it was on somebody else's record and 404 when there was none, so the answer said that it existed. Both are 404 now. The refusal is still audited. Staff, and a patient or proxy who asks about their own record, are answered as before.
- **Added:** a test that asks every route about one patient as every role, for a patient who refuses disclosure and for an id nobody has. Only staff who may look a patient up, or write for one, and an integration that writes, can tell them apart.
- **Before upgrading:** a client of a patient or proxy that expects 403 for these two reads of somebody else's record gets 404.
- **Not done / not verified:** whether staff should be able to tell is a decision (OQ-FH2). How long an answer takes was not compared. The routes that search across patients were not part of this. No hazard changed.

## 2026-12-26 — No submitted secret comes back in a page (FH-10)

- **Fixed (security):** in the care pathway UI, the page an emailed sign-in link opens put the link's token into its Share menu: the LinkedIn, Reddit, Bluesky, Mastodon and email links, and "Copy link". When the sign-in service was unreachable the token was not used up, so whoever received such a link could have signed in as that person. The menu on that page now gives the sign-in page's address.
- **Fixed:** the same UI's sign-in form showed a general error page when the sign-in service was unreachable. It now says that the link could not be sent.
- **Checked, nothing found:** a failed sign-in in the clinician and patient administration UIs repeats neither the one-time code nor the state, in the page or the log; nor do the answers of the reply and offer links' buttons repeat the token. New tests hold this.
- **Clinical risk:** the care pathway's H-003 names the fault and its test. No score or status changed.
- **Not done / not verified:** the reply and offer pages' own links still hold the token of their address, which they need. The token stays in the browser's address bar and history. Nothing finds a new form that takes a secret. Whether a link was ever shared this way is not known. The patient administration UI was tested without a browser.

## 2026-12-26 — Count exact decimal changes in three standalone modules

- **Fixed (AD-69)** An exact decimal change can no longer round away in the cardiology sample comparison, ophthalmology sight comparison or nephrology stage comparison. Tests cover tenths and values immediately below the limits.
- **Not verified** No clinical validation or review of caller thresholds. The record does not use these three modules. Other decimal comparisons mentioned in the audit remain to be checked.

## 2026-12-26 — Check the combined patient in the HL7 merge function

- **Changed (AD-68, H-001, H-021)** The HL7 ADT merge function checks the combined patient before returning a change. It now refuses birth order 3 for a recorded twin. The listener already rejected that update before writing, as confirmed over TCP with PostgreSQL.
- **Not verified** Only synthetic records and a local listener were tested. No partner feed, historical data review or clinical validation.

## 2026-12-26 — The images that compose files and scripts run are pinned by digest (ER-8)

- **Changed (security):** PostgreSQL, Redis, Keycloak, Caddy and Fluvio are named by tag and digest in all nine compose files. Eleven scripts that named an image by tag no longer do: ten take it from a compose file (`scripts/image.sh`), and the alert-rules gate names Prometheus by digest. `scripts/check-image-pins.py` now holds this too, and Dependabot has a `docker-compose` entry for each directory.
- **Careful:** a new major version of PostgreSQL cannot read the old one's data directory, so such an update is not a routine merge.
- **Not done:** the databases of CI jobs (`ci.yml` and the patient administration module's workflows) and the staging registry in `release.yml` are still named by tag, and so are commands in documents. The Prometheus digest is moved by hand.
- **Verified:** each digest was pulled on the Podman VM (arm64), and the Redis, PostgreSQL TLS and alert-rules gates, `podman-postgres.sh` and the module's `check-pg-tls-groups.sh` ran on them. **Not verified:** the full stacks were not started, `smoke-image.sh`, `low-resource.sh`, `example.sh` and the module's container and Keycloak drills were not run, and Dependabot has not yet moved a digest here.

## 2026-12-26 — Container base images are pinned by digest (NV-4)

- **Changed (security):** every `FROM` in the seven container files names its image by tag and digest, so a tag that is moved no longer changes what is built. Dependabot now also watches the four module directories it did not. `scripts/check-image-pins.py` fails a `FROM` with no digest and a container file that Dependabot does not watch.
- **A cost:** a pinned base gets no security fix until somebody takes the update, and [the security policy](docs/security/policy.md) says that updates have been left waiting. The `apt-get` packages in the images are not pinned.
- **Not done / not verified:** the images that compose files, scripts and CI run by tag (PostgreSQL, Redis, Keycloak) are ER-8. Each digest was pulled and run on arm64, and the clinician UI's image was built; the other images were not built here. Dependabot has not yet moved a digest here.

## 2026-12-26 — Preserve the public path in FHIR search links

- **Fixed (AD-67, H-034, H-037)** FHIR next links for patients, observations and audit events retain the configured public base and path prefix. R5 self links use the same base. Without a public base the links remain relative.
- **Not verified** Tests simulate prefix removal at the router with synthetic data. No live reverse proxy, partner system or clinical review.

## 2026-12-26 — The compose file says it is for this machine only, and is (NV-3)

- **Changed (security):** `compose.yaml` runs as `production` but speaks to its database in the clear, may leave audit rows unkeyed and shares one password. Its first lines now say it is a local stack, name those three things and point to `operations/example-deployment`.
- **Removed:** `EHR_BIND_HOST`, which no page mentioned and which could publish that stack on a network. Every port is on `127.0.0.1` and no setting changes it; a check on every push holds the label and the ports. A machine that has the name set gets an unknown-setting refusal from the service run on the host.
- **Not done / not verified:** the three defaults are as they were, so that a first try still needs one password. A reverse proxy on the same machine can still put the stack on a network. The file and the compose project keep their names, since a new project name would leave an existing database volume behind. Whether production should start without an audit key is FH-12, not decided. The stack was not started; its settings were read back with `podman compose config`.

## 2026-12-26 — Hazard rows that described an earlier system say what is true now (NV-2)

- **Fixed:** H-001 said there was no merge, H-012 that HL7 had no listener and H-016 that there was no photo and that the allergy line was a placeholder. All have been built since. H-002 (no merge), H-015 (no clinical content exists) and H-044 (no queue or worklist) were stale in the same way and are corrected too.
- **Not changed:** no severity, likelihood, score or status, compared row by row; H-019 still says that an allergy's history has no screen, which is true.
- **Not done / not verified:** the other rows were searched for "no … yet" and the like, not read against the code one by one, so another may be stale. Nothing stops a row going stale again. No Clinical Safety Officer has read the new words.

## 2026-12-26 — The phone apps take the national number's identifier system from a setting (NV-5)

- **Changed (H-061):** both apps' banner and patient search had one country's system built in. It is now the deployment's setting: `EHRNationalNumberSystem` in the iOS `Info.plist`, `national_number_system` in the Android `deployment.xml`; absent or blank is the one used before. A number of another system is shown, compared and searched for exactly as written. Five new shared cases use a second country's system.
- **Not done / not verified:** the web UI, the matcher and the service still have one system built in (IO-19), and nothing checks an app's setting against the service. The iOS app reading its `Info.plist` has no test; the key was seen in the built app. No other country's check digit or way of grouping is known to the apps. No device, no clinical review.

## 2026-12-26 — Whoever merges two records is told who stays behind with the old one (AD-52)

- **Added (safety, H-020):** a patient's or a proxy's link does not follow a merge, and only they were told. The answer to a merge now has `access_not_moved`, and the merge page says it in words with a link to the page where they are linked to the record that stays. Nobody is named.
- **Not done / not verified:** the link is still made by hand, nothing reminds anybody later, and merges made before are not listed. The sentence in the other 26 languages is machine-written and read by no speaker. No clinical review.

## 2026-12-26 — Patient administration refuses a name with a lost character (FH-13, in part)

- **Fixed (clinical, H-012):** an accent sent as an escape in another set (`Si\XE2\n`) was accepted and stored as `Si�n`. The message is now answered `AE` and nothing is stored. [Details](modules/patient-administration-system/CHANGELOG.md).
- **Not done / not verified:** the record and patient administration still read a wrongly declared set by different rules (OQ-FH1). Names stored before are not looked for. Made-up messages only; no clinical review.

## 2026-12-26 — The HL7 feed reads the character set a message names (FH-11)

- **Fixed (clinical, H-012):** an accent sent as an escape in the sender's own set, such as `M\XFC\ller`, was accepted and stored as `M�ller`, over a right name too. Such a message now waits for a person and changes nothing.
- **Added:** messages in ISO 8859 (`8859/1` to `8859/16` in MSH-18) are read, and answered in the same set. They were all kept for a person before if they had an accent.
- **For whoever runs a feed:** a sender whose MSH-18 is wrong now has its messages with an accent refused (`AR`, kept), where UTF-8 text was read whatever MSH-18 said. [What to check](operations/hl7/README.md#the-character-set-fh-11).
- **To find what is there:** [`fh-11-lost-characters.sql`](operations/data-checks/fh-11-lost-characters.sql), a read-only query.
- **Not done / not verified:** East Asian sets, UTF-16 and text that switches set are not read. Patient administration follows a different rule (FH-13). Made-up messages only: no real sender, no real database and no clinical review.

## 2026-12-26 — Start the UI independently after the API passes its checks

- **Fixed** The Podman CI job starts only the UI at its second Compose call. The API is already healthy and the migration has finished.
- **Not verified** Reproduced with local stand-in containers. The full image startup check runs on GitHub.

## 2026-12-26 — Keep full names when an ADT message sends initials

- **Fixed (AD-66, H-016, H-021)** Matching initials and different field boundaries in a feed update preserve stored given names and the name gone by. An ambiguous explicit called-by value requires review. The read-only AC-11 check now lists earlier cases.
- **Not verified** Synthetic records only. No clinical review, live feed, production database check or repair of existing records. A different initial still counts as a correction.

## 2026-12-26 — Keep stored middle names intact in the identity editor

- **Fixed (AD-65, H-016)** The identity editor offers a stored middle name such as Mary Jane as one “Goes by” choice while the field is unchanged.
- **Not verified** The browser test stubs the API. No live service or clinical review. Registration and edited middle names still split at spaces.

## 2026-12-26 — Account for future and unusable readings (AD-64)

- Future entries block reassurance in glucose follow-up, medicine monitoring and feeding tube checks. An invalid standing reading prevents ruling out a fall. Known warnings still stand. Rheumatology adds `Problem::Future`.
- **Not verified** No clinical review or integration with the record. Decimal thresholds, airway signatures and acuity limits remain open in audit finding 26.

## 2026-12-26 — Three standalone rules handle incomplete evidence (AD-50)

- Laboratory results require both ordinary limits for Normal. Maternity charts report unmatched observations and refuse ambiguous parameter names. An early acknowledgement leaves a handover item outstanding.
- **Not verified** Synthetic tests only. No clinical review or integration with the record.

## 2026-12-26 - Keep a voice choice tied to the times read out (AD-63)

Patient administration now repeats the available times when the offer changes or expires. It keeps the original appointment until the caller chooses from the new list. The reply link and the move commit together. Carriers must echo the full menu state.

Tested with synthetic key presses. No live carrier call or review by a Welsh speaker.

## 2026-12-26 - Guard patient deletion and merge in patient administration (AD-62)

A23 visit messages are rejected. Only A29 can request deletion of an existing person by message. REST, FHIR and A29 refuse deletion during an open admission. An A40 with multiple pairs is refused before the first merge. Send one pair per message. Unsettled contact differences survive later merges. Staff review the combined profile, and the audit retains the earlier reviews.

The PAS has no outbound deletion publisher. Earlier deletions and partial merges have not been reconciled. Tests use a synthetic person service.

## 2026-12-25 - "NKDA" is no longer accepted as an active allergy (AD-61)

- **Fixed (clinical, H-018):** somebody could type `NKDA` or "none" as the substance, and the banner then showed it as an active allergy: it read as "no allergies" with nobody having stated that, and it stopped anybody from stating it properly. Such a text, only signs, and a code for "no value" or "no known allergy" are now refused on an active allergy, and the answer points to the statement of no known allergies.
- **To put right what is there:** an entry made before can still be ended or marked entered in error. [`ad-61-allergies-that-say-none.sql`](operations/data-checks/ad-61-allergies-that-say-none.sql), a read-only query, lists them. `NKDA` speaks of medicines only, so do not turn it into "no known allergies" without asking.
- **For somebody who writes through the API:** such a write now answers with a refusal where it was accepted.
- **Not done / not verified:** the words are English only. "Unknown" is still accepted (OQ-AD7). No clinician has reviewed the rule or its words, and the check was run on made-up records only.

## 2026-12-25 - Paediatrics: a dose is not worked out from a weight that is out of line (PED-7)

- **Changed (clinical, H-006 of that module):** the dose rule now asks for the last weight. A weight far from it, such as one with a slipped decimal point, gives no dose until somebody weighs again, and every dose says whether the weight was compared. [Details](modules/paediatrics/CHANGELOG.md).
- **Not done / not verified:** a first weight has nothing to be compared with. No clinician has reviewed this. The record does not use this module.

## 2026-12-25 - Three more modules of pure rules: anaesthetics, obstetrics and geriatrics; and a weight check in paediatrics

- **Added:** three small libraries on the terms of the other specialty modules: no clinical content, and what nobody asked or measured is Unknown.
  - [`modules/anaesthetics`](modules/anaesthetics/README.md) (`anaesthetics-safety`): how long somebody has gone without food and drink, and how much local anaesthetic they have had from everyone.
  - [`modules/obstetrics`](modules/obstetrics/README.md) (`obstetrics-safety`): the blood that a woman has lost, added up, and how far a pregnancy is from the one agreed due date.
  - [`modules/geriatrics`](modules/geriatrics/README.md) (`geriatrics-safety`): whether blood pressure falls on standing, and how much the medicines somebody takes add up to.
- **Added:** paediatrics was there already, so no second module was made. It has a new rule, `weight`: whether a child's new weight is in line with the last one, so that a slip of the decimal point is seen before a dose is worked out from it (PED-6, H-006).
- **Beside what was there:** obstetrics stands beside the maternity and neonatal module (early-warning charts), geriatrics beside gerontology (shares of deficits, what somebody can do), and anaesthetics beside the operating theatre module (checklist, counts).
- **Safety:** ten new hazards, none accepted or closed.
- **Checked:** 220 deliberate faults in the four libraries, 208 caught by a test and 12 that do not compile; none missed.
- **Not done / not verified:** no source was read, no clinician has reviewed any rule, and the record does not call them. The caller supplies every threshold, time, dose and table. The paediatric dose rule does not ask for the weight check. There is no service, UI or storage. The new line in the 27 translations of the skill is machine-written and no speaker has reviewed it.

## 2026-12-25 - Decision support: an allergy coded "unknown" is not taken for a substance (EN-5)

- **Fixed (clinical, H-005 of that module):** its allergy check took HL7's codes for "no value", such as `UNK`, for substances. An allergy with only such a code went unmentioned, and with the same code on the order it gave a false critical warning. Both are now reported as not compared. The same goes for a code of only spaces. [Details](modules/clinical-decision-support/CHANGELOG.md).
- **Not done / not verified:** a local code that means unknown is still taken for a substance. No clinician has reviewed this. The record does not use this module.

## 2026-12-25 - The name rules were tested by breaking them (QA-2)

- **Added:** three tests, for what 8 of 62 deliberate faults in the matcher's and the HL7 feed's name rules showed that no quick test noticed. All 8 are caught now ([mutation testing](docs/maintainability/mutation-testing.md)). No fault was found in the code, and nothing that runs changed.
- **Not covered:** the search by a given name (GN-3) and the screens were not tested in this way.

## 2026-12-25 - A search can be narrowed by a given name (GN-3)

- **Added (clinical, H-002):** the patient search has a box for a given name, first or middle, that narrows a search by family name, birth date or number. Alone it is refused, because it would list many people. `GET /api/patients`, FHIR R4 and R5 take `given`, and both phone apps' search requests can carry it.
- **So that nobody is missed:** a record with no given name is still found, except in FHIR. Where nobody is found, the page says to search again without the given name, because a nickname finds nothing.
- **Speed:** on 50,000 made-up patients on one busy machine, searches without a given name took as long as before; one with a family name and a given name took 110 to 140 ms, against about 43 ms without.
- **Not done:** the phone apps have no search screen yet.
- **Not verified:** no clinician has tried it, and no speaker has read the new sentence in 26 languages.

## 2026-12-25 - Records that lost a first name to a message can be listed (GN-7)

- **Changed (H-021):** the [data check for erased given names](operations/data-checks/ac-11-erased-given-names.sql) also lists a record whose first name went when a hospital message sent only a middle name, as could happen until today (GN-5). It listed only names lost from the end.
- **For a person:** each row needs somebody to judge it, because a sender may have dropped a name on purpose. Nothing is put back by itself; the version before holds the name.
- **Not verified:** it was run on made-up records only.

## 2026-12-25 - A middle name alone no longer loses the first name, or the patient (GN-5, GN-6)

- **Fixed (clinical, H-021):** a hospital message that sent only "Robert" for James Robert Smith took James off the current record. The message now changes nothing and waits for a person. Where the record says that he goes by Robert, it is taken and James stays.
- **Fixed (clinical, H-107):** a patient who refuses that their identity is shown, and who gave a middle name, got "no match", so staff could not add to their record. Any given name on record is now accepted, with the family name, birth date and number as before.
- **More for a person to look at:** a sender that always leaves the first name out has each message refused until somebody records the name the patient goes by.
- **Not verified:** no clinician or records officer has reviewed either rule, and no real sender was tried.

## 2026-12-25 - Middle names, and the name a person goes by (GN-1)

- **Added (clinical, H-016, H-021):** registration and the identity form have a box for the first given name and one for middle names, and a list, "Goes by", for the one the person uses. Where that is not the first, staff see it with the name: "SMITH, James Robert", "Goes by: Robert". So do both phone apps and the patient's own page. The rules are in [names](spec/patient-identity/names.md).
- **Unchanged:** what is stored. Middle names were always the given names after the first, as in FHIR; the page did not say so.
- **Added:** FHIR and HL7 v2 carry it: the name part qualifier "Call me", and "called by" (PID-5.15).
- **Changed, towards a person:** the matcher (0.13.0) also looks at this name for names that sound alike or are the wrong way round. It links nothing more by itself. "Robert Smith" and "James Robert Smith" with one birth date go to a person, as before.
- **Changed (HL7 feed):** several names in PID-5.3 become several middle names, and were stored as one.
- **Fixed:** a first given name of two words, "Mary Ann", typed at registration was stored as a first and a middle name.
- **Fixed, in a fuzz target only:** the matcher's fuzzing never set a multiple birth, because its letter was already in use (MB-1).
- **Not done:** a preferred name that is not a given name (OQ-GN1); a written "has no middle name".
- **Not verified:** no clinician, records officer or person who goes by a middle name has read it, and no speaker the words in 26 languages. No real HL7 sender that fills in PID-5.15 was tried.

## 2026-12-25 - A released migration cannot be edited (FH-6)

- **Added:** a test that fails when a database migration that a release carried is edited, removed, or has a new one numbered before it. A site's database would refuse every later upgrade. None had been: the 61 in service 0.3.0 on crates.io are the same here. It found one written before that release, left out of it, and numbered before its last one (`20261223000061`, faster views). A site upgrading from 0.3.0 runs it later than a new site does; both orders were run and gave the same schema, so it is a named exception.
- **Added:** raising the service's version fails that test until its new migrations are listed. The [release checklist](operations/release/checklist.md) says how.
- **Clinical risk:** none; nothing that runs changed.
- **Not done / not verified:** the list can still be edited by hand in the same commit, which a reviewer has to see. Patient administration, care pathway and the intensive care unit have no such test.

## 2026-12-25 - A carried suspicion has one place for changes (AD-57, H-054)

- When a replacement takes a suspicion, its source becomes read-only history. The chart points to the replacement when it is uniquely visible. A message to a patient or proxy can no longer rely on the old copy to say the patient was told.
- Deploy the service before the UI. The UI requires `carried_forward` on suspicion histories. On a historical copy, `open` is false without an outcome and writes return 422. A redirect alone leaves the suspicion in place.
- The rule follows the existing worklist provisionally. Clinical Safety Officer review is outstanding. The new translations are machine-written and unreviewed.
- No older records were changed or reconciled. Run the [read-only check](operations/data-checks/ad-57-carried-suspicions.sql) to find discrepancies. No screen creates a linked replacement yet.

## 2026-12-25 - The log says why nobody can sign in (UR-9)

- **Fixed:** when the API cannot fetch the sign-in service's keys, its log says so and why, an untrusted certificate for example. The library that fetches them always warned, and our log filter dropped the line, so every request was a 401 with no reason anywhere.
- **For operators:** if you set `RUST_LOG` or a filter of your own, add `axum_keycloak_auth=warn` to it.
- **Clinical risk:** none found; it shortens an outage in which nobody can open a record.
- **Not done / not verified:** no alert watches for the line. Tried with a real start of the service against a server whose certificate is not trusted, not against Keycloak itself.

## 2026-12-25 - Corrected: worklists need no mark for twins (MB-3)

- **Corrected:** the entry for MB-1 below says that worklists do not show which twin a patient is, as something still to do. Worklists name no patient: each gives a link or an id, so nobody can take one twin for the other there. The task is closed with nothing built, and the specifications say so.
- **Clinical risk:** none; no code changed.

## 2026-12-25 - Registration asks whether these are twins (MB-2)

- **Added (clinical, H-001):** a second newborn of one birth is shown the first as a possible duplicate. The page now says that this can be one person, or twins or more, and how to mark both. It fills in nothing, and registering anyway still needs a reason.
- **When:** the family name and the whole birth date are the same, the postcodes do not differ, the records share no national number, and at least one is not marked.
- **Clinical risk:** it lowers a known risk (H-001, H-020). A person entered twice sees the question too, and could be marked as a twin by mistake; a reason is then needed to undo it.
- **Not done / not verified:** no clinician or midwife has read the words, and no speaker the 26 translations. A program or a message that registers a baby is not asked. The other record is marked by hand.

## 2026-12-25 - Publish electronic-health-record-matcher 0.12.0

- **Published:** the patient matcher 0.12.0 on crates.io: which baby of a multiple birth somebody is (MB-1), and the family names of 0.11.0 (EAD-29), which was not published on its own. The service builds the same source by path, so nothing changes in it.
- **Not done / not verified:** the service and the domain crate are not published again: their last releases do not have this. No clinician or speaker has reviewed the matcher.

## 2026-12-25 - Twins, triplets and more (MB-1)

- **Added (clinical, H-001, H-020):** a patient's record can say whether they were born alone or are a twin, a triplet, a quadruplet and so on to nonuplet, and which baby they were. Staff read it with the name, "Twin 2 of 2": in the banner, the search results, the emergency page and both phone apps. [The rules](spec/patient-identity/multiple-births.md).
- **Changed decision:** two records that name different babies of one birth are not offered as duplicates and cannot be merged. Two babies both called "Baby", with one birth date and address and no number yet, could be merged by an administrator until now, and still can be where nobody recorded which is which.
- **Added:** changing or removing the mark needs a reason. Adding it does not. An order that cannot be true, such as triplet 4, is refused.
- **Added:** FHIR `multipleBirth[x]`, with HL7's extension for the number of babies, read and written. An HL7 v2 message fills an empty mark (PID-24, PID-25), and one that disagrees with the record waits for a person.
- **Changed:** the service builds the patient matcher (0.12.0) from this repository and not from crates.io. That also brings matcher 0.11.0's rule to the service: `O'Brien` and `OBrien`, or `Yıldız` and `Yildiz`, count as one family name (EAD-29). A change to the matcher's code now runs the service's database, FHIR and container jobs in CI.
- **Known now (UR-7):** the example deployment's job has passed on GitHub, in a run started by hand.
- **Clinical risk:** it lowers two known risks and brings one: a true duplicate whose birth order was typed wrongly on one record is neither offered nor mergeable until somebody corrects it. The refusal says why.
- **Not done / not verified:** no clinician, midwife or parent of twins has read the rules, and no speaker the words, which are machine-written in 27 tables. Nothing asks at registration whether this is a twin (MB-2). Worklists do not show the mark (MB-3). The patient's own page does not show it, and the API's answer to the patient does (OQ-MB1). A birth does not create the babies' records (MT-2). Nobody has looked at the banner on a phone.

## 2026-12-25 - The example deployment works on Linux (UR-7)

- **Fixed:** the example did not start on Linux. Its session store could not read its own key, because openssl gives a private key to its owner alone, and a Mac's shared folders let a container read it all the same. The nightly job's first run on GitHub found it.
- **Fixed:** the example's certificates did not name the authority that signed them, and a strict client, Python 3.13 or later among them, refused every connection. The check is now that strict with any Python.
- **Added:** `example.sh check` also looks at who can open the secrets, so that a Mac shows what Linux would refuse. When it cannot find the disk that holds the data, it says so, and no longer says that it "does NOT look encrypted".
- **Found (HO-11):** when the iOS job is cancelled with no log, GitHub had no macOS machine to give it. It happened on three of the last five nights. The app is then untested and the run fails, as it should.
- **Clinical risk:** none; the example is not for clinical use.
- **Not done / not verified:** tried on Linux inside Podman's own virtual machine, with images built on a Mac. The nightly job on GitHub has not yet passed. Nothing runs the iOS job again by itself.

## 2026-12-25 - The United Kingdom's safety rules, and an example deployment (UR-7, UR-8)

- **Added:** [the UK roadmap](spec/adoption/uk-roadmap.md): which rules apply, to whom, in what order, and who has to sign at each step. Beside it, [DCB0129 line by line](governance/clinical-safety/dcb0129-gap.md), from the standard's own text: of its 61 requirements this repository holds 2, has part of 21 and has nothing for 38. Most of what is missing is a person's or an organisation's to do.
- **Found:** DCB0129 asks the **manufacturer** for a Clinical Safety Officer of its own. The decision that each site names its own (OQ-2) answers only the site's standard, DCB0160. Who the manufacturer is, is OQ-UR1.
- **Added:** [an example deployment](operations/example-deployment/README.md) on one machine: TLS 1.3 from the browser and to every database, networks that do not reach the internet or each other's databases, secrets in files, a second factor for everybody, and copies encrypted for a key kept elsewhere. `example.sh check` signs in as a person would and tries each of those claims, beside things that have to work. Nightly in CI.
- **Fixed (UR-8):** the API can use a sign-in service whose certificate comes from a site's own authority. It trusted only public ones when it fetched the realm's keys, whatever the machine trusted, so every request was a 401 and no log line said why. The example found it. It now trusts the machine's authorities as well, or those in the file that `SSL_CERT_FILE` names.
- **Clinical risk:** none found in the fix. The roadmap says plainly that no hazard can be accepted until an officer is appointed; no hazard changed.
- **Not done / not verified:** no Clinical Safety Officer, data protection officer, regulatory adviser or security tester has read any of this. The rules of Wales, Scotland and Northern Ireland were not read. No feature has been judged as a medical device. The example does not encrypt the disk, does not keep identity apart from clinical content, runs on one machine, and has plain HTTP between the containers on it; its README lists the rest. The nightly job has not yet run on GitHub. The API still writes no log line when it cannot fetch the keys.

## 2026-12-25 - Matcher: branches that nothing could reach are gone

- **Changed, with no change in what it does:** two functions of the patient matcher, the check digit of a national number and the bracketed trunk zero of a phone number (`+33 (0)6 …`), had early exits that no input could reach, so no test could cover them. Both are shorter now. The old and the new phone rule were run side by side on 5,978,710 made-up strings and agreed on all; that comparison is not kept in the repository.
- **Added:** a test that a bracketed zero is kept where it follows no country code, since dropping it could make two different numbers one. It passes on the old code too.
- **Measured:** 98.98 percent of the lines of the matcher's `src/` are run by its tests (1,164 of 1,176), from 98.24. The floor in CI stays at 98.
- **Clinical risk:** none found: no score, threshold or decision changes.
- **Not done / not verified:** the new national number code was checked by its tests only, not side by side with the old. Not published to crates.io.

## 2026-12-25 - Vital signs as FHIR come a page at a time (AD-59, H-034)

- **Breaking, for a program that reads vital signs as FHIR:** `/fhir/R4/Observation` and `/fhir/R5/Observation` answer at most 500 readings a page, newest first, or `_count` if fewer. **Follow the next link to its end for the whole list.** Before, every reading came at once.
- **Fixed (clinical):** a history of more than 4 MiB as FHIR (the 4,502 readings of the test are) was an error in R5, and nothing the caller asked could help.
- **Added (clinical):** a page that is not the last says so in words as well as by its link. A next link stops working (409) once anything is written on the patient's vital signs, because a corrected time could move a reading to a page already read, and it would be missed in silence. The caller searches again from the first page.
- **Clinical risk:** H-034 has the fault, the controls and the test, and a new residual risk: a program that follows no links and does not read the warning takes the newest 500 for all. No score or status changed.
- **Not done / not verified:** no real partner's program was tried. A patient written on every few seconds can make a slow reader start again and again; nothing measures that. The application's own list (`/api/patients/{id}/observations`) is still whole, and so are the FHIR lists of allergies, problems and vaccinations, which are short.

## 2026-12-25 - Eight patient administration tests could pick today as their "day in the past"

- **Fixed (tests only):** each asks for what changed on a random day of its own, which could be any up to May 2027. When it was today, rows written by other tests were counted too, and CI failed on `0defae755`, a commit that did not touch the module. The failure was reproduced by forcing that day. The eight now share one helper, whose days end with 2023.
- **Not done / not verified:** the other database tests were searched for this pattern only, not for every use of chance. Two of these tests can still pick the same day as each other, as rarely as before.

## 2026-12-25 - Three reads that did more than they needed (AD-60)

- **Changed:** a chart, and a person's own records, ask the database whether there is a photo instead of fetching it. With a photo of 512 KiB that lookup went from 2.2 ms to 0.5 ms.
- **Changed:** a list of results looks up each result's signatures once instead of reading all of them for every result. With 5,000 signed results on one chart: 191 ms to 78 ms. With 100 there is no gain (3.4 ms and 3.8 ms).
- **Added:** migration `20261225000066_referral_replaces_index.sql`, an index for whether a redirected referral was replaced already, which read every referral there is. The audit measured 4.2 ms and 0.02 ms on 50,000 referrals; that was not measured again.
- **Tests:** the answers are the same for results that are signed, changed, withdrawn and unsigned; two people who replace one referral at once make one replacement; the check uses the index.
- **Not done / not verified:** the times are from an unoptimised build on a busy developer's machine, one patient, one reader. The full database suite was not run here. The index does not itself refuse a second replacement; a lock does, as before.
- **Clinical risk:** no change in what anyone sees, so no hazard changes.

## 2026-12-25 - A suspicion's history is read as it stood at one moment (AD-58, H-054)

- **Fixed (clinical):** `GET …/suspicion` read the versions, the outcome and the outcomes marked in error one after the other. A correction saved in between was shown in part: an outcome beside versions older than the one it ended, or as both current and in error. All of it is now read in one read-only transaction, as a list of results already was. Reading again showed the right answer, and nothing wrong was stored.
- **Clinical risk:** it lowers H-054, whose row now names the fault, the control and the test. No score or status changed.
- **Not done / not verified:** the browser was not tested here, and no screen changed. Finding 1 of [the audit](docs/audits/2026-12-25.md), two outcomes for one suspicion after a redirect, is still open (AD-57).

## 2026-12-25 - Two different care pathways were read as alike in four more ways (AD-56)

- **Fixed (clinical, in the care pathway module):** the duplicate check took a code of accents alone for a code, two conditions whose system or code holds a colon for one, and a blank or "unknown" condition code for a shared one; and it accepted weights whose sum is no number. Three of them come from [the audit of 25 December](docs/audits/2026-12-25.md). The [module's changelog](modules/care-pathway/CHANGELOG.md) has the detail.
- **Recorded:** the audit's other findings are AD-57 to AD-60 in [`tasks.md`](tasks.md). AD-57, two outcomes for one suspicion after a referral is redirected, needs the Clinical Safety Officer.
- **Clinical risk:** it lowers H-001 and H-002 of the module's own hazard log. The record does not use the module, so none of its hazards changes. No score or status changed.
- **Not done / not verified:** no real record with these faults is known, and pathways already merged are not looked for.

## 2026-12-25 - Eight more modules of pure rules, from dermatology to rheumatology

- **Added,** on the maintainer's request, one small pure Rust library for each, on the terms of the other specialty modules:
  - [`modules/dermatology`](modules/dermatology/README.md) (`dermatology-safety`): a mark on the skin compared with last time, and whether this is the place that was biopsied.
  - [`modules/ophthalmology`](modules/ophthalmology/README.md) (`ophthalmology-safety`): sight compared with last time, and the last check of a lens before it goes into an eye.
  - [`modules/gastroenterology`](modules/gastroenterology/README.md) (`gastroenterology-safety`): whether "nothing found" came from a whole examination, and whether a feeding tube may be used.
  - [`modules/cardiology`](modules/cardiology/README.md) (`cardiology-safety`): two blood samples compared for a change, and a medicine that must go on while a stent is new.
  - [`modules/endocrinology`](modules/endocrinology/README.md) (`endocrinology-safety`): a glucose reading and the check after a low one, and whether somebody may depend on steroid medicine.
  - [`modules/otolaryngology`](modules/otolaryngology/README.md) (`otolaryngology-safety`): whether somebody breathes only through an opening in the neck, and hearing compared with last time.
  - [`modules/neonatology`](modules/neonatology/README.md) (`neonatology-safety`): the age of a baby born early, and a limit that depends on the age in hours.
  - [`modules/rheumatology`](modules/rheumatology/README.md) (`rheumatology-safety`): the time between two doses of a medicine that is not taken daily, and the blood tests before the next supply.
- **The rule they share:** what nobody recorded is unknown, never fine. A mark that nobody could find is not gone, an eye that reads no letters is worse and not blank, "nothing found" needs a whole examination, steady blood tests taken too early say nothing, and an older good result does not stand in for the latest one.
- **Neonatology** does not repeat the maternity and neonatal module, which scores observations on a chart that the caller supplies.
- **In the checks:** the `mods` gates, CI, Dependabot, the hooks, the coverage floors and the censuses cover thirty-three modules now. A mutation run of the eight left one fault unnoticed, in a check that was not needed and is gone.
- **Clinical:** twenty-four hazards in the modules' own logs, none accepted or closed. The record does not call the modules, so no hazard of the record changes.
- **Not done / not verified:** no clinical content is built in, and no guideline was read: every limit, time, gap and table is the caller's, with its source. No clinician has reviewed the rules or the hazards. There is no service, UI or storage, and nothing is published to crates.io. The line added to the skill's 27 translations is machine-written and unreviewed.

## 2026-12-25 - Four more modules of pure rules: nephrology, physiology, kinesiology, immunology

- **Added,** on the maintainer's request, one small pure Rust library for each, with its own specification, hazard log and backlog, on the terms of the eleven specialty modules:
  - [`modules/nephrology`](modules/nephrology/README.md) (`nephrology-safety`): a rise in a kidney marker from somebody's own usual value, and when dialysis was last done in full.
  - [`modules/physiology`](modules/physiology/README.md) (`physiology-measures`): whether a measurement of the body can be used, and a fall in a value on standing up.
  - [`modules/kinesiology`](modules/kinesiology/README.md) (`kinesiology-measures`): a joint compared with the other side, and what somebody may not do yet.
  - [`modules/immunology`](modules/immunology/README.md) (`immunology-safety`): an allergy label that stands until it is removed for a reason, and defences weakened by treatment.
- **The rule they share:** what nobody recorded is unknown, never fine. A kidney result with no earlier one to compare with is not "no rise", a joint that hurt too much to test is not "alike", and a restriction or an allergy label holds until a named person lifts it. A word such as "unknown" is a blank here from the start.
- **The name:** the request said "kinesthesiology". It was read as kinesiology, the study of movement, and not as anaesthesiology.
- **In the checks:** the `mods` gates, CI, Dependabot, the hooks, the coverage floors and the censuses cover twenty-five modules now. A mutation run of the four left no fault unnoticed.
- **Clinical:** twelve hazards in the modules' own logs, none accepted or closed. The record does not call the modules, so no hazard of the record changes.
- **Not done / not verified:** no clinical content is built in, and no guideline was read: every limit, stage, gap and table is the caller's, with its source. No clinician has reviewed the rules or the hazards. There is no service, UI or storage, and nothing is published to crates.io. The line added to the skill's 27 translations is machine-written and unreviewed.

## 2026-12-25 - The local checks no longer test the published copy of a library

- **Fixed (`scripts/ci-local.sh`):** `cargo publish` builds its packed copy in the same folder as the source. Cargo then took that library for the source's own, so on the machine that published it the tests went on testing the published code, whatever was changed. The script now forgets such builds first, and a test holds it to that.
- **What it touched:** the patient matcher since 20 December, the billing library, and the vaccination and nutrition libraries, on one machine. Their tests have been run again on the source and pass. The checks on GitHub start from nothing and were not affected.
- **Not done / not verified:** `cargo test` run by hand after a publish still meets the old build; run the script first, or publish with `--target-dir`.

## 2026-12-25 - Five modules no longer take the word "unknown" for an answer

- **Safety fix (vaccinations, haematology, pharmacy, nutrition, histology):** these rules treat a blank as not known, but took a word typed in place of a blank for a real value. A person whose vaccine batch was written "unknown" was left out of a recall. Two samples of patients called "unknown" confirmed a blood group. An allergy list that says "unknown" was clear for every medicine, and for food. A specimen label and a request that both say "unknown" agreed. Each is now not known, as a blank is.
- **Clinical risk:** it lowers eight hazards in the logs of those modules, each with its test. The tests fail on the old code.
- **What uses them:** the record uses two of these libraries, vaccinations and nutrition, but not their recall, vial or food rules.
- **Looked at, not changed:** the decision support module's allergy check compares codes, not words.
- **Not done / not verified:** the list of words is short and English only, and each module has its own copy. Version 0.1.0 of vaccination-safety and of nutrition-safety on crates.io has the fault; 0.1.1 has the fix. No clinician has reviewed it.

## 2026-12-25 - Two people sent as "UNKNOWN" are not one patient

- **Safety fix (H-021):** the HL7 feed took any text in PID-3 for the sender's number of a patient. A sender that writes `UNKNOWN` for people not yet identified, as an emergency department may, had the second person written over the first: the name replaced, and the birth date, postcode and telephone added, unless both birth dates were known and differed. A word for no number, zeros only or a sign is now passed over with a warning and not kept, so each is a record of their own.
- **Safety fix (patient administration, FR-257, FR-259, H-23 of that module):** its HL7 v2 messages had the same fault. There a message whose only number is such a word is refused, as one with no number is.
- **Before upgrading:** a later message about somebody registered with no number waits for a person, as a possible duplicate. In patient administration nobody can be admitted by a message that says only `UNKNOWN`: give each unidentified person a number of their own.
- **To check on a system in use:** run [`h-021-words-for-numbers.sql`](operations/data-checks/h-021-words-for-numbers.sql), a read-only query that lists the patients who hold such a word, those whose record has had most family names first. A patient listed may be several people; every earlier version is kept.
- **Clinical risk:** it lowers H-021, which names the fault, the tests and what is left.
- **Run here:** the feed's database tests, one of which registers two such people and fails on the old code; patient administration's tests, with those that need a database.
- **Not done / not verified:** the list of words is short and English only. A made-up number other than these, given to several people, is still taken for one person. The query has run on made-up records only, and patient administration has none. No real sender has been tried.

## 2026-12-25 - An import no longer overwrites care pathways that have "N/A" for an identifier

- **Fixed (care pathway, data loss):** a word such as "N/A" or a dash, in place of an identifier or a code, was read as a value. In an import it was the key that says which pathway a row updates, so each such row overwrote the pathway of the row before, and the job ended as completed. In the duplicate check it made two pathways a certain match ([the module's changelog](modules/care-pathway/CHANGELOG.md)).
- **Looked at, not changed:** the record's own patient matcher trusts only numbers whose check digits are right, and passes over the known placeholders.
- **Clinical risk:** it lowers H-001 and H-007 of the care pathway module's hazard log. The record does not use that module.
- **Not done / not verified:** the list of words is short and English only. Pathways already overwritten or merged are not looked for; the audit trail has them.

## 2026-12-25 - Two different care pathways are no longer a certain match by their codes

- **Fixed (care pathway):** the duplicate check dropped every letter outside A to Z from a pathway's code, so two codes of one provider that differ in other letters were one code, and the two pathways a certain match. A code that is only a dash or spaces counted as a code, which could turn "Stroke pathway" and "Sepsis pathway" into a match. Both are fixed, in the module's matcher ([its changelog](modules/care-pathway/CHANGELOG.md)).
- **Found by:** a mutation run of that matcher: 286 changes, 19 not noticed, tests for the 15 that a caller could notice. The same run on patient administration's rules and HL7 reader, 1,613 changes, missed none ([results](docs/maintainability/mutation-testing.md)).
- **Clinical risk:** it lowers H-001 and H-002 of the care pathway module's hazard log, which name both faults and their tests. The record does not use that module, and its patient matcher has rules of its own.
- **Not done / not verified:** pathways already merged under the old rule are not looked for. No clinician has read the matcher's rules.

## 2026-12-25 - The small rule libraries notice a fault made on purpose

- **Added:** tests for 34 small faults that no test noticed, found by changing the code of 24 rule libraries in 1,372 ways, one at a time ([results](docs/maintainability/mutation-testing.md)). The code was right each time. Among them: body mass index was tried only at a height of 2 metres, where the square and the double are one number; "below" in the rules engine only at its limit; and the SOFA floor never at a pressure of 70.
- **Added:** `sh scripts/mutants.sh modules` makes that run again, in about eight minutes.
- **Added:** the same for revenue cycle management's library: 258 changes, six not noticed, tests for all six, and none missed after.
- **Clinical risk:** none: no rule changed.
- **Not done / not verified:** seven faults are left that no caller could notice, each listed with its reason. The services were not measured. That a test notices a change says nothing of whether the rule is the right one: no clinician has read them.

## 2026-12-25 - The shared sessions are tested on a real Redis

- **Added:** the gate `ui-session-redis`, in CI and in `scripts/ci-local.sh --fast` and `--full`: several copies of the clinician UI sharing sessions through a throwaway Redis (AD-13, H-025). The test existed and nothing ran it, and it is the only one that runs the two scripts Redis carries out. With either broken on purpose it fails.
- **Fixed:** `scripts/podman-redis.sh up` waited for ever when Redis did not start; it gives up after a minute, with Redis's log. The UI specification told the same rule twice, once with a script's wrong name; it is told once now.
- **Fixed:** the gate's port, `EHR_UI_REDIS_PORT`, was not among the names that may stand beside the service's settings, so the service would have refused to start in a shell that sets it; CI said so. The test that compares the names now runs in the quick local check too, so the next one is found before a push.
- **Changed:** two more test variables are no longer called `secret` (fluid and nutrition), which the code scan read as a secret written to a log. The words are made up. Three other alerts of that scan, on test keys and a test's message, are dismissed as used in tests.
- **Not done / not verified:** two whole UI processes behind one address, and a Redis that fails over, are still not tried. The care pathway module has tests that need a message broker or an object store, which nothing here runs. The sessions themselves did not change.

## 2026-12-25 - A test that an unattended page signs out

- **Added:** a browser test against a real Keycloak that leaves a patient's page alone until the idle limit has passed (H-025, CQ-8). The page empties itself, and the server refuses the next request, though the page looked again by itself every minute. Until now the test of that name was always skipped. With the rule broken on purpose, so that those looks count as activity, it fails.
- **Changed:** `scripts/try-it-browser.sh` also runs the two tests of the idle limit, which nothing ran before: last, on a second UI with a limit of 124 seconds. The gate `try-it`, nightly in CI, takes nearly three minutes longer.
- **Fixed:** the UI specification's paragraph on the idle limit, whose lines a merge had put out of order. The hazard log no longer says that no such test exists.
- **Not done / not verified:** the limit of 900 seconds itself is not waited for, and neither is a session kept in Redis. The nightly CI job has not run with this change yet. The rule and the page did not change.

## 2026-12-25 - Every gate run on one computer, and what that found

- **Run:** `scripts/ci-local.sh --full` at `63f8a20c3`, on macOS: the database, browser, mobile, FHIR validator, load and container gates among them. All but five passed; those five pass after the changes below.
- **Fixed:** a sign-in browser test (gate `try-it`, which CI runs only at night) pressed "Withdraw" twice to withdraw a consent, as the sibling project's page asks; the page here asks to confirm. The test changed, not the page.
- **Fixed:** the coverage gates find `llvm-cov` and `llvm-profdata` in rustup's pinned toolchain when the Rust in use has none (Homebrew's), through `scripts/rust-llvm-tools.sh`; and `rust-msrv` runs the oldest Rust with `rustup run`, which does not need cargo to be rustup's own.
- **Not done / not verified:** the first run left out the sign-in test for a refused HL7 message, which needs the listener (`EHR_MLLP_BIND`); the second had the listener on. The gates that passed the first time were not run again after the changes.

## 2026-12-25 - The unsafe case pack does not trip over its own patients

- **Fixed:** the pack (SM-4) made up patients at random, and when two in a run shared a birth date the service rightly asked whether they were one person, so the case could not be set up and counted as unsafe. CI hit it on 2026-12-25 (AL-5); about one run in a hundred would. No two in a run share a birth date now, and a test makes 2,000 runs against a fake to show it.
- **Looked at, not changed:** whether the matcher asks too often about people who share a birth date. Of 66 pairs of ordinary, different names, 3 went to review with no sex recorded and 4 with the same sex; the long invented names of the pack score much higher.
- **Not done / not verified:** a pack run again and again against one lasting service can still meet its own earlier patients. The 66 pairs are 12 names chosen by hand, not a validation of the thresholds.

## 2026-12-24 - fhir 5 and snomed 0.63

- **Changed:** the service and `modules/patient-administration-system` build with `fhir` 5.0.1 (its code generator left the library; its notes say that the FHIR model is unchanged), and the service with `snomed` 0.63.0. Dependabot's request for the service (#16) moved the lock file and not the manifest, so it could not build; this takes its place and that of #17.
- **Fixed:** the gate `pas-rust-test`, on a computer without cargo-nextest, ran tests side by side that set the time zone of the whole process, and failed most times. It runs them one at a time there. CI has nextest and was not affected.
- **Fixed:** the service's fuzz programs have a lock file of their own, which the first push of this change left behind; CI refused it. The quick local check (`--smoke`, so the pre-push hook) now asks whether the fuzz lock files of the service and the matcher are current.
- **Fixed (patient administration):** the daily copy of the audit log is refused from 00:00 to 00:05 UTC, and neither the message nor the runbook said so; a job set for midnight would have failed every night. Both say 00:05 UTC now. The rule itself stands (FR-252). A test that asked for the default day failed in those five minutes, as CI found; it names a day now.
- **Changed:** a variable in a vaccination test is no longer called `secret`, which the code scan read as a secret written to a log. The words are made up.
- **Not done / not verified:** the database tests of both services run in CI only. `fhir` 5.1.0 and `snomed` 0.66.1 are newer, but younger than the two days this repository waits. `snomed` 0.63 brings in a library for made-up data that nothing here calls.

## 2026-12-24 - Every alert has a test that it fires

- **Fixed:** five alerts could show a fraction of a message or a request ("2.142857142857143 messages refused"), because Prometheus works such a count out from samples. They say "About 2" now.
- **Added:** promtool tests that `EhrFeedRefusals`, `EhrUnauditedRefusals` and `EhrRateLimiterOverflowed` fire, stay quiet before, and clear after their window; the first had no test, the other two only a test of silence. A test in `tests/alert_rules.rs` now fails when an alert has no case that expects it to fire.
- **Not done / not verified:** `EhrFeedRefusals` still clears 15 minutes after the last refusal though the message goes on waiting; the runbook says so now. The number is rounded and can be a little high. Nothing was tried against a running Prometheus.

## 2026-12-24 - Eleven specialty modules of pure rules

- **Added,** on the maintainer's request, one small pure Rust library for each specialty, with its own specification, hazard log and backlog. Each holds the rules whose failure is quiet there:
  - [`modules/oncology`](modules/oncology/README.md) (`oncology-safety`): whether a cycle of treatment may start, and a lifetime dose.
  - [`modules/histology`](modules/histology/README.md) (`histology-tracking`): which specimen a slide came from, and whether a container is the one asked for.
  - [`modules/pathology`](modules/pathology/README.md) (`pathology-reports`): whether a report is complete, which version counts, and who read an older one.
  - [`modules/gerontology`](modules/gerontology/README.md) (`gerontology-assessment`): a share of deficits with its range, and a change in what somebody can do.
  - [`modules/psychology`](modules/psychology/README.md) (`psychology-measures`): a questionnaire's score, the answers that need somebody now, and a change between two scores.
  - [`modules/radiology`](modules/radiology/README.md) (`radiology-safety`): the questions before a scan, the side, and whether an urgent finding reached somebody.
  - [`modules/neurology`](modules/neurology/README.md) (`neurology-safety`): a time window from when somebody was last well, and an examination with parts nobody could test.
  - [`modules/virology`](modules/virology/README.md) (`virology-results`): what a negative test means, and a change in viral load.
  - [`modules/haematology`](modules/haematology/README.md) (`haematology-safety`): a blood group confirmed by two samples, and the last check of a unit of blood.
  - [`modules/gynaecology`](modules/gynaecology/README.md) (`gynaecology-safety`): whether somebody may be pregnant, and when screening is next due.
  - [`modules/urology`](modules/urology/README.md) (`urology-safety`): stents and catheters that must come out, and the other kidney before one is operated on.
- **The rule they share:** what nobody recorded is unknown, never fine. A question nobody asked is not a "no", a test taken too soon after contact rules nothing out, one blood sample confirms no group, and an answer about suicide is raised whatever the total of the questionnaire.
- **In the checks:** the `mods` gates, CI, Dependabot, the hooks, the coverage floors and the censuses cover twenty-one modules now.
- **Clinical:** 33 hazards in the modules' own logs, none accepted or closed. The record does not call the modules, so no hazard of the record changes.
- **Not done / not verified:** no clinical content is built in, and no guideline was read: every limit, window, list, table and questionnaire is the caller's, with its source. No clinician has reviewed the rules or the hazards. There is no service, UI or storage, and nothing is published to crates.io. The line added to the skill's 27 translations is machine-written and unreviewed.

## 2026-12-24 - Patient administration module at 0.56.0, and a test for two merges at once (AD-8, QA-2)

- **Changed:** `modules/patient-administration-system` takes in its project's release 0.56.0 (`0ca0789c`). A stay told late by HL7 v2 is recorded at the time it happened (PV1-44, PV1-45, EVN-6), not when the message arrived; a time that cannot be right is not used, and the acknowledgement says so. The project numbered that rule FR-281, so this copy's rule for a dashboard panel that could not be read is FR-282 now.
- **Added, from the sibling Electronic Patient Record project:** tests that two records cannot be merged into each other at one moment (H-020), that a wrong `EHR_BREAK_GLASS_REVIEW_HOURS` stops the service at start, and that an HL7 time with an odd time zone is no time. The code did all three already.
- **Fixed:** a browser test taken from the sibling did not say who the patient is, and the access page here changes nothing until it knows; and it pressed a second "Withdraw", where the page here asks to confirm.
- **Before upgrading the module:** check that systems which send ADT messages with no offset use the time zone in `PAS_TIMEZONE`: their times are used now.
- **Clinical:** H-020 has a further test as evidence. The record does not call the module, so nothing else of the record changes.
- **Not done / not verified:** stays already recorded with the wrong time are not changed. The sibling's test of its audit check was not taken: the check here is written another way and has its own.

## 2026-12-24 - What the sibling Electronic Patient Record project did since 21 December (EAD, ERV, SM-4, DX-5, AC-12)

Its 69 commits from `491d4dceb` to `186ecb6ca` were merged three ways with what was done here. Its task numbers `AD-` and `RV-` mean other tasks here, so they have an E in front ([list](tasks.md)). Where both had fixed one fault, one fix was kept.

- **Changed (clinical), what a program must know:** a consent or a care relationship with a first or last day needs `time_zone`, or it is a 422 (EAD-9). A second final version of a result is refused; an amended or corrected one is taken (EAD-25). A search for a birth date that cannot be read is a 400, and a search finds every record whose birth date may be the same day (ERV-20, ERV-21). `POST …/break-glass` takes no `Idempotency-Key` any more, and answers with the access that is open now (ERV-18). Emergency access ends at once when a review finds it inappropriate. Staff who are also a patient's proxy are treated as staff when they treat (ERV-22).
- **Changed (clinical), on the screens:** a chart stops showing what emergency access opened when it ends (EAD-21, ERV-3). The access page asks for the time zone of each day given, and says when a refusal or a relationship has lapsed or not begun (EAD-9, ERV-14). A refused problem list no longer blames the reader's role (EAD-3). The summary shows every reading taken at the newest time (ERV-19). Typing stays after a 409 (ERV-6), and work in one tab keeps the others signed in (ERV-2). Every form that adds an entry sends a key, so that a lost answer does not store it twice (OF-1).
- **Fixed (clinical):** the HL7 feed keeps what it cannot store, leaves a recorded sex alone when a message says unknown, and trusts neither a far-off time nor the number of a record merged away (EAD-6, EAD-7, EAD-10, EAD-11, ERV-10, ERV-11). "Not in the future" is judged by the day at the site (EAD-8). One blood sample entered twice is one collection (EAD-26). A FHIR patient does not give out a death that a refusal closes (ERV-7). A long list of possible duplicates keeps the likely ones (ERV-23).
- **Added:** sixteen cases of what must not happen, tried against a running service in CI ([unsafe cases](spec/clinical-safety/unsafe-cases.md)); a [data dictionary](spec/data-quality/dictionary.md) of every field a person writes, with the vaccination, nutrition and fluid fields of this project; three alerts for a service that is down, not watched or failing; reminders decided in batches. Migration `20261223000061_current_views_seek_more.sql` rebuilds seven current views and cannot be undone by rolling back.
- **Matcher 0.11.0 (source only):** family names that differ only in a separator, and Latin letters that Unicode does not take apart (`ı`, `ø`, `ł`), match fully, so more pairs can link by themselves. The service still builds the published version, so nothing changes in it yet.
- **Kept as it was here:** the clinician UI's session code, which refreshes one session in turn across servers; the parts of a chart that stay after a failed look; the check that a patient is known before access is changed; this repository's versions, lock files, build and release checks. **Not taken:** the release of the UI's container image, an issue opened for a failed night, and the sibling's own CI rules.
- **Clinical:** 30 rows of the hazard log were updated and none was added, accepted or closed. H-107 is now scored 15, not 12: the sibling scored the same hazard by its worst effect, an allergy nobody is told of.
- **Not done / not verified:** no clinician, lawyer or speaker has reviewed any of it; the new words are machine-written in 26 languages, five of them written here. Of the database tests, only those of the changed parts were run here; the rest, the browser suites and the containers were left to CI. No database with data in it was upgraded. The seven views were not timed again here.

## 2026-12-24 - Patient administration module at 0.55.0 (AD-8 to AD-11, AD-30 to AD-34, AD-47, AD-48)

- **Changed:** `modules/patient-administration-system` takes in what its own project did since the copy of 2026-12-22: releases 0.53.0 to 0.55.0, about 65 commits and the fixes of its audit (FND-1 to FND-129). Where both had fixed one fault, the project's fix is used, and the tests written here pass on it. The module's [changelog](modules/patient-administration-system/CHANGELOG.md) says what changes on upgrade, and which requirement numbers moved.
- **Kept, because the project does not have it:** a recurring series is refused when its clinician is booked or away (H-33), the dashboard says what it could not read (H-32), one connection error does not end HL7 v2 intake (H-31), five more languages, and the rustdoc gate. The first was found again by running this copy's tests on the project's code.
- **Clinical:** the module's hazards H-24 to H-33 were read against the new code and stay open. The record does not call the module, so no hazard of the record changes.
- **Before upgrading:** a database made by this repository's copy after 2026-12-23 has to be made again: its migrations 91 and 92 were replaced.
- **Not done / not verified:** the three fixes above were not sent to the project. Browser tests, containers and most of the database tests were left to CI, and no database was upgraded.

## 2026-12-24 - Fluid balance on the patient page (EM-4)

- **Added:** a section on the patient page, and on the page that adds to a record you may not see, to record what went in or came out, change it with a reason, or mark it entered in error. A period is added up when asked, for the times the reader gives: how far the numbers can be read comes first, then the numbers. An empty list says that this does not mean nothing went in or came out.
- **Clinical:** H-111 updated, still open. A nurse can now record and see entries.
- **Not done / not verified:** no clinician or nurse has tried it, and the 26 translations are machine-written. Only the newest ten entries are shown until the rest are asked for; the button says how many there are. No chart by the hour, no target or restriction, no day that starts at a set hour, no view for the patient or a proxy, no past-time page, and nothing from pumps.

## 2026-12-24 - The record keeps fluid entries, and adds up a period (EM-4)

- **Added:** what went in and what came out, on the shared versioned store: `/api/patients/{id}/fluid-entries`, with versions, security labels and reads as at a time, and `…/balance?from=&to=`, which adds up a period on each read by the rules below. A clinician, nurse or allied health professional records; a pharmacist reads.
- **Clinical:** H-111 updated, still open. When an entry is or may be withheld from the reader, the numbers say that they are partial. Migration 65 adds a table.
- **Not done / not verified:** no screen: nobody can record or see an entry in the clinician UI yet. No clinician has reviewed it. The patient and a proxy cannot read the entries. No target or restriction, no FHIR, and nothing from pumps. The same amount recorded twice counts twice.

## 2026-12-24 - The rules of a fluid balance (EM-4 and NF-6, in part)

- **Added:** pure rules for what went in and what came out of a person: an amount or why nobody measured it, and what the entries of a period amount to. A gap is never zero, a side with no amount has no total, and no period is called complete.
- **Clinical:** new hazard H-111, open.
- **Not done / not verified:** nothing stores or shows a balance: no table, route or screen. No clinician has reviewed the rules. The two limits that catch mistyping are ours. No target, no restriction, no day that starts at a set hour, and nothing from pumps.

## 2026-12-24 - Two crates published, and dependency updates

- **Published:** `vaccination-safety` 0.1.0 and `nutrition-safety` 0.1.0 on crates.io, because the service and its domain crate depend on them. Each page says that no clinician has reviewed it, and names its sources and their licences.
- **Changed:** the Lily pickers, calendar, Gantt chart and kanban board, and `vite` 8.4.5 (Dependabot #13, #14, #15). A property was renamed; no words changed. The clinician UI's unit test gate measures coverage wherever it runs, not in CI only.
- **Fixed:** a test of refused writes no longer counts the export worker's own audit row, seen once on a machine under heavy load.
- **Not done / not verified:** the service and the domain crate were not published: what they gained since 0.3.0 waits for the next release. The browser suites of the updated UIs were not run here.

## 2026-12-24 - The record keeps nutrition assessments (EM-3, in part)

- **Added:** what was weighed, measured, seen and judged about a person's nutrition on one day, on the shared versioned store: `/api/patients/{id}/nutrition-assessments`, with versions, security labels and reads as at a time. A weight or a height that is not there says why, and what nobody looked at is "not assessed", never "no". A clinician, nurse or allied health professional records; a pharmacist reads. A section on the patient page.
- **Added:** what the published GLIM criteria for malnutrition in adults say of each assessment, worked out by `modules/nutrition` on each read: met with how severe, not met, not covered (under 18), or unknown with what is missing. It names its source, and says that no clinician has reviewed it and that it is not a diagnosis. The report's definitions are shown beside the questions, word for word.
- **Fixed:** the coverage gate for the vaccinations module, and the FHIR validator test, which converted to R5 a resource that is served in R4 only.
- **Clinical:** new hazard H-110, open. Migration 64 adds a table.
- **Not done / not verified:** no clinician has reviewed the rules, the figures or the words, and the 26 translations are machine-written; the report's definitions stay in English on purpose. The warning on a change in weight above 60% is ours and from no document. No screening tool is built in (MUST needs its owner's permission), nor when an assessment is due, a comparison with the weights in the vital signs, criteria for children, diet orders, intake, feeding tubes, FHIR, a view for the patient or a proxy, or the past-time page. No container image was built here. The service now depends on two crates that are not on crates.io, so those must be published before its next release.

## 2026-12-24 - The record keeps vaccinations (RC-5)

- **Added:** doses given, doses not given with the reason, and that somebody established that there was none before, on the shared versioned store: `/api/patients/{id}/vaccinations`, with versions, security labels and reads as at a time. A clinician, nurse or pharmacist records; allied health professionals and the vaccinator view read. A section on the patient page. FHIR R4 `Immunization`, search only.
- **Added:** where the person stands in the UK's routine childhood schedule, worked out by `modules/vaccinations` from what is recorded here, when a deployment switches on the `uk` country pack. It says when it cannot tell, names its documents, and says that no clinician has reviewed the figures and that due does not mean safe.
- **Changed:** the vaccinator view also reads vaccinations. The summary page no longer says that this system has no place for immunisations. Pack settings are read as the service's other settings are.
- **Clinical:** new hazard H-109, open. Migration 63 adds a table.
- **Not done / not verified:** no clinician has reviewed the rules, the figures or the words, and the 26 translations are machine-written; disease names and the schedule's own text stay in English on purpose. Not built: import from a vaccination register, a search for a batch across patients, a view for the patient or a proxy, adult, travel and risk-group schedules, FHIR R5, the past-time page. No container image was built here. The service crate now depends on a crate that is not on crates.io, so that one must be published before the next release.

## 2026-12-24 - Published content in the vaccinations and nutrition modules

- **Added:** in `modules/vaccinations`, the UK's routine childhood schedule (14 diseases, for children born from 2025, and two single doses in adolescence), ten questions before a dose and the storage range, copied from the UK Health Security Agency's schedule and Green Book (Open Government Licence v3.0). In `modules/nutrition`, the GLIM criteria for malnutrition in adults (CC BY 4.0) and the rule that applies them. Every figure names its document, edition and the day it was read.
- **Changed:** a dose of a schedule has an age and an interval at which it counts and another at which it is offered, as the source has. Before, one number did both, and would have turned down doses that count.
- **Not done / not verified:** no clinician has checked a figure. MUST is not built in (its owner's permission is needed), nor the IDDSI texture scale (it allows no derivative work), nor how a feeding tube is checked (the alert read holds no figure). Nothing looks for a newer edition. One more hazard in each module's log, neither accepted.

## 2026-12-24 - Two more modules of pure rules: vaccinations, nutrition

- **Added:** `modules/vaccinations` (`vaccination-safety`: the next dose of a course, the questions before a dose, whether a vial may be used, and tracing a withdrawn batch) and `modules/nutrition` (`nutrition-safety`: a screening score, weight change, food against a diet order, intake against a target, and the check of a feeding tube). Each is one pure Rust library with its own spec, hazard log (seven and six hazards, none accepted or closed) and backlog, in the `mods` gates, CI, Dependabot, the hooks and the censuses, which now cover ten modules. What is not recorded is Unknown, never fine: a dose with no date, a question nobody asked, a meal nobody wrote down, a feeding tube nobody checked.
- **Not done / not verified:** no clinical content is built in: every schedule, question, tool, limit and method is the caller's, with its source, and none was read. No clinician has reviewed either. No service, UI or storage, and the record does not call them, so it still holds no immunisations (RC-5) and no nutrition assessment (EM-3). The line added to the skill's 27 translations is machine-written and unreviewed.

## 2026-12-24 - Every code-scanning alert is read and closed (AD-54)

- **Changed:** the 115 open CodeQL alerts are closed on GitHub, each with its reason. 100 are test code or test data. 15 are in production code, and the guard was read for each: request bodies are at most 2 MB and parsed into fixed types, webhook signatures are checked before parsing and a blank secret refuses every call, key sets come over TLS only, the export nonce is random. No code changed, as none was a fault.
- **Verified:** a CodeQL run on `8411e5fc1` afterwards, for Rust and JavaScript, left none open.
- **Not done / not verified:** this judges what CodeQL reports, not what it misses; the parts the audit did not read are still AD-55.

## 2026-12-24 - The four jsonwebtoken alerts are dismissed

- **Changed:** Dependabot alerts 1 to 4 (GHSA-h395-gr6q-cpjc) are dismissed as not reachable, with the reason on each. HO-7 had left them open. A test beside each verifier guards the reason.
- **Not done / not verified:** `jsonwebtoken` 9 is still in the build, because `axum-keycloak-auth` 0.8.4 needs it, and nothing now reminds us to look again but HO-7.

## 2026-12-24 - Care pathway: the lock file and one documentation link, after jiff and jemalloc

- **Fixed:** the service's lock file names the matcher's new allocator, without which every check with `--locked` stopped; and a documentation link to `Stamp` leads somewhere. No behaviour changes.
- **Fixed:** the service's time code uses checked arithmetic with its limits named, as the repository's rule asks (RCA-INT-4), with a test at both ends. The results are the same.
- **Changed:** the push hook runs `service-checked-arithmetic` when any Rust project changes. It reads the whole repository, but ran only when the record's service changed, so CI was the first to see this.
- **Not done / not verified:** the database tests run in CI, not here.

## 2026-12-24 - Care pathway moves to jiff and jemalloc; build profiles and one test program

- **Changed:** care pathway's service uses `jiff` for `chrono` and jemalloc for `mimalloc`, with its wire formats pinned by tests; its matcher demo uses jemalloc on musl. Care pathway's integration tests share one program where they can, with a test that no file is undeclared. Every module manifest has the record service's dev and mutants profiles. The root skill's locale file counts are corrected.
- **Changed behaviour (care pathway):** an enrolment dated 9999-12-31 is refused with a 422, and a leap second reads as `:59` (its `CHANGELOG.md`).
- **Not done / not verified:** care pathway's database tests were not run locally, and no container, musl or Windows build was made; CI runs the database tests. `chrono` is still pulled in by a test dependency and by the optional `fluvio` feature.

## 2026-12-23 - The audit of 2026-12-22 is assessed into tasks and deleted

- **Changed:** what each finding did, and what is left of it, is now in tasks AD-1 to AD-48. The leftovers that nothing tracked are tasks AD-49 to AD-55, in order of priority: first, a report of what the fixed faults had already stored. The report itself is in git history.
- **Not done / not verified:** none of the new tasks is begun.

## 2026-12-23 - The secret scan passes the Indonesian text

- **Changed:** the secret scan took a sentence of care pathway's Indonesian interface for a key. It is listed in `.gitleaksignore` with the reason.
- **Not done / not verified:** the rest of the history was scanned by CI, which found nothing else.

## 2026-12-23 - Update pass: a gate against ring for TLS, the older audit, small fixes

- **Added:** the gate `docs-crypto-providers` fails when any manifest chooses `ring` for TLS (SE-12).
- **Changed:** the audit of 2026-11-30 is assessed into NV-1 to NV-5 and deleted. Care pathway's test database is Postgres 19, as CI's was; its service `AGENTS.md` is under 40k. Every module toolchain lists `llvm-tools`.
- **Not done / not verified:** the gate reads manifests only, and no module's connections were measured. The care pathway database tests were not run on the changed compose file. NV-1 to NV-5 were checked by searching, not by running.

## 2026-12-23 - Care pathway: tests for refused saves on the board page

- **Added (tests):** a segment with its waste, end and optional fields; a segment and a clock change that the service refuses; stopping the clock; a screening score under its threshold. Svelte 5.63 counts 11 more branches in the same source, which put this app under its floor of 64 percent. The floor is unchanged.
- **Not done / not verified:** dragging a card on the board is still not covered by a unit test.

## 2026-12-23 - Publish domain 0.4.0, service 0.3.0, revenue-cycle-management 0.2.0 and matcher 0.10.2

- **Changed:** `electronic-health-record-domain` 0.3.1 to 0.4.0, `electronic-health-record` 0.2.1 to 0.3.0, `revenue-cycle-management` 0.1.1 to 0.2.0, and the clinician UI to 0.3.0 with the service. Each library breaks the interface of its last version (`cargo semver-checks`). The notes, with what to do before upgrading, are in the [service's](electronic-health-record-service-with-rust/CHANGELOG.md) and the [billing library's](modules/revenue-cycle-management-service/revenue-cycle-management/CHANGELOG.md) changelogs.
- **Changed:** the matcher is 0.10.2, for its conflict sentences in five more languages and more regions; no score or decision changes. The service still builds 0.10.1, because a release must be two days old before it is used here, so its conflict sentences are in English in those languages until then.
- **Unchanged:** the patient administration and care pathway crates on crates.io belong to other repositories and are not published from here.
- **Not done / not verified:** no git tag, GitHub release or container image was made. Known faults that wait for a person (AD-1, the rest of AD-17, AD-24) are in this version, and its notes say so.

## 2026-12-23 - Dependency updates in every project

- **Changed:** pull requests 9 to 12 are merged. Every Rust lock file takes the newest compatible versions (`axa` 0.27.1, `tokio` 1.55.0, `snomed` 0.62.1, `er7` 0.5.4, `tonic` 0.14.11 among them), and the six web apps take theirs (`svelte` 5.63.0, `vite` 8.4.5, `@playwright/test` 1.66.1). Each was at least two days old, but for the Lily packages, which have an exception.
- **Not taken:** `axa` 0.28, `snomed` 0.65 and `fhir-r4` 4.3, which are hours old, and TypeScript 7 and the newer Lily pickers, which are larger changes. Pull request 8 is for a directory that has been renamed; 9 brings the same update.
- **Not done / not verified:** run here: the record service's lint and its tests without a database, and each web app's lint, type check, unit tests and build. The other projects, and every database and browser test, were left to CI. The release notes were not read.

## 2026-12-23 - Turkish, Thai, Estonian, Finnish and Icelandic, and fourteen locales in all

- **Added:** `tr-001`, `th-001`, `et-001`, `fi-001` and `is-001` with their regions `tr-tr`, `th-th`, `et-ee`, `fi-fi` and `is-is`, and the regions `da-dk`, `da-gl`, `ur-in` and `ur-pk` (the last two right to left), in the web UI, the matcher's conflict words, the service's fixed sentences, both mobile apps, `locales/` and the skills (the five languages). 66 locales in all. A region reads its language's words unchanged.
- **Changed (tests):** counts follow the new set; the mobile tests use Polish where they used Turkish as a language with no words; a few words that are the same as English in Turkish, Estonian and Icelandic are listed as such.
- **Not done / not verified:** every translation is machine-written and no speaker or clinician has read any of them (H-051). No screen was looked at in these languages, no browser or mobile test or build was run, and Thai line breaking and the Thai calendar were not considered.

## 2026-12-23 - The audit's plan, tasks and open questions join `main`

- **Added:** from the branch `audit-2026-12-22`: tasks AD-1 to AD-48, plan.md §49, [the rules the audit asks for](spec/corrections.md) and open questions OQ-AD1 to OQ-AD6. Forty-one tasks are ticked from the audit's own record of what was fixed; two are done in part and five wait for a person.
- **Changed on the way in:** the branch called faults unfixed that have been fixed since, so those notes were left out.
- **Not done / not verified:** the acceptance lines were written before the work and were not each checked again.

## 2026-12-23 - The lint gates compile the fuzz programs without a lock file where git has none

- **Fixed:** the check added earlier today failed in CI for care pathway and patient administration. It asked for lock files that those modules leave out of git on purpose, and which were on the machine it was written on.
- **Run here:** both gates, with those lock files moved away first.
- **Not done / not verified:** without a lock file the check takes the newest allowed version of each dependency, so a bad release could fail it with no change here, as it could already fail the nightly fuzz job.

## 2026-12-23 - The three services have a coverage floor with their database tests (AD-43, in part)

- **Added:** `scripts/coverage-database.sh` fails under 95 percent of lines for the record's service, 93 for patient administration and 92 for care pathway. The first figures, from a run of all CI jobs by hand, are 96.21, 94.35 and 92.86. Without its database tests the record's service showed 58.
- **Not done / not verified:** the floors rest on one measurement, and the job runs nightly or by hand, so a push that lowers a figure is seen the next morning. In that run one database test of the record's service failed (fixed today). None of the three is at 99 percent.

## 2026-12-23 - Two faults that only the nightly CI run would have shown

- **Fixed (a test):** the test that patient search reaches an index failed in a run of all jobs by hand. On a table of a few dozen rows with fresh statistics PostgreSQL prefers the primary key, which the test had not ruled out. It does now, and still fails when the identifier index is dropped. Patient search itself was not at fault and did not change.
- **Fixed (a document):** tutorial 5 quoted the end of the answer of `GET /api/me/patients` as it was before a replaced record is named there (AD-23, earlier today).
- **Not done / not verified:** the tutorial was not run again here; the nightly run does that.

## 2026-12-23 - The fuzz programs compile on every push

- **Fixed:** care pathway's fuzz program for merges had not compiled since the merge took the two records' ids (AD-48, earlier today), so the nightly fuzz job for that service would have failed before it fuzzed anything. A run of all jobs by hand found it.
- **Added:** the lint gates of the matcher, the service, patient administration and care pathway also compile their fuzz programs.
- **Run here:** the three fuzz programs of the care pathway service for 15 seconds each, with nothing found; the four gates; the merge gate fails without the fix.
- **Not done / not verified:** compiling is not fuzzing, which stays nightly. The program does not make relationships or tags, which a merge now keeps too.

## 2026-12-23 - Svelte files are measured in two web apps (AD-43, in part)

- **Added:** the coverage of the clinician UI and care pathway counts `.svelte` files, each with a floor just under what was measured: 44 percent of lines and 30 of branches (measured 44.65 and 30.93), and 90 and 64 (91.14 and 65.11). The floors for `.ts` files are unchanged and now apply to those files alone. Each floor was seen to fail when set too high.
- **Not done / not verified:** these figures count unit tests only. Browser tests open many of the pages that read 0, and nothing measures what they run. In the patient administration, decision support, intensive care and revenue cycle apps no unit test loads a `.svelte` file: measured, 0 percent, with no floor. No test was added here.

## 2026-12-23 - Codefloe replaces Codeberg

- **Changed (maintainer):** Codeberg is no longer a mirror. `main` goes to GitHub, GitLab and Codefloe, which already had every push. `AGENTS.md`, the release and incident runbooks, the pre-push documents and the hook's tests say three mirrors, and HO-10 is closed.
- **Kept:** earlier entries here and in the task lists that record what happened with Codeberg, and links to other projects that are there.
- **Not done / not verified:** the push address is a setting of each clone, so another clone must drop it itself: `git config --fixed-value --unset remote.origin.pushurl <the Codeberg address>`. Nothing was looked for or deleted on Codeberg.

## 2026-12-23 - Care pathway: three saved queries that nothing used are gone

- **Removed:** three files in the service's `.sqlx` folder, left behind when their statements changed (AD-38 left two of them). The maintainer approved the deletion.
- **No behaviour changed.** The service, its tests and every feature compile offline from the 152 files that stay.
- **Not done / not verified:** the database tests were not run here for this; CI runs them.

## 2026-12-23 - CI keeps the Android job's downloads between runs

- **Changed:** the Android job caches Gradle's downloads, as every other job caches its own. It fetched them all again on each run, and Maven Central refused one with "Too Many Requests", which failed the run of `58afe579f`.
- **Not done / not verified:** a cache is filled only by a run that passes, so the next run still fetches everything. The Android system image that Robolectric fetches for itself is not in this cache.

## 2026-12-23 - The mobile apps' tests have a coverage floor (AD-43, in part; H-061)

- **Added:** both mobile test gates fail when the tests run too few lines: iOS 98 percent (measured 99.8), Android 97 for its rules (98.7) and 98 for its screens (100). `scripts/check-mobile-coverage.py` reads the reports of `swift test` and JaCoCo.
- **Tests:** Android: the app opens on the home screen, its window refuses screenshots, and Arabic is laid out right to left (the last two each failed with their line removed). iOS: the home screen renders in Arabic, which does not check where things are. Both: a region of three digits (`es-419`), a Chinese tag with another script, and a `Link` header with two links or a broken one.
- **Removed:** two things that nothing called: iOS's `HomeView(strings:)`, which would have shown Arabic left to right, and `preferred` in both apps.
- **Corrected:** both guides and H-061 said that the cover over the app's picture in the list of recent apps was not built. It is, in both. H-061 stays open.
- **Not done / not verified:** the iOS app target, with its cover, is not measured and has no test. JaCoCo counts a line that always throws as not run. Nothing was tried on a device.

## 2026-12-23 - Dependencies that nothing used

- **Removed:** `toml` from the record service's own crate (its domain crate uses it and keeps it); `regex`, `validator` and `aws-credential-types` from the care pathway service. No package left a lock file: all four still come in through other crates.
- **Changed:** care pathway's `mimalloc` is a dependency of a musl build only, the one that uses it, and its matcher's `serde_json` is for tests only. The service asks for exact JSON numbers itself, so it does not depend on the matcher for them.
- **Kept, though `cargo machete` names them:** `rustls-webpki` (used as `webpki`) and `keycloak-reqwest` (there to choose the TLS provider).
- **No behaviour changed.**
- **Not done / not verified:** no musl build was made here; `cargo tree` for that target lists `mimalloc`, and for this one does not.

## 2026-12-23 - Care pathway: a test that the jsonwebtoken advisory is not reachable

- **Added:** the care pathway's copy of `authentication-verifier` has the test that the record's service has had since 2026-12-20: a token signed by the realm, whose `nbf` or `exp` is text, null or a fraction, is refused. `jsonwebtoken` 9 skips such a claim (GHSA-h395-gr6q-cpjc, four open Dependabot alerts); the strict policy of `axum-keycloak-auth` refuses it. With that library's legacy policy the test fails.
- **No behaviour changed.** The alerts stay open: the newest `axum-keycloak-auth` on crates.io, 0.8.4, still asks for version 9.
- **Not done / not verified:** no token from a real Keycloak was tried; the test signs its own. The original of this library, in another repository, was not changed.

## 2026-12-23 - A page's first requests carry the purpose the clinician chose (AD-17, in part; H-006)

- **Fixed (privacy, clinical):** a clinician who had chosen Treatment and then opened or reloaded a page sent its first requests with no purpose: the patient's record, their needs, their treatment refusals and the answer about a death among them. The API took these as Operations, so the access log, which the patient can read, said Operations, and a refusal limited to treatment did not apply to them.
- **Fixed:** in a browser that blocks storage, reading the choice and keeping it each raised an error in the page. Neither does now, and the choice holds until the page is reloaded.
- **Hazard:** H-006 has the control, and what is left.
- **Run here:** the two new browser tests, of which the first fails on the old code, the other browser tests about purpose and emergency access, 1,010 unit tests, lint and type checks. The rest of the browser tests are left to CI.
- **Not done / not verified:** earlier rows of the access log that say Operations are not corrected. Whether a clinical read must declare treatment, or a refusal for any purpose the role could claim should apply, is for the privacy lead: until then a refusal limited to treatment does not stop a clinician who leaves the purpose at Operations.

## 2026-12-23 - Every web app has a coverage floor, and the services are measured with their database tests at night (AD-43, in part)

- **Added:** `@vitest/coverage-v8` (5.1.2, which two web apps had already) in the care pathway, decision support, intensive care and billing web apps, with a floor on the lines and branches of their `.ts` files: 90 and 83, 93 and 89, 96 and 94, 97 and 90.
- **Fixed:** the patient administration web app had a floor of 95 that its gate never applied. It does now (97.3 percent measured). The clinician UI's floor is 98 for lines and 94 for branches (they were 90 and 84).
- **Added (tests only):** the server side of the pages of the decision support, intensive care and billing web apps, which only browser tests had run: a field with a mistake sends nothing, an outage says so and is never a result, and no page is kept by the browser.
- **Added:** a nightly CI job, `coverage-db`, measures the record service, patient administration and the care pathway service with their database tests (`scripts/coverage-database.sh`). It has no floor until a few nights have given a figure.
- **Clinical risk:** none: no code that runs in a service or a page changed.
- **Run here:** the unit gates of all six web apps, with lint and type checks for the four that changed, and `coverage-database.sh cpw` with only the database tests about FHIR.
- **Not done / not verified:** the nightly job has not run: a full run of the database tests is left to CI. The record service's build with coverage is large and may not fit on a hosted runner. No figure counts a `.svelte` file. The mobile apps have no coverage tool.

## 2026-12-23 - Nineteen module crates have a coverage floor, and tests for refusals that no test ran (AD-43, in part)

- **Added:** gate `coverage-modules`: a floor on the lines run in each module crate whose tests need no database, just under what was measured. Thirteen of the 19 are at 99 percent or more. CI runs it in the coverage job, and `ci-local.sh --full` too.
- **Changed:** the matcher's floor is 98 (it was 95; 98.54 measured) and the record service's, without its database tests, is 58 (it was 50; 58.85 measured).
- **Added (tests only):** what the measurement showed had never run. In the policy: two roles together do exactly what either does, over every pair of roles, resource and action; before this, a doctor who is also a patient could have lost access and no test would have failed. In decision support: "confusion", "voice", "pain" and "unresponsive" are each read and scored 3 in NEWS2, a reading given as a limit is not scored, another patient's order or allergy stops the answer, and feedback that could not be written is not called stored. Also refusals in the rule engine, the metric registry, implants, SOFA, CAM-ICU, the observation chart, the emergency clock and the claim check.
- **Clinical risk:** none: no code that runs in a service changed, and no new test found a fault.
- **Run here:** the tests of the crates changed, the three coverage gates, and clippy on the record service. The policy test was seen to fail on each of two faults put in on purpose.
- **Not done / not verified:** the record service with its database tests, patient administration and the care pathway service are still not measured in CI. Four of the six web apps and both mobile apps have no coverage tool, and the clinician UI's figure leaves out its `.svelte` files. A line that ran is not a line that was checked.

## 2026-12-23 - Lists across patients ask the database once, and the search for clashes holds no lock (AD-47, record service)

- **Changed:** the lists of overdue checks, waiting death reports and disclosures due a look found the surviving record of each row with a query of its own, up to 51 (and more for the overdue checks, which also asked about a death for each). Each list now asks for all of them at once.
- **Changed:** `GET /api/patient-links/clashes` asked for each group and each record in it, for up to 500 groups, while no merge could happen. It now reads all of them in one statement and takes no lock, so neither waits for the other.
- **Changed:** the reminder sender read every open task. It now reads only those with a reminder that has come and is not decided.
- **Clinical risk:** none seen: what the lists show is the same.
- **Run here:** the 51 database tests about merges, these lists, tasks, deaths and disclosures. Two are new: one gives each list a record at the bottom, middle and top of a chain of merges (it passes on the old code too), and one looks for clashes during a merge (it fails on the old code).
- **Not done / not verified:** nothing was measured, on a large record or a small one, and no test counts queries. The search for clashes now holds up to 500 groups in memory. The reminder query still looks at every open task inside the database.

## 2026-12-23 - The changelog is split by month (AD-46)

- **Changed:** this file was 1.2 MB, too much to read at once. It now holds December only (0.4 MB); November and October have files of their own beside it, `CHANGELOG-2026-11.md` and `CHANGELOG-2026-10.md`. No entry was changed or lost: the lines of the three together are those of the one before.
- **Added:** `scripts/split-changelog.py` moves the entries of ended months, with a test in the links gate. Someone has to run it each month; nothing fails when nobody does.
- **Clinical risk:** none: documents only.
- **Not done:** `tasks.md` (0.57 MB) stays one file. Its finished tasks stand in the same sections as the open ones and are referred to by them, tasks are found by their id, and a split by year would move nothing, since all of it is from 2026-10 on. December's part is still too long for one read.

## 2026-12-23 - A nurse can use the page for adding to a record they may not see (H-107)

- **Fixed:** a nurse, pharmacist or allied health professional who confirmed a patient on `/patients/add` was then told that the page is forbidden. The service said that they may write only to somebody who may change an identity. It now says so to whoever treats the patient and may record care, as the confirmation itself does. What they may read and write is unchanged.
- **Fixed:** the database test of the confirmation counted rows left by earlier runs, so it failed when run twice on one database.
- **Clinical risk:** **Yes (H-107), it lowers it.** Before this, those staff could not record on the screen what they learnt from a patient who refuses that their identity is shown.
- **Not done / not verified:** the browser tests supply the service's answer themselves, so they could not see this; no test drives the real page against the real service as a nurse. The sibling project's session found both faults.

## 2026-12-23 - Whoever refuses disclosure is told that staff can still write (DR-13, in part)

- **Added:** the form that records a refusal says what to tell the patient: it stops people from looking, staff who treat them can still write, and what they write is closed to the same people. It then asks whether the patient was told, and has to be answered. A refusal in force where they were not told, or where it was not said, is shown so, with a button to record that they now were. The API keeps the answer as `writing_explained` on the consent.
- **Added:** on My record the patient reads the same words above their own refusals in force.
- **Before upgrading:** nothing is needed. A program that records a refusal may send `writing_explained`; when it does not, the refusal reads "not said".
- **Clinical risk:** **Yes (H-107).** A patient who knows that a refusal does not stop the record from being kept may refuse less, or tell staff what matters. The answer decides nothing.
- **From** the sibling project's commit `2f2e90a96`.
- **Run here:** the 15 database tests about consents, refusals and the outbox's refusal, the service's lint, unit and route checks, the interface's checks and 1,010 unit tests, and 106 browser tests that touch refusals and My record. The other database, browser and load suites were left to CI.
- **Not done / not verified:** No example for the kinds of record chosen. Nobody is asked to go back to patients who refused before today; their refusals say that it is not recorded. The page cannot know that the words were said, only that somebody answered yes. A proxy is not shown the patient's refusals. The words are machine-translated and unreviewed, and no patient, privacy officer or Clinical Safety Officer has read them. The nightly test against a real Keycloak was changed and not run.

## 2026-12-23 - An entry written by somebody who could not see the record says so (H-108, DR-14)

- **Added:** when staff write while the patient's refusal keeps them from reading that kind of record, the service marks that version. Whoever reads it later is told that its writer could not see the record and that it may repeat or contradict what is there: `written_unseen: true` in the API, a `meta.tag` in FHIR, and a line on the patient page and in its banner. The writer is not asked and cannot leave it out. The next version written by somebody who can see the record has no mark.
- **Added:** `ehr_unseen_writes_total` counts these versions by kind, never by patient, and measure M-19 is about them.
- **Changed:** somebody who may not read a patient's allergies and states that none are known was refused when an active allergy was recorded, which told them that there is one. The statement is now kept and marked, and the summary still puts an active allergy above it.
- **Before upgrading:** migration `20261223000062_unseen_writes.sql` adds a table and cannot be undone by rolling back.
- **Clinical risk:** **Yes (H-108, H-006).** A reader is warned about an entry that may be a repeat, a contradiction, or an old address. A "none known" stated unseen can now stand beside an active allergy, as a marked statement that the summary overrules.
- **From** the sibling project's commit `4a0489f54`, fitted to this one: here several audit rows are written at once, and a mark is made only for a write that is allowed.
- **Run here:** the 77 database tests about refusals, allergies, entries, races, metrics and the audit trail; the service's lint, documentation, unit and route checks; the interface's lint, type checks and 1,002 unit tests. One check of 2026-12-23 that expected the refusal described above now expects the kept statement. The full database, browser and load suites were left to CI.
- **Not done / not verified:** the mark is not in lists across patients, exports, events or HL7 messages, nor on older versions in an entry's history. Labels, photos, sign-offs, suspicions and messages from a feed have none, and nothing written before today has one. The writer is still not told that the same thing is already recorded, and nobody is asked to check a marked entry. The words are machine-translated and unreviewed. H-108 stays open: no Clinical Safety Officer has reviewed it.

## 2026-12-23 - Every action in the workflows is pinned to a commit (AD-46)

- **Changed:** the 138 uses of 13 actions in `ci.yml` and `release.yml` named a tag, or for `dtolnay/rust-toolchain` a branch, which its owner, or whoever takes over the account, can move to other code. Each now names the commit the tag pointed to today, with the version beside it.
- **Added:** `scripts/check-gates.py` fails on a tag, a branch, or a commit with no version beside it, in any workflow at the root.
- **For Dependabot:** it moves the commit and the comment together. It does not touch `dtolnay/rust-toolchain`, as before, so somebody has to move that one by hand.
- **Not done:** nobody read the code of the 13 actions; the pin keeps what was used until now.

## 2026-12-23 - A push no longer waits half an hour for one check (AD-46)

- **Changed:** CodeQL for Rust took 30.6 of a run's 31 minutes. It now runs every night, by hand, and in the release workflow before the image gets its tag, not on each push. `cargo deny` is one job (`scripts/cargo-deny.sh`) for all 23 crates and workspaces, not 23 jobs, and it names each one that fails. A new crate is found by its `deny.toml`.
- **Fixed:** the hazard logs of the intensive care unit, the eight small modules and care pathway were not checked when they changed alone. The docs job, which every push runs, now checks them.
- **Moved:** the audit of 2026-11-30 is in `docs/audits/` with the newer one.
- **What this gives up:** a fault that only CodeQL finds in Rust code is now seen the next morning, and the release job fails when the analysis fails, not when it finds something: read the alerts before tagging.
- **Run here:** `cargo-deny.sh` with the version CI uses (0.22.2): all 23 pass, in half a minute. The workflow, release and docs gates. **Not run:** the release workflow, until a version tag; the time saved is not measured yet.
- **Not done yet:** actions are pinned by tag, not by commit, and `CHANGELOG.md` and `tasks.md` are not split.

## 2026-12-23 - A page to add to a record you may not see (DR-20, H-107, H-108)

- **Added (clinical):** `/patients/add`, for a patient who is with you and whom no search finds because they refuse that they are shown. You type the four parts as the patient says them, and are told match or no match. On a match the page repeats what you typed, shows nothing of the record, and offers the forms to record an allergy, vital signs, a problem and nine other kinds of entry. The search page and a patient page that is refused link to it.
- **No match** has one wording for every reason. It says that the patient may still have a record here, so that they are not registered twice.
- **Changed:** a match also gives the site's time zone, which the forms read a typed time in.
- **Clinical risk:** H-108 names the page and its test, and stays open. Entries written this way are not marked yet, and the patient is not told, when they refuse, that staff can still write.
- **Not done:** only the national number can be typed; assessments, corrections and a report of a death are not offered there. The mobile apps have no such page. No clinician has read the words, and those in 21 languages are machine-written and not reviewed.
- **Run:** all UI unit tests, and the browser test of the page in both themes, with the accessibility check. **Not run here:** the other browser tests and the full database suite; CI runs them.

## 2026-12-23 - The answer to a write gives out nothing that a refusal closes (OQ-DR14, H-006, H-108)

- **Fixed (privacy):** when a patient refused disclosure, staff could write in the record, and most writes answered with the whole stored record: what others had written in the entry, and through `PUT /fhir/R4/Patient/{id}` the whole patient. Such an answer now has only the id, the version, the state, the author and the time, and `"withheld": "refusal-of-disclosure"`. Under `/fhir` it has no body, and the `ETag` gives the version.
- **Fixed (privacy):** stating "no known allergies" was refused with the number of active allergies. The refusal no longer has the number, for anybody.
- **Changed for clients:** a client that reads the stored record from the answer to a write must do without it when `withheld` is there. Nothing changes for a patient who has refused nothing.
- **Not covered:** a rule that turns a change down can still hint at what is there. H-108 says so.
- **Brought** from the sibling Electronic Patient Record project (`write_answers.rs`).
- **Run:** the database walk of every write under a refusal, which fails without the new layer, and 20 database tests of refusals, roles, retries and versions. **Not run here:** the full database suite; CI runs it.

## 2026-12-23 - Whoever treats a patient who refuses everything can be sure it is them (DR-20, H-107, H-108)

- **Added (clinical):** staff can write in the provider's own record when a patient refuses disclosure, but no search finds a patient who refuses that their identity is shown. `POST /api/patients/confirm` takes the family name, given name, birth date and a number as the patient says them. It answers "match", with the record's id, only when all four agree with one record and the caller treats that patient now. Everything else is one "no match" that never says why.
- **Clinical risk:** new hazard **H-108**, open: somebody who writes without seeing what is there may repeat it, contradict it, replace an address they cannot read, or write in the wrong record. Its ratings are the author's and unreviewed.
- **Not done:** no screen uses it yet. Entries written blind are not marked. A patient who cannot speak, or whose record holds no number, cannot be confirmed. The time an answer takes is not made equal.
- **Run:** a new database test of every answer, the audit rows and merged records, and the tests of refusals, audit refusals and request limits. **Not run here:** the full database suite; CI runs it.

## 2026-12-23 - Statements that were false about the code (AD-45)

- **Corrected:** `SECURITY.md` and `RFC.md` said that no clinical record is built, and `SECURITY.md` that no sign-in lockout is; parts of a record are built, and the lockout exists and is **off** unless `LOCKOUT_CLIENT_ADDRESS_AFTER_COUNT` is set. The UI's specification listed patient search, registration, the banner and the summary as not built, and said that a skipped hour is moved; it is refused. Comments said that audit archiving is off by default (it is on, after 12 months), that emergency access does not exist, that nothing calls the referral table, and that the feed's TLS uses another library. The care pathway's image instructions named a file and a folder that do not exist.
- **Changed:** the HL7 listener's line in the log at the start said "no authentication or encryption" with TLS on too. It now says what protects the port that was asked for.
- **Added:** a browser test on five pages for violations of the content security policy. A comment said that one existed; none did.
- **Not done:** the other statements in these documents were not all checked against the code, and nothing checks such claims by itself. The care pathway's image was not built here.

## 2026-12-23 - A database failure is not called a bad date (AD-44 (e))

- **Fixed:** when the database failed while it checked a date in a search of the audit log, or in the patient's own access log, the reader was told that the date was wrong. They now get the answer for a database that is away (503) or has failed (500). A date the database refuses is still a 400.
- **Run:** a new test with no database behind it (it fails on the old code), a new database test of six bad dates, and the tests of audit searches and of a lost database. **Not run here:** the full database suite; CI runs it.

## 2026-12-23 - A death dated today is taken just after midnight (AD-44 (f), H-046)

- **Fixed (clinical):** the date of a death was compared with the day in UTC. In a British summer a death dated today was refused as in the future until 01:00, and a report from an HL7 feed in that hour lost its date. West of Greenwich, tomorrow's date was taken in the evening. The day is now the site's (`EHR_SITE_TIME_ZONE`).
- **Clinical risk:** H-046 names the rule and its test. A site that has not set its zone is still judged by UTC. Reports that lost their date before today stay without one.
- **Breaking for the domain library:** `death::report` takes the site's day as well. The library is not published by this change.
- **Run:** the rule's test (it fails on the old rule) and the database tests of deaths, the feed and the outbox. **Not run here:** the full database suite; CI runs it.

## 2026-12-23 - A corrected result says that it was corrected (AD-44 (g), H-050)

- **Fixed (clinical):** a final result could be replaced by another "final", with a new value and nothing in its status to show the change. After final, amended or corrected, the next version must now be amended, corrected or entered in error; anything else is 422 `back_to_preliminary`, whose words already said so.
- **Changed for clients:** a client that sends a changed result as `final` is refused and must say `amended` or `corrected`. This service has no feed of results and its own screens send none.
- **Clinical risk:** H-050 names the rule and its test. Results replaced this way before today keep the status `final`; their version number is above 1, and nothing lists them.
- **Run:** the rule's test (it fails on the old code) and 25 database tests of results, tasks and refusals. **Not run here:** the full database suite; CI runs it.

## 2026-12-23 - An HL7 maiden name or alias no longer replaces the name shown (AD-44 (d), H-021)

- **Fixed (clinical):** the HL7 reader ignored the type of a name (PID-5.7) and took the first one sent, so a maiden name or an alias listed first became the name on the banner. A name at birth, alias, maiden name, nickname, partner's name, pseudonym, or one marked bad or no longer used is now an other name wherever the sender puts it.
- **Changed:** a message with only such names adds them and corrects no name on record; a warning says so. A new patient sent with only such a name is registered under it.
- **Clinical risk:** H-021 names the rule and its test. A record that already shows a maiden name keeps it until the next message or a person corrects it, and nothing lists them. The type is not kept, so the record cannot say which other name is a maiden name.
- **Run:** the reader's tests and 28 database tests of the feed; the new one fails on the old code. **Not run here:** the full database suite; CI runs it. **Not verified:** no real sender's messages were seen; the codes are those of HL7 table 0200 as the author knows it.

## 2026-12-23 - An empty HL7 repetition no longer hides the numbers after it (AD-44 (c), H-021)

- **Fixed (clinical):** the HL7 reader stopped at the first empty repetition of a field. A message whose PID-3 began with an empty one lost every patient number, with no warning, so it could register the person again or be refused as a possible duplicate. Names, addresses and telephone numbers were cut the same way. Empty repetitions are now passed over.
- **Changed:** a field with more than 20 repetitions was cut to 20 in silence; the message's warnings now say so.
- **Clinical risk:** H-021 names the rule and its test. Patients registered without their numbers before today stay as they are, and nothing lists them.
- **Run:** the reader's tests (the new one fails on the old code) and 30 database tests of the feed. **Not run here:** the full database suite; CI runs it. Not tried with a real sender.

## 2026-12-23 - A merged record is named only to somebody who may write on it (AD-44 (b), H-011)

- **Fixed (privacy):** a clinician with no care relationship who tried to write on a merged-away record got a 409 with the id of the surviving record, and no audit row. They now get the audited 403 of any other record. Somebody who may make the change still gets the 409.
- **Changed:** care relationships do not follow a merge, so a clinician on the surviving record's team only gets the 403 when they write on the old record. Reading either record is as before.
- **Clinical risk:** H-011 names the rule and its test.
- **Run:** the new test (it fails on the old code) and 42 database tests of access, merges and refusals. **Not run here:** the full database suite; CI runs it.

## 2026-12-23 - FHIR no longer gives a death answer that the patient refused (AD-44 (a), H-006)

- **Fixed (privacy, clinical):** a refusal of disclosure that covers the answer about a death closed `GET /api/patients/{id}/death` and not FHIR: a Patient read, search and `$match`, in R4 and R5, still gave the date or the "death reported" tag. FHIR now leaves it out. A failed look at the refusal is an error, never an answer.
- **Clinical risk:** H-006 names the new test. A system that reads only FHIR is not told that something was left out, so it can take a person who has died as living; the same holds for a patient's own login and a proxy. The absence says nothing either way (`spec/bereavement/death-assertion.md`).
- **Run:** the new test (it fails on the old code) and the tests of refusals, deaths, `$match` and a lost database. **Not run here:** the full database suite; CI runs it.

## 2026-12-23 - A release image gets its tags only after the FHIR check (AD-42)

- **Fixed:** the job that gives a release image its public tags did not wait for the FHIR conformance check, so an image that failed it could be tagged with no release made. It now waits, and the release test holds it to that.
- **Changed:** a tag comes later when the check takes longer than the image build.
- **Not verified:** the changed workflow has not run; it runs on a version tag only.

## 2026-12-23 - The daily audit check can raise its alarm (AD-41, H-086)

- **Fixed:** the sample systemd unit had `OnFailure=` in a section where systemd ignores it, so the check could find tampering and tell nobody. **If you copied the unit, move that line under `[Unit]`.**
- **Fixed:** the restore runbook named an option the drill refuses, an answer the service does not give and a table that was dropped. It also said the drill had never been run on a database; it has.
- **Added:** the backup drill gate now checks the unit's sections, and the runbook's options, tables and expected answer, against the script and the service. Both checks fail on the old pages.
- **Clinical risk:** H-086 is unchanged; the runbook is one of its controls, and now matches the drill.
- **Not done / not verified:** the units have not been run under systemd, and no alert unit is supplied.

## 2026-12-23 - A claim refuses another patient's activity (AD-39, revenue cycle)

- **Fixed (privacy, billing):** a charge lost its patient when it became a claim line, so patient B's activity could go out on patient A's claim with no finding. The line now keeps the patient, and a claim for someone else refuses it, also when it is read back from storage or sent to the service.
- **Not done:** a line that names no patient, typed by hand or stored before, is not checked. The library's next version is a breaking one and is not published.
- **Run:** all tests of the library and of its service. **Not run here:** the UI's tests; it is not changed and sends no patient on a line.

## 2026-12-23 - Care pathway: writes that meet keep what was saved, and an erasure reaches retired pathways (AD-38)

- **Fixed (safety, H-007 of the module):** a correction saved while a merge was under way was lost. The merge now works on what it reads under its locks.
- **Fixed (privacy):** an update that met an erasure put the erased content back; erasing a pathway already deleted or merged away said it was done and left the content; and so did an erasure during a database error. Each is now erased, or refused with an error.
- **Do after the upgrade:** erase again any pathway that was erased after it had been deleted or merged away.
- **Not done:** two people who edit the same pathway still overwrite each other, and nobody is told. An erasure does not reach the pathway merged into (the answer now names it), events already sent, export files until they expire, or backups.
- **Run:** 35 of the module's database tests and its unit tests. **Not run here:** the rest (left to CI).

## 2026-12-23 - Care pathway: audited reads that meet no longer look like tampering (AD-37)

- **Fixed (audit integrity):** two reads recorded at the same moment could split the module's audit chain, and verification then reported tampering where there was none. Each row is now added under a lock that holds until it is saved.
- **Not done:** breaks already in a trail stay and cannot be told from tampering. The cost to busy audited reads was not measured.
- **Run:** 26 of the module's database tests and its unit tests. **Not run here:** the rest (left to CI).

## 2026-12-23 - Two care pathway reports no longer give away what they withhold (AD-36)

- **Fixed (confidentiality, H-003 of the module):** a stitched journey timed enrolments on pathways the reader is denied. Each one in this service is now checked, and the walk stops at one the reader may not see.
- **Fixed (privacy):** a cohort of fewer than five gave the exact lead time of a cohort of one. It now gives only its size and the attrition counts, so it is no longer scored against an access standard either.
- **Not done:** two cohorts of five or more that differ by one patient can still be subtracted from each other.
- **Run:** 15 of the module's database tests, its unit tests and the time page's browser tests. **Not run here:** the rest (left to CI).

## 2026-12-23 - The dashboard says what it could not read (AD-34, patient administration)

- **Fixed (safety, H-32 of the module):** when the database failed, the service's dashboard showed "No active pathways" and "All events delivered", and left out a pathway or ward it could not read. It now says that the panel, or some of its rows, could not be read.
- **Not done:** it does not say which row is missing. A page left open whose requests fail keeps its last figures. The count of undelivered events still stops at 500 without saying so.
- **Run:** the module's tests that need no database. **Not run here:** its other database tests (left to CI). No test makes one pathway unreadable in a real database.

## 2026-12-23 - One connection error no longer stops HL7 intake (AD-33, patient administration)

- **Fixed (safety, H-31 of the module):** one connection that could not be taken, for instance with too many files open, ended the HL7 v2 listener, and no message came in until a restart. It now tries again, at most 5 seconds apart, and `GET /api/health` says `stopped` and `degraded` only while it fails.
- **Not done:** an address that cannot be bound at start still leaves the listener stopped until a restart.
- **Run:** the module's tests that need no database, with the failure simulated. **Not run here:** its database tests (left to CI), and no server was made to run out of files.

## 2026-12-23 - The patient page keeps its forms when a refusal closes a list (H-107)

- **Added:** when the patient refuses that a kind of entry is shown (allergies, vital signs, problems and nine others), its section on the patient page keeps the form for a new entry. It says that something may already be recorded that the reader cannot see, never "none". "No known allergies" is not offered for a list that cannot be seen.
- **Added to the API:** a read closed only by the patient's refusal says `may_write: true` to staff who treat the patient and may record that kind of entry. So the care team can tell a refusal from a missing role. In a place that forbids telling them, that has to be a setting; it is not one yet (OQ-DR1).
- **Fixed:** a write sent again after a lost answer is said to be done, not refused.
- **Not done:** **when the patient refuses that their identity is shown, the page still offers no form and a search does not find them.** The page could not show whose record it is, so a person has to decide how a writer makes sure. Existing entries cannot be corrected from the page unseen, only through the API. Assessments offer no form. The new sentence is machine-translated into 21 languages and unreviewed.
- **Run:** new component tests, the UI's lint, checks and unit tests, and the service's checks that need no database with four of its database tests. **Not run here:** the browser tests and the other database tests (left to CI).

## 2026-12-23 - A change that meets a cancellation does not book the appointment again (AD-32, patient administration)

- **Fixed (safety, H-30 of the module):** an HL7 change of reason, a cancellation, a move and a fall back to the phone read the appointment before taking its lock. One that met another change wrote old values back: a cancelled appointment was booked again while its slot was free, or an attended one was cancelled. Each now reads under the lock, and the later change is refused.
- **Not done:** appointments already brought back are not corrected or listed. An HL7 change with no reason still clears the reason.
- **Run:** 238 related database tests; the two new ones make the changes meet every time, and fail without the fix. **Not run here:** the module's other database tests (left to CI).

## 2026-12-23 - A refusal of disclosure no longer stops staff from writing (H-107)

- **Decided by the maintainer (OQ-DR14, in part):** in a provider's own record, staff can write even when the patient has refused disclosure.
- **Fixed:** with a refusal in force, a problem, a relative's history or a typing could not be corrected or marked in error (404), a label could not be added to one, and a task could not be closed (403). All now work. Reading stays refused.
- **Fixed:** a create sent again after a lost answer was a plain 403, as if it had not been saved. The 403 now says `already_written: true` and gives nothing of what was written.
- **Changed answers (check API clients):** closing such a task, which was a 403, answers its id, version and status only, so a client must not expect the whole task from `POST /api/tasks/{task_id}/close`. An entry changed without being readable is answered with no labels named; that does not mean it has none.
- **Unchanged:** a write still needs the role and the care relationship it needed before. An entry that a security label hides from the writer's role is still not found, and a label cannot be lifted unseen.
- **Not done:** **the clinician screens still show no form when the patient's identity is withheld**, so today this helps other clients of the API only. Nothing warns a writer that they may repeat what they cannot see. No setting says whether a deployment is a provider's own record or a shared one. Not reviewed by a Clinical Safety Officer.
- **Run:** a new test that sends every write route with a refusal of everything in force (it fails without the fix), a policy test over every role, kind of record and relationship, and the service's checks that need no database. **Not run here:** most of the service's other database tests (left to CI).

## 2026-12-23 - A short outage no longer loses a reminder (AD-31, patient administration)

- **Fixed (safety, H-29 of the module):** when the address lookup or a carrier was down during a scan, the reminder ladder counted the step as done, so every appointment due then lost that reminder. The step now stays due and is tried again, less and less often, until it is sent or the next step is due.
- **Check:** a carrier that delivers a message but answers with an error can now cause a second copy of it.
- **Not done:** reminders already lost are not sent again, and nobody is told when the last reminder before an appointment never goes.
- **Run:** 80 of the module's database tests; the two new ones fail without the fix. **Not run here:** its other database tests (left to CI), and no real carrier was tried.

## 2026-12-23 - Merging two patients keeps "letters only", interpreter needs and refusals (AD-30, patient administration)

- **Fixed (safety, H-28 of the module):** when both records had a communication profile, one was dropped, so a person who asked for letters only could be sent texts. The needs of both are now kept, paper wins over another channel, and refusals of a kind of message are moved. An answer that could not be kept waits for a named person in the review list and the work queue.
- **Check:** merges already made are not corrected. A profile still stored under a merged-in id shows where to look.
- **Not done:** no screen shows the answers that were not kept (the API does), and no interpreter is requested for appointments already booked.
- **Run:** the module's database tests of merges, reviews, opt-outs and the work queue; the new one fails without the fix. **Not run here:** the module's other database and browser tests (left to CI).

## 2026-12-23 - A failed fetch of the sign-in keys no longer locks people out until a restart (AD-16)

- **Fixed (H-084):** when `EHR_PASETO_KEYS_URL` could not be reached at start, every PASETO was refused until someone restarted the service. The key set is now asked for again after 2 seconds, then less often, up to every 5 minutes.
- **Fixed (security):** the key set was read once, so a withdrawn key was accepted, and a new one refused, until a restart. It is now fetched every 5 minutes.
- **A failed fetch, or a set with no usable key, leaves the last good set in use.** So a stolen key is still accepted for as long as the fetches fail. Publishing an empty set does not withdraw every key either; to do that, restart the service while the set is empty.
- **Added:** `ehr_paseto_keys` and `ehr_paseto_key_fetch_failing` at `/metrics`, two alerts with runbook sections, and `paseto-keys` in `/_dependencies` is degraded after a failed fetch, not only when the port is closed.
- **Not done:** the 5 minutes cannot be set. A token with an unknown key does not start a fetch. Keycloak's keys are fetched by its own library and were not changed.
- **Run:** new tests with a local key server that is down at start, changes its keys and fails (the first fails without the new loop); the alert rules with promtool. **Not run here:** the database tests that start the real binary (left to CI), and no real authentication service was tried.

## 2026-12-23 - An archived checkpoint, or an archive during a check, is not reported as tampering (AD-15)

- **Fixed (H-042):** `GET /api/audit/verify` with a checkpoint older than the archive (on by default at 12 months) answered 409, "the checkpoint row is missing", which the runbook treats as a security incident. The row is now looked up in the archive. A checkpoint whose digest differs, or whose row is gone, is still a 409.
- **Fixed (H-042):** when rows were archived while the check ran, the gap they left was reported as a break. The check now starts again from the new archive anchor.
- **Not as the audit advised:** the check does not run in one transaction. The archive step locks the whole audit table, so it would wait for the check, and every audit write would wait behind it.
- **Check:** a 409 naming a missing checkpoint in an earlier check, or one at the time of an archive, may have been false. Verify again.
- **Run:** all database tests of the audit chain and its partitions; the two new ones fail on the old code. **Not run here:** the other database tests (left to CI). Speed over many archived partitions was not measured.

## 2026-12-23 - A message that can never be stored waits for a person, and a failing feed is not healthy (AD-14)

- **Fixed (safety, H-023):** every database error on an HL7 message was answered "temporary failure, please retry". A name with an escaped NUL (`\X00\`), or one too long for an index, was therefore sent again for ever and no person was told. A control character in a name, number, address or contact is now refused by the reader, and a value the database refuses (error classes 22, 23 and 54) is kept in the work queue and answered `AR`.
- **Fixed (safety, H-023):** messages answered "please retry" are in no queue, so a feed that only failed read as healthy. They now make it a warning, then critical, by the same limits as refusals. `GET /api/feed/health` adds `retries_last_hour`.
- **Fixed:** when the health could not be judged, `ehr_feed_health` kept its last value, so the alert for "unknown" never fired. It goes to 0.
- **Not done:** a refusal that could not be written to the queue is logged and audited, and does not count toward the health. The API does not check a name for control characters either; that was not changed.
- **Check:** after upgrading, a message a sender has been repeating will appear in the queue.
- **Run:** the feed's database tests (the new ones fail on the old code) and the database-free tests. **Not run here:** the other database tests (left to CI), and the alert rules with a real Prometheus.

## 2026-12-23 - Repeated, future and part-blank inputs are no longer accepted as good (AD-27)

- **Fixed (clinical):** in five modules of pure rules. Maternity: two readings with one name are not scored (H-006, new). Emergency department: a treatment after now is Unknown, not Met (H-002). Patient flow: a leaving time after now is Unknown, not Left (H-006, new). Task management: an acknowledgement after now does not count (H-001). Pharmacy: an allergy list with a blank beside names that do not match is Unknown, not Clear (H-001), and decisions about one medicine that clash leave it undecided (H-004).
- **Also:** a medicine with no name is Unknown in the allergy check, and undecided on the list to reconcile.
- **Not done / not verified:** the hazard ids are each module's own. No clinician has reviewed these rules, and nothing calls the crates yet.

## 2026-12-23 - An allergy entered in error does not count as an allergy status (AD-28)

- **Fixed (clinical, decision support H-005):** when every entry on the allergy list was entered in error (on the wrong patient, say), signing an order gave no card. It now gives the warning that no allergy status is recorded, and says that the only entries were mistakes.
- **Changed:** a test that expected no card for such a list now expects the warning. A refuted, resolved or inactive entry still counts: somebody asked.
- **Not done / not verified:** no real CDS Hooks client was tried, and no clinician has reviewed this. H-005 stays open.

## 2026-12-23 - Critical limits alone are no reference range (AD-26)

- **Fixed (clinical, laboratory H-001):** with critical limits and no low or high limit, any value between them was flagged Normal. It is now Unknown, with the reason. A value that reaches a critical limit is still Critical.
- **Not done or not verified:** a range with only a low or only a high limit still calls everything on its other side Normal. No clinician has reviewed this, and nothing calls the crate yet. H-001's status is unchanged.

## 2026-12-23 - "My record" says when a record was replaced, and when one could not be read (AD-23)

- **Fixed:** `GET /api/me/patients` left out a record whenever the access check failed for any reason, a database fault included, and answered 200. It now leaves out only a record the person may not see (403); anything else fails the request, and the page says so.
- **Fixed (safety, H-020):** after a merge, a patient or proxy linked to the old record kept seeing it with no word that it had been replaced. The page now says that it is no longer kept up to date and to ask the practice for a link to the other record. The API adds `replaced` to each record, and does not say which record replaced it.
- **Not done:** the administrator who merges two records is not told that someone is linked to the one that goes; the link must still be made by hand.
- **Run:** the new database test and UI unit tests. **Not run here:** the rest of the database tests and the browser tests (left to CI). The new sentence in 21 languages is machine-written and not reviewed.

## 2026-12-23 - The duties and rights of patients and providers over a record, worldwide

- **Added:** [`docs/duties-and-rights/`](docs/duties-and-rights/index.md), a main page and ten regional pages with sources, for 71 countries and territories, copied from the sibling Electronic Patient Record project at the maintainer's request, with a section on what it means here. It separates four acts: writing, sending to a shared record, looking, and removing. New open questions OQ-DR14 and OQ-DR15.
- **Clinical risk:** none, no code changes. The page says that this append-only record cannot carry out a lawful destruction.
- **Not done / not verified:** **not legal advice.** No lawyer, clinician, privacy officer or patient has read it. It was read in one day by automated readers; some places are thin, about twenty have no verdict, and sites that refuse automated reading were left alone. The translations are machine-made.

## 2026-12-23 - A disputed entry says so however the request named it (AD-22)

- **Fixed (safety, H-035):** a request to correct a vital sign or an allergy that gave the entry's id in capitals, as Swift writes them, was accepted, but the entry showed no notice that it is disputed. The id is now kept in lower case, and requests already stored show their notice too. The web pages were never affected.
- **Changed:** a request naming something that is not an id answers 404 whatever kind it names.
- **Run:** the database tests of amendments; the new one fails on the old code. **Not run here:** the rest (left to CI).

## 2026-12-23 - An entry that came with a merge can be completed, and is logged on the chart that was open (AD-21)

- **Fixed (safety, H-090):** after a merge, the surviving record listed the other record's disclosures and declined refusals with buttons that answered 404. A disclosure marked "not yet told" could never be marked told, so the patient never saw it. Both steps now work from the surviving record.
- **Fixed (H-020):** changing a merged-in entry was logged against the old record for eight kinds of entry (disclosures, declined refusals, whether a person can decide, asking now, implants, who speaks for them, refusals of treatment, watch lists), so the surviving record's access log lacked it. It is now logged on the chart that was open, naming the old record in the detail staff see.
- **Not done:** audit rows are never changed, so changes made before today stay in the old record's log only.
- **Run:** the new database test, which fails on the old code, and the database tests of these eight kinds. **Not run here:** the rest of the database tests (left to CI).

## 2026-12-23 - Consent is not changed for a patient who is not shown (AD-20)

- **Fixed (safety, H-006):** on "Access and consent", if the patient could not be read, nothing said so and consent and care relationships could still be changed. The page now says so and changes nothing until the patient has been read. If who the patient is is withheld, the page shows the record's id, and the reader must tick that they have checked it, because a patient's refusal has to stay withdrawable.
- **Fixed:** the banner on that page said for ever that allergies and refusals were being checked. It now shows them.
- **Changed:** "End relationship", "Withdraw" and "Entered in error" ask before they act, each with its own reason. Until now they sent the reason typed for a new entry, if any. "Entered in error" needs a reason; the page asks for it, the API does not.
- **Check:** reasons stored with an ended relationship or a withdrawn consent before today may belong to something else. **Not done:** nothing looks for them.
- **Run:** the UI unit tests. **Not run here:** the browser and Keycloak tests, which were changed to confirm each step (left to CI). The new words in 21 languages are machine-written and not reviewed.

## 2026-12-23 - A new vital sign is not stamped with the time the chart was opened (AD-19)

- **Fixed (safety, H-087):** "Measured at" was filled in once, when the chart opened, so a blood pressure entered at 09:40 on a chart opened at 09:00 was stored as 09:00 unless someone noticed. It now follows the clock until someone edits it. A correction still keeps the time on record.
- **Not done as the audit advised:** it asked for "Now" ticked by default. The maintainer decided on 2026-12-05 that "Now" is never ticked for the reader, so that stands. The pain form does tick it (PN-4), and the two rules still disagree.
- **Check:** vital signs recorded through this form before today may carry the time the chart was opened. **Not done:** nothing looks for them.
- **Run:** the UI unit tests. **Not run here:** the browser tests (left to CI).

## 2026-12-23 - A network fault on "Stay signed in" no longer wipes the page (AD-18)

- **Fixed (safety, H-025):** pressing "Stay signed in" while the network or the session store was down removed the page and everything typed, though the session was still good. The page now stays, and the alert says that it is not known whether you are still signed in. Only a confirmed end of the session, or the time limit, hides it.
- **Fixed:** after a confirmed end the page came back, empty, within 15 seconds. It stays hidden.
- **Changed:** `POST /auth/keepalive` answers 503, not 401, when the session store cannot be reached.
- **Words:** one new sentence in all 22 tables, machine-written outside English and not reviewed. It says the server was not reached, which is loose when only the session store is down.
- **Run:** the UI unit tests. **Not run here:** the browser tests (left to CI) and the sign-in suite against a real Keycloak.

## 2026-12-23 - Sessions in Redis: requests no longer undo each other (AD-13)

- **Fixed (safety, H-025), only where `EHR_SESSION_REDIS_URL` is set:** when an access token was about to expire, requests sent together got the old one, which could bring a 401 that clears the chart and what was typed; two UI replicas refreshing together could sign the clinician out. One replica now refreshes at a time and all get the new token.
- **Fixed, in memory too:** signing out while a token was being refreshed no longer brings the session back, and the new token is ended at the provider.
- **Found while fixing it:** in Redis, each request's note of activity rewrote the whole session, so it could undo a refresh or a sign-out. Every change is now one atomic step.
- **On upgrade:** the Redis user must be allowed `EVAL`. Do not leave old and new UI replicas running side by side: the old ones do not take the lock.
- **Run:** the UI unit tests, and the opt-in tests on a real Redis 7. **Not done or not run:** two real UI processes behind a proxy (OS-8), a Redis cluster, and the browser tests here (left to CI). CI does not run the opt-in Redis tests.

## 2026-12-23 - A patient is in one bed at a time (AD-11)

- **Fixed (safety):** the standalone patient administration module admitted a patient to a second bed while they were in the first. It now refuses. **Patients already in two beds are not corrected or listed.** The record does not use this module. Detail in [its changelog](modules/patient-administration-system/CHANGELOG.md).

## 2026-12-23 - Recurring appointments keep their time and miss no week (AD-10)

- **Fixed (safety):** in the standalone patient administration module, a recurring series moved an hour when the clocks changed and could skip a week at new year. **Series already made are not corrected:** check those that cross either. The record does not use this module. Detail in [its changelog](modules/patient-administration-system/CHANGELOG.md).

## 2026-12-23 - A patient can give up a place in a group session (AD-9)

- **Fixed (safety):** in the standalone patient administration module, cancelling, rebooking or recording a missed appointment failed in a group session that was not full. The record does not use this module. Detail in [its changelog](modules/patient-administration-system/CHANGELOG.md).

## 2026-12-23 - Nobody is booked with a clinician who is away (AD-8)

- **Fixed (safety):** in the standalone patient administration module, rebooking a patient away from an absent clinician reopened the slot for the next patient. It now stays closed while the absence lasts, and booking into one is refused. **On upgrade,** withdraw and record again each absence still to come. The record does not use this module. Detail, and what is not done, in [its changelog](modules/patient-administration-system/CHANGELOG.md).

## 2026-12-23 - Every read of a care pathway takes the reader's permission (AD-7)

- **Fixed (confidentiality):** in the standalone care pathway module, with sign-in on, the insights, audit, merge, event and masked views no longer show pathways the reader is denied; exports leave them out, belong to the person who asked, and the FHIR one needs the permission of the unmasked export. The record does not use this module. Detail, and what is not done, in [its changelog](modules/care-pathway/CHANGELOG.md).

## 2026-12-23 - Merging or deleting a care pathway no longer hides its patients (AD-6)

- **Fixed (clinical):** in the standalone care pathway module, a merge now moves the duplicate's patients to the surviving pathway, and a pathway with open enrolments cannot be deleted or erased (409). The record does not use this module. Detail, and what is not done, in [its changelog](modules/care-pathway/CHANGELOG.md).

## 2026-12-23 - Tests that ran nowhere, part 3: the fuzz targets, nightly (AD-40)

- **Added:** CI's nightly run gives each of the 14 fuzz targets a minute, with `scripts/fuzz.sh`. `check-gates.py` fails when a fuzz crate is not in that job.
- **Run here:** the eight targets of the three pure crates, five seconds each: no crash. That shows that the script works, not that the code is safe.
- **Not verified:** the two crates that contain a whole server were not built here. They are built without optimising, to fit a hosted runner's memory, and may still not fit; the first nightly run will tell.
- **Not done:** inputs found one night are not kept for the next.
- **Corrected the same day:** `fuzz.sh` reads two `EHR_FUZZ_*` names that the service did not know, so its census test failed in CI, and the service would have refused to start with either set. Both are listed now.

## 2026-12-23 - Tests that ran nowhere, part 2: the database tests of two modules (AD-40)

- **Added:** gates `pas-database` and `cpw-database`, with a CI job each, run the 732 database tests of patient administration and the 134 of care pathway. Each starts a PostgreSQL 19 of its own in Podman and removes it at the end. They run in CI and in `ci-local.sh --full`, not before a push.
- **Not verified:** one test of each was run here through its gate. The first full run is CI's, since long local tests are deferred to 2026-12-25; a test that fails there is new information, not a new fault.
- **Not done:** patient administration's Keycloak and real-API browser suites (AC-16).

## 2026-12-23 - Tests that ran nowhere, part 1: three security libraries and the pre-push hook (AD-40)

- **Fixed (tests):** the care pathway module's token verifier, integrity MAC and entity reference libraries had 123 tests that were built and never run. The gate and CI now run them, with every feature, and all pass. One stays out, marked with its reason: it reads example policies that were not copied here.
- **Fixed:** the pre-push hook kept its own list of projects, which left out care pathway and the eight small modules. It now takes the answer of the script it asks. A push that touches them takes longer.

## 2026-12-23 - NEWS2 still finds an SpO2 scale or pregnancy recorded long ago (AD-5)

- **Fixed (clinical):** the standalone clinical decision support module lost a scale 2 or a pregnancy once 100 newer observations were recorded, and gave a total without it. They now have a search of their own, and part of that list gives no total. Clients must send the new `standing` prefetch. The record does not use this module. Detail in [its changelog](modules/clinical-decision-support/CHANGELOG.md).

## 2026-12-23 - NEWS2 scores the newest oxygen saturation, also when it has components (AD-4)

- **Fixed (clinical):** the standalone clinical decision support module skipped a pulse oximetry reading that also gave the flow of oxygen, and scored an older one. The record does not use this module. Detail, and what is not done, in [its changelog](modules/clinical-decision-support/CHANGELOG.md).

## 2026-12-23 - A failed background read no longer blanks the chart's allergies or a half-typed form (AD-3)

- **Fixed (clinical):** an open chart reads the allergies, refusals of treatment, needs and report of a death again every minute. When one of those readings failed, the banner went from the named allergy to "could not be loaded", and a half-typed allergy or refusal was lost, while the page said it had just been read. The part now stays, with the typing, and the page says it may not be current and since when. `/my-record` does the same. H-016 says so; its status is unchanged.
- **Unchanged:** an answer that a part may not be shown (401, 403) takes it away at once. A reading that fails just after a save still says so, since the old list would lack what was saved.
- **Not done:** the warning does not name the part that is old. What was lost this way before today is not known.
- **Run here:** the new unit tests, and the browser tests of this change and its neighbours, in both themes; the new browser tests fail on the old pages. The full browser suite was left to CI (until 2026-12-25). The API was stubbed; no real outage was tried.

## 2026-12-23 - A refused hazard sign-off stays refused (AD-12)

- **Fixed:** the check that only a listed reviewer accepts or closes a hazard compared each push with the commit before it. After a refused sign-off, the next push of anything passed, and a release could follow. It now compares with the newest commit on `main` whose push passed, so CI stays red until the sign-off is undone or a reviewer makes it. This also covers a run cancelled by a newer push, which judged nothing.
- **Fixed:** a base git cannot read, as after a forced push, now fails. It skipped the check before. A log that is new since the base is compared with an empty one, so it cannot arrive with hazards already accepted.
- **Added:** every CI run traces each accepted or closed hazard to the commit that signed it off, which must be signed by a key listed before it. The job also runs at night and on manual runs, where it was skipped and counted as passed.
- **Changed:** eleven modules carry a copy of the check; the copies are now identical to the repository's, and a test compares them. The patient administration module's own check is unchanged; it already failed on an unreadable base.
- **A reviewer should know:** if a newer push cancels the run of a sign-off, re-run the sign-off's own run first, then the later one.
- **Not done:** anyone who can push to `main` can add themselves to the reviewer list in one push and sign off in the next. That needs branch protection, a setting only the owner can change.
- **Not verified:** no hazard is accepted or closed, so the signature checks have only run on scratch repositories. The new CI step has not yet run on GitHub.

## 2026-12-22 - What kept CI red: a security advisory, two lints and a test that raced

- **Security:** `rusty_paseto` 0.10.1 to 0.10.2 in the five lock files that hold it (RUSTSEC-2026-0714: its token parser could skip an exact claim check). Nothing here uses that parser: the verifier takes the low-level module and checks the claims itself. The advisory stopped the `cargo deny` job from 2026-12-22.
- **Fixed:** the misspelt-setting check (FH-1) used saturating arithmetic and an unchecked index, which this project's rules and lints refuse. It never reached `main` on the servers. What it accepts and refuses is unchanged.
- **Fixed (tests):** a sign-in browser test looked for the only status message on a page that can have two, and failed in the nightly run when the other loaded first.
- **Known and not fixed:** one test of `authentication-verifier` (`every_example_policy_parses`) fails here, before and after this change: it reads example policies that were not copied into this repository, and no CI job runs that crate's tests (AD-40).
- **Not run here:** the sign-in browser tests and the database suites, left to CI until 2026-12-25.

## 2026-12-22 - An administrator cannot give themselves access to a chart (AD-2)

- **Fixed:** a person who is both a clinical administrator and a clinician could record themselves on any patient's care team and then read the whole chart, with no emergency-access grant and no review. An active relationship of any kind whose subject is the person recording it is now refused (422), when it is made and when it is changed, and each attempt is a row in the patient's log. They can still end their own access. H-011 says so; its status is unchanged.
- **Clinical impact:** where one person holds both roles and works alone, a second administrator must now add them to a care team. Emergency access is unchanged.
- **Look for old ones:** access recorded this way before today still stands, and no screen lists it. In the database: `SELECT patient_id, subject, kind FROM relationship_current WHERE status = 'active' AND subject = author`. It misses one that somebody else has changed since.
- **Not done:** two logins of one person are two people here, and two administrators can still record each other. No rule says which roles one person may hold (RA-7).
- **Run here:** 14 database tests that touch relationships, and the censuses. The full database suite was left to CI (long local tests are deferred to 2026-12-25).

## 2026-12-22 - Audit of the whole repository (AD)

- **Added:** the audit (`docs/audits/2026-12-22.md`, since assessed and deleted) (48 findings: 13 high, 30 medium, 5 low), tasks AD-1 to AD-48, plan.md §49, [the rules it asks for](spec/corrections.md) and open questions OQ-AD1 to OQ-AD6.
- **Found, not fixed:** among the high ones, the HL7 feed can match a visit number to another patient's record number (AD-1), an administrator who is also a clinician can give themselves access to any chart (AD-2), one failed background read closes an open form and blanks the allergy banner (AD-3), NEWS2 can score an older reading or lose a recorded scale (AD-4, AD-5), and a hazard sign-off that CI refuses passes on the next push (AD-12).
- **Corrected:** the access control page said nobody can grant themselves access; the hazard page said the sign-off check covers every push. The testing pages have the coverage of today.
- **Not done or not verified:** no code, test or hazard row changed. Nearly all findings come from reading, most by one reader; none was reproduced against a running service. The database, browser, container and load suites were not run, and the modules' Rust coverage was not measured.

## 2026-12-22 - A misspelt setting name stops the service (FH-1)

- **Added:** `check`, `start` and the `db` commands refuse to run when the environment holds an `EHR_` name that nothing reads, and suggest the closest one: `EHR_INTEGRITY_MAC_KY (did you mean EHR_INTEGRITY_MAC_KEY?)`. Before, a misspelt name was ignored, and a misspelt audit key left the chain unkeyed with only the usual warning.
- **May stop a deployment at its next upgrade:** one that sets an `EHR_` name of its own, or one the service no longer reads. Run `electronic-health-record check` with the deployment's settings first.
- **Removed:** `EHR_REDIS_URL` from the API's settings in `compose.yaml` and from the spec, which called it the "production cache". Nothing in the service has read it. It is still accepted, since a script prints it. The `redis` container in `compose.yaml` now has no reader and was left in place.
- **Not done:** a misspelt prefix, `axa`'s own names and the UI's settings are not checked. The Kubernetes names were tested from its documented form, not in a cluster. Whether production should refuse to start without an audit key is open (FH-12).
- **Not run here:** the full database suite, left to CI until 2026-12-25.

## 2026-12-22 - A patient on a worklist has that in their access log (EHDS-1)

- **Fixed:** nine lists across patients (tasks, the referral worklist, the own watch list, death reports, overdue reviews, disclosure reviews, break-glass reviews, clashing merged groups, and `GET /api/me/patients`) wrote a count and named nobody. Each patient on the answer now has a row in their own log, or nothing is answered. A proxy who only opened their list of records left no trace in the patient's log before.
- **Kept from the patient on purpose:** the row says `Patient`, not which list, since "disclosure reviews" would tell someone of a disclosure they have not been told of. An auditor sees the list's name in the detail.
- **Added:** a census that fails when a new route shows patients and does not say what it writes in their logs. It checks that the word is written somewhere in the controllers, not that the route writes it; the per-list tests do that.
- **Not done:** an auditor's reading of the trail is still one row that names no patient; whether a patient should see it is undecided. The patient's page is unchanged, so an entry reads "viewed identity record" for a look at a list. No list was timed; each writes at most its limit of rows in one batch. Run here: the 34 tests of the touched files. The full database suite was left to CI (long local tests are deferred to 2026-12-25).

## 2026-12-22 - A patient shown by a search is told in their access log (EHDS-1, in part)

- **Fixed:** a patient search, the FHIR searches, `Patient/$match` and the 409 for a likely duplicate showed patients' identities without putting the access in those patients' logs. Each patient shown now has a row of their own. A search returning 50 patients writes 51 audit rows where it wrote one, so the audit table grows faster.
- **Added:** `audit::append_many`, which writes several rows under one taking of the chain lock, all or none. The built-SQL census now counts `QueryBuilder` too.
- **Fixed (tests):** two more reads of a time just written now wait for a database clock that runs ahead of the test machine's.
- **Cost:** a search showing 50 patients took a median 6.4 ms against 5.1 ms before (40 requests, release build, one laptop; not a load test). With one insert per row it took 51.7 ms.
- **Not done:** worklists and other lists across patients are not covered, and there is no census that fails on a new route that names nobody. Past searches are not back-filled. The patient sees "viewed identity record", not "listed in a search". Not measured: many searches at once, or the growth of a real audit table.

## 2026-12-22 - Research: FerroHEALTH, Ruben Talstra's crates, and the European Health Data Space

- **Added:** [FerroHEALTH](spec/lessons/ferrohealth/index.md), [the crate list](spec/lessons/rubentalstra/index.md) and [EHDS](spec/ehds/index.md); plan.md §47 and §48; tasks FH-1 to FH-11 and EHDS-1 to EHDS-12.
- **Found, not fixed:** a patient search or `$match` is not in the access log of the patients it showed (EHDS-1).
- **Corrected:** plan.md called the matcher Fellegi-Sunter style; it is a weighted mean. The adoption page's row on Annex II 3.2(b) said "built".
- **Not done or not verified:** research only, by AI agents and checked in part; nothing of FerroHEALTH's was built or run and no code was taken; the regulation reading is not legal advice; the drafts may change; no hazard row changed.

## 2026-12-22 - A test of simultaneous registrations through the route (ER-5)

- **Added:** four registrations of one person sent at once give one record and three refusals; four of different people give four identifiers. Run with four database connections; sixty runs passed. No code changed: identifiers are inside the patient version row, so the record and its identifiers are stored together by one insert.
- **Not verified:** more than one service instance, or the HL7 feed racing a person through HTTP (the store-level test covers the lock they share).

## 2026-12-22 - Patient search ignores accents, apostrophes and hyphens (ER-11)

- **Fixed:** `GET /api/patients?family=` and the FHIR `family` search compared names without case only, so "Jose" did not find "José", "OBrien" did not find "O’Brien" and "Smith Jones" did not find "Smith-Jones". A search that finds nobody invites a second record (H-002). The stored folded names the duplicate check already uses (migration 46) are now searched too; the plain prefix still applies, so nothing that was found before is lost.
- **Changed:** a search also finds a part of four letters or more of a double name ("Jones" finds "Smith-Jones"), so some searches return more people than before. Results are still ordered by the first family name as stored.
- **Cost:** counting matches over 50,000 synthetic patients took about 51 ms against 45 ms (three runs each, one laptop; not a load test, and not a measure of the endpoint).
- **Not done:** given names are not searched; other scripts are not transliterated, so a Cyrillic or Chinese name is found only as written; no clinician reviewed the folding.

## 2026-12-22 - A test that no database password is printed (ER-10)

- **Added:** `tests/db_url_secrets.rs` puts a password in the authority and in the query part of `DB_URL`, runs the real binary's `check`, `start` and `db status` with five bad or refused addresses in development and production at trace level, and finds neither password in the output. It passed as written: no code change was needed.
- **Not verified:** a successful start against a live database, the logs of a running service after a connection is lost, `DB_URL_FILE`, `EHR_REDIS_URL` and the module services.

## 2026-12-22 - Production refuses a database connection that does not verify the server's name (ER-2)

- **Changed:** in a production-like environment the service now refuses to start (and `check` refuses) when `DB_URL` names another machine without `sslmode=verify-full`. `axa` alone also accepts `require` and `verify-ca`, which encrypt without checking whose certificate answered. The exemptions are `axa`'s: a loopback or Unix-socket database, and `DB_ALLOW_INSECURE=true`. The message does not hold the connection string.
- **Effect on an existing deployment:** one that uses `require` or `verify-ca` will not start after upgrading until it sets `verify-full` (with `sslrootcert` for a private CA). No clinical rule changed; the risk is an outage that was not expected, so the deployment notes should be read first.
- **Verified:** three unit tests and one test of the real binary (`check` and `start`). **Not verified:** a `verify-full` start against a live TLS database was not run for this change (the `service-pq-tls-db` gate does that in CI); the revenue cycle, patient administration, care pathway and other module services have their own settings and were not changed.

## 2026-12-21 - A care pathway module, copied from another repository and integrated

- **Added:** `modules/care-pathway`, a registry of clinical care pathway identities (not their content) with explainable duplicate matching: a matcher library, an Axum and `axa` service with PostgreSQL, a SvelteKit UI, and three vendored libraries (`entity-ref`, `integrity-mac`, `authentication-verifier`, with `src`, `benches` and manifests only). Renamed to this repository's convention; this repository's licence expression; a hazard log (five hazards, none accepted or closed); module README, AGENTS, CHANGELOG and backlog (CP-1 to CP-8). Wired as project `cpw` (gates `cpw-*`, jobs `cpw` and `cpw-ui`, deny matrix, hazard-log step, dependabot, hooks, MSRV, the three service census tests, the cryptography inventory rows CR-16 to CR-18, skill rows in 22 locales).
- **Changed to build here:** two unused dependencies removed; four rustdoc links made plain text; a contract test reads fixtures copied into the service's own `tests/fixtures`; advisory ignores in the five `deny.toml` files cut to the two that are needed, each with an expiry date; 176 links to files of the original repository turned into plain text.
- **Not done or not verified:** the service's database suites (about 130 tests) and the UI's browser tests were not run; the container image was not built; the `s3` and `fluvio` features were not built; the vendored libraries' own tests were not copied; no sign-in is configured (the token issuer is another service); the documents still describe a federation that is not here (CP-4); no clinician reviewed any matching weight or sensitive-code list; the hosted CI has not run the `cpw` jobs. The module's CHANGELOG has the detail.

## 2026-12-21 - Two more modules of pure rules: task management and handover, patient flow

- **Added:** `ward-tasks` (a task workflow validated before use, with state categories, one initial state, work-in-progress limits and a reason for waiting, after the project-portfolio-management service; a due state where no due time is unknown, never on time, and the overdue count says how many more could be; a handover that is complete only when the named incoming person acknowledged every item, with urgent items counted past a deadline) and `patient-flow` (a bed is available only when known free recently; a census with occupancy and shortfall as ranges when beds are unknown; discharge ready only when every criterion is recorded, the wait unknown rather than zero). 43 tests and 11 hazards, none accepted or closed. Wired into the `mods` project with the other six (now eight), the censuses, the docs, the skill and its 22 locale rows (machine-written, unreviewed).
- **No clinical content is built in:** no workflow, handover standard (SBAR was not read), response time, bed age limit or discharge criterion; each is data the caller supplies.
- **Not done or not verified:** no service, UI or storage; no clinician reviewed any rule; the open questions in each spec (handover structure, response times, who may acknowledge, where bed management lives against patient administration) are unanswered; the `mods` job has not run on GitHub. Not for clinical use.

## 2026-12-21 - Six modules of pure rules: laboratory, pharmacy, emergency department, operating theatre, maternity and neonatal, paediatrics

- **Added:** six standalone modules, each one pure Rust library (serde only) with its own spec, hazard log, backlog and licence files: `laboratory-results` (a result flag that says Unknown rather than Normal, and a delta check), `pharmacy-safety` (allergy, interaction and renal checks, a medicines reconciliation), `emergency-flow` (a time-to-treatment clock, a tracking-board order that never puts an untriaged patient last), `theatre-safety` (a checklist phase that a blank cannot tick, count reconciliation), `maternity-observations` (a banded early-warning chart as data, validated for gaps) and `paediatrics-safety` (a weight-based dose with a ceiling, the choice of a chart by age). 84 tests and 27 hazards, none accepted or closed. One `mods` project in the gates (five gates; the totals are in the checks), CI job, deny matrix, Dependabot, hooks, minimum-Rust check and the service's three censuses; the skill and its 22 locale rows (machine-written, no speaker has reviewed them).
- **No clinical content is built in.** No reference range, interaction, renal rule, dose rate, triage table, checklist item or early-warning chart was written, because none was read from a source; each is data the caller supplies with its source, and the tests use invented numbers for invented analytes and medicines. A site loading real content needs it chosen, read and reviewed by a clinician (each module's second task).
- **Not done or not verified:** no service, UI, storage or translations for any of the six; no clinician reviewed any rule; the open questions in each spec (licences, who owns the tables, units) are unanswered; the new `mods` job has not run on GitHub; the six modules were committed together, not one at a time. Not for clinical use.

## 2026-12-21 - An intensive care unit service and UI (ICU-16)

- **Added:** `intensive-care-unit-service-with-rust` (Axum and `axa`, stateless, loopback only, no sign-in; 16 tests through the real router) and `intensive-care-unit-ui-with-svelte` (SvelteKit 3 on the Lily Design System; SOFA, CAM-ICU and bundle forms and an about page; 12 unit tests and 9 browser tests with axe, light and dark, and without JavaScript), on the stack of the patient administration and decision support modules. Two more hazards (H-010 a blank sent as a value, H-011 an outage shown as a result), none accepted or closed. The browser tests found, and the unit tests fixed, a RASS check that let +5 through. The scores crate now counts a blank reason that arrives through serde as unrecorded, because a request skips the constructors that refuse one.
- **Wired in:** the `icu` gates now cover both crates, four new UI gates (`icu-ui-lint`, `-check`, `-unit`, `-browser`; 87 gates in all), a new `icu-ui` job, the minimum-Rust check, `cargo deny`, Dependabot, the pre-commit hook, the three service censuses (licence, crypto, advisory), the status counts, the docs, the skill and its 22 locale rows (machine-written, no speaker has reviewed them).
- **Not done or not verified:** no sign-in (the service refuses a non-loopback address), storage, flowsheet screen, translations of the UI, container image or OpenAPI document; no person has used the screens or tested them with assistive technology; no clinician reviewed anything; the scores keep their caveats (thresholds from summaries, not the papers). The new `icu-ui` job has not run on GitHub: the browser tests ran locally only. Not for clinical use.

## 2026-12-21 - Rename the patient administration module's directory

- **Changed:** `modules/patient-administration-service` is now `modules/patient-administration-system`, matching the name its crates, UI and apps already had (`patient-administration-system-*`). 1,833 files moved with no content change; 57 files elsewhere point at the new path (gates, CI, hooks, Dependabot, the service's censuses, the docs, the skill and its 22 locales, the generators). Earlier changelog and task entries were rewritten to the new path so their links still work; the history of the old path is in git.
- **Left as it was:** the six `.gitleaksignore` fingerprints, which name the old path because the commit they match (`198711e0b`) has it.
- **Not verified:** the hosted CI run on the new path, and the patient administration module's own tests (only the repository's smoke gates and census tests ran locally).

## 2026-12-21 - HO-7 decided: stay with ring for now

- **Decided (maintainer):** keep `ring` for token signatures (`jsonwebtoken` 9 through `axum-keycloak-auth`, and `rusty_paseto`). HO-7 is ticked as a decision, not as a removal: `cargo tree -i ring` still finds both.
- **Also:** HO-10 now says Codeberg is down (the maintainer: for weeks), so its push errors are the outage, not the key. Still open until it returns.
- **Not done:** no code or dependency change. Dependabot alerts 1 and 2 stay open (judged unreachable; a test shows it). To revisit when `axum-keycloak-auth` 0.9.0 is published.

## 2026-12-21 - Count the modules' tests in the status block (AC-16)

- **Added:** four rows in `spec/14-implementation-status.md`, written by `scripts/generate-status.sh`: clinical decision support tests (52), patient administration tests (1,874, plus 732 `#[ignore]`d for the database), its UI tests (247 unit, 130 browser) and intensive care unit tests (38). They are source-line counts, as the rest of the block is, not test runs.
- **Not done:** the patient administration database tests, mobile gates and the rest of AC-16 are still open. Nothing was run on GitHub for this change.

## 2026-12-21 - Fix the CI failures on the pushed commits

- **Fixed:** the advisory-expiry census array was one short after the intensive care module's `deny.toml` was added (a mistake of mine: I did not run the service's tests before pushing); `rust-msrv` stopped on the patient administration workspace for want of a root `rust-version` (added a `[workspace.package]` one, 1.98, the members' value); `pas-ui-lint` failed on a fresh checkout because `svelte-kit sync` had not written the tsconfig it extends (the gate now runs it); gitleaks reported six findings in the patient administration copy-in, all test fixtures (RFC 6238 secret, placeholder PEM text, a made-up carrier string, three test-only TLS keys that their README calls public), each listed in `.gitleaksignore` with the reason.
- **Verified locally:** gitleaks full history ("no leaks found"), the `advisory_expiry` tests, `rust-msrv` on every crate, the smoke gates. **Not verified:** the hosted run. The `icu` job itself passed on GitHub.

## 2026-12-21 - Add the intensive care unit module (ICU-1)

- **Added:** `modules/intensive-care-unit/`, standalone, with one pure Rust crate, `intensive-care-unit-scores-with-rust` (no IO, only `serde`; not published): the original SOFA score (SI units; a missing or impossible input gives that organ no score, the total none, and a floor), the CAM-ICU delirium screen with RASS (RASS -4 and -5 are Unassessable, never Negative), the ICU Liberation bundle record (a blank element is Unrecorded, never done), and the flowsheet rule that a raw device reading is never charted. 38 tests, both edges of every SOFA band. A specification with requirement ids, nine hazards (none accepted or closed), a backlog (ICU-1 to ICU-15) and five open questions.
- **Wired in:** project `icu` in `ci-local.sh`, `ci-changes.sh`, both hooks and `ci.yml` (job, deny matrix, hazard-log step, `ci-ok`), five gates (`icu-rust-fmt`, `-clippy`, `-test`, `-doc`, `icu-docs`; 83 gates in all), MSRV, Dependabot, and the service's licence, crypto and advisory censuses.
- **Not done or not verified:** every threshold comes from search summaries of the published tables, not the primary papers (Vincent 1996, Singer 2016, Ely 2001, Sessler 2002, the SCCM pages), and no clinician reviewed any of it (ICU-2, H-007). SOFA-2 (2025), APACHE, paediatric scores, plausible-range checks, flowsheet storage, device integration (HL7 v2, IEEE 11073, FHIR), titration and medication records, alerts, any service or UI are **not built**. Licence terms for the CAM-ICU worksheet were not read (ICU-OQ-1), so the crate is not published. The new module row in the 22 skill locale files is machine-written and not reviewed by a speaker. The new `icu` job has not run on GitHub; the gates ran locally only. Not for clinical use.

## 2026-12-21 - Research: openemr-rust and openehr-rust (ER, EH-18 to EH-29)

- **Added:** [`spec/lessons/openemr-rust/index.md`](spec/lessons/openemr-rust/index.md) (new), an update at the end of [`spec/lessons/openehr-rust/index.md`](spec/lessons/openehr-rust/index.md), plan.md §45 and §46, tasks ER-1 to ER-13 and EH-18 to EH-29, and open question OQ-ER1. Advice: take no code from either; take the audit findings as tests here.
- **Not done / not verified:** research only. Nothing from either repository was run, no figure was re-measured, and where a task asks whether this project already does something, that was not looked up. The licence reading of `openemr-rust` is not legal advice. No customer, clinician or Clinical Safety Officer was asked; no hazard row changed. Not clinical.

## 2026-12-21 - Document gate for the patient administration module (AC-16)

- **Changed:** six broken or private-item links in the module's doc comments (`hl7v2/src/escape.rs`, `domain/src/config/env.rs`, `domain/src/suspicions/profile.rs`, `src/noshow/assess.rs`, `src/referrals/mod.rs`) are plain text or escaped, with no change to behaviour. New gate `pas-rust-doc` (`cargo doc -D warnings --document-private-items`) runs in `--fast`, `--full` and the `pas` CI job. Canonical gate count 78.
- **Not done / not verified:** the gate is not in `--smoke`, like the other rustdoc gates; hosted CI has not run it. Not clinical.

## 2026-12-21 - Absorb the sibling electronic-patient-record repository's changes

- **Added:** the sibling's work since this repository forked, three-way merged on the branch `absorb-epr` (about 425 files): the `VC-6` refusal census and `H-106` (an unconfirmed referral cancellation returns to its sender as `cancel-requested`), late entries (`CA-9`), `ETag`/`If-Match` reads (`PR-6`), `Patient/$match` (`ID-6`), past-time reads (`EH-15`), pain scales, emergency-access review answers (`EC-11`), the matcher fuzz target (`CQ-30`), the slow-link load harness (`QA-6`), role pages under `docs/for`, hazard rows up to `H-106`, and migrations `20261218000058` and `20261218000059`. The merge base is the sibling commit `afe00190e`, renamed the way the fork renamed it, so names the fork kept on purpose (the key-config and salt strings, the gitleaks fingerprints) stay as they were here.
- **Changed:** `openapi.json` was regenerated and blessed with `EHR_BLESS=break`, because callers may now receive new values (`cancel-requested` and `cancelled` referral states, three `absent_reason` values). Deploy the UI before the service. `scripts/ci-changes.sh` lists three more files the UI's tests now read. The patient administration module's two advisory ignores now carry `expires 2027-03-01`, which the sibling's stricter `advisory_expiry` test requires.
- **Unchanged, on purpose:** this side's versions (service 0.2.1, domain 0.3.1, UI 0.2.1; the sibling's 0.3.0, 0.4.0 are not taken and nothing was released), lockfiles, generated documents, agent guides, the skill and its locales, and the CI scripts. The sibling's `20261220000060_axa_outbox_search_path.sql` is not taken: it repeats this side's published `20261220000058`. The sibling's `EHR_DB_SPLIT` form of LC-24 is not taken: `EHR_DB_SHARDS` already does that. Its 0.3.0 release notes are in the service changelog under Unreleased.
- **Not done / not verified:** the database, browser and container suites were not run; no Playwright run for the new UI pages; the sibling's text for the agent guides, tasks and CHANGELOG was not merged beyond what is listed (tasks the sibling closed are not ticked here); hosted CI has not run. Verified: all smoke gates, the service's database-free tests, the OpenAPI census, `cargo deny` advisories for the module. Clinical: hazard rows `H-093` to `H-106` arrive as the sibling wrote them, open and unreviewed; none accepted or closed.

## 2026-12-20 - Add the patient administration module (AC-15)

- **Added:** `modules/patient-administration-system`, copied from the standalone repository (version 0.52.0): an Axum and `axa` service with domain, HL7 v2 and migrations crates, a dashboard, a SvelteKit UI and two patient apps, with its own specification, hazard log and backlog. Gates `pas-rust-fmt`, `-clippy`, `-test`, `pas-checked-arithmetic`, `pas-crypto` and `pas-ui-lint`, `-check`, `-unit` run from `ci-local.sh` (project `pas`) and two CI jobs; hooks, Dependabot, `cargo deny`, the minimum-Rust check and the sign-off job's hazard-log step cover it. The service's advisory, crypto and licence censuses name it. `governance/crypto-inventory.csv` gains `rand_chacha` (CR-09) and `sha1_smol` (CR-15, uuid version 5 names, no secrecy use). The user skill and its 22 locales list it (machine-written, unreviewed).
- **Changed in the copy:** its `scripts/check-hazard-log.py` reads the base with `ref:./path`. Run from a subdirectory the old form looked at the repository root and silently skipped the append-only check.
- **Changed at the root:** `scripts/check-checked-arithmetic.py` skips the module, which runs the same rules against its own baseline (`pas-checked-arithmetic`, 10 held hits), so its hits do not count against the record's baseline.
- **Unchanged:** the record does not call it; OQ-PA1 stays open.
- **Not done / not verified:** its 732 database tests, browser suites and mobile apps were not run, and there is no gate for them or for rustdoc (six broken links), see AC-16. Verified here: clippy, 1,142 database-free tests, doctests, `cargo deny`, Rust 1.98 build, UI lint, check and 469 unit tests. Hosted CI has not run the new jobs. Clinical: no clinical safety officer has reviewed it; no hazard row changed.

## 2026-12-20 - Publish revenue-cycle-management 0.1.1

- **Changed:** the README's link to the specification follows the crate's new directory, so the link on its crates.io page works. No code change from 0.1.0.
- **Not done / not verified:** not reviewed by a billing professional; hosted CI had not run on this version when it was published. Not clinical.

## 2026-12-20 - Move the revenue cycle management library and UI beside their service

- **Changed:** `modules/revenue-cycle-management` and `modules/revenue-cycle-management-ui-with-svelte` are now in `modules/revenue-cycle-management-service/`, beside the service. Paths in the gates, hooks, CI, censuses and documents follow. Names, versions and behaviour are the same.
- **Not done / not verified:** the crate was not published again, so the specification link on its crates.io page (0.1.0) still names the old directory; hosted CI has not run with the new paths. Not clinical.

## 2026-12-20 - A test that the jsonwebtoken advisory is not reachable (HO-7)

- **Added:** a unit test in `src/auth.rs`: tokens the realm signed, with an `nbf` or `exp` of the wrong JSON type, are refused, and well-formed ones pass. It guards against `GHSA-h395-gr6q-cpjc` (CVE-2026-25537) in `jsonwebtoken` 9.3.1, which comes through `axum-keycloak-auth`.
- **Clinical risk:** none: a test and a backlog note; sign-in is unchanged. No hazard row changed.
- **Not done / not verified:** the old `jsonwebtoken` is still in both lockfiles, so Dependabot alerts #1 and #2 stay open until `axum-keycloak-auth` 0.9 is published. The database suites were not run. Verified: the `auth` unit tests and `service-clippy`.

## 2026-12-20 - Move the revenue cycle management service into its own directory

- **Changed:** `modules/revenue-cycle-management-service-with-rust` is now `modules/revenue-cycle-management-service/revenue-cycle-management-service-with-rust`. Paths in the gates, hooks, CI, censuses and documents follow. The crate's name, its endpoints and its port are the same.
- **Not done / not verified:** the library and the UI stay where they were; hosted CI has not run with the new path. Not clinical.

## 2026-12-20 - Development Keycloak updated to 26.8.3 (security)

- **Changed:** `compose.yaml` runs Keycloak 26.8.3, from 26.3.0. 26.8.3 fixes CVE-2026-127227, CVE-2026-114461, CVE-2026-133434, CVE-2026-112206 and CVE-2026-18967; CVE-2026-18963 was fixed in 26.7.2.
- **Clinical risk:** none: development identity provider only. No hazard row changed.
- **Not done / not verified:** upgrading an existing 26.3.0 database and the real-stack sign-in tests were not run. Verified: a fresh 26.8.3 imports the realm and serves its OpenID Connect discovery document.

## 2026-12-20 - Add the clinical decision support module

- **Added:** `modules/clinical-decision-support`, a standalone module with its own specification, backlog, changelog and hazard log: a NEWS2 crate, a rules engine, a CDS Hooks 2.0 service and a UI. Seven gates (`cds-*`) call the module's own scripts from `ci-local.sh` and CI; the hooks, Dependabot, the minimum-Rust check, `cargo deny` and the service's licence, advisory and crypto censuses cover it. The sign-off job checks the module's hazard log too, and a `clinical-impact` pull request that changes only the module must change the module's log.
- **Unchanged:** the record does not call it, and decision support stays out of scope for 1.0.
- **Not done / not verified:** no clinician has reviewed it, and it has no sign-in, so it listens on the local machine only; English only; no container image, coverage floor or load test; CodeQL's JavaScript analysis does not start for a change to its UI alone; hosted CI has not run the new jobs. Clinical: its 13 hazards are in its own log, none accepted or closed.

## 2026-12-20 - Add a service and a UI for revenue cycle management (RV-5, RV-6)

- **Added:** `modules/revenue-cycle-management-service/revenue-cycle-management-service-with-rust` (Axum, `axa` 0.27): seven stateless endpoints over the `revenue-cycle-management` library. `modules/revenue-cycle-management-ui-with-svelte` (SvelteKit 3, Lily Design System): pages to check a claim, work out a payment plan and work out two measures. Eight new gates (`rcm-service-*`, `rcm-ui-*`) run in `ci-local.sh` and CI; the minimum-Rust check, `cargo deny`, Dependabot, the hooks and the service's licence, advisory and crypto censuses cover both.
- **Unchanged:** the library stays free of web code, and the record's service and UI do not call any of this. Billing stays out of scope for 1.0.
- **Not done / not verified:** no sign-in, storage or audit, so the service refuses to start in production; no pages for charge capture, payments or aged balances; English only; no container image, coverage floor or load test; CodeQL's JavaScript analysis does not start for a change to this UI alone; not reviewed by a billing professional; hosted CI has not run the new jobs. Not clinical.

## 2026-12-20 - Publish domain 0.3.1, service 0.2.1 and bump UI to 0.2.1

- **Changed:** bumped `electronic-health-record-domain` from `0.3.0` to `0.3.1`, `electronic-health-record` from `0.2.0` to `0.2.1` (adopting `electronic-health-record-matcher` `0.10.1` with the `CQ-60` combining-mark fix, plus `axa` `0.27.0`, `snomed` `0.62.0`, `fhir` `4.2.11`, `er7` `0.5.3`, `aws-lc-rs` `1.20`, and `PQ-1`/`PQ-6`), and `electronic-health-record-ui` from `0.2.0` to `0.2.1`; updated `openapi.json`, `H-001`, `CQ-60`, `AGENTS.md`, crate/UI changelogs, and `spec/14-implementation-status.md`.
- **Not done / not verified:** `H-001` remains `controlled-unreviewed` pending Clinical Safety Officer review (including differing national-number sets); UI container image not rebuilt locally for `0.2.1`.

## 2026-12-20 - Publish electronic-health-record-matcher 0.10.1

- **Changed:** bumped `electronic-health-record-matcher` from `0.10.0` to `0.10.1` (shipping the `CQ-60` combining-mark fix) and moved its `CHANGELOG.md` `[Unreleased]` entry to `[0.10.1] - 2026-12-20`.
- **Not done / not verified:** not reviewed by a clinician or Indic-language speaker; real-data labelled corpus evaluation (`ID-1`) still pending.

## 2026-12-20 - Sync code blocks and tokens in skill locale files (docs-links)

- **Changed:** updated the 44 locale files under `skills/electronic-health-record-skill/locales/` and `skills/electronic-health-record-maintainer-skill/locales/` so fenced code blocks and inline tokens (`sh scripts/try-it.sh up`, `/fhir/R4`, `/fhir/R5`, `sh scripts/ci-local.sh --changed`, `--fast`, SvelteKit 3.5) match the English `SKILL.md` files (`sh scripts/gates/docs-links.sh`: 44 of 44 locale files, 0 problems).
- **Not done / not verified:** surrounding prose in the 22 other-locale files was not re-translated (English `SKILL.md` remains authoritative). Not clinical.

## 2026-12-20 - Add the revenue cycle management module (RV-1)

- **Added:** `modules/revenue-cycle-management`, the crate `revenue-cycle-management` 0.1.0: a pure library for eligibility, charge capture, claim scrubbing and status, payment posting, denials, receivables and payment plans. New gates `rcm-fmt`, `rcm-clippy`, `rcm-test` and `rcm-doc` run in `ci-local.sh` (project `rcm`) and in a CI job; the minimum-Rust check, `cargo deny`, Dependabot, the hooks and the service's crate, licence, advisory and crypto censuses cover it.
- **Unchanged:** billing stays out of scope for 1.0. The service does not depend on the crate and stores no price or balance.
- **Not done / not verified:** no exchange format, code set, price list or payer rule; not reviewed by a billing professional; no real claim processed; no coverage floor, benchmark or release SBOM for the crate; the skills and their translations do not mention it. Not clinical.

## 2026-12-20 - Align AGENTS.md, README.md, skills, and tasks with implementation status (AC-13)

- **Changed:** updated root/service/matcher/UI `AGENTS.md`, root `README.md`, `skills/electronic-health-record-skill/SKILL.md`, `skills/electronic-health-record-maintainer-skill/SKILL.md`, and `electronic-health-record-skill/SKILL.md` to remove stale statements that built capabilities are unbuilt, preserve the M0 not-for-clinical-use warning, and point changing capability lists to `spec/14-implementation-status.md` and project specs. Ticked `AC-13` and refreshed the `update-prompt.md` summary in `tasks.md`; regenerated `spec/14-implementation-status.md`, `llms.txt`, and `llms.json`.
- **Not done / not verified:** the 22 machine-written `skills/*/locales/*.md` translations were not re-translated (English `SKILL.md` remains authoritative). Not clinical.

## 2026-12-20 - Upgrade axa 0.27, snomed 0.62, fhir 4.2.11, er7 0.5.3, aws-lc-rs 1.20

- **Changed:**
  - `electronic-health-record-service-with-rust/Cargo.toml`: `axa` 0.25.0 → 0.27.0, `axa-test` 0.16.0 → 0.18.0, `aws-lc-rs` 1.19 → 1.20, `er7` 0.5.1 → 0.5.3 (matching `hl7-2` 0.7.1), `fhir` 4.2.9 → 4.2.11, `snomed` 0.61.0 → 0.62.0; updated `Cargo.lock` and `fuzz/Cargo.lock` with targeted `-p` flags enforcing the 2-day minimum publish age.
  - Added migration `20261220000058_axa_outbox_search_path.sql` and wired it into `outbox::tests::the_migration_makes_the_tables_axa_outbox_expects` so `axa_outbox_owe()` and `axa_outbox_follow()` (`SECURITY DEFINER`) lock `SET search_path = pg_catalog`, refuse `pg_temp%` trigger schemas, schema-qualify `axa_outbox_owed`, and include `axa-transactional-outbox` 0.5.2's conditional `axa_outbox_owed_line` index rebuild (`spec/schema-map.md` unchanged).
  - Checked `cargo tree -i chrono`: still present transitively via `expect-json` → `axum-test` → `axa-test` 0.18.0, so `RUSTSEC-2026-0543` remains in `deny.toml`.
  - Verified: `cargo deny check` (matcher and service: advisories/bans/licenses/sources ok), `RUSTUP_TOOLCHAIN=1.98/1.99/1.100.1 cargo check --all-targets --locked` (matcher and service), `make ci-minimum-supported-rust-version`, `make test-benchmarks`, `make test-coverage`, and all 17 `outbox_store::` DB tests on a fresh PostgreSQL 19 scratch database.
- **Not done / not verified:** `snomed` 0.62, `fhir` 4.2.11, and `er7` 0.5.3 release notes were not read in full; `fuzz` targets were not rebuilt or run against the updated `fuzz/Cargo.lock`; full DB/browser/CI suites run in the next steps. Not clinical.

## 2026-12-20 - Extend crypto inventory to all lockfiles and verify audit chain across scheme change (PQ-1, PQ-6)

- **Changed:**
  - `tests/crypto_inventory.rs` now checks `Cargo.lock`, `fuzz/Cargo.lock`, the matcher's `Cargo.lock`, and cryptographic npm packages in the UI's `pnpm-lock.yaml` against `governance/crypto-inventory.csv` (and catches planted matcher and UI dependencies); `scripts/ci-changes.sh` routes `electronic-health-record-ui-with-svelte/pnpm-lock.yaml` to `ui` and `rust` (`sh scripts/test_ci_changes.sh` passes).
  - `tests/audit_chain.rs::chain_verifies_link_continuity_and_later_rows_across_a_scheme_change` tests a keyed chain transitioning from `d1.` to an unknown `d9.` scheme and back to `d1.`, confirming `Verdict::Unchecked` names the unknown scheme while tampering after the boundary or breaking `prev_digest` across either boundary returns `Verdict::Broken`.
  - Updated `spec/post-quantum-cryptography/project.md`, `spec/index.md`, and `tasks.md` (`SE-12`) to match the implemented state (including `service-pq-tls-db` in CI).
- **Not done / not verified:** inventory matching still goes by package name (a cryptographically relevant package with an unrelated name can slip past); `PQ-5` outbound and database connection counts, `PQ-8` (Keycloak ML-DSA), `PQ-9` security-officer review, and `PQ-10` release signing remain open. Not clinical.

## 2026-12-20 - Finish assessing the 2026-12-14 Codex audit and delete the raw file

- **Changed:** moved the remaining advice, first experiments, and guardrails from `docs/audits/codex/index.md` into `tasks.md` (`AC-12` expanded for reminder processing and registration lock / matcher tokenization; `AC-13` added for stale agent/user guides), replaced the link to the raw file with its git history reference, deleted `docs/audits/codex/index.md`, and regenerated `spec/14-implementation-status.md`, `llms.txt`, and `llms.json`.
- **Not done / not verified:** documentation only; `AC-4` still waits on the Clinical Safety Officer's decision, and the `AC-12` benchmarks have not been run. Not clinical.

## 2026-12-20 - User skill lists the modules (AC-14)

- **Changed:** `skills/electronic-health-record-skill/SKILL.md` now says nine projects and lists the revenue cycle management and clinical decision support modules; the 22 locale files carry the same rows and count in machine translation (check-skill-locales: 44 of 44 files, 0 problems).
- **Not done / not verified:** no speaker reviewed the new lines, and they are not claimed reviewed; the translations were written by me and checked for shape only. Not clinical.

## 2026-12-20 - Review of the module and release commits; harmonize

- **Reviewed:** the 14 commits after `b6d3a4e30` (PQC lockfile inventory, axa 0.27 and related bumps, matcher 0.10.1, domain 0.3.1, service 0.2.1 and revenue-cycle-management 0.1.1 releases, the revenue cycle management service and UI, the clinical decision support module, the Keycloak update, the HO-7 test). `ci-local.sh --changed b6d3a4e30` passes all 40 smoke gates; the docs, status, llms, schema-map, gates, requirements-trace, measures, link (`check-links.py` and lychee) checks are current. CI, the hooks and Dependabot already cover `modules/`.
- **Changed:** root `AGENTS.md` said the last of nine projects came in four parts; it is the clinical decision support one (sixth row). The three clinical decision support crates and the revenue cycle management service gain the `repository` and `homepage` the other crates carry (metadata only; `cargo metadata` parses each).
- **Not done / not verified:** the full and integration suites, the browser tests of the new UIs and CI were not run; no clinical content was reviewed (the clinical decision support module says no clinician has). The user skill's project list is stale (see `AC-14`) and was left alone: its 44 machine-translated locale files must change with it. Dependency specs differ in style between the three service manifests (`"1"` against `"1.0"`), left as they are. Not clinical.

## 2026-12-20 - Matcher lockfile: three patch updates

- **Changed:** `electronic-health-record-matcher-with-rust/Cargo.lock`: `autocfg` 1.5.2, `cc` 1.14.0, `find-msvc-tools` 0.1.18 (build-time only; all past the 2-day minimum age; `cc` 1.15.0 is newer but only 47 hours old, so not taken). Matcher fmt, arithmetic clippy and smoke tests pass.
- **Not done / not verified:** the exhaustive matcher grids, rustdoc and CI were not run. **Noticed, not changed:** the service lockfile cannot be re-resolved until `electronic-health-record-matcher` 0.10.0 is 2 days old (about 2026-12-22) without `CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE=allow`; builds with the committed lock and `--locked` are unaffected, and so are CI's. Not clinical.

## 2026-12-20 - Tick HO-2 and HO-9

- **Changed:** `tasks.md` HO-2 and HO-9 are ticked with what landed today; the status block follows.
- **Not done / not verified:** documentation only. The five Dependabot pull requests are not closed, and the Rust 1.100.1 image bump named in HO-2 was not re-checked (the pinned toolchain is already 1.100.1). Not clinical.

## 2026-12-20 - Silence the one svelte-check warning on /privacy

- **Changed:** `src/routes/privacy/+page.svelte` carries `svelte-ignore a11y_no_noninteractive_tabindex` with its reason: the scrollable table region is named and focusable on purpose so a keyboard can scroll it (WCAG 1.4.10). `svelte-check` now reports 0 warnings; lint and vitest (740 passed) pass.
- **Not done / not verified:** the Playwright suite was not re-run after this comment-only change (it passed, with axe, before it). The focus behaviour is unchanged. Not clinical.

## 2026-12-20 - Take the UI npm group (Dependabot #5)

- **Changed:** the 13 updates of Dependabot #5, applied from its diff (`package.json`, `pnpm-lock.yaml`): among them `svelte` 5.61.1, `@sveltejs/kit` 3.5.3, `vite` 8.4.4, `@playwright/test` 1.66.0 and `svelte-check` 4.8.1 (so HO-9's #23 is covered). `pnpm install --frozen-lockfile`, lint, `check` (0 errors; the one existing `/privacy` tabindex warning), `check:tests`, vitest (740 passed, 2 skipped) and Playwright (376 passed) all pass.
- **Not done / not verified:** release notes were not read; the 2-day minimum age was taken from Dependabot's own cooldown, not re-checked per package; `syncpack` and `pnpm audit` were not run; the UI container image was not built. The pull request is left open for you to close. Not clinical.

## 2026-12-20 - Take Kotlin 2.5.0, Gradle 9.9.4 and Compose BOM 2026.12.00 (Dependabot #6, #4, #2)

- **Changed:** the three Dependabot changes, applied by hand (#2 conflicted with #6 in `libs.versions.toml`). The wrapper's `distributionSha256Sum` was compared with the one Gradle publishes (match). Kotlin 2.5 warns on an unused return value, and `-Werror` is on, so `HomeScreenTest.layoutOf` now asserts the layout action's result instead of dropping it; `-Werror` was not weakened.
- **Not done / not verified:** `mobile-kotlin-test.sh` and `mobile-kotlin-build.sh` passed on JDK 25; no emulator or device run, and no Android lint or release build. The three pull requests are left open for you to close. Not clinical.

## 2026-12-20 - Toolchain checks: lychee, Node pin, preflight

- **Changed:** `lychee.toml` excludes GitHub line anchors (`#L19`), which lychee's fragment check wrongly reported (5 errors, now 0; `scripts/check-links.py` already passed). Added a root `mise.toml` pinning Node 26 (matches `engines.node`). `scripts/preflight.sh` fails a `--full` run when the Node major differs, naming `mise install`; `scripts/test_preflight.sh` covers it (12 checks pass). `cargo deny check` passes. lychee 0.24.2 was installed by you; my Homebrew attempt failed on permissions and my mise copy was removed.
- **Not done / not verified:** no JDK, Android SDK or Xcode version checks in the preflight (those gates already pass or SKIP); `mise.toml` does not pin Java, pnpm or lychee; `--full` itself was not run. Not clinical.

## 2026-12-20 - Take snomed 0.61.0 (Dependabot #1)

- **Changed:** the service's `snomed` is 0.61.0 (with `snomed-owl`, `-rf2`, `-store` and the other `snomed-*` crates it brings), done by hand in `Cargo.toml` and `Cargo.lock`. `cargo check --workspace --all-targets`, `ci-local.sh --changed` (fmt, arithmetic, clippy, smoke tests) and the database gate (331 tests, 2 shards) pass.
- **Also:** `fuzz/Cargo.lock` follows `snomed` 0.61.0. The three fuzz targets (`fhir_patient`, `hl7_adt`, `mllp_frame`) each ran 20 s on nightly with no crash (16,741 / 15,824 / 18,126 runs); that is a smoke run, not a campaign.
- **Not done / not verified:** the 0.61 release notes were not read in full, so new features are not adopted; `cargo deny`, the FHIR validator tests and CI were not run; the 2-day minimum age was met by cargo's own check. Pull request #1 is left open for you to close. Terminology behaviour is unchanged by the tests, but a clinician-visible code lookup change was not separately reviewed; the hazard log was not touched.

## 2026-12-20 - Fuzz lockfile follows the matcher rename

- **Changed:** `electronic-health-record-service-with-rust/fuzz/Cargo.lock` now names `electronic-health-record-matcher` 0.10.0 instead of `electronic-patient-record-matcher`; nothing else moved.
- **Not done / not verified:** the fuzz targets were not built or run (needs nightly and cargo-fuzz). Updated with the minimum-age check off for our own crate. Not clinical.

## 2026-12-20 - Shard the service database gate (LC-24)

- **Changed:** `scripts/gates/service-database.sh` takes `EHR_DB_SHARDS=<n>` (opt-in): after one build it splits the tests over `n` databases and runs the parts at once, failing unless all listed tests ran. Two shards took 54.4 s against 103.6 s unsharded (331 tests, new database, warm build). See [TO-DB-3](spec/tests/optimizations/index.md).
- **Not done / not verified:** off by default and not wired into CI or `ci-local.sh`; only 1 and 2 shards were run; nextest ignores it; a failing test's output was not exercised under shards. No test suite other than the database gate ran. Not clinical.

## 2026-12-20 - Publish the matcher and domain crates under the new names

- **Changed:** published `electronic-health-record-matcher` 0.10.0 and `electronic-health-record-domain` 0.3.0 to crates.io. The service now depends on the matcher under its new name instead of the former `electronic-patient-record-matcher`; `Cargo.lock` follows.
- **Not done / not verified:** the lock update ran with `CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE=allow` because the new matcher was under the 2-day minimum age; only our own crate was newly resolved. Only `cargo check --workspace` and publish verification ran, not the test suites, the fuzz lockfile (still names the old crate) or CI. The service crate was not yet published when this was written. Not clinical: no behaviour changed.

## 2026-12-19 - Recheck mirror pushes when local inputs change

- The pre-push hook now checks untracked file contents, binary patches and gate settings before reusing a pass.
  A failed gate clears the saved result. Incomplete input forces fresh checks. See [local CI](spec/local-ci.md).
- The regression tests simulate mirror pushes in a temporary repository. They do not measure cold builds or
  concurrent pushes. No clinical behaviour changed.

## 2026-12-19 - Specify test and local CI optimizations (TO)

- **Changed:**
  - Added [`spec/tests/optimizations/index.md`](spec/tests/optimizations/index.md) (`TO-SAFE-*`, `TO-TIER-*`, `TO-CHG-*`, `TO-RUST-*`, `TO-CPU-*`, `TO-UI-*`, `TO-DB-*`, `TO-MOB-*`, `TO-HOOK-*`, `TO-MEAS-*`, `TO-VER-*`, `TO-OPEN-*`) specifying the repository's smoke-first, change-scoped, cache-preserving, pure-CPU, Vitest `node`, and 4-mirror pre-push optimizations.
  - Linked the specification from [`spec/index.md`](spec/index.md), [`spec/11-testing-strategy.md`](spec/11-testing-strategy.md), [`spec/local-ci.md`](spec/local-ci.md), and [`scripts/generate-llms.py`](scripts/generate-llms.py) (`llms.txt`, `llms.json`).
- **Not done / not verified:** documentation-only specification change; runtime timings cited are the 2026-12-18 measurements from `LC-26`, `LC-22`, `LC-27`, and `LC-23`, not re-timed under a fresh full run (`ci-local.sh --full`). Not clinical: no rule, threshold or clinical wording changed.






































## 2026-12-18 - ci-ok fails on a job that never ran

- **Found:** on `9f60814d8` GitHub had no macOS runner for the iOS job. The run was marked failed, but `ci-ok` passed: it refused only
  `failure` and `cancelled`, and GitHub gave the result as `abandoned`. `release.yml` trusts `ci-ok`, so a release could have gone
  out with a job untested.
- **Fixed:** `ci-ok` passes only when every job is `success` or `skipped`, and names the ones that are not. `scripts/test_check_gates.sh`
  runs the workflow's own command on sample results, `abandoned` and a missing result among them.
- **Not done / not verified:** the new step has not run on GitHub. `skipped` still passes, so a job skipped for a wrong reason is not
  caught here. Not clinical: no rule, threshold or clinical wording changed.

## 2026-12-18 - Deduplicate pre-push checks across mirrored remotes and default hook to --smoke (LC-23)

- **Changed:**
  - Updated `.githooks/pre-push` to classify pushed paths via `scripts/ci-changes.sh --local-projects`, default to `--smoke` (`EHR_PRE_PUSH_MODE=smoke|fast|full|off`), and deduplicate across mirrored `pushurl`s using `target/ci-local/pre-push.stamp` (SHA-256 of mode, script-test flag, `HEAD`, `git status --porcelain`, `git diff HEAD`, and `.private-identifiers.local` when present; older mirrors needing extra projects run only the missing delta).
  - Extended `scripts/test_pre_push.sh` with `CHANGELOG.md`, `SECURITY.md`, 4-mirror deduplication, older-mirror delta execution, failed-run retry, dirty-tree and mode-change invalidation tests.
  - Updated `spec/local-ci.md` and `AGENTS.md`.
- **Not done / not verified:** not exercised against live remote repositories on a multi-remote `git push`. Not clinical: no rule, threshold or clinical wording changed.

## 2026-12-18 - Add --smoke and --changed modes to scripts/ci-local.sh (LC-27)

- **Changed:**
  - Added `--smoke` (cheap-first, fail-fast by default; `--keep-going` overrides) and `--changed [base]` (classifies working-tree or commit-range files via `scripts/ci-changes.sh --local-projects`, defaulting to `--smoke`) to `scripts/ci-local.sh`, deferring integration binaries, exhaustive matcher property grids, `rustdoc`, database, browser and container suites to `--fast`, `--full` and free GitHub Actions CI.
  - Added `scripts/test_ci_local.sh` and wired it into `scripts/gates/docs-hooks.sh`.
  - Updated `spec/local-ci.md`, `AGENTS.md`, `CONTRIBUTING.md`, `scripts/generate-llms.py`, `llms.txt` and `llms.json`.
  - Measured warm `--smoke` runs: `docs` 3.85 s (2.78 s user), `matcher` 1.73 s (0.93 s user), `service` 6.14 s (13.18 s user), `ui` 12.19 s (27.35 s user).
- **Not done / not verified:** `--smoke` skips `tests/main.rs` integration/census tests and `rustdoc` locally, relying on `--fast` or GitHub Actions CI; `--changed upstream` was not tested against a live remote tracking branch. Not clinical: no rule, threshold or clinical wording changed.

## 2026-12-18 - Separate matcher-only CI jobs and add local change classifier (LC-22)

- **Changed:**
  - Added `service=true|false` to `scripts/ci-changes.sh` and `.github/workflows/ci.yml` (`changes` job) so matcher-only changes (`rust=true service=false`) still run `matcher`, `api` (including cross-project census tests), `msrv`, `deny`, `coverage` and CodeQL while skipping `api-db`, `fhir-validator` and the 15-minute `container` image build; UI `src/` edits also skip `api-db` and `fhir-validator`; `scripts/load/*` routes to `rust` + `service` instead of mobile runners; `operations/monitoring/*` routes to `rust`.
  - Added `--local-projects` and `--needs-script-docs` modes to `scripts/ci-changes.sh` so local tooling shares one path classifier (deferring cross-project Rust censuses for UI/matcher-only local edits to GitHub CI).
  - Updated `scripts/test_ci_changes.sh` with `--local-projects` assertions and `service=true` checks for external files read by `#[ignore]` database/FHIR tests.
- **Not done / not verified:** GitHub Actions CI was not run on a live matcher-only or UI-only push; local `ci-local.sh --changed` and `.githooks/pre-push` integration follow in `LC-27` and `LC-23`. Not clinical: no rule, threshold or clinical wording changed.

## 2026-12-18 - Eliminate Cargo clippy cache ping-pong and speed up pure-CPU tests (LC-26)

- **Changed:**
  - Moved the 16 `RCA-ENF-1` arithmetic, conversion and allow-attribute lints into `#![cfg_attr(not(test), deny(...))]` in the service, domain and matcher `lib.rs` crate roots and `#![deny(...)]` in `src/bin/main.rs` and matcher `src/main.rs`, and simplified `scripts/gates/service-clippy-arithmetic.sh` and `matcher-clippy-arithmetic.sh` to `-- -D warnings` so they share Cargo's fingerprint cache with `*-clippy.sh` (`15.47 s + 30.71 s` / `44.47 s` user CPU -> `1.34 s + 2.03 s` / `0.29 s` user CPU warm, 0 crates re-checked).
  - Stopped `scripts/ci-local.sh` from unconditionally exporting `CC`/`CXX`/`HOST_CC`/`HOST_CXX` when `kache` is not active (avoiding `cc-rs` rebuilds of native dependencies) and `unset` `RUSTC_WRAPPER`.
  - Refactored `policy::tests::invariants_hold_across_the_whole_matrix` to reuse `Request` and `BreakGlass` allocations, borrow `Obligation::Mask`, format diagnostics lazily and assert `allows == 150_864` (`23.45 s` / `18.33 s` user CPU -> `5.03 s` / `4.34 s` user CPU warm).
  - Added `[profile.dev.package."*"] opt-level = 2` and `[profile.test] opt-level = 1` (`overflow-checks = true`) in `electronic-health-record-matcher-with-rust/Cargo.toml` and upper-triangle iteration in `matching::compare_is_symmetric_over_a_grid` (`matcher-test.sh` warm `59.85 s` / `23.88 s` user CPU -> `4.72 s` / `3.15 s` user CPU).
  - Added `// @vitest-environment node` to 44 pure TypeScript unit test files (`ui-unit.sh --coverage` user CPU `33.68 s` -> `18.83 s`, 740 passed, 2 skipped, 99.33% line / 97.41% branch coverage).
  - Replaced the 122-`grep` loop in `scripts/generate-status.sh` with a single `awk` pass (`2.49 s` -> `1.24 s`).
- **Not done / not verified:** `[profile.test] opt-level = 1` was not enabled on the service workspace; `hooks-server.test.ts` remains on `jsdom` (2 redirect tests failed on `node`); GitHub Actions CI was not run. Not clinical: no rule, threshold or clinical wording changed.

## 2026-12-18 - electronic-patient-record stays a separate project (ADR 0015)

- **Decided (maintainer):** `electronic-patient-record` keeps its own repositories, site and published crates; it is not transferred,
  renamed or deleted. Recorded in ADR 0015, the scope and the glossary.
- **Not done / not verified:** what the other project is for, who maintains it, and whether fixes are carried between the two are
  not decided. Nothing on GitHub or crates.io was changed. Not clinical: no rule, threshold or clinical wording changed.

## 2026-12-18 - The repository and its site are now plural: electronic-health-records

- **Changed:** the GitHub organisation and repository are `electronic-health-records/electronic-health-records`, and the site is
  `electronic-health-records.github.io`. Links, clone commands, crate metadata, image labels, `security.txt`, the sitemaps and
  `llms.txt` follow, here and in the site repository. Older entries below use the new addresses too.
- **Kept singular on purpose:** the projects inside the repository (`electronic-health-record-*`), the crates, the binary, the token
  audience, the Compose project (so its volumes keep their names) and the product name.
- **Not done / not verified:** on this date GitHub had no `electronic-health-records.github.io` repository or site (404), so links
  to the site lead nowhere until it is there. Not clinical: no rule, threshold or clinical wording changed.

## 2026-12-18 - Renamed: electronic patient record (EPR) is now electronic health record (EHR)

- **Changed:** the name everywhere: directories, crates, binary, UI package, the mobile apps' packages and bundle names,
  database names, documents and links. With it, names a deployment uses: settings `EPR_*` are `EHR_*`, metrics and
  their alerts `epr_*` are `ehr_*`, cookies `epr_session`, `epr_login` and `epr-theme` are `ehr…`, the Keycloak
  realm and clients `epr`, `epr-api`, `epr-web` are `ehr…`, the default token audience is `electronic-health-record`,
  integration tokens start `ehr_`, and FHIR `urn:epr:*` and OpenAPI `x-epr-*` are `urn:ehr:*` and `x-ehr-*`. There is no
  fallback to an old name: a deployment must change its settings, issue new integration tokens, and rename or recreate its
  database; users sign in again. Older entries below use the new name too, except where they name a crate on crates.io.
- **Translations:** the name in the web UI, the mobile apps, the skills and the discussion texts now says "health record" in each
  language whose words said "patient record" or named a medical record. Spanish, Italian and Russian are unchanged: their usual term
  for an electronic health record does not say "patient". Machine-written; **not reviewed by a speaker of any of these languages**.
- **Kept on purpose:** the bytes `epr-audit/1;` and the key-derivation name in `src/audit.rs`, so existing audit chains still
  verify; the salt in `src/exports.rs`; the advisory-lock keys; the PAS's own referral source `epr`; the commit
  fingerprints in `.gitleaksignore`; other organisations' titles, product names, quotations and URLs.
- **Not done / not verified:** no crate is published under its new name, so the service takes the matcher from crates.io as
  `electronic-patient-record-matcher` 0.10.0 under the new name, and the new `docs.rs` links lead nowhere until the crates are
  published. No existing deployment or database was migrated. Not clinical: no rule, threshold or clinical wording changed.

## 2026-12-18 - A disputed entry keeps its notice after an unmerge (AC-3, H-035)

- **Clinical risk:** when a patient disputed an entry through a merged record and the records were later taken apart, the reader of the entry was no longer told of the dispute. The hazard log has the new control; its status and rating are unchanged.
- **Fixed (service):** the notice follows the entry, in the allergy and observation lists and the FHIR searches. Requests already parted from their entry are shown again at once: nothing stored changes and there is no migration.
- **Changed (API):** after an unmerge a request is listed on both records. It is decided on the one that holds the entry; on the other, a deciding step is 422 and says why. The person who asked can still withdraw or disagree where they asked.
- **Tested:** an allergy and an observation through a chain of two merges, taken apart one at a time, on PostgreSQL 19, and the same over HTTP with login on. Both tests failed on the old code.
- **Not done / not verified:**
  - The unmerge does not say that a request is open.
  - After a split the words of the request can be read on both records; a privacy officer has not looked at that.
  - The clinician page was not changed, and how it shows the new 422 was not looked at.

## 2026-12-18 - Checks for records the identity defects may have left (AC-11, H-002, H-021)

- **Added (operations):** three read-only queries in `operations/data-checks`: an identifier held by more than one current patient, with the version that added it; two current patients with one name and birth date; and given names an HL7 message took off a record.
- **For a deployment:** run them once after taking the fixes for AC-1, AC-2 and AC-5. Every row is for a person to review: some will be right as they are.
- **Tested:** each against PostgreSQL 19 with the shape its defect left and the near misses that must not be listed. The third also found the record that the old code had damaged in AC-5's own test run.
- **Not done / not verified:**
  - Not run on any real database, and not timed on a large one.
  - A repeat with a misspelt name or no birth date is not listed.
  - Nothing is corrected: that is done by a person, through the application.

## 2026-12-18 - An HL7 name with a part left out no longer erases it (AC-5, H-021)

- **Clinical risk:** a message with only a family name removed the given names on record, which weakens matching and the banner. The hazard log has the new control; its status and rating are unchanged.
- **Fixed (HL7 feed):** a name part the message leaves out is kept. A changed family name with no given name, or the reverse, is refused and kept for a person, and so is HL7's explicit "no value" for a part on record. A message that adds nothing writes no version.
- **Effect on a deployment:** expect a few more refusals in the work queue from senders that omit given names or send `""` for a middle name.
- **Tested:** eleven name forms over the real feed on PostgreSQL 19, the first failing on the old code; then every service gate and the whole database suite on a fresh database.
- **Not done / not verified:**
  - Names already erased are not searched for; the earlier version still holds them.
  - A middle name that a sender drops on purpose, without `""`, stays on record.
  - Not tried with a real sender.

## 2026-12-18 - A space in a path no longer stops the iOS app (AC-10)

- **Fixed (iOS):** a path with a space or another character a URL does not take was passed to Foundation, which stops the process. It is now refused with a typed error.
- **Changed (Android):** the same paths are refused in both apps. Android used to accept some the iOS app could not, such as letters with accents and `:`.
- **Tested:** one shared fixture of 5 accepted and 26 refused paths, run by both apps' tests; the old Swift code crashed on it.
- **Not done / not verified:** not run on a device or a Simulator. The apps' only request uses a fixed path, so nobody could meet this yet. Not clinical.

## 2026-12-18 - The downtime procedure no longer promises a time the allergy list does not show (AC-9, H-103)

- **Fixed (documentation):** the procedure said the list shows both when an allergy was found and when it was typed. It shows the first, and that the entry was made later. The hazard log's residual risk says the same.
- **Not done / not verified:** the list still does not show the time of writing; no clinician has reviewed the procedure.

## 2026-12-18 - "No known allergies" cannot be stated while an allergy is being written (AC-6, H-018)

- **Clinical risk:** two people at one moment could leave a chart with both an active allergy and an accepted "no known allergies". The summary and banner showed the allergy; the person who made the statement was told it was accepted. The hazard log has the new control; its status and rating are unchanged.
- **Fixed (service):** recording or changing an allergy, stating none known, and merging a record in now wait for each other on one chart. A statement that waited is refused if an allergy arrived; an allergy that waited is recorded and outranks the statement. Other patients' charts do not wait.
- **Tested:** forced orderings on PostgreSQL 19, both ways, for a new allergy, one made active again, and a merge; then every service gate and the whole database suite on a fresh database.
- **Not done / not verified:**
  - The raw statement in the API still says none known after an allergy is recorded later; only the summary says it is outranked.
  - Charts where both were accepted before this are not searched for.
  - The cost of the lock under load was not measured.

## 2026-12-18 - A malformed expected_version is refused, not replaced by If-Match (AC-8)

- **Fixed (API):** a change sent with `If-Match` and a body whose `expected_version` was not a whole number (`"2"`, `null`, `2.5`) was accepted at the header's version. It is now 422, and nothing is written. Only an absent field is filled in from the header.
- **Effect on clients:** one that sends `"expected_version": null` beside `If-Match` must leave the field out.
- **Tested:** five malformed values on a real route, seen accepted on the old code.
- **Not done / not verified:** no client other than this repository's UI was looked at; the UI sends numbers and no `If-Match`. Not clinical.

## 2026-12-18 - The time of a late entry is read on the site's clock, and never guessed (AC-7, H-103)

- **Clinical risk:** a wrong time on a late allergy, refusal of treatment or need misleads about what came first. The hazard log has the new control; its status and rating are unchanged.
- **Fixed (UI):** those three forms read the typed time on the device's clock. A device in another zone sent the wrong moment, a time the clocks skipped was moved, and one of a repeated pair was picked without asking. They now use the site's zone, named in the label; a skipped time is refused and a repeated one asks which.
- **Changed:** a service with no `EHR_SITE_TIME_ZONE` can no longer be given a time for a late entry. The form says so.
- **Tested:** fixed instants for both clock changes; a browser in Auckland with a site in London, light and dark, for an allergy and a need.
- **Not done / not verified:**
  - Entries already made with a wrong time are not searched for.
  - The refusal form's clock changes are covered by the shared code's tests, not by a browser test of its own.
  - The new sentence is machine-written in the other 21 languages and not reviewed.

## 2026-12-18 - Two identity defects fixed: a number given to the wrong patient, and a hidden duplicate (AC-1, AC-2; H-021, H-002)

- **Clinical risk:** both could put information on the wrong chart or split one person across two. The hazard log says what changed; no status or rating was changed.
- **Fixed (HL7 feed):** a message carrying the numbers of two patients was applied to whichever number found somebody first, and could give that patient the other's number. Now every number is looked up together, and more than one patient is refused and kept for a person. The lookup is made again in the transaction that writes, under the registration lock, which every change of identifiers now takes.
- **Fixed (registration and feed):** when more than 200 records share a family name, those with no birth date were ranked before the same name and birth date, so an exact repeat could be registered without a warning.
- **Added:** the remaining findings of the 2026-12-14 audit as tasks AC-3 to AC-12.
- **Tested:** three new database tests, each seen failing on the old code; then every service gate and the whole database suite (322 tests) on a fresh PostgreSQL 19 database.
- **Not done / not verified:**
  - Records already affected are not searched for (AC-11).
  - A person's edit over the API is not checked against other patients' numbers.
  - The lock's cost under load was not measured.

## 2026-12-18 - The theme cookie is off unless a deployment turns it on (CQ-41)

- **Changed (UI):** `ehr-theme` is neither set nor read unless `EHR_THEME_COOKIE` is `1` or `true`, and the privacy page lists it only then. Without it a choice of theme holds while moving between pages and ends when a page is loaded again.
- **Why:** the spec has said so since 2026-12-03 for GDPR reporting; the cookie was still set once a person chose a theme.
- **Effect on a deployment:** people's kept theme stops being read after the upgrade unless the setting is on. An old cookie stays in the browser until it expires, unread.
- **Tested:** unit tests for the setting and the privacy row; browser tests on one build served with the setting off and on.
- **Not done / not verified:**
  - The `locale` cookie is still set without being asked for (CQ-71).
  - The whole browser suite was left to CI.
  - Not clinical.

## 2026-12-18 - Lily Design System packages updated; record editor added (UI)

- **Dependency:** `@lilydesignsystem/svelte-headless` 0.13.1 to 0.23.0, `themes` 0.10.0 to 0.16.0, `svelte-picker-bar` 0.11.0 to 0.12.0, `svelte-theme-picker` 0.6.0 to 0.6.1. Only Lily's entries moved in the lock file.
- **Added:** `@lilydesignsystem/svelte-record-editor` 0.3.0, as a dependency. No page uses it yet (CQ-70).
- **Approved exception:** the maintainer lifted the release-age cooldown for every `@lilydesignsystem` package; `pnpm-workspace.yaml` says so. Every other package keeps it.
- **Tested:** lint, both type checks and 735 unit tests. The browser suite: 353 passed and 15 failed with the machine's load over 300, 13 of them on the 30-second limit; the 15 then passed on their own with two workers and a longer limit.
- **Not done / not verified:**
  - The whole browser suite was not seen passing in one run here; CI's run is the check.
  - Nobody looked at the pages (CQ-43). The app uses two Lily components, the theme control and one slider, and ships none of the `themes` style sheets.
  - The mobile apps' pinned Lily checkout (`scripts/fetch-lily.sh`) did not move.
  - Not clinical.
## 2026-12-14 - Handoff note

- **Added:** "Handoff 2026-12-14" in `tasks.md`. It says what landed today, what to check first (tonight's sign-in suite after `authentication-verifier` 0.10), what waits for the maintainer, the next items in order, and working notes.
- **Not done / not verified:**
  - CI on the tutorial commit had not finished when the note was written.
  - Not clinical.
## 2026-12-14 - Tutorial 7 shows how not to overwrite someone else's change (PR-6)

- **Added:** step 5 of `docs/tutorials/07-exploring-the-api`. It shows two things:
  - A patient read carries an `ETag`.
  - A change sent with an `If-Match` the record has never had is refused 409 with the current version. The tag is deliberately impossible, so the step changes nothing.
- **Tested:**
  - `python3 scripts/check-tutorials.py --run` ran all six command-line tutorials against a fresh stack. Every printed answer matched the page, step 5 included.
  - The first attempt failed before any tutorial ran. The Podman VM's clock was about 35 minutes behind, so Keycloak's tokens were already expired. I reset the VM's clock over ssh (`podman machine ssh` answered "unknown machine state"), and the second attempt passed.
- **Not done / not verified:**
  - The step does not show a successful change with `If-Match`, which would alter the sample record.
  - The site (`*.github.io`) was not rebuilt here.
  - Not clinical.
## 2026-12-14 - authentication-verifier 0.10: no TLS in the service uses ring (HO-7)

- **Changed:** `authentication-verifier` 0.9.4 to 0.10.0 (published 2026-12-09, past the two-day wait), in the service's dependencies and dev-dependencies.
  - 0.10 asks `rustls` for `aws_lc_rs` and `prefer-post-quantum` instead of `ring`. So `ring` now remains only for token signatures: `jsonwebtoken` 9.3.1 (through `axum-keycloak-auth` 0.8.4) and `rusty_paseto` 0.10.1.
  - Eight crates left the lock file (`quinn` and its companions among them). No code change was needed.
- **Tested:**
  - The service gates pass: fmt, clippy, both arithmetic gates, doc and unit tests.
  - `cargo deny check` passes.
  - `service-pq-tls-db.sh` passes (57 migrations over TLS 1.3 with `X25519MLKEM768` only).
  - The full database suite on a fresh database passes (319).
- **Not done / not verified:**
  - Sign-in against a real Keycloak was not run here. The database tests use the crate's test identity provider.
  - HO-7 stays open: taking `ring` out entirely, or deciding to keep it for token signatures, is the maintainer's call.
  - Not clinical.
## 2026-12-14 - Every versioned route is tested for If-Match; PR-6 is done

- **Added:** `tests/http_rest_versions.rs::every_versioned_route_takes_if_match` (Postgres). It reads the 29 routes that take `expected_version` from the OpenAPI document and sends each one an `If-Match` that disagrees with the body. Each answers the layer's 422.
- **Tested:** the four tests in the file pass. With one route (`POST /api/tasks/{task_id}/close`) left out of the layer, the new test failed on that route.
- **Task:** PR-6 is ticked.
- **Not done / not verified:**
  - Per route, the test shows that `If-Match` reaches the route, not that a stale one becomes that route's 409. That is shown on the allergy route only; the code path is shared.
  - Not clinical.
## 2026-12-14 - Why ending a suspicion carries no ETag (PR-6)

- **Explained and pinned:** of the 29 routes that take `If-Match`, one has no 200 answer: `POST /api/patients/{id}/referrals/{referral_id}/suspicion/outcome`. It answers 201 with the suspicion's whole history, and the new version is at `current.version`. Its body has no top-level `id` and `version`, so the layer sets no `ETag`, which is right: a tag there could be mistaken for another record's version. A unit test now names it as the only one, and `spec/09-api-surface.md` says so.
- **Not done / not verified:**
  - No database test sends `If-Match` to that route.
  - Not clinical: nothing a clinician sees changes.
## 2026-12-14 - An assessment written down later says when it was done (CA-9, H-103)

- **Added (clinical):** `POST /api/patients/{id}/assessments` takes an optional `late_entry` `{occurred_at, source}` for an assessment done on paper, as in a downtime, and written down later. It works as for allergies, refusals of treatment and needs:
  - It is refused (422) when it is after the time of writing (beyond five minutes) or has no offset. The refusal is audited, as refused answers are.
  - It is kept in UTC beside `recorded_at`, which stays the time of writing.
  - Each stored assessment shows it, or null when written at the time.
- **Also changed:**
  - The census counts assessments as taking a late entry, so four kinds are open.
  - The OpenAPI document and the schema test name `AssessmentRecord`.
  - The service spec and H-103 say so.
- **Tested:** the full database suite on a fresh database passes (318). The database test covers the refused times, one kept in UTC (`+01:00` in, `Z` out), null for the others, and the list. With the controller's check removed, it failed (a time in 2999 was stored, 201). The OpenAPI schema test failed until assessments were named in it. `http_audit_refusal` passes.
- **Not done / not verified:**
  - There is no assessment screen in the UI, so no clinician can see or enter it yet. The API is the only way.
  - Refusal audit rows carry no patient, as before.
  - H-103's ratings are unreviewed.
## 2026-12-14 - The late-entry census: five kinds open, not nine (CA-9)

- **Fixed:** `late_entry::when_it_happened` still listed kinds that do not belong in the open list:
  - Asking now already takes its own clinical time, written by the person recording (`at`, "When"). It is now counted with decision ability and results.
  - Encounters, medication requests and documents are names in the access policy, but nothing stores them: no table, and no route uses them. A new category, `NoStore`, holds them, and a test pins it.
- **Result:** five kinds are open: relative history, speakers, assessments, referrals and the watch list. The census test pins both lists.
- **Not done / not verified:**
  - Nothing guards `NoStore` against a store being added later without moving the kind. The checks behind it (no migration and no route uses them) were made by searching, once.
  - The API is unchanged.
  - Not clinical.
## 2026-12-14 - The nightly CI run is green again (HO-1)

- **Verified:** the scheduled run of 2026-12-13 (49142274878) passed every job, the Performance job (load smoke, benchmarks, nightly measurement) included. The five scheduled runs before it, 2026-12-08 to 2026-12-12, failed. HO-1 is ticked.
- **Not done / not verified:**
  - One green night is the acceptance; the next nights have not run yet.
  - The standard load profile was not run locally.
  - Not clinical.
## 2026-12-14 - The labels test reads "as at" the entry's own time (HO-12)

- **Fixed (test only):** `tests/http_entry_labels.rs` failed every time locally and passed in CI. The cause:
  - An entry's `recorded_at` comes from the database's clock (`clock_timestamp()`). The test took the time it reads "as at" from its own clock, right after creating the entry.
  - The local database ran about 6 ms ahead (measured), so that time fell before the entry existed. The as-at read found nothing to withhold and said `whole`.
  - The test now uses the entry's `recorded_at`, so it checks the same thing (a labelled entry is withheld from an as-at read) at a time the entry certainly exists.
- **Tested:** three runs on fresh databases pass.
- **Not done / not verified:**
  - No product code changed. A labelled entry was never shown; the read had no entry.
  - Other tests that read "as at" a time from their own clock: `audit_coverage.rs`, `http_entries.rs`, `openapi_responses.rs` were not changed.
  - Not clinical: the masking rule is unchanged.
## 2026-12-14 - The read tag's digest length is a constant, not a division (H-105)

- **Fixed:** CI's arithmetic lint gate (`service-clippy-arithmetic.sh`) refused `DIGEST_CHARS / 2` in `src/rest_versions.rs` (integer division), so the API job failed on the two H-105 commits. The byte count is now its own constant. Behaviour is unchanged.
- **Tested:** `service-fmt`, `service-clippy`, `service-clippy-arithmetic`, `service-checked-arithmetic`, `service-test` and `service-doc` all pass, and the `rest_versions` unit tests pass.
- **Not done / not verified:**
  - I had not run the arithmetic gate before pushing those two commits.
  - Not clinical in itself.
## 2026-12-14 - A FHIR read is never answered "not modified" (H-105)

- **Fixed (clinical, predates today):** `GET /fhir/R4/Patient/{id}` (and R5) carries `ETag: W/"<version>"`, as FHIR requires. axa's standard stack answered 304 to an `If-None-Match` holding it. After a merge, the record's version is the same but the answer gains `link` (and the old record loses `active`), so a client holding the earlier answer was told nothing had changed. A new database test showed the 304, for R4.
- **Changed:**
  - A layer outside axa's stack drops `If-None-Match` on `/fhir/` (`rest_versions::fhir_never_not_modified`, in `App::router`). FHIR lets a server ignore the header.
  - The CapabilityStatement says `conditionalRead: not-supported` for Patient.
  - `spec/09-api-surface.md`, the service spec (which said the read answers 304) and H-105 say so.
  - `tests/http_patients.rs` asserted the 304 as intended (axa 0.7). It now asserts 200 with the tag and a body, and says why.
- **Tested:** the new test failed with 304 before the change and passes after. It covers: R4 and R5 reads answer 200 with their own tag held; after a merge, the old tag gets 200 with `replaces` and the same tag; the CapabilityStatement entry. The other two tests in that file pass.
- **Not done / not verified:**
  - Other FHIR resources carry no `ETag`, so they were not exposed. The layer covers all of `/fhir/` anyway.
  - No FHIR client was tried.
  - The CapabilityStatement change was not run through a FHIR validator.
  - The full database suite on a fresh database: 317 passed, 1 failed (`http_entry_labels`, the older failure recorded as HO-12).
## 2026-12-14 - A patient read is "not modified" only when its whole answer is the same (PR-6, H-105)

- **Fixed (clinical):** `GET /api/patients/{id}` carried `ETag: W/"<version>"` (since PR-6 earlier today). axa's standard stack answers 304 to any `If-None-Match` that holds the answer's tag. The read also says things the version does not cover: merge status and the photo. So a client holding an earlier answer was told "not modified" after a merge, and would not show that the record replaces, or was replaced by, another. A new database test showed the 304.
- **Changed:**
  - The read's tag is now `W/"<version>-<digest>"`, where the digest is 16 hex characters of the SHA-256 of the whole answer.
  - `If-Match` on a change accepts that tag; only its version counts.
  - Answers to changes keep `W/"<version>"`.
  - The OpenAPI document and `spec/09-api-surface.md` say so.
  - Hazard H-105 is added, open.
- **Tested:**
  - The new test failed (304) before the fix and passes after. It covers: an unchanged answer is still a 304; after a merge, the old tag gets 200 naming the merged record; the read's tag works as `If-Match` on an update.
  - A unit test: the tag moves with any byte of the answer.
  - The `If-Match` parser refuses malformed digests.
- **Not done / not verified:**
  - The FHIR Patient read has the same fault: its body carries `link` and `active` after a merge, its tag is the version alone, and FHIR needs the tag to be the version. It is next.
  - The UI was not exposed: its proxy passes the `ETag` to the browser but does not forward the browser's `If-None-Match`. Another client could have been. No browser cache was tried.
  - Ratings in H-105 are the author's, unreviewed.
  - The full database suite on a fresh database: 316 passed, 1 failed. The failure is `http_entry_labels`, which also fails with this change taken out, so it predates it. It is recorded as HO-12 and was not looked into.
## 2026-12-14 - Container hardening is done (CQ-27)

- **Verified:** CI run 49233211884 booted `compose.yaml` with every CQ-27 setting. The API's `health` command answered `/_health/live: ok` inside its container, and the UI, read-only as UID 1000, answered its accessibility page. The task is ticked.
- **Not done / not verified:**
  - No signed-in page was used on the read-only UI.
  - No export or other file-writing feature was run on the read-only API.
  - Not clinical.
## 2026-12-14 - CI boots the UI read-only and runs the API's own health check (CQ-27)

- **Changed:** the CI container job's "starts with keys" step does two more things:
  - It runs `/app/electronic-health-record health` inside the API container.
  - It starts the UI with `--profile ui`, waits for `/en-001/accessibility` to answer, and checks the UI runs as UID 1000.
- **Not done / not verified:**
  - The step has not run yet. It was not run locally, because the stack's fixed ports (1241, 3000) and network address may be in use here.
  - The UI is not signed in to.
  - Not clinical.
## 2026-12-14 - The API image has no curl, and the API and migrations run read-only (CQ-27)

- **Changed:**
  - `curl` is removed from the API image. Its `HEALTHCHECK`, and the API's health check in `compose.yaml`, run `/app/electronic-health-record health`, axa's command that asks the server on the same machine.
  - `compose.yaml` runs `api` and `migrate` with `read_only: true` and a 16 MB tmpfs on `/tmp`.
  - `scripts/smoke-image.sh` runs migrations and the API the same way (read-only, no capabilities, no new privileges). It now also runs `health` inside the container. It runs in the release workflow, not on every push. (Corrected the same day: this entry first said CI ran it on each image. The CI container job boots `compose.yaml` instead, and passed with these settings.)
- **Tested:** I built the image locally and ran it read-only against a scratch database, which I then dropped. The results:
  - Migrations ran.
  - `/_health/live` and `/_health/ready` answered 200, and a request with no token answered 401.
  - `health` and `health --ready` exited 0 inside the container. `health --port 9` exited 1.
  - The image has no `curl`; writing to `/app` was refused and writing to `/tmp` worked; the user is 1000.
  - `smoke-image.sh` passed on that image.
- **Not done / not verified:**
  - The whole stack was not booted with `podman compose up`, so the CQ-27 acceptance is still open.
  - Nothing that writes files was exercised (exports, `EHR_EXPORT_KEY_FILE`), so a write path outside `/tmp` may still be found.
  - shellcheck was not run on the script.
  - Not clinical.
## 2026-12-14 - Two records were wrongly counted as lacking a clinical time (CA-9)

- **Fixed:** the census of when each record says the care happened listed decision ability and results as still lacking a time. Each already takes one, written by the person recording: a judgement's `at` and a result's `issued`. Both are now counted as having their own field, and the open list is nine.
- **Tested:** the domain's `late_entry` tests pass. The census test pins the shorter list.
- **Not done / not verified:**
  - The other nine still record only when they were typed.
  - No behaviour changed: this corrects a count, and the API is the same.
  - Not clinical.
## 2026-12-14 - The UI container runs read-only as UID 1000 (CQ-27)

- **Changed:**
  - The UI image's `USER` is `1000:1000` (the image's `node` user), so a platform that requires a non-root user can check it.
  - `compose.yaml` runs the UI with `read_only: true` and a 16 MB tmpfs on `/tmp`.
- **Tested:** I built the image locally and ran it with `--read-only --tmpfs /tmp --cap-drop ALL --security-opt no-new-privileges` and an unreachable API. I then removed the container and the image. The results:
  - `id` showed UID 1000.
  - `/` answered 302, and `/en-001/accessibility` answered 200.
  - The image's health check command exited 0.
  - The log showed only "Listening".
  - `podman compose config` reads the new settings.
- **Not done / not verified:**
  - The whole stack was not booted, and no signed-in page was tried read-only.
  - The local build used the working tree's `package.json` and `pnpm-lock.yaml`, which hold another person's uncommitted dependency updates.
  - The API and migrate containers are not read-only yet, and the API's health check still uses `curl`.
  - Not clinical.
## 2026-12-14 - The test database is published on loopback only (CQ-27)

- **Changed:** `electronic-health-record-service-with-rust/compose.test.yaml` publishes PostgreSQL on `127.0.0.1:${TEST_DB_PORT}` instead of every interface. Its password is in the file, so before this anyone on the same network could reach it while it ran. Redis was already on loopback.
- **Tested:** I started a copy of the file under compose (another container name, port 5599). `podman port` showed `127.0.0.1:5599`. I then removed it.
- **Not done / not verified:**
  - The rest of CQ-27: `read_only` with tmpfs, a numeric UID for the UI image, and a health check without `curl`. Each needs an image rebuilt and the stack booted.
  - A database already running from the old file keeps its old binding until it is recreated.
  - Not clinical.
## 2026-12-14 - A draft post-quantum migration plan for a deploying hospital (PQ-9)

- **Added:** `spec/post-quantum-cryptography/hospital-migration.md`, for a security officer. It covers:
  - the dates to plan against, by jurisdiction;
  - for each row of the cryptography inventory, whose move it is (this project's, the deployer's, or another supplier's), its state and the deployer's action;
  - three steps: find and measure; key exchange on everything that carries records; signatures;
  - seven questions to ask each supplier.
- **Not done / not verified:**
  - No security officer or cryptographer has read it; the task stays open until one has.
  - No deployment was measured.
  - The dates are the guidance's of 2026-11-25 and were not read again.
  - Not clinical.
## 2026-12-14 - The OpenAPI document describes `If-Match` and `ETag` (PR-6)

- **Changed:** each of the 29 routes that take `expected_version` lists an optional `If-Match` header parameter. Their `200` answers, and `GET /api/patients/{id}`'s, list the `ETag` header. The routes come from the document itself (`rest_versions::from_document`), so the description and the layer cannot differ. `openapi.json` is regenerated; the change is additive.
- **Tested:** a unit test checks that every versioned route in the document describes `If-Match` and that the patient read describes `ETag`; the OpenAPI census passes. Locally: service fmt, clippy and docs.
- **Not done / not verified:** one versioned change answers with something other than `200`, so 29 of the 30 answers describe the `ETag`; which one was not looked into. No client was generated from the document to check that it reads the headers. Not clinical.
## 2026-12-14 - `ETag` and `If-Match` on the REST API (PR-6)

- **Added:** `If-Match: W/"<version>"` on any route whose request body takes `expected_version` (29 routes, read from the OpenAPI document). It is put into the body, so a stale one is the same 409 as a stale `expected_version`.
- **Refused with 422:**
  - an `If-Match` that disagrees with the body's `expected_version`;
  - an `If-Match` on a route that changes no version;
  - `*`, a list of tags, or anything that is not a whole version from 1.
  A precondition is never ignored.
- **Added:** `ETag: W/"<version>"` on `GET /api/patients/{id}` and on the answer to a versioned change. The body field `expected_version` is unchanged and still the way most callers say it. This is additive: no caller breaks, and `openapi.json` is unchanged.
- **Tested:**
  - Two unit tests: the header's form, and the document naming the versioned routes.
  - A database test through the real router, on allergies: the `ETag` on the read and after a change; `If-Match` alone; stale; disagreeing; on a create; malformed. With the layer removed, it failed.
  - Locally: all 316 database tests on a fresh database, the workspace tests, and service fmt, clippy and docs.
- **Not done / not verified:**
  - A test per versioned route, which the task asks for. The other 28 routes share the one code path and are checked only by the document test.
  - `If-None-Match` and 304, and an `ETag` on lists.
  - The headers in the OpenAPI operations.
  - The UI does not use the headers.
  - An idempotent replay does not carry the `ETag`: the replay is answered from outside the layer.
- Not clinical: what a user sees and the rules for writing are unchanged.
## 2026-12-14 - A census of how each record says when care happened (CA-9)

- **Added:** `late_entry::when_it_happened` in the domain crate. It is an exhaustive `match` over every `Resource`, so a new kind of record does not compile until someone decides how it says when its care happened. There are four answers:
  - It takes a late entry: allergies, refusals of treatment and needs.
  - It has its own clinical time, which is named: problems, observations, compatibility typing, implants, a death, a declined refusal, a disclosure and an amendment request.
  - It is still open (eleven kinds).
  - It is not an account of care.
- **Tests:**
  - A domain test pins the open list and checks that nothing clinical is called "not care". On its first run it caught the watch list, which I had wrongly called not care.
  - An OpenAPI test checks that each record taking a late entry has it in its request schema.
- **Not done / not verified:**
  - The "own clinical time" answers were read from each record's fields, not from a clinician; whether each field is the right time for back-entry is not checked.
  - The eleven open kinds still take no late entry.
  - Not clinical: nothing a user sees changes.
## 2026-12-14 - A design for the downtime snapshot (CA-7, H-104)

- **Added:** `spec/downtime-snapshot/index.md`, the design for the read-only copy staff use when the service is down.
  - What it holds: identity, allergies, refusals of treatment, needs, implants and a report of death.
  - The rules: absent is not none, its age on every page, read-only, labels kept.
  - How it is made: a command rather than an API route; encrypted self-contained HTML and JSON; one audit event per run; an alert on its age.
  - The tests it will need.
- **Open questions:** OQ-DS1 to OQ-DS4 (encryption and keys, which patients, how often, where the downtime machines sit), each with a recommendation.
- **Hazard:** H-104 (a stale or partial snapshot read as current or complete), open, with planned controls.
- **Not done / not verified:**
  - No code; the design waits on the open questions.
  - Medicines and the administration record are left out because the record does not have them yet.
  - No clinician, information governance lead or security lead has reviewed it.
## 2026-12-14 - A patient's own need never carries a late entry (CA-9)

- **Changed:** `POST /api/patients/{id}/adjustments` refuses `late_entry` with 422 ("late_entry is for staff writing down what was said earlier") when every role of the caller is patient or proxy. Before, only the screen left the option out.
- **Tested:** the adjustments database test sends one as the patient on their own record and is refused; with the check switched off, it failed. Locally: service fmt, clippy and docs, and the adjustments database test.
- **Not done / not verified:** the other late-entry routes (allergies, refusals of treatment) are not open to a patient in the first place, so they need no such check; that was read in `policy.rs` (allergies are read and search only for them; refusals of treatment are not in their table), not tested here. Not clinical: it narrows who may send a field and changes nothing a clinician sees.
## 2026-12-14 - The emergency sheet says when a late-written refusal was told (CA-9, H-103)

- **Changed:** a refusal of treatment's card on the emergency sheet shows "When it happened: Happened <time>; entered later: <why>" when the refusal was written down later. Before, the sheet showed only what the list shows without it, so a refusal back-entered after a downtime looked as if it had been told at the time of typing.
- **Clinical:** this changes what a clinician sees on the emergency sheet. H-103's evidence and residual risk are updated (still controlled-unreviewed).
- **Tested:** the emergency sheet browser test now has a late-written refusal and checks the line. Locally: UI lint, type checks and the emergency sheet browser tests.
- **Not done / not verified:** the printed sheet was not printed by hand; it uses the same page. The wording "When it happened" is reused from the allergy form and its translations are machine-written. No clinician has reviewed it.
## 2026-12-14 - A need written down later says when it was said (CA-9, H-103)

- **Added:** an adjustment (a need) can carry `late_entry` `{occurred_at, source}`, with the same rules as an allergy's. A review or an ending keeps it. A bad time is 422 ("late_entry.occurred_at must be …") and nothing is written.
- **UI:** staff see the same "Recorded after it happened" option when recording a need, and the need shows the same line. A patient recording a need on their own record does not see the option. The strings are reused, so there are no new translations.
- **API:** `RecordAdjustment` and `Adjustment.adjustment` gain `late_entry`; `openapi.json` is regenerated. This is an addition.
- **Clinical:** this changes what staff enter and see for needs. H-103 now covers needs, with more evidence (still controlled-unreviewed). The downtime procedure and `spec/reasonable-adjustments/index.md` are updated.
- **Tested:** a domain test (UTC, kept through a review, refused after the writing); the HTTP database test records one, reviews it, and is refused for a time in the future with nothing written (with the check removed, it failed); a unit test of the form body; a browser test that fills the form and sees the line; the patient's own form shows no option. Locally: service fmt, clippy, docs; the adjustment database test; UI lint, type checks, vitest and the needs browser tests.
- **Not done / not verified:**
  - The service did not refuse a late entry from a patient on their own record; only the screen left it out. Fixed in the next entry.
  - The banner's short list of needs does not show the late time. The FHIR `Flag` does not carry it.
  - Problems, relative history and the other records are still open (CA-9).
  - No clinician has reviewed it.
## 2026-12-14 - A refusal of treatment written down later says when it was told (CA-9, H-103)

- **Added:** a refusal of treatment can carry `late_entry` `{occurred_at, source}`, with the same rules as an allergy's. It is checked in the domain's `validate`, so a bad time is 422 with the field named; a good one is kept in UTC beside `recorded_at`.
- **UI:** the refusal form has the same "Recorded after it happened" option, and the list shows the same line. It reuses the allergy strings, so there are no new translations.
- **API:** the `TreatmentRefusalRecord` schema gains `late_entry`; `openapi.json` is regenerated. This is an addition.
- **Clinical:** this changes what a clinician enters and sees for refusals. Hazard H-103 now covers refusals too, with more evidence (still controlled-unreviewed). The downtime procedure says refusals can now be back-entered with their time.
- **Tested:** a domain test; the HTTP database test records one with a time in another zone and reads it back in UTC, and is refused for a time in the future (with the check removed, it failed); the OpenAPI schema test; a browser test that fills the form, is stopped while the time is empty, and sees the line. Locally: the refusal database tests, UI lint, type checks and the refusal browser tests.
- **Not done / not verified:**
  - The emergency sheet does not show the late entry.
  - A change to a refusal (doubt, withdrawal) sends the stored record back with the change, so its late entry is kept. That was read in the code, not tested.
  - Adjustments and the other records are still open (CA-9). The late entry is not in FHIR.
  - No clinician has reviewed it.
## 2026-12-14 - An allergy entered late says when it was found (CA-9, H-103)

- **Added:** an allergy can carry `late_entry` `{occurred_at, source}`, for when it is written down after it was found, for example from paper after a downtime. `recorded_at` stays the time of writing, so the two times never stand in for each other.
  - `occurred_at` is RFC 3339 with an offset, from 1900, and no more than 5 minutes after the time of writing. It is kept in UTC.
  - `source` is `downtime` or `retrospective`. Anything else is 422, and nothing is written.
  - The rule is in the domain crate (`late_entry.rs`), so other record types can use it.
- **UI:** the allergy form has "Recorded after it happened", which asks when (on the device's clock, sent as UTC) and why. The list shows "Happened <time>; entered later: <why>". The new words are in 21 machine-written translations.
- **API:** `openapi.json` has the new `LateEntry` schema. This is an addition, not a break.
- **Clinical:** this changes what a clinician enters and sees for allergies. Hazard H-103 is added (controlled-unreviewed); H-102's controls and the downtime procedure's back-entry step are updated.
- **Tested:**
  - 4 domain tests.
  - A database test: the time is kept in UTC beside `recorded_at`, and a time in the future or with no offset is refused with nothing written. With the check removed, it failed.
  - The OpenAPI schema test, 3 unit tests, and a browser test that fills the form and sees the line.
  - Locally: service fmt and clippy; the database tests for allergies, entries, links, HTTP entries and FHIR on a fresh database; UI lint, type checks, vitest and the allergy browser tests.
- **Not done / not verified:**
  - Only allergies. Refusals of treatment, adjustments, problems and the rest are task CA-9; observations already had `effective_at`.
  - The late entry is not in FHIR: `recordedDate` is still the time of writing.
  - A wrong but plausible past time cannot be caught. The browser reads the time on the device's clock and zone.
  - No clinician has reviewed it.
- **Fixed after CI failed:** the new browser test typed a variable as `Json` and set it to `null`, which CI's type check refused (`TS2322`). The local check passed, probably because of different local dependency versions. The test now types it as `unknown`.
## 2026-12-14 - Test fix: a suspicion test's patient can look like another test's

- **Fixed:** `http_suspicions::a_suspicion_keeps_its_point_of_suspicion_and_follows_its_pathway` failed in CI run 49180038118 with 409 "possible duplicate". Another test's patient had the same birth date and a name with the same run of digits. The test now registers its patients with an override reason, as other HTTP tests already do. It passes on a fresh database.
- **Not done / not verified:** other tests that register patients without an override were not audited for the same chance collision.
## 2026-12-13 - Draft downtime and recovery procedure; hazard H-102

- **Added:** `operations/downtime/README.md`, a draft for deployers to adapt. It covers what staff lose (everything, since there is no snapshot yet), what to do before and during a downtime, and the recovery order: check the record, then the interfaces, then patients registered on paper through the duplicate check, then back-entry with allergies first. It also covers the review after an outage of more than 24 hours.
- **Added:** hazard H-102, "An outage leaves clinicians without what the record holds", open. **Clinical:** the procedure tells clinicians what to do; it changes no screen.
- **Changed:** SAFER Contingency Planning 2.3 moves to partial (now 7 partial, 6 not met). The reliability page no longer says no hazard is logged for this.
- **Not done / not verified:** no clinician, operations lead or Clinical Safety Officer has reviewed the procedure, and nobody has practised it. The record has no clinical-time field for back-entry, no downtime snapshot (CA-7), and no batch print or paper forms.
## 2026-12-13 - Data check: outbox events stuck for a person

- **Added:** `operations/data-checks/outbox-stuck.sql`, which lists outbox events left `failed` after five failed deliveries, oldest first, with topic, key, age, failed attempts and the last reason, and no payload. The monitoring runbook's EhrOutboxStuck section now points to it. The database test `outbox_store::depth_counts_owed_and_stuck_events` runs the check and finds the stuck event; with the check's filter changed to `pending`, the test failed. It passed on a fresh database.
- **Not done / not verified:** there is still no screen or route to see or release a stuck event. Nothing in the service enqueues events yet, so the check is empty on a real deployment today. Not clinical.
## 2026-12-13 - Monitoring runbook: a section for every alert

- **Added:** `operations/monitoring/runbook.md`, with a section for each of the 11 alerts: what it means, what to look at first, and what to tell clinical staff. It also covers what to do after an outage of more than 24 hours (SAFER Contingency Planning 3.3, which has no review procedure yet). A service test (`alert_rules::every_alert_has_a_runbook_section`) fails when an alert has no section under its exact name; with one heading renamed, it failed.
- **Changed:** the reliability page no longer says there is no runbook.
- **Fixed after CI failed:** `scripts/ci-changes.sh` now runs the Rust tests when `runbook.md` changes, since a test reads it. The docs job's `docs-ci-changes` gate caught this, and it had not been run locally before the push.
- **Not done / not verified:** written from the code, not from an incident, and no operations lead has reviewed it. Stuck outbox events have no screen or route, so the runbook can only point at the database tables. No on-call, routing or downtime procedure. Not clinical: it changes no screen.
## 2026-12-13 - UI: every page says when it is not the live system (H-101)

- **Added:** a notice at the top of every page unless `EHR_ENVIRONMENT` is exactly `production`: "Not the live system: {name}. Do not use it for real patients.", or, when the setting is unset or malformed, "This system does not say whether it is live or for testing…". It is in the reader's language and in English, with a heavier, dashed border than the other notices. This is from SAFER System Management 2.2, now partial. **Clinical:** it changes what a clinician sees on every page, so hazard H-101 is added (controlled-unreviewed).
- **Deployers:** a live deployment must now set `EHR_ENVIRONMENT=production`, or every page says the system does not say whether it is live.
- **Tested:** `tests/unit/environment.test.ts` covers the reading of the setting, and the first smoke test checks the notice is shown. With the notice removed, that test failed. Lint, type checks, vitest and all 362 Playwright tests pass locally.
- **Not done / not verified:** the 21 translations of the two sentences are machine-written and unreviewed. There is no whole-screen colour or watermark. The notice does not stop data entry. No clinician has looked at it.
## 2026-12-13 - ISO 14971 table marked (AS-16)

- **Changed:** the ISO 14971 table in `spec/hazard/index.md` has a mark per row, with evidence: 0 met, 7 partial, 3 not met (acceptability criteria, control kind, benefit-risk).
- **Not done / not verified:** the standard was not read (it is paywalled), so the rows rest on general knowledge and are uncertain. No acceptability matrix, intended-use statement, `harm` or `control_type` column was written; those are left to the manufacturer and the Clinical Safety Officer. AS-16 stays open. No conformity is claimed.
## 2026-12-13 - Hazard log: a sign-off needs a signed commit (AS-14)

- **Added:** when a change accepts or closes a hazard, changes `reviewed_by`, or changes a closed hazard's closure, `scripts/check-hazard-log.py --base` now also needs every commit since the base that touches the log to carry an SSH signature by a key in `governance/clinical-safety/reviewer-keys` (new, empty, read from the base revision). Three tests on a scratch repository: a listed key passes, an unsigned commit fails, an unlisted key fails.
- **Not done / not verified:** no key is listed (OQ-2), so every sign-off fails, as before. Not seen on a real sign-off. A squash or rebase merge writes a new commit on `main` that GitHub signs with its own key, which the push check would refuse: the Clinical Safety Officer must merge sign-offs with a merge commit or push signed commits. Not clinical.
## 2026-12-13 - Hazard log: a closed hazard's evidence is watched (AS-15)

- **Added:** `scripts/check-hazard-log.py --base` now fails a change to any file a closed hazard names in `evidence` or `closure_evidence` (or a file under a directory it names) unless the author is on `reviewers.txt`; anyone else reopens the hazard in the same change. Two tests; with the check disabled, the first failed.
- **Already true, now test-held:** deleting a closed hazard's evidence file fails the docs job, since every row is checked on every run.
- **Not done / not verified:** a signed tag per release to freeze the log. No hazard is closed, so neither check has fired on a real change. A file rename counts as a change to both names. Not clinical.
## 2026-12-11 - Identifiers kept by an edit, checked against the real API (CQ-47)

- **Added:** a sign-in browser test (nightly, with the try-it stack) that registers a patient with two national numbers and a record number through the API, edits only the postcode through the page, and reads the API: all three are kept, in order; then corrects the second national number through the page and reads that only it changed. H-085's evidence lists it; its status is unchanged.
- **Clinical risk:** none from this change (a test); it guards H-085.
- **Not done / not verified:** passed against a new try-it stack, and failed with the old form code put back. It runs nightly only; the push run keeps the stubbed test. The compare page still shows the first number only; records already changed are not searched for.

## 2026-12-11 - A yanked crate replaced (HO-2)

- **Changed:** `pin-project-lite` 0.2.18, which is yanked (as is every earlier version), is 0.2.19 in the service's lock file. 0.2.19 was published on 2026-12-02, past the project's 2-day wait for a new release.
- **Clinical risk:** none.
- **Not done / not verified:** the open dependency pull requests (#24, #23, #21) and the Gradle wrapper branch were not looked at. The database tests were not run for this; the database-free tests, clippy, the arithmetic gates and `cargo deny` passed.

## 2026-12-11 - The iOS job fails with a log instead of vanishing (HO-11)

- **Changed:** the iOS CI job has a 20-minute limit. It was cancelled twice after 15 minutes with no log kept, so why could not be read; it otherwise takes 1 to 3 minutes.
- **Clinical risk:** none.
- **Not done / not verified:** the cause of the cancellations is not known.

## 2026-12-11 - The release image built and started by hand (LC-11)

- **Checked:** the API image built on this machine with the release's arguments (arm64 only), pushed to a local registry, started by its digest with `scripts/smoke-image.sh` (live; 401 with no token), and its SBOM made and checked. Recorded in `operations/release/by-hand.md`.
- **Clinical risk:** none.
- **Not done / not verified:** the amd64 build, the conformance report, publishing by digest, tagging and the release; `skopeo` is not installed here.

## 2026-12-13 - SAFER Guides: all eight mapped (AS-3)

- **Added:** the Organizational Responsibilities section (16 practices: 0 met, 5 partial, 11 not met, five of them wholly the deployer's) and a summary table of all eight guides in `spec/clinical-safety/safer-guides.md`. AS-3 is ticked. The gaps that recur most: no results screen, no order entry or decision support, no downtime procedure, no training or environment marking, and no clinician involved yet.
- **Not done / not verified:** the parse found 87 distinct practices where the guides say 88; the difference was not traced. Rows rest on each checklist's wording, not on the guides' longer implementation advice. No clinician or Clinical Safety Officer reviewed any mark.

## 2026-12-13 - SAFER Guides: CPOE mapped (AS-3, seventh slice)

- **Added:** a CPOE section in `spec/clinical-safety/safer-guides.md` covering 8 practices: 0 met, 2 partial (structured allergies; referrals tracked), 6 not met, because order entry and decision support are not built.
- **Not done / not verified:** Organizational Responsibilities remains. No clinician reviewed the marks.

## 2026-12-13 - SAFER Guides: Clinician Communication mapped (AS-3, sixth slice)

- **Added:** a Clinician Communication section in `spec/clinical-safety/safer-guides.md` covering 6 practices: 0 met, 4 partial, 2 not met (transitions of care, inbox).
- **Not done / not verified:** two guides remain (CPOE, Organizational Responsibilities). No clinician reviewed the marks.

## 2026-12-13 - SAFER Guides: System Management mapped (AS-3, fifth slice)

- **Added:** a System Management section in `spec/clinical-safety/safer-guides.md` covering 13 practices: 0 met, 9 partial, 4 not met. The software's gaps: no visible sign of which environment a screen belongs to, no device integration, and no clinically written test scenarios.
- **Not done / not verified:** three guides remain (CPOE, Clinician Communication, Organizational Responsibilities). No clinician reviewed the marks.

## 2026-12-13 - SAFER Guides: Contingency Planning mapped (AS-3, fourth slice)

- **Added:** a Contingency Planning section in `spec/clinical-safety/safer-guides.md` covering 13 practices: 0 met, 6 partial, 7 not met, three of them wholly the deployer's. The software's gaps: no downtime summary or forms, no downtime policy, no written restart order for interfaces, and no review of a long outage.
- **Fixed:** `docs/reliability/index.md` said there were no alerts. There are 11 rules, each tested.
- **Not done / not verified:** four guides remain. No clinician or operations lead reviewed the marks.

## 2026-12-13 - SAFER Guides: Test Results Reporting mapped (AS-3, third slice)

- **Added:** a Test Results section in `spec/clinical-safety/safer-guides.md` covering 17 practices: 0 met, 7 partial, 10 not met. The largest gap: the clinician UI has no results screen, so no practice about seeing, flagging, sorting or forwarding results is met. Critical results are stored but routed to no one.
- **Not done / not verified:** five guides remain (CPOE, Clinician Communication, Contingency Planning, System Management, Organizational Responsibilities). No clinician reviewed the marks.

## 2026-12-13 - SAFER Guides: Patient Identification mapped (AS-3, second slice)

- **Added:** a Patient Identification section in `spec/clinical-safety/safer-guides.md` covering 14 practices: 0 met, 11 partial, 3 not met (printed wristbands and barcodes, barcode scanning, biometrics). Each row gives evidence or what is missing.
- **Not done / not verified:** the other six guides. A first download was cut short and its PDF did not parse; the second copy was read, and its hash is recorded. Visually distinct adjacent names and the banner on every page were not checked. No clinician reviewed the marks.

## 2026-12-13 - SAFER Guides: High Priority Practices mapped (AS-3, first slice)

- **Added:** `spec/clinical-safety/safer-guides.md`, linked from the clinical safety index. It maps the 16 practices of the 2025 High Priority Practices guide (read from healthit.gov, SHA-256 recorded) against this software: 0 met, 9 partial, 7 not met. Each row gives evidence in this repository or says what is missing. It is not a self-assessment of any organization.
- **Not done / not verified:** the other seven guides (88 practices) are not mapped. Rows rest on each checklist's wording, not on the guide's longer implementation advice. No clinician or Clinical Safety Officer reviewed the marks. Whether a search result warns of look-alike names was not checked.

## 2026-12-13 - Research extract design note (RD-2)

- **Added:** a section in `spec/privacy-analytics.md` covering minimum cell size, *k*, the date-shift method, excluded labels and linkage-key custody. Each has the author's proposal, the role that decides it, an empty "Decided by" column, and where it would live in the code.
- **Not done / not verified:** nothing is decided or built. No date-shift range is proposed. The note was not reviewed by a data protection officer, a Caldicott guardian or a patient panel.

## 2026-12-13 - Each measure given today names a test that shows it move (SM-5)

- **Added:** a `moves` column in `governance/clinical-safety/measures.csv`. For each of the 8 measures with a figure given today (M-01, M-05, M-06, M-07, M-12, M-15, M-16, M-18), it names the existing tests that show that figure rise when the counted event happens. `scripts/generate-measures.py` refuses a measure given today with no such test, and refuses a named test that does not exist; both were seen failing. `spec/clinical-safety/measures.md` has a "Seen moving" column.
- **Not done / not verified:** no new test was written; each named test already existed. They show the count moving when the event happens, not a control switched off. Two (referral queue, break-glass reviews) assert "at least one", not an exact step. The 10 measures not given today have no test.

## 2026-12-13 - DCF and EMRAM sources not readable (EM-14, open)

- **Recorded on EM-14:** the HIMSS EMRAM pages refused automated reads (403 or a JavaScript challenge). The NHS England Digital Capabilities Framework catalogue is behind a login (Confluence and NHS Futures), per its public design history. No mapping table was written, because writing one from search summaries would claim more than was read.
- **Not done:** the mapping itself. It needs the DCF export and the EMRAM criteria from someone with access.

## 2026-12-13 - Specialty modules watch (EM-15)

- **Added:** a table in `spec/02-scope.md` covering maternity, paediatrics, mental health and community care. For each it gives what the data model already allows and what it would need, as a specialty pack plus named core changes. No module code was added.
- **Not done / not verified:** no clinician reviewed the needs listed. They come from this repository's own spec pages, not from new sources.

## 2026-12-13 - Ideas from the PAS not taken (PA-17)

- **Added:** a paragraph in `spec/02-scope.md` recording what is not planned here, with the reason for each: group consultations, red/amber/green tolerances, Welsh referral-to-treatment rules, and feeds to the Welsh national patient app and its PROMs service. PROMs as a patient-app feature stay a separate question (plan.md §39).
- **Not done / not verified:** the reasons rest on plan.md §18's reading of the PAS documents; the PAS was not re-read. OQ-PA1 is still the maintainer's.

## 2026-12-13 - Status note on the emergency care system repository (EC-1)

- **Added:** a paragraph in `spec/17-references.md`, linked from plan.md §19. The repository is synthetic, model-written and US-flavoured (ESI, US billing), with 22 features, 171 scenarios and an MIT licence. It is a source of scenario ideas only, and none of its numbers, rules or wording is used.
- **Not done / not verified:** its app, test suites and site were not read. The scenario count is its README's, not recounted.

## 2026-12-13 - A closed hazard needs its closure evidence (AS-13)

- **Changed:** `governance/clinical-safety/hazard-log.csv` gained three columns, `closed_on`, `closure_evidence` and `closure_note`, empty on every row; no hazard is closed. `scripts/check-hazard-log.py` now refuses a `closed` hazard without a real date, without at least one closure evidence entry whose path (and named test) exists, or without a note. A change to a closed hazard's closure needs an author on the reviewer list. A reopened hazard keeps its closure record. `spec/hazard/index.md` now says what is enforced, including that the sign-off job already runs on pushes to `main`.
- **Tests:** five new tests in `scripts/test_check_hazard_log.py`; the suite has 28. With the closure check removed, the refusal test failed.
- **Also:** `spec/pain/index.md` records that NLM gives no answer list for 38221-8 and tx.fhir.org has no value set for it.
- **Not done / not verified:** no push that closes a hazard has been made, so the push-time failure is read from the workflow, not seen. Branch protection is the owner's setting. A signature by the Clinical Safety Officer is AS-14.

## 2026-12-13 - Pain score model (PN-2)

- **Added:** `spec/pain/index.md`, linked from `spec/index.md`. It describes pain as an `Observation` whose code is the instrument, with a FHIR mapping, a `dataAbsentReason` table (declined, not asked, and unable to self-report or asleep as `not-performed` with text), and a worked example of a score, a reassessment linked to an analgesic, and an absent score. OQ-P2 is updated.
- **Checked:** the LOINC codes were looked up on the HL7 terminology server (LOINC 2.83), and NLM Clinical Tables agreed on the names. 72514-3 is active and quantitative. 38221-8 is active and ordinal. 56840-2 is discouraged. loinc.org refused the automated read.
- **Not done / not verified:** the LOINC answer list for 38221-8 was not read, so the FACES value type stays open. The examples were not run through the FHIR validator. Nothing for pain is built.

## 2026-12-13 - Hazard rows for pain scoring (PN-5)

- **Added:** H-095 to H-100 in `governance/clinical-safety/hazard-log.csv`. They cover a FACES score read as a numeric rating, pain not assessed recorded as no pain, a self-report scale used for a patient who cannot self-report, the wrong face or number tapped, altered FACES artwork, and a reassessment not linked to the intervention. Each is `open` and names the planned task for each control (PN-2 to PN-10). `spec/clinical-safety/measures.md` is regenerated.
- **Not done / not verified:** nothing for pain is built, so no row has evidence. Severity and likelihood are the author's proposal, not reviewed by a clinician or the Clinical Safety Officer.

## 2026-12-13 - Clinical text in other languages (TR-13, PN-11)

- **Added:** a "Clinical text" section in `spec/locales.md`. Triage flowchart text and pain-scale face labels and alt text are clinical content. Their translations stay machine-written until a clinically qualified speaker reviews them, and they are never translated at runtime. A locale without a table shows the source words, labelled as such. The record stores codes and the pack version, not translated words.
- **Not done / not verified:** no test holds the UI side of "never at runtime"; it was read on 2026-12-13, not checked by a test. No triage pack or pain scale exists yet. The MTS and FACES licence terms on translation have not been read (TR-1, PN-1).

## 2026-12-13 - FHIR R6 watch; storage held version-neutral (IO-15)

- **Added:** a section in `spec/interoperability/index.md` with R6's state as HL7's directory gave it on 2026-12-13. The published release is 5.0.0. R6 has a second full normative ballot (`6.0.0-ballot5`) and a snapshot, both draft, both dated 2026-07-17, with another ballot certain. The section explains why R6 would need no data migration, and when to revisit.
- **Test:** `fhir_census::storage_holds_no_fhir_resource_and_the_domain_depends_on_no_fhir_crate`. A planted `resourceType` in a migration made it fail.
- **Also recorded:** RD-1 was read and not built. A `planning` purpose reaches the policy table, the OpenAPI document and the UI's purpose lists in every locale, and which other purposes the opt-out should refuse is the maintainer's call.
- **Not done / not verified:** no R6 package was read for changes to the six resources served. The dependency half of the test was not seen failing, because a planted FHIR dependency would stop the build first.

## 2026-12-13 - A flaky HL7 feed test says why it failed

- **Seen:** on 45c6e09, whose change touched only metric files, `mllp_feed::a_message_for_another_kind_of_deployment_is_kept_and_an_unreadable_msh_is_answered` failed once in CI. Its last registration was answered `AR` where `AA` was expected. A re-run of the failed job passed.
- **Changed:** the assertion now prints the whole acknowledgement, so the next failure says which reason kept the message.
- **Not done / not verified:** the cause is not known. A guess, not checked: the random test patient sometimes resembles an earlier one in the shared CI database, and the duplicate rule rightly holds it for review. The test still uses random names and birth dates.

## 2026-12-13 - Every balancing metric named is in the registry

- **Added:** two draft metrics that the first two name as their balance: `referral-unacknowledged-open` (open referrals by age band) and `result-signoff-delay` (median and 90th centile). The registry now holds two pairs, each a speed metric with a safety metric that guards it. `metric_registry::check_registry` refuses a file whose id is not its name, an id used twice, and a named balancing metric that is not in the registry.
- **Tests:** the registry passes the check. Without `referral-unacknowledged-open` it fails, naming the metric that pointed to it. Duplicate and misnamed files fail too.
- **Not done / not verified:** still no runner (AN-5). All four entries are drafts with no approving owner. The age bands were chosen by an AI coding agent.

## 2026-12-13 - A metric registry format, with two draft metrics (AN-4)

- **Added:** `electronic-health-record-domain/src/metric_registry.rs` and `src/metrics/`, one TOML file per metric. The fields are those in `spec/analytics/index.md`, plus `kind`. `parse` names every missing field at once, and also refuses an unknown kind, time basis or review state, a speed or volume metric with no balancing metric, `reviewed` without who and when, zero values and an empty source list. Two entries exist: referral acknowledgement time (speed) and unsigned results by age band (safety). Both are drafts, and their sources name the migrations that create the tables.
- **Tests:** each of the 15 fields, removed in turn, is refused by name. The two entries parse. Every file in the directory is shipped. The extra refusals have their own test.
- **Not done / not verified:** no report runner reads the registry (AN-5), so no number is computed. The balancing metrics (`referral-unacknowledged-open`, `result-signoff-delay`) are named but not defined, and nothing checks that a named balancing metric exists. No owner has approved either entry. The thresholds (11, rounding 5) copy AR-1's placeholder.

## 2026-12-13 - Every column has a research release class (RD-5)

- **Added:** `governance/personal-data-inventory.csv` has a sixth column, `research_release`, set on all 736 rows. The counts are exclude 353, pseudonymise 125, release 149, date-shift 65, map 38 and generalise 6, following the de-identification steps in `spec/research-dataset/index.md`. Operational tables (audit, outbox, feed, tokens, exports) are excluded whole. Excluded too: free text, the patient's own words in an amendment, blood-group and HLA typing (genetic), who speaks for the patient, and security labels. A JSON body is `map`: nothing of it leaves except through a field-by-field mapping. Record ids and patient references are `pseudonymise`, and dates are `date-shift`.
- **Test:** `personal_data_inventory::inventory_rows_are_well_formed_and_unique` fails on a missing or unknown class, and on an identifier, staff identifier, free text, biometric or staff-trace column that is not excluded; only a reference to the patient may be pseudonymised. Both failures were seen with a planted row. The database test still finds every column listed.
- **Not done / not verified:** the classes were drafted by a rule on category and column name, then corrected by hand, by an AI coding agent. No privacy officer or data protection officer has reviewed a row. No extract exists to apply them (RD-3), and `map` has no mapping yet (IO-7). Whether a coded value such as a referral's state or an implant's MRI safety is safe to release unchanged depends on k-anonymity at the extract, which is not built.

## 2026-12-13 - A total cannot give away a suppressed count (RD-4)

- **Added:** `aggregates::show_parts` in the domain crate shows a total beside its parts. A small part is suppressed as before. While the suppressed parts together count fewer than the threshold, the smallest part still shown is suppressed too, with its own reason. When nothing is left to hide, the total is suppressed instead. So subtracting the shown parts from the total never isolates one small count. A true zero stays shown.
- **Tests:** cohorts of 0, 1 and 10, plus a differencing attempt over every mix of three parts drawn from nine sizes. With the second suppression turned off, two tests failed. The aggregate-reporting spec and the privacy-analytics proposal say what this covers.
- **Not done / not verified:** no route uses it, because no measure is broken down yet. Differencing between separate measures (for example audited and refused requests) is still only blunted by rounding. The threshold and rounding remain an engineer's placeholder (OQ-AR1). No privacy officer has reviewed the rule.

## 2026-12-13 - The $match answer passes the HL7 FHIR validator

- **Changed:** the `$match` entry's `search` element (score and `match-grade` extension) is now built by `interop::fhir_patient::match_search`, which the route and the validator test both use. A `patient-match` Bundle with a `certain` and a `possible` entry was added to the validator's set. The `AutoLink` census now names `interop/fhir_patient.rs` instead of `fhir.rs`, for the same reason as before.
- **Verified:** the `fhir-validator` gate passes. A grade of `maybe` made it fail on FHIR's required match-grade value set.
- **Not done / not verified:** the whole `$match` response from a running service was not validated, only the bundle built from the same parts. There is still no `$match` on `/fhir/R5`.

## 2026-12-13 - FHIR Patient/$match (ID-6)

- **Added:** `POST /fhir/R4/Patient/$match`. It takes a `Parameters` with a `Patient`, `onlyCertainMatches` and `count` (at most 20), runs the registration duplicate check's candidate search and the matcher, and answers a searchset Bundle, strongest first. Each entry has `search.score` and the `match-grade` extension: `certain` only where the matcher would allow an automatic link, otherwise `possible`. It links nothing. It is gated as a search of patient identity and leaves out a patient whose refusal of disclosure hides them. One audit row names the ids answered, never the demographics supplied; if that row cannot be written, nothing is answered. The CapabilityStatement now lists operations from the mounted routes, and its census counts them.
- **Clinical risk:** this changes what a calling system can be told about who a patient may be. New hazard H-094 ("A FHIR $match answer is taken as identification"), status controlled-unreviewed. The census that nothing in the service acts on `AutoLink` now names `fhir.rs`, with the reason: it only labels the grade.
- **Tests:** `http_patient_match` has two database tests. One runs with login off: the record comes back first, with a score and grade, nothing is linked, the audit row holds no demographics, and bad bodies get a 400. The other runs with login on: a patient who refused disclosure is left out and counted. Removing the consent filter made the second fail. Also: `$match` was added to the audit-refusal test, exempted from the GET-only search-audit walker with that reason, and given unit tests for the parameters, the grades and the statement. The whole database suite ran on a fresh database: 313 passed, and the one failure was that walker, which now passes. The database-free suite and the lints pass.
- **Not done / not verified:** no `$match` on `/fhir/R5`. The answer was not run through the HL7 FHIR validator. No UI uses it. The grade `probable` is never given. An empty answer does not tell the caller that a refusal of disclosure hid someone. Nobody has reviewed the grades or the hazard.

## 2026-12-13 - Every alert rule has a promtool test

- **Added:** promtool tests for the four rules that had none: the feed warning (not at 10 minutes, yes at 20), the outbox backlog (the same), lockouts, and slow requests (a histogram where every request takes between 1 and 5 seconds). The `docs-alert-rules` gate passes. Raising the slow-request threshold from 2 to 10 seconds made it fail.
- **Not done / not verified:** the tests use synthetic series, not a running service's figures. Whether the `EhrSlowRequests` 95th percentile is right for a site was not measured.

## 2026-12-13 - DTAC answers, the project's half (NA-10)

- **Added:** `spec/adoption/dtac-answers.md`, draft answers to the NHS Digital Technology Assessment Criteria form, version 2.0 (24 February 2026, required from 6 April 2026), for sections B to D. Questions only the manufacturer or deploying organisation can answer are marked "theirs": company details, CSO, DSPT, ICO, Cyber Essentials, whether a release is a medical device. Four answers are "Yes", each backed by a file: support for direct care, logging defined, APIs exposed, NHS number used. The rest say plainly what is missing: no CSO or signed safety case, no penetration test, no PDS connection, no NHS login, no user testing, no accessibility audit, no service history. Linked from the adoption index and `llms.txt`.
- **Not done / not verified:** the form was read from a third-party copy of NHS Digital's site (its hash is on the page), because `digital.nhs.uk` refused the request and `transform.england.nhs.uk` did not resolve here; it was not compared with NHS England's copy. Nobody has reviewed the answers. The API was not checked against GDS or NHS API guidance, and the Accessible Information Standard was not assessed against.

## 2026-12-13 - The service's log format, read and held by a test (QI-50)

- **Found:** `axa` 0.25 writes one JSON object per log line when the environment is production, and compact text otherwise, unless `LOG_FORMAT` (`compact`, `pretty`, `json`) says differently. Running the service with `LOG_FORMAT=json`, every line of a request carried `span.request_id` and `span.path`. The path is the route's template (`/api/patients/{id}`), not the id, and the query string was not logged.
- **Added:** test `start_binary::a_request_is_logged_as_json_with_its_request_id_and_without_its_query_or_id`. It starts the real binary with JSON logs, sends a request with a marked request id, a patient-like id and a searched name, and checks the lines. Run with `LOG_FORMAT=compact`, it fails. The finding is recorded in the service spec and in `governance/log-retention.md`.
- **Not done / not verified:** the production default was read in `axa`'s source, not run, because production needs settings this test does not give. The UI server's logs were not looked at. A field logged inside a request's span, other than the path and query, is not checked by this test.

## 2026-12-13 - The alert rules are checked in CI (docs-alert-rules)

- **Added:** gate `docs-alert-rules` (`scripts/gates/docs-alert-rules.sh`). It runs `promtool check rules` and `promtool test rules` on `operations/monitoring/` in Podman, as a step of CI's docs job, and in `scripts/ci-local.sh`, which says SKIP when Podman does not answer. `check-gates.py` and its own test pass with the new gate.
- **Not done / not verified:** the image is pinned by version tag, not digest: the digest read locally was the arm64 image's, not the multi-architecture list's. This entry was written before CI first ran the gate on a GitHub runner; whether that run passed is in the CI result for this commit.

## 2026-12-13 - Prometheus alert rules for the service's figures (QI-53)

- **Added:** `operations/monitoring/alerts.yml`, eleven rules: audit appends failing (critical), unaudited refusals, the HL7 feed's health (critical, warning, and unknown for 30 minutes, since no data is not healthy), refused feed messages waiting for a person, stuck and backed-up outbox events, the rate limiter overflowing, lockouts, and slow requests. `alerts.test.yml` holds promtool tests on synthetic series, and `README.md` says how to run them.
- **Added:** `tests/alert_rules.rs` in the service. It fails if a rule names a figure `src/metrics.rs` does not serve, so a renamed figure cannot leave an alert that never fires. The service spec's metrics row names it.
- **Tested:** `promtool check rules` and `promtool test rules` (Prometheus 3.16.0, in Podman) both passed. Raising the audit rule's threshold made the promtool test fail. The Rust test passes.
- **Not done / not verified:** promtool does not run in CI; only the Rust test does. Four rules have no promtool test. No rule was tried against a running service. There is no Alertmanager routing, notifier or dashboard. Every threshold is a starting point for the deployer, not measured.

## 2026-12-13 - A style guide that says what holds each rule (QI-23)

- **Added:** `STYLE.md`, rules for Rust, TypeScript and Svelte, SQL migrations, Markdown and commits. Each rule names the gate, lint or test that holds it, or says "by review" when nothing does. Linked from `CONTRIBUTING.md` and `llms.txt`. QI-78 (a `STANDARDS.md`) is left open with a note that this page covers it.
- **Not done / not verified:** written from the configuration files, gate scripts, `AGENTS.md` and `CONTRIBUTING.md`; no gate was changed. Rules marked "by review" are not checked by any tool. The Swift and Kotlin apps are not covered.

## 2026-12-13 - A testing workshop (QI-20)

- **Added:** `docs/testing-workshop/index.md`, five labs. Lab 1 writes a matcher test saying a missing birth date is not agreement, with its solution. Lab 2 runs the domain crate's 366 tests with no database. Lab 3 plants a line that the built-SQL census catches, then removes it. Lab 4 runs the audit trail's database tests on a fresh database. Lab 5 runs the photo-metadata unit tests and the browser tests. Each says what it does not prove. Linked from the tutorials index and `llms.txt`.
- **Not done / not verified:** labs 1 to 4 and lab 5's unit tests were run as written, with the solution test and the planted line removed afterwards. Not run: lab 4's step that starts the container (an existing one was used), lab 5's Playwright run, and lab 1's "make it fail" step. No newcomer has tried it, and the times are guesses.

## 2026-12-13 - Architecture decision records (QI-2)

- **Added:** `spec/adrs/`, fourteen decision records with an index, linked from the spec index and `llms.txt`. Each gives context, the decision, its consequences, and where its reasons were read: Rust and `axa` from a reference stack; FHIR R4; the append-only record held by the database; versioning by header; the matcher as a separate crate; the domain crate; PostgreSQL; no token in the browser; Keycloak; country rules as data; missing is not zero; Podman; openEHR not the store.
- **Not done / not verified:** the records were written after the fact from existing text and are not confirmed by the maintainer as the full reasoning. Two reasons were never written anywhere and are marked "not recorded": why Rust beyond reusing a known stack, and why Podman. ADR 0011 (packs) is a proposal, not a decision.

## 2026-12-13 - Rust patterns for clinical software (QI-18)

- **Added:** `docs/learning/rust-healthcare.md`, ten rules this code keeps, each with why it matters for patient data, where it is in the code and what holds it: missing is not zero; a check digit is not proof; no panics; checked arithmetic; times keep their zone; strict parsing; no values in logs; append-only, held by the database; census tests; tests that try to break the code. Linked from the FHIR learning path and `llms.txt`.
- **Not done / not verified:** the first exercise was run (removing the placeholder check fails three matcher tests; restored). Exercises 2 to 4 were not run. No clinical or regulatory reviewer has read the page, and following these rules does not make software safe or compliant.

## 2026-12-13 - A FHIR learning path, and tutorial 8: the record as FHIR (QI-17)

- **Added:** `docs/learning/fhir.md`, a path for a developer who has not used FHIR. It gives the FHIR R4 pages to read in order, then tutorial 8, then six exercises, each with a way to check the answer against the server or the code.
- **Added:** `docs/tutorials/08-the-record-as-fhir/`. It shows the `CapabilityStatement`, a search as a `Bundle` and a read with its `ETag`, an unknown search parameter refused, an empty allergy list that says it is not "none", LOINC codes and UCUM units, a create, a duplicate refused, a change with `If-Match` and a stale one refused, an element the record cannot hold refused, and FHIR going through the same access check. Listed in the tutorials index and `llms.txt`.
- **Not done / not verified:** see the tutorial's own line for how it was run. No newcomer has tried the path, exercise 6 (the validator) was not run, and the outside links were not followed while writing. The reading list and times are the author's.

## 2026-12-13 - What a specialty pack holds, as a design (XP-10)

- **Added:** `spec/care-settings.md` §8. A specialty pack uses the country packs' directory layout and loader, with one file per part (value sets, layout, forms, registry mapping, thresholds, pathway templates). Each part says what it can never do. The rules: a view adds and never hides; each threshold has its own reviewer and does not alert without one; no pack changes a core clinical rule; trends show their dates; the view in use is named; test vectors are needed to load. OQ-SP1 is updated and stays open.
- **Not done / not verified:** nothing is built; the loader reads no specialty file. No clinician, renal specialist or registry specification was consulted. Hazards are listed for later and are not in the hazard log. Ticking XP-10 means the section is written, not that it is agreed.

## 2026-12-13 - The HL7 reader moves to hl7 0.6, and a message it cannot read is refused before it is stored (HO-2; H-021)

- **Changed:** `hl7` 0.2.3 to 0.6.0 (with `hl7-2` 0.7, `hl7-3` 0.4), `er7` 0.2.2 to 0.5.1 (moved together, as `dependabot.yml` requires) and `snomed` 0.56.1 to 0.60.0, all past the two-day cooldown; the fuzz targets' lock too. The `hl7` releases between carry security fixes for input from another system (delimiter and frame injection in acknowledgements, allocation limits) and refuse some input they read before. Dependabot's pull request #26 moved `hl7` alone, with a lock that did not build; this replaces it.
- **Fixed, clinical (H-021):** the patient is read by the `er7` layer and the acknowledgement is built from the `hl7` layer's reading. With `hl7` 0.6, which refuses a message with no MSH-12 (it read one as v2.5), such a message would have been stored and answered `AE`, telling the sender it failed. A message the `hl7` layer cannot read is now refused before anything is stored (the reason with values withheld), kept for a person, and answered `AR`: the hand-built reply now carries the outcome's code, where it always said `AE`, which a sender reads as "send it again".
- **Tested:** all 912 database-free tests and the database suite on a new database, before and after the change; two new tests (`hl7_adt`: no MSH-12 and an unknown release are refused, the value not repeated, `AR` when kept, never `AA`; `mllp_feed`: over TCP, an unversioned A28 is kept, answered `AR` and creates no patient, and the same message with its version is applied). Each new check was seen failing: with the reading left as advice, and with the reply's code fixed at `AE`. `cargo deny` passes; the fuzz targets build. `snomed` is used only for `SctId`: its changed ECL results do not reach the service.
- **Not done / not verified:** no real sender's messages were replayed through the new reader; a sender that omits MSH-12 now has every message refused and kept until it is fixed. The fuzz targets were built, not run. The `hl7` releases' other changes (stricter dates in strict mode, Z-segment order) were read in its changelog and not each tried here. Pull request #26 is left open for the maintainer to close.

## 2026-12-12 - When dependencies are upgraded (QI-27)

- **Added:** a schedule in `docs/security/policy.md` §5: for each kind of dependency (an advisory, Dependabot's weekly groups, the five pins Dependabot leaves alone and what each moves with, `axa`, the Rust toolchain and the oldest Rust claimed, Node, the published crates), how it moves and when.
- **Not done / not verified:** the times (7 or 30 days after an advisory, 14 days for each Dependabot pull request, a month after a stable Rust) are proposed, not decided by the maintainer. Four Dependabot pull requests (#26 to #29, opened 2026-12-11) are open and not looked at (HO-2, HO-9).

## 2026-12-12 - Mental-health legal status as a pack, as a design (XP-7)

- **Added:** `spec/care-settings.md` §7: what a legal-status record holds with no country's law in the core (status, regime, start, an end computed from the pack's rule, who made it, restrictions, who is told, reviews, state, evidence) and what each pack supplies. Rules: no record reads "not recorded", never "informal"; ends are computed and watched on a worklist so no manual register is needed; transitions, periods and legal times come from the pack; an active status shows in the banner and carries a sensitivity label. Five hazards are named to write before it is built. OQ-ST2 is carried with the same recommendation.
- **Not done / not verified:** no statute was read; the reasons come from this repository's pages on other systems. No FHIR mapping was looked for. No clinician, Mental Health Act administrator or lawyer has seen it. Nothing is built and no hazard was added.

## 2026-12-12 - Log retention, drafted (QI-56)

- **Added:** `governance/log-retention.md` lists every log the system writes or a deployment adds (the audit trail, refused HL7 messages, the service's and the UI server's logs, metrics, a reverse proxy's access log, PostgreSQL's log, Keycloak's events, the chain check's log), what personal data each holds and a draft period. The audit trail is kept as long as the record, from the Records Management Code; operational logs hold no personal data and are kept short. Two logs are personal data even so: a proxy's access log, because a URL holds a patient record's id, and PostgreSQL's log, because a constraint error's detail can name values.
- **Not done / not verified:** 90 days and 13 months are an engineer's figures, not sourced or reviewed. No log store, rotation or deletion is configured or tried. An EU deployer's national rules were not read. The PostgreSQL point is from how the server reports constraint errors, not from a log of this service.

## 2026-12-12 - A secondary-use export, as a design (XP-9)

- **Added:** a design note in `spec/privacy-analytics.md` on the four points XP-9 names. Purpose: the policy has a `research` purpose that no role may claim; a secondary-use export would be a job per approved project, by a role holding nothing else, with the project in every audit row and opt-outs applied when it reads. Cell size: the AR-1 rule is the one implementation, plus suppressing totals that would reveal a suppressed cell. Keys: a pseudonymisation key separate from the audit and export keys, per project, held by the controller. OQ-HE1 is broadened to ask whether any secondary-use output is still personal data.
- **Not done / not verified:** nothing is built. The EHDS dates come from the research-dataset page's law-firm summaries; the regulation's text was not read. No data protection officer has seen it.

## 2026-12-12 - The export files' encryption is in the cryptography inventory (PQ-1)

- **Fixed:** `governance/crypto-inventory.csv` had no row for the export jobs' files (OF-4): AES-256-GCM under a per-job key derived with HKDF-SHA256 from `EHR_EXPORT_KEY`. Row CR-14 adds it. The inventory's test checks crates, and `aws-lc-rs` was already named for TLS, so a new use of a crate already listed could not fail it. Found while reading key custody for XP-9.
- **Not done / not verified:** the other uses of hashing (`link_token.rs`, `packs.rs`, `photos_store.rs`, `disclosure_rules.rs`) were read and are plain SHA-256 digests under CR-07 and CR-06; no test ties a use in the code to a row, only a crate.

## 2026-12-12 - What poor signal needs, as a design (XP-4)

- **Added:** a design note in `spec/mobile-viewability.md`: what the UI does today when the connection drops (a failed request says not to assume anything; a create whose answer was lost keeps its key and its "Now", so it can be sent again by hand), why reading offline should be a defined snapshot (CA-7) and not a cache of pages, and what any queue of writes must meet. The first constraint: the API keeps an idempotency key for 24 hours, so a write sent again after that can be stored twice. It lists five hazards to write before either is built.
- **Not done / not verified:** nothing is built; no lost connection was tried. OQ-5 and OQ-MV1 stay open, as they depend on which sites deploy first. No hazard was added, since nothing it describes exists.

## 2026-12-12 - Draft retention periods, unreviewed (QA-4)

- **Added:** `governance/retention-schedule.md` has a draft minimum for each retention class (adult, children's, maternity, mental health, cancer and deceased-patient records, referrals not accepted, photos, audit, refused feed messages, stored answers), each marked unreviewed and tied to a page of England's Records Management Code of Practice (2021, updated August 2023). It records what the Code says about a shared record (the longest period of any service that wrote into it), about audit trails (kept as long as the record) and about systems that cannot delete (mark the record dormant and take it out of daily use).
- **Not done / not verified:** the official NHS pages could not be fetched from here (one does not resolve, one returns an empty answer), so the Code was read from a copy published by a GP practice; every row must be checked against the official Appendix II. No period is configured and nothing is deleted. An EU deployer's member-state periods are not given. A dormant marking, holds for access requests or proceedings, and a per-patient longest period are recorded as questions, not built. Nobody has reviewed any figure.

## 2026-12-12 - A token of post-quantum size gets through (PQ-7)

- **Tested:** a signed token the size ML-DSA-65 makes (6.4 KB: a 3309-byte signature, base64url) is sent to the real binary with Keycloak on (`tests/start_binary.rs::a_token_of_post_quantum_size_reaches_the_verifier`): it reaches the verifier and is refused there with 401, the same answer as a short token. A 1 MiB bearer is cut off before the verifier; 500,000 bytes still reached it, tried by hand, so the limit lies between. The UI's proxy passes one whole through the real `fetch` to a listener (`tests/unit/proxy-handler.test.ts`). The browser holds only the session id, so the 4 KB cookie limit does not apply.
- **Not done / not verified:** the token is filler of the right size, not a real ML-DSA signature (Keycloak cannot issue one yet, PQ-8). No reverse proxy is shipped and none was tried; nginx's default limit of 8 KB per header line fits 6.4 KB, ML-DSA-87 (about 8.3 KB with the same claims) would not.

## 2026-12-12 - A patient photo leaves the browser without its place, camera or comments (QA-9, ASVS V5; H-017)

- **Changed:** the clinician interface removes a photo's metadata before it uploads it (`src/lib/photo-metadata.ts`), working on the bytes alone, with nothing decoded or re-encoded: from a JPEG, EXIF (with GPS, camera and thumbnail), XMP, IPTC, MPF images, comments and anything after the end of the image; from a PNG, text, time and EXIF chunks. A phone photo taken at home carries that home's position. An orientation other than upright is kept as a minimal EXIF with that one tag, so the face is drawn as before. A file that does not read as the PNG or JPEG it claims is refused with the wrong-type sentence, and the size limit is checked on what is sent. The patient is fixed before the file is read; if the page moved to another patient meanwhile, nothing is sent.
- **Tested:** `tests/unit/photo-metadata.test.ts` on a made-up JPEG written with exiftool (GPS, camera make, comment, XMP, thumbnail, orientation 6) and a PNG with a text chunk: the metadata goes, the frame and scan bytes are unchanged, the orientation stays, a second clean changes nothing, malformed files give null. Keeping APP1, dropping the orientation and keeping PNG text each failed it. A browser test uploads the JPEG and checks what was sent: none of the metadata, and the browser draws it 4 wide and 8 high, as it draws the original. exiftool finds only JFIF and the orientation in the cleaned file. A browser test that uploaded four bytes as a PNG now uploads a real one.
- **Clinical risk:** H-017 (a patient photo is wrong or hostile): controls, evidence and residual updated; the photo's picture and the page's checks of the patient are unchanged. Status stays `controlled-unreviewed`.
- **Not done / not verified:** the server is unchanged and stores what it is given, so a photo sent by another client keeps its metadata; doing it there would end the rule that the server never parses an image. Only a JPEG turned a quarter was tried in a browser, not every orientation, a progressive JPEG or a real phone's file. No new sentence: a file that cannot be read gets the wrong-type one.

## 2026-12-12 - The built SQL reviewed, and a census that holds it (QA-9, ASVS V1)

- **Reviewed:** the 134 places, in 32 files, where the service builds a query's text with `format!` and wraps it in `AssertSqlSafe`. Every spliced value was listed mechanically and each kind read ([`docs/security/built-sql.md`](docs/security/built-sql.md)): constants, fragments built from constants, numbers, timestamps the code formats, two settings checked against a fixed form at start-up, and an archived partition name checked by `plain_name`. Nothing from a request reaches a query's text; request values are bound.
- **Added:** `tests/built_sql_census.rs` counts the calls per file against a reviewed list, so a new built query fails until it is read and the count raised. Lowering one count on purpose made it fail.
- **Changed:** the ASVS reading's V1 row now points at the review instead of listing it as missing. It had said 32 places; there are 134 calls in 32 files.
- **Clinical risk:** none; no behaviour changed.
- **Not done / not verified:** the census counts calls, not what they splice, so a reviewer still reads each new one. `referral_worklist::list_with` is public and takes any periods; only checked settings and tests call it.

## 2026-12-12 - OWASP ASVS 5.0, read by chapter (QA-9, in part)

- **Added:** [`docs/security/asvs.md`](docs/security/asvs.md): for each of the 17 chapters of ASVS 5.0 (names read from the standard's own repository), what in this repository bears on it and what is known to be missing. Level 3 is proposed as the target before real use and Level 2 as the next milestone, with the standard's own reasoning; the level is not decided. Linked from the security note.
- **Clinical risk:** none; documentation.
- **Not done / not verified:** **no compliance is claimed at any level.** Nobody has read the requirements one by one; the evidence named is where a part of a chapter is held, not proof the chapter is met. Missing items it names include multi-factor authentication, multi-tenancy, image metadata stripping, a review of the 32 `AssertSqlSafe` places, and limits shared between replicas.

## 2026-12-12 - Fuzz targets for the HL7, MLLP and FHIR Patient readers (QI-29, in part)

- **Added:** `electronic-health-record-service-with-rust/fuzz/`, a `cargo-fuzz` crate outside the service's workspace with three targets: `hl7_adt` (`patient_from_adt` and the acknowledgement; the acknowledgement is a message and its `MSA-3` note one line within `MSA_TEXT_MAX`), `mllp_frame` (`take_frame` until it stops; every frame within the limit, without a start-of-block byte, and consuming input) and `fhir_patient` (`from_fhir_json`). Seeds come from the HL7 samples. Its `Cargo.lock` was started from the service's, so it uses the same versions. The README says how to run them and records each run; the security policy names it.
- **Run:** 2026-12-12, 10 minutes per target in parallel on a loaded machine: 424,017, 461,260 and 451,642 runs, no crash and no failed check.
- **Changed:** `.containerignore` leaves out a fuzz corpus and its crashes.
- **Clinical risk:** none; no code of the service changed.
- **Not done / not verified:** not in CI and not scheduled; the build takes about half an hour and 10 GB. Ten minutes is short, and inputs stayed a few hundred bytes long. No planted fault was used to show a target catches one. FHIR resources other than Patient, and the FHIR search parameters, are not fuzzed.

## 2026-12-12 - A generator of synthetic sandbox patients (QI-35)

- **Added:** `scripts/sandbox/generate.mjs --count N --seed S` writes a dataset in the format of `operations/sandbox/dataset.json`: Sandbox family names made from syllables, 999-range national numbers from 9992000000 that pass modulus 11 (apart from the fixed dataset's), birth days from the 13th, a heart rate for each, a temperature for every third and an allergy for every fourth. The same count and seed give the same file. `scripts/sandbox/load.mjs --dataset <file>` loads it, with the same checks that refuse anything not plainly synthetic.
- **Tested:** `scripts/sandbox/test_generate.mjs` (gate `docs-load-harness`): 2,000 generated patients pass the loader's checks, a seed repeats, numbers never meet the fixed dataset's, the counts per kind, bad options refused, `--dataset` read. By hand on the try-it stack: 200 patients, 267 observations and 50 allergies in 26 seconds, none refused as a possible duplicate; a second run added nothing.
- **Clinical risk:** none; test data for a development stack. Never load it into a live record: the loader's flag is still the only guard.
- **Not done / not verified:** no problems, medications, encounters, sex or addresses; values are random, with no clinical realism. More than a few thousand patients not tried. The first try failed on expired tokens: the Podman VM's clock was about two hours behind after the Mac slept, and `podman machine ssh` could not reset it; it was right again minutes later.

## 2026-12-12 - A database indexing guide (QI-63)

- **Added:** [`docs/performance-efficiency/database-indexing.md`](docs/performance-efficiency/database-indexing.md), for a contributor adding a table, view or query: why a `*_current` view is an anti-join and not `DISTINCT ON`, the patient and time index on a versions table, stored generated key columns with GIN indexes for search (and the 54 ms to 6 ms the migration recorded), how `tests/current_views.rs` proves an index is used, the rules a migration keeps, and where an index does not help (the audit chain's lock). Linked from the performance note.
- **Clinical risk:** none; documentation.
- **Not done / not verified:** it describes the migrations as read, and quotes figures from their headers; nothing was measured for it. Partitioning, pool sizes and FHIR search are left out.

## 2026-12-12 - A daily check of the audit chain, and a planted break (QA-3)

- **Added:** `scripts/audit-verify-check.sh` asks `GET /api/audit/verify` once, appends the answer to a log, and exits 0 (intact), 1 (tampering, 409), 2 (a key not held, 424, not tampering) or 3 (no verdict), so a scheduler can alert. The token is given to `curl` on its standard input, not on a command line. Runbook: [`operations/audit/verify-daily.md`](operations/audit/verify-daily.md), with systemd and cron examples and what to do for each exit.
- **Tested:** `scripts/test_audit_verify_check.sh` runs each answer against a stub service (in the `docs-backup-drill` gate); swapping the exit codes of 409 and 424 fails it. By hand on the development stack: 200 and exit 0; then row 6 of the audit trail altered as the database owner (triggers disabled for it), and the check answered 409 naming row 6 and exited 1. A run without a token exited 3.
- **Clinical risk:** none; an operations script.
- **Not done / not verified:** no deployment runs it. A Keycloak service account to run it was not tried (the API's integration tokens cannot: they carry only the integrator role). It passes no checkpoint, so removing the newest rows is not detected. The 424 answer and an unreachable service were tried only against the stub.

## 2026-12-12 - Tutorial 7, exploring the API (QI-8); the cause of the tutorial 5 failure (NA-22)

- **Added:** [tutorial 7](docs/tutorials/07-exploring-the-api/index.md): the OpenAPI document and the policy resource and action on a route, what a refusal looks like (401, 404 that does not say whether the record exists, a refused record with `error_codes`), `X-Purpose-Of-Use` and an unknown purpose refused, and a create sent twice with an `Idempotency-Key` (the second a replay) and then with a changed body (422 `idempotency_key_reused`). The tutorial checker runs it.
- **Fixed:** tutorial 5 failed now and then after tutorial 3. Tutorial 3 registers a second SandboxAlder record with no allergies, and the page took the last `"id"` in the search answer, so when that record came last the patient was tied to it and the allergy read showed none. Tutorials 3, 5 and 7 now pick the record that holds a national number.
- **Changed:** the tutorial checker reads an `/api/…` path ending in `.json` whole, so `/api/openapi.json` is checked against the route list.
- **Clinical risk:** none; documentation and a check script.
- **Not done / not verified:** no Postman collection (the OpenAPI document has no request or success bodies yet, so one would be written by hand and drift). Tutorial 7 does not show FHIR beyond `metadata`, list limits, rate limits or integration tokens. Run on macOS only. Three full `check-tutorials.py --run` passes after the fix, with `DOCKER_HOST` set because of the Podman problem of the entry below; the old failure came in about half the full runs, so three passes make it likely, not certain, that it is gone.

## 2026-12-12 - A security review checklist (QI-44)

- **Added:** `docs/security/review-checklist.md`: for a change to authentication, authorisation, consent, audit, cryptography, input parsing, secrets or an unauthenticated path, the questions to ask, by kind of change, each naming the test or file that already holds the rule (route census, OpenAPI census, purpose sweep, audit coverage, chaos sweep, log privacy, Keycloak guard, append-only triggers, security headers, advisory expiry). Linked from the security policy and from the contributing checklist.
- **Clinical risk:** none.
- **Not done / not verified:** nothing makes anyone use it. It adds no rule; it is not a threat model, a penetration test or an audit.

## 2026-12-12 - try-it says when Podman cannot be reached; a workaround for it (NA-22)

- **Fixed:** `try-it.sh down` read a failed `podman compose ps` as "no containers left" and reported "containers []" while Postgres was still running. It now says compose failed and that whether the stack is down is not known.
- **Added:** tutorial 2's troubleshooting table says what to do when `podman compose` answers "could not find a matching machine for connection" or "unknown machine state" on macOS though `podman ps` works: point `DOCKER_HOST` at the machine's API socket. Seen here on 2026-12-12; with it, the stack came up and down and the tutorials ran.
- **Changed:** for a tutorial page that fails, `check-tutorials.py --run` also prints the end of the shell's error output, where a helper's refusal shows.
- **Clinical risk:** none.
- **Not done / not verified:** why `podman machine inspect` began failing is not known. Tutorial 05 block 8 failed once more with Podman reachable (the patient's allergy read came back without the allergy) and did not repeat in ten tries; the cause is open (NA-22).

## 2026-12-12 - The tutorial checker says what a block printed (NA-22)

- **Changed:** when a tutorial's shell block does not print a line the tutorial quotes, `check-tutorials.py --run` now also says what it printed, so a failure that does not repeat can be read. Tried on a made-up page: "did not print the quoted line: goodbye; it printed: hello there".
- **Clinical risk:** none.
- **Not done / not verified:** the failure of tutorial 05 that prompted it is not explained.

## 2026-12-12 - A form sent again with changes after a lost answer says what happened (HO-6)

- **Fixed:** when a create's answer was lost and the person changed another field and pressed again, the service refused the reused key (422 `idempotency_key_reused`) and the page said only that something went wrong. Every page now says the form was sent before with different details, that the first may have been saved, and to reload the page to see what was recorded. The key is kept, so pressing again cannot store a second record; reloading gives a new one. `commonProblem` reads the body for this (34 call sites now pass it). The sentence is in all 22 tables (machine-written outside English, not reviewed).
- **Tested:** a unit test of `commonProblem`; a browser test with a stubbed API, seen failing when the code is not recognised; and a sign-in suite test against the real service: the first is stored, the changed form is refused, the page says so, and the service holds one record by the first author. All 360 browser tests and 25 sign-in tests pass.
- **Clinical risk:** recorded on H-087 (evidence and residual, narrowed); status unchanged. The page still does not show whether the first was stored.
- **Not done / not verified:** the translations are not reviewed. In the same gate run, tutorial 05 failed once on a line it did not print, and passed on the next run: not explained (NA-22).

## 2026-12-12 - try-it can run with no site time zone (HO-6)

- **Added:** `EHR_SITE_TIME_ZONE= sh scripts/try-it.sh up` (set and empty) starts the stack with no site time zone; unset, it is still Europe/London. The tutorial's troubleshooting table says what that looks like.
- **Seen:** on such a stack the whole sign-in suite gave 20 passed, including the "Now" replay test, and 3 failed: the three tests that type a time, each waiting for a time field that cannot be typed in, which is what the UI does with no zone. A comment that said no zone was set in that suite is corrected.
- **Clinical risk:** none: a test stack option. No hazard change.
- **Not done / not verified:** no CI job runs the suite with no zone. A form changed in another field after a lost answer is still refused with a general error.

## 2026-12-12 - A review checklist (QI-22)

- **Added:** `CONTRIBUTING.md#review-checklist`: what an author checks before sending a change and a reviewer before approving it, in four groups (the change, clinical safety, security and privacy, words). Each line is a rule the project already holds, linked to where it is written.
- **Clinical risk:** none.
- **Not done / not verified:** nothing makes anyone use it: there is no pull request template and no check. It adds no rule of its own.

## 2026-12-12 - "Now" sent again, against the real service (HO-6)

- **Tested:** a new sign-in suite test (the nightly try-it job) records "asked now" with "Now" ticked; the first send reaches the real service and its answer is dropped, the page's clock moves two minutes on, and the send again is a replay under the real idempotency layer: the page says "Recorded.", and the service holds one record at the first minute. With the second send's time moved on by hand, as the page did before 2026-12-10, the real service refuses it and the test fails.
- **Clinical risk:** none new: a test of H-087's control. No hazard change.
- **Not done / not verified:** the built UI against the real service with no site time zone (the try-it stack sets Europe/London); a form changed in another field after a lost answer is still refused with a general error. The whole sign-in suite passed except this test's first draft, which left the form incomplete; after the fix it was run alone.

## 2026-12-12 - A data check for national numbers the old edit lost (CQ-47)

- **Added:** `operations/data-checks/cq-47-lost-national-numbers.sql`, a read-only query that lists every patient version that lost a national number when the version before held more than one: what the edit form and the HL7 feed did before 2026-12-04 (H-085). Numbers are compared as digits. `operations/data-checks/README.md` says how to run it in a read-only session; each row is for a person to review, and a correction is a new edit. A database test includes the same file and checks it lists the form's shape, the feed's shape and a blanked field, and not a gained number, a single corrected number, a reordering or the same number with spaces.
- **Corrected:** the task and H-085 said the compare page showed only the first national number. It shows none: it compares typed names and birth dates. That residual is removed from H-085.
- **Clinical risk:** recorded on H-085 (controls, evidence, residual); status unchanged.
- **Not done / not verified:** not run against any real deployment's data (there is none). A number lost from a record that held only one is not listed. Nothing runs the check on a schedule or corrects a record.

## 2026-12-12 - Choose the language from the header (NA-21)

- **Added:** a Language list and a Change button in the clinician UI's header, on every page. It lists every locale in its own language, keeps the page and its query, and changes only the locale prefix; choosing alone does not move the page (WCAG 3.2.2). The accessibility page says how to use it and cites its browser test. The label and button are in all 22 tables.
- **Fixed in tests:** one test clicked any form's submit button, which now also matched the header's; it is scoped to the page's main content.
- **Clinical risk:** low, and recorded on H-051: a machine-written, unreviewed locale is now one choice away; every page in one still says so, in English too, and the new test checks that after switching to Welsh. Status unchanged.
- **Not done / not verified:** the translations of the three new strings are machine-written and not reviewed. Without JavaScript the button does nothing. It is a native select, not the Lily PickerBar's locale picker, which needs a new dependency. The sign-in suite against the real stack was not run; it has no selector the new controls could also match. All 358 browser tests pass, and the new one fails with the handler removed.

## 2026-12-12 - try-it comes down on GitHub's runner too (NA-3, fix)

- **Fixed:** on GitHub's runner the try-it stack came up and all 23 sign-in browser tests passed, but taking it down failed: rootless Podman could not remove the Postgres container's network, leaving it stopped with its volume. The first fix only checked for running containers, so the tutorial run's new stack reused the old database, whose passwords it did not have, and Keycloak exited (manual run 48948086912). `try-it.sh down` now tries the removal a second time, then stops with a message if any container, running or stopped, or any volume of the stack is left. The gate shows the teardown's output.
- **Clinical risk:** none.
- **Not done / not verified:** passed locally (23 passed, 4 tutorials; the volume is listed while up and gone after). Whether the second pass clears the runner's error is not known until the next run there. The UI job of one manual run failed because GitHub timed out downloading the pnpm setup action; nothing in the code.

## 2026-12-12 - The nightly try-it job finds Compose (NA-3, fix)

- **Fixed:** the first two runs of the `try-it` job (a manual run on 2026-12-11 and the nightly run) stopped at the first `podman compose`: the runner has no `docker-compose` on its PATH, only Compose v2 as a Docker CLI plugin. The job now names that binary as Podman's compose provider, still pointed at Podman's socket.
- **Clinical risk:** none.
- **Not done / not verified:** cannot be run off GitHub; the next manual or nightly run shows whether the stack comes up there.

## 2026-12-11 - The load harness stops tripping over its own synthetic patients (HO-1)

- **Fixed:** the nightly and a manual run failed their load budgets on HL7: every HL7 registration refused at one worker and half at others, as synthetic birth dates repeat after 19,200 patients and the names share `Load<stamp>`; and about 1 % of HL7 updates at 32 workers, as two updates for one patient were in flight at once, which the feed refuses by design. Now every synthetic patient carries its own valid national number (REST and HL7 PID-3), which the duplicate check reads as a non-match; only registrations take a patient number; and `hl7-update` sends one message at a time per patient. The compare scenario still sends records with no national number.
- **Clinical risk:** none: test tooling.
- **Not done / not verified:** a local run passed the HL7 steps with no failures at 1, 8 and 32 workers, but made fewer than 19,200 patients, so the past-the-cycle case rests on a unit test and the matcher's rule that different national numbers are a non-match. The next nightly run will show it on GitHub's runner. The registrations now take the matcher's early non-match more often, which may make them faster than before: earlier numbers are not comparable for `register` and `hl7-register`.

## 2026-12-11 - An accessibility page in the application (NA-19)

- **Added:** `/accessibility`, linked from every page's footer: seven features (light and dark, high contrast and forced colours, text size and narrow screens, language, right-to-left writing, the keyboard's skip link, screen reader announcements) and how to use each. Each cites the browser tests that hold it (`src/lib/accessibility.ts`), and `tests/unit/accessibility.test.ts` fails when a cited test is renamed or removed. A new browser test for the skip link. EN 301 549 page updated (12.1.1 in part, 5.2).
- **Words:** English, and machine-written in the other 21 tables. **No translation is reviewed.**
- **Clinical risk:** none: an information page and a footer link.
- **Not done / not verified:** no route to support (V4.1.1 12.3); not an accessibility statement (AS-12); not tried with a screen reader or by anyone with a disability; there is no language picker (NA-21, added). Seen failing: the footer test with the link removed, the unit test with a cited title changed. The whole browser suite passed.

## 2026-12-11 - The newcomer's path is tested every night (NA-3)

- **Added:** gate `try-it` (`scripts/gates/try-it.sh`): the try-it stack, the sign-in browser tests against it (new `scripts/try-it-browser.sh`, which adds the users they need), and every tutorial's commands. A nightly CI job `try-it` and `ci-local.sh --full` run it. `playwright.keycloak.config.ts` tests a UI already running when `EHR_E2E_UI_URL` is set (Vite allows one preview per project).
- **Fixed:** the sign-in browser suite (`tests/e2e-keycloak`), which nothing had run for a while: four tests had drifted from the UI (a Compare button since removed, a refused HL7 message found by an id no longer shown, the suspicion time now asked in the site's time, a purpose check counting the menu's requests) and one filled a form before the page had hydrated. The tests changed; the application did not.
- **Clinical risk:** none: tests and tooling. The drift itself meant these screens had gone without an end-to-end test against a real Keycloak.
- **Not done / not verified:** passed locally three times on new stacks (22 passed, 2 skipped by design, 4 tutorials). The CI job has not run: it runs nightly or by hand, and compose on the runner goes through Podman's socket, untried there.

## 2026-12-11 - The release lists the image's own layers (NA-16)

- **Added:** the release workflow's `image` job reads the API image, by its digest and before it is public, with trivy (0.77.0, pinned by the release's checksum), writes a CycloneDX SBOM of its base system and packages, checks it with the new `scripts/check-image-sbom.py` (CycloneDX, an operating system, at least one system package), and the release attaches it beside the crate and UI SBOMs. `scripts/test_release.sh` checks each step and the checker; the NIS2 and Cyber Resilience Act pages and the release-by-hand runbook say so.
- **Clinical risk:** none.
- **Not done / not verified:** no release has run it; the workflow was not run. Tried locally on a three-week-old API image pushed to a registry on this machine: Debian 13.7, 104 packages. Only the amd64 image is read. trivy does not see the Rust binary's crates (their own SBOM does). The UI image is not released (CQ-22).

## 2026-12-11 - Run the database gate by hand on a new database (LC-25)

- **Changed:** `spec/local-ci.md` says why the database gate fails when run by hand on the long-lived test database (registrations refused as duplicates of earlier runs' patients; a grant not found in a list cut at its limit), and how to run it on a new one. `ci-local.sh --full` and CI already use an empty database.
- **Clinical risk:** none.
- **Not done / not verified:** the four tests that fail on an old database were not changed (`http_aggregates` was, earlier the same day).

## 2026-12-11 - The clash report passes the arithmetic gates (CQ-46, fix)

- **Fixed:** CI failed on `507acfd01` and `a33d0548a` in `service-clippy-arithmetic`: the CQ-46 report added two integers in `links.rs`, which the project's checked-arithmetic rule forbids. The pairs are now walked by splitting the slice, and the count of groups is the number of rows read. No behaviour changes.
- **Clinical risk:** none.
- **Not done / not verified:** I ran `service-clippy` but not `service-clippy-arithmetic` or `service-checked-arithmetic` before pushing CQ-46, and read a Dependabot run on the same commit as the main CI run. `main` was red from about 02:30 to 07:25 UTC.

## 2026-12-11 - Handoff after the overnight loop

- **Added:** a "Handoff 2026-12-11" section at the top of `tasks.md`: what landed overnight, what waits for the maintainer, and the order of what is next.
- **Clinical risk:** none: a document.
- **Not done / not verified:** the CI of the last three commits before it had not been read when it was written.

## 2026-12-11 - Widening a proxy's terms needs a reason too (CQ-68)

- **Changed:** `PUT /api/patients/{id}/relationships/{relationship_id}` refuses (422) a change that leaves a `self` or `proxy` relationship active with no reason, as creating one is refused: otherwise a proxy could be granted identity only, with a reason, and given allergies and the access log later with none. Ending a relationship needs no reason. Service spec, `openapi.json` (a description), H-011's control reworded.
- **Clinical risk:** yes, in the safe direction: what an administrator must enter before a patient's or proxy's access is widened. The clinician interface only ends relationships, so no screen changes.
- **Not done / not verified:** the test failed with the rule switched off (200 for 422) and passes with it; ending with no reason is tested. The reason is free text nothing checks. A client that changed such a relationship's dates with no reason is now refused. The database suite then failed once, in `http_roles`, a registration refused as a possible duplicate of a patient left by an earlier run on the same scratch database (the kind of failure LC-25 records); `http_proxy_scopes` and the other 307 passed.

## 2026-12-11 - How to make a release by hand (LC-11, part)

- **Added:** `operations/release/by-hand.md`: what `release.yml` does, job by job, as commands a person can run when GitHub cannot; who may (the maintainer only); where the source is besides GitHub; and that an image made this way has no build provenance attestation and must say so.
- **Clinical risk:** none: a document.
- **Not done / not verified:** a dry run on 2026-12-11 ran the version checks, the notes, the tags, `require-ci-ok`, `cargo deny` for the service and two of the three SBOMs, and published nothing. Not run by hand: the conformance report, the two-platform image build, `smoke-image.sh`, the publish by digest, the tags and the release. No second registry is chosen. Found on the way: the tag `v0.2.0` is not signed (CQ-69), and `cargo cyclonedx` leaves a file in the domain crate's directory.

## 2026-12-11 - An incident response runbook for the project, and what signing really covers (QI-47)

- **Added:** `operations/security/incident-response.md`: what the maintainer does when the project itself is attacked, in five playbooks (a committed secret; the maintainer's account, key or machine; a malicious dependency; a release that is not what its tag says; a vulnerability being exploited), and what a deployer is told. The security policy and the NIS2 answers link to it.
- **Corrected:** the security policy said commits on `main` are signed. On 2026-12-11, 70 of 935 were not verifiably signed (2026-10-31 to 2026-12-02); all since 2026-12-03 are; `main` has no protection rule and the repository no ruleset. The policy says so, and CQ-69 asks the maintainer to decide on a rule.
- **Clinical risk:** none directly: documents.
- **Not done / not verified:** the runbook has never been followed and no exercise was held. Tried once, with no incident: the secret scan of the whole history (938 commits, none found), the list of commits not signed by a trusted key, `git verify-commit`, `git ls-remote`, `cargo tree -i`, `pnpm why` and the lock-file search. Not tried: `gh attestation verify` on an image and `cargo yank`. No time is promised to anyone, and there is no deputy.

## 2026-12-11 - Merged groups that already hold two national numbers can be found (CQ-46)

- **Added:** `GET /api/patient-links/clashes`, for a clinical administrator: every pair of records in one merged group whose verified national identifiers differ, as record ids and the matcher's codes, 500 groups a call with `after` to go on. It changes nothing. Since 2026-12-04 a merge or an edit that would make such a group is refused; this finds the ones joined before. Policy table, OpenAPI document, the label and audit censuses, the service spec, the API surface and H-020 (control, evidence, residual reworded; status unchanged).
- **Tests:** a store test plants a group as an old merge would have left it, finds exactly that pair, checks no identifier is in the answer and that nothing changed, then unmerges and finds nothing. The chain of merges and the joining edit are now also tested through the HTTP API, with the code `different_national_numbers`.
- **Clinical risk:** yes: it shows an administrator records of two people that are read as one. It gives out record ids only, to the role that can already merge.
- **Not done / not verified:** no screen shows the report, and nothing asks for it on a schedule, so a group is found only when someone asks. Not run on a large database: each group's records are read one by one while the merge lock is held, so merges wait meanwhile. The new tests passed at the first run; the HTTP ones cover behaviour that landed on 2026-12-04. The database suite was run on a new database (308 passed); on the local one, many runs old, three tests that this change does not touch fail (LC-25).

## 2026-12-11 - The interface asks how identity was checked before it sends a patient or proxy link (CQ-68)

- **Changed:** on a patient's access page the reason field is required when the relationship is the patient or a proxy, so the browser stops the form before it is sent, in the browser's own language; for the care team it is optional as before. The proxy browser test checks that nothing is sent without a reason, that the reason is sent, and that the care team needs none.
- **Clinical risk:** it changes what an administrator must enter, in the same direction as the service's rule (H-011); a clinician's view of a record is unchanged. The hazard log already carries the control from the service's change; this adds evidence to it.
- **Not done / not verified:** the test failed with the attribute removed and passes with it. The browser's own message for an empty required field was not read by a screen reader. A reason of spaces only passes the browser and is refused by the service, whose English words are then shown.

## 2026-12-11 - The tutorials' commands are checked (NA-20)

- **Added:** `scripts/check-tutorials.py`. With no stack (in the `docs-load-harness` gate, so on every push) it checks that each command block of tutorials 3 to 6 is valid shell and that every script, sample file and API path a page names exists. With `--run` it starts the stack with `try-it.sh`, runs every block in order and compares each quoted answer, then stops the stack; it refuses to start when a stack is already there.
- **Fixed:** one quoted answer in tutorial 3 that the run showed was not what the service prints.
- **Clinical risk:** none.
- **Not done / not verified:** `--run` passed once on macOS and is not in CI, so a changed answer is caught only when someone runs it. The no-stack check was seen failing on a misspelt route and a misspelt script name, and `--run` on a misquoted line. Tutorials 1 and 2 are not covered.

## 2026-12-11 - A tutorial for the HL7 v2 feed (NA-5)

- **Added:** `docs/tutorials/06-a-patient-arrives-by-hl7`: the stack started with `EHR_MLLP_BIND`, a dry run, a registration and an update sent with `scripts/hl7/send.mjs`, a repeat that writes nothing, two refused messages and the queue they wait in. NA-5's five tutorials are written; NA-20 is the test that would keep them true.
- **Clinical risk:** none: a document, made-up people.
- **Not done / not verified:** every command block was taken from the page and run in order on a new stack on macOS; one quoted answer was corrected to what the run printed. No test does this (NA-20). Not tried on Linux or Windows, with TLS, or with a real sender; resolving a refusal and a refused possible duplicate were not run.

## 2026-12-11 - A tutorial for the patient's own view (NA-5, part)

- **Added:** `docs/tutorials/05-the-patients-own-view`: a sign-in with the `patient` role that is nobody yet, an administrator tying it to a record (refused with no reason, CQ-68), the patient reading their own record with purpose `patient-access`, being refused another's, and reading who has looked at theirs.
- **Clinical risk:** none: a document, made-up people.
- **Not done / not verified:** every command block was taken from the page and run in order on a new stack on macOS; no test does this. Not tried on Linux or Windows, in the interface's "My record" page, or for a proxy. The HL7 v2 feed still has no tutorial.

## 2026-12-11 - The interface's path to production follows the checklist again (QI-70, correction)

- **Fixed:** the QI-70 change to the Support line of `governance/production-readiness.md` left the clinician interface's copy behind, and CI failed on `3f5b0d73b` (`tests/unit/path-to-production.test.ts`). The link moved to the evidence column, where the other lines keep theirs, and `src/lib/path-to-production.ts` says the same words and 5%.
- **Clinical risk:** none: a page about readiness.
- **Not done / not verified:** the 5% is my estimate, as the other figures are estimates. I had not run the UI unit tests for a change I took to be documents only; they are now run for any change under `governance/`.

## 2026-12-11 - A patient or proxy link must say how identity was checked (CQ-68)

- **Found** while running the patient's own view by hand for a tutorial: `POST /api/patients/{id}/relationships` accepted `kind: self` with no `reason`, so a sign-in could be tied to a patient's record with no word of how the person was identified.
- **Changed:** a new `self` or `proxy` relationship with no reason, or a blank one, is a 422 and nothing is kept. `care-team` and `active-encounter` are as before, and so is a change to a relationship. The service spec, `openapi.json` (a description only) and the hazard log (H-011: control, evidence, residual; status unchanged) say so.
- **Clinical risk:** yes, in the safe direction: it changes what an administrator must enter before a patient or proxy can read a record. A client that sent no reason is now refused.
- **Not done / not verified:** the new assertions passed at the first run; the acceptance they stop was seen by hand on a running stack (201) and not as a failing test. The reason is free text and nothing checks it. The clinician interface was not changed: its field is not marked required, and it shows the service's English refusal. Relationships recorded earlier are not looked at. The mobile apps do not record relationships. The database suite failed once on the way, in `tests/http_aggregates.rs`, which registered a patient with a fixed birth date and was refused as a possible duplicate of an earlier run's patient; it now uses a birth date no earlier run shares (a separate commit), and the suite then passed (307).

## 2026-12-11 - Two more tutorials: a duplicate and a merge; emergency access (NA-5, part)

- **Added:** `docs/tutorials/03-a-duplicate-and-a-merge` and `docs/tutorials/04-emergency-access`, with `curl` against the stack of tutorial 2: a duplicate registration refused with its reasons, registered with a reason, merged and unmerged by an administrator, read back and verified in the audit trail by an auditor; a record refused for want of a relationship, an emergency declared, the record read, the access reviewed. The tutorials index lists them.
- **Clinical risk:** none: documents, made-up people.
- **Not done / not verified:** every command block was taken from the two pages and run in order on a new stack on macOS, and the answers quoted are the ones it gave; no test does this, so the pages can go stale. Not tried on Linux, on Windows or in the browser. The HL7 v2 feed and the patient's own view have no tutorial yet. That the declarer may not review their own emergency was read, not tried.

## 2026-12-11 - What to do when a release is bad (QI-70)

- **Added:** `operations/release/bad-release.md`: a release with no migration is undone by starting the previous image by digest; one with a migration is fixed forward, because the previous build refuses a newer database (H-074), and the page says what the one setting that overrides this risks. No rollback script: the record is not rolled back. `governance/production-readiness.md` points to it.
- **Clinical risk:** none from a document; it describes H-074's control and changes nothing.
- **Not done / not verified:** never followed on a deployment and not drilled. The commands and endpoint names were read from the source, not run for this page. No on-call or incident route exists.

## 2026-12-11 - A diagram of how the parts fit, in the README (QI-3)

- **Added:** "How the parts fit" in `README.md`: a Mermaid flowchart of the clients, the service's parts, the matcher and the database, solid where built and dashed where planned, taken from `spec/08-architecture.md`.
- **Clinical risk:** none: a document.
- **Not done / not verified:** not looked at as GitHub renders it, and the syntax was not run through Mermaid. It simplifies: the audit trail is drawn after policy, and not every route is audited the same way (see the specification).

## 2026-12-11 - The Gradle wrapper checks what it downloads (CQ-42)

- **Added (Android app):** `distributionSha256Sum` for Gradle 9.9.3 in `gradle/wrapper/gradle-wrapper.properties`; the test gate fails if the line is missing; the app's `AGENTS.md` says how to move it.
- **Clinical risk:** none: the build.
- **Not done / not verified:** verified by hand with an empty Gradle home (downloads, checks, runs) and with a wrong sum in a copy (stops). The sum is from the same host as the download. Whether Dependabot moves it with the URL was not checked. The wrapper jar itself is not checked. Ran: `mobile-kotlin-test`, `mobile-kotlin-build`, docs gates.

## 2026-12-11 - The service builds matcher 0.10.0: differing number sets and a contradicting birth year do not link (CQ-52)

- **Changed (service, clinical):** `electronic-health-record-matcher` 0.9.0 to 0.10.0, for the service and the domain crate. A record with two national health numbers against a record with one of them was an automatic link and is now a non-match; a birth year against a full date in another year, under a shared number, was an automatic link and is never one now. Both hold in either order, in compare, in registration's duplicate check and in a merge, which is refused with the conflict codes. The version's other changes come with it (phones compared with phones and emails with emails; multi-word given names split; placeholder names absent).
- **Added:** a unit test in `src/links.rs` for both cases, both orders, through compare and through a merge's verdict; `spec/patient-identity/index.md` states the rules.
- **Clinical risk:** yes: which pairs are linked, offered or refused changes, towards fewer automatic links. H-001 and H-020 are updated (evidence and residual risk; statuses unchanged). A true duplicate where one record holds a superseded number can no longer be merged: that choice is the Clinical Safety Officer's and is not made.
- **Not done / not verified:** the test failed on 0.9.0 and passes on 0.10.0. Not reviewed by a clinician. How many pairs change decision was not measured; `spec/patient-identity/candidate-recall.md` was not re-measured (its test passes unchanged). A merge of such a pair was not driven through HTTP. The combining-mark slip (CQ-60) is in 0.10.0 too. Ran against PostgreSQL 19 in Podman: all 307 database tests; and `service-fmt`, `service-clippy`, `service-test`.

## 2026-12-11 - A patch release promoted late does not move `major.minor` back (CQ-66)

- **Fixed (release workflow):** the image's tags were worked out when a release run began. Two patch releases of one series running together could then tag in the wrong order, the older one last, and `major.minor` would name the older image. `promote` now waits its turn for its series, fetches every git tag again and works the tags out at that moment (`scripts/release-publish.sh promote`).
- **Added:** `scripts/test_release.sh` promotes a newer patch and then an older one and holds that `major.minor` was given once, to the newer digest; that a bad version copies nothing; and that the workflow keeps the queue, the tag fetch and the one place that tags.
- **Clinical risk:** none: which image a moving tag names. A deployer who pins a version or a digest is not affected.
- **Not done / not verified:** the workflow was not run on GitHub. The registry's own tags are not read; git's tags decide. With three promotions of one series queued, GitHub cancels the one that waited. Ran: `sh scripts/test_release.sh`, shellcheck on the two scripts, docs gates.

## 2026-12-10 - "Now" on a suspicion, tested (HO-6, part)

- **Added (UI tests):** a suspicion raised with "Now" ticked sends the minute of sending, with a site zone (the time typed before is not sent) and with none set (nothing can be typed, the note says why, and nothing is sent until "Now" is ticked); a suspicion corrected with "Now" ticked does the same. The stubs for raising are one helper now.
- **Fixed (UI test):** the text-size test of NA-18, pushed an hour earlier, measured the page twice and failed when a section loaded in between (seen once in a full local run). It measures in one step in the page now; it still fails with the 16 px rule put back, and passed eight times running.
- **Found:** no fault in the application.
- **Clinical risk:** none from the change: tests. H-087 cites the correction test; status unchanged.
- **Not done / not verified:** the tests passed at once and were not seen failing. Still untried: the built UI against the real service with no zone set, and a replay against the real idempotency layer. The UI gates ran against the working tree's uncommitted dependency updates.

## 2026-12-10 - The page's text size is the browser's (NA-18)

- **Fixed (UI):** `src/app.css` set `body` to 16 px, so a reader who had set a larger default text size in the browser got 16 px all the same (EN 301 549 clause 11.7, WCAG 1.4.4 in spirit). It is `1rem` now; at the default setting nothing changes.
- **Added:** a browser test on the chart, in both themes: no stylesheet fixes the page's size in pixels; with the root size doubled every text doubles, the banner is not cut and the page does not scroll sideways; in forced colours and with more contrast asked for every banner text differs from what is behind it, and axe passes.
- **Corrected:** `spec/adoption/en-301-549.md`, written earlier the same day, said reflow at 320 pixels was not tested. It is, wherever `patients.spec.ts` runs axe (XP-2).
- **Clinical risk:** a reader with a larger text size set now sees larger text, and so a taller patient banner; H-070 records it (evidence and residual risk; status unchanged).
- **Not done / not verified:** the test failed first on the 16 px rule and passed after; its forced-colours and contrast parts passed at once and were not seen failing. The browser's own text-size setting is not driven. Only the chart is covered. The banner's share of the screen at a larger size was not measured. The UI gates ran against the working tree's uncommitted dependency updates, which are not part of this commit.

## 2026-12-10 - EN 301 549 beside WCAG (NA-6)

- **Added:** `spec/adoption/en-301-549.md`: the clauses of EN 301 549 that apply to the web UI and to the mobile apps, read from ETSI's copies of V3.2.1 and V4.1.1, each with the test that covers it or "none". Tasks NA-18 (the platform preferences, tested) and NA-19 (a list of the accessibility features).
- **Found:** beside WCAG, nothing covers the list of accessibility features (12.1.1), the documentation's own accessibility (12.1.2) or the preferences other than light and dark (11.7); the mobile apps have almost no accessibility test.
- **Clinical risk:** none: a document. It states no conformance.
- **Not done / not verified:** reviewed by no accessibility specialist. Annex C, clause 4 and V4.1.1's Annex ZA were not read row by row; which version the Official Journal cites was not checked. No test was run for this page; the evidence is the tests named, as read. Ran: docs gates.

## 2026-12-10 - How a deployer hears of a security fix (NA-17, part)

- **Added:** `SECURITY.md` section 5 says that nobody is told directly, and how to be told: watch the repository's releases, or read its release feed, and where advisories are listed.
- **Clinical risk:** none: words.
- **Not done / not verified:** no advisory has been published, so the route is untried; the drill is left to the maintainer. The feed's address was not fetched. Whether GitHub's "Security alerts" watch option delivers a repository's advisories was not checked, and the page says so. Ran: docs gates.

## 2026-12-10 - Correction: the release does list the UI's packages (NA-16)

- **Corrected:** `spec/adoption/nis2-supplier-answers.md`, `spec/adoption/cyber-resilience-act.md` and task NA-16, written earlier the same day, said the release had no SBOM for the UI. It has one (`pnpm sbom`, checked against `pnpm-lock.yaml` in the `sbom` job). What is missing is an SBOM of the container image's layers; NA-16 now says only that.
- **Added:** `scripts/test_release.sh` fails if the release stops listing the Rust crates or the UI, stops checking either against its lock file, or stops attaching the files (six checks).
- **Clinical risk:** none.
- **Not done / not verified:** no image SBOM. The release workflow was not run; the checks read its text. Ran: `sh scripts/test_release.sh`, docs gates.

## 2026-12-10 - Migration 54 is run on an outbox that holds events (HO-5)

- **Added (service test):** `outbox_store::an_upgrade_with_events_owed_delivers_them_once_and_sends_no_delivered_event_again`. A scratch database is migrated to just before migration 54, given one event still owed and one already delivered, then upgraded. The owed event is delivered once and audited, nothing more is owed, and the delivered event is neither claimed nor sent again. Until now the migration had only run on empty outboxes.
- **Found:** no fault.
- **Clinical risk:** none: a test.
- **Not done / not verified:** the test was not seen failing. The delivered event's attempts were written by hand in the old relay's form. Events claimed, failed or held at the moment of the upgrade are not covered. Ran against PostgreSQL 19 in Podman: the seventeen outbox tests, `service-fmt`, `service-clippy`.

## 2026-12-10 - The as-at tests ask the database what time it is (HO-3)

- **Fixed (service tests):** `tests/entries_store.rs` read the test host's clock seven times and compared it with times the database had stamped. Where the two clocks differ (the Podman VM after sleep) a time read on the host fell before a write it was meant to follow, and two tests failed. They now ask the database (`db_now`).
- **Recorded:** `spec/as-at/index.md` and H-068 (residual risk) say that a version is stamped by the database's clock while a time asked is judged by the service's, and what that does near the present. The service is unchanged.
- **Clinical risk:** none from the change (tests and words). The limit it records is H-068's; status unchanged.
- **Not done / not verified:** the failure was not reproduced that night, since the two clocks agreed to within what could be measured; the nine tests pass against PostgreSQL 19 in Podman (five runs), and a native PostgreSQL was not run. Nothing measures the difference between the two clocks in a deployment.

## 2026-12-10 - A supplier's answers for a hospital under NIS2 (NA-8)

- **Added:** `spec/adoption/nis2-supplier-answers.md`: Article 21, Article 23(1) to (4) and Annex I sector 5 of Directive (EU) 2022/2555, read from the Official Journal text, and twenty questions a hospital's assessor would ask of this project, each answered with a file or "not offered". Tasks NA-16 (an SBOM for the UI and the images) and NA-17 (how a deployer hears of a fix).
- **Found:** taken as a supplier the project fails on one maintainer, no support period and no notice within a time; a hospital needs a direct supplier or its own team to take those on.
- **Clinical risk:** none: a document.
- **Not done / not verified:** not legal advice; reviewed by no lawyer and no assessor. ENISA's procurement guidelines and every national transposition were not read, so the questions are this project's reading of Article 21. Each answer was taken from the documents named, not re-tested. Ran: docs gates.

## 2026-12-10 - Eight pure unit suites run without a browser environment (LC-21)

- **Changed (UI tests):** `data-age`, `next-link`, `axe-route-coverage`, `translation-register`, `no-api-error-text`, `links-use-localize-path`, `theme-contrast` and `locales` start with `// @vitest-environment node`: they read files or call pure functions and need no DOM.
- **Checked:** 710 tests pass and 2 are skipped, before and after; `scripts/gates/ui-unit.sh --coverage` passes.
- **Clinical risk:** none.
- **Not done / not verified:** the saving was seen in one run each (6.5 s to 5.7 s), not measured; coverage was not compared line by line.

## 2026-12-10 - A handoff commit no longer compiles every project in CI (LC-20)

- **Changed (CI):** `scripts/ci-changes.sh` names a project's `CHANGELOG.md`, the generators (`scripts/generate-*.sh`, `.py`) and the docs gates (`scripts/gates/docs-*`) as inputs of the docs job only. They fell to the project directories or the catch-all, so a commit of a changelog and `generate-status.sh` ran every compile and container job.
- **Tests:** four cases in `scripts/test_ci_changes.sh`, the five files of `31ea7cf04` among them; a gate that is not a docs gate still runs everything.
- **Clinical risk:** none.
- **Not done / not verified:** not yet seen on a real push; the pre-push hook still maps files by directory (LC-5).

## 2026-12-10 - The Cyber Resilience Act's Annex I, for a manufacturer who builds on this (NA-15)

- **Added:** to `spec/adoption/cyber-resilience-act.md`, Annex I (both parts) and Article 13 read from the Official Journal text and set against the software: a row per requirement, what the software brings and what stays the manufacturer's.
- **Found:** no update mechanism, no security-only releases or backports, no published advisory and no support period (a manufacturer owes five years); and two places where a health record and the regulation's wording pull apart: the audit trail has no opt-out, and the record has no delete.
- **Clinical risk:** none: a document.
- **Not done / not verified:** not legal advice, reviewed by no lawyer. Each "brings" cell was taken from `SECURITY.md` and the security policy as they stand, not re-tested. Article 14 and the conformity assessment chapters are still unread. Ran: docs gates.

## 2026-12-10 - "Now" sent again after a lost answer is the same moment (HO-6, part)

- **Fixed (UI):** asking now, a decision-ability judgement and a disclosure are sent with an idempotency key, and "Now" was worked out again at every click. If the answer to the first send was lost and the form was sent again in a later minute, it carried a different time under the same key: the service refuses that, the form showed a general error, and the first might already be stored. Each "Now" field now keeps the minute it was first sent at until the service gives a success or a refusal (`SentNow`).
- **Tests:** two browser tests (asking now; decision ability, which also had no test that ticks "Now"), the first seen to fail before the change; two unit tests.
- **Clinical risk:** yes: the time recorded for these three entries. H-087 updated: control, evidence, residual risk. Status unchanged.
- **Not done / not verified:** HO-6 stays open: no browser test ticks "Now" on a suspicion; the UI was not run against the real service with no site zone; the replay was tested against a stubbed API, not the real idempotency layer; a form changed in another field after a lost answer is still refused with a general error. The UI gates ran against the working tree's uncommitted dependency updates, which are not in this commit. No clinician reviewed it.

## 2026-12-10 - The mobile banners show every national health number (CQ-65)

- **Fixed (iOS, Android):** `BannerText` in both apps showed the first national health number only; the web UI has shown every different one since CQ-47. Both now show each different number, in record order, a number written twice counted once, in `3 3 4` groups, separated by ", " (`NationalNumber.digits`, `.all`, `.text`); other identifiers stay on their own line.
- **Added:** `spec/mobile-apps/fixtures/national-numbers.json`, nine cases run by the web UI's unit tests, the iOS app's and the Android app's, so the three banners are held to one answer; `scripts/ci-changes.sh` runs all three when the fixture changes.
- **Clinical risk:** yes, in what a banner shows; no app reaches a record yet. H-061 and H-085 updated: control, evidence, residual risk. Statuses unchanged.
- **Not done / not verified:** the mobile tests were written with the code and not seen to fail first; no device or simulator was looked at; a byte-order mark inside a number is dropped by the web UI and not by the apps. Ran: the UI unit tests, `swift test`, the Android core and screen tests, the docs gates.

## 2026-12-10 - A background look no longer empties an open form (CQ-67)

- **Fixed (UI):** the patient page handed each section `patientId={stored.id}`, and a background look replaces `stored` whole. Every section's effect that reads `patientId` then ran again though the patient was the same: an open form in the needs, death, referral or amendment section was emptied or closed, and the lists were read again. On "my record" the list of records is replaced at every look, so an open needs form was emptied every minute, and the amendment requests and disclosures were read again every minute. The patient page now hands one derived id; the three sections "my record" uses compare the id themselves.
- **Tests:** two browser tests (the patient page at the same version and at a newer one; "my record"), seen to fail before the change: the typed reason was gone, and the lists were read twice.
- **Clinical risk:** yes: something typed could vanish without a word. H-016 updated: control, evidence, residual risk. Status unchanged.
- **Not done / not verified:** only the needs form was crossed in a browser; whether the extra reads before this were written to a patient's access log was not looked into; the banner's four feeds are still read at every look, on purpose. The UI gates ran against the working tree's uncommitted dependency updates, which are not in this commit. No clinician reviewed it.

## 2026-12-10 - A form's time keeps its moment when the site's zone changes under it (CQ-61)

- **Fixed (UI):** in the vital signs section one effect did three jobs, and ran whenever a background look changed the site's zone or replaced the record on the page: it put the present minute into the time of a correction that was open, which would then have been saved as the reading's time. Now only another patient starts the form again; a change of emergency access reads the list again; a zone change converts the form's time. In every other typed time (`SiteTimeInput.svelte`: asking now, decision ability, a withdrawal heard, disclosures, a point of suspicion) the wall time typed under one zone was read in the new one, so 10:30 UTC became 10:30 New York. The moment meant is now kept and shown on the new clock (`rezoneTimeInput`); what named no single moment is emptied and asked for again.
- **Tests:** two browser tests (a correction with seconds across UTC to New York, then a look that changes only a photo version; a typed "asking now" time), seen to fail before the change, and seven unit tests.
- **Clinical risk:** yes: the time a clinician sees in an open form, and the time sent. H-034 and H-087 updated: control, evidence, residual risk. Statuses unchanged.
- **Found, not fixed:** the same re-run reaches every section that reads `patientId` in an effect; four of them empty or close an open form there (CQ-67).
- **Not done / not verified:** corrections saved before this with a time changed by the defect are not searched for; the suspicion amendment and the other three forms were not crossed in a browser (they share the component); the box changes its digits when the zone does and only the label says why. The UI gates ran against the working tree's uncommitted dependency updates, which are not in this commit. No clinician reviewed it.

## 2026-12-10 - A record merged away while being typed into says so (CQ-62)

- **Fixed (UI):** on the patient page, a background look that found a newer identity version while the form held unsaved typing kept the newer record aside for the banner only. If that version came with a merge, the page went on offering the old record's edit, photo and clinical forms and showed no link to the surviving record. The look now copies what a read adds (merge state, photo state, the site's zone) whatever the version, so the page says the record was merged, links to the survivor and removes the write controls.
- **Tests:** a browser test (typing at version 2, version 3 arrives merged away), seen to fail before the change.
- **Clinical risk:** yes, this changes what a clinician sees and can do on a merged record. H-016 and H-020 updated: control, evidence, residual risk. Statuses unchanged.
- **Not done / not verified:** the unsaved typing goes out of sight with the form and is not carried to the surviving record; until the next look (about a minute) the old record still shows its forms, and the service refusing the write is the guard. The UI gates ran against the working tree's uncommitted dependency updates, which are not in this commit. No clinician reviewed it.

## 2026-12-10 - An open chart's banner age moves on at midnight (CQ-63)

- **Fixed (UI):** `PatientBanner.svelte` took the date once, when it was mounted, so a chart left open over the site's midnight showed yesterday's age: a year out on a birthday, a month out for an infant. The patient page and "my record" now hand the banner their own clock (every 15 seconds, and at each read); elsewhere the banner keeps time itself.
- **Tests:** a browser test crosses the site's midnight (Auckland) for an adult and an infant with no reload; two unit tests. The browser test and one unit test were seen to fail before the change.
- **Clinical risk:** yes, this changes what a clinician sees (the age). H-016 updated: control, evidence, residual risk. Status unchanged.
- **Not done / not verified:** the age can be up to 15 seconds late, and later in a tab the browser has put to sleep; it uses the device's clock; "my record" and the summary and access pages were not crossed over midnight in a browser. The UI gates ran against the working tree's uncommitted dependency updates, which are not in this commit. No clinician reviewed it.

## 2026-12-10 - Where the project stands under the Cyber Resilience Act (NA-9)

- **Added:** `spec/adoption/cyber-resilience-act.md`, a dated statement from the Official Journal text of Regulation (EU) 2024/2847 (Articles 2, 3, 24, 25, 64(10) and 71, recitals 15 to 20): scope, the medical device exclusion, what makes open-source supply commercial, the steward's duties, the dates, who the regulation does reach, and what the project offers a downstream manufacturer. Task NA-15, open question OQ-NA6. The security page, the adoption page and the compliance chapter point to it.
- **Reading:** on the repository's facts the project is neither a manufacturer nor an open-source software steward; that changes if custom licence terms or support are sold, or a legal entity is formed. The text settles the date the search results disagreed on: a steward's duties apply from 2027-12-11.
- **Clinical risk:** none: a document.
- **Not done / not verified:** not legal advice and reviewed by no lawyer. Annex I, Articles 13 and 14 in detail, the conformity assessment chapters and the Commission's guidance were not read; software offered as a service was not settled. Ran: docs gates.

## 2026-12-10 - The European Health Data Space, read for what it asks of a record system (NA-7)

- **Added:** `spec/adoption/european-health-data-space.md`: Regulation (EU) 2025/327 read from the Official Journal text (Article 2, Article 14, Chapter III, Annex II, Article 105): what an EHR system is, the two required components, the dates, who may be the manufacturer, the manufacturer's duties, and a row per Annex II requirement against this repository. Tasks NA-12 to NA-14; open questions OQ-NA4 and OQ-NA5. The adoption page, the compliance chapter and plan.md §44 point to it.
- **Found:** no interface in the European exchange format; the access log holds who and when, and lacks the origin of the data, the regulation's categories and a provider identifier; none of the manufacturer's documents exist. Nothing was built.
- **Clinical risk:** none: a document.
- **Not done / not verified:** a reading by an AI coding assistant, not legal advice, reviewed by no lawyer. Chapters II, IV and V, Annexes I, III and IV in detail, and every implementing act were not read; whether the common specifications are adopted was not checked. Ran: docs gates.

## 2026-12-10 - Decided: a deployer in the European Union is expected (OQ-NA1)

- **Changed:** the open question is answered by the maintainer, so the tasks on the European Health Data Space, the Cyber Resilience Act, NIS2 and EN 301 549 (NA-7, NA-9, NA-8, NA-6) are next, in that order; the plan, the tasks, the compliance chapter and the adoption page say so.
- **Clinical risk:** none: a decision about the order of work.
- **Not done / not verified:** none of the four is started; each begins with reading the text, which has not been read.

## 2026-12-10 - The public site's tutorial shows the decision the matcher gives (NA-4)

- **Fixed:** in the site repository (`electronic-health-records.github.io`, commit `d98f57e`), the tutorial in all 52 locales showed `auto_link` for two records with a typing error and no shared identifier; it now shows `review` with the reason, and step 4 says the decision stays `review` with one more reason. Here: `tasks.md` and `spec/newcomers.md` say so.
- **Clinical risk:** none: a public tutorial on made-up data.
- **Not done / not verified:** the translations are machine-written and no speaker reviewed them; only the English page was read live; the site does not yet link to tutorial 2, and no check holds its tutorial to the matcher. Ran: the site's build and check (1199 pages); its Pages deploy succeeded.

## 2026-12-10 - Research: what a buyer asks before adoption (NA-6 to NA-11)

- **Added:** `plan.md` §44 (the newcomer's path as walked, and what a hospital or government buyer asks that the repository did not answer); `spec/adoption/index.md`, one page for a buyer: where to start by reader, each question with where its answer is and its state, by jurisdiction, and what a deployer must bring; tasks NA-6 to NA-11; open questions OQ-NA1 to OQ-NA3; references. The compliance chapter says the European Union's side is not written.
- **Clinical risk:** none: documents only.
- **Not done / not verified:** no regulation, directive, standard or form was read, only six web searches' summaries of them, mostly secondary sources; the dates are as those gave them, and the Cyber Resilience Act's date for open-source stewards is in conflict between them. No buyer, safety officer or assessor reviewed the adoption page. Nothing was built. Ran: docs gates (links, ids, status, llms).

## 2026-12-10 - One command to try the record, two tutorials, and a sandbox that loads with sign-in on (NA-1, NA-2)

- **Fixed:** the sandbox loader (`scripts/sandbox/load.mjs`) with sign-in on. It was refused at the first observation (403), because a clinician writes to a record only when on the patient's care team and nothing placed them there; it had only been run with sign-in off. Given a token, it now places the token's holder on each new patient's care team with a clinical administrator's token (`EHR_SANDBOX_ADMIN_BEARER`) before any clinical write, and says which token is needed when refused. No check in the service changed.
- **Added:** `scripts/try-it.sh up|status|down`: PostgreSQL 19 and Keycloak under Podman, the API on the host with sign-in enforced, two development users, the 24 synthetic patients, and the clinician UI, on `127.0.0.1` only, with passwords made up per run in `.try-it/` (ignored by git). `compose.dev.yaml` publishes the stack's PostgreSQL on loopback for a host-run API; the Keycloak guide had left the database address as `…`, with no published port to use.
- **Added:** `docs/tutorials/`: 1, match two records (its example files are held to the page by the matcher's `tests/main/tutorial.rs`); 2, run the record on your machine. The README, the FAQ, the sandbox and Keycloak pages point to them. `spec/newcomers.md` holds the rules and what was found broken. Task prefix `NA`.
- **Clinical risk:** none: development tooling and documents, synthetic data. The loader gives a development clinician a care-team relationship to made-up patients, through the API's own rules.
- **Not done / not verified:** the full run is not in CI (NA-3) and was done by hand, twice from nothing, on macOS with Podman 5 and a warm build; not tried on Linux or Windows. The public site's tutorial still shows a decision the matcher no longer gives (NA-4). The UI in the run was built from the working tree's uncommitted dependency updates. Ran: the loader's tests, `scripts/test_try_it.sh`, the matcher's gates, the ci-changes test, docs gates; the Keycloak browser test against the stack (7 passed, 17 skipped as configured).

## 2026-12-10 - A birth year and month is read at month precision (CQ-64)

- **Fixed:** the banner's `ageOn` (`src/lib/patient.ts`) took any `YYYY-MM` as a year: `2026-13` and a month of this year still to come both read "about 0 years". A month outside 1 to 12, and a month after the site's current month, now give no age (the banner says the birth date is not recorded as readable), as a full date in the future already did. Reproduced first by a failing unit test.
- **Clinical risk:** H-016 (the patient banner misleads): the control and its test are added. What a clinician sees changes only for a stored birth date the service should not hold.
- **Not done / not verified:** the mobile apps' banners were not looked at for the same rule; the service's own validation of partial dates was not changed; no browser test, a unit test only. Ran: UI lint, check, check-tests and unit tests, against the working tree's uncommitted dependency updates, not the committed lock file.

## 2026-12-10 - A name that is only a combining mark is no name (CQ-60)

- **Fixed:** the matcher's `fold_name` tested for a letter before it tested for a combining mark, and some marks are both (Devanagari vowel sign AA, `U+093E`). A given name holding only such a mark passed the name guard, so two records sharing a national health number could be `AutoLink` with no real given name. The mark test now comes first; such a pair is `Review` with the given name unavailable, in both orders. Reproduced first by two failing tests (`tests/main/marks.rs`).
- **Clinical risk:** H-001 (two people linked as one): the control and its test are added, and the residual says the published crates still carry the slip.
- **Not done / not verified:** the matcher is not released with this (0.10.0 is the latest on crates.io), and the service still builds 0.9.0 (CQ-52), so the running service is unchanged. No clinician or speaker of an Indic language reviewed it. Ran: the matcher's fmt, clippy, tests and docs.

## 2026-12-10 - An anonymous aggregates-only role, with its screen (AR-1)

- **Added:** the role `aggregate-reporter`, for whole-application auditing, reporting, government compliance and a jurisdiction's legal requirements. It reads one new resource, `Aggregates`, under one new purpose, `reporting`, and nothing else; no other role reads `Aggregates` or claims `reporting`. `GET /api/aggregates` answers six whole-service counts (patients on record, registered in 12 months, audited and refused requests in 30 days, emergency access grants and disclosures outside in 12 months), never broken down by anything about a person. `electronic-health-record-domain/src/aggregates.rs` shows zero as zero, suppresses 1 to 10 (`null` with a reason, never zero) and rounds the rest to the nearest 5. Each look is audited with the measures' names and no patient. The UI has an `/aggregates` screen (a link in the main navigation) that declares the `reporting` purpose itself, shows a suppressed count as not shown, and states the rule; its words are machine-written in all 22 tables and unreviewed. `openapi.json`, the route table, the label census and the access table follow. Spec: `spec/access-control/aggregate-reporting.md`; open question OQ-AR1.
- **Clinical risk:** H-093 (an aggregate that identifies a person, or the role reaching more than aggregates), added open with the author's proposed scores.
- **Not done / not verified:** the threshold and rounding are fixed in code and unreviewed by a privacy officer or any jurisdiction's rule (OQ-AR1); no breakdowns, chosen periods, exports or scheduled returns; differencing across measures is limited only by rounding; the navigation link shows to every role, as the other links do, and a role without access is told so on the page; the UI tests ran against the working tree's uncommitted dependency updates (Svelte 5.60.2 and others), not the committed lock file. Ran: service fmt, clippy, unit and census tests, the new database test on a fresh Postgres 19; domain tests (access table blessed); UI lint, check, unit tests and every browser test (330 passed).

## 2026-12-10 - The release workflow installs QEMU on Ubuntu 26.04

- **Fixed:** the first run of the release workflow (tag `v0.2.0`, run 48544006487) stopped in the image job: `ubuntu-latest` is now Ubuntu 26.04, where `qemu-user-static` is a virtual package with no installation candidate. The step installs `qemu-user-binfmt` (static emulators, registered with the fix-binary flag), falling back to `qemu-user-static` on older images. Every other job of that run passed (tag and versions, cargo deny, SBOMs, the conformance report, the tests); nothing was published, no image tagged, no release made.
- **Clinical risk:** none: release tooling.
- **Not done / not verified:** the fixed step has not yet run on GitHub; the arm64 build under the new emulators is untried. Ran: the release script test and a YAML parse.

## 2026-12-10 - The UI is version 0.2.0, with the service (HD-8)

- **Changed:** the UI's `package.json` version 0.1.0 to 0.2.0: the release workflow requires the tag to equal both the service crate's and the UI's version, as they are released together. The status page follows.
- **Clinical risk:** none: a version number.
- **Not done / not verified:** the mobile apps keep their own versions. Ran: docs status, links, the release script test. (Dependabot #23)

- **Changed:** the UI's `svelte-check` 4.7.8 to 4.7.9, alone: the lock file changes only that package.
- **Clinical risk:** none: a development tool.
- **Not done / not verified:** the other UI updates waiting uncommitted in the working tree (Svelte 5.60.2, SvelteKit 3.5.0, Vite 8.4.1 and others) are not taken here. Ran: UI lint, check, check-tests, unit tests and every browser test (326 passed).

## 2026-12-10 - Release: service 0.2.0 and domain 0.3.0

- **Changed:** `electronic-health-record` 0.1.0 to 0.2.0 and `electronic-health-record-domain` 0.2.0 to 0.3.0, for everything since the first publication on 2026-12-07 (the service's `CHANGELOG.md` lists it). `openapi.json`'s `info.version` follows; `AGENTS.md`, the status page and the risk management plan name the new version. The matcher stays at 0.10.0: only its documentation and build changed since, and the service still builds matcher 0.9.0 (CQ-52).
- **Clinical risk:** none from the version numbers. What the release holds carries the hazards named in each entry below (H-059, H-089 to H-092, H-042).
- **Not done / not verified:** no git tag or GitHub release (CQ-57: the release workflow has never run on GitHub); nothing is deployed. Ran before the bump: `ci-local.sh --fast` (every gate passed), the whole database suite on a fresh Postgres 19 (305 passed), `rust-msrv` (1.98 and 1.99). names its repository, home page and documentation (HO-8)

- **Added:** `repository`, `homepage` and `documentation` (`https://docs.rs/<crate>`) in the service, domain and matcher manifests; the service and matcher READMEs' one relative link (`spec/index.md`) is now a full GitHub URL, since crates.io cannot follow a relative one. `tests/crate_pages.rs` (in the service's test program) fails when a manifest lacks one of the three or a README has a link that is not a full URL, and checks that it sees a planted relative link.
- **Clinical risk:** none: package metadata.
- **Not done / not verified:** the crate pages are not yet republished; the matcher's take effect at its next release; the home page `https://electronic-health-records.github.io` was not fetched. Ran: service fmt, clippy, the new tests, links. the service to a PostgreSQL that allows only the hybrid key exchange (HO-4, PQ-11)

- **Added:** the gate `service-pq-tls-db` (`scripts/gates/service-pq-tls-db.sh`), run by `ci-local.sh --full` when Podman answers and by CI's `api-db` job. It starts a throwaway `postgres:19-alpine` with throwaway certificates, TLS 1.3 only, `ssl_groups = 'X25519MLKEM768'` and a `pg_hba.conf` that rejects TCP without TLS; checks that `openssl s_client` offering only `X25519` is refused in the handshake; and runs `electronic-health-record db migrate` over `sslmode=verify-full`. The 57 migrations applied show the service offered the hybrid. The post-quantum project page and `spec/local-ci.md` say so. This replaces the check made once by hand on 2026-12-06.
- **Clinical risk:** none: a test of the database connection.
- **Not done / not verified:** no deployment measured (it passed on GitHub's runner in run 48524717144, after this entry was written); the outbound and database connections are still not counted as hybrid or classical (PQ-5). Ran locally: the gate passed (OpenSSL 4.1.1, Podman), and a copy with `ssl_groups` widened to `X25519MLKEM768:X25519` failed it., sha2 0.11.3 and hl7-2-xml-lite-helper 0.2.3 (Dependabot #25)

- **Changed:** the service's lock file takes Dependabot pull request #25: `rustls` 0.23.48 (always prefers the post-quantum key exchange, and deprecates its `ring` provider), `sha2` 0.11.3 and `hl7-2-xml-lite-helper` 0.2.3. The MLLP feed test's TLS client used `rustls::crypto::ring::default_provider()`, now deprecated, which failed clippy on the pull request; it uses `aws_lc_rs`, as the service does.
- **Clinical risk:** none: dependencies and a test client.
- **Not done / not verified:** `ring` is still in the build through `jsonwebtoken` 9 (`authentication-verifier`, `axum-keycloak-auth`) and `rustls`'s `ring` feature enabled by a dependency (HO-7). Ran: service fmt, clippy, clippy arithmetic, checked arithmetic, unit tests, docs, and the 21 `mllp_feed` database tests on a fresh Postgres 19. no longer hangs on an HL7 connection the listener closed (HO-1)

- **Fixed:** the scheduled run of 2026-12-09 stopped with Node's status 13 ("unsettled top-level await") after `record-allergy` at 32 workers. The HL7 connections opened while seeding sat idle through the REST scenarios, longer than the listener's 60-second idle limit, so it closed them; the next `hl7-register` wrote to a closed socket, which raises no event, and its send waited for ever. `scripts/hl7/send.mjs` now marks a connection closed and refuses a send on it at once (and fails a send whose write errs); `scripts/load/scenarios.mjs` drops closed connections from the pool. A new test in `scripts/hl7/test_send.mjs` has a listener close an idle connection; it hangs on the old code and passes on the new. `spec/performance-testing.md` says so.
- **Clinical risk:** none: test tooling only.
- **Not done / not verified:** the standard profile was not run locally (about 25 minutes); HO-1 stays open until a scheduled run passes. Ran: `node --test` on the HL7 sender and the load harness. are archived after a year unless set otherwise (OQ-OS7)

- **Changed:** `EHR_AUDIT_ARCHIVE_AFTER_MONTHS` unset or blank now means 12 months (it meant never archive), as the maintainer decided: configurable, default one year. `never` keeps every row in `audit_events`; 1 to 1200 sets the months; anything else still stops the start. Archiving moves whole old partitions to `audit_archive` and deletes nothing: the patient access log and the audit search still list moved rows through `audit_events_all` (H-042). `compose.yaml` passes the setting through, blank. The unit test covers the default, blank, `never`, a number and nonsense.
- **Clinical risk:** H-042 (an archived row missed by a reader that does not use the all-rows view): a deployment that left the setting unset now archives after a year, so that reader matters by default. Its evidence says so.
- **Not done / not verified:** a deployment upgraded with more than a year of audit rows archives them at the next maintenance run (every six hours) with no warning beyond the log; nothing asks the controller or the Clinical Safety Officer to confirm the period; who may read the archive is unchanged (the auditor, through `audit_events_all`). Ran: service fmt, clippy, unit tests and the whole database suite on a fresh Postgres 19.

## 2026-12-09 - Four open questions decided: OQ-1, OQ-2, OQ-PR1, OQ-OS7

- **Decided** by the maintainer: **OQ-1** keep the licence choice; **OQ-2** the Clinical Safety Officer is site configurable (each deploying site names its own and gives them the `clinical-safety-officer` role; the project names none); **OQ-PR1** yes to `ETag` and `If-Match` on REST, beside `expected_version` (PR-6 builds it); **OQ-OS7** audit archiving is configurable with a default of one year. Recorded in `spec/16-open-questions.md`, `plan.md`, `tasks.md` and the risk management plan.
- **Clinical risk:** none from this entry: no behaviour changes here. The OQ-OS7 default is a separate change.
- **Not done / not verified:** PR-6 is not built; the OQ-OS7 default is not yet in the code (next change); nothing checks that a site has named a Clinical Safety Officer before going live.

## 2026-12-09 - Large exports are queued, encrypted, expire and are logged (OF-4)

- **Added:** export jobs (`exports.rs`, migration 57: `export_jobs`, `export_files`), decided by the maintainer: "large exports should be queued, encrypted, expire, and be logged" (OQ-OF2 closed with its recommendation for the key and the lifetime). The first kind is the audit trail: `POST /api/audit/exports` takes the synchronous export's criteria and `format`, answers 202 with the job, and the service's worker writes it within seconds, up to 200,000 rows, cut short with `next_before` past that. Each file is sealed with AES-256-GCM under a key derived (HKDF-SHA256) from `EHR_EXPORT_KEY` or `EHR_EXPORT_KEY_FILE` (32+ bytes of hex, held outside the database) and the job's id; `GET /api/audit/exports/{id}` says where it stands and gives the SHA-256 of the file; `GET …/{id}/file` serves it decrypted with `no-store` (409 before it is ready, 410 once failed or expired). Only the auditor who asked sees the job. It expires `EHR_EXPORT_HOURS` after the request (1 to 168; 24): the file is deleted, the job row kept, and a trigger refuses deleting a job. Every step is an audit row on `ExportJob/{id}`: the request (one transaction with the job; criteria names only), the file written or the job failed, every fetch (before the file leaves), and the expiry. With no key the request answers 404 (not offered); a bad key or lifetime stops the start. `aws-lc-rs`, already in the build as the TLS provider, is now a direct dependency. `compose.yaml` passes the three settings through, blank. The personal-data inventory classifies the new columns (`transient`).
- **Clinical risk:** none to what a clinician sees: the export holds the audit trail, which names patients by id. The exported trail itself is a privacy matter, kept by the role, the key, the expiry and the audit rows.
- **Not done / not verified:** no screen; no other kind yet (Bulk Data `$export`, IO-4, is to use it); no key rotation, so a file sealed under a key that is changed cannot be opened until it expires; a job holds the whole file in memory, hence the 200,000-row limit; a job interrupted mid-run is not retried and expires; the worker runs in every instance, which `FOR UPDATE SKIP LOCKED` makes safe but was not tested with two; the 404 when no key is set was chosen over 503 because no route answers 5xx to a request it never meant to serve (the purpose sweep's guard). Ran: service fmt, clippy, checked arithmetic, docs, unit tests and the whole database suite on a fresh Postgres 19 (`http_exports`: queued, sealed at rest, fetched by the asker alone with the digest it names, expired, each step audited).

## 2026-12-09 - The load harness's synthetic patients are no longer refused as duplicates (HO-1)

- **Fixed:** the nightly load smoke stopped while seeding: since the duplicate check looks up a birth date with day and month swapped (AG-12), synthetic patient 3 (1920-01-04) found patient 84 (1920-04-01), and their shared `Load<stamp>` names scored above the review threshold, so registration answered 409. Synthetic birth days are now 13 to 28 (`scripts/load/scenarios.mjs`), so no date has a swap, and each is distinct for up to 19,200 patients. The harness test checks both across all 19,200. `spec/performance-testing.md` says why.
- **Clinical risk:** none: test data only.
- **Not done / not verified:** a scheduled CI run has not run it yet, so HO-1 stays open; the names were not changed to syllables as the task's plan suggested, since with no swap they are not compared; `hl7-update` failed once in 1,616 in the local run, within its budget, and was not looked into. Ran: the load harness tests and the load smoke gate against a scratch Postgres 19 (passed).

## 2026-12-09 - One implant read by its id in FHIR R4 and R5 (OM-8)

- **Added:** `GET /fhir/R4/Device/{id}` and `GET /fhir/R5/Device/{id}`. The record the implant is on is looked up by its id (`implants_store::patient_of`), then the implants list's service function decides and audits, so the gate, care relationship, purpose of use and consent are the search's, and the read is audited as a read of the patient's list. An id on no record, not an id, or not on the list the caller is given is 404; a refused caller is told nothing of the device; a database failure is 503. R4 names the patient; R5 is the `Device` alone, written directly, its link being the `DeviceAssociation`. Both capability statements list the read. Route table, label census and audit coverage rows; `openapi.json` regenerated. A database test reads one in each release, 404s an unknown id and a non-id, and counts one audited read for each; the role test has a clinician read it and reception refused, without a word of the device.
- **Clinical risk:** H-092: who reads a device by its id. The same decision as the list.
- **Not done / not verified:** the audit row is the list's, counting every implant on the record, not the one read; an implant on a record since merged into another is read through the record it was made on, which was not tested; the HL7 validator was not run on a single read (the same resource is validated inside the bundles). Ran: service fmt, clippy, docs, unit tests, the HL7 validator gate and the whole database suite on a fresh throwaway Postgres 19.

## 2026-12-09 - My record's introduction speaks of both when a reader holds their own record and a proxy one

- **Changed:** on `/my-record`, a reader with their own record and one held as a proxy reads "The details held about you, and about the people whose records you hold as a proxy. To correct them, ask the practice that holds each record." instead of "The details held about you". One string in all 22 tables, machine-written and unreviewed. The browser test with both records checks it.
- **Clinical risk:** H-090: a proxy misreading another person's record as their own.
- **Not done / not verified:** nothing else on the page was changed. Ran: UI lint, check, unit tests and every browser test.

## 2026-12-09 - My record no longer tells a proxy that the record is theirs

- **Changed:** on `/my-record`, a reader who holds only proxy records reads "The details held about the people whose records you hold as a proxy. To correct them, ask their practice." instead of "The details held about you"; and on a record held as a proxy the correction section, which the API refuses a proxy, says "Asking for a correction is not available for a record you hold as a proxy. This does not mean the record is correct." instead of "…This does not mean your record is correct." (`PatientAmendments.svelte` takes `proxy`). Two strings in all 22 tables, machine-written and unreviewed. The proxy browser test checks both and that the "you" wording is absent.
- **Clinical risk:** H-090: a proxy misreading another person's record as their own.
- **Not done / not verified:** a reader with their own record and a proxy record still reads the "about you" introduction above both; the "Check your connection" and request-list messages speak to the reader, which is right for either. Ran: UI lint, check, unit tests and every browser test.

## 2026-12-09 - A proxy's view of what was shared speaks of the person, not "you" (OM-4)

- **Changed:** on `/my-record`, the "Shared outside" section of a record held as a proxy says "Where this person's information was shared outside the organisation, with whom, and why." and "When they were told", not "your information" and "When you were told" (`PatientDisclosures.svelte` takes `proxy`). Two strings in all 22 tables, machine-written and unreviewed. A new browser test, with axe, has a proxy whose terms list the access log read a told disclosure.
- **Clinical risk:** H-090: a proxy is not told that the record is theirs.
- **Not done / not verified:** no browser test signs in through Keycloak as a proxy; the other sections on a proxy's view were not reread for "you". Ran: UI lint, check, unit tests and every browser test.

## 2026-12-09 - The disclosure form says why a "not told" is refused (OM-4)

- **Changed:** when the service refuses a disclosure recorded as not told because the reader is not on the patient's treating team, the record page's form says "Only the patient's treating team can decide not to tell them. Nothing was saved: record it as told, or ask someone on the treating team." instead of the common "not allowed", and keeps what was typed. One string in all 22 tables, machine-written and unreviewed. The browser test answers a not-told disclosure with 403 and checks the words and that the form keeps its values.
- **Clinical risk:** H-090: what a clinician is told when a withholding is refused. Its controls say so.
- **Not done / not verified:** the form still offers "not told" to everyone, since the page does not know the reader's relationship before it asks; any 403 to a not-told save is read as this one. Ran: UI lint, check, unit tests and every browser test.

## 2026-12-09 - A FHIR search set's fullUrl is absolute on the public base

- **Added:** `EHR_PUBLIC_BASE_URL` (`public_base.rs`), the address clients reach the service at, checked at start-up: an absolute `http` or `https` URL with a host and no user, query or fragment, or the service stops. With it set, every FHIR search set, R4 and R5 (Patient, AllergyIntolerance, Observation, Flag, AuditEvent, Device, DeviceAssociation and the retracted-entry sets), writes each entry's `fullUrl` on it, as base FHIR requires; the R5 view keeps the base when it points an R4 URL at R5. Unset, a `fullUrl` stays relative as before and start-up logs a warning that base FHIR refuses it. `compose.yaml` passes it through. Unit tests for the check and the R5 rewrite; a database test boots with it set and reads absolute `fullUrl`s from four searches.
- **Clinical risk:** none: what a resource says is unchanged.
- **Not done / not verified:** nothing sets it in CI or in `compose.yaml` by default, so a deployment that leaves it blank still serves relative `fullUrl`s; the HL7 validator checks the hand-built and directly built bundles, not one fetched through a route; a paging link (`Bundle.link`) and a reference inside a resource stay relative, which base FHIR allows; the `Location` header is unchanged. Ran: service fmt, clippy, docs, unit tests, the HL7 validator gate and the whole database suite on a throwaway Postgres 19.

## 2026-12-09 - Implants in FHIR R5, as DeviceAssociation and Device (OM-8)

- **Added:** `GET /fhir/R5/DeviceAssociation?patient=`: the same list, decision and audit row as `/fhir/R4/Device`, written as R5 directly (`interop::fhir_device::r5_bundle`), not converted: R5 `Device` has no `patient`, the converter reports `deviceName` and the UDI as lost. Each implant is a `DeviceAssociation` to the patient (`implanted`, `explanted` or `entered-in-error`, with the days in and out as its `period`) and its `Device` is included (`name`; the UDI as printed in `identifier` with the text "UDI as printed"; the same `safety` and note). With none recorded, `Bundle.issues` warns that this does not mean the patient has none. The R5 capability statement lists it. The HL7 validator (base R5) passes the search set of an implant in place, removed and entered in error, and the empty one; unit tests and the implants database test cover it. Decided by the maintainer on 2026-12-09.
- **Clinical risk:** H-092: what another system reads about a patient's implants. Its residual says what R5 still lacks.
- **Not done / not verified:** no `/fhir/R5/Device` read and no search of `Device` alone; the UDI is not parsed into `udiCarrier`; the body site is still words in the note, not a `BodyStructure`. Every search set the service serves, R4 and R5, writes `fullUrl` relative to its base, which base FHIR refuses; the validator test puts this one on an example base, as it uses `urn:uuid` for the patient search set, and the relative URL is not fixed here. Ran: service fmt, clippy, docs, unit tests, the HL7 validator gate, and the implants, audit and FHIR database tests.

## 2026-12-09 - Only the treating team decides not to tell; a proxy reads what the patient reads (OM-4)

- **Changed:** a disclosure recorded as not told (`told` is `no` or `not-yet`) is taken only from the patient's treating team: a role that treats with a care-team or active-encounter relationship to the patient. The clinical administrator, and a clinician with no care relationship, get 403 "only the patient's treating team decides not to tell them", audited as `not-treating-team` with no words. A disclosure the patient was told of is recorded as before. With login off (development only) the check is skipped. Decided by the maintainer on 2026-12-09.
- **Added:** a proxy reads the patient's disclosures when their terms list the access log (`Disclosure` now needs the `access-log` proxy scope), and sees only what the patient sees: those told, none entered in error. A proxy without that scope gets 403. The policy grants `proxy` Read and Search on `Disclosure`; `access_table.csv` follows. `/my-record` already shows the section on a 200, so the page is unchanged. Decided by the maintainer on 2026-12-09.
- **Clinical risk:** H-090: who may keep a disclosure from the patient, and who reads what was shared. Its controls, evidence and residual say so; it stays open.
- **Not done / not verified:** the staff screen does not hide "Not told" from a reader who is not on the treating team, so the 403 is the first they hear of it; the clinical administrator still records that the patient was told and reviews the due list, without the treating team being asked again; no browser test for a proxy who reads disclosures. Ran: service fmt, clippy, docs, unit tests and the whole database suite (302) on a fresh throwaway Postgres 19.

## 2026-12-09 - The emergency sheet shows implants (OM-8)

- **Added:** the emergency sheet (`/patients/[id]/emergency`) shows the implants in place below the refusals, with their MRI status as recorded, as the summary does; a failure to read them and the MRI note are in the sheet's large type. Implants load apart from the refusals, so a failure in one never hides the other. The section is `ImplantsGlance.svelte`, now shared by the summary and the sheet. The sheet's title becomes "Emergency sheet: refusals of treatment and implants" in all 22 tables (machine-written, unreviewed). Decided by the maintainer on 2026-12-09.
- **Clinical risk:** H-092: what a clinician sees on the sheet in an emergency. Its controls, evidence and residual say so.
- **Not done / not verified:** the downtime extract does not carry implants; the sheet's wording, implants included, is still unreviewed by a clinician; nothing says whether to scan. Ran: UI lint, check, unit tests and every browser test.

## 2026-12-09 - CeCILL-B is offered as an eighth licence

- **Added:** [CeCILL-B](https://spdx.org/licenses/CECILL-B.html) to the licence choice: the SPDX expression is now `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only OR OGL-UK-3.0 OR CC-BY-SA-4.0 OR CECILL-B` in every `Cargo.toml`, the UI's `package.json`, both `Containerfile` image labels, `LICENSE.md`, `README.md`, `CITATION.cff`, `GOVERNANCE.md`, `plan.md` and `spec/licenses/index.md`. The text is in `LICENSES/cecill-b/index.md` (and `README.md` beside it, as for the others), version 1.0 of 2006-09-05, copied from SPDX's license-list-data.
- **Clinical risk:** none.
- **Not done / not verified:** the text was taken from SPDX's copy, not from cecill.info, whose certificate did not verify here; it has not been compared word for word with the official page. The English text is the one given; the French version is equally authentic under the licence and is not included. Nobody has checked with a lawyer how CeCILL-B's French-law and Paris-courts terms sit beside the other seven. The matcher on crates.io keeps its old expression until its next release. The mobile-apps branch is not changed. Ran: the licence-files test, `cargo deny check licenses` for the service and matcher, `cargo package --list` for the matcher, and the docs gates.

## 2026-12-09 - The paper names who printed it (OM-5)

- **Added:** the line on a printed record, summary or emergency page ends "Printed by" and the signed-in name, the one the header shows after "Signed in as" (`printLine` in `lib/print.ts`, used by `PrintNote.svelte`). With sign-in off, or a blank name, it names nobody. One string in all 22 tables, machine-written and unreviewed. Unit tests for the line; the emergency-sheet browser test checks that nobody is named with sign-in off.
- **Clinical risk:** H-089: printouts carry a name they did not before; nothing on screen changes.
- **Not done / not verified:** no browser test with sign-in on, so the name on paper is checked by the unit test alone; when the sign-in gives no name the paper shows the subject identifier, as the header does; the versions printed are still not named; a print under a hidden label is still not redacted (DR-6).

## 2026-12-09 - A need's date to check is judged on the site's day (PA-6)

- **Changed:** reasonable adjustments judge "today" on the site's day (`EHR_SITE_TIME_ZONE`), not the UTC day: whether a need is overdue on the record and on `GET /api/overdue-reviews` and `/count`, and whether a new date to check is "today or later". On a site behind UTC, a date to check of today was refused as passed in the evening; on a site ahead, a need showed overdue a day late. A new database test boots the app at Pago Pago (UTC-11) and at Kiritimati (UTC+14) and fails against the old code. The existing overdue-reviews test now sends `override_reason`, so a second run on one database no longer fails as a possible duplicate patient.
- **Clinical risk:** H-048: when a stale need is put in front of the on-duty clinician. Its controls and evidence say so.
- **Not done / not verified:** the asking-now view still judges whether a refusal is in force on the UTC day; not changed here, as its days are the patient's. The test cannot run at the instant a day turns at either place. The clinician UI's date picker sets no lower limit, so the refusal is still the service's.

## 2026-12-09 - A disclosure's day to look again comes on the site's day (OM-4)

- **Changed:** `GET /api/disclosure-reviews` and `/count` judge "today" on the site's day (`EHR_SITE_TIME_ZONE`), as tasks and the watch list do, not the UTC day. A site far from UTC no longer sees a disclosure come due a day early or a day late. A new database test boots the app at Kiritimati (UTC+14) and at Pago Pago (UTC-11), whose days always differ, and fails against the old code.
- **Clinical risk:** H-090: when a withheld disclosure is put in front of the clinical administrator again. Its evidence names the new test.
- **Not done / not verified:** the overdue checks of reasonable adjustments (`/api/adjustments/overdue`) and a refusal's day in force on the asking-now view still use the UTC day; not changed here. The test cannot run at the instant a day turns at either place. Nothing tells anyone when a review comes due.

## 2026-12-09 - A page lists the disclosures due a look (OM-4)

- **Added:** `/disclosure-reviews`, linked from the main navigation: each disclosure not told whose day to look again has come, with the day, "not told" or "not told yet", and a link to the record's disclosures section; a refused role sees the common message, never "None are due a look". 7 strings in all 22 tables (machine-written). Two browser tests, one with axe. H-090's residual updated.
- **Clinical risk:** no clinical data.
- **Not done / not verified:** no count beside the link, and nothing sends the list to anyone; the link shows to every role, as the overdue-checks link does, and the API refuses all but the clinical administrator; translations not reviewed.

## 2026-12-09 - Disclosures due a look are listed for the clinical administrator (OM-4)

- **Added:** `GET /api/disclosure-reviews` and `/count`: disclosures not told (`no` or `not-yet`), not entered in error, whose `review_on` is today or before (UTC), across patients, oldest first, up to 50; ids, version, day and `told` only. New policy resource `DisclosureReviews` (not clinical), Search for the clinical administrator alone; `access_table.csv`, the route table, OpenAPI (`DisclosureReviewList`), the label and audit-search censuses updated. Each look is audited with the count. `tests/http_disclosure_reviews.rs` (DB, login on): what shows and what does not, telling takes one off, every other role 403, audit rows without words. All 300 DB tests passed on a fresh Postgres 19. H-090 updated.
- **Clinical risk:** no clinical data; H-090's control for an unreviewed withholding.
- **Not done / not verified:** no UI screen or count for the list, so nobody is reminded unless they ask; the day is UTC, not the site's; who may decide not to tell is still not settled. Running the DB suite twice on one database fails `http_overdue_reviews` with a possible duplicate (its generated names and birth date repeat on macOS); that was there before, and is not fixed here.

## 2026-12-09 - The patient sees what was shared outside that they were told about (OM-4)

- **Added:** `PatientDisclosures.svelte` on `/my-record`, above the access log: each disclosure the patient was told about, with to whom, what, why, the basis, compelled by law, who decided, when and when they were told. The page shows only told-yes entries not entered in error, though the API already sends only those, and its empty text says nothing of others. A proxy gets 403 and no section. 5 strings in all 22 tables (machine-written). H-090 updated.
- **Clinical risk:** no clinical data; H-090 (a disclosure shown too soon) updated all the same.
- **Not done / not verified:** whether a proxy should see these is not settled (the API refuses them); the wording is the author's and unreviewed; translations not reviewed.

## 2026-12-09 - Each release carries a conformance report (OM-14)

- **Added:** a `conformance` job in `release.yml` runs the HL7 FHIR validator on what the service writes and keeps its output (`FHIR_VALIDATOR_REPORT_DIR` in `tests/fhir_validator.rs`, only for checks that must pass); `scripts/conformance-report.sh` writes `conformance-report.md` and fails on a failed or missing check; the release needs the job, attaches the report, and `scripts/release-conformance-note.sh` puts a line in the notes saying it is attached, or that none is. `scripts/test_release.sh` checks the order, the report and both notes. A local run wrote the report: R4 base 19 resources, BALP 4, R5 base 15, all pass.
- **Clinical risk:** no.
- **Not done / not verified:** the release workflow has never run (CQ-57), so the job has not run on GitHub; `actionlint` was not available locally; Inferno and the UK Core validator are not run, and the report says so.

## 2026-12-09 - The FHIR validator checks the implant `Device`

- **Added:** `tests/fhir_validator.rs` now sends three `Device` resources as `/fhir/R4/Device` writes them (in place and MR Conditional, removed with MRI not known, entered in error) to the official HL7 validator (7.0.3, base R4 4.0.1); all pass. They are left out of the R5 check, as `Device` is not served in R5. H-092's evidence names the test.
- **Clinical risk:** no change to behaviour; evidence for H-092.
- **Not done / not verified:** the search bundle with its "none recorded is not none" `OperationOutcome` is not sent to the validator; R5 `Device` is not built.

## 2026-12-09 - Implants and disclosures move to the end of the record page

- **Fixed:** CI failed again in chromium-dark: the "Record missed appointment" button never stayed still. The implants and disclosures sections, placed above referrals, each load on their own; where a test does not answer them they appear late and push everything below down. They now come last on the page, after the edit form, so a late one moves nothing. All 316 browser tests pass locally; the CI failure was not reproduced locally (20 of 20 passes before the move), so the cause is inferred.
- **Clinical risk:** low: the two sections are further down the full record. The summary still pins implants after allergies.
- **Not done / not verified:** the record page does not reserve space for a section still loading; other sections that load on their own can still move those below them.

## 2026-12-09 - Browser tests wait for the request they check

- **Fixed:** the record-page test for who speaks failed once in CI (chromium-dark): it read the second request the moment the button was clicked, before it was sent. It, and the new implants and disclosures tests, now wait for each request before checking it. Passed 5 times in a row locally.
- **Clinical risk:** no.
- **Not done / not verified:** other tests in `patients.spec.ts` read requests the same way after a status line appears; those wait on the status and were left alone.

## 2026-12-09 - Disclosures outside are recorded on the patient record page (OM-4)

- **Added:** `DisclosuresSection.svelte` on `/patients/[id]`: each disclosure outside with whether the patient was told, or why not and the day to look again; a form to record one that sends nothing until each answer is given; "Record that they were told" and "Entered in error" as the API's steps. 29 strings in all 22 tables (machine-written). H-090 updated.
- **Clinical risk:** no change to clinical data shown; H-090 (disclosure governance) updated all the same.
- **Not done / not verified:** no screen for the patient; nothing reminds anyone on the review day; no census of outbound paths; translations not reviewed.

## 2026-12-09 - Implants are recorded on the patient record page (OM-8)

- **Added:** `ImplantsSection.svelte` on `/patients/[id]`: every implant (removed and entered in error too); a form to record one with its MRI safety as recorded (safe, conditional with conditions, unsafe, not known) and where it is known from, sending nothing until each answer is given; "Record removal" as a new version; "Entered in error" with a reason. 15 strings in all 22 tables (machine-written). H-092 updated.
- **Clinical risk:** yes: clinicians can now record implants and their MRI status, which the summary shows.
- **Not done / not verified:** no implant on the emergency sheet (a sheet of refusals; the maintainer's call); no change other than a removal (a wrong MRI status is entered in error and recorded again); translations not reviewed.

## 2026-12-09 - Implants on the patient summary, pinned, with their MRI status (OM-8)

- **Added:** an "Implants" section on `/patients/[id]/summary`, pinned after the allergies so no layout can hide it (`lib/implants.ts`): the implants in place, each with site, day in and MRI status as recorded; a note when any in place is MR unsafe or not known; "none recorded", never "none". Strings in all 22 tables (machine-written; the ASTM terms MR Safe, MR Conditional and MR Unsafe stay in English). H-092's controls and evidence updated. The translation test gains `SAME_IN_EVERY_LANGUAGE`, holding only those three labels, so it still refuses any other English left in a table.
- **Clinical risk:** yes: a clinician now sees implants and their MRI status on the summary, and may decide on a scan from it. The page decides nothing.
- **Not done / not verified:** not on the full patient page or the emergency sheet; translations not reviewed by a speaker; no screen to record or change an implant.

## 2026-12-09 - Implants as FHIR R4 Device (OM-8)

- **Added:** `GET /fhir/R4/Device?patient=`, read-only, through the same list function as `/api/patients/{id}/implants` (one permission check, one audit row); `interop::fhir_device` maps an implant to `Device` (status from in place, removed or entered in error; MRI safety in `safety` with the project's own code; site and days as a note; the source is not sent), checked by the `fhir` crate's R4 model. An empty search carries a warning that none recorded is not none. The CapabilityStatement lists `Device`. The audit-coverage and label censuses include the route.
- **Clinical risk:** a system reading `Device` sees the MRI status as recorded; nothing on screen changes.
- **Not done / not verified:** no R5 `Device`; not checked against US Core's Implantable Device profile or the HL7 validator; the project's own MRI code system is not a national one.

## 2026-12-08 - Implants are recorded with their MRI safety, and none recorded is not none (OM-8 first slice, H-092)

- **Added:** migration 56, `implant_versions` (append-only, triggers); `implant.rs` in the domain crate; `implants_store.rs`; routes under `/api/patients/{id}/implants` to record, list and change as a new version; policy resource `Implant` (clinical). The list's summary says `none-recorded` when nothing stands and names the implants in place that are MR unsafe or not known. Hazard H-092 (open). The service spec, `openapi.json`, `spec/schema-map.md` and the personal-data inventory follow.
- **Clinical risk:** no screen shows implants yet. When one does, a clinician will decide on a scan from it.
- **Not done / not verified:** no FHIR `Device`; nothing on the summary page or the emergency sheet; no statement that the patient has none; MRI safety and UDI are not checked against a register; the roles are unreviewed.

## 2026-12-08 - An average of readings names its inputs and its rule (OM-10 first slice, H-091)

- **Added:** `derived_average.rs` in the domain crate: averages readings under a named, versioned rule with its source; the answer names the readings used and those dropped with why (missing, time not readable, first day), gives no value with a reason when there are too few days, and counts days in the site's zone. The first rule is NICE NG136's home blood pressure monitoring. Spec: `spec/device-readings`. Hazard H-091 (open).
- **Clinical risk:** none on screen yet: nothing calls the rule. When something does, it decides an average a clinician may diagnose from.
- **Not done / not verified:** no route, store or screen; no ambulatory rule; the rule does not check two readings a minute apart, seated, morning and evening; NICE's text was read through a search summary of its recommendations page, not the page itself.

## 2026-12-08 - Bulk Data Access 3.0.0 is the version targeted (OQ-OM5)

- **Changed:** the maintainer chose Bulk Data Access 3.0.0 (STU3, current since 2025-12-11) over 2.0.0. The table of standard versions, `src/standards.rs` (and so `/fhir/R4/metadata`'s list of targets), the plan, the agent and docs pages follow; OQ-OM5 is decided.
- **Clinical risk:** none.
- **Not done / not verified:** whether US certification accepts 3.0.0 was not checked; what changed between 2.0.0 and 3.0.0 was not read, and `spec/data-exchange` still describes the 2.0.0 text; `$export` is not built (IO-4).

## 2026-12-08 - The standard versions targeted are named, and metadata claims only what is claimed (OM-15)

- **Added:** a table of standard versions in `spec/interoperability` (FHIR R4 4.0.1 claimed; UK Core 2.0.1, US Core 6.1.0, USCDI v3, SMART App Launch 2.2.0, Bulk Data Access 2.0.0 targeted, not claimed), read from the publishers on 2026-12-08; `src/standards.rs`; `/fhir/R4/metadata` takes its FHIR version from it and its description names the targets as targets. A test holds the spec table, the code and the CapabilityStatement together. OQ-OM5 asks whether Bulk Data should be 2.0.0 or the newer 3.0.0.
- **Clinical risk:** none; no clinical screen or record changes.
- **Not done / not verified:** IPS and CDS Hooks versions were not checked and are not in the table; the R5 statement is not under the test (it claims no guide); the UK Core version history lists 2.0.1 while the Wales package depends on 2.0.2, which is not explained; whether US certification accepts Bulk Data 3.0.0 was not checked.

## 2026-12-08 - Disclosures outside are recorded, and the patient reads those they were told about (OM-4, first slice, DR-9, H-090)

- **Added:** migration 55, `disclosure_versions` (append-only, triggers); `disclosure.rs` in the domain crate; `disclosures_store.rs`; routes under `/api/patients/{id}/disclosures` to record one, list them, record that the patient was told, and mark one entered in error; policy resource `Disclosure` (clinical administrator: record, tell, mark; clinician: record, read; patient: read their own). The patient's list holds only those they were told about, and none marked entered in error. Hazard H-090 (open). Specs: the service spec, the refusal-of-disclosure spec; `openapi.json`, `spec/schema-map.md` and the personal-data inventory follow.
- **Clinical risk:** nothing a clinician sees on screen changes (no screen yet). The patient's API answer gains a list.
- **Not done / not verified:** no census over outbound paths (the outbox sends nothing yet); no screen for staff or patient; nothing reminds anyone on a review day; the roles are unreviewed.

## 2026-12-08 - A print of a patient's page is recorded, and the paper says so (OM-5, first slice, H-089)

- **Added:** `POST /api/patients/{id}/printed` (`controllers/prints.rs`): one audit row per print of the record, summary or emergency page; the patient's access log reads it as `printed`. In the UI, `PrintNote.svelte` on those three pages: the emergency sheet's Print button records first, the browser's own print is caught by `beforeprint`, and a line on paper says when it was printed, that it does not change with the record, and whether the print was recorded. A print is never stopped. New words in English and machine-written in the 21 other tables, unreviewed. Hazard H-089 (open). Specs: the service and UI specs; `openapi.json` follows.
- **Clinical risk:** printouts now carry a line they did not before; nothing on screen changes. The patient's access log shows prints.
- **Not done / not verified:** the versions printed are not named; a print under a hidden label is not redacted (DR-6); other pages are not covered. Downloads were already audited and are unchanged. Ran: service fmt, clippy, docs, unit tests (401), the suite's other tests (119) and the whole database suite (295) on a throwaway Postgres 19; UI lint, check, unit tests (677) and every browser test (310).

## 2026-12-08 - The summary page's layout can never hide safety sections (OM-2, first slice, H-088)

- **Added:** `sectionsFor` and `applyLayout` in `lib/summary.ts`; `/patients/[id]/summary` renders its sections through them. The banner and allergies are pinned first, the two lists of what the page does not show are pinned last, and vital signs are the one movable section. A layout naming a pinned, unknown or repeated section is refused whole. Hazard H-088 (open). Specs: the UI spec, `spec/care-settings.md`.
- **Clinical risk:** what a clinician sees is unchanged today (no layout is loaded, so the default shows in the old order). The control is for layouts to come.
- **Not done / not verified:** nothing loads a layout; the full patient page is not under the guard; which sections are safety-critical is the author's choice, unreviewed. Ran the UI's lint, check and unit tests (674), and the four browser tests that open the summary; the rest of the browser suite was not run.

## 2026-12-08 - Rust 1.100.1; serde_json 1.0.157 and fhir 4.2.9 (the maintainer approved their newness)

- **Changed:** `rust-toolchain.toml`, `RUST_TOOLCHAIN` in CI, the Containerfile's builder image and the docs that name the pin are 1.100.1. `dtolnay/rust-toolchain` has no `1.100.1` branch, so CI and release use `@master` with `toolchain: 1.100.1`.
- **Updated:** `serde_json` 1.0.154 to 1.0.157 in the matcher's and the service's lockfiles, which clears the three advisories that failed `cargo deny` on `main` since `e10aea84f`; `fhir` 4.2.5 to 4.2.9 in the service (the maintainer's change to `Cargo.toml`). Each was published under cargo's two-day minimum age; the maintainer approved that on 2026-12-08, and the lockfiles were resolved with `CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE=allow`.
- **Clinical risk:** none expected; no behaviour was meant to change.
- **Not done / not verified:** the other serde crates had no newer version. `@master` of the toolchain action is not pinned to a commit. The UI's `package.json` and `pnpm-lock.yaml` changes in the working tree are not part of this commit. The container image was not built.

## 2026-12-08 - Every task rule says where it comes from (OM-1, first slice, H-059)

- **Added:** `source_attributes.rs` in the domain crate. Every task rule, built in or in a site's `EHR_TASK_RULES_FILE`, must carry `[rule.source]` (author, evidence, evidence_on, population, limits, predictive), none empty, `not-known` allowed; a file without it does not load, so the service does not start. `POST /api/tasks/dry-run` returns each planned task's `source`; `openapi.json` follows. Specs: `spec/clinical-workflows/task-rules.md`, `spec/09-api-surface.md`.
- **Clinical risk:** what the Clinical Safety Officer and a clinician see in the dry run changes; no task is made differently. H-059's controls are extended; its status is unchanged.
- **Breaking for a site:** a site rules file written before this needs a `[rule.source]` for each rule. The domain crate's `Rule` and `Planned` gain a public field (a breaking change for the published 0.2.0; no release cut).
- **Not done / not verified:** suspicion pathways, observation flags and any future score are not yet covered; a team's task list does not carry the source; no screen shows it; the two built-in rules' attributes were written by the project, not a clinician. Tested in a worktree at HEAD (the working tree's uncommitted `fhir` 4.2.9 bump does not resolve under cargo's two-day minimum age); there, on toolchain 1.100.1: fmt, clippy, docs, domain and service unit tests, the OpenAPI census, and the database tests matching `tasks` and `refusal_roles` (18) on a throwaway Postgres 19; the rest of the database suite was not run.

## 2026-12-08 - OpenEMR's release features assessed (OM)

- **Added:** `spec/openemr/index.md` (OpenEMR's features by area against this project, what to take, what not, lessons); plan.md §43 with 15 ranked ideas; tasks OM-1 to OM-16; open questions OQ-OM1 to OQ-OM4; references; a health-concern note on the problem-list spec.
- **Clinical risk:** nothing changes in the software. OM-1, OM-2, OM-3, OM-6, OM-7, OM-8, OM-10 and OM-11 are clinical; no hazard row was added, as nothing is built.
- **Not done / not verified:** only OpenEMR's wiki page was read (to 7.0.4); its GitHub releases and changelog, which hold 8.x, were not. Nothing in OpenEMR was run; nobody who uses it was asked; the UK analogues named were not re-read. No code.

## 2026-12-07 - Dec 7 Codex audits assessed into tasks CQ-60 to CQ-66 and LC-20 to LC-24

`docs/audits/codex/2026-12-07.md` and `docs/audits/codex/testing.md` were checked against the code, moved into `tasks.md`, and deleted (git history, `04ef4a474`). Review also noted an analogous `entryZone` shift hazard in `SuspicionAmend.svelte` / `SiteTimeInput.svelte` (added to `CQ-61`), and recorded proven root causes and implementation plans in `tasks.md` for `HO-1`, `HO-3`, `HO-4`, `HO-5`, `HO-6`, `HO-8`, and `CQ-60` to `CQ-66` (including an `Idempotency-Key` + `"Now"` next-minute retry defect in `AskingNowSection.svelte` and `DecisionAbilitySection.svelte`).

- **Clinical risk:** nothing changes in the software yet. Findings `CQ-60` to `CQ-65` are clinical and open; no hazard row is altered until its fix lands.
- **Not done / not verified:** nothing is fixed or executed in code; only task recording, audit file removal, and status regeneration. Commit `e10aea84f` reached GitHub and GitLab, while Codeberg refused SSH (`Permission denied (publickey)`), leaving Codeberg and CodeFloe at `04ef4a474`.

## 2026-12-07 - Published to crates.io; handoff

- **Published (maintainer asked):** `electronic-health-record-matcher` 0.10.0, `electronic-health-record-domain` 0.2.0 and `electronic-health-record` 0.1.0 (its first release), from `2da8e01dc`. Cargo's two-day minimum was lifted for the publish command, which needed the crates published a moment before.
- **Added:** a handoff section and HO-1 to HO-8 in `tasks.md`.
- **Not done / not verified:** no deployment, tag or GitHub release; no published crate was installed from crates.io and run; the service builds matcher 0.9.0.

## 2026-12-07 - Matcher 0.10.0 prepared for crates.io

- **Clinical risk:** none to the running service, which still builds the published 0.9.0. A user of 0.10.0 gets different match decisions (its changelog). CQ-52 stays open.
- **Changed:** the matcher's version and changelog.
- **Not done / not verified:** not reviewed by a clinician; the Clinical Safety Officer's decision in CQ-52 is not made.

## 2026-12-06 - axa 0.25; the database connection offers the post-quantum hybrid (AX-20, PQ-11)

- **Before upgrading:** run `db migrate` (migration 54, the outbox). Replace every running copy: an older relay sets no send mark.
- **Cooldown exception (maintainer):** axa 0.25.0, axa-test 0.16.0 and the axa crates beside them, taken on the day they were published.
- **Clinical risk:** no screen or rule changes. A database server or equipment on the way that cannot take a larger TLS first message would stop the service connecting, so nobody could open a record. H-084 now names the database connection; it stays open and its scores are unchanged.
- **Changed:** the database connection uses aws-lc-rs and offers `X25519MLKEM768` first; `cargo deny` refuses `sqlx`'s ring features. axa 0.25 also tightens which request ids it keeps and some header checks. ring is still compiled in, for Keycloak token signatures (`jsonwebtoken`), `rusty_paseto` and `authentication-verifier`.
- **Verified:** format, clippy, tests, `cargo deny`, the database tests on PostgreSQL 19; a database allowing only the hybrid was migrated by the binary, and refused it with `sqlx` back on ring.
- **Not done / not verified:** no CI test connects to a TLS database; no deployment measured; migration 54 was not run on a database holding outbox events; no container image was run against a TLS peer.

## 2026-12-05 - Every time entry offers "Now", saved as UTC (CQ-48, H-087)

- **Clinical risk:** something that happened earlier could be recorded as now. "Now" is never ticked for the reader; nothing else stops it. H-087 stays open; its scores are unchanged.
- **Decided (maintainer):** any time entry allows "Now" and saves it as UTC.
- **Changed:** vital sign, asking now, decision ability, withdrawal heard and point of suspicion (new and correction) have a "Now" checkbox, with or without a site zone; it sends the minute at which the record is sent. With no `EHR_SITE_TIME_ZONE` these records can therefore be made, dated now only; this replaces the refusal in the entry below. A vital sign with no zone no longer sends the time its form opened.
- **Verified:** UI lint and type checks, unit tests, 310 browser tests.
- **Not done / not verified:** the browser tests use a stubbed API; decision ability has no browser test that ticks "Now", and the suspicion forms have unit tests only for it; a form re-sent after a lost answer, in a later minute, carries a different time under the same idempotency key, and what the reader then sees was not tried; the new text in 22 languages is machine-written, not reviewed; times are still shown in UTC when no zone is set.

## 2026-12-05 - No site time zone, no typed time (CQ-48, H-087)

- **Before upgrading: set `EHR_SITE_TIME_ZONE`** (an IANA name; `UTC` if the site is on UTC). Without it the clinician UI now refuses typed times, so new vital signs, asking-now records, decision-ability judgements, heard withdrawals and suspicions cannot be recorded there.
- **Clinical risk:** a deployment with no zone set loses that recording until it is set; with it, a local time is no longer silently read as UTC. H-087 stays open; its scores are unchanged.
- **Decided (maintainer):** block time entry when no zone is set.
- **Changed:** `GET /api/patients/{id}` also answers `site_time_zone_set`; the UI shows a note in place of each time field when it is false or absent; stored times are kept when a vital sign or a suspicion is corrected; start-up logs a warning. The API accepts instants as before.
- **Not done / not verified:** the browser tests use a stubbed API; no run of the real UI against a real service without a zone; the suspicion forms with no zone are covered by unit tests only; times are still shown, and days counted, in UTC when unset; the new message in 22 languages is machine-written, not reviewed.

## 2026-12-05 - Typed times are all read in the site's zone (XP-18, H-087)

- **Clinical risk:** changes what an entered time means on four forms. H-087 stays open; its scores are unchanged.
- **Changed:** asking now, decision ability, a withdrawal heard and a point of suspicion read a typed time in the site's zone, as vital signs did, not the browser's; each label names the zone; a time the clock skipped is refused and a repeated one asks which. A correction of a suspicion shows the point on the site's clock. **With no `EHR_SITE_TIME_ZONE` set, these four now mean UTC**, where they meant the device's zone.
- **Verified:** browser tests with the device in Auckland and the site in New York, which failed before; unit tests for a skipped and a repeated time and an untouched point; UI lint, type checks, unit and browser tests.
- **Not done / not verified:** the tests use a stubbed API; times already recorded through these forms are not looked for or corrected; a reader in another zone must convert (OQ-TZ2); the CQ-48 question (block entry with no zone) is still open; the changed labels in 22 languages are machine-written, not reviewed.

## 2026-12-05 - Spec: more than one time zone (NFR-13)

- **Clinical risk:** no change in behaviour; new hazard H-087. Writing it down showed an existing risk: typed times are read in the site's zone on one form and in the browser's on four (XP-18), so they differ whenever the two zones do.
- **Changed:** `spec/time-zones.md` (new): organisations, clinicians and patients may be in different zones; NFR-13; OQ-TZ1 to OQ-TZ3; tasks XP-17 and XP-18.
- **Not done / not verified:** nothing is built or tested; the mismatch was found by reading, not run; new hazard H-087 is open, its severity and likelihood the author's proposal, with no control built.

## 2026-12-05 - PostgreSQL 19 (H-086)

- **Clinical risk:** an upgrade that lost or hid rows would be one; no change to what a clinician sees. H-086 gains a control; its scores and status are unchanged.
- **Changed:** CI, both compose files, the scripts and the local gates run PostgreSQL 19 (from 18); 18 is no longer tested. `operations/backup/README.md` says how to move 18 data. **An existing development volume stops the 19 container** until it is moved.
- **Verified:** the database tests on a native 19.0 server (all but the six FHIR validator tests, which need Java here); the scratch-database and restore-drill script tests; data written on 18.4 moved to 19.0 by the drill, every table, sequence, trigger and function the same and the audit chain intact; the documented `compose.yaml` steps with throwaway volumes and another subnet.
- **Not done / not verified:** `pg_upgrade` not tried; `scripts/podman-postgres.sh` data not moved in a rehearsal; the audit chain verified unkeyed only; no benchmark rerun, so `BENCHMARKS.md` figures are from 18; in the `postgres:19-alpine` container two as-at tests failed with the Podman VM clock about half a second ahead of the host, and passed on the native server; version 19 does not change the post-quantum position of the database connection (PQ-11).

## 2026-12-05 - A late refresh no longer undoes a photo change (CQ-59, H-016)

- **Clinical risk:** reduces it, and changes what a clinician sees: a photo helps tell who the patient is.
- **Changed:** a background look sent before a photo upload or removal was answered is dropped; it could show the old photo state again.
- **Verified:** a browser test that failed before; two more for the refresh rules that already held (an older version never wins; a merge and a withdrawn photo at the same version show; typing survives); the UI unit and browser tests.
- **Not done / not verified:** the tests use a stubbed API; the removal case has no test of its own.

## 2026-12-05 - A restore drill that checks what came back (CQ-58, H-086)

- **Clinical risk:** new hazard H-086 (a restored record missing or altered, unnoticed), open; severity and likelihood are the author's proposal. No change to what a clinician sees.
- **Changed:** `scripts/backup-restore-drill.sh` compared row counts of a few tables, one of them dropped, could never have verified the audit chain (it looked for a field the service does not send, and needed a service on a database it had not yet restored), and could overwrite any database not spelled like the source. It now refuses a target that is not empty, compares contents, sequences, triggers and functions, and starts the service on the restored copy (`--service-binary`, replacing `--verify-api-url`). `production-readiness.md`, and the UI page that copies it, say what exists.
- **Verified:** its test on a throwaway Postgres 18, with a damaged copy failing five ways; one drill on synthetic data with signatures and pending deliveries, audit chain intact; a keyed verification of unkeyed rows failed, as it should.
- **Not done / not verified:** not witnessed; no passing run with a keyed chain; no scheduled backup or point-in-time recovery; in CI only the checks that need no database run.

## 2026-12-05 - Release tags only after the checks (CQ-57)

- **Clinical risk:** none to what a clinician sees; it is about which image can be fetched by name.
- **Changed:** `release.yml` requires `ci-ok` on the commit, starts the built image and asks it two things, publishes it by digest, attests it, and only then tags it; releasing an older patch does not move `major.minor` back. New scripts and a gate (`docs-release`).
- **Verified:** the gate; the copy by digest then tags against a local registry (no tag after the first step); the smoke script against an older local image of this API.
- **Not done / not verified:** the workflow has never run on GitHub (no release made), so runner details (skopeo, the login file the attestation reads) are unproved; the image was not rebuilt locally (the Podman VM's disk is full); arm64 is not started; the UI image is not released.

## 2026-12-05 - A page stays cleared when access ends (CQ-54, H-005)

- **Clinical risk:** changes what a clinician and a patient see: a confidentiality fix.
- **Changed:** on My record, an answer to an earlier look no longer puts back what a 401 or 403 removed, and the "read at" line and access log go too. On the patient page, typed text and notices with actions (a refused save's, say) are cleared with the chart.
- **Verified:** three browser tests that failed before; the UI unit and browser tests.
- **Not done / not verified:** whether a 403 on one section should clear the chart is not decided; the links to the summary, emergency and access pages stay; the tests use a stubbed API.

## 2026-12-05 - Search offers the next page when the first is empty (CQ-49, H-002)

- **Clinical risk:** reduces it, and changes what a clinician sees. Before, a first page that came back empty said "No patient matches." and offered no way on, although the API had more to give; a person could then be registered twice.
- **Changed:** that message is shown only when nothing is listed and there is no next page; "Show more results" is offered whenever there is one. The wording says nothing about consent.
- **Verified:** a browser test that failed before; the UI unit and browser tests.
- **Not done / not verified:** the browser test uses a stubbed API; the mobile apps have no search screen yet (MP-7).

## 2026-12-05 - Undo is offered only for a merge that exists (CQ-51, H-075, H-020)

- **Clinical risk:** reduces it, and changes what a clinician sees. Before, separating A from B while B was merged into C did not ask about a refusal of treatment recorded on C since, which may be A's; and the chart offered to undo "A into C", which is no link and was refused.
- **Changed:** the unmerge asks about refusals on the record named and every record above it; a read gives `merges`, link by link; the merge section offers one undo for each, naming both records.
- **Verified:** an HTTP database test that failed before (the unmerge succeeded unasked); a browser test; every database test on a throwaway Postgres 18; the browser suite.
- **Not done / not verified:** records are named by id, not by person; allergies and other entries written higher up since the merge are not asked about, as before; the browser test uses a stubbed API; the 21 translations are machine-written and unreviewed.

## 2026-12-05 - A merge that could not be read is refused (CQ-50, H-020)

- **Clinical risk:** reduces it. Before, a seventeenth merge in a chain was accepted and the deepest records then failed to read, and so did writes to them.
- **Changed:** such a merge is refused (422, `chain_too_long`) with nothing appended; the screens say it in the reader's language.
- **Verified:** a database test that failed before; every database test on a throwaway Postgres 18; the UI unit and browser tests.
- **Not done / not verified:** chains already longer than 16 are not searched for; the 21 translations are machine-written and unreviewed.

## 2026-12-05 - Results and their signatures are read at one moment (CQ-56, H-050)

- **Clinical risk:** reduces it. Before, a correction signed while the list was being read showed the old version as current beside the new version's signature. No screen shows results yet.
- **Changed:** the list reads both in one repeatable-read, read-only transaction.
- **Verified:** a test that holds the signatures table between the two reads, which failed before; every database test on a throwaway Postgres 18.
- **Not done / not verified:** the patient view and the allergy list still read in separate statements; the access decision and audit row are outside the transaction, as before.

## 2026-12-05 - A replayed answer is authorized again (CQ-55, H-043)

- **Clinical risk:** a disclosure fix. Before, a retry with the same idempotency key got the kept patient data for up to a day after the care relationship ended or disclosure was refused, and a replayed registration was audited with no patient.
- **Changed:** before a kept answer about a patient is given, the decision to read it is made again; a refusal is 403 with no body, is audited naming the patient, and writes nothing. The key is unchanged.
- **Behaviour change:** where `EHR_REQUIRE_PERMISSION_BASIS` is on, a replay of a clinical write sent without a basis is refused.
- **Verified:** a test with login on that failed before (201 with the observation after the relationship ended); every database test on a throwaway Postgres 18.
- **Not done / not verified:** answers on routes that name no patient, the second record of a merge, and security labels added since the first answer are not decided again; a proxy's replay and break-the-glass expiry are not tested.

## 2026-12-04 - A photo can be added again after one is withdrawn (CQ-53, H-017)

- **Clinical risk:** reduces it. Before, once a photo (a wrong one, say) was withdrawn, the screen could never add another: every upload was a conflict.
- **Changed:** `GET /api/patients/{id}` also gives `photo_record_version`, and the page sends it. `photo_version` still means there is a photo.
- **Verified:** an HTTP database test and a browser test that both failed before; every database test on a throwaway Postgres 18.
- **Not done / not verified:** not tried from the browser against a running API; `/api/me/patients` does not give the new field (that page writes no photo).

## 2026-12-04 - Saving identity keeps the open chart (CQ-48, H-016)

- **Clinical risk:** reduces it. Before, after saving a patient's identity the chart lost the photo, the merged records and the site's time zone until reloaded, so a time typed at a New York site was sent as UTC (09:30 as 09:30Z, five hours early).
- **Changed:** the save's answer is merged into what is shown, then the record is read again (one more audited read per save). The background look also picks up changes to merged records and the zone.
- **Verified:** a browser test that failed before; the whole browser suite and unit tests.
- **Not done / not verified:** the browser test uses a stubbed API; values already recorded with the wrong time are not searched for; whether a missing zone should block time entry instead of meaning UTC is not decided.

## 2026-12-04 - An edit or feed message keeps identifiers nobody changed (CQ-47, H-085)

- **Clinical risk:** reduces it, and changes what a clinician sees. Before, saving any field of a record with two national numbers wrote the first over the second, and an HL7 update carrying the record's number and another replaced it with the other. New hazard H-085, open.
- **Changed, screens:** the banner, emergency page, search list and my-record show every national number. The edit form asks which one to correct when there is more than one.
- **Changed, HL7:** a message with a number the record does not hold is refused for a person (also when the record's own number is beside it), and so is one giving two numbers to a record with none. A local number is replaced only where each side holds one; otherwise it is added.
- **Verified:** unit tests on both sides that failed before; the browser suite (with a stubbed API); every database test on a throwaway Postgres 18.
- **Not done / not verified:** not tried from the browser against a running API; the compare page shows the first number only; records already changed are not searched for; a FHIR or JSON update still replaces the list with what the client sends; the 21 translations of the new label are machine-written and unreviewed.

## 2026-12-04 - A chain of merges cannot join two different national numbers (CQ-46, H-020)

- **Clinical risk:** reduces it. Before, A (one number) merged into B (none) and B into C (another number) were all accepted, and C's chart included A's. H-020's controls and residual are updated; its status is unchanged and unreviewed.
- **Changed:** a merge compares every record on one side with every record on the other; an edit that brings such a clash into merged records is refused (422, audited); an HL7 update that would do so is kept for a person, not answered as a passing failure. Only differing verified identifiers refuse, so an old name on a merged record does not.
- **A person can now be stopped:** correcting a wrong number on a surviving record is refused while the wrong one is on a record merged into it. Unmerge first.
- **Verified:** three database tests that failed before the change; fmt, clippy, the workspace tests and every database test on a throwaway Postgres 18.
- **Not done / not verified:** groups already joined are not searched for; not run over the HTTP API; the screens show the service's English text for a refused edit; two records that share one number where one holds a second are still not a clash in the published matcher (CQ-52).

## 2026-12-04 - Post-quantum key exchange, in part (SE-12, PQ-1, PQ-3, PQ-5)

The guidance in `spec/post-quantum-cryptography` applied to this project; what it does and does not is in [project.md](spec/post-quantum-cryptography/project.md). This supersedes the 2026-11-25 answer "not yet" to OQ-PQ2.

- **Clinical risk:** H-084 is new and `open`, with the author's proposed score: a connection that worked may fail, which delays care. The hybrid is preferred and never required, and there is no setting that turns it off.
- **Changed:** the service's TLS provider is aws-lc-rs. The HL7 listener negotiates `X25519MLKEM768` with a sender that lists it first; the sign-in key fetches offer it first. Two counters, `ehr_mllp_tls_hybrid_total` and `ehr_mllp_tls_classical_total` (measure M-18). The build compiles C code again (`aws-lc-sys`).
- **Added:** `governance/crypto-inventory.csv` and a test that fails when a locked cryptographic crate is not in it; a UI test that Node's default offers the hybrid.
- **The database connection does not use it.** `sqlx` stays on ring while `axa` asks for that (PQ-11).
- **PostgreSQL:** not upgraded. The project is already on 18, and the request was to upgrade only a version below 18.
- **Verified:** the new listener test failed before the change; the key fetch test of the real binary fails without the line that installs the provider; fmt, clippy, docs, `cargo deny`, the workspace tests, every database test on a throwaway Postgres 18, UI lint and the new UI test; a small `aws-lc-rs` program built in the arm64 builder image.
- **Not done / not verified:** no running deployment, real sender, identity provider or proxy was measured; the service image was not built here (CI's container job built it, run 47422695655); the Keycloak fetch was not observed; signatures are unchanged; no cryptographer or security officer has reviewed it. Nothing here says the product is quantum-safe.

## 2026-12-04 - Two audits assessed and made into tasks (CQ-46 to CQ-59)

`docs/audits/codex-2026-12-03.md` and `docs/audits/gpt-6-2-astra-high.md` were checked against the code, moved into `tasks.md` and deleted (git history, `d4171e8bc`).

- **Clinical risk:** nothing changes in the software. **The findings are clinical and open.** Two hazard-log controls say more than the running service does: H-020 (a chain of merges joins two different national numbers, CQ-46; the published matcher lacks the fix, CQ-52) and H-001 (CQ-52). No hazard row was edited; a Clinical Safety Officer should read these.
- **Not done / not verified:** nothing is fixed. The findings were established by reading, not reproduced against a running service (one identifier conversion was run). The second audit's full report was never committed, so CQ-55 to CQ-58 rest on one phrase each and our own reading.

## 2026-12-03 - Tasks: follow-ups saved (CQ-42 to CQ-45, LC-19)

Recorded what the CI and Dependabot work left open: the Gradle wrapper's missing checksum, a look at the UI after the Lily theme updates, failure words per action, the dependency holds, and whether the fast local suite should run browser tests.

**Not done or not verified:** tasks only; none is started.

## 2026-12-03 - Dependabot: er7 held at 0.2.2

Pull request #20 (er7 0.2.2 to 0.4.0, lockfile only) is not taken. `hl7-2` 0.3.3, the latest, still requires er7 0.2, so the service would hold two HL7 parsers reading the same messages, and er7 0.4.0 changes behaviour. `.github/dependabot.yml` ignores er7 minor and major updates until `hl7` moves.

**Not done or not verified:** with `er7 = "0.4.0"` in `Cargo.toml` the service type-checked; its tests were not run on it, and the change was put back.

## 2026-12-03 - Dependabot updates: Gradle 9.9.3, and the Android Gradle plugin held back

Gradle's wrapper goes from 9.9.1 to 9.9.3 (#16); both Android gates passed. The Android Gradle plugin update (#17, 9.5.1 to 9.5.3) is not taken: the pinned Lily build is included in ours and uses 9.5.1, as does Lily's latest commit, and Gradle refuses two versions in one build. `.github/dependabot.yml` ignores `com.android.application` (commit 660018667) until Lily moves (MP-3).

**Not done or not verified:** no emulator or device run. The wrapper has no `distributionSha256Sum`, before or after, so the build does not check the distribution it downloads; the copy used here was checked by hand against Gradle's published SHA-256.

## 2026-12-03 - Dependabot updates: UI and service

The updates in pull requests #19 and #18, applied on `main`: 17 UI packages (SvelteKit 3.4.1, Svelte 5.59.2, Vite 8.4.0, Lily picker-bar 0.11.0, theme-picker 0.6.0 and themes 0.10.0, node-redis 6.4.0 among them) and, in the service's lockfile, jiff 1.1.0 and two TOML crates. There were no open Dependabot security alerts. Lily `theme-picker` 0.6.0 leaves its cookie off unless a name is given; the app gives one, so nothing changes until CQ-41.

**Not done or not verified:** I did not read the dependencies' diffs or release notes, and did not look at a page in a browser, so a visual change from the new Lily themes would be seen only if it broke a browser or accessibility test. The service database tests were not run locally. The Gradle 9.9.3 update (#16) is not in this entry.

## 2026-12-02 - CQ-40: a cookie over plain HTTP is an explicit opt-in

The UI sets or reads a session cookie over plain HTTP only with `EHR_ENVIRONMENT=local` and `EHR_ALLOW_INSECURE_COOKIE=1|true`. Otherwise sign-in answers 403 naming the two settings, and the hook and the proxy treat a plain-HTTP request as having no session. The opt-in set outside `local` throws at boot. The Keycloak end-to-end config and its README set both. H-025's controls note the change; its status is untouched.

**Not done or not verified:** the unit tests, `check`, `check:tests` and lint pass; I did not run Playwright (including the Keycloak config, which needs Keycloak) or the other gates. A client of the app on plain HTTP outside local, such as a staging site, now cannot sign in until it is put behind HTTPS with `EHR_TRUST_FORWARDED_PROTO`. The spec's example-compose test has no file to check. The Clinical Safety Officer has not reviewed H-025.

## 2026-12-03 - CI on main: three failing jobs fixed

CI had been red since 2026-12-02, in three jobs. **Browser tests (16, 8 tests in two themes):** they opened German, Arabic, French and Chinese pages and looked for English labels, which those locales no longer show; they now find controls by each locale's own table, with the same assertions. The bare-URL test now expects `/en-us`, the locale the test browser's `en-US` has had since it was added. **pnpm audit:** `cross-spawn` 7.0.6 to 7.1.2 in the lockfile (GHSA-ghv9-86vm-4v8m, a development dependency of eslint). **cargo deny:** RUSTSEC-2026-0620 (`curve25519-dalek` 4.1.3, AVX-512 backend) is ignored until 2027-03-01 with its reason: in 4.x that backend exists only in a nightly build, the toolchain is pinned stable, and no patched 4.x exists.

**Not done or not verified:** the RUSTSEC reasoning rests on the advisory's own text; I did not inspect a built binary, and no security reviewer has looked. `cross-spawn` 7.1.2 was a few days old when taken; I did not read its diff. The browser tests were run on macOS, not on CI's Linux image. `ci-local.sh --fast` does not run the browser tests, which is how this went unnoticed; I did not change that.

## 2026-12-03 - MP-7 (part): the search-error word in both apps

The UI's `error` key is added to both apps' English and all 51 other locales, copied from the UI's tables with the `pt-pt` swap, so every `SearchProblem` now has a word.

**Not done or not verified:** machine-written outside English and not reviewed. No screen shows it, and nothing maps `SearchProblem` to the words. The apps were not built or run on a device or simulator; only the core test gates ran.

## 2026-12-03 - Fix: a failed request no longer says "The comparison failed."

The UI's `error` text was the compare page's own sentence, and about thirty other places showed it, a failed patient search among them. `error` now says "The request failed. Do not assume that it was done, or that there is nothing to show." and the compare page keeps its words as `compareFailed`, in all 22 tables, with a `pt-pt` swap. H-002's controls note it; its status is unchanged.

**Not done or not verified:** the new sentence outside English is machine-written and not reviewed by a speaker or a clinician. I did not run Playwright or look at a page in a browser. Whether each of those places would be better with words of its own was not looked at. No Clinical Safety Officer has reviewed the hazard-log change.

## 2026-12-03 - LC-18: locale directories and sitemaps

The two directory segments under `locales/<locale>/` (`communications`, `github-discussions`) were English in all 52 locales; they are now in each language and script in the 49 non-English locales' folders (`scripts/locale-segments.tsv`), moved with `git mv`. `locales/sitemap.xml` is new (an index of the locales). Each locale's sitemap now carries hreflang alternates and is built by `scripts/generate-locale-sitemaps.py`; the gate `docs-locale-sitemaps` fails on a stale sitemap, a missing or unequal `.locale-peer-id`, an English segment, or a `README.md` that is not a symlink. `spec/locale/index.md` is new.

**Not done or not verified:** every added word is machine-written and no speaker has read it. The sitemaps point at GitHub `blob` pages, which search engines do not read as sitemaps; none was submitted. I did not re-check the six posts for dialect. The github.io site's checks (title, hero, "Translations:" line, picker, labels, a browser render of each locale) were not run, because that site is another repository. The file names (`ideas.txt` and the others) stay English, since they are GitHub's category slugs.

## 2026-12-02 - LC-17: a scan for private identifiers

`scripts/check-private-identifiers.py` scans the added lines of each commit (pre-commit hook), every tracked file (`docs-private-identifiers`, in `ci-local.sh` and a step of CI's docs job). Patterns: home paths, email addresses outside reserved example domains, RFC 1918 addresses, internal host names (`governance/private-identifiers.txt`); an allow list with a reason and a date per line; an untracked `.private-identifiers.local` for a deployment's own names. It never prints the matched text. The test seeds each rule in a scratch repository. First run: 54 matches, each reviewed and listed with a reason; none was a home path or a person's name.

**Not done or not verified:** a person's name, host name or account id that no pattern names passes; I did not scan git history or commit messages; I did not run the full `--fast` suite or CI. The check ran on the tree as it was, so the maintainer's published address is listed on purpose and no other personal detail was looked for by hand.

## 2026-12-02 - Spec: a cookie over plain HTTP is an opt-in (CQ-40), and a scan for private identifiers (LC-17)

Two rules written down, at the maintainer's request, with no code: the UI sets a session cookie without `Secure` only when `EHR_ENVIRONMENT=local` and `EHR_ALLOW_INSECURE_COOKIE` is on (UI spec, Sign-in; task CQ-40); and a public repository holds no private identifiers, with a scan before each commit, in the hook, in `ci-local.sh --fast` and in CI (`spec/local-ci.md`; task LC-17).

**Not done or not verified:** neither is built. I did not check how the UI decides today beyond reading that a non-HTTPS request gets an unprefixed cookie, and the two variable names are my proposal, not the maintainer's. The H-025 review the cookie rule calls for was not done. The tree has not been searched for private identifiers, so nothing says it is free of them, and the pattern list does not exist yet.

## 2026-12-02 - MP-6 (part): a lock that is remembered, in both mobile cores

`LockSession` in the Swift and Kotlin cores wraps `IdleLock.state` so a lock is not forgotten: the pure rule alone would read a touch on the lock screen as "active" again with no biometric check. A lock, once seen, stays until `unlock`; a touch counts only while the session is active; a sign-out is permanent, and a clock that steps back to before the last touch signs out. Eight tests per app; both test gates exited 0.

**Not done or not verified:** nothing calls it: no timer, no clock reading, no lock screen, no biometric prompt, no snapshot cover, no wipe. Which clock each platform supplies (a monotonic clock that keeps running in the background and across sleep) was not checked. No hazard-log change, because nothing a clinician sees exists yet; H-025 and H-061 will need one when the lock is wired. No UI or real-device test. GitHub CI has not run it.

## 2026-12-02 - MP-7 (part): words for the search refusals, in 52 locales in both apps

Five keys shared with the web UI (`signInRequired`, `forbidden`, `rateLimited`, `searchNothing`, `noResults`) are added to both apps' English and to all 51 other locales, copied from the UI's tables with the UI's `pt-pt` word swaps applied to the `pt-pt` table. The census now reads 18 keys, 16 shared with the UI. The shape tests in each app check 18 words per locale and that five of the new ones are not English passed off as a translation.

**Not done or not verified:** every added word is machine-written and not reviewed by a speaker or a clinician. There is no key for the search error (`SearchProblem.ERROR`): the UI's `error` means "The comparison failed.", a different thing, and an app-only key would need 51 new translations, so the error has no words yet. `resultsCapped` is not added. Nothing shows any of these words: no screen. The `pt-pt` swaps changed `signInRequired` ("Inicie sessão para continuar.") and, as far as I looked, no other of the five; the other `pt-pt` words were not read by a Portuguese speaker. The census checks key sets and English, not the copied translations, which I did not compare with the UI's one by one. CI on GitHub has not run it. No hazard-log change: nothing a clinician sees yet.

## 2026-12-02 - MP-7 (part): reading the answer to a patient search

`SearchOutcome.read(status, body)` in both cores turns the answer to `GET /api/patients` into a list or a named refusal, as the web UI's search page does: 200 with a body that reads is a list (empty only then); 401 sign in required, 403 forbidden, 429 rate limited; no answer, any other status and a 200 whose body does not read are an error, never "no patients found". `SearchOutcome.append` adds the next page below the ones shown and skips a patient already shown. Six tests in each core, run with both test gates. Spec §7 and the MP-7 task updated.

**Not done or not verified:** nothing calls it: no screen, no call, no words for the refusals in the apps' tables, no `limit` choice. Statuses were copied from the web UI's `commonProblem`, not checked against the service for this route (a 400 reads as an error). The banner at the largest text size is untested. CI on GitHub has not run it. No hazard-log change: nothing a clinician sees yet. No clinician has reviewed it.

## 2026-12-02 - MP-7 (part): following the next page of a patient search, and a Swift `+` bug

`PatientSearch.nextRequest` in both cores turns the service's `Link: </api/patients?...&cursor=...>; rel="next"` into the next request, and follows nothing else: an absolute URL, another path, a `prev` link or a target with no query gives no request. Found while testing it: the Swift `ApiRequest` left a literal `+` in a query value, which a server may read as a space (a cursor or a name would change); it now sends `%2B`, as the Kotlin core already did. Tests in both cores, both test gates run.

**Not done or not verified:** nothing calls it; no screen, no call, no `limit` choice. Whether the service's real cursor can hold `+` was not checked, and the fix was tested only on the URL text, not against the service. Other characters `URLComponents` leaves unencoded in a query (such as `/` and `?`) were not examined. CI on GitHub has not run it. No clinician has reviewed it.

## 2026-12-02 - MP-7 (part): the patient search request in both mobile cores

`PatientSearch.request` in the Swift and Kotlin cores builds `GET /api/patients` for the three searches the web UI makes (`family`, `birth_date`, `identifier` under the national number system), trimmed, with spaces and hyphens removed from the number, and returns nothing when nothing was entered. Four tests in each core, run with both test gates. Spec §7 and the MP-7 task updated.

**Not done or not verified:** nothing calls it: no search screen, no network call, no paging (`limit`, `cursor`, the `Link` header), no handling of a refusal or an empty answer, and the banner at the largest text size is untested. The digit rule is the web UI's and is not checked against the service's validation. No hazard-log change: nothing a clinician sees yet. CI on GitHub has not run it. No clinician has reviewed it.

## 2026-12-02 - MP-6 (part): the idle lock rule in both mobile cores

`IdleLock.state` in the Swift and Kotlin cores decides `active`, `locked` or `signedOut` from the session start, the last interaction and now (monotonic seconds): locked at 900 s idle, signed out at 28800 s, signed out when the clock runs backwards. `IdleLimits.managed` shortens the limits and never lengthens them. Eight tests in each core, run with both test gates. Spec §7, H-061's controls and residual and the MP-6 task say only the rule exists. H-061 stays `open`.

**Not done or not verified:** nothing calls the rule: no timer, lock screen, biometric prompt, wipe or snapshot cover, and no UI test or real-device test. That a background poll never counts as interaction is a comment, not something a test can show until an app calls the rule. Choosing the clock (monotonic across sleep) is the app's. CI on GitHub has not run it. No clinician or Clinical Safety Officer has reviewed it.

## 2026-12-02 - MP-9: a census of the mobile apps' words

`scripts/check-mobile-words.py`, run by the `docs-links` gate, fails when the iOS and Android apps have different keys, when a key documented as a UI key is missing from `strings.ts` or has different English, or when an app's 52 locales or right-to-left set differ from the UI's. I broke a key, an English value and a locale in turn and each failed it; the tree is back as it was. Spec `spec/mobile-apps/index.md` §3 item 7 now says 52 locales (it said ten) and names the check.

**Not done or not verified:** it reads source text, so it does not run the apps and does not check the translations (the apps' own tests check shape only). 11 of 13 keys are shared with the UI; two are app only. No screen tells the reader a translation is unreviewed. No speaker has reviewed any table. CI on GitHub has not run it.

## 2026-12-02 - Another session's uncommitted work is integrated

Four commits (`f91bc4c95`, `506c9853d`, `824f1dff6`, `008121f4b`) and this one commit its work: matcher (multi-word placeholder names, combining marks, `(0)` trunk digits), service (axa 0.24.2, authentication-verifier 0.9.4, fhir 4.2.5, many unit tests), UI (session, proxy, CSS), mobile edits, CI hardening (hazard-log sign-off on push to main, a test job before the release image, `cap_drop` and loopback binds in `compose.yaml`, cargo-deny denying unknown sources, Dependabot for containers and Gradle), a backup and restore runbook with a drill script, and an audit report in `doc/audits/`. I did not write this work and read only samples of the diffs. I fixed two lints it tripped in `matcher-clippy-arithmetic` (`normalize.rs`).

**Not done or not verified:** `ci-local.sh --fast` passed every gate except the one I then fixed; I re-ran that gate, matcher fmt and matcher tests by hand, not the whole run again. The service database tests, Playwright, the mobile builds, the full `--full` run and CI on GitHub were not run. The matcher change alters what the matcher decides and was not assessed against `governance/clinical-safety/hazard-log.csv`. The backup drill script was not run against a database, so no restore has been witnessed. `doc/audits/antigravity.md` is an outside audit report I did not check; its claims are unverified. No translation is reviewed.

## 2026-12-02 - tasks.md SF-8 is ticked

I checked SF-8's whole description against the files: the eight `agents/` files, `electronic-health-record-skill/SKILL.md`, `llms.txt`, `llms.json` and `scripts/generate-llms.py` exist; the generator run twice leaves no diff; `--check` exits 0; `scripts/gates/docs-llms.sh` runs it and `ci.yml` (as committed) and `ci-local.sh` call that gate.

**Not done or not verified:** the CI `docs` job has not run on this. I did not read the `agents/` files for content, only that they exist and are listed.

## 2026-12-02 - tasks.md SF-8 no longer says llms files are missing

The SF-8 line said `llms.txt`, `llms.json` and `scripts/generate-llms.py` were not built; they exist and `generate-llms.py --check` runs in the docs gate. The line now says so and points at the skills in `skills/`.

**Not done or not verified:** SF-8 is still open; I did not check the rest of its description against the files. Links, status and llms checks were run by hand and exit 0; CI was not run.

## 2026-12-02 - The skill locale check now runs in the docs gate (WL-9)

`scripts/gates/docs-links.sh` now also runs `scripts/check-skill-locales.py`. CI and `scripts/ci-local.sh` both call that gate, so the 44 translated skill files are checked there. `.github/workflows/ci.yml` was not edited, because another session has uncommitted changes in it.

**Not done or not verified:** the gate was run by hand and exits 0 (44 files, 0 problems). It was not run in CI. The check covers the shape of the files, not the quality of the translations, and it does not check the English root skill. No translation has been reviewed.

## 2026-12-02 - The root skill's reference list now matches it (WL-9)

`electronic-health-record-skill/references/README.md` still listed maintainer documents (the task queue, the plan, the hazard log). It now lists what a user needs and points to the maintainer skill for the rest.

**Not done or not verified:** only the link check and the `llms.txt` check were run, and both exit 0. `tasks.md` SF-8 still names the old skill and was not changed. No agent was run against the skill.

## 2026-12-02 - The root skill is now a short user skill (WL-9)

`electronic-health-record-skill/SKILL.md` at the repository root was a 19-line note for people who work on the repo, from the first scaffold. It is now a short skill for people who use the project: how to run it, what the product does on purpose, where to look. It points to the full user skill in `skills/electronic-health-record-skill/` and to the maintainer skill. `index.md` and `spec/locales.md` say so.

**Not done or not verified:** the root file is English only and is not translated; the 20 translations live in `skills/`. It repeats a few lines of the full skill, so the two can drift, and `scripts/check-skill-locales.py` does not check the root file. The links and `llms.txt` checks pass; no agent was run against the new skill. `electronic-health-record-skill/references/README.md` still lists maintainer documents and was not changed.

## 2026-12-02 - The Android app now shows Welsh (WL-9, unreviewed)

An emulator check found `cy-001`, `cy-ar` and `cy-gb` showing English. Cause: `HomeScreen` read `LocalConfiguration.locales`, which
Android reorders to put a language the app has Android resources for first; no library ships Welsh, so it came after `en-US` and
`Locales.negotiate` stopped at the English tag. `deviceLocale()` now reads the app's own language (Android 13 and later), then the
system list. Checked on the Pixel 10 emulator (API 37), reading the accessibility tree: `cy-GB`, `cy-AR` and `cy` show Welsh, `de-AT` and
`en-US` are unchanged. The Welsh is **machine-written and not reviewed by any speaker**.
**Not done or not verified:** the platform reads (`LocaleManager`, `Resources.getSystem()`) have no test, but the ordering is now
`Locales.fromDevice(own, system)` in `:core`, with a `LocalesTest` case (a Welsh app locale beats `[en-US, cy-GB]`); system-wide Welsh with no per-app language was not tried; Android 12 and earlier (minSdk 28) not tried; no pixels
were seen, because another session's uncommitted `FLAG_SECURE` makes screenshots black; the other 49 locales were not rerun after this change.

## 2026-12-02 - The maintainer skill in 20 other languages (WL-9, unreviewed)

`skills/electronic-health-record-maintainer-skill/SKILL.md` stays the English source and gains an "Other languages" section; the same
text is now in `skills/electronic-health-record-maintainer-skill/locales/<locale>.md`, 22 files, built like the user skill's.
`scripts/check-skill-locales.py` now checks both skills (44 files, 0 problems). All **machine-written and not reviewed by any speaker**.
**Not done or not verified:** the script checks shape, not whether the words are good or the meaning is right; four agents wrote the
files in parallel and I did not read them; the script is not in `ci-local.sh` or CI; the older `electronic-health-record-skill/` at
the repository root (19 lines, a stale note) is not translated; the frontmatter `description` is English only.

## 2026-12-01 - The user skill in 20 other languages (WL-9, unreviewed)

`skills/electronic-health-record-skill/SKILL.md` stays the English source and gains an "Other languages" section; the same text is
now in `skills/electronic-health-record-skill/locales/<locale>.md` for 20 languages, 22 files (`pt-pt` and `zh-tw` own; every
other region reads its language's `-001` file). `zh-tw` is `zh-001` converted with OpenCC `s2twp`. Commands, paths, settings and
code blocks stay English. `scripts/check-skill-locales.py` checks the shape (the files the 52 locales need, headings, rows and list
items, code blocks equal to English, every inline-code token kept, bold marks, a machine-written notice, no prose line left in
English). All **not reviewed by any speaker**. **Not done or not verified:** the script checks shape, not whether the words are good
or the meaning is right; no agent loader was run against a translated file (only `SKILL.md` is a skill, the translations are read
on request); the script is not in `ci-local.sh` or CI; the maintainer skill and the older `electronic-health-record-skill/` at the
repository root are not translated; the skill's frontmatter `description` is English only (its translation is in each file's
second notice line).

## 2026-12-01 - The Android app's words in 52 locales (WL-9, unreviewed)

`Strings` in `:core` now has 22 machine-written tables (`StringsTables.kt`), the same words as the iOS app's, and `Locales` maps a
platform language tag to one of the UI's 52 locales (`zh-tw` and `pt-pt` own, other regions read their language's). `HomeScreen`
picks the first language in the device's locale list that the app has, and lays out right to left for `ar-001`, `ar-dz`, `ar-eg`
and `ur-001`. All **not reviewed by any speaker**. **Not done or not verified:** the app was not looked at in any non-English locale
on an emulator or device, not in right-to-left, not with TalkBack in another language; "Born: …" keeps an ASCII colon in every
language; the app label stays English and there is no `res/values-*` or per-app language setting; `MainActivity.kt`, `Banner.kt`,
`ApiRequest.kt` and `app/build.gradle.kts` are untouched (another session has uncommitted changes in them); the shared contract
`spec/mobile-apps/index.md` and task MP-9 (the cross-app key census) are untouched.

## 2026-12-01 - The iOS app's words in 52 locales (WL-9, unreviewed)

`Strings` in `EHRCore` now has 22 machine-written tables (`StringsTables.swift`) and `Locales` maps a platform language tag (`fr-CA`,
`zh-Hant-TW`, `pt_PT`) to one of the UI's 52 locales; `zh-tw` and `pt-pt` have their own table, every other region reads its
language's. `HomeView` picks the person's first preferred language the app has, and lays out right to left for `ar-001`, `ar-dz`,
`ar-eg` and `ur-001`. Eleven of the thirteen words are copied from the UI's tables; `warningPrefix` and `sampleHeading` are new.
All **not reviewed by any speaker**. **Not done or not verified:** the app was not looked at in any non-English locale on a
simulator or device, not in right-to-left, and not with VoiceOver in another language; "Born: …" keeps an ASCII colon in every
language; the bundle has no per-language `.lproj` for the App Store listing or the display name "EHR (not for clinical use)", which
stays English; `App/.../ElectronicHealthRecordApp.swift` is untouched (another session has an uncommitted change in it); the shared
contract `spec/mobile-apps/index.md` and task MP-9 (the cross-app key census) are untouched, the contract also being under another
session's uncommitted edit.

## 2026-12-01 - The service's catalogue grows from 16 to 52 sentences in 52 locales (WL-9, unreviewed)

`electronic-health-record-service-with-rust/src/messages.rs` gains 36 fixed validation sentences (patient names and national number, observation value and unit, allergy fields, proxy terms, audit export, the referral queue, the photo, `already reviewed`, `already resolved`), each in all 22 tables, machine-written, **not reviewed by any speaker**. They are taken only from files no other session has uncommitted changes in; no source site was edited, because the middleware matches the exact sentence. The source-drift test now reads the domain crate too. **Not done:** the 29 error-building files with other sessions' uncommitted edits (including `src/api_error.rs`) and every sentence that carries a value (`{d:?}`, `{limit}`, a LOINC code) stay English; the sentence naming the death route (`{id}` in the path) is left out; no speaker has read any table.

## 2026-12-01 - The service answers sixteen fixed errors in 52 locales (WL-9, unreviewed)

`src/messages.rs` and `messages::translate_mw` in the service: `Accept-Language` picks a locale and a fixed error sentence
(`forbidden`, `not found`, `version conflict` and thirteen more) is answered in its words, with `Content-Language`, `Vary` and
the English in an `en` member. 22 tables for 52 locales, `zh-tw` and `pt-pt` their own, all machine-written, **not reviewed by
any speaker**. 11 unit tests, fmt, clippy `-D warnings`, doc and the error census pass. **Not done:** about 1,290 other
message sites stay English, so most errors are not yet translated; no table has been read by a speaker; the database tests,
the full suite and the Playwright run were not run; `src/api_error.rs` is untouched (another session has an uncommitted test in it).

## 2026-12-01 - The matcher's conflict words in 52 locales (WL-9, unreviewed)

`ConflictCode::message_in(locale)` in the new `src/messages.rs` gives each of the 14 conflict sentences and 3 field names in all 52 locales, with `zh-tw` and `pt-pt` having their own tables; a spec is `spec/messages.md` (new, because the matcher's `spec/index.md` has another change uncommitted). **Verified:** 5 unit tests, `cargo fmt --check`, clippy `-D warnings` and `cargo doc` with warnings denied, on the working tree as it stands, which holds other uncommitted matcher changes. **Not done / not verified:** no speaker has read any table; the full matcher suite and mutation tests were not run; `ConfigError`, `FieldScore.note` and the demo output stay English; the service does not call it; a new public API, not yet released.

## 2026-12-01 - The service's messages in 52 locales are specified, not built (WL-9)

`electronic-health-record-service-with-rust/spec/index.md` section 2b describes a message catalogue: ids with `{slot}` words, `Accept-Language` negotiation, `Content-Language`, the English words kept in an `en` member, a table for each of the 52 locales, and tests for shape and for sites that bypass it. **Not done:** no code, no catalogue, no table; about 1,300 message sites are unconverted. The first code slice must touch `src/api_error.rs`, which another change has modified and not committed, so I did not start it. **Not verified:** the count of sites is a grep, not a census. Nothing here is a translation.

## 2026-12-01 - The clinician UI gains Italian: it-001 and it-it (WL-8, unreviewed)

- `src/lib/strings.it.ts` is a full Italian table (every key of `STRINGS`), addressing the reader as "tu"; `it-001` ("Italiano") is new, and `it-it` ("Italiano - Italia") reads it with no word swaps. Both have the form, conflict, refusal and problem words and a register row (machine-written, unreviewed). With this the UI has all 52 locales.
- **Not done:** the other projects (service, matcher, both mobile apps, the skill, the github.io site). **Not verified:** no Italian speaker has read any of it, and the Playwright suite was not run. "Numero sanitario nazionale" is used rather than the Italian codice fiscale, so an Italian deployment would need its own wording.

## 2026-12-01 - The clinician UI gains Danish: da-001 (WL-8, unreviewed)

- `src/lib/strings.da.ts` is a full Danish table (every key of `STRINGS`), addressing the reader as "du"; `da-001` ("Dansk") is new, with the form, conflict, refusal and problem words and a register row (`governance/translation-review.md`). Danish has one locale in the set, so there is no regional table. Words that are the same in Danish and English ("Team", "Cookie", "Score", "weekend" and the like) are listed in `SAME_IN_LANGUAGE` in `tests/unit/i18n.test.ts`.
- **Not done:** the other language (Italian). **Not verified:** no Danish speaker has read any of it, and the Playwright suite was not run. "Nationalt sundhedsnummer" is used rather than the Danish CPR number, so a deployment in Denmark would need its own wording.

## 2026-12-01 - The clinician UI gains Urdu: ur-001 (WL-8, unreviewed)

- `src/lib/strings.ur.ts` is a full Urdu table (every key of `STRINGS`), addressing the reader as "آپ"; `ur-001` ("اردو") is new and right to left (`RTL_LOCALES`), with the form, conflict, refusal and problem words and a register row (`governance/translation-review.md`). Urdu has one locale in the set, so there is no regional table. Western digits are used, as in the other tables.
- **Not done:** the other languages (Danish, Italian); no Urdu-specific layout work beyond `dir="rtl"`. **Not verified:** no Urdu speaker has read any of it, nobody has looked at the pages in a browser (Nastaliq or Naskh font choice, mixed Latin and Urdu text such as "HL7", "CSV", "PAS", dates and `{placeholder}` order), and the Playwright suite was not run.

## 2026-12-01 - The clinician UI gains Portuguese: pt-001, pt-br and pt-pt (WL-8, unreviewed)

- `src/lib/strings.pt.ts` is a full Portuguese table (every key of `STRINGS`) in Brazilian spelling and vocabulary; `pt-001` and `pt-br` read it as it is. `pt-pt` ("Português - Portugal") reads it with a list of European word swaps in `REGION_WORDS` (for example equipa, registo, guardar, ficheiro, ecrã, separador, "iniciar sessão"). The form, conflict, refusal and problem words and the register rows (`governance/translation-review.md`) are new for all three. The cookie word and nothing else is listed in `SAME_IN_LANGUAGE`.
- **Not done:** the other languages; the form, conflict, refusal and problem words are the Brazilian ones for `pt-pt` too, and the swap list is short and was not checked against the whole table. **Not verified:** no Portuguese speaker has read any of it, nobody has looked at the pages in a browser, and the Playwright suite was not run.

## 2026-12-01 - The clinician UI gains German: de-001, de-at and de-de (WL-8, unreviewed)

- `src/lib/strings.de.ts` is a full German table (every key of `STRINGS`), addressing the reader as "Sie" and writing out both forms where a person is meant ("die Patientin oder der Patient"); `de-001` and `de-de` already existed with the access-log form only, and now read the full table, and `de-at` ("Deutsch - Österreich") is new, with the form, conflict, refusal and problem words and the register rows (`governance/translation-review.md`). Two words that German spells as English does (`tkTeam`, `version`) and the cookie are listed in `SAME_IN_LANGUAGE`. `tests/unit/i18n-server.test.ts` had used `de-001` as its example of a locale with no table; it now uses `en-gb`.
- **Not done:** the other languages; no Austrian word swaps (none made yet, for example Jänner for January or Spital for hospital). **Not verified:** no German speaker has read any of it, nobody has looked at the pages in a browser, and the Playwright suite was not run.

## 2026-12-01 - The clinician UI gains Vietnamese: vi-001 and vi-vn (WL-8, unreviewed)

- `src/lib/strings.vi.ts` is a full Vietnamese table (every key of `STRINGS`), addressing the reader as "quý vị"; `vi-vn` ("Tiếng Việt - Việt Nam") reads it and both join `LOCALES`, with the form, conflict, refusal and problem words and the register rows (`governance/translation-review.md`). One word that Vietnamese spells as English does (`privacyPlaces.cookie`) is listed in `SAME_IN_LANGUAGE`.
- **Not done:** the other languages; no Vietnam word swaps (none made yet). **Not verified:** no Vietnamese speaker has read any of it, nobody has looked at the pages in a browser (diacritics and line height included), and the Playwright suite was not run.

## 2026-12-01 - The clinician UI gains Dutch: nl-001 and nl-nl (WL-8, unreviewed)

- `src/lib/strings.nl.ts` is a full Dutch table (every key of `STRINGS`), addressing the reader as "u"; `nl-nl` ("Nederlands - Nederland") reads it and both join `LOCALES`, with the form, conflict, refusal and problem words and the register rows (`governance/translation-review.md`). Fifteen words that Dutch spells as English does (team, cookie, score, open, postcode, routine, urgent and the like) are listed in `SAME_IN_LANGUAGE`.
- **Not done:** the other languages; no Netherlands word swaps (none made yet; Belgian Dutch has no locale). **Not verified:** no Dutch speaker has read any of it, nobody has looked at the pages in a browser, and the Playwright suite was not run.

## 2026-12-01 - The clinician UI gains Swedish: sv-001 and sv-se (WL-8, unreviewed)

- `src/lib/strings.sv.ts` is a full Swedish table (every key of `STRINGS`), addressing the reader as "du" as Swedish care services do; `sv-se` ("Svenska - Sverige") reads it and both join `LOCALES`, with the form, conflict, refusal and problem words and the register rows (`governance/translation-review.md`). Eleven words that Swedish spells as English does (team, cookie, version and the like) are listed in `SAME_IN_LANGUAGE`.
- **Not done:** the other languages; no Sweden word swaps (none made yet). **Not verified:** no Swedish speaker has read any of it, nobody has looked at the pages in a browser, and the Playwright suite was not run.

## 2026-12-01 - The clinician UI gains Swahili: sw-001 and sw-tz (WL-8, unreviewed)

- `src/lib/strings.sw.ts` is a full Swahili table (every key of `STRINGS`), in a formal register; `sw-tz` ("Kiswahili - Tanzania") reads it and both join `LOCALES`, with the form, conflict, refusal and problem words and the register rows (`governance/translation-review.md`). "Braille" is written Breli; no `SAME_IN_LANGUAGE` entries were needed.
- **Not done:** the other languages; no Tanzania word swaps (none made yet). **Not verified:** no Swahili speaker has read any of it, nobody has looked at the pages in a browser, and the Playwright suite was not run.

## 2026-12-01 - The clinician UI gains Korean: ko-001 and ko-kr (WL-8, unreviewed)

- `src/lib/strings.ko.ts` is a full Korean table (every key of `STRINGS`), in the formal polite register (-습니다 / -십시오); `ko-kr` ("한국어 - 대한민국") reads it and both join `LOCALES`, with the form, conflict, refusal and problem words and the register rows (`governance/translation-review.md`). "Cookie" is written 쿠키; no `SAME_IN_LANGUAGE` entries were needed.
- **Not done:** the other languages; no Korea word swaps (none made yet). **Not verified:** no Korean speaker has read any of it, nobody has looked at the pages in a browser, and the Playwright suite was not run.

## 2026-12-01 - The clinician UI gains Japanese: ja-001 and ja-jp (WL-8, unreviewed)

- `src/lib/strings.ja.ts` is a full Japanese table (every key of `STRINGS`), in the polite (desu/masu) register; `ja-jp` ("日本語 - 日本") reads it and is added to `LOCALES`, with the form, conflict, refusal and problem words and the register rows (`governance/translation-review.md`). "Cookie" is written クッキー. `locales.test.ts` now uses `th-TH` as its example of a language the app lacks, since `ja-JP` resolves.
- **Not done:** the other languages; no Japan word swaps (none made yet). **Not verified:** no Japanese speaker has read any of it, nobody has looked at the pages in a browser, and the Playwright suite was not run.

## 2026-12-01 - The clinician UI gains Indonesian: id-001, id-id and id-my (WL-8, unreviewed)

- `src/lib/strings.id.ts` is a full Indonesian table (every key of `STRINGS`), in the formal "Anda" register; `id-id` ("Bahasa Indonesia - Indonesia") and `id-my` ("Bahasa Indonesia - Malaysia") read it and are added to `LOCALES`, with the form, conflict, refusal and problem words and the register rows (`governance/translation-review.md`). "Diagnosis" and "Braille" are the same as English (`SAME_IN_LANGUAGE`).
- **Not done:** the other languages; no Malaysia word swaps (none made yet, so `id-my` reads the same words as `id-id`; Malaysian Malay is a different language and is not covered). **Not verified:** no Indonesian speaker has read any of it, nobody has looked at the pages in a browser, and the Playwright suite was not run.

## 2026-12-01 - The clinician UI gains Bengali: bn-001, bn-bd and bn-in (WL-8, unreviewed)

- `src/lib/strings.bn.ts` is a full Bengali table (every key of `STRINGS`), in the formal "আপনি" register, with Western digits to match the numbers the pages insert; `bn-bd` ("বাংলা - বাংলাদেশ") and `bn-in` ("বাংলা - ভারত") read it and are added to `LOCALES`, with the form, conflict, refusal and problem words and the register rows (`governance/translation-review.md`).
- **Not done:** the other languages; no Bangladesh or India word swaps (none made yet, so `bn-bd` and `bn-in` read identical words). **Not verified:** no Bengali speaker has read any of it, nobody has looked at the pages in a browser, and the Playwright suite was not run.

## 2026-12-01 - The clinician UI gains Russian: ru-001, ru-ru and ru-by (WL-8, unreviewed)

- `src/lib/strings.ru.ts` is a full Russian table (every key of `STRINGS`), in the formal "вы" register; `ru-ru` ("Русский - Россия") and `ru-by` ("Русский - Беларусь") read it and are added to `LOCALES`, with the form, conflict, refusal and problem words and the register rows (`governance/translation-review.md`).
- **Not done:** the other languages; no Russia or Belarus word swaps (none made yet, so `ru-ru` and `ru-by` read identical words). **Not verified:** no Russian speaker has read any of it, and the Playwright suite was not run.

## 2026-12-01 - The clinician UI gains French: fr-001, fr-fr and fr-ca (WL-8, unreviewed)

- `src/lib/strings.fr.ts` is a full international French table (every key of `STRINGS`), in the formal "vous" register; `fr-fr` ("Français - France") and `fr-ca` ("Français - Canada") read it and are added to `LOCALES`, with the form, conflict, refusal and problem words and the register rows (`governance/translation-review.md`).
- **Not done:** the other languages; no France or Canada word swaps (none made yet, so `fr-fr` and `fr-ca` read identical words). **Not verified:** no French speaker has read any of it, and the Playwright suite was not run.

## 2026-12-01 - The clinician UI gains Spanish: es-001, es-es and es-mx (WL-8, unreviewed)

- `src/lib/strings.es.ts` is a full neutral Spanish table (every key of `STRINGS`), in the formal "usted" register; `es-es` ("Español - España") and `es-mx` ("Español - México") read it and are added to `LOCALES`, with the form, conflict, refusal and problem words and the register rows (`governance/translation-review.md`).
- **Not done:** the other languages; no Spain or Mexico word swaps (none made yet, so `es-mx` and `es-es` read identical words). **Not verified:** no Spanish speaker has read any of it, and the Playwright suite was not run.

## 2026-12-01 - The clinician UI gains Arabic: ar-001, ar-eg and ar-dz (WL-8, unreviewed)

- `src/lib/strings.ar.ts` is a full Modern Standard Arabic table (every key of `STRINGS`), in the formal register; `ar-eg` ("العربية - مصر") and `ar-dz` ("العربية - الجزائر") read it and are added to `LOCALES`. All three are in `RTL_LOCALES`, so the page is right to left in each. The form, conflict, refusal and problem words are mapped for the two regions; register rows are updated.
- **Not done:** the other languages; no Egyptian or Algerian word swaps (none made yet). **Not verified:** no Arabic speaker has read any of it, and the right-to-left layout of the new locales was not looked at by a person; the sentences built from parts in the access log may read oddly. Nothing is reviewed. The Playwright suite was not run.

## 2026-12-01 - The clinician UI gains Welsh regions: cy-gb and cy-ar (WL-8, unreviewed)

- `cy-gb` ("Cymraeg - Prydain Fawr") and `cy-ar` ("Cymraeg - Yr Ariannin") read the existing `cy-001` table and are added to `LOCALES`; the form, conflict, refusal and problem words and the register rows are added.
- **Not done:** the other languages; no regional word swaps for Welsh (none needed yet). **Not verified:** no Welsh speaker has read any of it. Nothing is reviewed. The Playwright suite was not run.

## 2026-12-01 - The clinician UI gains Hindi: hi-001, hi-in and hi-np (WL-8, unreviewed)

- `src/lib/strings.hi.ts` is a full Hindi table (every key of `STRINGS`), in the formal "आप" form; `hi-in` and `hi-np` read it and are added to `LOCALES` with the labels "हिन्दी - भारत" and "हिन्दी - नेपाल". Register rows are updated. The Hindi form, conflict, refusal and problem words already existed.
- **Not done:** the other languages. **Not verified:** a Hindi speaker has not read any of it; the sentences built from parts in the access log may read oddly. Nothing is reviewed. The Playwright suite was not run.

## 2026-12-01 - The clinician UI gains Chinese: zh-001, zh-cn and zh-tw (WL-8, unreviewed)

- `src/lib/strings.zh.ts` is a full simplified-Chinese table (every key of `STRINGS`); `zh-cn` reads it. `src/lib/strings.zhtw.ts` is the same table converted to traditional characters and Taiwan's usual words with OpenCC (`s2twp`); `zh-tw` is added to `LOCALES` with the label "中文 - 台灣", and gets its own access-log form, conflict, refusal and problem words (`src/lib/translations.ts`). Register rows are updated.
- **Not done:** the other languages. **Not verified:** a Chinese speaker has not read any of it; the `zh-tw` conversion was not read by a speaker of Taiwanese Mandarin, so some words may be the mainland's. Nothing is reviewed. The Playwright suite was not run.

## 2026-12-01 - The clinician UI starts on the 52-locale set: English variants and the regional fallback (WL-8, unreviewed)

- `baseLocale` and `REGION_WORDS` (`src/lib/locales.ts`, `src/lib/i18n.ts`): a regional locale reads its language's `-001` table with its own swapped words; the access-log form, conflict, refusal and problem words fall back the same way (`src/lib/translations.ts`). `en-gb` and `en-us` are added to `LOCALES`.
- **Not done:** the other 40 locales of the set, and a full table for every language that has none yet (`strings.<language>.ts`, plus conflict, refusal and problem words). A locale joins `LOCALES` only when its tables are complete. All machine-written; nothing is reviewed. **Not run:** the Playwright suite.
