-- AC-11 data check: an identifier held by more than one current patient. Before 2026-12-18 (AC-1, H-021) an HL7 message
-- whose numbers belonged to two patients could add one patient's number to the other. One row per identifier and patient,
-- with the version that last added it: `by_feed` is true when an HL7 message did. Each is for a person to review: it may
-- be a duplicate record, a number typed wrongly, or the defect. Records merged away and drill records are left out.
-- Identifiers are compared as the service looks them up (`identifier_key`: a national number without spaces and hyphens).
--
-- Read only: it changes nothing. Run it in a read-only session, as operations/data-checks/README.md shows. The rows name
-- patients: keep them as you keep the record. The record is append-only: a correction is made through the application.
WITH held AS (
  SELECT DISTINCT c.patient_id, k.key
  FROM patient_current c
  CROSS JOIN LATERAL unnest(c.id_keys) AS k(key)
  WHERE c.drill = false
    AND NOT EXISTS (
      SELECT 1 FROM patient_link_current l WHERE l.source_patient_id = c.patient_id AND l.status = 'active'
    )
),
shared AS (
  SELECT key, count(*) AS patients FROM held GROUP BY key HAVING count(*) > 1
)
SELECT h.key AS identifier, s.patients, h.patient_id,
       added.version AS added_in_version, added.recorded_at AS added_at, added.author, added.reason,
       COALESCE(added.reason LIKE 'HL7 ADT %', false) AS by_feed
FROM shared s
JOIN held h ON h.key = s.key
CROSS JOIN LATERAL (
  SELECT v.version, v.recorded_at, v.author, v.reason
  FROM patient_versions v
  LEFT JOIN patient_versions prev ON prev.patient_id = v.patient_id AND prev.version = v.version - 1
  WHERE v.patient_id = h.patient_id
    AND h.key = ANY (v.id_keys)
    AND NOT h.key = ANY (COALESCE(prev.id_keys, ARRAY[]::text[]))
  ORDER BY v.version DESC
  LIMIT 1
) added
ORDER BY h.key, added.recorded_at, h.patient_id
