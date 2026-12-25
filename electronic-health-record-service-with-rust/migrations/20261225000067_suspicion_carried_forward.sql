-- AD-57. Find the carry from a source referral even after its replacement has been amended.
-- Keep any pre-existing divergent chains for review.
CREATE INDEX referral_suspicion_carried_from_idx ON referral_suspicion_versions (carried_from)
    WHERE carried_from IS NOT NULL;
