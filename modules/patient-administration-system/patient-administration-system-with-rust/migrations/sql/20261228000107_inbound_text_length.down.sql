-- Never shorten a stored text or lose a known warning to fit the old schema.
DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM inbound_texts WHERE body_complete IS FALSE OR char_length(body) > 500) THEN
        RAISE EXCEPTION 'The old schema cannot preserve the stored texts and their warnings';
    END IF;
END $$;

DROP INDEX IF EXISTS idx_inbound_texts_staff;
CREATE INDEX idx_inbound_texts_staff ON inbound_texts (outcome, created_at)
 WHERE handled_at IS NULL AND outcome IN ('needs_staff','unmatched','ambiguous_number','no_open_reminder','unknown','rejected');
ALTER TABLE inbound_texts DROP CONSTRAINT inbound_texts_body_check;
ALTER TABLE inbound_texts ADD CONSTRAINT inbound_texts_body_check CHECK (char_length(body) <= 500);
ALTER TABLE inbound_texts DROP COLUMN body_complete;
