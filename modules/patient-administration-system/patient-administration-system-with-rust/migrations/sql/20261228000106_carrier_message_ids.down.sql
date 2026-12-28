-- Refuse to downgrade if two carriers have used the same ID. Never discard a row.
ALTER TABLE inbound_texts ADD CONSTRAINT inbound_texts_message_id_key UNIQUE (message_id);
ALTER TABLE inbound_replies ADD CONSTRAINT inbound_replies_message_id_key UNIQUE (message_id);
ALTER TABLE inbound_texts DROP COLUMN carrier_key;
ALTER TABLE inbound_replies DROP COLUMN carrier_key;
