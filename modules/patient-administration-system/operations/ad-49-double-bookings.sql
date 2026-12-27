-- AD-49, FR-101, PAS H-33. Run in a read-only PAS session.
WITH visits AS (
    SELECT a.id, a.start_datetime, a.end_datetime, a.status, h.id AS schedule_id,
           CASE WHEN a.slot_id IS NULL THEN a.worker_id ELSE h.owner_id END AS worker_id
      FROM appointments AS a
      LEFT JOIN slots AS s ON s.id = a.slot_id
      LEFT JOIN schedules AS h ON h.id = s.schedule_id
     WHERE a.deleted_at IS NULL AND a.status NOT IN ('cancelled', 'no_show')
       AND a.start_datetime < a.end_datetime
       AND ((a.slot_id IS NULL AND a.worker_id IS NOT NULL) OR h.owner_kind = 'practitioner')
), prior_visits AS (
    -- A long visit may still be running after a shorter one has ended.
    SELECT visits.*,
           max(end_datetime) OVER (PARTITION BY worker_id ORDER BY start_datetime, id
                                   ROWS BETWEEN UNBOUNDED PRECEDING AND 1 PRECEDING) AS prior_end
      FROM visits
), bookings AS (
    -- Start a new group after every gap. Only compare visits within the same group.
    SELECT prior_visits.*,
           count(*) FILTER (WHERE prior_end IS NULL OR prior_end <= start_datetime)
               OVER (PARTITION BY worker_id ORDER BY start_datetime, id) AS group_no
      FROM prior_visits
)
SELECT a.worker_id,
       a.id AS first_id, a.status AS first_status,
       a.start_datetime AS first_start, a.end_datetime AS first_end,
       b.id AS second_id, b.status AS second_status,
       b.start_datetime AS second_start, b.end_datetime AS second_end
  FROM bookings AS a
  JOIN bookings AS b ON b.worker_id = a.worker_id AND b.group_no = a.group_no
   -- The earlier visit must still be running when the later one starts.
   AND (a.start_datetime, a.id) < (b.start_datetime, b.id)
   AND a.end_datetime > b.start_datetime
   -- One schedule can offer several places. Two visits without slots can still clash.
   AND (a.schedule_id IS NULL OR b.schedule_id IS NULL OR a.schedule_id <> b.schedule_id)
 ORDER BY a.worker_id, a.start_datetime, a.id, b.start_datetime, b.id;
