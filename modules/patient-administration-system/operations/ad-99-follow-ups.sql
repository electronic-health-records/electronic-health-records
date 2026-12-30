-- AD-99, FR-270, PAS H-35. Review only. A request mismatch alone cannot establish identity.
WITH pairs AS (
    SELECT entity_id AS retired_id, (new_value->>'person_id')::uuid AS target_id
      FROM audit_log
     WHERE action = 'upstream_person_merged' AND new_value->>'person_id' IS NOT NULL
    UNION
    SELECT (old_value->'retired'->>'person_id')::uuid, entity_id
      FROM audit_log
     WHERE entity_type = 'communication_profile' AND action = 'merge'
       AND old_value->'retired'->>'person_id' IS NOT NULL
), evidence AS (
    SELECT e.id AS episode_id, p.target_id AS other_id, true AS recorded_merge,
           false AS open_request
      FROM pairs p JOIN pifu_episodes e ON e.person_id = p.retired_id
     WHERE p.target_id <> e.person_id
    UNION ALL
    SELECT r.episode_id, r.person_id, false, r.handled_at IS NULL
      FROM pifu_requests r JOIN pifu_episodes e ON e.id = r.episode_id
     WHERE r.person_id <> e.person_id
)
SELECT e.id AS episode_id, e.status, e.expires_at, e.person_id AS episode_person_id, x.other_id,
       bool_or(x.recorded_merge) AS recorded_merge,
       count(*) FILTER (WHERE NOT x.recorded_merge) AS requests,
       count(*) FILTER (WHERE x.open_request) AS open_requests
  FROM evidence x JOIN pifu_episodes e ON e.id = x.episode_id
 GROUP BY e.id, x.other_id
 ORDER BY e.expires_at, e.id, x.other_id;
