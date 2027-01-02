# Changelog — Care Pathway

## 2027-01-02 — The review queue drops pairs whose pathway was merged or deleted

- **Fixed (clinical, H-003):** with sign-in off, such a pair stayed listed and could be confirmed as ready for merge.
- **Not done / not verified:** the stored rows are kept. The full database suite was not run locally, only the review queue tests.

## 2027-01-02 — A duplicate's link opens it, and an unrelated edit keeps commas (H-014, H-015)

- **Fixed (clinical):** following a duplicate's link changed the address but kept the old pathway on screen, with its Edit and Delete. Saving any edit split values holding a comma. A failed duplicate check or merge replaced the whole pathway with the error.
- **Not done / not verified:** a list field that is edited is still split at every comma. Not tried against a running service. No clinician has reviewed the hazards.

## 2027-01-02 — The pathway pickers offer every pathway

- **Fixed:** they stopped silently at 100.
- **Not done / not verified:** not tried against a running service.

## 2027-01-02 — The time page does not show another pathway's figures (H-013)

- **Fixed (clinical):** after a pathway failed to load, the last one's figures stayed on screen.
- **Not done / not verified:** the dropping of a late answer is not tested. No clinician has reviewed the hazard.

## 2027-01-02 — Editing a pathway keeps its relationships and tags (H-012)

- **Fixed (clinical):** saving any edit removed them.
- **Not done / not verified:** what earlier saves removed is not restored. Custom care settings and identifier schemes are still dropped. Not tried in a browser. No clinician has reviewed the hazard.

## 2027-01-02 — The board does not carry a chosen person to another pathway (H-011)

- **Fixed (clinical):** after changing pathway, a segment, clock time or measure could be written to the person chosen on the pathway left.
- **Not done / not verified:** entries already written this way are not searched for. Tested with a stubbed service, not in a browser. No clinician has reviewed the hazard.

## 2026-12-31 — A change of access policy withdraws earlier exports (H-003)

- **Fixed:** a finished export stayed downloadable after the policy was changed to deny one of its pathways. An export is now served only while the policy is the one it was asked for under.
- **Before upgrading:** exports asked for before this change are refused; ask again. So is every earlier export after any policy change.
- **Not done / not verified:** a policy changed and changed back while a file is being built is not noticed. No clinician or information governance lead has reviewed this.

## 2026-12-31 — A pair advised for merging is not called merged (H-010)

- **Fixed:** the review screen called an `automerged` pair "Auto-merged" although nothing had merged it, hid it from the default list and let nobody decide it. It now says "Merge advised, not merged", is listed with the pairs still to decide (`status=undecided`, the default), and can be confirmed or rejected.
- **Not done / not verified:** confirming still does not merge. The non-English words are machine-written and no speaker has reviewed them. No clinician has reviewed this.

## 2026-12-28 — An enrolment, step or segment says when it last changed (AD-53)

- **Fixed:** nothing advanced their `updated_at`, so the API gave the creation time after a status change, a completed step or a closed segment. A database trigger now moves it. No screen here shows the field.
- **Migration:** it sets earlier changes from the audit trail.
- **Not done / not verified:** a change with no audit row is not found, and the trail's time is when it was recorded. The migration's update was run on hand-made rows, not on a copy of a real registry. Team, event and measure rows are only ever added.

## 2026-12-28 — A save no longer replaces one you did not see (H-007)

- **Fixed:** two people editing one pathway: the later save silently replaced the earlier. A read now answers with an `ETag`, and an update with `If-Match` is refused with `412` when somebody has saved since. REST and FHIR.
- **The edit screen** sends it. A refused save keeps what was typed and says that someone else saved first.
- **Still unchecked:** an update without `If-Match`, so API clients must send it to be protected; bulk import; delete and merge.
- **Not done / not verified:** the screen does not show what the other person changed: copy your text and reload. The message is machine-translated and no speaker has reviewed it. Not tried with two real users.

## 2026-12-28 — An edit moves `meta.lastUpdated` (H-007)

- **Fixed:** nothing ever advanced a pathway's `updated_at`, so FHIR `meta.lastUpdated` gave the creation time after any edit or merge, and `_lastUpdated` searched the creation time. A system that synchronised by date missed every correction. A database trigger now moves it forward with each change.
- **Migration:** it sets the time of the last change from the audit trail on the pathways that have one.
- **Before relying on a synchronised copy:** read every pathway again once. A change that happened before the last synchronisation still carries its true, earlier time, so a date search will not return it.
- **Not done / not verified:** a change with no audit row is not found by the migration. The migration's update was run on hand-made rows, not on a copy of a real registry. Enrolment, step and segment rows still never advance `updated_at`, as the code says, and their JSON answers carry the creation time in it.

## 2026-12-28 — The files of expired bulk jobs are deleted (AD-53)

- **Fixed (privacy):** the uploaded input, the output and the error report of an import or export stayed in the store for good. A process that runs jobs now deletes them after the job expires (fifteen minutes for a FHIR `$export`, seven days for a native job) and clears the job's references to them. It looks at start and every five minutes, so a file can outlive its job by that long.
- **Before upgrading:** the first sweep deletes the files of every job that has already expired and ended. Copy any you still need; the API has not served them since they expired.
- **Not done / not verified:** a file that no job's row names is not looked for. With the local store on disks that machines do not share, a sweep on one machine takes another's file for already gone and forgets it. Deleting from an S3 store was compiled and not run.

## 2026-12-27 — Review open enrolments (AD-49, H-006)

- The [operator check](operations/ad-49-open-enrolments.sql) finds open enrolments left on retired or missing pathways and groups repeated enrolments by person and live pathway. It omits person references. It cannot tell whether a repeat was deliberate or restore a missing enrolment.

## 2026-12-27 — Continue duplicate review after an empty page (AD-53, H-003)

- The review screen follows the signed next link and restarts the pending list when a decision changes page positions. A refused read clears the list. A 404 on a decision hides that pair. Tested with synthetic responses. Concurrent edits by other reviewers may still shift offsets between requests.

## 2026-12-27 — Review pairs require two readable pathways (AD-53, H-003)

- With sign-in enforced, batch scans skip denied probes and candidates. An unreadable or retired pathway hides the pair and its decision in the audit trail. A reviewer cannot decide a hidden pair. PostgreSQL tests use synthetic data. Export permissions still reflect the time of the request.

## 2026-12-26 — Search by last update (AD-53, H-003)

- FHIR searches now filter visible pathways by `meta.lastUpdated` before the page fills. A bad date stops the search. Text searches still examine at most 1,000 index hits. No external client or clinical workflow was tested.

## 2026-12-26 — A file that no job names is deleted (ER-6)

- **Fixed (privacy):** an upload, an export or an error report was left in the store, with no job that names it, when its job's row could not be written or the job was cancelled while the file was being written. The file is now deleted. One whose row may name it stays, and is logged.
- **Changed:** a file that could not be written in full is removed from the local store.
- **Not done / not verified:** files left before this are not looked for, and a process that dies between the two steps still leaves one. The files of a finished job are never deleted (AD-53). Deleting from an S3 store was compiled and not run.

## 2026-12-26 — The Share menu no longer passes on a sign-in link (FH-10, H-003)

- **Fixed (security):** in the care pathway UI, the page an emailed sign-in link opens put the link's token into its Share menu: the LinkedIn, Reddit, Bluesky, Mastodon and email links, and "Copy link". When the sign-in service was unreachable the token was not used up, so whoever received such a link could have signed in as that person. The menu on that page now gives the sign-in page's address.
- **Fixed:** the same UI's sign-in form showed a general error page when the sign-in service was unreachable. It now says that the link could not be sent.
- **Clinical risk:** H-003 names the fault and its test. No score or status changed.
- **Not done / not verified:** the token stays in the browser's address bar and history. Whether a link was ever shared this way is not known.

## 2026-12-25 — Four more ways that two pathways were wrongly read alike (H-001, H-002)

- **Fixed:** two pathways of one provider whose code holds only an accent, with no letter under it, were a certain match. Such a code is none now.
- **Fixed:** a condition's coding system and code were joined by a colon before they were compared, so two different ones could read the same. In the audit's example, two pathways of one title and different conditions scored 1.0.
- **Fixed:** a blank condition code, or a word such as "unknown", counted as a condition that two pathways share.
- **Fixed:** the check of a configuration let through weights too large to add up, and the score was then not a number.
- **Before upgrading:** a pair may score differently from before if a condition code is blank or such a word, or a system or code holds a colon.
- **Clinical risk:** it lowers H-001 and H-002, which name the faults and their tests. No score or status changed.
- **Not done / not verified:** the first two were found by the audit in made-up records and no such record is known; pathways already merged are not looked for. No browser test was run here, no service test sends such records, and the project this was copied from was not looked at.

## 2026-12-25 — "N/A" is not an identifier, and no longer makes an import overwrite pathways (H-001, H-007)

- **Fixed (data loss):** an import takes a pathway's identifier, or its provider and code, as the key that says which pathway a row updates. A word such as "N/A", "unknown" or a dash was taken as one too, so each row that held it overwrote the pathway of the row before, and the job ended as completed. Of four such rows, two pathways were left. Such a value is now no key: the row's next key is used, and a row with none goes through the duplicate check.
- **Fixed:** two pathways of any providers that both had "N/A" as a guideline id, a Wikidata id or a web address, or two of one provider that both had it as a code, were a certain match. They no longer are, and "N/A" beside a real value is no longer a contradiction.
- **Before upgrading:** a file whose rows have only such a word for a key, and no `pid`, now creates pathways each time it is sent, and sends the likely duplicates to review.
- **Clinical risk:** it lowers H-001 and H-007, which name the faults and their tests. No score or status changed.
- **Run here:** the matcher's and the service's tests, with those that need a database on PostgreSQL 19; the new ones fail on the old code.
- **Not done / not verified:** the list of words is short and English only. The API still accepts such a word in a pathway. Pathways already overwritten or merged are not looked for; the audit trail has what an overwritten one said. No browser test was run here.

## 2026-12-25 — Two different pathway codes are no longer read as one (H-001, H-002)

- **Fixed:** the duplicate check compared pathway codes on the letters A to Z and digits only. Two codes of one provider that differ in other letters, such as 脳卒中-1 (stroke) and 糖尿病-1 (diabetes), were one code, and the pathways a certain match. Letters and digits of every script count now.
- **Fixed:** a code with no letter or digit in it, such as a dash, counted as a code in the score. Two of them raised it: "Stroke pathway" and "Sepsis pathway" went from 0.80, no match, to 0.87, a match. One beside a real code lowered it. It now counts as no code.
- **Before upgrading:** a pair may score differently from before if either code has other letters or is blank.
- **Clinical risk:** it lowers H-001 and H-002, which name the two faults and their tests. No score or status changed.
- **Run here:** the matcher's tests, which fail on the old code; a mutation run of the matcher; the service's tests, with those that need a database on PostgreSQL 19.
- **Not done / not verified:** Pathways already merged under the old rule are not looked for. No browser test was run here, and no service test sends such codes. The project this was copied from was not looked at.

## Unreleased — The UI in more languages (H-009)

- **Added:** more UI languages and regional locales; see the UI's changelog.
- **Clinical risk:** a wrong translation could change what a reader understands. H-009 added, `open`. All translations are machine-written and unreviewed.
- **Run here:** the i18n unit test, the type check and lint.
- **Not done / not verified:** no browser, end-to-end or native-speaker check.

## 2026-12-23 — A pathway older than the newest thousand is found and counted (AD-47)

- **Fixed:** `GET /fhir/PlanDefinition?_id=` looked among the newest 1,000 pathways, so an older one was not found by its own id. It is now looked up. A search with no text and no id read the same 1,000; it now goes on until its page is full.
- **Fixed:** `Bundle.total` was the number of resources in the answer. It is now there only when every match is in the answer, and left out when more match, as FHIR allows.
- **Fixed:** the five insight views were worked out from the newest 1,000 and gave that as the total, so with more the coverage view could report a gap that an older pathway fills. They now read every pathway. The caseload view reads the pathways that people are enrolled on, so the care setting of an older one is no longer "unspecified".
- **Before upgrading:** a client that needs `total` on every search must cope without it. `_count` over 1,000 gives 1,000.
- **Clinical risk:** it lowers one that no hazard names: a reader told that a condition has no pathway when it has one.
- **Run here:** the FHIR, insight, instance and record-level database tests on PostgreSQL 19, and clippy. The new test, with 1,002 pathways, fails on the old code. The rest is left to CI until 2026-12-25.
- **Not done / not verified:** the cost was not measured: an insight view of a very large registry reads and holds all of it. A text search still takes at most 1,000 hits. The public flow metrics still cover the newest 1,000 pathways. The capability statement offers `_lastUpdated`, which the search accepts and ignores.

## 2026-12-23 — A masked provider sent back is not saved as asterisks (AD-48 d, g; H-004, H-007)

- **Fixed (data loss):** somebody who is shown the masked view and may write changed a pathway and saved it, and the provider's name and id were replaced by asterisks. A value that is exactly the masked form of the stored one now leaves the stored one as it is, by REST, FHIR and bulk import. Any other value still replaces it.
- **Fixed (privacy):** a provider name or id of four characters or fewer was shown whole under the mask, and one of five to seven nearly so. A value of fewer than eight characters is now hidden whole.
- **Hazards:** H-004 and H-007 name the rules.
- **Run here:** the masking unit tests, and the masking database test on PostgreSQL 19, which fails on the old code. The rest is left to CI until 2026-12-25.
- **Not done:** pathways that already hold asterisks are not looked for; the audit trail has the value they had before. If the provider changes between a masked read and the save, the asterisks are still stored. A masked export imported as **new** pathways stores them too.

## 2026-12-23 — A cancelled export stays cancelled, and a failed import can be sent again (AD-48 c, f)

- **Fixed (privacy):** an export that was cancelled while it was being made was marked completed when the work ended, and was then served. A finish, a failure and a cancel now lock the job and look at it again: a cancelled job stays cancelled, and one that has ended is not cancelled.
- **Fixed:** when an import could not be stored or queued, its job kept the idempotency key, so a retry was answered 202 with a job that never ran. The job is now marked failed and gives up its key, so a retry starts a new one. The same holds for an export that could not be queued.
- **Corrected:** a comment said that the file of a cancelled job is swept later. Nothing deletes stored files.
- **Run here:** 24 job tests on PostgreSQL 19, two of them new, which fail on the old code. The rest is left to CI until 2026-12-25.
- **Not done:** **the files of exports and imports are never deleted**, neither when a job is cancelled nor when it expires: an operator has to delete them. An import that is already running is not stopped by anything. If the process dies between saving a job and queueing it, the job keeps its key and is called lost after 15 minutes: send it with a new key.

## 2026-12-23 — A hold that meets a close does not reopen the enrolment (AD-48 e)

- **Fixed (safety, H-008):** a hold sent at the moment somebody closed the enrolment put it back on the caseload, on hold, with a closing date. A new review date or a new tier could land on a closed enrolment in the same way. Each now locks the enrolment and checks it again, and is refused with 422.
- **Fixed (audit integrity):** the change, its event and its audit row are written together. Before, a failure in between left a change with no audit row.
- **Hazard:** H-008 added, `controlled-unreviewed`.
- **Run here:** the nine enrolment database tests on PostgreSQL 19, one of them new, which fails on the old code. The rest is left to CI until 2026-12-25.
- **Not done:** enrolments reopened before this version are not looked for: they have a closing date (`closed_on`) and the status `active` or `on_hold`. The clock, steps, team and free events of a closed enrolment can still be changed, as before.

## 2026-12-23 — A merge keeps the duplicate's relationships and tags (AD-48 b)

- **Fixed:** a merge dropped the relationships and the tags of the pathway that goes, without a word. They now move to the survivor, except a relationship between the two, which would relate the survivor to itself.
- **Added:** the merge names every field of a pathway, so a new field does not compile until someone says what a merge does with it.
- **Run here:** the merge's unit tests. The extended database test `merge_folds_duplicate_into_survivor` is left to CI.
- **Not done:** merges already made are not corrected; the merge history holds the duplicate as it was. A third pathway that names the duplicate still names it.

## 2026-12-23 — The image instructions name files that exist (AD-45)

- **Corrected:** the service's `AGENTS.md` and the comment in its `Containerfile` gave a build command with a file and a folder that are not here. The context is `modules/care-pathway`, as the `Containerfile` already needed.
- **Not run:** the image was not built with the command as written.

## 2026-12-23 — Writes that meet keep what was saved, and an erasure reaches retired pathways (AD-38)

- **Fixed (safety, H-007):** a merge worked out its result before it locked the two pathways, so a correction saved in between was lost. It now merges what it reads under the locks.
- **Fixed (privacy):** an update that met an erasure put the erased content back. An update of a pathway that has been deleted, merged away or erased since now answers 404 and writes nothing. In a bulk import such a row is counted and listed as an error.
- **Fixed (privacy):** erasing a pathway that was already deleted or merged away answered 200 and left its content in the database. It is now erased, with its copy in the merge history and its name in stored events.
- **Fixed (privacy):** a database error during an erasure was taken as "no such pathway" and answered 200. It now fails with 500. The FHIR read, update and delete no longer answer 404 for a database error.
- **Fixed (audit integrity):** a delete that met an edit made the record look tampered with.
- **Fixed:** a merge of a pathway with itself was let through when its id was written in two ways (capitals, no hyphens), and would have deleted it.
- **Changed:** the erasure's answer has a new field, `merged_into`: the pathway that took over the erased one's data and still holds it. The merge history row is written with the merge, so a merge whose history cannot be written now fails. With the `memory` transport audit rows are written in the same transaction as the change; one that cannot be written still does not stop it.
- **Corrected:** the specification said an erasure clears the record's digest. It is taken again over the empty record.
- **Hazard:** H-007 added, `controlled-unreviewed`.
- **Run here:** 35 database tests by name on PostgreSQL 19, seven of them new, six of which fail on the old code; the unit tests. The rest is left to CI until 2026-12-25.
- **Not done:** two people who edit the same pathway still overwrite each other: the later save wins and nobody is told (there is no `If-Match`). Pathways "erased" after a delete or a merge before this version still hold their content: erase them again. Corrections lost to earlier merges are not looked for. An erasure does not reach the pathway merged into, events already sent, another replica's recent events, names on recent link events held in memory, export files until they expire, or backups; and a search index write still under way from an earlier update can bring the old text back into that index until it is rebuilt.

## 2026-12-23 — Audited reads that meet no longer look like tampering (AD-37)

- **Fixed (audit integrity):** two audit rows written at the same moment outside a transaction could both follow the same row, and verification then reported a break, as if the trail had been altered. This was so for every audited read (`CARE_PATHWAY_AUDIT_READS`) and, with the `memory` transport, for every write. Each append now runs in a transaction, so its lock holds until the row is saved.
- **Corrected:** the documents said this happened only with the `memory` transport.
- **Not done:** breaks already in a trail stay, and verification cannot tell them from tampering; its text says so. While old and new versions run side by side a fork is still possible. Audited reads now wait for each other for a little longer; nobody measured how much.
- **Run here:** 26 database tests by name on PostgreSQL 19, one new, which fails on the old code; the unit tests. The rest is left to CI until 2026-12-25.

## 2026-12-23 — Two reports no longer give away what they withhold (AD-36)

- **Fixed (confidentiality, H-003):** a stitched journey checked only the first enrolment, then followed and timed the others, so a reader saw the times of a pathway they are denied, and where the patient went next. Each local leg now takes the decision that opening it takes, and the walk stops at one the reader may not see. Only with sign-in on; without it every leg is still shown.
- **Fixed (privacy):** a cohort of fewer than five withheld its percentiles but still gave the exact lead time of a cohort of one, as a ratio's `denominator_ms`. It now gives its size and the attrition counts only.
- **Changed (behaviour):** for such a cohort `time-analysis` answers `null` for every other `cohort` figure and for `compliance`, or leaves them out with `?mode=remove`. A score against a standard is no longer available below five patients. The time page shows the size and the reason.
- **Not done:** two cohorts of five or more that differ by one patient, as `?status=` can make them, can still be subtracted from each other. The attrition trail still says how many of a small cohort have a clock that does not run forward. A leg in another service is checked by that service.
- **Run here:** 15 database tests by name on PostgreSQL 19 (the two changed for this fail on the old code), the unit tests, and the time page's 9 browser tests. The rest is left to CI until 2026-12-25.

## 2026-12-23 — Every read of a pathway takes the reader's permission (AD-7)

With sign-in on; with it off, only the masked view (now audited) and a native job's id on the FHIR status route (now 404) change.

- **Fixed (confidentiality):** the insights pages, merge history, audit trail, event stream and masked view showed pathways the reader is denied, and provider fields that should be masked. Each now takes the decision that opening the record takes.
- **Fixed:** anyone who could read could take every pathway, unmasked, by FHIR `$export`. It now needs the permission of the native unmasked export.
- **Fixed:** native and FHIR exports leave out what the person asking may not read. An export can be followed, downloaded and cancelled only by that person.
- **Changed (behaviour):** an administrator no longer sees other people's bulk jobs. Jobs queued before this change fail and must be submitted again. A coverage gap can now be a pathway the reader may not see; the view's note says so.
- **Privacy:** an export job now stores the caller's id, e-mail address and attributes with it, because a policy may decide on them.
- **Hazard:** H-003 and H-004 have new controls and evidence; their status is unchanged.
- **Run here:** two new database tests and 48 existing ones on PostgreSQL 19, by name; the unit tests. The new tests were not run against the old code. The rest is left to CI until 2026-12-25.
- **Not done:** the review queue still lists pairs of pathway ids and scores, without names, to every reader. A permission withdrawn between asking for an export and its run is not noticed. Two providers whose masked ids look alike are counted as one in the provider and variant views of a reader who sees masked data. One query file under `.sqlx` that nothing uses any more is still there.

## 2026-12-23 — Merging or deleting a pathway no longer hides its patients (AD-6)

- **Fixed (clinical):** a merge retired the duplicate and left its enrolments on it. With sign-in on, those patients left the caseload, the overdue reviews and the stalled list, and their pages answered 404. The enrolments, closed ones included, now move to the survivor in the merge's transaction, with an audit row each.
- **Changed (behaviour):** deleting or erasing a pathway answers 409 while anyone is actively enrolled or on hold, on the native and the FHIR route. Close the enrolments or merge the pathway first. For erasure this delays a legal request until someone has dealt with the patients; that order is ours, and no data protection officer has reviewed it.
- **Fixed:** someone could be enrolled on a pathway at the moment it was retired. Enrolling now waits for the retirement, then answers 404.
- **UI:** a refused delete says why (it said nothing before); the list of patients is read again after a merge; a list that cannot be read is no longer shown as "No instances enrolled". The new texts are machine-translated and unreviewed.
- **Hazard:** H-006 added, `controlled-unreviewed`.
- **Run here:** 19 database tests by name on PostgreSQL 19, three of them new, and the page's 12 browser tests. The rest is left to CI until 2026-12-25.
- **Not done:** enrolments hidden by an earlier merge or delete are not brought back. A patient on both merged pathways has two enrolments on the survivor, and nothing points that out. Closed enrolments of a deleted pathway are still unreachable with sign-in on.

## 2026-12-23 — The vendored libraries' tests run (AD-40)

- **Fixed:** the tests of `authentication-verifier`, `integrity-mac` and `entity-ref` were built and never run. `cpw-rust-test` runs them, with every feature. All pass; no fault was hiding.
- **Not run:** `every_example_policy_parses` is marked `#[ignore]` with the reason: it reads `examples/policies`, which stayed in the original repository. Nothing here checks an example policy.
- **Added:** gate `cpw-database` and CI job `cpw-db` run the service's 134 database tests on PostgreSQL 19 (CP-2).
- **Not verified:** one of them was run here this way. The rest, and PostgreSQL 19 for all of them, are left to the first CI run.

## 2026-12-22 — CP-7: browser tests and the container image

- **Verified:** the UI's 27 Playwright tests pass; the service image builds from `modules/care-pathway` (205 MB) and its CLI runs.
- **Changed:** `playwright.config.ts` takes `PW_PORT` and serves on `127.0.0.1`; the registry-grid test takes its cookie host from `baseURL`; new gate `cpw-ui-browser` (in `--full` and the `cpw-ui` CI job); the service `Containerfile` copies from this layout and has a header that says how to build; new `.containerignore` (and the `.dockerignore` symlink).
- **Not done:** the container was not started or health-probed; default features only; no CI job builds the image; the hosted run of the browser gate is pending.

## 2026-12-22 — CP-9: checked arithmetic and settings that say when they are wrong

- **Changed:** the service's 53 hits against `spec/rust-checked-arithmetic` are rewritten (see `tasks.md` CP-9) and this module's baseline in `scripts/check-checked-arithmetic.py` is removed. New: `src/checked.rs`, `src/envcfg.rs`.
- **Behaviour change:** a setting that is supplied and invalid no longer falls back to its default silently: the affected feature does not start (or the pass fails) and the error names the setting. The 0 values of `CARE_PATHWAY_EVENT_RELAY_INTERVAL_SECS` and of the flow-metrics bounds, previously raised to 1 or replaced by the default, are now errors. Operators who relied on a typo falling back to the default must fix the value.
- **Verified:** clippy `-D warnings`, 529 unit tests (6 new), the arithmetic gate, `--features fluvio` compiles, and the 132 database tests pass against PostgreSQL 18.
- **Not done:** no end-to-end test that boots the service with a bad setting; the `fluvio` build was checked, not run against a broker; the unused `mimalloc` dependency warning in the service manifest remains.

## 2026-12-22 — CP-2: the database suites run

- **Verified:** the service's ignored tests, against PostgreSQL 18 (alpine) from `compose.test.yaml`: 13 library tests, the 99-test request suite and every integration binary passed, 0 failed, including the three the hazard log names for H-003, H-004 and H-005. The H-003 to H-005 residual text no longer says "not run".
- **Fixed:** `compose.test.yaml` and `compose.fluvio.yaml` pointed at `../../ci/`; after the copy it is `../ci/`.
- **Not done:** no gate or CI job runs them; PostgreSQL 19 was not tried; the `fluvio`, OTLP and post-quantum suites need features or services that were not enabled, so they ran no tests; the UI browser tests and the container build are CP-7.

## 2026-12-22 — CP-4: what is and is not in this repository

- **Added:** [spec/this-repository.md](spec/this-repository.md): what is present, and what the service does without the authentication entity, the link graph, the sibling entities, the event broker and the shared `agents/share/*` documents. A note linking to it heads the module, entity, service, UI and matcher documents. 102 references to `agents/share/*` are marked "(not here)"; sibling-entity and project-root statements were reworded.
- **Corrected:** hazard H-005 said the API requires a verified token. It does only when `CARE_PATHWAY_REQUIRE_AUTH` is on, and it is off by default; the title, control and residual risk now say so. The hazard stays `controlled-unreviewed`.
- **Follow-up, same day:** the 102 "(not here)" markers had been inserted inside the file names (`x (not here).md`); they now follow the name. The framing sentences in the purpose, scope, glossary, functional and non-functional requirement, compliance and reference documents and the matcher and service indexes were reworded to "original family … not in this repository".
- **Not done:** the bodies of the long service and UI specs (about 2,400 lines together) still use the family's words; the `mxi` cookie and key-domain names are unchanged on purpose (renaming changes behaviour); no clinician or documentation reviewer has read the changes.

## 2026-12-21 — Copied from main-x-service and integrated

- **Added:** the `care-pathway` entity of the author's `main-x-service` repository: a matcher library (`care-pathway-matcher`), a registry service (`care-pathway-service`, Axum and `axa`, PostgreSQL, 42 migrations) and a SvelteKit UI, with the entity's `spec/` and `agents/`. Renamed to this repository's convention (`-with-rust`, `-with-svelte`; `Dockerfile` is `Containerfile`). The three sibling libraries the service needs by path (`entity-ref`, `integrity-mac`, `authentication-verifier`) are vendored beside it, with their `src`, `benches` and manifests only. The licence expression is this repository's. A hazard log (five hazards, none accepted or closed), a reviewer list, the pinned toolchain and the licence texts were added. The link-graph producer fixtures the service's contract test reads were copied into its `tests/fixtures/producers/` (the care-pathway ones only).
- **Changed to build here:** two unused dependencies removed (`include_dir` from the service and its SOUP register, `mimalloc` from the matcher); four broken rustdoc links made plain text, so that rustdoc with private items and `-D warnings` passes; one test now reads its fixtures from the service's own `tests/fixtures`.
- **Verified here:** the matcher (fmt, clippy, doc, 88 unit tests and its integration tests), the service (fmt, clippy, doc, `cargo deny`, 523 database-free tests), the three vendored libraries (fmt, clippy, `cargo deny`), and the UI (lint, check, 140 unit tests).
- **Not done or not verified:** the service's about 130 database tests (`#[ignore]`) were not run: they need PostgreSQL 19, and the hazard evidence for H-003 to H-005 rests on three of them; the UI's browser tests, the benches, the fuzz targets and the vendored libraries' own tests were not run (the libraries' tests were not copied); the container image was not built; no sign-in is configured (the token issuer is another service, not in this repository); links to the original repository's shared documents (`agents/share/*`, other services) were turned into plain text; the documents still describe a federation that is not here; no clinician reviewed the matching weights, the sensitive-code list or anything else; the hosted CI has not run the `cpw` jobs. Not for clinical use.
