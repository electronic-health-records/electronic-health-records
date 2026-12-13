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
| [`outbox-stuck.sql`](outbox-stuck.sql) | Outbox events left `failed` for a person after five failed deliveries, oldest first, with what each was for and the last reason; no payload (EprOutboxStuck in the [runbook](../monitoring/runbook.md)) | `outbox_store::depth_counts_owed_and_stuck_events` in the service |
| [`cq-47-lost-national-numbers.sql`](cq-47-lost-national-numbers.sql) | Patient versions that dropped a national health number when the version before held more than one: the shape left by the edit form and the HL7 feed before 2026-12-04 (CQ-47, H-085) | `electronic-patient-record-service-with-rust/tests/data_check_lost_national_numbers.rs` |

**Not built:** running a check on a schedule, or anything that corrects a record.
