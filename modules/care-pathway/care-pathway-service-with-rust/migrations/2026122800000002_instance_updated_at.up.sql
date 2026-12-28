-- The enrolment, step and segment rows have the same fault care_pathways had:
-- updated_at was a column default and no statement advanced it, so their
-- answers gave the creation time as the time of the last change.

-- What the audit trail says changed before this. Filled in first, so that the
-- triggers below do not replace these times with the time of the migration. A
-- change with no audit row is not found.
UPDATE pathway_instances AS i
    SET updated_at = a.at
    FROM (SELECT entity_pid, max(created_at) AS at
          FROM audit_logs
          WHERE action IN ('instance_status_changed', 'instance_reviewed', 'instance_urgency_changed',
                           'instance_tier_changed', 'instance_clock_set', 'instance_pathway_merged')
          GROUP BY entity_pid) AS a
    WHERE a.entity_pid = i.pid AND a.at > i.updated_at;

UPDATE instance_steps AS s
    SET updated_at = a.at
    FROM (SELECT entity_pid, max(created_at) AS at
          FROM audit_logs
          WHERE action = 'instance_step_completed'
          GROUP BY entity_pid) AS a
    WHERE a.entity_pid = s.pid AND a.at > s.updated_at;

UPDATE instance_segments AS s
    SET updated_at = a.at
    FROM (SELECT snapshot ->> 'segment' AS pid, max(created_at) AS at
          FROM audit_logs
          WHERE action = 'instance_segment_closed'
          GROUP BY snapshot ->> 'segment') AS a
    WHERE a.pid = s.pid::text AND a.at > s.updated_at;

-- From here on a trigger moves it, for every writer, when a row changes. It only
-- moves forward, also when an earlier transaction writes after a later one.
CREATE OR REPLACE FUNCTION advance_instance_updated_at()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at := GREATEST(clock_timestamp(), OLD.updated_at + interval '1 microsecond');
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER advance_pathway_instances_updated_at
    BEFORE UPDATE ON pathway_instances
    FOR EACH ROW
    WHEN (OLD.* IS DISTINCT FROM NEW.*)
    EXECUTE FUNCTION advance_instance_updated_at();

CREATE TRIGGER advance_instance_steps_updated_at
    BEFORE UPDATE ON instance_steps
    FOR EACH ROW
    WHEN (OLD.* IS DISTINCT FROM NEW.*)
    EXECUTE FUNCTION advance_instance_updated_at();

CREATE TRIGGER advance_instance_segments_updated_at
    BEFORE UPDATE ON instance_segments
    FOR EACH ROW
    WHEN (OLD.* IS DISTINCT FROM NEW.*)
    EXECUTE FUNCTION advance_instance_updated_at();
