-- AD-49 data check: family names shown because an HL7 message put them there (H-021). Before 2026-12-23 (AD-44) the feed
-- did not read the name type, so a maiden name or an alias that a message listed first became the name shown. The type is
-- not kept, so this cannot tell one from a real change of name: a person decides. One row per patient and feed version,
-- where the name it wrote is still the one shown:
--   changed     a feed message replaced the family name shown; `earlier_still_held` says whether the one before is kept
--               as another name, which is what a message with both, the old one first, leaves
--   registered  a feed message registered the patient with more than one family name, and the first is shown
-- Family names are compared without regard to case. Records merged away and drill records are left out.
--
-- Read only: it changes nothing. Run it in a read-only session, as operations/data-checks/README.md shows. The rows name
-- patients: keep them as you keep the record. The record is append-only: a correction is made through the application.
WITH named AS (
  SELECT v.patient_id, v.version, v.recorded_at, v.reason, v.drill,
         v.body #>> '{names,0,family}' AS family,
         ARRAY(
           SELECT n.value ->> 'family'
           FROM jsonb_array_elements(
             CASE WHEN jsonb_typeof(v.body -> 'names') = 'array' THEN v.body -> 'names' ELSE '[]'::jsonb END
           ) WITH ORDINALITY AS n(value, at)
           WHERE n.at > 1 AND n.value ->> 'family' IS NOT NULL
           ORDER BY n.at
         ) AS others
  FROM patient_versions v
), put AS (
  SELECT cur.patient_id, cur.version, cur.recorded_at, cur.reason, cur.drill, cur.family,
         CASE WHEN prev.version IS NULL THEN 'registered' ELSE 'changed' END AS how,
         prev.family AS family_before,
         EXISTS (SELECT 1 FROM unnest(cur.others) AS o(family) WHERE lower(o.family) = lower(prev.family))
           AS earlier_still_held,
         cur.others
  FROM named cur
  LEFT JOIN named prev ON prev.patient_id = cur.patient_id AND prev.version = cur.version - 1
  WHERE cur.reason LIKE 'HL7 ADT %'
    AND CASE WHEN prev.version IS NULL
             THEN EXISTS (SELECT 1 FROM unnest(cur.others) AS o(family) WHERE lower(o.family) <> lower(cur.family))
             ELSE lower(prev.family) <> lower(cur.family)
        END
)
SELECT p.patient_id, p.how, p.version, p.recorded_at, p.reason, p.family AS family_shown, p.family_before,
       p.earlier_still_held, p.others AS other_families
FROM put p
JOIN patient_current c ON c.patient_id = p.patient_id
WHERE p.drill = false
  AND c.drill = false
  AND lower(c.body #>> '{names,0,family}') = lower(p.family)
  AND NOT EXISTS (
    SELECT 1 FROM patient_link_current l WHERE l.source_patient_id = p.patient_id AND l.status = 'active'
  )
ORDER BY p.recorded_at, p.patient_id, p.version
