-- Outbox events left for a person (EhrOutboxStuck, operations/monitoring/runbook.md).
--
-- An event whose delivery failed MAX_ATTEMPTS (5) times is held as 'failed' and another system has not received it.
-- This lists each one, oldest first, with what it was for and the last reason given. It reads no payload: what the
-- event carried stays in the database. Read-only: release is a separate, audited step (axa::outbox::release, which has
-- no route or screen yet).
--
-- Run in a read-only session (operations/data-checks/README.md).
SELECT
    owed.event_id,
    events.topic,
    events.kind,
    events.key,
    events.created_at,
    owed.charges AS failed_attempts,
    owed.reason AS last_reason,
    (SELECT max(attempts.at) FROM axa_outbox_attempts AS attempts
     WHERE attempts.event_id = owed.event_id) AS last_attempt_at
FROM axa_outbox_owed AS owed
JOIN axa_outbox_events AS events ON events.event_id = owed.event_id
WHERE owed.state = 'failed'
ORDER BY events.created_at, owed.id;
