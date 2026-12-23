-- FR-265 (AD-30): what the other record said, where two merged people's communication profiles differ and only one
-- answer can be kept. An object from field to the answers not kept. NULL when nothing waits for a person.

ALTER TABLE patient_communication_profiles ADD COLUMN merge_conflicts jsonb NULL CHECK (merge_conflicts IS NULL OR (jsonb_typeof(merge_conflicts) = 'object' AND merge_conflicts <> '{}'::jsonb));
