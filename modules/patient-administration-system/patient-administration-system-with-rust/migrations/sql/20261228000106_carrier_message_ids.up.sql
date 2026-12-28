-- AD-101, FR-18, FR-48. Keep the raw ID and the reported label intact.
-- Only an authenticated carrier's audit identity outranks the label.
ALTER TABLE inbound_texts ADD COLUMN IF NOT EXISTS carrier_key text;
WITH names AS (
    SELECT t.id, COALESCE(
    (SELECT substring(a.user_id FROM 9) FROM audit_log a
      WHERE a.entity_type = 'inbound_text' AND a.entity_id = t.id
        AND a.action = 'received' AND a.user_id LIKE 'carrier:_%'),
    btrim(t.carrier), '') AS name
    FROM inbound_texts t WHERE t.carrier_key IS NULL
)
UPDATE inbound_texts t
   SET carrier_key = CASE WHEN names.name = '' THEN ''
                          ELSE encode(sha256(convert_to(names.name, 'UTF8')), 'hex') END
  FROM names WHERE t.id = names.id;
ALTER TABLE inbound_texts ALTER COLUMN carrier_key SET DEFAULT '',
                          ALTER COLUMN carrier_key SET NOT NULL;

-- A raw text and the reply it produced share the same receipt instant.
-- Leave other historical replies unassigned: a retry must not act again
-- just because the old reply did not record which carrier delivered it.
ALTER TABLE inbound_replies ADD COLUMN IF NOT EXISTS carrier_key text;
UPDATE inbound_replies r SET carrier_key = t.carrier_key
  FROM inbound_texts t
 WHERE r.carrier_key IS NULL AND r.channel = 'sms' AND r.action IN ('confirm', 'cancel')
   AND t.message_id = r.message_id AND t.appointment_id = r.appointment_id
   AND t.person_id = r.person_id AND t.received_at = r.received_at;
ALTER TABLE inbound_replies ALTER COLUMN carrier_key SET DEFAULT '';

CREATE UNIQUE INDEX IF NOT EXISTS uq_inbound_texts_carrier_message
    ON inbound_texts (message_id, carrier_key);
CREATE UNIQUE INDEX IF NOT EXISTS uq_inbound_replies_carrier_message
    ON inbound_replies (message_id, carrier_key) NULLS NOT DISTINCT;
ALTER TABLE inbound_texts DROP CONSTRAINT IF EXISTS inbound_texts_message_id_key;
ALTER TABLE inbound_replies DROP CONSTRAINT IF EXISTS inbound_replies_message_id_key;
