# Lessons from FerroHEALTH

Read on 2026-12-22: the organisation at <https://github.com/FerroHEALTH> and shallow clones of FerroSYS, FerroAUDIT,
FerroBRIDGE, FerroTERM, FerroPIX, FerroSMART, FerroEHR, FerroUI and FerroFED. The author's crate list is
[here](../rubentalstra/index.md). Research for tasks FH; the European regulation is on [its own page](../../ehds/index.md).

**Nothing of theirs was built or run, and no code was copied.** Mostly READMEs, licences, changelog entries and parts
of the source were read, not whole code bases. Their conformance badges are their own self-assessment. Test counts
below are a search for test attributes, not runs. Claims about **this** repository were checked only where the table
says so.

## Licence

All read repositories are Business Source License 1.1 (Licensor Cadasto B.V.; Change License Apache-2.0, four years
after each version). Production use is for non-commercial purposes only, and offering it as a service of its own kind
to third parties (recording audit, matching identities, issuing tokens and so on) needs a commercial licence. The
FerroHEALTH site repository is Apache-2.0. **Rule for us: ideas and findings only, never code** (as ER-1 proposes for
GPL projects).

## The projects

| Project | What it is | Evidence seen | Judgement |
|---|---|---|---|
| FerroAUDIT | IHE ATNA and BALP audit library, and the EHDS access record | 0.50.0 (2026-12-16); about 600 tests | The closest to our needs: read before NA-12 |
| FerroBRIDGE | openEHR to FHIR and OMOP, HL7 v2, the European exchange format on draft profiles | 0.0.40; about 6,400 tests; its mapping library passes 32 of 129 by its own page | Watch; pre-1.0 |
| FerroPIX | Master patient index over IHE PIX and PDQ | 0.0.64; about 1,200 tests, six fuzz targets | Compare, below |
| FerroSMART | SMART App Launch authorisation server and resource checks | 0.45.0; its page reports Inferno 79 of 79, OpenID provider 3 of 36 | Input to IO-2 |
| FerroEHR | openEHR data repository with an access log | 6.0.0-rc11 | No new advice over [openEHR](../openehr-rust/index.md) |
| FerroTERM | FHIR terminology server (SNOMED CT, LOINC, ICD) | 0.7.4 | A possible server behind RC-7, licence permitting the deployer's use |
| FerroSYS, FerroUI, FerroFED | Shared server crates, React console kit, openEHR federation | Early versions | Ideas only |

## Patient matching compared

| | Ours ([matcher spec](../../../electronic-health-record-matcher-with-rust/spec/index.md)) | FerroPIX (design notes) |
|---|---|---|
| Score | Weighted mean of field similarities | Fellegi-Sunter log weights, with `u` estimable from the site's records |
| Automatic link | Needs a shared verified identifier | Probabilistic linking off by default; a shared authoritative identifier links unless birth year or sex conflicts |
| Candidates | Identifier, birth date, folded or swapped family name, at most 200 | Birth year and Soundex, postcode and birth date, identifier |
| Review | Refused or held for a person | A queue with link, not-a-match and defer |

Two things worth testing here: a sex conflict on a shared identifier (FH-2) and remembering that two records are
**not** the same person (FH-3). Plan section 4 called our matcher Fellegi-Sunter style; it is a weighted mean, and
the plan is corrected.

## What to take

| # | Idea | Here today | Task |
|---|---|---|---|
| 1 | Every patient whose data a search returns is in that patient's access log | Built 2026-12-22; until then search and `$match` wrote one row that named no patient | EHDS-1 |
| 2 | An unknown setting stops start-up, with the closest name suggested | Built 2026-12-22; until then a misspelt `EHR_INTEGRITY_MAC_KEY` left the audit chain unkeyed, with only a warning; since 2026-12-26 production refuses to start without the key | FH-1, FH-12 |
| 3 | A sex conflict on a shared identifier goes to a person | Not present: sex is a 0.05 term in the score | FH-2 |
| 4 | "Not the same person" is remembered | No mechanism found | FH-3 |
| 5 | A result held back from a patient does not appear in their access log either | Not checked | FH-4 |
| 6 | An unknown record and a restricted one answer alike | Checked 2026-12-26: alike for every role but staff, who are told that the record exists and cannot be viewed for legal reasons (OQ-FH2); a FHIR id told a patient or proxy, fixed | FH-5 |
| 7 | A terminology adapter over the FHIR terminology operations, so the deployer picks the server | A test fixture only | FH-7 |
| 8 | An idle server's processor and database use are budgeted | No such budget found | FH-8 |
| 9 | Sender-constrained tokens decided before SMART launch is built | IO-2 does not mention them | FH-9 |
| 10 | A submitted secret never comes back in a page | Checked 2026-12-26: one did, in the care pathway UI's Share menu; fixed | FH-10 |
| 11 | A released migration can never be edited | No check found | FH-6 |
| 12 | HL7 v2 is decoded by the character set it declares (MSH-18) | Built 2026-12-26, by one rule for the record's feed and patient administration's | FH-11, FH-13 |

Already covered here, so no task: audit failure refuses the request; a skipped gate fails; the database connection
verifies the server's name (ER-2); actions pinned by commit is already CQ-23 and images by digest ER-8; errors not
quoting input is EH-22.

## Not adopted

Vendor usage reporting; their console components; their post-quantum OpenPGP crate (we have our own plan); openEHR as
a second clinical model.
