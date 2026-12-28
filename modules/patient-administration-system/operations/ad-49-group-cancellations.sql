-- AD-49, FR-183, H-25. Candidates for review only. A rolled-back request can leave no receipt.
WITH group_slots AS (
    SELECT id FROM slots WHERE capacity > 1
    UNION
    SELECT entity_id FROM audit_log
     WHERE entity_type = 'slot' AND action = 'set_capacity'
       AND ((old_value->>'capacity')::int > 1 OR (new_value->>'capacity')::int > 1)
), rejections AS (
    SELECT appointment_id, person_id, max(received_at) AS last_rejected_at
      FROM inbound_replies
     WHERE action = 'cancel' AND status = 'rejected'
     GROUP BY appointment_id, person_id
)
SELECT a.slot_id, a.id AS appointment_id, a.start_datetime, a.status, r.last_rejected_at
  FROM group_slots g
  JOIN appointments a ON a.slot_id = g.id
  LEFT JOIN rejections r ON r.appointment_id = a.id AND r.person_id = a.person_id
 WHERE a.deleted_at IS NULL AND a.status IN ('booked', 'no_show')
 ORDER BY a.start_datetime, a.slot_id, a.id;
