-- AC-11 data check: two current patients with the same family name, first given name and birth date. Before 2026-12-18
-- (AC-2, H-002) an exact repeat could be registered without a warning when 200 or more records with no birth date came
-- before it. One row per pair, the older record first. Each is for a person to review: two people can share a name and a
-- birth date. Names are compared as the duplicate check folds them (case, accents, spaces). A record with no birth date
-- is not listed: absent evidence is not agreement. Records merged away and drill records are left out.
--
-- Read only: it changes nothing. Run it in a read-only session, as operations/data-checks/README.md shows. The rows name
-- patients: keep them as you keep the record. The record is append-only: a correction is made through the application.
WITH people AS (
  SELECT c.patient_id, c.body->>'birth_date' AS birth_date, c.family_name_keys, c.given_name_keys, c.id_keys,
         first.recorded_at AS registered_at, first.author AS registered_by
  FROM patient_current c
  JOIN patient_versions first ON first.patient_id = c.patient_id AND first.version = 1
  WHERE c.drill = false
    AND c.body->>'birth_date' <> ''
    AND NOT EXISTS (
      SELECT 1 FROM patient_link_current l WHERE l.source_patient_id = c.patient_id AND l.status = 'active'
    )
)
SELECT a.patient_id AS first_patient_id, a.registered_at AS first_registered_at,
       b.patient_id AS second_patient_id, b.registered_at AS second_registered_at, b.registered_by AS second_registered_by,
       a.id_keys && b.id_keys AS share_an_identifier
FROM people a
JOIN people b ON b.birth_date = a.birth_date
             AND (b.registered_at, b.patient_id) > (a.registered_at, a.patient_id)
             AND b.family_name_keys && a.family_name_keys
             AND b.given_name_keys && a.given_name_keys
ORDER BY b.registered_at, a.patient_id, b.patient_id
