-- AD-49 data check: patients the HL7 feed registered who hold no number at all (H-021). Before 2026-12-23 (AD-44) a
-- message with an empty first PID-3 repetition was registered with none of its numbers, so no later message could find
-- the patient by number. The message itself is not kept, so this also lists a patient whose sender gave no number that
-- the feed reads. One row per patient. Records merged away, drill records and those that have a number now are left out.
--
-- Read only: it changes nothing. Run it in a read-only session, as operations/data-checks/README.md shows. The rows name
-- patients: keep them as you keep the record. The record is append-only: a correction is made through the application.
SELECT c.patient_id, first.recorded_at AS registered_at, first.author, first.reason, c.version AS version_now,
       c.body #>> '{names,0,family}' AS family, c.body #> '{names,0,given}' AS given, c.body ->> 'birth_date' AS birth_date
FROM patient_current c
JOIN patient_versions first ON first.patient_id = c.patient_id AND first.version = 1
WHERE first.reason LIKE 'HL7 ADT %'
  AND first.drill = false
  AND c.drill = false
  AND COALESCE(first.body -> 'identifiers', '[]'::jsonb) = '[]'::jsonb
  AND COALESCE(c.body -> 'identifiers', '[]'::jsonb) = '[]'::jsonb
  AND NOT EXISTS (
    SELECT 1 FROM patient_link_current l WHERE l.source_patient_id = c.patient_id AND l.status = 'active'
  )
ORDER BY first.recorded_at, c.patient_id
