-- CQ-50, H-008, H-020. List the records from which links::merged_into
-- would encounter a seventeenth merge. Review the history of each group
-- before deciding whether to undo a merge through the application.
-- Walk backwards from every active link. UNION keeps one row per source
-- and depth, and the reader's bound stops the walk even in a cycle.
WITH RECURSIVE active AS (
    SELECT source_patient_id, target_patient_id
    FROM patient_link_current
    WHERE status = 'active'
), paths(patient_id, depth) AS (
    SELECT source_patient_id, 1 FROM active
    UNION
    SELECT a.source_patient_id, p.depth + 1
    FROM active a JOIN paths p ON a.target_patient_id = p.patient_id
    WHERE p.depth < 17
)
SELECT patient_id::text AS patient_id
FROM paths
WHERE depth = 17
ORDER BY patient_id;
