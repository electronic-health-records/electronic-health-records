-- Migration: nutrition assessments (EM-3): what somebody weighed, measured, saw and judged on one day. Append-only versions with
-- a `*_current` view, as `vaccination_versions`; triggers refuse `UPDATE`, `DELETE` and `TRUNCATE`. An entry can carry
-- security labels, so `entry_labels` takes its kind; no row there changes.

CREATE TABLE nutrition_versions (
                nutrition_id UUID NOT NULL,
                version INTEGER NOT NULL CHECK (version >= 1),
                patient_id UUID NOT NULL,
                recorded_at TIMESTAMPTZ NOT NULL DEFAULT clock_timestamp(),
                author TEXT NOT NULL,
                reason TEXT,
                status TEXT NOT NULL CHECK (status IN ('recorded', 'entered-in-error')),
                body JSONB NOT NULL,
                PRIMARY KEY (nutrition_id, version)
            );

CREATE INDEX nutrition_versions_patient_idx ON nutrition_versions (patient_id, recorded_at);

CREATE VIEW nutrition_current AS
             SELECT v.nutrition_id, v.version, v.patient_id, v.recorded_at, v.author, v.reason, v.status, v.body
             FROM nutrition_versions v
             WHERE NOT EXISTS (
                 SELECT 1 FROM nutrition_versions n WHERE n.nutrition_id = v.nutrition_id AND n.version > v.version
             );

CREATE FUNCTION nutrition_versions_immutable() RETURNS trigger AS $$
             BEGIN
               RAISE EXCEPTION 'nutrition_versions is append-only';
             END;
             $$ LANGUAGE plpgsql;

CREATE TRIGGER nutrition_versions_no_change BEFORE UPDATE OR DELETE ON nutrition_versions
             FOR EACH ROW EXECUTE FUNCTION nutrition_versions_immutable();

CREATE TRIGGER nutrition_versions_no_truncate BEFORE TRUNCATE ON nutrition_versions
             FOR EACH STATEMENT EXECUTE FUNCTION nutrition_versions_immutable();

ALTER TABLE entry_labels DROP CONSTRAINT entry_labels_kind_check;

ALTER TABLE entry_labels ADD CONSTRAINT entry_labels_kind_check
             CHECK (kind IN ('problem', 'relative-history', 'compatibility-typing', 'vaccination', 'nutrition-assessment'));
