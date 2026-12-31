# Names: first, middle, family, and the one a person goes by (GN)

**NOT FOR CLINICAL USE. Asked for by the maintainer on 2026-12-25. No clinician, records officer or person who goes by a middle
name has read it.**

In some regions it is common to have a first given name, one or more middle names and a last, family name, and to go by the
middle name for most purposes. James Robert Smith is Robert to his family, his employer and himself. The record holds all of
his names, says which are middle names, and says which one he goes by.

**Why.** A patient called by a name they do not use may not answer, or a neighbour in the waiting room may. Somebody who says "Robert
Smith" may be told that there is no such patient, and be registered a second time. The record could hold his names, but
not which of them he uses.

## What is recorded

One name, in `names` on the `Patient`:

| Field | What it is | On the screen |
|---|---|---|
| `given`, the first | The first given name. It can be two words, "Mary Ann", and is then one name | First given name |
| `given`, the rest | The middle names, in order. None, one or several | Middle names |
| `family` | The family name, which is last in some places and first in others | Family name |
| `goes_by` | Which of the given names the person uses for most purposes, written as it is in `given` | Goes by |
| `no_middle_name` | Explicitly recorded as `true` when the person has no middle name; absent or `false` means nobody recorded that (GN-4) | No middle name |

1. **There is no field for a middle name beside `given`.** FHIR has none, and HL7 defines a middle name as "all of the given names
   after the first". So nothing already stored had to change, and every program that reads `given` in order still reads the whole name.
2. **Absent is not recorded.** With no `goes_by`, nobody has said. It is never read as "the first", and nothing is worked out from a
   letter, an email address or another record.
3. **It is one of the given names, or it is refused** with a 422 (`goes_by_not_a_given_name`). A nickname (Bob), a name in
   another script or a wholly different name is not covered: see below.
4. **It is not another identity.** The full name stays the heading, and goes on whatever needs the legal name.
5. **A middle name needs a first one, and "no middle name" is recorded explicitly (GN-4).** The page refuses a middle name alone, because it would be stored as the first. An empty "Middle names" box means nobody recorded whether there is one; ticking "No middle name" stores `no_middle_name: true` (omitted when false). Setting both a middle name and `no_middle_name: true` is refused with 422 (`middle_name_and_no_middle_name`). A possible-duplicate comparison shows "No middle name" whenever it is recorded so it is never confused with an unasked blank.
6. **A stored name can contain spaces.** While the middle names box matches the text the editor opened with,
   offer each stored middle name as one choice in "Goes by". This includes changing only the first name and
   restoring the original middle names text. New middle names typed into the box are split at spaces.

## Where it is shown

`SMITH, James Robert`, and under it **Goes by: Robert**: in the patient banner on every page that carries it, in the strip that
stays on a small screen, in the results of a patient search, on the emergency page, in both phone apps' banners, on the
patient's own page, and beside a possible duplicate. Where the name is the first given name the banner adds nothing; the edit form shows it.

At registration and where identity is edited, "Goes by" is a list of the names typed. It is there once there are two to choose from.

## What it does to matching

- **It is no evidence.** Two records that agree on it, or differ, are not more or less likely to be one person. It changes no score.
- **"Robert Smith" and "James Robert Smith" with one birth date go to a person**, as before, with the reason "one record has a given
  name the other lacks". It is never automatic, also where the longer record says that he goes by Robert: a father and a son can
  share those names.
- **Two checks that looked only at the first given name now look at this one too:** names that sound alike, and given and family names the
  wrong way round. Each only sends a pair to a person.
- **Adding to a record that the reader may not see** (`/patients/add`): the patient may give any of their given names, or several in
  their order, with the family name, birth date and number as before (GN-6). It does not depend on `goes_by`: somebody who uses a
  middle name says it, whether or not anybody recorded that they do. A nickname, an initial or a name that is not on record is no match.

## Finding somebody by it (GN-3)

A given name, first or middle, narrows a search by family name, birth date or number.

- **Each word typed is the start of a given name on record**, in any order, whatever the case, accents and hyphens: "rob" finds James Robert, and
  "Maryann" finds Mary Ann. It does not depend on `goes_by`.
- **Alone it is refused** (400), because it would list many people. The page says what else to give, and sends nothing.
- **A record with no given name is still found.** Nobody said that it differs: a baby not yet named, or somebody who could not say. In FHIR it is not
  found, because there a search is for what the record holds.
- **Nobody found is not nobody here.** A nickname finds nothing, so beside "No patient matches" the page says to search again without the given name
  (H-002). Registering still looks for a possible duplicate, whatever was searched for.
- The audit trail says that a given name was used, and not which.

## In and out

| | Written | Read |
|---|---|---|
| **FHIR** R4 and R5 | `given` in order, and beside the one gone by HL7's [name part qualifier](http://hl7.org/fhir/StructureDefinition/iso21090-EN-qualifier) `CL`, "Call me", in `_given` | The same. Two so marked in one name are refused. Other qualifiers are not kept |
| **HL7 v2** | Not sent | PID-5.2 is the first; PID-5.3, "second and further given names", is split at spaces into middle names; PID-5.15, "called by", is the one gone by where it is one of the given names, and otherwise not read, with a warning that does not repeat it |

**A message may fill in and change the name gone by**, as it may the names themselves, and never takes it away while it is still one of the
given names. When a message replaces the given names and the one gone by is not among them, it goes with them; the version before keeps it.

**A message never takes away a given name by leaving it out (GN-5).** For James Robert Smith on record, by the given names sent:

| Sent | What happens |
|---|---|
| James | It is how the name starts, so it says nothing new. Nothing changes |
| James R, James R. or J Robert | A matching initial at the same word position preserves the full names and the name gone by |
| James Robert in one field | The same words in the same order preserve the original grouping and the name gone by |
| James T | The initial differs. This remains a correction |
| Robert, where the record says he goes by Robert | The same: it is the name he uses. The rest of the message is applied |
| Robert, where nobody recorded that | **Nothing is changed, and the message waits for a person.** They can record that he goes by Robert, and the next one is taken |
| Robert James | Every name is there, in another order: corrected, as before |
| Robin | Another name: corrected, as before. The version before keeps the old one |

For updates to an identified record, compare a prefix of the stored given words in order, without regard to case.
A single letter with an optional full stop may stand for the start of the word at that position. This never
identifies a patient or selects a name gone by. If the message explicitly names a new name gone by that cannot
be represented with the stored grouping, the message waits for a person. The read-only GN-7 check lists earlier
shortenings and regroupings that lost the name gone by.

## One name in two languages (GN-8)

**Asked for by the maintainer on 2026-12-26.** A person can be David in English and Dafydd in Welsh. The two did not match, so
the person could be registered twice and a duplicate would not be offered.

1. **It is a reason to ask a person, and never to link.** The pair scores what a nickname scores, and every check before an
   automatic link is made on the names as they are spelled ([matcher](../../electronic-health-record-matcher-with-rust/spec/index.md)).
2. **The person who is asked is told why**, with both languages: "the given names may be one name in different languages
   (English, Welsh)".
3. **The name on record is not changed**, and nothing records that somebody uses the other form. Dafydd is a name of its own.
4. **The list** is in the matcher (`name_forms`), from Wikidata, with the item of each name. **It is not to be called read or
   reviewed** until a speaker of each language has read it.
5. **It does not widen the search.** Candidates are found by family name, birth date and number, as before; a search by given
   name finds the name as it is on record.

## Not built, and open

- **A preferred name that is not a given name**: a nickname, a chosen name, a name in another script. It needs its own rules, on
  safeguarding and on former names too ([protected information](../access-control/protected-information.md)): OQ-GN1.
- **FHIR, HL7 v2, and mobile-app display for `no_middle_name`**: `no_middle_name` is stored in JSON and shown in the web registration, edit, and duplicate-comparison screens; FHIR R4/R5, HL7 v2, and the mobile apps do not carry or display it yet. A FHIR `PUT` keeps the stored value on a name it sends unchanged.
- **A program that does not know the field** and writes a whole record back without it takes it away. The version before keeps it, and nobody is told.
- **The apps for patient administration and care pathways** have names of their own and are not changed.
- **Reviewed words.** The words are machine-written in every language but English. Some languages have an everyday word for this, such as
  the German "Rufname" and the Swedish "tilltalsnamn", and others do not.

## Sources, read 2026-12-25

- FHIR R4 [HumanName.given](https://hl7.org/fhir/R4/datatypes-definitions.html#HumanName.given): also called "first name; middle name"; "Given Names
  appear in the correct order for presenting the name".
- HL7 [name part qualifiers](https://hl7.org/fhir/R4/valueset-name-part-qualifier.html): `CL` says "which of the various name parts is used when
  interacting with the person"; "the English \"middle name\" concept is all of the given names after the first". The extension is a draft in R4.
- HL7 [v2 to FHIR, XPN to HumanName](https://build.fhir.org/ig/HL7/v2-to-fhir/ConceptMap-datatype-xpn-to-humanname.html): XPN.2 to the first `given`, XPN.3 to
  those after it. For XPN.15 it offers two mappings and settles on neither, so the rule above is this project's own.
- W3C [Personal names around the world](https://www.w3.org/International/questions/qa-personal-names): "It may be better to ask separately, when setting up a
  profile for example, how that person would like you to address them."
- GOV.UK Design System, [names](https://design-system.service.gov.uk/patterns/names/): "Make sure middle names are optional, as not everyone has them."
- **Not read:** the NHS service manual's page on names (not found at its address) and the US list of required data, which names a middle name and a name to
  use (its site refused an automated reader).
