-- AD-76. Preserve disjoint exposure intervals across rollback and reopening.
ALTER TABLE noshow_rollout ADD COLUMN IF NOT EXISTS past_live tstzmultirange NOT NULL DEFAULT '{}';

-- The former schema kept only the first opening and the last stage change.
-- Recover only transitions whose bounds the audit actually recorded.
WITH events AS (
    SELECT new_value->>'service_type' AS svc, action, at,
           lead(at) OVER (PARTITION BY new_value->>'service_type' ORDER BY at, id) AS next_at
    FROM audit_log WHERE entity_type = 'noshow_model' AND action IN ('rollout_live','rollout_shadow')
), history AS (
    SELECT svc, range_agg(tstzrange(at, next_at, '[)')) FILTER (WHERE action = 'rollout_live' AND next_at IS NOT NULL) AS periods,
           max(at) FILTER (WHERE action = 'rollout_live') AS last_open
    FROM events GROUP BY svc
)
UPDATE noshow_rollout r SET past_live = coalesce(h.periods, '{}'),
    live_since = CASE WHEN r.stage = 'live' THEN coalesce(h.last_open, r.live_since) ELSE r.live_since END
FROM history h WHERE r.service_type = h.svc AND r.past_live = '{}';
