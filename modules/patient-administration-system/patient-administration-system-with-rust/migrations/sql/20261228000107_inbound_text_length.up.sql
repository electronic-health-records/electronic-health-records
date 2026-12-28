-- AD-100, FR-285. A body at the old limit might have been shortened.
-- NULL means that there is no evidence either way. New writers set the flag.
ALTER TABLE inbound_texts ADD COLUMN IF NOT EXISTS body_complete boolean;
UPDATE inbound_texts SET body_complete = true
 WHERE body_complete IS NULL AND char_length(body) < 500;

ALTER TABLE inbound_texts DROP CONSTRAINT IF EXISTS inbound_texts_body_check;
ALTER TABLE inbound_texts ADD CONSTRAINT inbound_texts_body_check CHECK (char_length(body) <= 4096);

-- Include incomplete copies even when the outcome would normally leave the list.
DROP INDEX IF EXISTS idx_inbound_texts_staff;
CREATE INDEX idx_inbound_texts_staff ON inbound_texts (received_at, id)
 WHERE handled_at IS NULL AND (body_complete IS NOT TRUE OR
       outcome IN ('needs_staff','unmatched','ambiguous_number','no_open_reminder','unknown','rejected'));
