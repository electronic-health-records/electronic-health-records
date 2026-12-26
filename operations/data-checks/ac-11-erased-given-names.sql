-- AC-11 and GN-7 data check: given names an HL7 message took off a record (H-021). Before 2026-12-18 (AC-5) a message with
-- a family name only erased the given names held, and one with the first given name only erased the middle name. Before
-- 2026-12-25 (GN-5) one with a middle name only erased the first. Before 2026-12-26 a matching initial could replace a
-- full name, or regrouping the same words could lose the name gone by (AD-66). One row per affected feed version.
-- `given_now` is what the record holds today, so a row
-- already put right can be told apart. Names are compared by word and without regard to case. A sender may have dropped a
-- name on purpose.
--
-- Read only: it changes nothing. Run it in a read-only session, as operations/data-checks/README.md shows. The rows name
-- patients: keep them as you keep the record. The record is append-only: a correction is made through the application.
WITH named AS (
  SELECT v.patient_id, v.version, v.recorded_at, v.author, v.reason, v.drill,
         v.body->'names'->0->>'family' AS family,
         v.body->'names'->0->>'goes_by' AS goes_by,
         ARRAY(
           SELECT g.value FROM jsonb_array_elements_text(
             CASE WHEN jsonb_typeof(v.body->'names'->0->'given') = 'array'
                  THEN v.body->'names'->0->'given' ELSE '[]'::jsonb END
           ) WITH ORDINALITY AS g(value, n) ORDER BY g.n
         ) AS given
  FROM patient_versions v
), worded AS (
  SELECT n.*, ARRAY(
           SELECT w.word FROM unnest(n.given) WITH ORDINALITY AS g(name, pos)
           CROSS JOIN LATERAL regexp_split_to_table(lower(g.name), '\s+') WITH ORDINALITY AS w(word, pos)
           WHERE w.word <> '' ORDER BY g.pos, w.pos
         ) AS words
  FROM named n
)
SELECT cur.patient_id, cur.version, cur.recorded_at, cur.author, cur.reason,
       prev.family AS family_before, cur.family AS family_after,
       prev.given AS given_before, cur.given AS given_after, latest.given AS given_now,
       prev.goes_by AS goes_by_before, cur.goes_by AS goes_by_after, latest.goes_by AS goes_by_now
FROM worded cur
JOIN worded prev ON prev.patient_id = cur.patient_id AND prev.version = cur.version - 1
JOIN patient_current c ON c.patient_id = cur.patient_id
JOIN named latest ON latest.patient_id = c.patient_id AND latest.version = c.version
WHERE cur.reason LIKE 'HL7 ADT %'
  AND cur.drill = false
  AND (
    -- A strict subset. EXCEPT ALL counts a name written twice as two.
    (EXISTS (SELECT unnest(prev.words) EXCEPT ALL SELECT unnest(cur.words))
     AND NOT EXISTS (SELECT unnest(cur.words) EXCEPT ALL SELECT unnest(prev.words)))
    -- A matching prefix with at least one word reduced to its initial.
    OR (cardinality(cur.words) <= cardinality(prev.words) AND (
      SELECT bool_or(cur.words[i] <> prev.words[i])
         AND bool_and(cur.words[i] = prev.words[i]
                      OR (cur.words[i] ~ '^[[:alpha:]][.]?$'
                          AND left(cur.words[i], 1) = left(prev.words[i], 1)))
      FROM generate_subscripts(cur.words, 1) AS pos(i)
    ))
    -- Changing just the field boundaries lost the name gone by.
    OR (cur.words = prev.words AND lower(cur.given::text) <> lower(prev.given::text)
        AND prev.goes_by IS NOT NULL AND cur.goes_by IS NULL)
  )
ORDER BY cur.recorded_at, cur.patient_id, cur.version
