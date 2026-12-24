-- Migration: fluid entries (EM-4): one amount in or out of a person, or why nobody measured it. Append-only versions with
-- a `*_current` view, as `nutrition_versions`; triggers refuse `UPDATE`, `DELETE` and `TRUNCATE`. An entry can carry
-- security labels, so `entry_labels` takes its kind; no row there changes.

CREATE TABLE fluid_versions (
                fluid_id UUID NOT NULL,
                version INTEGER NOT NULL CHECK (version >= 1),
                patient_id UUID NOT NULL,
                recorded_at TIMESTAMPTZ NOT NULL DEFAULT clock_timestamp(),
                author TEXT NOT NULL,
                reason TEXT,
                status TEXT NOT NULL CHECK (status IN ('recorded', 'entered-in-error')),
                body JSONB NOT NULL,
                PRIMARY KEY (fluid_id, version)
            );

CREATE INDEX fluid_versions_patient_idx ON fluid_versions (patient_id, recorded_at);

CREATE VIEW fluid_current AS
             SELECT v.fluid_id, v.version, v.patient_id, v.recorded_at, v.author, v.reason, v.status, v.body
             FROM fluid_versions v
             WHERE NOT EXISTS (
                 SELECT 1 FROM fluid_versions n WHERE n.fluid_id = v.fluid_id AND n.version > v.version
             );

CREATE FUNCTION fluid_versions_immutable() RETURNS trigger AS $$
             BEGIN
               RAISE EXCEPTION 'fluid_versions is append-only';
             END;
             $$ LANGUAGE plpgsql;

CREATE TRIGGER fluid_versions_no_change BEFORE UPDATE OR DELETE ON fluid_versions
             FOR EACH ROW EXECUTE FUNCTION fluid_versions_immutable();

CREATE TRIGGER fluid_versions_no_truncate BEFORE TRUNCATE ON fluid_versions
             FOR EACH STATEMENT EXECUTE FUNCTION fluid_versions_immutable();

ALTER TABLE entry_labels DROP CONSTRAINT entry_labels_kind_check;

ALTER TABLE entry_labels ADD CONSTRAINT entry_labels_kind_check
             CHECK (kind IN ('problem', 'relative-history', 'compatibility-typing', 'vaccination', 'nutrition-assessment', 'fluid-entry'));
