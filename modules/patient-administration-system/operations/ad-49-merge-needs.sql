-- AD-49, FR-270, H-28. The audit contains one entry per table moved, sometimes none.
-- See the runbook for the additional check against person-service's merge history.
WITH pairs AS (
    SELECT entity_id AS retired_id, (new_value->>'person_id')::uuid AS target_id
      FROM audit_log
     WHERE action = 'upstream_person_merged'
       AND new_value->>'person_id' IS NOT NULL
    UNION
    -- Combining two profiles also records the pair, even when no other row moved.
    SELECT (old_value->'retired'->>'person_id')::uuid, entity_id
      FROM audit_log
     WHERE entity_type = 'communication_profile' AND action = 'merge'
       AND old_value->'retired'->>'person_id' IS NOT NULL
), checks AS (
    SELECT m.retired_id, m.target_id,
           p.person_id IS NOT NULL AS profile_left,
           ARRAY(
               SELECT r.kind FROM message_kind_refusals r
                WHERE r.subject = 'person:' || m.retired_id AND r.resumed_at IS NULL
                  AND NOT EXISTS (
                      SELECT 1 FROM message_kind_refusals t
                       WHERE t.subject = 'person:' || m.target_id
                         AND t.kind = r.kind AND t.resumed_at IS NULL
                  )
                ORDER BY r.kind
           ) AS missing_refusals,
           EXISTS (
               SELECT 1 FROM whatsapp_optins r JOIN whatsapp_optins t ON t.person_id = m.target_id
                WHERE r.person_id = m.retired_id AND t.withdrawn_at IS NULL
                  AND r.withdrawn_at > t.opted_in_at
           ) AS withdrawal_missed
      FROM pairs m
      LEFT JOIN patient_communication_profiles p ON p.person_id = m.retired_id
)
SELECT retired_id, target_id, profile_left, missing_refusals, withdrawal_missed
  FROM checks
 WHERE profile_left OR cardinality(missing_refusals) > 0 OR withdrawal_missed
 ORDER BY retired_id, target_id;
