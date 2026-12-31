# Runbook

## Check charge links (AD-103)

Use [the charge link check](ad-103-charge-links.sql) with a read-only role
on a synthetic PAS test database. It needs the charge ID and account and
visit links on `charges`, the ID and person on `accounts`, and the ID,
person and deletion mark on `encounters` and `appointments`.

```sh
psql -X -v ON_ERROR_STOP=1 --dbname="${DATABASE_URL:?Set the read-only PAS test URL}" \
  -f operations/ad-103-charge-links.sql
```

Check the exit status before using the output. Discard partial results on
failure. A row identifies a missing visit, a visit now on a different record
or a deleted visit. Check the posting audit and subsequent changes with the
billing team. A row alone does not establish a posting error. Do not move
or reverse a charge automatically.

For new charges, a rejected link is a validation error. A DFT acknowledgement
of `AE` naming FT1-4 means none of that message's charges were posted.
Check the original transaction time with the sender before resubmission.
A blank FT1-4 uses the posting time. Earlier substituted dates cannot be
identified from the charge alone.

A supplied UTC offset must have one sign and four digits. Check for a
second sign if a booking start is refused or an ADT acknowledgement
says `time=received`. The latter means the event was recorded at receipt
time. Check that record before considering a retry.

## Follow-up after a person merge (AD-99)

Pause merge deliveries and drain old servers and workers before running
`pas-migrate up` through migration 108. Upgrade the API, queue worker and
UI together. Older versions cannot read the new status and task kind.
Check the following with synthetic records before resuming deliveries.

1. Merge two people with active patient-initiated follow-up for the same service.
   Check `GET /api/pifu/due-reviews` for the incoming episode under the surviving
   person with status `merge_review`. The episode audit names the other episode.
2. Check for one `pifu_merge_review` booking task per incoming
   conflict. Match `subject_id` to the episode ID. If the task is missing,
   use the review list while investigating the merge audit and queue sync.
3. Have staff check both sets of instructions and outstanding requests.
   Claiming the task makes no decision. A named reviewer may discharge or
   extend a selected episode only at or after its own expiry and after its
   requests have been handled. An extension that would leave two active
   episodes for a service returns a conflict. Refer unresolved cases to the
   responsible team. The next sync closes the task after a successful review.

Migration 108 cannot identify records stranded by earlier merges. Run the
[follow-up check](ad-99-follow-ups.sql) with a read-only PAS account on a
synthetic test database from the module root.

```sh
PGOPTIONS='-c default_transaction_read_only=on' psql -X -v ON_ERROR_STOP=1 \
  --dbname="${DATABASE_URL:?Set the read-only PAS test URL}" -f operations/ad-99-follow-ups.sql
```

Discard partial results on failure. For each episode and other ID, check
`recorded_merge` for a direct merge from the episode's person to that ID.
`requests` counts requests naming that other ID, including the unhandled
ones counted in `open_requests`. Zero means no requests for that pair.
A later merge can leave requests on a different survivor. Check every row
for the episode, including handled requests and closed episodes.

A merge that moved no rows may have left no local audit pair. Without
a request mismatch the episode can then be absent from the report.
Compare the full list of retired IDs from person-service with episode
owners even if the report is empty. Verify identity and the merge chain
with the responsible team before acting on any request. Do not move records,
replay merges or infer identity from a shared service or a mismatch.

A downgrade fails if review states, queue history or saved views use the
new values.
Keep those records and roll forward.

## Incomplete inbound texts (AD-100)

Pause deliveries and drain old writers before running `pas-migrate up` for
migration 107. Resume with the new writers. Allow time for the constraint
check and staff index rebuild. Send a synthetic text with 535 characters and
check the last words in `GET /api/inbound-texts/open`.

Review open items oldest first. Check `body_complete` before relying on the
words shown. False means the copy ends at 4,096 characters or a NUL was
replaced. Null means an older copy may already have lost its ending. Confirm
the original wording through an authorised source before acting. Check the
outcome first because an opt-out may have taken effect. Mark the item handled
only after review. Avoid copying personal text into tickets or logs.

The upgrade cannot restore missing words or previously refused texts. A
downgrade refuses to discard longer bodies or an incomplete flag. Keep the
upgraded schema and investigate instead of trimming records to fit.

## Retry voice presses (AD-102)

Drain old voice and reply-link handlers. Apply migration 109 with `pas-migrate up`
before upgrading all writers. An older server cannot save or replay an answer.
A downgrade refuses to drop saved answers. Preserve them and roll forward.

Use a fresh non-nil UUID as `press_id` for each physical key press in
`POST /api/write-back/ivr/press`. After a delivery failure retry with the same
carrier identity, token, ID, state and digit. Callers without a carrier identity
share one scope. Before link expiry an exact retry of a completed press repeats
the original words, including a held cancellation or a request for a callback.
These words describe the original action. Use the appointment record for current
details. A menu can change. Always send the latest state for a new choice.

With a synthetic appointment, cancel with 3 then 1. Redeliver the second press
and check for identical final words and one cancellation. A new press ID or
an expired link must end the call without replay. Earlier actions and presses
without an ID have no receipt. Check uncertain outcomes with staff before
placing another call. Keep tokens and spoken answers out of logs.

## Retry inbound texts (AD-102)

Drain old text handlers before relying on FR-287. There is no schema change.
If storage fails or a response is lost, retry the original text with the same
verified carrier, sender and message ID. This includes STOP. A committed
request returns its saved outcome and reply text with `duplicate: true`.
A failed commit leaves no new appointment change, staff task or opt-out.
Keep failed deliveries available for retry and escalate persistent failures
through the existing support process. Do not copy message bodies into logs.

Check earlier failures against authorised delivery and appointment records
before taking action. Older handlers could change a record without saving
the text. A missing receipt alone cannot tell you what happened. This retry
procedure does not apply to voice key presses.

## Carrier message IDs (AD-101)

Pause inbound deliveries and drain old PAS instances before applying migration 106
with `pas-migrate up`. The old writer requires a globally unique message ID. Resume
deliveries only with the upgraded writers. Check with synthetic messages that two
carriers can use one ID and a retry on the same carrier returns the stored result.

Use a stable carrier ID across retries and credential rotation. Keep names distinct.
For signed requests PAS uses the verified carrier. For texts submitted without that
credential it uses the supplied carrier label. Unlabelled submissions share one scope.

A reply of uncertain origin from before the upgrade keeps its old protection across
carriers. Review any conflict against the original delivery records. A missing opt-out
or cancellation cannot be reconstructed from a rejected delivery. Do not replay a
batch blindly. Once two carriers have used the same ID, the old schema cannot represent
both rows and the downgrade fails. Keep both rows and use the upgraded service.

## Check group cancellations (AD-49, FR-183, H-25)

Run [ad-49-group-cancellations.sql](ad-49-group-cancellations.sql) with a read-only PAS account.
Restrict the results to authorised booking staff.

```sh
PGOPTIONS='-c default_transaction_read_only=on' psql -X -v ON_ERROR_STOP=1 -f operations/ad-49-group-cancellations.sql
```

Compare the listed appointments against cancellation requests from the booking team and
carriers for the period when the site ran the affected version. Check upcoming appointments
first and review past no-shows before acting on them. Include slots that were once groups,
even when they now take one person. The audit can only show capacity changes it retained.

A rejected reply may represent a deliberate hold. A null `last_rejected_at` means no matching
rejection is recorded. Failed transactions could leave no trace, so check those rows too.
Use the usual contact and review process to resolve discrepancies. Never cancel, release
a place or change an attendance record solely from this list.

## Check communication needs after a merge (AD-49, FR-270, H-28)

Run [ad-49-merge-needs.sql](ad-49-merge-needs.sql) on PAS with a read-only account.
Keep the output inside the authorised review team. It contains person IDs and contact choices.

```sh
PGOPTIONS='-c default_transaction_read_only=on' psql -X -v ON_ERROR_STOP=1 -f operations/ad-49-merge-needs.sql
```

Check both IDs with person-service, including any later merge of the target. For
`profile_left`, compare both profiles for letter-only delivery, language, interpreter,
accessibility and contact choices. Check `missing_refusals` against the current permissions
for surveys and experiments. For `withdrawal_missed`, check the withdrawal and subsequent
agreement before using WhatsApp. Resolve discrepancies with the patient through a verified
channel and record a named review. Never copy details or send a message on the report alone.

**Coverage.** An older merge that moved no other rows may have no audit pair. The inbox
records an event ID without the two person IDs. For a full review obtain the authorised
merge history from person-service. In a local copy of the query add
`UNION SELECT retired_id, target_id FROM review_pairs` at the end of the `pairs` CTE,
using a read-only relation of those two UUID columns from that history. Keep identifiers
out of command lines. An empty result cannot establish that no need was ever lost.

## Check recurring visits (AD-49, FR-268, H-26)

Older series can be an hour out after a clock change or miss a week at New Year.
Run [pas-check-series](../patient-administration-system-with-rust/src/bin/check_series.rs)
from the patient administration directory against a synthetic test database. Use an
authorised read-only account. The command reads across series outside the API.
It needs only `id`, `start_datetime` and `rule` on `appointment_series`, and
`id`, `series_id`, `start_datetime` and `deleted_at` on `appointments`.

Set `PAS_TIMEZONE` to the clinic's IANA time zone when the visits were planned.
The series does not record that zone. Do not guess it from the UTC start.

```sh
APP_ENV=test PAS_TIMEZONE="${PAS_TIMEZONE:?Set the clinic time zone}" \
  DATABASE_URL="${DATABASE_URL:?Set the read-only PAS test URL}" \
  cargo run --quiet --locked -p patient-administration-system --bin pas-check-series
```

Check the exit status first. On failure discard any partial output. On success, each
line is one JSON object. Keep these identifiers and times within the rota review.

| Finding | What to review |
| --- | --- |
| `difference` | At this UTC `start`, compare `planned_count` with the list of `appointment_ids`. An empty list means a gap. A zero count means an extra recorded start. A different hour or week can produce both findings for one series. |
| `uncheckable` | Review the saved rule for this `series_id` separately. It could not be expanded reliably. |

The check includes cancelled and past visits, and excludes deleted appointments.
An empty result means the remaining starts agree with the plans in this zone.
Check for deliberate changes before acting. The report cannot establish the cause,
confirm attendance, change bookings or send reminders.

## Other operational checks

**Overlapping appointments for one clinician (AD-49, FR-101, H-33).** Earlier releases could
assign a clinician to a recurring visit and a slot at the same time. An authorised operator
can run the [double booking check](ad-49-double-bookings.sql) from the patient administration
directory with a read-only PAS account. Use synthetic data only.

```sh
PGOPTIONS='-c default_transaction_read_only=on' psql -X -v ON_ERROR_STOP=1 "${DATABASE_URL:?Set the PAS database URL}" \
  -f operations/ad-49-double-bookings.sql
```

Review each pair of appointment IDs, statuses and times with the rota team. Keep identifiers
within that review. Three overlapping visits can produce three pairs. Check the original
schedule before taking action. The report changes nothing and cannot establish attendance.

The check includes past visits, series and appointments on different practitioner schedules.
It omits cancelled, missed and deleted visits, invalid time ranges, appointments with no
identifiable clinician and pairs on one schedule, which may allow multiple places. It compares
the times still on the appointments. An empty result cannot rule out a clash before a move,
a cancellation or a change of schedule owner.

**Free slots during recorded absences (AD-49, FR-267, H-24).** Earlier releases could mark a slot
free after a rebooking or a FHIR update while the clinician or room was still away. An authorised
operator can run the [slot check](ad-49-free-slots.sql) from the patient administration directory
using a read-only PAS account. Use synthetic data only.

```sh
PGOPTIONS='-c default_transaction_read_only=on' psql -X -v ON_ERROR_STOP=1 "${DATABASE_URL:?Set the PAS database URL}" \
  -f operations/ad-49-free-slots.sql
```

Review the owner, schedule and both time ranges with the rota team. Keep the identifiers within
that review. A slot appears once per overlapping absence, so count distinct slot IDs when counting
slots. The report includes past dates. It cannot establish the cause or who attended. Do not book,
withdraw an absence or edit a row on this evidence alone. An empty result rules out only free slots
overlapping a recorded, unwithdrawn absence. It says nothing about existing bookings or unrecorded leave.

**More than one active bed for one person (FR-262, H-27).** Earlier admissions and merges of two
admitted records can leave separate encounters holding beds for one person. An authorised operator
can run the [bed check](ad-49-active-beds.sql) from the patient administration directory against
the PAS database. Use a read-only account. This scaffold is for synthetic data only.

```sh
PGOPTIONS='-c default_transaction_read_only=on' psql -X -v ON_ERROR_STOP=1 "${DATABASE_URL:?Set the PAS database URL}" \
  -f operations/ad-49-active-beds.sql
```

The rows for each person appear together. Compare the encounter, bed and assignment time with the
ward's records. Keep these identifiers within the authorised review. A later assignment alone cannot
tell you which is correct. Never discharge a patient or edit a row on the strength of this report.
A successful empty result means no person ID currently has multiple active assignments. Separate
person IDs for the same individual cannot be detected this way.

**HL7 v2 identity messages (FR-283, FR-284).** Check sender mappings before upgrade. Send A29 only for an intentional person deletion. Never relabel a visit purge as A29. PAS rejects A23 and sends no outbound deletion. Send each A40 pair separately with its own control ID. Reconcile earlier A23 deletions and multi-pair A40 acknowledgements against person-service before resending anything.

**Voice reminder integrations (FR-59).** Return the complete opaque `state` with each key. A carrier that sends the old literal `times` can hear a new menu but cannot book. On a refreshed menu, read the new times before taking a new key.

| Symptom | Likely cause | Check / action |
|---|---|---|
| Sign-in redirects to "not available" | Keycloak down, or `OIDC_ISSUER` wrong | `curl $OIDC_ISSUER/.well-known/openid-configuration` |
| Sign-in loops or fails with "did not complete" | Redirect URI not registered; clock skew; wrong client secret | Match `OIDC_REDIRECT_URI` (default `<origin>/signin/oidc/callback`) to the client; check the UI log for `oidc sign-in refused: <reason>` |
| Redirect URI shows `http://` behind an HTTPS reverse proxy | Missing `PROTOCOL_HEADER` | Set `PROTOCOL_HEADER=x-forwarded-proto` (the container does) and configure the proxy to overwrite `X-Forwarded-Proto` |
| Signed-in people see "a service is not available" (502), and the UI log says `oidc refresh failed: token_endpoint` | The identity provider does not answer, and their access tokens have run out. Their sessions are kept | Bring the provider back. They go on where they were, with no new sign-in |
| Operator pages say "The patient list cannot be read" | person-service does not answer, or `PERSON_SERVICE_URL` of the operator pages is wrong | Check the service. Do not register patients again |
| Everyone signed out after a UI restart | In-memory sessions | Use Redis for sessions, or accept it |
| Patient sees "not linked to a patient record" (403) | Account has no valid `person_id` | An administrator sets the `person_id` attribute on the Keycloak account |
| `/api/health` says `database: unreadable` | PostgreSQL answers, and the tables cannot be read: a restore or a migration that did not finish, or a permission taken away | Look for `could not be read for health` in the log, then `pas-migrate status` |
| `/api/health` says `database: unreachable` | PostgreSQL down or `DATABASE_URL` wrong | Check the database |
| `/api/health` says `person_service` or `worker_service: unreachable` | That service is down, or its URL is wrong. Letters, patient search and HL7 ADT fail with it, while bed movements and billing carry on | Check the service and `PERSON_SERVICE_URL` / `WORKER_SERVICE_URL`; the server log has the error |
| `/api/health` says `person_service` or `worker_service: not_configured` | The URL is not set. This does not make `status` `degraded` | Set the URL, and set `PAS_REQUIRE_UPSTREAMS=true` so this cannot happen unnoticed again |
| Startup says `PAS_REQUIRE_UPSTREAMS is set and these are missing` | A service URL is missing | Set the URL it names |
| Events not reaching consumers | Publisher failing | `GET /api/admin/outbox/unpublished`, `GET /api/admin/outbox/dead-letters` (administrators only); replay with `POST /api/admin/outbox/dead-letters/{id}/replay` |
| No reminders sent | Reminders off, no sender enabled, patient has no contact point, outside the lead window | `PAS_REMINDERS_ENABLED=true`; a channel provider set; check `pas::reminders` log lines |
| Same reminder sent twice | Should not happen (a letter is the marker) | Report it; include the appointment id and the `generated_letters` rows |
| A receiver refuses our webhooks or subscription notifications as unsigned or stale | It checks `X-PAS-Signature-V1` (TSC-13) and our clock or theirs is wrong by more than its tolerance (five minutes recommended), or it still checks only the old `X-PAS-Signature`, which goes after this release | Compare both clocks (NTP); point the receiver at the V1 header: `t=<unix seconds>,v1=<hex>`, the HMAC-SHA256 of `<t>.<body>` under the shared secret |
| Worker merge webhook returns 500 | Missing column rename | Apply all migrations (`pas-migrate up`) |
| Startup says "trusted-caller mode" | No `PAS_PASETO_KEYS_URL` and no `API_TOKEN` | Configure per-user auth and set `PAS_REQUIRE_AUTH=true` |
| Startup says "`PAS_FHIR_BASE_URL` (or `PAS_FHIR_R5_BASE_URL`) is not set" | FHIR links and bulk-export file addresses are built from each request's `Host` header, which the caller writes (NFR-45) | Set both to the addresses callers use (`https://host/fhir/r4`, `https://host/fhir`) |
| A FHIR link or a bulk-export file address names `localhost` | The setting above is unset and the request's `Host` was missing or was more than a name and a port | Set the two settings; check the proxy passes a plain `Host` |
| An audit row has no `user_ip` | The caller was the UI's server or another trusted service that named no address, or the request had no connection (MLLP). A person calling the API directly is recorded with the connection's address; behind a proxy that is the proxy's (NFR-44) | Nothing to fix. Whether the UI should pass each person's address is open question 24 |
| Keep a copy of the audit log the database cannot change, or check one | The audit log is append-only in the database (NFR-46), but its owner can lift that | Every day, after 00:05 UTC (before that, yesterday is refused, since a row could still arrive in it), with a service token that carries `integration=audit-export` (so a leaked copy can do nothing else; TSC-5): `curl -fsS -H "Authorization: Bearer $TOKEN" "$PAS/api/audit/export" > audit-$(date -u -v-1d +%F).ndjson` (GNU `date`: `-d yesterday`) to write-once storage. To check a day: export `?from=<day>T00:00:00Z&to=<next day>T00:00:00Z` again and compare the last lines' `sha256`; a difference means a row in that day was added, changed or removed (FR-252) |
| An auditor, regulator, reporting body or other party needs anonymous figures only | The `aggregates-only` role sees only the suppressed aggregates (FR-244) | In the UI: give the person the Keycloak realm role `aggregates-only`; they land on the anonymous-figures page (`/inspector`, FR-245) and every other page refuses them, whatever other roles the account has. For direct API use: have the authentication service issue the token with `role=aggregates-only` (for a test, `pas-token-issuer --attr role=aggregates-only`). The realm does not yet ask this role for a one-time code (SEC-4) |
| Rotating the issuer key | Planned | See "Issuing API tokens" in deployment.md: new `kid`, publish both keys, switch, drop the old |
| Every request is 401 after enabling per-user auth | Keys not fetched (log: "could not fetch PASETO keys"), wrong issuer/audience, or an expired token | Check the keys URL is reachable; keys refresh on a timer |
| `cargo test` shows tests "ignored" | DB tests need PostgreSQL | `DATABASE_URL=… cargo test -- --ignored` |

## No-show rollout history (AD-76)

The migration uses recorded rollout events to recover prior closed periods. Check the event history for gaps before relying on older comparisons. A clinic with prior use and no known end date stays out of the control group.

## No-show approval after upgrade (AD-74)

Existing reviews and scores without a weight identifier cannot establish which configuration was approved. Keep scoring off until named reviewers approve the effective model. Repeat both reviews after changing weights. Run the assessment pass to refresh future appointments. Existing phone tasks remain for staff to handle.

## Referrals lost by an earlier move (once, after upgrading to migration 76)

Appointments moved before a move kept its referral were repaired where the move was recorded (FR-237). Count both outcomes:

```sql
SELECT action, count(*) FROM audit_log WHERE action IN ('referral_restored','referral_not_restored') GROUP BY action;
```

Each `referral_not_restored` row names a moved appointment (`entity_id`) and its referral (`context`). A person should find what replaced it, if anything: until it is linked, a patient's cancel of that replacement is not held for an open suspicion.

## Who to tell

A patient-safety incident follows the deploying organisation's incident process and the Clinical Safety Officer. A suspected vulnerability follows [`../SECURITY.md`](../SECURITY.md). A security or personal-data incident in a deployment: [`incident-response.md`](incident-response.md), a draft.

## Proofing a patient's portal account (DTAC-9)

A patient who signs in to the portal is only an account until staff have checked who they are. Until a staff member records it, every `/my/*` page answers 403, whatever `person_id` the identity provider carries.

1. Check the patient's identity by your organisation's procedure (in person, a video ID check, a postal code).
2. Record it: `PUT /api/identity-proofings/{subject}` with `{"person_id": "<patient>", "method": "in_person", "proofed_by": "<your name>"}`, where `{subject}` is the account's id in the identity provider (Keycloak's user id).
3. To cut an account off (a mistaken link, a safeguarding concern): `DELETE /api/identity-proofings/{subject}?revoked_by=<your name>`. The portal refuses it at once; the history is kept.
4. To see who proofed an account and how: `GET /api/identity-proofings/{subject}`. Each proofing and revocation is also in the patient's audit trail.

## Switching on the no-show probability (CAP-12)

It is off, and the server will not turn it on for you. Read `governance/noshow-model.md` first.

1. Run the audit on real data: `GET /api/noshow/fairness-audit?days=365`. Read it by deprivation quintile and language (the bands come from `PUT /api/analytics/demographics/{person_id}`; until an upstream job fills them every cell reads `unknown`).
2. A named person records their fairness review: `POST /api/noshow/reviews` with `{"kind":"fairness","reviewer":"<name>","outcome":"approved","notes":"<what was looked at and why it is acceptable, 40+ characters>"}`.
3. The clinical safety officer records theirs the same way with `"kind":"clinical_safety"`.
4. Set `PAS_NOSHOW_SCORE=true` and restart. `GET /api/noshow/status` should say `active: true`.
5. To stop: `POST /api/noshow/reviews` with `"outcome":"rejected"` switches it off at once, without a restart.

The medium line (`PAS_NOSHOW_MEDIUM`), the call list size (`PAS_NOSHOW_CALL_CAPACITY`, `PAS_NOSHOW_CALL_HORIZON_DAYS`), the percentage switch (`PAS_NOSHOW_SHOW_PERCENT`, leave off until calibrated) and weights (`PAS_NOSHOW_WEIGHTS`, JSON) are configuration. A change to the weights is a new decision: re-run the audit and review again.

## Filling the equity bands (the measurement feed)

1. Ask the analyst to build the CSV (`postcode,quintile`, 1 = most deprived) from the postcode file and the deprivation index the board is licensed to use. See `governance/deprivation-data-route.md`.
2. `PUT /api/analytics/deprivation-lookup?dataset=<name and year>&loaded_by=<name>` with the CSV as the body.
3. Run `POST /api/analytics/demographics/refresh?limit=500` daily (a cron job with the service credential). It fills age band and quintile for patients who have none.
4. A fairness audit or equity split with mostly `unknown` cells is not evidence of fairness.

## Moving the no-show score from shadow to live (one clinic at a time)

`GET /api/noshow/rollout` lists each clinic, its stage and its days in shadow. Read `GET /api/noshow/evaluation` (calibration) and the fairness audit first. Then `PUT /api/noshow/rollout/{service_type}` with `{"stage":"live","changed_by":"<name>","note":"<why this clinic now, 20+ characters>"}`. To go back, send `"stage":"shadow"`. See `governance/noshow-evaluation.md`.

## Analytics query budget

`PAS_ANALYTICS_QUERY_BUDGET` (default 100 a day per caller). Audit rows `analytics_query` show each query's shape; look for the same report with a window shifted a day at a time.

## When a video visit fails

`POST /api/appointments/{id}/video-failed` (from the provider's callback, or by a clinician or the front desk). The appointment becomes a phone consultation and a `video_failed` call task appears on the staff call list.


## Running more than one API replica, and stopping one (QUAL-2)

The timers (outbox dispatcher, reminder ladder or reminders, backfill offers, no-show pass, tolerance check) run in every API process, but each run first takes the job's lease (a row in `job_leases`, held for 15 minutes, renewed every 5 while the run works, and given back when it ends), so two replicas never run the same job at the same moment; the one that does not get the lease skips that tick. A replica that dies mid-run leaves its lease to lapse, so the job waits at most 15 minutes for another replica. A run that finds its lease taken, or that could not renew it for 15 minutes, is stopped ("the job's lease was taken by another run") and counted as failed. A run that panics is logged (`pas::jobs`, "job panicked") and the next tick runs; a run whose work returns an error is logged ("job failed") and counted as failed, and a tick that cannot reach the database ("job not run, no connection") is counted as unavailable. Neither is a success: `pas_job_last_success_timestamp_seconds` does not move, and after three such ticks in a row `GET /api/health` reports the job `failing` (the outbox dispatcher then makes the status `degraded`) until one succeeds. On SIGTERM or Ctrl-C the server stops taking requests and waits up to 30 seconds, for all the jobs that are mid-run together, before it exits; give the container a termination grace period of at least 40 seconds. Not covered: two replicas still run a job one after the other, so a job must be safe to repeat. The ladder and the reminders hold a claim on the appointment (a row in `send_claims`) while they send, so even two runs that meet send one message; a claim left by a crash runs out after 15 minutes. Taking the lease is one short statement, so no connection is held while a job works and a job runs even with `PAS_DB_MAX_CONNECTIONS=1` (audit PA-09); size the pool for your request concurrency plus the jobs that may run at once, as each running job uses a connection only while it queries.

## Configuration is checked when the server starts (QUAL-6)

Every switch and number is listed with its default and bounds in `patient-administration-system-with-rust/domain/src/config/env.rs` (`VARS`). At start-up the server checks every one that is set and refuses to start if any is wrong, naming all of them in one message (`invalid environment: PAS_TOLERANCE_CHECK_MINUTES="abc" must be a whole number between 0 and 10080 (default 60); ...`). Before this change a bad number was replaced by its default without a word. A switch accepts `true`, `false`, `1`, `0`, `yes`, `no`, `on` and `off` in any case; before, most accepted only the exact text `true`, so `TRUE` or `1` left a feature off. A value that is blank means the default. After start-up a value changed in the environment of a running process is not noticed by most settings; restart to apply a change.

## Running a waiting-list validation campaign (NEW-2)

Read [`governance/waiting-list-validation.md`](../governance/waiting-list-validation.md) first. The steps, all through the API and each by a named person:

1. `POST /api/validation-campaigns` (`name`, `started_by`, `service_type`, `min_weeks`, `reply_in_days`, `final_wait_days`, `limit`). It takes the longest waiters of the service and contacts nobody.
2. Ask each patient (phone, text, in person) and record it: `POST .../items/{item}/asked` (`asked_by`, `channel`), then the reply: `POST .../items/{item}/answer` (`answer` is `still_needed`, `no_longer_needed` or `unsure`, `recorded_by`).
3. After the reply date, `GET .../items?next=letter_due` lists patients who have not answered. Post the letter, then record it: `POST .../items/{item}/letter-sent` (`sent_by`).
4. `GET .../items?next=decision_due` lists who can now be decided: those who said they no longer need it, and those who did not answer the letter by its date. `POST .../items/{item}/decision` (`decision` `keep` or `remove`, `decided_by`, `note`). A removal ends the clock with reason `validation_removal`.
5. A removal made in error is undone within 90 days with `POST .../items/{item}/reinstate` (`reinstated_by`).
6. `GET /api/reports/validation-removals` for the figures to publish.

## Watching the server: request ids and metrics (QUAL-16)

- **Request id.** Every response has an `X-Request-Id` header: the one the caller sent (a proxy usually sets it) or one the server made. It is on every log line the request produces (the `http` span), so one failed request can be followed through the logs. Quote it when reporting a problem. Paths in the logs have reply-link tokens and ids replaced by `{id}`. The operator front-end sends the same id on its calls to the PAS API and `person-service`, so its log lines and the API's match. The SvelteKit UI does the same (`src/lib/server/request-id.ts`): the id of the page request is on the response to the browser and on every call that page makes to the API.
- **Metrics.** `GET /api/admin/metrics` (administrators only) returns Prometheus text. [`alerts/pas.rules.yml`](alerts/pas.rules.yml) is an example set of Prometheus alerting rules for what follows: a starting point whose thresholds are guesses for you to set, never run against a live service; a test keeps it to metrics the server really emits. Alert on: `pas_outbox_oldest_pending_seconds` (events not being published: the outbox job is not running or the publisher is failing), `pas_outbox_dead_letters` above 0 (a person must look: `GET /api/admin/outbox/dead-letters`), `time() - pas_job_last_success_timestamp_seconds{task="ladder"}` much longer than the job's interval (the reminder ladder has stopped), `pas_job_runs_total{outcome="panicked"}` or `{outcome="failed"}` rising, `pas_job_failures_in_a_row` at 3 or more (the job runs but its work does not succeed; `outcome="unavailable"` rising as well means it cannot reach the database), `pas_staff_call_tasks_open` growing without bound (nobody is phoning), `pas_messaging_paused_seconds` longer than an incident should last (someone paused every message to patients and nobody resumed them; `GET /api/admin/messaging/pause` says who and why), `pas_http_requests_total{class="5xx"}` rising, and silence: `time() - pas_hl7_last_received_timestamp_seconds` past what is normal for the hour (no HL7 v2 feed arriving; set a threshold per time band, as a quiet night is normal and a quiet morning is not) and `time() - pas_outbox_last_delivered_timestamp_seconds` past it while events wait. Both are absent until the first message or delivery since the start. `GET /api/health` reports the same as seconds ago, for information only (NFR-34). Counters are since the server started and reset on a restart; with several replicas each reports its own, and `outcome="skipped"` is normal on the ones that did not get the job's lock.

## Rows that do not keep a rule (FND-106)

An upgrade can add a rule to a table: the words a state may take, a named person where one is asked for, or a parent that must exist. New and changed rows keep it at once. Rows stored before it that do not are left as they are, the upgrade goes on, and `pas-migrate up` and `pas-migrate status` print `warning: older rows do not keep a rule: beds: beds_status_chk`.

1. See the rule: `SELECT pg_get_constraintdef(oid) FROM pg_constraint WHERE conname = 'beds_status_chk';`. Find the rows that break it by asking for its opposite, or, for a rule named `fk_…`, the rows whose parent is missing.
2. A person who knows the service decides what each row should say. Do not guess a name or a parent. Until it is put right, any other change to that row is refused.
3. When none are left, `ALTER TABLE beds VALIDATE CONSTRAINT beds_status_chk;`. The warning goes.

## A database from before sqlx (SQLX-1, SEAORM-1)

Migrations are SQL files under sqlx, recorded in `_sqlx_migrations`. A database migrated by SeaORM, before 2026-11-06, kept its record in `seaql_migrations`, and `pas-migrate` up to AXA-8 carried that record over on first run. That carrying over is gone, and migration 61 drops `seaql_migrations`. No database outside development was migrated by SeaORM (`plan.md` §17). A development database still on SeaORM's record, with no rows in `_sqlx_migrations`, cannot be migrated by this binary: recreate it (`pas-migrate fresh`, which empties it), or first run `pas-migrate up` from a build before SEAORM-1.
