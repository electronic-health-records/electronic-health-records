-- AD-49, FR-262, H-27. Run in a read-only PAS session. Review each group with the ward.
WITH active AS (
    SELECT e.person_id, a.encounter_id, a.bed_id, a.assigned_at,
           count(*) OVER (PARTITION BY e.person_id) AS active_assignments
      FROM bed_assignments AS a
      JOIN encounters AS e ON e.id = a.encounter_id
     WHERE a.released_at IS NULL
)
SELECT person_id, encounter_id, bed_id, assigned_at, active_assignments
  FROM active
 WHERE active_assignments > 1
 ORDER BY person_id, assigned_at, encounter_id, bed_id;
