# Twins, triplets and more (MB)

**NOT FOR CLINICAL USE. Asked for by the maintainer on 2026-12-25. No clinician, midwife, or parent of twins has read it.**

A patient's identity record says, where somebody recorded it, whether the person was born alone or is one of a multiple birth, and
which one. It is written in words, "Twin 2 of 2", wherever staff check who a patient is.

**Why.** Babies of one birth share a family name, a birth date, an address and often a telephone number. Before they are named and
numbered, nothing else tells them apart, and errors that swap them are known ([maternity](../maternity/index.md)). Until this, the
record could hold two unnumbered babies both called "Baby", and an administrator could merge them (H-001, H-020).

## What is recorded

`multiple_birth` on the `Patient`, with two parts:

| `kind` | Babies | On the screen |
|---|---|---|
| `single` | 1 | Shown where identity is edited, and not in the banner |
| `twin` | 2 | Twin 1 of 2 |
| `triplet` | 3 | Triplet 1 of 3 |
| `quadruplet` ("quad") | 4 | Quadruplet 1 of 4 |
| `quintuplet` ("quin", "quint") | 5 | Quintuplet 1 of 5 |
| `sextuplet` | 6 | Sextuplet 1 of 6 |
| `septuplet` | 7 | Septuplet 1 of 7 |
| `octuplet` | 8 | Octuplet 1 of 8 |
| `nonuplet` | 9 | Nonuplet 1 of 9 |
| `multiple` | Not known, or more than 9 | Multiple birth, number not known or over nine · Birth order: 1 |

`order` is which baby this was, counted from 1 in the order of birth. It may be absent: "Twin · Birth order: Not recorded".

1. **Absent is not recorded.** It is never read or shown as `single`. Nothing is worked out from two records that look alike.
2. **The number is of every baby of the pregnancy**, those who died included, as FHIR's own definition has it. So a twin whose twin
   died is still "Twin 1 of 2". That is right for telling two records apart, and it can hurt to read: see the open questions.
3. **An order that cannot be true is refused** with a 422: 0, more than there were, or any order beside `single`
   (`birth_order_not_possible`).
4. **Changing or removing it needs a reason** (`multiple_birth_reason_required`), because either can let two babies be merged again.
   Adding it to a record that had none does not. Every write sends the whole record, so a program that does not know this field
   is refused, and does not remove it unnoticed.
5. **It says nothing about the others.** It is not a link to a brother's, a sister's or a mother's record, and names nobody. The
   birth event that would tie them is a design and not built ([MT-2](../maternity/index.md#the-birth-event-mt-2)). Whether twins are
   identical is a relative's history ([relative history](../relative-history/index.md)) and is not here.

## Where it is shown

To staff, with the name: in the patient banner on every page that carries it, in the strip that stays on a small screen, in the
results of a patient search, on the emergency page, in both phone apps' banners, and beside a possible duplicate at registration.
It is chosen from a list at registration and where identity is edited, and only the orders that the kind can have are offered.

**Worklists do not show it**, because they name nobody: each gives a link or an id, and the record behind it has the banner (MB-3). A list that
ever names patients needs the mark with the name.

**The patient's own page does not show it**, until OQ-MB1 is answered. The API's answer to the patient and to somebody acting for
them does carry it, as it carries the rest of the identity record, so this keeps it off the page and not from a program.

**Registration asks (MB-2).** Beside a possible duplicate the page says that this can be one person, or twins or more, and how to mark
them. It does so where the family name and the whole birth date are the same, the postcodes do not differ, the two share no national
number, and at least one of the two is not marked. It assumes no answer: nothing is filled in, and registering anyway still needs a
reason. Two records that both have a mark are not asked about.

## What it does to matching

| Two records say | Registration and merge |
|---|---|
| Different orders | Two babies: not offered as a duplicate, and a merge is refused (`multiple_birth_differs`) |
| Different orders, and one verified national number | One of the two entries is wrong: a person decides, with the reason shown |
| A different number of babies, or `single` against any other | Never linked automatically; a person decides, with the reason shown |
| The same, or nothing on one of them | No effect. Two twins who are both "2 of 2" are not more likely to be one person |

A merge is judged across everything already merged: no record on one side may name another baby than any record on the other, and an
edit cannot bring such a difference into records already merged.

**The cost.** A true duplicate with the order typed wrongly on one record is neither offered nor mergeable until somebody
corrects that record, with a reason. The refusal says that this is why.

## In and out

| | Written | Read |
|---|---|---|
| **FHIR** R4 and R5 | `multipleBirthInteger` for an order, or else `multipleBirthBoolean`. The number of babies is HL7's own extension [`patient-multipleBirthTotal`](http://hl7.org/fhir/StructureDefinition/patient-multipleBirthTotal) on that element | The same. An order with no total is `multiple`. A total of 1, or `false`, is `single` |
| **HL7 v2** | Not sent | PID-25 (birth order), or else PID-24 (yes or no). v2 has no field for the number of babies, so a message gives `multiple` and never `twin` |

**A message never changes what a person recorded.** It fills an empty marker. One that disagrees with the record is refused to a
person, like a different birth date. One that says less ("a multiple birth" for a twin) changes nothing. `N` in PID-24 is not taken
as `single`: many systems may send it for everybody, so it adds nothing where the marker is empty. A birth
order of 1 with no `Y` beside it is not taken either, for the same reason, and a birth order beside `N` contradicts itself and is not
taken, with a warning.

**Adding a birth order from the feed (AD-68).** Check the proposed patient after combining PID-25 with the number of babies
already on record. For a twin with no order, 2 fills the gap and keeps the twin marker. An order of 3 sends the whole
message for review. No part of the update is written to the patient, even if it also carried a valid change.

## Not built, and open

- **The birth event**, which would create the babies' records together and refuse for ever to join them (MT-2, MT-3). Two unnumbered
  babies whose marker nobody filled in can still be merged by an administrator.
- **A question at registration beyond the page.** A program that registers a baby is given the possible duplicates and no question.
- **Wristbands, labels and screening cards.** The English blood spot label carries both numbers; this project prints none.
- **Reviewed words.** The words are machine-written in every language but English, and some languages name the birth ("birth of
  triplets") where English names the child.
- OQ-MB1: does the patient, or somebody acting for them, see it? Some people do not know that they were a twin.
- OQ-MB2: after a twin's death, what does the survivor's banner say?
- OQ-MB3: is a wrong order better refused, as here, or sent to a person?

## Sources, read 2026-12-25

- FHIR R4 [Patient.multipleBirth\[x\]](https://hl7.org/fhir/R4/patient-definitions.html#Patient.multipleBirth_x_): "For disambiguation of
  multiple-birth children, especially relevant where the care provider doesn't meet the patient, such as labs."
- HL7 [patient-multipleBirthTotal](https://hl7.org/fhir/extensions/StructureDefinition-patient-multipleBirthTotal.html) 5.4.1, active: the total
  "includes all live births and all fetal losses"; it is "the 4 in '3 of *4*'".
- HL7 [v2 to FHIR, PID to Patient](https://build.fhir.org/ig/HL7/v2-to-fhir/ConceptMap-segment-pid-to-patient.html): PID-25 to the integer; PID-24 to the
  boolean when PID-25 has no value.
- **Not read:** the NHS Data Dictionary's items for birth order and number of babies: its site refused an automated reader.
