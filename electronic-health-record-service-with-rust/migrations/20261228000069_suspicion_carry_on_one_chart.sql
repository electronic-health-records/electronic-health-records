-- Migration: a carried suspicion counts as carried only while both records are on one chart (AD-98, hazard H-054). A
-- merge can be undone. Before this, the record the referral was on could then neither change nor see its suspicion,
-- which stayed with the other person's replacement.

-- The record a record's chart is now: itself, or the one at the top of the merges it is under.
CREATE FUNCTION chart_of(record uuid) RETURNS uuid LANGUAGE sql STABLE AS $$
    WITH RECURSIVE up(id) AS (
        SELECT record
      UNION
        SELECT l.target_patient_id FROM patient_link_current l JOIN up ON l.source_patient_id = up.id
        WHERE l.status = 'active'
    )
    SELECT u.id FROM up u
    WHERE NOT EXISTS (SELECT 1 FROM patient_link_current l WHERE l.source_patient_id = u.id AND l.status = 'active')
    LIMIT 1
$$;

-- Every carry: the referral the suspicion came from, the replacement that got it, and whether their records are on one
-- chart now.
CREATE VIEW referral_suspicion_carries AS
SELECT c.carried_from AS source_id, c.referral_id AS replacement_id,
       chart_of(s.patient_id) = chart_of(c.patient_id) AS on_one_chart
FROM referral_suspicion_versions c
JOIN referral_versions s ON s.referral_id = c.carried_from AND s.version = 1
WHERE c.carried_from IS NOT NULL;
