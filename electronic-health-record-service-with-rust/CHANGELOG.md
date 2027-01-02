# Changelog

## 2027-01-02 — A record merged away takes no new adjustment (H-048)

- **Fixed:** `POST` and `PUT` on the adjustments of a record that had been merged into another were accepted. A need already on the surviving record could be recorded a second time, and ending one left the other. Both are now 409 with `replaced_by`, as for other records.
- **Not done or not verified:** needs already recorded twice this way are not searched for. Death assertions are left as they were.

## 2027-01-02 — An audit export that could not run is refused when asked for

- **Fixed:** `POST /api/audit/exports` with an action, outcome or date that the search refuses (such as `from=2026-02-30`) answered 202, and the job then failed without saying why. It is now a 400, as on `GET /api/audit`.
- **Not done or not verified:** a job that fails for another reason still gives no reason.

## 2027-01-02 — HL7 fields sent in parts are read

- **Fixed:** a surname sent with its parts (`Smith&&Smith`) was stored with the `&` in it and could replace a good name. A birth date, sex, death date or message time sent with a second component (`19800314^D`, `F^Female`) was dropped with the message accepted; with no message time, an older update arriving late could overwrite a newer one.
- **Not done or not verified:** records already written this way are not searched for or changed. Not tried with a real sender.

## 2027-01-02 — A misspelt audit filter is refused

- **Changed:** `GET /api/audit`, `GET /api/audit/export` and `POST /api/audit/exports` answer 400 to a query key they do not read. Before, `patient_id=` instead of `patient=` was ignored and the answer held every patient's rows. A script that sends extra keys, such as a cache-busting one, now gets a 400.
- **Not done or not verified:** other REST searches were not looked at for the same fault. The key is named back to the caller.

## 2027-01-02 — The watch list opens the record that holds the chart

- **Fixed:** after a merge, a clinician's own watch list still linked to the merged-away record, which shows nothing filed since and cannot end the entry.
- **Not done or not verified:** the access log still records the view under the record that owns the entry, as the task and referral lists do, so the surviving record's log does not show it. Not tried in a browser.

## [Unreleased]

- **Fixed (H-044)** — The list of replies to referrals you sent was strictly oldest first and capped, so referrals that only stay quiet, which cannot be marked as seen, could hold a new decline off it. Replies are listed first. Not done: there is still no next page. **Found and not fixed:** when an inbound referral message matches, only its note is kept; the message's own text is stored nowhere.
- **Fixed** — When archived audit rows and live ones were each signed with a key the service does not hold, `GET /api/audit/verify` named only the live rows' key, with their count alone. The answer now names both and counts both. Tested on the joining of the two results, not against a partitioned database.
- **Fixed (H-020)** — After a merge, a death recorded on the surviving record did not reach the merged record: a patient or proxy login linked to it kept reading, and a queued message naming it was still sent. Both are now decided on the survivor, and an unmerge restores them. Not done: the patient's own access log on the survivor still leaves out accesses made to a record before it was merged (the spec reads as if that may be meant; it needs a decision). Records already merged were not searched for messages that went out this way.
- **Fixed (H-021)** — An HL7 feed dropped a phone number sent in XTN.5 to XTN.7 or XTN.12 without a warning, and skipped a hospital number whose authority was only a universal ID. Both are read now. Not done: messages already applied are not read again, and no real sender was tried.
- **Fixed (H-021)** — An HL7 date written with dashes or slashes (`1980-03-14`) was cut to its year and accepted without a warning. It is now no date, and warned of as one.
- **Fixed (H-046)** — A message reporting a death and refused for its sender settings (processing id, application, version or event) did not say that the death was not recorded. It does now. Not done: dates already stored as a year alone were not searched or changed.
- **Fixed (H-050)** — A result with an `issued` time in the future (a mistyped year, say) was accepted and stayed above every newer result. It is now refused. Not done: results already stored were not searched or changed.
- **Fixed (H-020)** — After a merge, a task or a referral reply of the merged-away record linked to that record, whose page shows no chart. Both lists now name the surviving record. Not done: the recipient inbox, worklist and other lists were not all checked for the same.
- **Fixed (H-055)** — A lapsed watch-list entry stayed on its owner's lapsed list after they added the patient again, though the page says adding again takes it off. It now leaves that list (also when added on another record of the same chart). The entry stays on the patient's history, still lapsed.

- **Fixed (clinical, H-018)** — An active allergy could be recorded with an onset in the future (2062 typed for 2026), which was shown and exported as FHIR `onsetDateTime`. It is now refused (`onset is in the future`). Records already stored are not changed or searched for, and can still be ended or marked entered in error. Unit test only.

- **Fixed (clinical, H-016)** — A birth date in the future was accepted on registration, correction and the HL7 feed. It is now refused (`birth_date_in_future`; `errors` "birth_date is in the future"), with one day allowed past the site's today. A record already stored with such a date is not changed, and a correction to it is refused until the date is put right. Records already stored were not searched for one. Unit test of the rule; seen refused in a browser against a local stack.

- **EHDS-4, H-009 (breaking for exhaustive `AccessLogEntry` enum callers).** `GET /api/me/patients/{id}/access-log` (JSON and CSV) now emits a specific patient-facing `what` string for every `policy::Resource` (all 42) and audited sub-resource (`what_for_resource` / `ALL_WHAT`) instead of falling back to `"record"`, and `AccessLogEntry.did` now declares `"printed"` (OM-5) in `openapi.json` (`EHR_BLESS=break`). Census tests fail if any `policy::Resource` or audited resource literal has no patient-facing name. No clinician or speaker review of the wording; EHDS priority-category taxonomy and origin remain `NA-12`.

- **AD-52, H-020**. Check patient and proxy links against the current survivor after earlier merges. Test the [query](../operations/data-checks/ad-52-access-after-merge.sql) against the merge warning with synthetic records, including expiry and a reversal. No live data check, clinical review or permission change.

- **CQ-50, H-008, H-020**. Compare the read-only [merge check](../operations/data-checks/cq-50-overlong-merges.sql) with patient lookups on synthetic chains, a short branch, a reversal and a cycle. No automatic reversal, live data check or clinical review.

- **AD-43, H-008, H-020, H-024**. Check simultaneous reviews of an emergency grant and opposite patient merges. Wait for PostgreSQL to confirm contention, then test commit and rollback. Synthetic data only. No access rule changed. No clinical review or concurrent HTTP test.

- **HO-20, H-008, H-024**. Check the text fields of the access log, the stored review verdict and the reason and note limits. Make the search date test independent of database test order. Synthetic records only. Access rules are unchanged. No clinical review.

- **HO-20, H-020**. Document birth order conflicts in the merge report and check its page boundary on synthetic records. The response shape and decisions are unchanged. No clinical review or live data check.

- **HO-20, H-021**. Test each national number marker alone, an absent sex code and masking of malformed segment IDs. No change to identification or logging. No live feed test or clinical review.

- **HO-20, H-046**. Test administrative sex codes and whether a refused HL7 message still flags a reported death. Synthetic inputs only. Feed processing is unchanged. No clinical review.

- **HO-20**. Cover the extra search row, date precision, invalid filters and export errors in library tests. No change to query results. The complete mutation run has not been repeated with these tests.

- **HO-20**. Test which audit row verdicts carry a reason and how the three reasons differ. No change to verification or the API. The subsequent 1,458-mutant run is recorded in [mutation testing](../docs/maintainability/mutation-testing.md#service-results-2026-12-28-ho-20); it has not been repeated since the later HO-20 and AD-43 tests.

## [0.6.0] - 2026-12-28

**NOT FOR CLINICAL USE.** This version uses domain 0.6.1 and matcher 0.14.0. None of the changes below has been reviewed by a clinician or a Clinical Safety Officer. The [trainer notes](../operations/release/trainer-notes-0.6.0.md) say what changes for people who use it.

### Before upgrading

- **HL7 feed (H-021):** a sender with local patient number types must list them in `EHR_MLLP_PATIENT_ID_TYPES`. See below.
- **Migration** `20261228000069` adds a function and a view; no stored row changes. A release with a migration cannot be undone by going back to the earlier one. Then run the [AD-57 data check](../operations/data-checks/ad-57-carried-suspicions.sql).
- **API callers:** error sentences no longer quote the refused value, and `GET /api/referrals/worklist` can answer the new `why` value `still-open`.
- **Audit trail (H-009):** if anything but this service wrote audit rows with a digest spelt another way, `GET /api/audit/verify` now names the first of them.
- **Library callers:** `SenderRules` has a field `patient_id_types`, `TeamQuery` a field `after`, the worklist's `Why` a variant `StillOpen`, and `for_team_among` takes another argument.

### Changed and fixed

- **Fixed (AD-1, H-021):** the HL7 feed read every PID-3 identifier as the same kind of number, so a visit number equal to another patient's record number found, and could rename, that patient. Only a patient's numbers are read now; a visit or account number never.
- **Changed (H-021):** a number of another kind than a record number (`MR`, `MRN`, no type) is stored as `urn:hl7v2:<authority>:<type>`, so one stored before under the shorter name no longer matches. Identifiers already stored are not examined or changed.
- **Fixed (AD-24, H-059):** a team's task list past 200 can be read: the answer has `next`, and `GET /api/tasks` takes `after`. A patient's refusal of disclosure is applied before the limit, and the answer says how many tasks are hidden (`hidden_by_consent`).
- **Fixed (AD-55, H-044):** a referral marked as seen that is still open returns to the worklist as `still-open` once quiet for its priority's period. The 2,000-character limit applies to the note of every step.
- **Fixed (AD-55, H-054):** a `referral-sent` target counts from the first referral, so some dates already recorded now show as earlier. A result entered in error can no longer be chosen as a suspicion's grounds.
- **Fixed (AD-98, H-054):** undoing a merge gives back a suspicion that the merge had carried across.
- **Added (AD-105, H-053):** version 2 of two draft suspicion pathways (England's cancer pathway has an immediate referral; sleep apnoea has two more reasons for faster assessment). No clinician has approved either.
- **Fixed (AD-104, H-018):** more ways of saying "no allergies" are refused as an active allergy, the SNOMED CT codes for them included. English only.
- **Changed (EH-22, H-005):** a refusal no longer repeats what was sent.
- **Fixed (EH-23, H-060):** a deeply nested FHIR `Patient` could end the process; nesting deeper than 32 is a 422.
- **Fixed (EH-24, H-009):** an audit digest rewritten in another case still verified.
- **Added (AD-49, H-021):** two read-only data checks for what the older feed faults may have left.

### Not done / not verified

No live feed, no real patient data, no clinical validation. Translations other than English are machine-written. The release workflow's job that builds each architecture on its own runner has not published a tagged release before this one.

## [0.5.0] - 2026-12-27

**NOT FOR CLINICAL USE.** This version uses domain 0.6.0 and matcher 0.14.0. No service migration was added since 0.4.0. The new consent checks, name matching and referral transitions have no clinical sign-off.

The [trainer notes](../operations/release/trainer-notes-0.5.0.md) cover UI 0.5.0. Its changes affect identity and access (H-001, H-002, H-013, H-016, H-107, H-108), warnings and confirmations (H-043, H-046, H-050, H-056, H-076, H-102, H-106) and drafts (H-109, H-110, H-111).

- Updated HL7 to 0.11 with a shared ER7 parser (H-012), SNOMED to 0.68 and Base64 to 0.23.1. No external feed was tested.

- **Added (VC-3):** `spec/conformance.md`, written from the two FHIR capability statements and the permission table and compared with them by a test. No behaviour changed.
- **Fixed (AD-86)** — Help names the settings checked offline. A malformed reminder interval fails both checking and startup. The service refuses the framework task command before opening a database connection.
- **Limit** — Some service settings are still checked only during startup. The offline command cannot confirm database connectivity.

- **Changed (GN-8, H-001):** a comparison may carry the reason `one_name_in_languages` with a `languages` list, and two given names that are one name in two languages score as a nickname does, so more possible duplicates can be offered. No link is made by it.
- **Changed (FH-13, H-012):** the MLLP feed reads `0x92` in `8859/1` as the curly apostrophe of Windows, where the message was kept for a person.
- **Changed (PC-10, H-106):** `request-cancel` is allowed from `appointment-booked` and `no-show` too, and is among their `next` steps. It still leads only to `cancel-requested`.
- **Added (FH-15, H-107):** `GET /api/patients` answers staff `not_viewable: true` beside `results` when the search names exactly a patient who refuses disclosure: by a number, or by a whole family name, given name and birth date. A FHIR search and `$match` carry an `OperationOutcome` entry (`suppressed`) that says the same, which `total` does not count. Its absence says nothing.
- **Changed (FH-14, H-107):** `GET /api/patients/{id}/consents` is a 403 `not_viewable` to a clinician or a nurse whom one of the consents refuses anything, for any purpose of theirs. The patient and clinical administrators are given the list as before.

- **Fixed (ER-12, H-046):** zeros in the date of death of an HL7 message (PID-29) reported a death of a living patient and held contact with them. They report nothing unless PID-30 says that the patient has died.
- **Changed (ER-12, H-021):** in an HL7 message zeros for a birth date (`00000000`, any date in the year 0000) are a missing date: the field is left blank with a warning and the rest of the message is used. Until now the whole message was refused. `clock::parse_day` and `clock::parse_rfc3339` take no year 0000. No other date is a placeholder.
- **Tested (OS-3, H-038)** — On PostgreSQL 19, migration 68 preserves a held event and rebuilds the tenant ordering index. Database tests check the 24-hour recheck limit, lease heartbeats and the recorded erasure needed to blank a payload. Only synthetic events were used. No external delivery or clinical review took place.

## [0.4.0] - 2026-12-26

With `electronic-health-record-domain` 0.5.0 and UI 0.4.0 (matcher 0.13.0, `vaccination-safety` 0.1.1, `nutrition-safety` 0.1.1). Not for clinical use.

- **Fixed in tests** — The shared TLS fixture now asks for named P-256 parameters and SHA-256 signatures. The macOS LibreSSL defaults caused Rustls to reject the generated credentials. The MLLP, sign-in and outbound TLS tests use temporary keys and loopback connections. Production TLS settings are unchanged. No external identity provider was tested.
- **Changed:** upgraded `axa` to `0.31.0` (locked `0.31.1`), `axa-test` to `0.22.0` (locked `0.22.1`), and `rust-version` to `1.99`; added migration `20261226000068_axa_outbox_0_6.sql` for `axa-transactional-outbox` 0.6.0 (`axa_outbox_owed_line` expression index, `SET search_path = pg_catalog` on `axa_outbox_payloads_guard()`, 24-hour hold bound in `axa_outbox_owed_guard()`, and `clock_timestamp()` in `axa_outbox_leases_guard()`). Refreshed `Cargo.lock` skipping the 2-day publish-age cooldown at the maintainer's request.
- **Changed (`PD-1`..`PD-6`):** container runtime moved to `FROM scratch` with minimal Debian 13.8 rootfs, numeric `USER 10001:10001`, exec-form commands, `Cargo.lock` metadata for Trivy, and offline build-context support.
- **Not verified:** migration `20261226000068_axa_outbox_0_6.sql` was checked against `axa::outbox::SETUP_STATEMENTS` by unit test, not executed on a live PostgreSQL instance locally; API container image build and offline build were deferred to CI/release workflow (Podman VM disk budget).

- **Changed (EH-20, H-009):** the `reason` of a broken audit chain says whether a row does not match its content, was made without the key, or is not a whole digest. **Half a digest is a 409**; a service with no key answered 424, "key not held". The 424's text says to treat a key name that the site never used as tampering.

- **Fixed (FH-17, H-009):** `EHR_INTEGRITY_MAC_KEY_ID` was read by nothing, so after the audit key was changed as documented every earlier row was reported as altered. It is used now, and `start` and `check` refuse a key name used twice and a former key that is not `id:hex`. **If you had set it, your rows are signed as `k1`:** add `k1:<the same key>` to `EHR_INTEGRITY_MAC_KEYS_RETIRED`.

- **Changed (FH-12, H-009): production does not start without an audit key.** `start` and `check` refuse, in every environment but development and test, unless `EHR_INTEGRITY_MAC_KEY_FILE` or `EHR_INTEGRITY_MAC_KEY` is usable. **To upgrade a deployment that ran without a key, set `EHR_ALLOW_UNKEYED_AUDIT=true` and not a key:** its earlier rows would not verify under one (FH-16).

- **Changed (OQ-FH2, H-107):** a read that only a patient's refusal closes answers staff with 403 `code: not_viewable`, "the patient's record exists, but it cannot be viewed for legal reasons", and FHIR with the same `diagnostics`. **`withheld` in a cut answer to a write is `legal-reasons`, not `refusal-of-disclosure`.** The sentence is in the 27 languages of the catalogue, machine-written but for English.

- **Added (UR-6, H-005, H-008):** `EHR_SECOND_FACTOR` refuses a sign-in whose Keycloak token does not say that a second factor was used: 403 `second_factor_required`, audited as `no-second-factor`. Off by default. New direct dependency: `base64`, already in the tree.

- **Changed (AD-68, H-001, H-021)** The HL7 ADT merge function checks the combined patient before returning a change. It now refuses birth order 3 for a recorded twin. The listener already rejected that update before writing, as confirmed over TCP with PostgreSQL.
- **Not verified** Only synthetic records and a local listener were tested. No partner feed, historical data review or clinical validation.

- **Fixed (AD-67, H-034, H-037)** FHIR next links for patients, observations and audit events retain the configured public base and path prefix. R5 self links use the same base. Without a public base the links remain relative.
- **Not verified** Tests simulate prefix removal at the router with synthetic data. No live reverse proxy, partner system or clinical review.

- **Added (AD-52, H-020):** the answer to `POST /api/patients/{id}/merge` has `access_not_moved`: `self`, `proxy` or both when such a link to the record merged away does not reach the survivor.

- **Fixed (clinical, H-012), HL7 feed (FH-11):** a message with an accent as an escape in another set (`M\XFC\ller`) was applied with a replacement character in the name. It is refused and kept for a person.
- **Added and changed (HL7 feed):** the character set in MSH-18 is used: UTF-8, ASCII and ISO 8859 are read, and the answer is in the same set. **A sender that names a set its text is not in is now refused**; UTF-8 was read whatever MSH-18 said. New direct dependency: `encoding_rs`, already in the tree.

- **Fixed (AD-66, H-016, H-021)** Matching initials and different field boundaries in a feed update preserve stored given names and the name gone by. An ambiguous explicit called-by value requires review. The read-only AC-11 check now lists earlier cases.
- **Not verified** Synthetic records only. No clinical review, live feed, production database check or repair of existing records. A different initial still counts as a correction.

- **Added (clinical, H-001, H-020):** `Patient.multiple_birth`, `{kind, order}`: a twin, a triplet or one of more, and which (MB-1). New codes: `birth_order_not_possible` and `multiple_birth_reason_required` in `error_codes`, `multiple_birth_differs` in `conflict_codes`. **A program that sends a whole record back without the field is refused with a 422 once a person has recorded it.** FHIR `multipleBirth[x]` is read and written; it was refused as an element the record cannot hold.
- **Added (clinical, H-002):** `given` narrows `GET /api/patients` and the FHIR `Patient` search, by any given name; alone it is a 400 (GN-3).
- **Fixed (clinical, H-021):** an HL7 message with only some of the given names on record took the others off the current version. It now waits for a person, unless what it sends is how the name starts or the name the patient goes by (GN-5).
- **Fixed (clinical, H-107):** `POST /api/patients/confirm` takes any given name on record, or several in their order. A patient who said a middle name got `no_match` (GN-6).
- **Added (clinical, H-016, H-021):** `Patient.names[].goes_by`: which of the given names the person goes by, often a middle name (GN-1). New code: `goes_by_not_a_given_name`. FHIR: the name part qualifier `CL`. HL7 v2: PID-5.15.
- **Changed (HL7 feed):** New records store several names in PID-5.3 as separate middle names. When the same words are already on record, the feed keeps their grouping (AD-66).
- **Changed:** `electronic-health-record-matcher` 0.13.0.
- **Fixed (UR-9):** the log says when and why Keycloak's keys cannot be fetched. With `RUST_LOG` or a filter of your own, add `axum_keycloak_auth=warn`.
- **Changed:** `electronic-health-record-matcher` 0.12.0, built from the repository by path. It was 0.10.1 from crates.io, so 0.11.0's family names (EAD-29) reach the service too: more pairs that share a verified identifier may be linked automatically by the matcher's word, which nothing in the service acts on by itself.
- **Fixed (clinical, H-021):** the HL7 feed takes a word such as `UNKNOWN`, zeros only or a sign in place of a hospital number for no number. The second person sent with it was written over the first.
- **Added (clinical, H-109):** vaccinations, where a person stands in a published schedule, and FHIR R4 `Immunization` (RC-5). Migration `20261224000063_vaccinations.sql`. The domain crate depends on `vaccination-safety`, which must be on crates.io before it (0.1.0 is, since 2026-12-24).
- **Added (clinical, H-110):** nutrition assessments and what published criteria for malnutrition say of each (EM-3, in part). Migration `20261224000064_nutrition.sql`. The domain crate depends on `nutrition-safety` in the same way.
- **Added (clinical, H-111):** in the domain crate, the rules of a fluid balance (`fluid.rs`; EM-4, NF-6), and in the service the entries (`/api/patients/{id}/fluid-entries`) and the balance of a period. Migration `20261224000065_fluid.sql`. No screen yet.

- **Fixed (UR-8):** a sign-in service whose certificate comes from a site's own authority can be used. The API trusted only public authorities when it fetched the realm's keys, whatever the machine trusted, so every request was a 401, "There were no decoding keys available". It now trusts the machine's authorities as well, or those in the file that `SSL_CERT_FILE` names. **Look at which authorities your image trusts:** they now count here.
- **Breaking, for a program that reads vital signs as FHIR** (AD-59, H-034): `/fhir/R4/Observation` and `/fhir/R5/Observation` answer at most 500 readings a page, newest first. **Follow the next link to its end for the whole list.** A page that is not the last says so in an `OperationOutcome` too. A next link is a 409 after anything is written on the patient's vital signs: search again from the first page. The JSON list is unchanged.
- **Breaking, for a program that calls the API** (from the sibling Electronic Patient Record project, numbers with an E in front): days of a consent or care relationship need `time_zone` (`EAD-9`); a second final result is refused (`EAD-25`); a birth date that cannot be read is a 400 in a search (`ERV-20`); emergency access takes no `Idempotency-Key` (`ERV-18`).
- **Fixed and changed (clinical):** the HL7 feed, dates judged by the day at the site, what a refusal of disclosure gives out, and the duplicate check. The [repository changelog](../CHANGELOG.md) of 2026-12-24 lists them. Migration `20261223000061_current_views_seek_more.sql` is irreversible.

## [0.3.0] - 2026-12-23

With `electronic-health-record-domain` 0.4.0 and `electronic-health-record-matcher` 0.10.1. Not for clinical use. Each item's detail, and what was not done or run, is in the [repository changelog](../CHANGELOG.md). This part is what is new since 0.2.1; the part after it was absorbed from the sibling electronic-patient-record repository's notes for its own 0.3.0, and some of what it lists was in 0.2.1 already.

- **Before upgrading:** run `electronic-health-record check` with the deployment's settings. The service now refuses to start with an `EHR_` name that it does not know (`FH-1`), and, in production, with a database on another machine unless `sslmode=verify-full` (`ER-2`). Deploy the UI before the service.
- **Irreversible migrations:** `20261223000062_unseen_writes.sql` as well as the first two named below; `20261220000058` was in 0.2.1.
- **Fixed, from the audit of 2026-12-22:** an administrator cannot give themselves access to a chart (`AD-2`); a message that can never be stored waits for a person, and a failing feed is not healthy (`AD-14`); an archived checkpoint is not reported as tampering (`AD-15`); a failed fetch of the sign-in keys is tried again (`AD-16`); steps on entries that came with a merge (`AD-21`); the dispute notice for an upper-case id (`AD-22`); "my record" says when a record was replaced or could not be read (`AD-23`); seven smaller faults in HL7 names and numbers, corrected results, dates of death and errors (`AD-44`); lists across patients ask the database once (`AD-47`).
- **Changed (clinical, H-107, H-108):** a refusal of disclosure no longer stops staff from writing. What they write is marked, the answer gives out nothing that the refusal closes, and whoever refuses can be told so.
- **Fixed:** patient search ignores accents, apostrophes and hyphens (`ER-11`).
- **Added:** the service's fixed sentences in Turkish, Thai, Estonian, Finnish and Icelandic; machine-written and read by no speaker (`H-051`).
- **Known and not fixed:** the HL7 feed can still match a visit number to another patient's record number (`AD-1`); a refusal limited to treatment can be passed by at the default purpose (the rest of `AD-17`); the team's task list leaves out tasks without saying so (`AD-24`). Each waits for a person's decision.
- **Hazards:** `H-107` and `H-108` are new and open. No Clinical Safety Officer is named, and no clinician has reviewed any of this.
- **Not done / not verified:** no trainers' page was written, no container image was released, and no upgrade of a database with data in it was tried.

### Absorbed from the sibling repository

- **Irreversible migrations:** this release adds forward-only migrations `20261218000058_assessment_entered_in_error.sql`
  (marking an assessment entered in error, `WL-3`), `20261218000059_break_glass_review_answers.sql` (structured answers
  on emergency access reviews, `EC-11`), and `20261220000058_axa_outbox_search_path.sql` (`axa-transactional-outbox`
  0.5.2 `SECURITY DEFINER` `search_path = pg_catalog` hardening). A release containing migrations cannot be undone by
  rolling back.
- **Added / Changed:** builds `electronic-health-record-matcher` 0.10.0 (`CQ-52`); late entries recording when a fact
  was observed or told beside when it was typed (`CA-9`); `ETag`/`If-Match` conditional read accuracy (`PR-6`);
  `FHIR Patient/$match` (`ID-6`); anonymous aggregates-only role (`AR-1`); past-time reads for problems, refusals,
  implants, adjustments, observations, results and referrals (`EH-15`); pain score scales and intervention links
  (`PN-3`, `PN-8`); drill markers on worklists, reviews and anonymous counts (`EC-10`); emergency access review
  structured answers (`EC-11`); task and suspicion pathway `rule_source` (`OM-1`); NICE NG136 blood-pressure reading
  average behind `EHR_CALCULATORS` (off by default, `OM-10`); recorded print identity version (`OM-5`); outbound TLS
  post-quantum key-exchange metrics (`PQ-5`); `authentication-verifier` 0.10 (`HO-7`); generated `who-may-read.md`
  (`VC-3`); data-quality rules catalogue checks (`DX-4`); `tests/refusal_census.rs` (`VC-6`); and dependency upgrades
  (`axa` 0.27.0, `axa-test` 0.18.0, `axa-transactional-outbox` 0.5.2, `snomed` 0.62.0, `er7` 0.5.3, `fhir` 4.2.11,
  `hl7` 0.6.0, `aws-lc-rs` 1.20, dev Keycloak 26.8.3).
- **Fixed:** combining-mark / identity edge cases from the 14 Dec audit (`AC-1`–`AC-3`, `AC-5`–`AC-11`); HL7 reader
  rejects unreadable messages before storing (`HO-2`); merges no longer hide old referrals or suspicion notices
  (`CQ-76`); patient/proxy link identity check and widening reasons (`CQ-68`); withdrawn-after-sign-off result
  `signed_version` (`EC-3`); `/fhir/R4` `fhirVersion` 406/415 refusal (`IO-17`); refusal of disclosure closing needs and
  death endpoints (`VC-6`); and unconfirmed referral cancellation returning to sender worklist as `cancel-requested`
  (**deploy the UI before the service**, `PC-4`).
- **Clinical risk / hazards touched:** new open hazard rows `H-093`–`H-106` (including `H-093` aggregates role,
  `H-094` `$match`, `H-101` non-live banner, `H-102` outages, `H-103` late entries, `H-104` downtime snapshot, `H-105`
  conditional reads, `H-106` unconfirmed cancellation); updates touched `H-001`, `H-006`, `H-014`, `H-016`, `H-017`,
  `H-021`, `H-037`, `H-050`, `H-053`, `H-054`, `H-059`, `H-079`, `H-084`, `H-085`, `H-089` and `H-091`. All ratings
  remain unvalidated; no Clinical Safety Officer is named (`AS-13` enforces closure fields).
- **Not done / not verified:** no trainers' page was written (`operations/release/checklist.md`); no clinical review or
  CSO sign-off; synthetic data only; service builds matcher `0.10.0` during the two-day crates.io publish-age wait for
  `0.10.1`; `PC-4` requires deploying the UI before the service; `fhir-validator` (Java) and full container image
  release build run in CI on tag rather than here.

## [0.2.1] - 2026-12-20

With `electronic-health-record-domain` 0.3.1 and `electronic-health-record-matcher` 0.10.1 (carrying the CQ-60 combining-mark fix). Not for clinical use. Each item's detail, and what was not done or run, is in the [repository changelog](../CHANGELOG.md).

- **Changed:** upgraded `axa` to 0.27.0 (`axa-test` 0.18.0), `aws-lc-rs` 1.20, `er7` 0.5.3, `fhir` 4.2.11, and `snomed` 0.62.0; added migration `20261220000058_axa_outbox_search_path.sql` locking `axa_outbox_owe()` and `axa_outbox_follow()` to `SET search_path = pg_catalog` (`axa-transactional-outbox` 0.5.2).
- **Changed:** moved to `electronic-health-record-matcher` 0.10.1 (`CQ-60`: an isolated alphabetic combining mark no longer counts as a given name).
- **Added / Verified:** `PQ-1` crypto inventory test covers service, fuzz, matcher, and UI lockfiles; `PQ-6` audit-chain test verifies link continuity and tampering across a scheme change (`d1.` → `d9.` → `d1.`).
- **Not done / not verified:** `chrono` remains transitively in dev-dependencies (`axum-test` → `expect-json`); `ring` remains for token signatures only (`HO-7`); no clinician review of `snomed` 0.62 or matcher 0.10.1.

## [0.2.0] - 2026-12-10

With `electronic-health-record-domain` 0.3.0; still `electronic-health-record-matcher` 0.9.0 (CQ-52). Not for clinical
use. Each item's detail, and what was not done or run, is in the [repository changelog](../CHANGELOG.md).

- **Added:** implants with their MRI safety, as FHIR R4 `Device` and R5 `DeviceAssociation` and `Device`, and read by
  id (OM-8); disclosures outside the organisation, the patient reading those they were told of, the treating team alone
  deciding not to tell, and those due a look listed (OM-4); a recorded print of a patient's page (OM-5); an average of
  readings that names its inputs and rule (OM-10); every task rule's source (OM-1); the standard versions targeted
  (OM-15); a conformance report with each release (OM-14); queued, encrypted, expiring and audited exports (OF-4);
  absolute FHIR `fullUrl` on `EHR_PUBLIC_BASE_URL`.
- **Changed:** audit rows are archived after 12 months unless set otherwise (OQ-OS7); Rust 1.100.1; `rustls` 0.23.48.
- **Fixed:** a need's date to check and a disclosure's day to look again are judged on the site's day (PA-6, OM-4).
- **Package:** `repository`, `homepage` and `documentation` are set, and the README links with full URLs (HO-8).

## [0.1.0] - 2026-12-07 (published)

0.1.0 was first published to crates.io on 2026-12-07, from commit `2da8e01dc`, so the published 0.1.0 holds the changes
made after the scaffold entry below.

### 2026-10-20

Scaffold. See the [repository changelog](../CHANGELOG.md) for what was and was not done.
