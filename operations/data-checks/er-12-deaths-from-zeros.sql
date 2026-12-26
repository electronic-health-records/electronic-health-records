-- ER-12 data check (H-046): reports of a death that an HL7 feed made with a date it could not read, and that still stand.
-- Before 2026-12-26 a message that gave zeros (00000000) for the date of death of a living patient recorded a report of their
-- death and held contact with them. The report does not keep what the message said, so one made from another unreadable
-- date is listed too, and may be true. One row per report: what it says now, and whether a person has confirmed it.
--
-- Look first at a confirmed one: it stops the patient's own login and their proxy. A report that is wrong is withdrawn by a
-- clinician on the patient's page, with a reason.
--
-- Read only: it changes nothing. Run it in a read-only session, as operations/data-checks/README.md shows. The rows name
-- patients by id: keep them as you keep the record.
SELECT c.patient_id, c.assertion_id, first.recorded_at AS reported_at, first.author AS reported_by, c.status AS status_now,
       c.status <> 'reported' AS confirmed_by_a_person, c.recorded_at AS status_since
FROM death_assertion_current c
JOIN death_assertion_versions first ON first.assertion_id = c.assertion_id AND first.version = 1
JOIN patient_current p ON p.patient_id = c.patient_id AND p.drill = false
WHERE c.status <> 'withdrawn-in-error'
  AND first.body #>> '{reported_by,kind}' = 'feed'
  AND first.body #>> '{occurred,kind}' = 'not-known'
  AND first.body #>> '{occurred,reason}' = 'the message gave a date that could not be read'
ORDER BY confirmed_by_a_person DESC, first.recorded_at, c.assertion_id;
