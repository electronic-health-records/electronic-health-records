-- care_pathways.updated_at was a column default and no statement advanced it,
-- so FHIR meta.lastUpdated and _lastUpdated gave the creation time for good. A
-- trigger moves it, for every writer, when what a reader is served changes. A
-- write of the integrity columns alone (a re-sign) is not such a change. It only
-- moves forward, also when an earlier transaction writes after a later one.
CREATE OR REPLACE FUNCTION advance_care_pathway_updated_at()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at := GREATEST(clock_timestamp(), OLD.updated_at + interval '1 microsecond');
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER advance_care_pathways_updated_at
    BEFORE UPDATE ON care_pathways
    FOR EACH ROW
    WHEN (OLD.name IS DISTINCT FROM NEW.name
        OR OLD.data IS DISTINCT FROM NEW.data
        OR OLD.active IS DISTINCT FROM NEW.active
        OR OLD.deleted_at IS DISTINCT FROM NEW.deleted_at)
    EXECUTE FUNCTION advance_care_pathway_updated_at();

-- What the audit trail says changed before this, so that the rows do not go on
-- giving their creation time. A change with no audit row is not found.
UPDATE care_pathways AS p
    SET updated_at = a.at
    FROM (SELECT entity_pid, max(created_at) AS at
          FROM audit_logs
          WHERE action IN ('updated', 'merged', 'merged_into', 'deleted', 'erased')
          GROUP BY entity_pid) AS a
    WHERE a.entity_pid = p.pid AND a.at > p.updated_at;
