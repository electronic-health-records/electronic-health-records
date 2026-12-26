# OpenEMR rewrite in Rust (`openemr-rust`): lessons for this project

Read 2026-12-21 from a local checkout of `openemr-rust/openemr-rust` at commit `38dd9ea` (2026-12-07; fourteen commits over three days): the README, `plan.md`, `tasks.md` (the handoff and the pitfalls), `spec/audit.md`, `spec/migration/index.md`, the two Codex audits under `docs/audits/codex/`, and a listing of the crates. No code was built or run, no test was executed, and none of the figures below was re-measured: they are the repository's own claims. Not affiliated with, or endorsed by, the OpenEMR project.

## What it is

A research rewrite of OpenEMR 8.6.0 (PHP, MySQL) in Rust on Axum, Axa and sqlx over PostgreSQL 19, with a SvelteKit 3 web app. It states that it is not certified, not in production and not for real patient data. By my count of its `.rs` files it has about 49,000 lines of Rust across seven crates: a generator that turns OpenEMR's `database.sql` into PostgreSQL migrations, an importer with a verifier (`openemr-migrate`), OpenEMR-compatible password hashing, an OAuth 2 server, and the standard REST API (about 100 routes named, many built), replayed against about 600 answers recorded from a running PHP OpenEMR (the "golden" suite). It has no FHIR, billing or portal yet.

It is the same maintainer's second project of this kind and takes the method of `openehr-rust` (specification first, a register of known gaps, "a tick means verified"). It differs from this project in aim: **parity with one existing product**, measured against a recorded oracle, where this project builds a record to its own specification for a UK setting.

## Advice in brief

1. **Do not depend on it, and do not copy from it.** It is licensed GPL-3.0-or-later because it reproduces OpenEMR's code, schema and behaviour. This repository is offered under a choice of licences. Take ideas and audit findings only; never its code, its vendored `database.sql`, or its recorded responses (ER-1).
2. **Take its audit, not its architecture.** Its two audits found real defects in the parts that are easy to leave out of a happy-path build: an importer, a verifier, a report, a cleanup path, a test fixture and a replay loop. This project has none of those tools yet, but has the same kinds of code elsewhere (the HL7 feed, exports, document files, registration), so the findings are tests to write here (ER-4 to ER-7, ER-10, ER-12).
3. **Take the small, measured things now:** refuse a weak database connection in production (ER-2), pin container images by digest (ER-8) and optimise the crypto crates in the test profile (ER-9).
4. **Decide on a migration path from OpenEMR only when someone asks.** If a site wants it, a FHIR Bulk Data import is cheaper and safer than reading a MySQL schema (ER-3).

## What was found, and what to do

| Their finding or practice | Here | Advice | Task |
|---|---|---|---|
| Axa accepted `sslmode=require` and `verify-ca`, which do not check the server's name; they refuse anything but `verify-full` in production (their `W-02`, `OS1.4`) | The production-readiness page says to set `verify-full`; it did accept the others (`axa` does); the service now refuses them (2026-12-22) | Done | ER-2 |
| An import deleted a target-only row, silently skipped a source column the target lacked, and its verifier repeated the omission because both read the same column list | We have no importer. The HL7 feed and any bulk tool will be the same kind of code | Write the rules before the first importer: compare the real source inventory with the mapping, refuse an unmapped column by name, and give the verifier a different source of truth | ER-4 |
| `max(pid)+1` then insert: two registrations could choose the same number, and the registry row was a separate write | Registration holds one transaction lock (AC-12); a **test of two simultaneous registrations was not checked** | Add the concurrent test; one transaction for the patient and every identifier row | ER-5 |
| A document upload wrote the file, committed the row, then deleted the file when a later statement failed | The record writes no file: exports and photographs are rows. The care pathway's bulk jobs do, and left a file when the row was refused; fixed (2026-12-26) | Done | ER-6 |
| A replay loop `continue`d when a recorded answer could not be read, so coverage could vanish without a failure | Feature files, HL7 samples, load results, FHIR validator cases and the hostile-input tests could each pass something over in silence; they no longer do (2026-12-26) | Done | ER-7 |
| The oracle image tag `openemr/openemr:8.6.0` had moved: it was the development build at a later schema | `compose.yaml` names images by tag (PostgreSQL 19, Redis, Keycloak 26.8.3) | Pin by digest, and let Dependabot move the digest | ER-8 |
| Optimising one key-handling crate in the test profile cut a test binary from 70.8 s to 30.2 s (median of three) | No `profile.test` override in the service `Cargo.toml` | Measure which dependencies dominate our test time, then optimise those | ER-9 |
| The migration report printed the database password, because `redact` hid the authority password but kept the query string | Not checked | Allow-list what is shown, and assert that captured output holds none of a set of synthetic secrets | ER-10 |
| MySQL's default collation ignores case and accents; PostgreSQL's does not, so a search ported as written finds fewer patients | Candidate search finds records sharing a family name, birth date or identifier (H-002); how it treats case and accents was **not checked** | Specify and test it. A missed patient is a duplicate record | ER-11 |
| `0000-00-00` stored by an upstream route in a NOT NULL date column stops an import; zero dates become NULL plus a count, never an epoch | In the HL7 feed zeros for a birth date refused the whole message, and zeros for a date of death reported a death; fixed (2026-12-26) | Done: a date in the year 0000 is absent with a reason and counted. The maintainer decided that no other date is a placeholder ([5.3.3](../../05-domain-model.md)) | ER-12 |
| ONC's Inferno as the test for FHIR and SMART | The facade is checked with the FHIR validator only | Try the generic kits (SMART, Bulk Data) once IO-4 exists; US Core profiles do not apply | ER-13 |
| Parity ladder: specified, implemented, parity-tested, certified-tested | Our status page counts tests and tasks | Not adopted; the FHIR validator and a later Inferno run are the rungs we can state | none |
| `ring` installed by Axa as the process-wide TLS provider, so no post-quantum key exchange (their `W-01`) | The same finding is HO-7 here | Both projects wait on Axa; no new task | HO-7 |
| A separate audit register (`W-nn`) where a finding is never deleted | Audits are moved into `tasks.md` and the hazard log | Not adopted | none |

## Found in this repository while comparing

Nothing was changed. Four things I could not confirm from here and have written as checks: whether the service refuses a database connection without name verification in production (ER-2); how name search treats case and accents (ER-11); whether two simultaneous registrations are tested (ER-5); and whether any log or report prints a credential held in the query part of a database URL (ER-10).

## What they would do that this project will not

Pixel parity, ONC certification, a US billing and X12 stack, MySQL as a source database in the first release, and an OpenEMR-compatible API. This project's record, consent, audit and append-only versions are further along than theirs; theirs is further along in a tested way to move a whole existing site's data.

## Not done, not verified

No code of theirs was run, no test or CI run was read, and nothing was measured. The 600 golden answers (602 standard-API and 26 OAuth cases) and the 70.8 s to 30.2 s test time are their reports; the 49,000 lines is my count. The licence reading is mine, not legal advice. No customer was asked whether anyone wants to move from OpenEMR (OQ-ER1). No clinician or Clinical Safety Officer reviewed any of this, and no hazard row was changed.
