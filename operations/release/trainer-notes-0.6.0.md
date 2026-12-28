# Version 0.6.0 for people who teach the record

**Not for clinical use.** Teach with invented identities only. These notes were written from the changelog entries and the tests; **no screen was opened** to write them, which the [checklist](checklist.md) asks for. Open each changed screen before teaching from this page.

## Lessons to change

| Role | What changed | Where | What they did before | What they do now | Lesson or page to change |
|---|---|---|---|---|---|
| Clinician | A referral marked as seen and still open comes back; more phrases for "no allergies" are refused; two draft pathways have a version 2 | Referral worklist, allergies, suspicions | Could believe a referral marked as seen was finished | Act on a `still-open` referral. Record "no known allergies" as such, never as an allergy. Check which pathway version a suspicion is on | Referrals, allergies, suspected conditions |
| Nurse | As for the clinician, for allergies and team tasks | Allergies, tasks | Saw at most the first 200 tasks | Use **Show more results** | Tasks, allergies |
| Pharmacist | More phrases for "no allergies" are refused | Allergies | Could enter one as an allergy | Use the record of no known allergies | Allergies |
| Allied health professional | Team tasks past 200, and a count of hidden ones | Tasks | As the nurse | As the nurse | Tasks |
| Receptionist | A visit or account number in a feed no longer finds a patient | Identity, the feed | A message could attach to the wrong patient | Expect some messages to wait for a person | Feed review |
| Clinical administrator | The same, and undoing a merge gives a carried suspicion back | Feed review, merge and unmerge | Withdrew the copy by hand | Check both charts after undoing a merge | Merging |
| Vaccinator | Nothing changed. | | | | |
| On-duty clinician | Nothing changed. | | | | |
| Auditor | A rewritten audit digest is now reported as broken | Audit verify | It verified | Treat a broken row as an incident | Audit tools |
| Safety officers | Hazards H-005, H-009, H-018, H-021, H-044, H-053, H-054, H-059 and H-060 are touched | Hazard log | | Review them | Incident exercises |
| Patient and proxy | Nothing changed. | | | | |

## Looks the same and behaves differently

A referral's due date for a suspicion may now be earlier, and may show as overdue. A refusal message no longer quotes what was typed: it names the field. A number sent by a feed with a type other than a record number no longer matches one stored before this version.

## Known defects, and what to do instead

Numbers stored before this version kept no type, so a visit number among them cannot be told apart and can still be matched: check identity by name and birth date. Nobody is named to handle tasks hidden for a patient's refusal. There has been no clinical sign-off.

## Words that changed on the screen, in each language

The tasks page (hidden tasks, **Show more results**) and the referral worklist's `still-open` reason. Translations outside English are machine-written and no speaker has read them.
