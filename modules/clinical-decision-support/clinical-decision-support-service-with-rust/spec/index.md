# Service — Specification

Source of truth for this crate's internals. Routes and status codes are in the [API surface](../../spec/09-api-surface.md).

## 1. NEWS2 on `patient-view` (`news2-patient-view`)

| Parameter | Code | Value |
|---|---|---|
| respiration rate | LOINC 9279-1 | `/min` |
| oxygen saturation | LOINC 2708-6 or 59408-5 | `%` |
| systolic blood pressure | LOINC 8480-6, alone or as a component | `mm[Hg]` |
| pulse | LOINC 8867-4 | `/min` |
| temperature | LOINC 8310-5 | `Cel` |
| air or oxygen | local `supplemental-oxygen` | boolean |
| consciousness | local `acvpu` | local `alert`, `confusion`, `voice`, `pain`, `unresponsive` |
| SpO2 scale | local `spo2-scale` | local `1` or `2` |
| pregnancy | local `pregnant` | boolean |

LOINC codes and units are those of the FHIR R4 vital signs profile. "Local" is `urn:clinical-decision-support:observation`,
a placeholder until OQ-4 is answered.

Selecting a reading:

1. Only `final`, `amended` and `corrected` observations count. A reading is an observation with the code, or a component
   with it. Components never hide the observation's own value: pulse oximetry carries its flow and concentration of oxygen
   beside it, and those two are not read. When an observation's own value and its component differ, rule 4 applies. A
   blood pressure panel (85354-9) without a systolic reading is still a blood pressure: when it is the newest, or has no
   time, the systolic is not scored.
2. The newest is used. If it has no value, another unit, a comparator (`<`), or a time in the future (more than 5
   minutes), the parameter is not scored; an older reading does not replace it.
3. If any reading of the parameter has no usable time, the newest cannot be told, so it is not scored.
4. Two different values at one time: not scored. Values are compared by what they say (the number, comparator and unit
   code; the codes of a concept), so one reading sent twice in two spellings is one reading.
5. Readings over 12 hours old, or more than 60 minutes before the newest in the set, are not scored.
6. SpO2 scale: the newest recorded, whatever its age. None recorded: scale 1, with a caution, as the RCP says. Unreadable:
   not scored, and the note says that the recorded scale cannot be read.
7. A recorded pregnancy stops the score whatever its age; "not pregnant" counts for 12 hours, after which the card says the last record is too old, not that there is none. A pregnancy record that
   cannot be read (no usable time, a time in the future, two answers at once, or no yes or no) is not "none recorded":
   there is no total, only the risk it cannot be below, and the card says so.
8. Age is the youngest the birth date allows, so a birth year alone does not make a 15-year-old 16. "Today" is UTC.

Two searches ask for observations: `observations` for the vital signs, `standing` for the scale and pregnancy, which stand
until somebody changes them and which days of vital signs would push off a shared page. Each is the newest 100. Either one
missing or failed is a 412; null means that none is recorded. When `standing` has a next page, a scale or pregnancy that is
not on it is not known, rather than not recorded: without the scale the saturation is not scored, and without the pregnancy
there is no total, only the risk it cannot be below. The card says so.

Cards: high is `critical`; medium and low–medium are `warning`; low is `info`. An incomplete set uses the risk it cannot be
below. No vital sign at all gives no card.

## 2. Allergy on `order-sign` (`allergy-same-code-order-sign`)

Compares each draft `MedicationRequest`'s `medicationCodeableConcept` with each `AllergyIntolerance` that is not refuted,
entered in error, inactive or resolved. The same code is `critical`. No allergy status at all is `warning`, and so is a list
whose every entry was entered in error: a mistake establishes nothing, while an allergy that was refuted or has resolved does. An order or an
An allergy's codes are those of `code` and of each `reaction[].substance`.
allergy without a code is `info`, and a blank code or one from HL7's systems for "no value" (`UNK`, say) counts as none. Other kinds of order, and `medicationReference`, are not compared; the latter is
reported as having no code.

## 3. Plumbing

axa gives the middleware, problem documents, version negotiation, health routes, logs (`RUST_LOG`) and graceful shutdown.
Its settings are fixed in `app::plumbing`: 2 MiB bodies, 30 seconds, no CORS, no HSTS, no compression.
`CDS_CLINICAL_SAFETY_OFFICER` names the site's officer; unset, the start logs a warning and `/api/site` says null.

## 4. Feedback

Validated as a whole and appended as a whole, then synced to disk. The comment's text is dropped. The service does not
check that it issued the card. Two processes must not share one file.
