-- Migration: vaccinations (RC-5): a dose given, a dose not given, or that there was none before. Append-only versions with a
-- `*_current` view, as `typing_versions`; triggers refuse `UPDATE`, `DELETE` and `TRUNCATE`. An entry can carry security
-- labels, so `entry_labels` takes its kind; no row there changes.

CREATE TABLE vaccination_versions (
                vaccination_id UUID NOT NULL,
                version INTEGER NOT NULL CHECK (version >= 1),
                patient_id UUID NOT NULL,
                recorded_at TIMESTAMPTZ NOT NULL DEFAULT clock_timestamp(),
                author TEXT NOT NULL,
                reason TEXT,
                status TEXT NOT NULL CHECK (status IN ('recorded', 'entered-in-error')),
                body JSONB NOT NULL,
                PRIMARY KEY (vaccination_id, version)
            );

CREATE INDEX vaccination_versions_patient_idx ON vaccination_versions (patient_id, recorded_at);

CREATE VIEW vaccination_current AS
             SELECT v.vaccination_id, v.version, v.patient_id, v.recorded_at, v.author, v.reason, v.status, v.body
             FROM vaccination_versions v
             WHERE NOT EXISTS (
                 SELECT 1 FROM vaccination_versions n WHERE n.vaccination_id = v.vaccination_id AND n.version > v.version
             );

CREATE FUNCTION vaccination_versions_immutable() RETURNS trigger AS $$
             BEGIN
               RAISE EXCEPTION 'vaccination_versions is append-only';
             END;
             $$ LANGUAGE plpgsql;

CREATE TRIGGER vaccination_versions_no_change BEFORE UPDATE OR DELETE ON vaccination_versions
             FOR EACH ROW EXECUTE FUNCTION vaccination_versions_immutable();

CREATE TRIGGER vaccination_versions_no_truncate BEFORE TRUNCATE ON vaccination_versions
             FOR EACH STATEMENT EXECUTE FUNCTION vaccination_versions_immutable();

ALTER TABLE entry_labels DROP CONSTRAINT entry_labels_kind_check;

ALTER TABLE entry_labels ADD CONSTRAINT entry_labels_kind_check
             CHECK (kind IN ('problem', 'relative-history', 'compatibility-typing', 'vaccination'));
