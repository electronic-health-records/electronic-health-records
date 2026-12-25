-- Migration (AD-60): an index for "has this referral been replaced already?".
--
-- A referral that replaces a redirected one names it in `replaces` on its first version, and may do so once. The check
-- read every first version of every referral there is. The index holds only the referrals that replace one.
--
-- It is not UNIQUE: the rule is kept by a lock on the referral replaced (`referrals_store::replaceable`), and an upgrade
-- must not stop at a database that holds two from before. No row is changed.

CREATE INDEX referral_versions_replaces_idx
             ON referral_versions ((body->>'replaces'))
             WHERE version = 1 AND body->>'replaces' IS NOT NULL;
