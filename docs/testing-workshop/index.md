# Testing workshop

Five hands-on labs, about two hours, for a contributor who will change this code. Each lab runs a kind of test the
project relies on, shows it catching something, and says what it does not prove. The strategy is in
[testing strategy](../../spec/11-testing-strategy.md); what each gate proves is in
[`agents/testing.md`](../../agents/testing.md). **Not for clinical use.** Every lab uses made-up data.

Run as written on 2026-12-13 on macOS: each command and each answer below was taken from a run. **Not tried:** Linux,
Windows, or by a newcomer.

## What you need

Git, Rust (the toolchain in `rust-toolchain.toml` installs itself), Node 26 and pnpm for lab 5, and Podman for lab 4.
Start at the repository root. The first build takes several minutes.

## Lab 1: a test that says what "missing" means (matcher, 20 minutes)

The matcher decides whether two records are the same person. A missing field must never count as agreement
([Rust patterns, 1](../learning/rust-healthcare.md)). Write a test that holds that for the birth date.

1. Create `electronic-patient-record-matcher-with-rust/tests/main/workshop.rs`:

   ```rust
   use electronic_patient_record_matcher::*;

   #[test]
   fn a_missing_birth_date_is_not_agreement() {
       let ann = |birth_date: Option<&str>| Patient {
           names: vec![HumanName {
               family: Some("Example".into()),
               given: vec!["Ann".into()],
           }],
           birth_date: birth_date.map(Into::into),
           ..Default::default()
       };
       let result = MatchingEngine::default().compare(&ann(Some("1980-03-14")), &ann(None));
       let birth = result.fields.iter().find(|f| f.field == "birth_date").unwrap();
       assert_eq!(birth.similarity, None, "{}", birth.note);
       assert_ne!(result.decision, Decision::AutoLink);
   }
   ```

2. Add it to the test binary: in `tests/main.rs`, add `#[path = "main/workshop.rs"] mod workshop;` beside the
   other modules. All integration tests are one binary, so it builds once.
3. Run it, from `electronic-patient-record-matcher-with-rust`:

   ```sh
   cargo test --test main workshop
   ```

   ```text
   test workshop::a_missing_birth_date_is_not_agreement ... ok
   ```

4. **Make it fail.** A test you have not seen fail may test nothing. Change `None` in the assertion to `Some(0.0)`
   and run it again; read the message, then put it back.

**What it does not prove:** that the matcher's thresholds are clinically right. Delete `workshop.rs` and its line in
`main.rs` when you are done.

## Lab 2: rules tested without a database (10 minutes)

The rules that are plain functions (policy, consent, results, packs and more) are in the domain crate, which has no
database or web framework, so their tests take seconds. From `electronic-patient-record-service-with-rust`:

```sh
cargo test -p electronic-patient-record-domain
```

```text
test result: ok. 366 passed; 0 failed; …
```

The count grows as rules are added. Pick one test name from the output, find it with `grep -rn`, and read what it
pins. Each one is named as a sentence about behaviour (`statuses_move_forward_only_and_a_change_needs_a_reason`),
so a failure reads as the rule that broke.

**What it does not prove:** that a route uses the rule, or that the rule is the clinical one.

## Lab 3: a census test catches what a review would miss (20 minutes)

Building SQL with `format!` is allowed only where a person has checked that nothing from a request reaches the text.
`tests/built_sql_census.rs` counts every `AssertSqlSafe(` per file and fails on a change, so a new one cannot slip in
unread ([why](../../docs/security/built-sql.md)).

1. Plant one. From `electronic-patient-record-service-with-rust`, add a line to the end of `src/audit.rs`:

   ```rust
   // AssertSqlSafe(
   ```

2. Run the census:

   ```sh
   cargo test --test main built_sql_census
   ```

   ```text
   assertion `left == right` failed: built SQL changed: read each new AssertSqlSafe call (docs/security/built-sql.md), then update REVIEWED
   …
   test result: FAILED. 0 passed; 1 failed; …
   ```

   The two maps differ at `"src/audit.rs": 7` against `6`. The census reads text, so even a comment counts: it is
   crude on purpose, and a false alarm costs one look.

3. Remove the line and run it again: `test result: ok. 1 passed`.

**The rule:** never raise a count to get green without reading the new use (`AGENTS.md`). Other censuses work the
same way: `error_census`, `fhir_census`, `grief_census`, `risk_field_census`.

## Lab 4: a test that needs PostgreSQL (20 minutes)

Some rules live in the database: the audit trail refuses `UPDATE` and `DELETE` by trigger. Those tests are
`#[ignore]` and run only when asked, against a database you give them. Use a new database each time: one left over
from earlier runs makes unrelated tests fail.

1. Start the test database (ports 5432 and 6379 are often taken, so these are moved):

   ```sh
   TEST_DB_PORT=5543 TEST_REDIS_PORT=6390 podman compose -f electronic-patient-record-service-with-rust/compose.test.yaml up -d --wait
   ```

2. Make a fresh database and run the audit tests against it:

   ```sh
   DB=epr_workshop_$(date +%s)_test
   psql postgres://loco:loco@127.0.0.1:5543/postgres -c "CREATE DATABASE $DB"
   cd electronic-patient-record-service-with-rust
   DB_URL=postgres://loco:loco@127.0.0.1:5543/$DB cargo test --test main audit_immutable:: -- --ignored --test-threads=1
   ```

   ```text
   test audit_immutable::audit_action_must_be_a_fhir_audit_action ... ok
   test audit_immutable::audit_events_are_append_only ... ok
   ```

3. Read `tests/audit_immutable.rs`: it tries to change a row and expects the database to refuse. That is a test of
   the guard, not of the code that writes.

The full database suite is `sh scripts/gates/service-database.sh` (about two minutes warm). Drop your database when
done: `psql … -c "DROP DATABASE $DB"`.

## Lab 5: the interface, without a browser and with one (20 minutes)

From `electronic-patient-record-ui-with-svelte`, after `pnpm install`:

```sh
pnpm exec vitest run tests/unit/photo-metadata.test.ts
```

```text
Tests  13 passed (13)
```

These tests feed real photo files (`tests/fixtures/`) through the code that strips a photo's location and camera
details before upload, byte by byte. Then run the browser tests, which also check every page with axe for
accessibility faults (another project may hold port 4173, so this one is moved):

```sh
PW_PORT=4183 CI=true pnpm exec playwright test
```

**What it does not prove:** that a clinician can use the page. Automatic checks such as axe find only some
accessibility faults; the rest need people.

## After the labs

- Run the gates before a push: `sh scripts/ci-local.sh --fast` ([local CI](../../spec/local-ci.md)).
- Mutation: break a rule and watch a test fail, as in lab 1 step 4 and in [Rust patterns, 2](../learning/rust-healthcare.md).
- Golden files (`tests/golden/`) and fuzz targets (`fuzz/`) in the service are the next kinds to read.

## Not done, not verified

Labs 1 to 4 and lab 5's unit tests were run as written on 2026-12-13, lab 4 against an existing test container on
port 5543 (step 1 was not run then). Lab 5's Playwright run was not run for this page. Lab 1 step 4 was not run. The
times are guesses, and no newcomer has tried the workshop.
