# Electronic Patient Record engineering audit

14 December 2026 · Reviewed through `d2550ac1b` · M0 scaffold · **Not for clinical use**

**Fix identity resolution first.** In isolated tests the HL7 feed assigned one patient's identifier to another, and registration created a second record for an exact repeat. Both operations reported success. These two defects can put data on the wrong chart or split one history across two charts. Address them before expanding imports, tuning match weights or raising candidate limits.

This is an engineering review of selected flows across the service, matcher, web UI and native clients. The priorities below reflect potential impact, reproducibility and reach. They are recommendations for the backlog. No hazard ratings, acceptance decisions or application behaviour changed.

## Recommended order

| Priority | Work in order | Evidence | Completion criterion |
| --- | --- | --- | --- |
| **P0** · fix first | 1. Conflicting HL7 identifiers | MLLP and database | Conflicting owners always go to review, in either order |
| **P0** · fix first | 2. Duplicate candidate ranking | REST and database | An exact repeat survives a crowd with missing birth dates |
| **P1** · next | 3. Amendment notices after unmerge | REST and database | Every disputed entry keeps its notice through a split |
| **P1** · next | 4. Matcher certainty | Matcher CLI and source | A single explicit rule governs contradictory names and FHIR grading |
| **P1** · next | 5. Partial HL7 names | MLLP and database | Missing given names cannot silently clear known ones |
| **P1** · next | 6. Concurrent allergy writes | Two concurrent REST writes | Statement validation and insertion share one ordering with allergy changes |
| **P1** · next | 7. Late-entry times | TypeScript helper under Node | Invalid local times are rejected and repeated times require a choice |
| **P2** · follow up | 8. Version validation, 9. Downtime display, 10. Swift paths | REST, source review, Swift executable | Invalid input fails predictably and the documented display matches the screen |

## P0 · Identity and registration

### 1. The feed stops at the first matching identifier

**Reproduced.** Two synthetic registrations created separate patients A and B. A held local number A1 in authority LOCAL. B held B2 in OTHER. An A31 carrying A's demographics and both identifiers received `AA`. A became version 2 with **both** numbers. B still held B2. A later lookup by B2 alone is now ambiguous.

The [HL7 reader](../../../electronic-patient-record-service-with-rust/src/interop/hl7_adt.rs#L278) retains repeated PID-3 values. [Feed lookup](../../../electronic-patient-record-service-with-rust/src/adt_feed.rs#L412) returns immediately on one hit for one value. [The update](../../../electronic-patient-record-service-with-rust/src/adt_feed.rs#L279) can then add another authority's identifier. The [service contract](../../../electronic-patient-record-service-with-rust/spec/index.md#L76) says several matches must be refused. Counting matches separately per identifier fails that rule.

**Change.** Resolve all supplied identifiers against one consistent view of current records. Collect distinct owners, preserve ambiguity within each lookup and refuse conflicting owners before any identity or death assertion write. Recheck ownership inside the write transaction with a concurrency strategy shared by identifier edits. Keep the existing refusal queue and audit path.

**Regression test.** Extend [MLLP tests](../../../electronic-patient-record-service-with-rust/tests/mllp_feed.rs) with both PID-3 orders, local plus national, two identifiers for the same person, and one ambiguous identifier after a unique hit. For conflicting owners verify a retained refusal, unchanged versions and no new assertion. Check the dry run agrees. Review H-012 and H-021.

### 2. Missing birth dates can outrank the exact duplicate

**Reproduced on PostgreSQL 19.** Register Mary Green, female, born 1980-03-14, without identifiers. Repeating the request returned 409 and one candidate. Seed 200 other current Green records with given name Zoe, male, birth date null and no identifiers. Repeat Mary's request again without an override. It returned **201**. Two records now had Mary's birth date. The audit event recorded `candidates_cut=true`, no candidates and `duplicate_override=false`.

[Candidate ranking](../../../electronic-patient-record-service-with-rust/src/patients_store.rs#L463) sorts descending on nullable comparisons before limiting the pool to 200. With a supplied birth date and a missing stored date, the comparison is SQL NULL. For a shared surname, the combined date-and-name rank is also NULL. PostgreSQL places those NULLs ahead of true in this descending sort. The matcher never sees Mary. [Registration](../../../electronic-patient-record-service-with-rust/src/controllers/patients.rs#L295) proceeds when no retained candidate qualifies. Its 201 body omits the cutoff flag. This contradicts the [candidate recall analysis](../../../spec/patient-identity/candidate-recall.md#L37).

**Change.** Make each rank predicate a definite boolean, for example with `COALESCE(comparison, FALSE)`, including the transposed date. Keep shared identifiers first and the stable ID tie-break. Decide how staff should see an incomplete search even on successful creation. Raising the cap alone would move the failure to a larger cohort.

**Regression test.** Extend the [crowded surname test](../../../electronic-patient-record-service-with-rust/tests/candidate_recall.rs#L352), which supplies a birth date for everyone. Try 199, 200 and 201 distractors, both omitted and null dates, and a date that can be transposed. Assert the exact record survives, registration returns 409, and the count of matching identities remains one. Repeat for the shared FHIR create path and feed duplicate check. Review H-002.

## P1 · Record integrity and interpretation

### 3. Unmerging can separate a disputed entry from its notice

**Reproduced.** Put an allergy on A, merge A into B, then open an amendment on B against A's allergy. B showed one notice. After unmerge, A had the allergy and zero notices. B had zero allergies, one amendment and a notice keyed to the absent allergy. The request still existed, but a reader of the allergy could no longer see the dispute.

[Opening an amendment](../../../electronic-patient-record-service-with-rust/src/amendments_store.rs#L125) resolves a target across merged records and saves the opened chart's ID. [Notice lookup](../../../electronic-patient-record-service-with-rust/src/amendments_store.rs#L169) follows current chart membership. [Unmerge](../../../electronic-patient-record-service-with-rust/src/links.rs#L784) reverses the link. [Applying the correction](../../../electronic-patient-record-service-with-rust/src/amendments_store.rs#L287) also looks up the target through the stored amendment owner.

**Change and test.** Preserve the originating record of the target separately from the chart through which the request was made. Require explicit reconciliation when a split makes ownership or requester identity uncertain. Preserve provenance with append-only changes. Exercise both allergies and observations, including a chained merge, and verify the notice on REST and FHIR reads, the ability to resolve it and the absence of unrelated notices on the other chart. Review H-035.

### 4. A completely different given name can receive the highest match grade

**Reproduced policy conflict.** With the same test national number from [matching fixtures](../../../electronic-patient-record-matcher-with-rust/tests/main/matching.rs#L269), family Smith and birth date 1980-03-14, the default matcher returned the following results.

| Given names | Given similarity | Decision | Conflicts |
| --- | ---: | --- | --- |
| Mary and Zoe | 0.00 | `auto_link` | Empty |
| Mary and M | 0.80 | `auto_link` | Empty |
| Mary and missing | Absent | `review` | Given name unavailable |
| Mary and Mary Ann | 1.00 | `review` | Extra given name |

[Invariant 5](../../../electronic-patient-record-matcher-with-rust/spec/index.md#L19) requires individual minimums and sufficient evidence. [Section 4](../../../electronic-patient-record-matcher-with-rust/spec/index.md#L69) and the [shared identifier branch](../../../electronic-patient-record-matcher-with-rust/src/engine.rs#L516) allow one name below its minimum. The branch also skips the configurable evidence fraction. The family-name-change exception therefore works in both directions. [FHIR grading](../../../electronic-patient-record-service-with-rust/src/interop/fhir_patient.rs#L333) maps this decision to `certain`. The service still requires a person to merge records.

**Decision and test.** Recommend review when a given name falls below its minimum. Decide separately whether a changed family name qualifies for an exception and whether the evidence floor always applies. Align both spec sections, conflict codes and tests. Cover both input orders, initials, different given names, the existing family-change case, enabled IHI matching, and FHIR `onlyCertainMatches`. Validate the trade-off on labelled pairs before adjusting thresholds. Review H-001 and H-094.

### 5. A partial HL7 name removes existing given names

**Reproduced.** An A28 recorded Quartz with given name Tina. An A31 with the same local identifier, date and family name, with no given component, received `AA`. The current version contained an empty given-name list. The previous version remained in history.

[The parser](../../../electronic-patient-record-service-with-rust/src/interop/hl7_adt.rs#L264) collects only non-empty components. [The merge function](../../../electronic-patient-record-service-with-rust/src/adt_feed.rs#L270) replaces the first name as a whole. The service promises to retain absent information, while its name rule replaces that entire object.

**Change and test.** Define omission and explicit clearing in the supported sender contract. Preserve omitted components where the match is unambiguous and queue uncertain replacements. Test family-only repeats, explicit corrections, multiple names and replay. Confirm that a repeat with no new information writes no version. Review H-021.

### 6. A concurrent write can invalidate the allergy statement check

**Reproduced.** On a fresh chart, hold a PostgreSQL SHARE lock on the assertion table to pause insertion after [the active-allergy check](../../../electronic-patient-record-service-with-rust/src/allergies.rs#L564). Start a no-known statement at version zero, wait for the blocked insert, then create an active allergy on a second connection. Creation returned 201. Releasing the lock let the statement return 200. A subsequent read returned `no_known_allergies=true` together with an `active` summary.

[The summary correctly favours active allergies](../../../electronic-patient-record-service-with-rust/src/allergies.rs#L277). The inconsistency affects the successful acknowledgement and raw statement. The [form](../../../electronic-patient-record-ui-with-svelte/src/lib/AllergySection.svelte#L246) also chooses its withdrawal action from the raw flag. A statement version check orders competing statements only.

**Change and test.** Serialize allergy creation, status changes and assertions for the same chart before checking the active set. Coordinate with merge and unmerge so linked allergies count. Repeat the forced ordering in [race tests](../../../electronic-patient-record-service-with-rust/tests/races.rs). If the allergy wins, refuse the assertion. If the statement wins, the subsequent allergy must invalidate it in every consumer. Review H-018.

### 7. Late-entry forms silently choose a time during clock changes

**Reproduced in Node 26 with `TZ=Europe/London`.** The [shared helper](../../../electronic-patient-record-ui-with-svelte/src/lib/allergies.ts#L28) parsed the nonexistent local time `2026-03-29T01:30` as `01:30Z`, which displays back as 02:30 local. For `2026-10-25T01:30` it chose `00:30Z` with no way to select the second occurrence at `01:30Z`. This helper also serves [refusals](../../../electronic-patient-record-ui-with-svelte/src/lib/RefusalSection.svelte#L201) and [adjustments](../../../electronic-patient-record-ui-with-svelte/src/lib/adjustments.ts#L173).

**Change and test.** Name the input zone explicitly. Reuse the [existing clock-change handling](../../../electronic-patient-record-ui-with-svelte/src/lib/SiteTimeInput.svelte) with a deliberate choice of device or site zone. Reject a skipped time and require an offset choice for a repeated time. Replace the [test's matching Date conversion](../../../electronic-patient-record-ui-with-svelte/tests/unit/late-entry.test.ts#L6) with fixed expected instants. Exercise both transitions, a normal day and a device in a different zone in Playwright. Review H-103.

## P2 · Validation, display and native reliability

### 8. A malformed body version is silently replaced

**Reproduced.** A version 1 allergy update with header `If-Match: "1"` and JSON field `"expected_version": "2"` returned 200 and created version 2. [The middleware](../../../electronic-patient-record-service-with-rust/src/rest_versions.rs#L196) treats failed integer conversion as omission. Inject the header value only when the field is absent. Reject a present invalid value before dispatch. Extend [REST version tests](../../../electronic-patient-record-service-with-rust/tests/http_rest_versions.rs) with strings, null, fractions, conflicting integers and omission. Verify rejected writes leave the version unchanged.

### 9. The downtime instructions promise two times on the allergy list

**Source review.** The [procedure](../../../operations/downtime/README.md#L42) says the list shows both times. The [allergy row](../../../electronic-patient-record-ui-with-svelte/src/lib/AllergySection.svelte#L152) renders occurrence time and reason only. Local time and UTC describe one instant. The API also supplies `recorded_at` for the current version.

Show distinct labels for when the finding occurred and when staff entered it. Decide how a later status edit should display the original entry time, since the current version's timestamp will then describe the edit. Test with three different instants across creation and a later status change. Align the procedure and UI spec with the result. Review H-103.

### 10. The Swift request builder can terminate the process on a space

**Reproduced on macOS.** Compiling the repository's [Swift builder](../../../electronic-patient-record-mobile-app-with-swift/Sources/EPRCore/ApiRequest.swift#L57) and calling `ApiRequest.get` with a valid HTTPS origin, path `/api/test item` and version `1` triggered a Foundation fatal error at the `percentEncodedPath` assignment. The preceding check accepts the space. [Android](../../../electronic-patient-record-mobile-app-with-kotlin/core/src/main/kotlin/org/electronicpatientrecord/core/ApiRequest.kt) rejects it. The current search uses a fixed path, so this concerns the reusable builder.

Define the accepted path alphabet once in shared fixtures. Reject invalid characters with the typed error before the setter, or encode valid raw segments safely. Test spaces, control characters, non-ASCII letters and ordinary routes on both platforms. An iOS-device crash was not tested.

## Performance and quality work

These are source-based opportunities. No speedup has been measured.

| Priority | Cost to investigate | First experiment and guardrail |
| --- | --- | --- |
| P2 | [Reminder processing](../../../electronic-patient-record-service-with-rust/src/tasks_store.rs#L648) loads every open task, all their decisions and clones each task per pending date. [The sender](../../../electronic-patient-record-service-with-rust/src/task_reminders.rs#L66) then writes each decision separately. | Measure rows fetched, peak memory and tick duration with 1,000 and 100,000 open tasks at low and high due fractions. Fetch undecided due days in bounded batches. Preserve one decision per task and day, restart behaviour and the last-run date used for late rules. |
| P2 | [Registration](../../../electronic-patient-record-service-with-rust/src/controllers/patients.rs#L242) holds one transaction lock through candidate scoring and commit. The [matcher](../../../electronic-patient-record-matcher-with-rust/src/engine.rs#L850) tokenizes the second record inside the first record's name loop. | Measure lock wait separately from scoring at 1, 8 and 32 simultaneous registrations. Benchmark precomputing tokens once per name. Require identical field scores, explanations, symmetry and the concurrent duplicate test before adopting a change. Keep the registration lock until an alternative proves the same invariant. |
| P3 | [Root guidance](../../../AGENTS.md), [service guidance](../../../electronic-patient-record-service-with-rust/AGENTS.md) and the [matcher guide](../../../electronic-patient-record-matcher-with-rust/AGENTS.md) still describe implemented capabilities as absent, including clinical records, FHIR endpoints and phonetic matching. | Keep stable operating rules in the guides. Point changing capability lists to [generated status](../../../spec/14-implementation-status.md) and project specs. Retain the M0 warning. |

## Verification and limits

- The shared checkout advanced from `fcb3d357b` to `d2550ac1b` during review. The later revision supplies the file references. Existing matcher and UI dependency edits remained in the working tree. Results describe local runs across that interval.
- All **33** gates in `sh scripts/ci-local.sh --fast` passed on the final run with JDK 21 selected via `JAVA_HOME`. The matcher ran 157 tests, service and domain ran 938 with 325 skipped, and Vitest reported 735 passed and 2 skipped. Both native test gates passed. The initial sandbox blocked sockets and build caches. A UI test type error from an earlier revision no longer reproduced on the later tree.
- Separate probes used disposable PostgreSQL 19 databases, a loopback development service, synthetic data, the compiled matcher CLI, the extracted TypeScript function and a standalone Swift executable. The probes exercised application behaviour independently of the existing tests. The cases above are proposed regressions and have not been added to the suites.
- The full database suite, browser suite, mobile device builds, external FHIR validator, load profiles and clinical validation were outside this review. No production data was used. This review provides no clinical readiness or compliance sign-off.
- For each behavioural fix, change the spec, implementation and regression test together. Update the [hazard log](../../../governance/clinical-safety/hazard-log.csv) in that change when clinical behaviour is affected. Leave acceptance and closure to the Clinical Safety Officer.
