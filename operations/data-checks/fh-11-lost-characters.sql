-- FH-11 data check (H-012): patients whose details hold U+FFFD, the character that stands for one that could not be read.
-- Before 2026-12-26 an HL7 message with an escape in the sender's own character set, such as M\XFC\ller, was applied with it,
-- over a right name too. One row per patient whose current record holds it: the version that brought it, who or what wrote
-- that, and the names before it, which may be the right ones. A person or a program may have typed it as well.
--
-- Read only: it changes nothing. Run it in a read-only session, as operations/data-checks/README.md shows. The rows name
-- patients: keep them as you keep the record. The record is append-only: a correction is made through the application.
WITH held AS (
  SELECT v.patient_id, v.version, v.recorded_at, v.author, v.reason, v.body,
         strpos(v.body::text, chr(65533)) > 0 AS lost
  FROM patient_versions v
)
SELECT c.patient_id, c.version AS version_now, first.version AS lost_in_version, first.recorded_at, first.author,
       first.reason, before.body -> 'names' AS names_before, now.body -> 'names' AS names_now
FROM patient_current c
JOIN held now ON now.patient_id = c.patient_id AND now.version = c.version AND now.lost
-- The oldest version of the unbroken run that ends today: one put right and lost again shows the later loss.
JOIN LATERAL (
  SELECT h.* FROM held h
  WHERE h.patient_id = c.patient_id AND h.lost
    AND h.version > COALESCE((SELECT max(w.version) FROM held w WHERE w.patient_id = c.patient_id AND NOT w.lost), 0)
  ORDER BY h.version LIMIT 1
) first ON true
LEFT JOIN held before ON before.patient_id = c.patient_id AND before.version = first.version - 1
WHERE c.drill = false
ORDER BY first.recorded_at, c.patient_id
