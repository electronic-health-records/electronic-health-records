# Mutation testing

A mutation run changes the code one small way at a time (a `<` becomes `<=`, a match arm is deleted, a function
returns a constant) and runs the tests against each change. A change the tests do not notice is a **missed** mutant:
behaviour no test pins. The completed reviews below distinguish added tests from changes that remain.
The [service results](#service-results-2026-12-28-ho-20) list the original
misses separately from the repeats.

**How to run:** `sh scripts/mutants.sh matcher` or `sh scripts/mutants.sh service` (cargo-mutants, with
cargo-nextest to run the tests, so a test that a mutant makes hang is killed; the examined files
are each crate's `.cargo/mutants.toml`, chosen by hazard weight); `sh scripts/mutants.sh domain` does every file of the
domain crate with that crate's own tests, in about 40 minutes; `--in-diff main` tests only the lines a branch
changed; `sh scripts/mutants.sh modules` does the small rule libraries, all of them in about eleven minutes. Not a CI gate: a full service run takes hours, and a scheduled run was declined (PR-8). Run it before a release
and after changing an examined file.

## Service test targets (HO-20)

Run `sh electronic-health-record-service-with-rust/tests/mutation-targets.sh` to check the
service configuration on a temporary crate. It has one library mutation and an integration
target that fails to compile if Cargo builds it. The library test must catch the mutation.

With cargo-mutants 27.1.0, `additional_cargo_test_args` sent `--lib` only to the final
test command. The preceding `cargo test --no-run` still built the integration targets
for every mutation. The probe failed at that build. With `additional_cargo_args` both
commands take `--lib`, and the probe caught its one mutation. This check says nothing
about how many of the service's mutations its tests catch. The separate domain run uses
`--no-config` and still runs its integration tests.

### Service results (2026-12-28, HO-20)

`sh scripts/mutants.sh service` ran the selected files with four jobs in
about two hours. The baseline ran 531 service and 502 domain library tests.
The [list of every miss and timeout](service-mutants-2026-12-28.txt) uses
the original source positions. The source and library settings match
`83b473f67`. The run started before the new tests below.

| First run | Count |
|---|---:|
| Caught by a test | 1,084 |
| Missed | 162 |
| Did not compile | 168 |
| Timed out | 44 |
| Total | 1,458 |

The original test timeout was 20 seconds, set from a four-second baseline.
A separate run on the library tests at `6711ef1c3` used 120 seconds. It included
every timeout and 34 original misses. The two changes to the search read
limit moved from the call site to `SEARCH_READ`. The tool also selected nine
previously caught field removals. All nine were caught again.

| Selected for repeat | Caught | Missed | Timed out |
|---|---:|---:|---:|
| 44 timeouts | 42 | 2 | 0 |
| 34 misses | 31 | 3 | 0 |
| 9 previously caught | 9 | 0 | 0 |

The two newly identified misses are a no-op in `links::lock` and an empty
result from `links::linked_ids`. The PostgreSQL tests in `links_store` check
that a second merge waits for the first to commit and that allergies follow
the correct records. The three repeated misses are the two PostgreSQL date
errors in the audit search and the equivalent birth date guard in HL7.

At the end of 28 December, 133 listed cases remained without a confirmed catch, including 128 original
misses outside the repeat. Of these 133, 59 are in the audit module, 41 in
merge and unmerge, 30 in emergency access, two in route authorisation and one
in the HL7 reader. This combines two runs with different tests.

A dash in the list means the case was outside the 28 December repeat. A passing database test
on unchanged production code cannot tell us whether it would catch a
particular mutant. The figures above cover only the selected library targets.

### First audit results (2026-12-28)

The first five misses in `src/audit.rs` were as follows.

- `Chain::check` accepting the `UnknownKey` arm unconditionally. The earlier `whole`
  check already requires a nonempty ID for that format. The existing malformed-input
  tests cover the empty ID. Keep the guard.
- `RowCheck::breaks` returning `None`, an empty reason or `xyzzy`. Only the database
  tests exercised the reason. The new library test covers all six verdicts. Replaying
  the three saved diffs in isolation confirmed the test passes with the original
  method and fails with each variant. The full run uses the earlier test suite.
- `chain` inverting the condition for the startup warning. This changes which
  installations see the warning. The library tests do not capture tracing from
  the process-wide initializer. This logging gap was also recorded on 25 November.
  The verdict test does not cover it.

### Audit search and export (HO-20)

The original run missed 15 changes in the search and export functions in
`src/audit.rs` (lines 1098 to 1186 in the original run). The run uses the earlier
library tests. These counts describe its misses, not a second mutation run.

| Original misses | What checks the behaviour |
|---|---|
| 3 changes to the date shape in `valid_instant` | The library tests send a UTC instant and try a missing T and a missing Z. Only a plausible shape should require a working database. |
| 2 changes to the handling of a PostgreSQL data exception | Keep these under the real database test `audit_search_coverage::a_date_the_database_refuses_is_a_bad_query`. An unavailable database cannot produce that response. |
| 5 constant or inverted choices in `end_offset` | The library checks the offsets for a date and an instant. The database test `audit_chain::after_and_through_are_exact_for_instants_and_cover_whole_days_for_dates` checks the matching rows. |
| 2 changes to the extra row for `search` | The library checks the read count for both search and export against their respective page sizes. |
| 2 changes to action and outcome checks, plus an empty successful `export` | A closed pool suffices to check that search and export both refuse an invalid filter and name the right field before attempting a read. |

### First six HL7 reader misses (HO-20)

In `src/interop/hl7_adt.rs`, deleting any of the PID-8 arms for M, O or the
group U/A/N went unnoticed. The message tests now check the mapped value and
whether a warning was given for each code. Two constant results for
`says_a_death` also survived. This is the separate check used on a message
refused before reading a patient. The new test checks both answers on messages
without a name, including a placeholder with and without an affirmative indicator.

One equivalent change remains. Replacing the `n >= 8` guard in `birth_date` with
`true` still returns `None` for five or seven digits because the checked slices
need all eight digits. The four- and six-digit arms already matched. The existing
test covers both incomplete lengths. These are results from the original run.
The new tests were added while it was running.

### Three more HL7 misses (HO-20)

The original run missed three changes to boolean operators. The library
tests now distinguish the cases below. No change to the feed or its logs.

| Field | What the earlier inputs missed |
|---|---|
| PID-3 in `patient_from_adt_with` | Requiring both `NH` and `NHS` still recognised the example that carried both. Test each on its own with a spaced number and check the exact system and digits. |
| PID-8 in `patient_from_adt_with` | Warning for a missing or recognised value went unnoticed. Check silence for a blank and known codes, and a warning for `X`. |
| Segment ID in `redact::other` | The malformed example failed both checks. Check a wrong length alone and an invalid character alone. In either case the entire line must be masked. |

### Merge and unmerge (HO-20)

The original library run missed 46 changes in `src/links.rs`. Seven concern
a decision that can be tested without a database. The others depend on reading
or writing rows. The table identifies the tests for each group. The database
tests run on the original code, so they do not give a mutation score.

| Misses | Functions | What the tests check |
|---|---|---|
| 7 | `identifier_clash` | The library checks the exact codes in both orders. Different verified numbers clash. Twins with different birth orders and no shared number clash. A shared verified number can leave the order for review. |
| 8 | `clashes` | Two changes to the read limit, three to grouping and three to the next-page check. The new PostgreSQL test starts with 501 groups. One has no clash and still takes a place. Starting after it leaves exactly 500 groups and no next page. |
| 8 | `DEPTH_BOUND`, `depth_under`, `merged_into_many` | `links_store` follows 16 links, refuses the seventeenth, and reports an error on an older chain of 17. These checks need the recursive queries. |
| 2 | `refuse_clash_across`, `refuse_clashing_edit` | `links_store` tries to join different numbers through an unnumbered record and to add a second number by editing a merged record. |
| 3 | `merge` | `links_store` checks a self-merge, ordinary merges and the depth limit. `drill_records` checks a drill record against a real one using synthetic records for both. |
| 9 | `columns`, `merged_into`, `sources_of`, `list` | `links_store` reads the stored link from both sides and checks the survivor and sources before and after reversal. |
| 4 | `and_above`, `merges_under` | `http_treatment_refusals` checks the links shown on the survivor and the refusal that must be seen before separating a record lower in the chain. |
| 5 | `linked_ids`, `linked_ids_at` | `links_store` checks which allergies follow a merge. `entries_store` reads entries at past times on either side of a merge and its reversal. |

### Remaining audit and access checks (HO-20)

These 87 misses complete the review of the original 162. The earlier tables
account for 20 in the audit module, nine in HL7 and 46 in merge and unmerge.

| Misses | Functions | What checks them and what remains |
|---|---|---|
| 15 | `append`, `append_many`, `append_rows` | The PostgreSQL tests in `audit_chain` check single, batched and concurrent writes. They need real transactions. |
| 37 | `newest_anchor`, `stored_digest`, `verify_from`, `verify_against`, `verify_archive` | `audit_chain` and `audit_partitions` exercise the stored rows, page boundaries and the transition to an archive. These mutations were not replayed on PostgreSQL. |
| 3 | `strings` | A library test now checks distinct role and organisation lists, absent keys and non-text entries. The patient log database test reads the stored values. |
| 2 | `authorize_inner`, `audit_refusal` | `http_second_factor` checks both the refusal code and the resulting audit rows through the router. |
| 2 | `Outcome::as_str` | The library now checks both stored verdicts by name. |
| 8 | `time`, `select`, `answers_of`, `emergency_of`, `active`, `active_at` | `break_glass_store` checks the grant at the expiry boundary and reads the original and review answers, including older rows without answers. |
| 9 | `count_unreviewed`, `count_overdue`, `count_overdue_at` | The database suite checks counts before and after a review and at the due time. |
| 11 | `open_at`, `review` | The database tests include a reason and note of exactly 500 characters after trimming, refusal at 501, review by someone else and a single verdict. The [follow-up](#concurrent-reviews-and-library-checks-2026-12-29-ad-43) covers two inserts after both reviewers have read the grant. |

The date test used to require another test to create the audit table.
It now applies migrations before searching. It passed alone on an empty
database and again in a group of eleven audit tests. Fourteen tests of
emergency access and refusal logging also passed on a new PostgreSQL 19
database. All records were synthetic.

### Concurrent reviews and library checks (2026-12-29, AD-43)

The original list and the repeat counts above are unchanged. A separate
`cargo mutants` run caught all five replacements of `audit::strings` and
`Outcome::as_str` with constant results. The tests check distinct lists of
roles and organisations and both verdicts.

On PostgreSQL 19, `break_glass_store::concurrent_reviews_keep_only_the_verdict_that_commits`
holds the first review open and checks `pg_blocking_pids` before releasing it.
If it commits, the second reviewer gets a conflict and the first verdict ends
access. If it rolls back, the second review succeeds and access continues.
Both concurrency tests passed three times, then all 31 grant, merge and
audit search tests passed together with synthetic data.

In a temporary copy the concurrent review test passed on the original code and failed on
the listed inversion at `src/break_glass.rs:536:33`. That inversion already
rejects the first insert. A separate change to `rows_affected() > 1` allowed
the first insert and wrongly reported success to the second reviewer.
The conflict assertion caught that change too.

Four other database changes from the original list were replayed separately.

| Change | What caught it |
|---|---|
| `audit.rs:1108` and `:1115`, ignore the PostgreSQL data exception | `audit_search_coverage::a_date_the_database_refuses_is_a_bad_query` expected a bad query for 30 February. |
| `links.rs:621`, return no linked IDs | `links_store::allergies_follow_the_merge_by_provenance_and_return_on_unmerge` lost the starting allergy counts, even before the merge. |
| `links.rs:698`, omit the merge lock | `links_store::two_records_cannot_be_merged_into_each_other_at_the_same_moment` saw the second operation finish before the first transaction ended. |

The merge test now waits for PostgreSQL to confirm contention. A fixed 300 ms
pause could pass even when the second task had never started.
It checks the surviving record after both commit and rollback. These runs
confirm ten more catches from the original list, leaving 123
without a confirmed catch. The extra change to `> 1` is outside the list.
No full rerun or new line coverage measurement.

## The whole domain crate (2026-12-28, QI-25)

`sh scripts/mutants.sh domain`: every file, with the crate's own tests only (no database, no service tests), four jobs,
on 16 cores. **2,374 mutants: 2,161 caught, 205 unviable, 3 timed out (each a loop that never ends, so the tests did
notice), 5 missed**, which is 0.2% of those that compile. The first pass missed 76; tests were written for 71, and the
other five are below.

| Where | Missed | What the tests lacked |
|---|---|---|
| `pathways.rs`, `assessments.rs` | 12 | Nothing approved a pathway or a form, so "approved" was never true; a catalogue entry lacking a part; a factor not chosen |
| `packs.rs` | 9 | A pack id that is not allowed, half a set of vectors, a pack that does not load at start, and that an enabled pack's settings reach the matcher (its own test file, a process of its own) |
| `vaccination.rs` | 9 | A state read from its word; each detail of a dose, on an entry where none was given; today; "not known" alone |
| Twenty other files | 41 | Mostly a value of exactly a limit (longest words, most entries, latest day), where only one past it was tried; also the reason kept by a step on a reported death, and a time of day given as a holiday |

The code was right each time. **Not killable, or left:**

- `derived_average.rs`: `n > 0` to `n >= 0`. A mean of nothing is not a finite number and is dropped anyway.
- `pathways.rs`: `>` to `>=` between priorities. Two of one rank are the same priority.
- `results.rs`: `<` to `<=` on a signed version. A signature on the current version is answered before this.
- `task_rules.rs`: `latest_versions`, as listed below.
- `packs.rs`: left. A pack's "must link" vector that writes one IHI two ways is refused today, saying it does not
  link, although the matcher links it. It stops the service from starting, never the other way; whether to allow it is
  not decided.

**The script had not worked for the service since 24 December:** cargo-mutants builds a copy, and the copy lacked the
crates the service takes by path, so the build failed before any mutant was tried. `--in-diff` was worse: it reported
nothing to test, for either crate, because the patch named files from the repository's root. Both are fixed; the
service's 1,458-mutant run is recorded above under [Service results (2026-12-28, HO-20)](#service-results-2026-12-28-ho-20).

## Matcher (2026-12-28)

522 mutants, on 16 cores with four jobs, in about five minutes. The first run missed 14. Five were the ones known since
November (below): the pins added then hold. Nine were in code written since, and `tests/main/pins.rs` and one unit test in
`engine.rs` now cover eight of them, and one that had been listed as not killable:

| Where | What no test saw |
|---|---|
| `engine.rs` given names | The same initial on both records is a part match, not the same name |
| `engine.rs` birth date minimum, evidence floor | A value exactly at the minimum passes (set the minimum in the configuration) |
| `engine.rs` one name in two languages | A name that reaches the minimum as spelled is not weighed by its language |
| `engine.rs` unmatched given name | A token exactly at 0.85 is matched |
| `engine.rs` telephone | `sms` and `mobile` are telephones |
| `normalize.rs` | A year of more or fewer than four characters is refused |
| `name_forms.rs` | Each language's name for itself |

The second run missed five, none killable: the three at the swap floor, the one in `ihi.rs`, and
`MultipleBirth::differs`, where `==` to `!=` negates both sides of a `!=` and changes nothing.

No fault was found in the code.

## Matcher (2026-11-17)

Every file except `main.rs`: 348 mutants, 303 caught, 9 unviable, **36 missed** (48 minutes, four jobs, on a machine
shared with other builds). Pins added the same day (`src/ihi.rs`, `src/normalize.rs`, `tests/fields.rs`) are meant to kill 31; the other 5 are listed below:

| Where | Missed | What the tests lacked | Pin |
|---|---|---|---|
| `ihi.rs` Luhn check | 8 of 9 | The tests derived the check digit with the function under test, so a broken algorithm agreed with itself | Five IHIs whose check digits were worked out outside the code, and every one-digit change of each refused |
| `engine.rs` best given-name pair | 8 | No record with two name lists, so which pair wins, and the tie rule, were never seen | Both orders of a better pair and of a tie between a pair with and without an extra name |
| `engine.rs` extra given name | 3 | No case where every name on the longer side matches | `Ann` against `Ann Ann` (nothing extra) and `Ann Mary` (extra) |
| `engine.rs` swapped names | 1 of 4 | The penalty's value was never read | A swapped pair scores 0.9 on both names |
| `engine.rs` thin evidence | 4 of 5 | The share of evidence was never read | The reported share equals the present weight over the counted weight |
| `engine.rs` config | 2 | Equal thresholds; a config without a calling code | Equal thresholds validate; a config that leaves the code out gets 44 |
| `normalize.rs` | 5 | `ä` and `ö`, a non-Latin letter with a mark, a date with four parts, `l` in Soundex | One assertion each |

**Not killable, with the reason:**

- `ihi.rs`: `x > 9` to `x >= 9`. `x` is a digit doubled, so it is even and never 9: the two are the same function.
- `engine.rs`: the `<` to `<=` at the swap floor (`f < SWAP_FLOOR && g < SWAP_FLOOR`), which differs only for a name
  similarity of exactly 0.85; and the `&&` to `||` there, which differs only when one name matches and the swapped pair
  still matches both ways, which the similarity measure does not produce for real names (three mutants). Listed
  rather than pinned with a contrived pair.
- `engine.rs`: the `<` to `<=` in `present / total < min_evidence_weight`, which differs only when the share equals
  the floor exactly. **Killed since:** a test sets the floor to the share (2026-12-28).

Not re-run after the pins at the time; the run of 2026-12-28 confirmed them.

## Task rules (2026-11-17)

`electronic-health-record-domain/src/task_rules.rs` (TL-3): 100 mutants. After the pins added the same day (event
words, an empty id or title, the inclusive limits, a calendar of 1,500 holidays), every viable mutant is caught but four,
none killable:

- `add_working_days`: `guard < 366` to `<=` (twice). The guard only bounds a calendar with a year of holidays in a row;
  366 and 367 days cannot be told apart by any real calendar.
- `latest_versions`: `>` to `>=`. Versions of one rule are distinct by the time this runs (`parse` refuses a repeat).
- `sub_working_days`: `day > from` to `>=`. The result is clamped to `from` afterwards, so one more step back changes
  nothing.

Confirmed by a second run of the 15 working-day mutants after the last pin.

## The domain crate's other examined files (2026-11-17)

A run with the domain crate's own tests only (no service tests) on the six examined domain files: 348 caught,
91 missed (including the task rules' before their pins), 36 unviable, 5 timed out. About 60 of the misses are deleted
arms of `policy::permitted`, the role table: the domain crate's unit tests do not exercise the whole table, and the
service's route census and HTTP tests, which do, did not run. These are to be judged in the service run, with the
service's tests, before any is called a gap. The rest (consent and death boundaries, hazard and policy word functions,
purpose parsing) are listed in that run's output and not yet judged.

## Service (2026-11-17)

The examined files: consent, policy, permission, death, the hazard and referral rules (now in the domain crate), the
route gate, break-glass, merge and unmerge, the audit chain, the HL7 reader and its redactor: 773 mutants. The unit
tests only (`--lib`): the integration tests need Postgres.

**Not finished.** The first run was interrupted after 159 mutants (40 caught, 43 missed, 28 unviable, 48 timed out on a
machine at a load average near 100); many of its misses are in `audit.rs`, whose behaviour the database tests pin, not
the unit tests. Nothing from it is acted on. The [December run](#service-results-2026-12-28-ho-20) supersedes this partial result.

## Who sees what: policy, consent, masking, labelling (2026-11-25, QA-2)

The four files of the domain crate that decide who sees what, with that crate's own tests: **321 mutants, 276 caught, 31
unviable, none timed out, 14 missed.** Tests were written for all 14 the same day, and a second run of the 42 mutants in
those functions caught 40 and found 2 unviable: **none is left.**

| Where | Missed | What the tests lacked |
|---|---|---|
| `policy.rs`, which of a reader's roles decides | 7 | No reader whose second role hides less than the first, and none with two roles that hide as much |
| `masking.rs`, whether the access is flagged | 2 | Every list had two entries shown by break-the-glass, so either one carried the flag |
| `labelling.rs`, a refusal's words and the longest reason | 3 | The words were never read; a reason of exactly the limit |
| `consent.rs`, the limit and a period | 2 | Exactly 50 provisions; a period of one day |

The role table's deleted arms, about 60 misses in the run of 17 November, are all caught now, by `access_table.csv`.

**Not run in that run:** `authz.rs` and `audit.rs` (below), and the rest of the service's examined files. The run
took two hours on a busy machine. The shared compiler cache here stands in for `cc` and for the test runner as well as for
`rustc`, and hung it twice; the run that finished bypassed all three.

## The audit trail and the gate (2026-11-25, QA-2)

`authz.rs` and `audit.rs`, with the unit tests and the audit, gate and role tests on a real Postgres, its database made again
before each mutant: **186 mutants, 138 caught, 28 unviable, none timed out, 20 missed**, all in `audit.rs`. Tests were
written the same day for 19. **A second run was stopped by a reboot: 5 of the 20 are confirmed caught, and the rest
were not run again.**

Worth saying: nothing tested that an export reads one row more than it returns (without it a cut-short export would look
whole), that a chain holding a "create" row verifies, that a check against the very newest row does not call it missing, or
that an archived partition's name is refused before it reaches SQL. Left: `chain`, where the missed fault only drops the
warning that the chain has no key.

## A patient's refusals, who decides, and who is told (2026-12-24, QA-2)

Eleven files of the domain crate that no run had measured, with that crate's own tests: refusals of treatment and of
disclosure, their packs of rules, a declined refusal, a disclosure, asking now, whether a person can decide, who speaks for
them, a proxy's authority, emergency access and late entries. **First run: 409 mutants, 332 caught, 36 unviable, none timed
out, 41 missed.** Tests were written for all 41, and the whole run was made again the same day: **413 mutants, 377 caught, 36
unviable, none missed.**

| Where | Missed | What the tests lacked |
|---|---|---|
| The longest words, in seven files | 7 | A text of exactly the limit: only one longer was tried |
| `disclosure_rules.rs` | 9 | A pack that sets a number or a list; the shape of an id; half of a contradiction; a review without each one of its people |
| `treatment_refusal.rs` | 6 | A withdrawal already heard; a list where all stand or all are doubted |
| `asking_now.rs` | 5 | A signed refusal; four of a pack's nine words, met |
| `decision_ability.rs` | 4 | Judgements read out of the order of time, or at one time; what is not a gap |
| `late_entry.rs` | 4 | The sentence and the FHIR extension that say an entry is late; the first moment of 1900 |
| `who_speaks.rs` | 2 | Who is in each group of the summary: only how many was asked |
| `declined_refusal.rs`, `disclosure.rs`, `proxy.rs`, `refusal_rules.rs` | 4 | A telling yet to come; that the time of telling is kept; the longest term as a number; that the list of rules is not empty |

**One was a fault and not only a gap (ERV-19):** two opposite judgements by one person at one time counted by the order of
their random ids. The same question, asked of the screens, found that the summary showed one of two readings taken at one
time. A count of mutants says nothing of whether the rules are the right ones: no clinician or lawyer has read them.

## Names: the middle ones, and the one gone by (2026-12-25, GN)

Only the functions the GN tasks touched, not the whole files. **Matcher** (`patient.rs`, `engine.rs`): 25 mutants, 23 caught, **2 missed**: nothing
tried a name gone by that is not a given name in the check for names that sound alike. **Service**, unit tests only (`adt_feed.rs`,
`confirm.rs`): 37 mutants, 31 caught, **6 missed**, all in rules older than GN: half a name that a message changes (AC-5), and another name that it adds.
Three tests were written. Run again, each of the 8 is caught. No fault was found in the code.

## The small rule libraries (2026-12-25)

The 21 small modules, the NEWS2 library, the rules engine and the intensive care scores, none measured before: **1,372
mutants, 41 missed in 15 of the 24 libraries.** The code was right each time. Tests were written for the 34 that a caller could
notice, and a second run of all 24 missed only the seven below.

| Where | Missed | What the tests lacked |
|---|---|---|
| `nutrition-safety` | 7 | A height other than 2 metres, where the square and the double are one number (body mass index); the figures for Asia without a low index; a figure of nothing; a check made this moment |
| `vaccination-safety` | 6 | A dose on the day of birth; the latest age itself; that a dose given is not reported as not given; a vial opened this moment |
| `pharmacy-safety` | 4 | Half of a cross-reaction's pair; a dose limit that is not a number, is below nothing, or is nothing |
| `ward-tasks` | 4 | A handover with one name blank, said as such; a workflow with no done state, said as such; a warning window of nothing |
| `clinical-decision-support-engine` | 3 | "Below" away from its limit, so `<` turned round was not noticed; the demo's two commands |
| `intensive-care-unit-scores` | 2 | SOFA: a pressure of 70 or more when the catecholamines are not known |
| `maternity-observations`, `patient-flow`, `laboratory-results`, `paediatrics-safety`, `theatre-safety`, `clinical-decision-support-news2` | 8 | An open band in the middle of a chart; a limit of nothing; which reason is given; the lowest value believed; "not done" with a blank reason |

**Seven cannot be noticed, and stay:** in `neurology-safety` and `psychology-measures` a `>` that is reached only when the two
values differ; in `patient-flow` a shortfall of nothing, worked out or given; in `virology-results` two edges that a single
value has already passed, and a range never meets; in `clinical-decision-support-news2` two tolerances for rounding, at exactly
the tolerance.

**Revenue cycle management, the library, the same day:** 258 mutants, 211 caught, 41 unviable, **6 missed**; tests were written for all
six, and a second run missed none. They were: two lines of a claim with different modifiers, never tried for being called the
same (two); a service of today, for being called future; a code and an account's lines, never read back (three). The last one
mattered most: the test that every line adds up went through the lines, so with no lines it would have passed.

**Patient administration, the same day:** the domain crate, 1,539 mutants, 1,414 caught, 125 unviable, **none missed** (43 minutes, four
jobs); the HL7 v2 codec, 74 mutants, 66 caught, 8 unviable, **none missed**. In its directory:
`cargo mutants -j 4 -p patient-administration-system-domain` and `-p patient-administration-system-hl7v2`, with
`CARGO_TARGET_DIR` unset. That none was missed was itself checked: each was caught by a failed test, all but 37 of the 1,414 by one of
the same file, and those 37 by the tests of the module that holds the file.

**Care pathway, the matcher, the same day:** 286 mutants, 258 caught, 9 unviable, **19 missed**. Tests were written for 15, and a second run
misses only the other four. **Two were faults and not only gaps:** nothing tried the score of a pathway code at all, and reading why
showed that a dash counted as a code, and that a code's letters outside A to Z were dropped, so two codes could become one and
two pathways a certain match (H-001 and H-002 of that module). The four that stay cannot be noticed: a bonus at exactly the
ceiling that caps it, and three early returns that a later line gives anyway.

**Anaesthetics, obstetrics, geriatrics and paediatrics, the same day:** 220 mutants, 208 caught, 12 unviable, **none missed** (six minutes).

**The ten therapy modules, 2026-12-26:** 403 mutants, 379 caught, 21 unviable, **3 missed** (three minutes). None of the three can be noticed: each
loosens a check in `respiratory-therapy`, `speech-therapy` or `chemotherapy` whose answer a later line gives anyway.

**Not run:** the modules' services.
