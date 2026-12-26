-- Migration: the outbox moves to `axa-transactional-outbox` 0.6.0 (axa 0.31).
--
-- Rebuilds `axa_outbox_owed_line` as an expression index over `coalesce(tenant, '')` so tenant
-- ordering queries match the index, hardens `axa_outbox_payloads_guard()` with `SET search_path =
-- pg_catalog`, updates `axa_outbox_owed_guard()` to allow holds up to 24 hours ahead, and updates
-- `axa_outbox_leases_guard()` to compare against `clock_timestamp()`.

DO $$
DECLARE
    legacy boolean;
BEGIN
    SELECT i.indnkeyatts = 3 OR (i.indnkeyatts = 4 AND i.indexprs IS NULL) INTO legacy
    FROM pg_class idx
    JOIN pg_namespace n ON n.oid = idx.relnamespace
    JOIN pg_index i ON i.indexrelid = idx.oid
    WHERE n.nspname = current_schema()
      AND idx.relname = 'axa_outbox_owed_line'
      AND idx.relkind = 'i';
    IF legacy THEN
        DROP INDEX axa_outbox_owed_line;
    END IF;
    CREATE INDEX IF NOT EXISTS axa_outbox_owed_line
        ON axa_outbox_owed (topic, key, (coalesce(tenant, '')), id) WHERE state <> 'failed';
END
$$;

CREATE OR REPLACE FUNCTION axa_outbox_payloads_guard() RETURNS trigger
LANGUAGE plpgsql SET search_path = pg_catalog AS $$
DECLARE
    erased boolean := false;
BEGIN
    IF TG_OP = 'UPDATE'
        AND NEW.payload IS NULL AND NEW.sealed IS NULL
        AND (OLD.payload IS NOT NULL OR OLD.sealed IS NOT NULL)
        AND to_jsonb(NEW) - 'payload' - 'sealed' = to_jsonb(OLD) - 'payload' - 'sealed'
    THEN
        EXECUTE pg_catalog.format(
            'SELECT EXISTS (SELECT 1 FROM %I.axa_outbox_attempts
                WHERE event_id = $1 AND outcome = ''erased'')',
            TG_TABLE_SCHEMA
        ) INTO erased USING OLD.event_id;
    END IF;
    IF erased THEN
        RETURN NEW;
    END IF;
    RAISE EXCEPTION '% on axa_outbox_payloads is refused: a payload is only blanked, once erased',
        TG_OP;
END
$$;

CREATE OR REPLACE FUNCTION axa_outbox_owed_guard() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    IF TG_OP = 'TRUNCATE' THEN
        RAISE EXCEPTION 'TRUNCATE on axa_outbox_owed is refused: it is derived from the record';
    END IF;
    IF pg_trigger_depth() > 1 THEN
        RETURN coalesce(NEW, OLD);
    END IF;
    IF TG_OP = 'UPDATE'
        AND to_jsonb(NEW) - 'held_since' - 'recheck_at' - 'sending_since'
            = to_jsonb(OLD) - 'held_since' - 'recheck_at' - 'sending_since'
        AND (NEW.sending_since IS NOT DISTINCT FROM OLD.sending_since
            OR (OLD.sending_since IS NULL AND OLD.state = 'claimed'
                AND NEW.sending_since <= now()))
        AND (NEW.held_since IS NULL OR NEW.held_since <= now())
        AND (NEW.recheck_at IS NULL OR NEW.recheck_at <= now() + interval '24 hours')
    THEN
        RETURN NEW;
    END IF;
    RAISE EXCEPTION '% on axa_outbox_owed is refused: it changes only as the record does',
        TG_OP;
END
$$;

CREATE OR REPLACE FUNCTION axa_outbox_leases_guard() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    IF NEW.heard_at > clock_timestamp() THEN
        RAISE EXCEPTION 'a lease in axa_outbox_leases cannot be heard from in the future';
    END IF;
    IF TG_OP = 'UPDATE' AND (NEW.claim <> OLD.claim OR NEW.relay <> OLD.relay) THEN
        RAISE EXCEPTION 'a lease in axa_outbox_leases cannot change its claim or relay';
    END IF;
    RETURN NEW;
END
$$;
