-- AD-61 data check (H-018): active allergies that say there is no allergy, such as NKDA, that hold only signs, or whose
-- code names no substance. Before 2026-12-25 they were accepted, and the banner showed them as active allergies. One row
-- per entry. The words and the code systems are those of src/allergies.rs. A person decides what was meant: mark the entry
-- as entered in error, and state that there are no known allergies only if somebody asked. NKDA speaks of medicines only.
-- Drill records are left out; a merged record is not, because its allergies are shown on the record it was merged into.
--
-- Read only: it changes nothing. Run it in a read-only session, as operations/data-checks/README.md shows. The rows name
-- patients: keep them as you keep the record. The record is append-only: a correction is made through the application.
WITH active AS (
  SELECT a.patient_id, a.allergy_id, a.version, a.recorded_at, a.author,
         a.body ->> 'substance' AS substance,
         regexp_replace(upper(a.body ->> 'substance'), '[^[:alnum:]]', '', 'g') AS said,
         btrim(regexp_replace(upper(a.body ->> 'substance'), '[^[:alnum:]]+', ' ', 'g')) AS words,
         btrim(a.body #>> '{coding,system}') AS code_system,
         btrim(a.body #>> '{coding,code}') AS code
  FROM allergy_current a
  JOIN patient_current p ON p.patient_id = a.patient_id
  WHERE a.status = 'active' AND p.drill = false
)
SELECT patient_id, allergy_id, version, substance, code_system, code, recorded_at, author
FROM active
WHERE said = ''
   OR said IN ('NA', 'NIL', 'NILKNOWN', 'NILKNOWNALLERGIES', 'NKA', 'NKDA', 'NOALLERGIES', 'NOALLERGY',
               'NODRUGALLERGIES',
               'NOKNOWNALLERGIES', 'NOKNOWNALLERGY', 'NOKNOWNDRUGALLERGIES', 'NOKNOWNDRUGALLERGY', 'NONE', 'NONEKNOWN',
               'NOTALLERGIC', 'NOTAPPLICABLE', 'NKFA', 'DENIESALLERGIES', 'DENIESALLERGY', 'DENIESDRUGALLERGIES')
   OR words ~ '^(NO|NIL) KNOWN( |$)'
   OR words ~ '(^| )(NKA|NKDA|NKFA)( |$)'
   OR code_system IN ('http://terminology.hl7.org/CodeSystem/v3-NullFlavor', 'http://hl7.org/fhir/v3/NullFlavor',
                      'urn:oid:2.16.840.1.113883.5.1008', 'http://terminology.hl7.org/CodeSystem/data-absent-reason',
                      'http://hl7.org/fhir/data-absent-reason')
   OR (code_system = 'http://snomed.info/sct'
       AND code IN ('716186003', '409137002', '429625007', '428607008', '716220001'))
ORDER BY recorded_at, allergy_id
