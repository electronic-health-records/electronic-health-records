-- AD-103, FR-286. Run read-only. A visit may have changed since posting.
WITH links AS (
    SELECT c.id AS charge_id, link.field,
           CASE WHEN link.visit_id IS NULL THEN 'missing'
                WHEN link.person_id IS DISTINCT FROM a.person_id THEN 'other_person'
                WHEN link.deleted_at IS NOT NULL THEN 'deleted'
           END AS reason
      FROM charges AS c
      JOIN accounts AS a ON a.id = c.account_id
      LEFT JOIN encounters AS e ON e.id = c.encounter_id
      LEFT JOIN appointments AS p ON p.id = c.appointment_id
     CROSS JOIN LATERAL (VALUES
         ('encounter_id', c.encounter_id, e.id, e.person_id, e.deleted_at),
         ('appointment_id', c.appointment_id, p.id, p.person_id, p.deleted_at)
     ) AS link(field, supplied_id, visit_id, person_id, deleted_at)
     WHERE link.supplied_id IS NOT NULL
)
SELECT charge_id, field, reason
  FROM links
 WHERE reason IS NOT NULL
 ORDER BY charge_id, field;
