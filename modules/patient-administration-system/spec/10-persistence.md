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
