# 10. Persistence

PostgreSQL 19. Schema is owned by the migration crate `patient-administration-system-migrations` (`patient-administration-system-with-rust/migrations`), shared by path with the front-end. Migrations are forward-only and applied with `pas-migrate up`.

- Identity tables were dropped in `m20260601_000006_delegate_identity`; `patient_id` columns became `person_id` and `practitioner_id` family columns became `worker_id`.
- `m20260602_000007_appointment_series_worker_id` finished that rename for `appointment_series`, which had been missed.
- A migration MUST be safe to run twice where it can be (guard renames with an existence check).
- Container volume: Postgres 18 and later images want the volume at `/var/lib/postgresql`, not `/var/lib/postgresql/data`.

## Review of charge links (AD-103, FR-286)

The [read-only check](../operations/ad-103-charge-links.sql) reports one
row for each supplied appointment or encounter link that no longer passes
the posting checks. Report the charge ID, link field and reason only.
A missing visit takes precedence, then a different person, then a deletion
mark. Omitted links are valid. This is the current state. It cannot tell
who held a visit when the charge was posted or recover a lost FT1-4.

## Follow-up after a person merge (AD-99)

For both a signed person merge and an HL7 A40, move the retired person's
patient-initiated follow-up (PIFU) episodes before moving their requests in
the same transaction. If two active episodes have the same service, keep the
surviving record's episode active. Move the incoming one in `merge_review`
and audit the pair of episode IDs. Keep both sets of conditions, dates,
overrides and requests. Neither a replay nor a later merge may duplicate
the task. Closed episodes and other services move without a status change.

List each `merge_review` episode immediately for staff. The booking queue's
`pifu_merge_review` item is keyed by episode ID and due at its existing
expiry. Create it in the merge transaction at normal follow-up priority.
Queue sync closes it once the episode leaves review. A sync that started
before the merge must leave the new task open. A merge does not change
request routing or book a visit. Keep the existing named review, expiry and open-request safeguards
(FR-186). A discharge closes only the selected episode. An extension restores
active status only if no other active episode occupies that service.
Refuse a new opening while the service still has an unresolved merge review.

The [read-only follow-up check](../operations/ad-99-follow-ups.sql) lists an episode
when it still names the retired ID in an audited merge or a request for that episode
names a different person. Include closed episodes and handled requests. A shared
service alone is never evidence. Report the episode ID, status, expiry, recorded
person ID and other ID. State separately whether the pair appears in the merge
audit and how many requests name the other person, including how many are open.
Collapse repeated evidence per episode and other ID. A request can name a later
survivor than the immediate target. Keep those rows separate. Omit instructions,
service names and contact details. A merge with neither kind of evidence requires
the identity service's history. Never move an episode from this report.

## Inbound text length (AD-100, FR-285)

Keep the first 4,096 Unicode characters of a received text on every channel.
This bounds the personal text stored and returned per staff item. Replace any
NUL in those characters with U+FFFD because PostgreSQL text cannot store NUL.
Set `inbound_texts.body_complete` to false for either change and true otherwise.
Migration 107 leaves it null for earlier rows at the former 500-character limit.
Their missing ends cannot be inferred. Keep the original outcome and handled state.

The 1,000-character limit on automatic actions remains. Longer messages and
messages containing NUL follow the unrecognised reply path. Honour a text or
survey opt-out recognised from the **whole** input (FR-47), even when the stored
copy is incomplete. Include the completeness flag in the receipt audit without
copying the body. Leave an incomplete or uncertain message on the staff list
until a person marks it handled, whatever the outcome.

## Voice receipts (AD-102, FR-139)

Migration 109 adds an optional receipt to `reply_tokens`. A link claim, its
action, audit and any receipt commit together. Send notifications only after
commit. Preserve recovery for old interrupted claims. For an identified press
that consumes the link, store the terminal words and a hash of the carrier scope,
press ID, digit and complete state. Never store the raw press ID or link.
Withhold both hashes from subject access. Treat the words as personal data.
`voice_answer` holds the exact localised message for playback. Use
`consumed_action` to identify the action, never the wording of the message.
A failed receipt write leaves the link and appointment as they were.

Look up the receipt only on the same unexpired link and for the same press.
This includes concurrent redeliveries. A successful retry repeats no work, even
if language preferences or the booking have changed. A menu, a request to hear
options or a first cancel prompt does not consume a link or save an answer.
A request for other times that instead asks staff to call does consume the link.
An older link has no receipt to replay. Refuse downgrade while receipts remain.

## Inbound text transaction (AD-102, FR-287)

Serialize delivery by carrier and message ID before looking up a stored text
or choosing an action. Use the same transaction for the receipt, the audit,
any appointment reply, urgent hold, call task, consent changes for the number
and person, rebooking offer or choice, and durable outbox entries. Publish
in-process notifications only after commit. A business refusal can be saved
as an outcome. A storage failure must allow a retry without partial effects.
This does not reconcile historical deliveries or govern voice callbacks.

## Carrier message IDs (AD-101, FR-18, FR-47, FR-48)

Use the pair of carrier and message ID for receipt, retry and conflict checks on both
`inbound_texts` and `inbound_replies`. Forward the same pair when a text changes an
appointment. The original ID and reported carrier remain available. A different number
reusing the same pair MUST still be refused. Reply links use their own token as the
message ID in the empty scope, even when the same link is used by phone. A carrier
message with the same ID MUST NOT count as a completed link action.

Migration 106 adds `carrier_key` to each table. Use the lowercase hex SHA-256 of the
UTF-8 name after removing surrounding spaces. This bounds the index entry without
truncating a name. Use an empty key for an empty name. For earlier texts use the carrier in the
receipt audit row when available, otherwise the supplied name or the empty key.
A reply can inherit that key from a text with the same message ID, appointment, person
and receipt time. An older reply with no reliable match keeps a null key and reserves
its ID across carriers to prevent a second action. New replies without a carrier use the
empty key. Rolling back MUST fail if restoring global uniqueness would discard messages.

## Recurring appointments (AD-49, FR-268, H-26)

The [series check](../patient-administration-system-with-rust/src/bin/check_series.rs)
compares every stored plan with its linked, non-deleted appointments in one read-only
snapshot. Include cancelled series, past visits and all appointment statuses. A cancellation
keeps the original start and must not, by itself, look like a missing visit.

Expand the stored rule from its recorded start in the clinic's `PAS_TIMEZONE`, using the
same calculation as a new booking. Compare counts at each exact instant. Report each
difference with the series ID, UTC start, planned count and the sorted IDs of appointments
at that instant. A gap therefore has an empty ID list. Never pair visits by position or
choose which of two bookings to keep. Report a rule that cannot be expanded separately
and continue to the next series. Omit patient and worker IDs, free text and rule contents.

The check is for review only. A deliberate move can also cause a difference. Neither the
original clinic zone nor the reason for a change can be inferred from the series.

## Review of active bed assignments (AD-49, FR-262, H-27)

The [read-only check](../operations/ad-49-active-beds.sql) lists every unreleased bed assignment for
a person with more than one. It groups by the current person on the encounter, including encounters
brought together by a merge. A released assignment contributes neither to the count nor to the list.
Each row identifies the person, encounter, bed, assignment time and number of active assignments.
The check makes no change and cannot establish which bed a person occupies.

## Free slots during recorded absences (AD-49, FR-267, H-24)

The [read-only check](../operations/ad-49-free-slots.sql) lists each pair of a free slot and an
unwithdrawn absence for the same schedule owner (kind and ID). Their intervals must overlap for
a positive duration. A shared endpoint alone does not count. Include past slots and all schedules,
even when the absence has no entry in `absence_blocked_slots`. Show the owner, schedule, slot and
absence identifiers and both time ranges together. Omit staff names, reasons and patient details.
The report neither changes availability nor establishes whether anyone attended.

## Overlapping appointments for one clinician (AD-49, FR-101, H-33)

The [read-only check](../operations/ad-49-double-bookings.sql) compares recorded appointment
times, including past visits. For an appointment without a slot, use its worker ID, as for a
series occurrence. For a slot booking, use the practitioner who owns its schedule. A room or
piece of equipment with the same ID does not count. A group slot can still read free when booked.

Exclude deleted, cancelled and no-show appointments and intervals of zero or negative length.
Count a pair only if the times overlap for a positive duration. Two bookings on one schedule
can be intentional, so exclude those pairs. Two appointments without slots can still clash.
If a longer visit overlaps two shorter visits separated by a gap, list both pairs.
List the clinician ID, both appointment IDs, statuses and time ranges, without patient details.
Order each pair by start time, then appointment ID. The check cannot reconstruct superseded
times or establish who attended.

## Communication needs after a merge (AD-49, FR-270, H-28)

The [read-only check](../operations/ad-49-merge-needs.sql) reports one row per recorded
retired and target ID pair that still needs review. Use both the audit of tables moved by a
person merge and the audit of combining two communication profiles. A worker merge is unrelated.

Flag any communication profile still on the retired ID. List its active survey or experiment
refusals missing on the target, in alphabetical order. Flag an active WhatsApp opt-in on the
target when the retired record withdrew agreement later. Omit contact details and profile
contents. Compare each recorded pair directly. A later merge may have moved the target again.
A merge that moved no rows might have left no audit pair, so check the identity service's
merge history too. The report cannot establish the patient's current wishes.

## Group cancellation review (AD-49, FR-183, H-25)

The [read-only check](../operations/ad-49-group-cancellations.sql) lists non-deleted bookings
and no-shows on slots whose current or audited capacity was above one. Include past sessions
and those now full. Show slot and appointment IDs, start, current status and the latest time
of a recorded rejected cancellation for that appointment and person. Omit patient details.
A null time means no such receipt is available. A recorded rejection may have another cause.

The earlier failure could roll back the request itself. The list identifies appointments to
reconcile with the sender and booking team. It cannot prove a request was made or refused.
