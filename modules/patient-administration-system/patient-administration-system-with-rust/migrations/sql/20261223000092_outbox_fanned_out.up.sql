-- AD-47, FR-192: when an event was queued for the subscribers of its topic, so that a pass reads only the events it has
-- not seen. NULL for one not seen yet, and for good on an event older than every active subscription, which no pass wants.

ALTER TABLE outbox_events ADD COLUMN IF NOT EXISTS fanned_out_at TIMESTAMPTZ;
CREATE INDEX IF NOT EXISTS idx_outbox_events_not_fanned_out ON outbox_events (at, id) WHERE fanned_out_at IS NULL;
