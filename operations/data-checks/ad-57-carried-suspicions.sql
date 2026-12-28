-- AD-57, H-054. Review the two histories together. The original may have changed after
-- the copy, or acquired an outcome. A later amendment on the replacement alone is normal.
-- Report IDs only. Never choose between discrepant histories by date or change either row.
SELECT source.referral_id::text AS original, copy.referral_id::text AS replacement
FROM referral_suspicion_versions copy
JOIN referral_suspicion_current source ON source.referral_id = copy.carried_from
WHERE copy.carried_from IS NOT NULL
  AND (source.body IS DISTINCT FROM copy.body
       OR EXISTS (SELECT 1 FROM referral_suspicion_outcome_current o
                  WHERE o.referral_id = source.referral_id)
       -- AD-98: the two records are no longer on one chart, so the replacement holds somebody else's suspicion.
       OR EXISTS (SELECT 1 FROM referral_suspicion_carries c
                  WHERE c.replacement_id = copy.referral_id AND NOT c.on_one_chart))
ORDER BY original, replacement;
