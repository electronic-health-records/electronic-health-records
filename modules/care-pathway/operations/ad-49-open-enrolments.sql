-- AD-49, AD-6, H-006. Run in a read-only care pathway session.
-- A finding calls for review. Neither the cause nor a remedy follows from it.
WITH open_enrolments AS (
    SELECT i.pathway_pid, i.pid, p.pid IS NULL AS unavailable,
           CASE WHEN starts_with(i.subject_ref, 'person:') THEN substr(i.subject_ref, 8) END AS ref
      FROM pathway_instances AS i
      LEFT JOIN care_pathways AS p ON p.pid = i.pathway_pid AND p.deleted_at IS NULL
     WHERE i.deleted_at IS NULL AND i.status IN ('active', 'on_hold')
), unwrapped AS (
    -- Uuid::parse_str also accepts a hyphenated UUID in braces or a URN.
    SELECT pathway_pid, pid,
           CASE WHEN length(ref) = 38 AND ref LIKE '{%}' THEN substr(ref, 2, 36)
                WHEN length(ref) = 45 AND lower(left(ref, 9)) = 'urn:uuid:' THEN right(ref, 36)
                ELSE ref END AS candidate
      FROM open_enrolments
     WHERE NOT unavailable
), identified AS (
    -- PostgreSQL alone accepts extra hyphens. Match the enrolment API's
    -- two bare forms before casting so malformed data cannot join a group.
    SELECT pathway_pid, pid,
           CASE WHEN candidate ~ '^[0-9a-fA-F]{32}$'
                  OR candidate ~ '^[0-9a-fA-F]{8}(-[0-9a-fA-F]{4}){3}-[0-9a-fA-F]{12}$'
                THEN candidate::uuid END AS person_id
      FROM unwrapped
)
SELECT 'pathway_unavailable' AS finding, pathway_pid, ARRAY[pid] AS enrolment_pids
  FROM open_enrolments
 WHERE unavailable
UNION ALL
SELECT 'multiple_open', pathway_pid, array_agg(pid ORDER BY pid)
  FROM identified
 WHERE person_id <> '00000000-0000-0000-0000-000000000000'::uuid
 GROUP BY pathway_pid, person_id
HAVING count(*) > 1
 ORDER BY finding, pathway_pid, enrolment_pids;
