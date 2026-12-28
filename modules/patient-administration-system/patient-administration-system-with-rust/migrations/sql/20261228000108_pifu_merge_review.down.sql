-- AD-99. Refuse rollback if a review, its queue history or a saved view needs the new values.
ALTER TABLE pifu_episodes DROP CONSTRAINT IF EXISTS pifu_episodes_status_check;
ALTER TABLE pifu_episodes ADD CONSTRAINT pifu_episodes_status_check CHECK (status IN ('active','closed'));

ALTER TABLE work_items DROP CONSTRAINT IF EXISTS work_items_subject_kind_check;
ALTER TABLE work_items ADD CONSTRAINT work_items_subject_kind_check CHECK (subject_kind IS NULL OR subject_kind IN ('appointment','pathway','profile','alert','waitlist_entry'));

ALTER TABLE work_items DROP CONSTRAINT IF EXISTS work_items_kind_check;
ALTER TABLE work_items ADD CONSTRAINT work_items_kind_check CHECK (kind IN ('call','follow_up','validation','needs_review','tolerance_alert','unreached','absence_rebook','no_outcome','follow_up_overdue','overlapping_visits'));

ALTER TABLE work_views DROP CONSTRAINT IF EXISTS work_views_kind_check;
ALTER TABLE work_views ADD CONSTRAINT work_views_kind_check CHECK (kind IS NULL OR kind IN ('call','follow_up','validation','needs_review','tolerance_alert','unreached','absence_rebook','no_outcome','follow_up_overdue','overlapping_visits'));

DROP INDEX IF EXISTS idx_pifu_merge_review;
