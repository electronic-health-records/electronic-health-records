-- AD-102. One terminal answer per single-use link. Older callers supply no press ID.
ALTER TABLE reply_tokens
    ADD COLUMN voice_press_hash text,
    ADD COLUMN voice_answer text,
    ADD CONSTRAINT reply_tokens_voice_receipt_check CHECK (
        (voice_press_hash IS NULL AND voice_answer IS NULL) OR
        (voice_press_hash IS NOT NULL AND voice_press_hash ~ '^[0-9a-f]{64}$'
         AND voice_answer IS NOT NULL AND voice_answer <> ''
         AND consumed_at IS NOT NULL AND consumed_action IS NOT NULL)
    );
