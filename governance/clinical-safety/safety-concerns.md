# Safety concerns: how to report one, and what happens to it (DRAFT)

**NOT FOR CLINICAL USE. Nobody is on call.** Written by an AI coding assistant on 2026-12-27 for task UR-3. No Clinical
Safety Officer has read it, and no report has yet gone through it, as an exercise or for real.

A **safety concern** is anything about this software that did, or could, lead to a patient being harmed: the wrong
patient's record, a result not shown or shown wrongly, a warning that did not come, a record changed or lost, words that
were read the wrong way. You do not need to know that it is a fault, or that anybody was hurt. A way for somebody to
see or change what they should not is also a vulnerability: the [security policy](../../SECURITY.md) applies too.

## If somebody may be harmed now

This route will not help in time. Nobody watches it out of hours, and it may be days before anybody reads a report. Do
what your organisation's incident procedure says, check the source record, and stop relying on the software. A report
here does not discharge any duty you have to report an incident to your organisation, a regulator or anyone else.

## How to report

Report **privately**, by either channel in [the security policy, section 1](../../SECURITY.md#1-reporting-a-vulnerability),
with a subject starting `SAFETY:`. Say:

- what happened, or what could happen, and on which screen or in which message;
- what you expected;
- the version, tag or commit;
- your role (for example nurse, developer, tester), and whether anybody was harmed, nearly harmed, or neither.

**Send no patient data.** No name, date of birth, address, health number or record number of any person, and no
screenshot, export or log that holds one. Describe the case with made-up details. If you cannot describe it without
them, say only that, and we will ask. If you find real patient data in this software, stop and say so: it must not be
there.

## What happens to a report, and who decides

| Step | Who | What |
|---|---|---|
| Acknowledge | the maintainer | A reply that it arrived. Proposed target: 5 business days |
| Record | the maintainer | A row in [the log](safety-concerns.csv), in their own words, with status `received` |
| Assess | the maintainer | Weigh it against [the hazard log](hazard-log.csv): which hazards it bears on, or why none, and whether a control failed. Status `triaged`. Proposed target: 15 business days |
| Act | the maintainer | Where a control is missing or failed: a new or changed hazard in the same change as the fix, or a plain warning in the changelog until there is a fix |
| Judge the risk | the Clinical Safety Officer | Whether what is left is acceptable, and whether a hazard is accepted or closed. **Nobody is named**, so no hazard can be |
| Close | a named person | `closed`, with the date, what was done or why nothing was, and who decided. Tell the reporter |

The targets are those of the security policy, proposed here and agreed by nobody. There is one maintainer. A target that
will be missed is said to the reporter, with a new date.

There is no safety case report for this software, so a concern is weighed against the hazard log alone (DCB0129 7.2.2).
A site that puts the software into service has its own duties under DCB0160, its own incident log and its own officer:
this log does not stand for any of them.

## The log

[`safety-concerns.csv`](safety-concerns.csv) is in a public repository. **It is empty: no concern has been recorded.**
That is not evidence that there is nothing to report.

| Column | Holds |
|---|---|
| `id` | `SC-1`, `SC-2`, and so on, in order |
| `received` | The date it arrived, `2026-01-31` |
| `reporter_role` | A role, never a name, a site or an address |
| `summary` | What happened or could, in the recorder's words, with no patient data |
| `harm` | `none`, `near-miss`, `harm` or `unknown` |
| `hazards` | The hazard ids it bears on, with spaces between, or `none` |
| `assessment` | What was found, and why those hazards or none |
| `action` | What was done, or why nothing was |
| `status` | `received`, `triaged` or `closed` |
| `decided_by` | The person who assessed or closed it |
| `closed_on` | The date, when closed |

`scripts/check-safety-log.py` runs in the documentation job and fails on a row with a part missing for its status, a
hazard id that is not in the hazard log, a gap in the numbering, or something shaped like an email address or a health
number. In the sign-off job it also fails a change that removes a row. It **cannot** know a person's name when it sees
one, or whether what is written is true, and it does not prove that a person, not a program, closed a concern. Do not
close one on anybody's behalf.
