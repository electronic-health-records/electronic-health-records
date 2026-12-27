-- AD-49, FR-267, PAS H-24. Run in a read-only PAS session.
SELECT h.owner_kind, h.owner_id, h.id AS schedule_id, s.id AS slot_id,
       s.start_datetime AS slot_start, s.end_datetime AS slot_end,
       a.id AS absence_id, a.starts_at AS absence_start, a.ends_at AS absence_end
  FROM slots AS s
  JOIN schedules AS h ON h.id = s.schedule_id
  JOIN staff_absences AS a ON a.owner_kind = h.owner_kind AND a.owner_id = h.owner_id
 WHERE s.status = 'free' AND a.withdrawn_at IS NULL
   AND a.starts_at < s.end_datetime AND a.ends_at > s.start_datetime
 ORDER BY h.owner_kind, h.owner_id, s.start_datetime, s.id, a.starts_at, a.id;
