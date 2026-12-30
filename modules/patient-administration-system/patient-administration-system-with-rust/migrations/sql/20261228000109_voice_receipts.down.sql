-- Refuse to discard a saved answer.
ALTER TABLE reply_tokens ADD CONSTRAINT reply_tokens_no_voice_receipts CHECK (voice_press_hash IS NULL);
ALTER TABLE reply_tokens DROP COLUMN voice_press_hash, DROP COLUMN voice_answer;
