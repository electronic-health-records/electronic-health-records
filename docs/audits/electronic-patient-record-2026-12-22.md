# The sibling project's audit of 2026-12-22

Written for the sibling Electronic Patient Record project and copied here on 2026-12-24, because comments and tests that came with its fixes name the findings. Its `AD-` numbers are written `EAD-` here. What this repository took is in [tasks.md](../../tasks.md); the text below is about the sibling as it was, not about this repository.

An engineering audit of the whole repository at `491d4dceb` (service and UI 0.3.0, domain 0.4.0, matcher 0.10.1): bugs,
mistakes, weak controls, performance and test coverage, with advice. The `EAD-` numbers name findings in this file. Nothing
was fixed, and no task was written: its `tasks.md` is unchanged.

**Verdict: keep to synthetic data. Nothing critical was found, and no finding needs an emergency change.** Seven
findings come first: three in the software a clinician uses, four in the checks that are meant to catch such faults. Three
findings are [withheld](#withheld-security-findings), because this repository is public.

## Do these first

| Finding | What | Why first |
|---|---|---|
| EAD-1 | One failed background refresh removes allergies and refusals from an open chart, and what was being typed | Safety information vanishes because of a passing network fault |
| EAD-2 | With Redis sessions, requests made at the same time as a token refresh send the old token; the chart can then clear itself as if access were lost | Same effect, in the deployment shape meant for production |
| EAD-8 | A death or a refusal of treatment dated today is refused, or stored without its date, just after midnight in summer time | A correct entry is turned away, or loses its date without anyone being told |
| EAD-3 | The nightly CI run has failed on 26 of its last 30 nights, and nobody is told. The present cause hides a misleading sentence on the chart | The only run of the real sign-in, the tutorials and the load test is not being heard |
| EAD-4 | `ci-ok` passes when a job never got a runner | A release could be made of a commit whose database tests never ran |
| EAD-5 | A hazard closed by someone not allowed to is caught once, and passes on the next push | The control that keeps closure for the Clinical Safety Officer undoes itself |
| EAD-38 | An advisory on `rusty_paseto` 0.10.1 fails `cargo deny` since 22 December. The service does not use the faulty part | The next push that touches Rust goes red until it is updated |

## How this was done

- Five reviewers (AI agents) read one area each: access control, data and background work, matcher and clinical rules, UI, and
  CI, operations and mobile. Each checked its findings against `tasks.md`, the open questions and the hazard log.
- The auditor (Claude, an AI agent) then read the source again for most findings and ran what could be run cheaply. The **Evidence** column says which:
  - **run**: reproduced by running code, a query plan, a script or from a CI log;
  - **read twice**: found by a reviewer and confirmed by a second reading of the source;
  - **read once**: found by a reviewer, not checked again. Reproduce it before fixing it.
- Test coverage was measured, not taken from the documents.
- Also run: `cargo deny`, `cargo audit`, `pnpm audit`, `shellcheck`, `ruff` and eleven of the documentation gates.

Severity is an engineer's opinion. **Hazard ratings are the Clinical Safety Officer's**; no hazard row was changed.

## Findings

### The chart and the UI

| Id | Severity | Finding | Where | Evidence |
|---|---|---|---|---|
| EAD-1 | high, clinical | `look()` runs every 60 s. Its reloads store any answer, a 503 included, and `AllergySection` and `RefusalSection` are shown only while the status is 200. So one failed refresh removes both, with any open form, and the banner says allergies could not be loaded. The summary, emergency and as-at pages keep the old data; this page does not | `src/routes/patients/[id]/+page.svelte`, `reloadAllergies`, `reloadRefusals` | read twice |
| EAD-2 | high with Redis | `accessToken()` waits for a shared refresh, then returns the token of **its own** session object. In memory that object is shared. Redis gives each request a copy, so all but the first send the expired token and get 401. If the patient read is one of them, the page clears the chart. The unit test passes one object twice, so it cannot see this | `src/lib/auth.ts`, `accessToken`; `session-backends.ts` | read twice |
| EAD-3 | medium, clinical | A clinician with no care relationship reads "Your role does not allow this." under Problems. That is untrue: the role may read problems, and emergency access would open them. It does not say that problems may exist. It is also announced as a status, which broke the nightly test | `src/lib/ProblemListSection.svelte`; introduced by `5a46e9086` | run (CI log) |
| EAD-20 | medium | If "Stay signed in" fails for any reason, a dropped connection included, the page is removed and everything typed is lost | `src/routes/+layout.svelte`, `staySignedIn` | read twice |
| EAD-21 | medium, clinical | Nothing watches the end of emergency access. Vital signs, problems and results stay on screen after it ends, beside "open until" a time that has passed | `patients/[id]/+page.svelte`, `glassUntil` | read twice |
| EAD-22 | medium, clinical | The access page's banner says "Checking…" for allergies and refusals for ever, and shows no recorded death, because the page never loads them | `patients/[id]/access/+page.svelte` | read twice |
| EAD-23 | low | After a reload, the first reads seem to go out before the chosen purpose is set, so they are audited as operations | `+layout.svelte`, `api.ts` | read twice; the order was not observed |
| EAD-24 | low | Ending a relationship, or changing a consent, sends the reason typed in the "add" form for another entry | `patients/[id]/access/+page.svelte` | read twice |

### The HL7 feed

| Id | Severity | Finding | Where | Evidence |
|---|---|---|---|---|
| EAD-6 | medium, clinical | PID-8 of `U`, `A` or `N` becomes "unknown" and overwrites a recorded sex. The feed's own rule is that an update never blanks a field | `src/adt_feed.rs`, `merge_update`; `interop/hl7_adt.rs`, `sex` | read twice |
| EAD-7 | medium, clinical | A message with the number of a record that was merged away finds nobody, because the lookup leaves merged records out. Usually it is then refused as a possible duplicate, for every later message. If the details differ enough, a third record is created | `src/patients_store.rs`, `holders` | read twice; the third record is reasoned, not run |
| EAD-10 | medium, clinical | A message dated in the future is applied and its time kept for ever. Every correctly dated update for that patient is then refused as out of order, and the table is append-only, so nobody can repair it | `src/adt_feed.rs`, `newer_applied` | read twice |
| EAD-11 | medium | A message that can never be stored (a NUL character) is answered "send again" and not queued, so a sender that waits its turn repeats it for ever. One that is not UTF-8 closes the connection with no answer, audit row or queue entry. Feed health can stay "healthy" | `src/mllp.rs`; `src/feed_queue.rs` | read twice |
| EAD-32 | low, privacy | An impossible birth date in digits (`19809999`) is quoted back in the queue's reasons and in `MSA-3`, which are documented as holding no patient data | `src/patients_store.rs`, `validate_coded` | read twice |
| EAD-33 | low | A race: a "nothing to change" message does not check the version, so with two connections an older address can win. Also, a peer that never reads its answer, or sends a byte a minute, holds one of the eight connections | `src/adt_feed.rs`, `Plan::Nothing`; `src/mllp.rs` | read twice |

### Access, privacy and audit

| Id | Severity | Finding | Where | Evidence |
|---|---|---|---|---|
| EAD-15 | medium | Five kinds of change on a merged chart are audited against the old record only, so the open chart's access log does not show them | `treatment_refusals.rs`, `asking_now.rs`, `decision_ability.rs`, `speakers.rs`, `implants.rs` | read twice |
| EAD-16 | low | `GET /api/me/patients` shows full identities and writes one row with no patient, so a patient's log does not show that a proxy looked | `src/controllers/me.rs` | read twice |
| EAD-17 | low | The consent list on a surviving record leaves out refusals made on a record merged into it, though they are enforced | `src/controllers/consents.rs`, `list` | read twice |
| EAD-18 | low | Some refused operations leave no audit row, such as trying to review one's own emergency access | `break_glass.rs`, `referral_queue.rs`, `tasks.rs`, `feed.rs`, `fhir.rs` | read twice (not `fhir.rs`) |
| EAD-19 | medium | Checking the audit chain against a saved checkpoint that has since been archived reports tampering on an intact chain. The runbook tells auditors to keep checkpoints. A check that overlaps the archive job may do the same | `src/audit.rs`, `verify_against` | read twice; the overlap was not run |

### Dates and clinical rules

| Id | Severity | Finding | Where | Evidence |
|---|---|---|---|---|
| EAD-8 | medium, clinical | "Not in the future" is judged by the UTC day. At 00:30 in London in July, a death dated today is refused; the feed stores it with no date and says the date could not be read. Refusals of treatment do the same. The rest of the service uses the site's day | `electronic-health-record-domain/src/death.rs`, `check_date`; `controllers/treatment_refusals.rs`, `prepared` | run (death); read twice (refusal) |
| EAD-9 | medium, clinical | Consents and care relationships start and end by the UTC day. In Auckland, a refusal of disclosure starting today is not in force until 13:00 | `domain/src/consent.rs`, `in_period` | read twice |
| EAD-25 | medium, clinical | A final result can be replaced by another marked `final`. The code's own documentation says only amended, corrected or entered in error may follow | `domain/src/results.rs`, `change_refusal` | run |
| EAD-26 | medium, clinical | One blood sample entered twice with different times counts as two collections that agree. No screen shows this yet | `domain/src/typing.rs`, `agreement` | read twice |
| EAD-27 | low | `2026-9-1` is accepted as a day, stored as typed, and compared as text, so a disclosure's review day can come up months late. Only API clients can do this; the UI sends a proper date | `domain/src/clock.rs`, `parse_day` | run |
| EAD-28 | low | Six validators refuse "Now" from a computer whose clock is a minute or more fast; others allow five minutes | `treatment_refusal.rs`, `asking_now.rs`, `decision_ability.rs` and others | read twice |
| EAD-29 | low, clinical | O'Brien and OBrien score 0.79, Yıldız and Yildiz 0.80, Đặng and Dang 0.83: all under the 0.85 minimum. This sends pairs to review; it does not link the wrong people | matcher `src/engine.rs`, `src/normalize.rs` | run |

### Performance

| Id | Severity | Finding | Evidence |
|---|---|---|---|
| EAD-12 | medium | Seven `*_current` views (refusals of treatment, decision ability, asking now, declined refusals, speakers, disclosures, implants) use `DISTINCT ON`, so reading one patient builds the current version of **every** patient's records first. [The persistence spec](../../spec/10-persistence.md) forbids this, and CQ-9 fixed it once: the test that guards it has a fixed list of ten views. `result_signoffs` also has no index on the patient | run: `EXPLAIN` scans the whole table for `disclosure_current` and `treatment_refusal_current`, and seeks an index for `allergy_current` |

Known and still open, not repeated as new: the single lock on the audit chain (CQ-18), and the reminder and registration
measurements (AC-12).

### CI, release and operations

| Id | Severity | Finding | Where | Evidence |
|---|---|---|---|---|
| EAD-3 | high | 26 of the last 30 nightly runs failed, for changing reasons: the load test, advisories, no macOS runner, then the sign-in test on 19, 20, 21 and 22 December. A push does not run those jobs, so `main` looks green. While this lasts, `v0.3.0` cannot be tagged on `491d4dceb`: its newest `ci-ok` is the nightly's failure | `.github/workflows/ci.yml` | run (CI history) |
| EAD-4 | high | `ci-ok` refuses only `failure` and `cancelled`. A job that never gets a runner is `abandoned`, which passes. Seen on 16 and 18 December with the iOS job. The release check reads only `ci-ok` | `ci.yml`, `ci-ok` | run (CI log) |
| EAD-5 | high | The sign-off job compares with the push before, not with the last commit that passed. The next push has the bad closure in its base, so it passes. If the base cannot be read, the check is skipped | `ci.yml`, `hazard-signoff`; `scripts/check-hazard-log.py` | run (throwaway clone) |
| EAD-30 | medium | The public image tag does not wait for the FHIR conformance job | `release.yml`, `promote` | read twice |
| EAD-31 | medium | No alert fires when the service is down or answers with errors. If it stops, the feed's critical alert clears, because its figure disappears | `operations/monitoring/alerts.yml` | read twice |
| EAD-36 | medium | `main` has no branch protection and no rulesets, so `ci-ok` only advises. Dependabot alerts are switched off. 45 code scanning alerts are open and untriaged, 13 of them marked critical: 39 are in test code, 1 in a load script and 5 in the product. The 5 were read and look like false alarms: 4 parse a request body as plain JSON, and 1 is a buffer filled with random bytes before use | GitHub settings; `exports.rs`, `controllers/fhir.rs`, `interop/fhir_patient.rs` | run (GitHub API); read once |
| EAD-38 | medium | [RUSTSEC-2026-0714](https://rustsec.org/advisories/RUSTSEC-2026-0714): `rusty_paseto` before 0.10.2 can skip claim checks. It comes in through `authentication-verifier` 0.10.0, which uses only the signature check and compares issuer, audience and times itself, so the fault is not reached. `cargo deny` failed on it in the nightly run of 22 December. 0.10.2 was published on 2026-12-20 at 22:32 UTC, so the two-day wait ends on 22 December at that hour. The ignore for RUSTSEC-2026-0543 no longer matches anything in that check | `Cargo.lock`; `deny.toml` | run (CI log); read once |

### Small ones (EAD-34)

Each was read twice unless it says otherwise.

- Emergency access reviewed as inappropriate goes on working until it runs out, and asking again returns the same grant.
- FHIR `Device/{id}` says "not found" for an id in capitals; `Condition/{id}` does not.
- A time of death written without a `T` is given to the matcher as unusable.
- Two approved task rules on one source could deadlock with a person closing a task, because an audit row is written between two changes.
- The UI container does not handle `SIGTERM`, so a stop waits, then cuts off requests.
- Two comments about the proxy header, and a sentence in the UI spec about the compose file, are out of date (read once).
- `vite.config.ts` names a test file, `security-headers.spec.ts`, that does not exist.

### Withheld security findings

[SECURITY.md](../../SECURITY.md) asks that a vulnerability is never described in a public commit before it is fixed. Three
findings match its scope, so only the number, area and severity are here. The maintainer has the rest.

| Id | Severity | Area |
|---|---|---|
| EAD-13 | medium, privacy | Service: patient refusals of disclosure |
| EAD-14 | medium, privacy | Service: the list of disclosures |
| EAD-37 | low | UI: sessions |

## Test coverage

All tests that ran passed: 146 in the matcher's main suite, 934 in the UI, and in the service 838 unit, 145 integration and
357 database tests. **The matcher and the service are below 99 percent of lines. The UI is above it, but only for the files it
measures** (EAD-35, medium).

| Part | Lines | Other measures | Floor in CI | To reach 99 percent |
|---|---|---|---|---|
| Matcher | **98.54** (1,144 of 1,161) | functions 100 | 95 | 6 more lines; 14 of the 17 missed are in `src/normalize.rs` |
| Service with domain crate, all tests | **96.99** (52,168 of 53,786) | functions 95.29 | none | about 1,080 more lines |
| - domain crate alone | 99.48 (12,743 of 12,810) | | none | reached |
| - service crate alone | 96.21 (39,425 of 40,976) | | none | 106 of 122 files are below 99 |
| Service with domain crate, unit tests only (CI, 20 December) | 58.64 (31,530 of 53,771) | | 50 | the wrong measure to aim at |
| UI, `src/lib/**/*.ts` only | **99.23** (1,956 of 1,971) | branches 95.36 | lines 90, branches 84 | reached for lines |

What the figures hide:

- **The service's real figure is not guarded.** CI measures only unit tests. The database tests, which cover most of the code,
  could lose coverage and nothing would fail.
- **The UI figure leaves out the screens.** 66 Svelte files, about 13,300 lines, are not measured. Browser tests exercise them,
  but nobody knows how much. EAD-1, EAD-3 and EAD-20 to EAD-22 are all in those files.
- **The Rust figures count the unit tests' own lines**, so the share of product code covered is somewhat lower.
- **99 percent alone would not find these faults.** Several are in lines that tests already run with a case that cannot show
  the fault, such as EAD-2 (one shared session object) and EAD-8 (a clock at noon UTC).

Where the service misses most: `controllers/fhir.rs` (91 lines), `exports.rs` (71; 84 percent), `adt_feed.rs` (62), `mllp.rs`
(53), `app.rs` (48; 84 percent). The lowest is `crypto.rs` (81 percent, 22 lines), the TLS provider. Start with `exports.rs`: it
encrypts and expires exported files.

**Advice.** Add a floor to the database job at 96 percent for the service and domain crate together. Raise the others to about a
point under today: matcher 97, UI lines 98 and branches 94, unit tests 57. Then raise the service floor as `exports.rs`,
`crypto.rs`, `app.rs` and the feed gain tests. Measure the Svelte files before setting them a target. Not run here: the seven
FHIR validator tests, the browser tests and the mobile apps' coverage.

## Known problems, confirmed still there

Not new, listed so that this page is not read as the whole picture: AC-4 (a wholly different given name can still be linked
with a shared number; waits for the Clinical Safety Officer), OF-1 (vital signs are sent with no idempotency key, so a
retry can record a reading twice), CQ-23 (actions and tools not pinned), OQ-VC1 (who may read the list of disclosures),
and the exceptions for RUSTSEC-2026-0543 and RUSTSEC-2026-0620. Both exceptions are reasoned and dated; `cargo audit`
still reports the second, which affects only nightly builds.

## Found sound

- **Access control:** routes deny by default; consent is applied across merged records in both directions; emergency access does not lift a refusal.
- **Append-only:** the clinical and audit tables in all 60 migrations have triggers against update, delete and truncate; a write and its audit row share a transaction.
- **Identity:** number checks, symmetry, missing evidence and temporary identities in the matcher; the registration and merge locks.
- **UI:** sign-in, cookies, the origin check, the wrong-patient guards and late answers.
- **Delivery:** least-privilege workflow tokens, publishing by digest, read-only containers, and local gates that count a skip as a failure.
- **Supply chain:** `cargo deny` passed for the matcher and `pnpm audit` finds nothing. For the service it passed until EAD-38 was published. The eleven documentation gates run here pass.

## Advice

1. **Make the checks trustworthy first** (EAD-38, EAD-3, EAD-4, EAD-5). They are small, and every later fix relies on them. EAD-38 is `cargo update -p rusty_paseto`, once the two-day wait is over.
2. **Then the open chart** (EAD-1, EAD-2, EAD-20 to EAD-22). One rule covers most of it: a failed background read never removes what was read before; it says that it may be old.
3. **Then one rule for "today"** (EAD-8, EAD-27, EAD-28). One helper for "not in the future", which uses the site's day and one allowance, and a census that fails on any other way. EAD-9 is the same fault, but waits for OQ-TZ1.
4. **Then the feed** (EAD-6, EAD-7, EAD-10, EAD-11), before any real sender is connected.
5. **Then privacy and audit** (EAD-13 to EAD-19, EAD-37). EAD-13 needs a decision by the clinical and privacy leads first.
6. **EAD-12 before any large data set.** It is one migration, and a test that finds the views by itself.
7. **Prefer censuses to lists.** Four findings are earlier fixes that a fixed list or a single case let slip: EAD-12, EAD-15, EAD-32 and EAD-33.

## Not done, not verified

- No code was changed and no finding was fixed. No hazard row was added for the findings marked clinical; that is still to do.
- Findings marked "read once" were not checked a second time. No finding was reproduced against a running service with a browser.
- Not examined, or only in part: `exports.rs`, `openapi.rs`, several stores (speakers, decision ability, asking now, implants, assessments, aggregates) beyond their queries, axa's own code, `SpeakersSection` and `DisclosuresSection`, translations, colour contrast, printing, the load and generator scripts, and most mobile tests.
- Clinical thresholds were compared with this repository's own specification, not with their publications.
- No mutation testing was run. No clinician, Clinical Safety Officer or security assessor took part.

## Fixed since

What was done and not done for each is in [CHANGELOG.md](../../CHANGELOG.md).

- EAD-38: rusty_paseto 0.10.2 (RUSTSEC-2026-0714, EAD-38).
- EAD-3 (reporting), EAD-4, EAD-5, EAD-30: CI answers that can be trusted (EAD-3 in part, EAD-4, EAD-5, EAD-30).
- EAD-1: A failed look no longer takes allergies off an open chart (EAD-1).
- EAD-21: An open chart stops showing what emergency access opened when it ends (EAD-21).
- EAD-2, EAD-37: Requests that share a token refresh all get the new token (EAD-2).
- EAD-20: A failed "Stay signed in" no longer throws the page away (EAD-20).
- EAD-3: A refused problem list says what is true, and the sign-in test looks for one message (EAD-3).
- EAD-22, EAD-23, EAD-24: The access page shows the whole banner and asks its own reasons; the first reads carry the purpose (EAD-22, EAD-23, EAD-24).
- EAD-8, EAD-27, EAD-28, part of EAD-34: "Not in the future" is judged by the day at the site, with one allowance for a fast clock (EAD-8, EAD-27, EAD-28).
- EAD-25: A final result is followed only by an amended, corrected or withdrawn one (EAD-25).
- EAD-26: One blood sample entered twice is one collection (EAD-26).
- EAD-31: An alert when the service is down, is not watched, or answers with errors (EAD-31).
- EAD-29: One family name written two ways matches fully (EAD-29, matcher).
- EAD-26: A type that the lint gate asks for (EAD-26 follow-up).
- EAD-6, EAD-7, EAD-10, EAD-11, EAD-32, EAD-33: The HL7 feed keeps what it cannot store, and trusts neither a far-off time nor a merged number (EAD-6, EAD-7, EAD-10, EAD-11, EAD-32, EAD-33).
- EAD-13, EAD-14: What a refusal of disclosure closes is not given out by the answer to a write, nor untold disclosures to the person themself (EAD-13, EAD-14).
- EAD-15, EAD-16, EAD-18, part of EAD-34: The audit trail names the opened chart, each patient shown, and each try that found nothing (EAD-15, EAD-16, EAD-18, part of EAD-34).
- EAD-17: The access page lists the refusals that came with a merged record (EAD-17).
- EAD-19: A checkpoint whose row is archived during the check is not called tampering (EAD-19).
- EAD-12: Seven more current views are read through an index (EAD-12).
- EAD-34: The clinician UI's container stops cleanly, and three notes are corrected (EAD-34).
- EAD-35: Coverage floors sit under what is measured, and the service's counts every test (EAD-35).
- EAD-13: The label census counts the decision that cuts a write's answer (EAD-13 follow-up).
- EAD-9: A consent and a care relationship start and end by the day where the practitioner says (EAD-9).
- EAD-13: A refusal of disclosure stops writes too, decided by the maintainer, so the layer that cut a write's answer is gone.
- EAD-13: The same day the maintainer decided otherwise after the legal research: a refusal closes reading and not writing, and the layer is back and covers `/fhir`.
- EAD-36: `main` asks for `ci-ok`, Dependabot alerts are on, and the 45 code scanning alerts are triaged (EAD-36).
