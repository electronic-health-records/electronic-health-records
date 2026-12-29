-- AD-52, H-020. Compare each merged record with the current survivor.
-- Start at the surviving end so a reversal splits the group. As in
-- links::merged_into, follow at most 16 links. Run CQ-50 for exceptions.
WITH RECURSIVE active AS (
    SELECT source_patient_id, target_patient_id
    FROM patient_link_current
    WHERE status = 'active'
), merged(source_id, survivor_id, depth) AS (
    SELECT a.source_patient_id, a.target_patient_id, 1
    FROM active a
    WHERE NOT EXISTS (
        SELECT 1 FROM active b WHERE b.source_patient_id = a.target_patient_id
    )
    UNION ALL
    SELECT a.source_patient_id, m.survivor_id, m.depth + 1
    FROM active a JOIN merged m ON a.target_patient_id = m.source_id
    WHERE m.depth < 16
), relationships AS (
    -- Match relationships::left_behind. A future start counts. End days
    -- are inclusive in the recorded zone (UTC when no zone was recorded).
    SELECT patient_id, subject, kind
    FROM relationship_current
    WHERE status = 'active' AND kind IN ('self', 'proxy')
      AND (body #>> '{proxy,expires_at}' IS NULL
           OR (body #>> '{proxy,expires_at}')::bigint > extract(epoch FROM now()))
      AND (body #>> '{period,end}' IS NULL
           OR (body #>> '{period,end}')::date >=
              (now() AT TIME ZONE coalesce(body #>> '{period,time_zone}', 'UTC'))::date)
)
-- Never print account IDs. A missing relationship needs human review.
SELECT DISTINCT m.source_id::text AS source_id, m.survivor_id::text AS survivor_id, old.kind
FROM merged m JOIN relationships old ON old.patient_id = m.source_id
WHERE NOT EXISTS (
    SELECT 1 FROM relationships current_link
    WHERE current_link.patient_id = m.survivor_id
      AND current_link.subject = old.subject AND current_link.kind = old.kind
)
ORDER BY source_id, survivor_id, kind;
