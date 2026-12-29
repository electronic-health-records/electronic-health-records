# Data checks

Read-only queries that look for records a fixed defect may already have changed, or that a person must act on. Each says what it looks for, and each
row it returns is for a person to review: the record is append-only, so a correction is a new version with a reason,
made through the application, never a change to a row.

Run one in a read-only session, so a mistake cannot write:

```bash
PGOPTIONS='-c default_transaction_read_only=on' psql "$DATABASE_URL" -v ON_ERROR_STOP=1 \
  -f operations/data-checks/cq-47-lost-national-numbers.sql
```

| Check | Looks for | Test |
| --- | --- | --- |
| [`ad-57-carried-suspicions.sql`](ad-57-carried-suspicions.sql) | A source suspicion differs from the copy made at transfer or has a current outcome, or the two records are no longer on one chart because a merge was undone (the copy is then on the wrong record). Review both histories before use (H-054, AD-98). | `tests/races.rs` and `tests/referral_worklist.rs` in the service |
| [`outbox-stuck.sql`](outbox-stuck.sql) | Outbox events left `failed` for a person after five failed deliveries, oldest first, with what each was for and the last reason; no payload (EhrOutboxStuck in the [runbook](../monitoring/runbook.md)) | `outbox_store::depth_counts_owed_and_stuck_events` in the service |
| [`ac-11-shared-identifiers.sql`](ac-11-shared-identifiers.sql) | An identifier held by more than one current patient, with the version that added it to each and whether an HL7 message did: what the feed could leave before 2026-12-18 (AC-1, H-021) | `electronic-health-record-service-with-rust/tests/data_check_identity_defects.rs` |
| [`ac-11-same-name-and-birth-date.sql`](ac-11-same-name-and-birth-date.sql) | Two current patients with one family name, first given name and birth date: a repeat the duplicate check could hide before 2026-12-18 (AC-2, H-002), or two people | `electronic-health-record-service-with-rust/tests/data_check_identity_defects.rs` |
| [`ac-11-erased-given-names.sql`](ac-11-erased-given-names.sql) | Given names an HL7 message took off a record: a middle name, or all of them, before 2026-12-18 (AC-5), and the first name, by a message with a middle name only, before 2026-12-25 (GN-5, GN-7; H-021). Includes matching initials that replaced whole words and regroupings that lost the name gone by (AD-66). With what the record holds now | `electronic-health-record-service-with-rust/tests/data_check_identity_defects.rs` |
| [`h-021-words-for-numbers.sql`](h-021-words-for-numbers.sql) | Patients who hold a word such as `UNKNOWN`, zeros only or a sign for a hospital number, with how many family names their versions have had: more than one may be several people whom the HL7 feed wrote over each other before 2026-12-25 (H-021) | `electronic-health-record-service-with-rust/tests/data_check_identity_defects.rs` |
| [`ad-49-feed-without-numbers.sql`](ad-49-feed-without-numbers.sql) | Patients the HL7 feed registered who hold no number, then or now: what an empty first PID-3 could leave before 2026-12-23 (AD-44, H-021). A sender that gave no number the feed reads is listed too | `electronic-health-record-service-with-rust/tests/data_check_identity_defects.rs` |
| [`ad-49-feed-shown-names.sql`](ad-49-feed-shown-names.sql) | Family names still shown because an HL7 message put them there, by replacing the one shown or by registering with more than one: a maiden name or alias could be shown before 2026-12-23 (AD-44, H-021). The name type is not kept, so a real change of name is listed too | `electronic-health-record-service-with-rust/tests/data_check_identity_defects.rs` |
| [`ad-61-allergies-that-say-none.sql`](ad-61-allergies-that-say-none.sql) | Active allergies that say there is no allergy (`NKDA`, `none`), hold only signs, or have a code that names no substance: what was accepted before 2026-12-25, or for the longer forms and other codes before 2026-12-28 (AD-61, AD-104, H-018) | `electronic-health-record-service-with-rust/tests/data_check_identity_defects.rs` |
| [`er-12-deaths-from-zeros.sql`](er-12-deaths-from-zeros.sql) | Reports of a death that an HL7 feed made with a date it could not read, and that still stand, confirmed ones first: what zeros sent for a living patient could leave before 2026-12-26 (ER-12, H-046). One made from another unreadable date is listed too, and may be true | `electronic-health-record-service-with-rust/tests/data_check_identity_defects.rs` |
| [`fh-11-lost-characters.sql`](fh-11-lost-characters.sql) | Patients whose details hold the replacement character, `�`, with the version that brought it and the names before: what the HL7 feed could store from an escaped accent before 2026-12-26 (FH-11, H-012) | `electronic-health-record-service-with-rust/tests/data_check_identity_defects.rs` |
| [`cq-47-lost-national-numbers.sql`](cq-47-lost-national-numbers.sql) | Patient versions that dropped a national health number when the version before held more than one: the shape left by the edit form and the HL7 feed before 2026-12-04 (CQ-47, H-085) | `electronic-health-record-service-with-rust/tests/data_check_lost_national_numbers.rs` |
| [`ad-52-access-after-merge.sql`](ad-52-access-after-merge.sql) | Patient or proxy links still on a merged record when the same account lacks that kind of link on the current survivor. One row per old ID, surviving ID and kind. See [review guidance](#patient-and-proxy-links-after-a-merge) (AD-52, H-020). | `electronic-health-record-service-with-rust/tests/links_store.rs` |
| [`cq-50-overlong-merges.sql`](cq-50-overlong-merges.sql) | Each patient ID from which a lookup would cross more than 16 active merges, including cycles. Review the merge history before deciding whether to undo a link. A short branch can still read the same surviving record (CQ-50, H-008, H-020). | `electronic-health-record-service-with-rust/tests/links_store.rs` |

### Patient and proxy links after a merge

Run [CQ-50](cq-50-overlong-merges.sql) as well. The [AD-52 check](ad-52-access-after-merge.sql) can only name a survivor
for records within 16 links of it. It compares the current links, even for merges made before the warning was added.
A future link counts on either record. An ended link, a period past its last local day or expired proxy terms do not.

Keep the results with the same care as the record. A clinical administrator should review both records and verify
identity, authority, dates, scope and consent before deciding whether a new relationship is appropriate. The check
omits account IDs and cannot determine whether someone can or should have access. It never transfers a relationship.

### Patient administration

The [follow-up check](../../modules/patient-administration-system/operations/ad-99-follow-ups.sql)
lists episodes on known retired records and requests naming a different person
(AD-99, H-020, PAS H-35). See the [review procedure](../../modules/patient-administration-system/operations/runbook.md#follow-up-after-a-person-merge-ad-99).
The PAS test is `follow_up_report_distinguishes_recorded_merges_from_request_mismatches`.

The [merge check](../../modules/patient-administration-system/operations/ad-49-merge-needs.sql)
flags communication profiles, refusals and withdrawals left behind by earlier merges
(AD-49, AD-30, PAS H-28). See the [merge review](../../modules/patient-administration-system/operations/runbook.md#check-communication-needs-after-a-merge-ad-49-fr-270-h-28)
for pairs missing from the local audit.

The [group cancellation check](../../modules/patient-administration-system/operations/ad-49-group-cancellations.sql)
lists bookings and no-shows for [reconciliation](../../modules/patient-administration-system/operations/runbook.md#check-group-cancellations-ad-49-fr-183-h-25)
(AD-49, AD-9, PAS H-25). A failed request may leave no receipt.

The [series check](../../modules/patient-administration-system/operations/runbook.md#check-recurring-visits-ad-49-fr-268-h-26)
uses the PAS booking rules to find gaps, extra starts and repeats after clock changes or New Year
(AD-49, AD-10, PAS H-26). Run it with the clinic's time zone and a read-only PAS account.
The PostgreSQL test is `tests/core3_resources_test.rs::series_check_reports_clock_and_week_shifts_without_moving_visits`.

The [active bed check](../../modules/patient-administration-system/operations/ad-49-active-beds.sql)
uses the separate PAS database. Follow the [PAS runbook](../../modules/patient-administration-system/operations/runbook.md).
It lists all active assignments for each person with more than one (AD-49, AD-11, PAS H-27).
The PostgreSQL test is `tests/fnd3_beds_test.rs::the_bed_report_lists_every_active_assignment_for_a_person_with_two` in the PAS service.

The [free slot check](../../modules/patient-administration-system/operations/ad-49-free-slots.sql)
also runs on the PAS database. It lists each free slot alongside every unwithdrawn absence of its
clinician or room that overlaps it (AD-49, AD-8, PAS H-24). The PAS PostgreSQL test is
`tests/tsc10_absences_test.rs::the_free_slot_report_lists_each_overlapping_absence_for_the_same_owner`.

The [double booking check](../../modules/patient-administration-system/operations/ad-49-double-bookings.sql)
lists overlapping appointments for one clinician in the PAS database, including series and bookings
on different schedules (AD-49, AD-48, PAS H-33). It excludes pairs on the same schedule.
The PAS PostgreSQL test is `tests/core3_resources_test.rs::the_double_booking_report_lists_each_clinician_clash_once`.

### Care pathway

The [open enrolment check](../../modules/care-pathway/operations/ad-49-open-enrolments.sql)
runs on the standalone registry database. Follow the [registry instructions](../../modules/care-pathway/README.md#check-open-enrolments-after-a-merge-or-retirement).
It lists open enrolments on missing or retired pathways and groups repeated open enrolments
for one person on a live pathway (AD-49, AD-6, care pathway H-006). The PostgreSQL tests
in the registry service's `tests/requests/instances.rs` run the report with writes forbidden.

**Not built:** running a check on a schedule, or anything that corrects a record.
