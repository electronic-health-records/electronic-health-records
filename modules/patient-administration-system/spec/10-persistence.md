# 10. Persistence

PostgreSQL 19. Schema is owned by the migration crate `patient-administration-system-migrations` (`patient-administration-system-with-rust/migrations`), shared by path with the front-end. Migrations are forward-only and applied with `pas-migrate up`.

- Identity tables were dropped in `m20260601_000006_delegate_identity`; `patient_id` columns became `person_id` and `practitioner_id` family columns became `worker_id`.
- `m20260602_000007_appointment_series_worker_id` finished that rename for `appointment_series`, which had been missed.
- A migration MUST be safe to run twice where it can be (guard renames with an existence check).
- Container volume: Postgres 18 and later images want the volume at `/var/lib/postgresql`, not `/var/lib/postgresql/data`.

## Review of active bed assignments (AD-49, FR-262, H-27)

The [read-only check](../operations/ad-49-active-beds.sql) lists every unreleased bed assignment for
a person with more than one. It groups by the current person on the encounter, including encounters
brought together by a merge. A released assignment contributes neither to the count nor to the list.
Each row identifies the person, encounter, bed, assignment time and number of active assignments.
The check makes no change and cannot establish which bed a person occupies.
