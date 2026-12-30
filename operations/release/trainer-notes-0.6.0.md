# Version 0.6.0 for people who teach the record

**Not for clinical use. Use invented identities only.** First show how to recognise a partial task list and how to tell
a referral marked as seen from one that has ended.
The teaching host and trainer have yet to be identified (AD-95).

## Two exercises to demonstrate

### Team tasks

1. Open **Team tasks**. The default team is clinician. In the nurse example the list is refused.
   Choose **nurse** under **Team**. Choosing a team only works for someone who holds that role.
2. With 201 visible tasks and three hidden, the first page shows **200 open** and a separate message
   beginning **Open tasks not listed here: 3**. Ask which tasks are missing from the page.
3. Select **Show more results**. The first task remains, task 201 appears and the count changes to
   **201 open**. The three hidden tasks stay hidden. The number hidden applies to the whole team.
4. Now show a list with only hidden tasks. The count still appears. A blank list of visible tasks
   does not establish that the team has no work.

### Referral replies

Open **Referral replies** as the sender. Contrast a new reply with **Seen, but the referral is still open**.
A previously acknowledged referral can return after the waiting period for its priority. The returned item
has no **Mark as seen** button. Use **Open the patient** to review the current state and outstanding work.
If the page lists a priority with no waiting period, a quiet referral of that priority will not return for this reason.

## Lessons to change

Use the [role matrix](../../spec/training/role-to-task.md) and [service permissions](../../electronic-health-record-service-with-rust/who-may-read.md).
A role alone does not guarantee access to a particular chart.

| Role | What learners could miss in the old lesson | Exercise or page to update |
|---|---|---|
| Clinician | Later tasks, a referral returning after acknowledgement and more rejected descriptions of “no allergies” | Both exercises above. In Allergies, demonstrate **Record: no known allergies** separately from entering an allergy. In Suspicions, check the draft pathway version. |
| Nurse | The same task, referral and allergy changes | Both exercises and the separate allergy statement. |
| Pharmacist | Tasks beyond the first page and hidden tasks | Team tasks. Pharmacists can read allergies when authorised. Only a clinician or nurse can record the statement. |
| Allied health professional | An acknowledged referral can return to its sender | Both exercises. |
| Receptionist | Later tasks, hidden tasks and changes to feed matching. | Team tasks and identity checks. Only clinical administrators can review **Refused messages**. |
| Clinical administrator | Older identifier matches may differ. Undoing a merge restores a carried suspicion to its original record. | Team tasks, **Refused messages** and undoing a merge. Include a check of both records by someone with the appropriate clinical access. |
| Vaccinator | Nothing changed for this role. | Keep the existing lesson. |
| On-duty clinician | The first page can omit tasks. | Team tasks for the on-duty clinician role. |
| Auditor | An audit digest rewritten with different letter case could pass verification. | In the audit API exercise, distinguish a broken row (`409`, `first_broken_id`) from an incomplete check (`424`, `key-not-held`). |
| Safety officers | The previous exercises omit the new failure cases. | Review H-005, H-009, H-018, H-021, H-044, H-053, H-054, H-059 and H-060 in the [hazard log](../../governance/clinical-safety/hazard-log.csv). |
| Patient and proxy | Nothing changed in their exercises. | Keep the existing lesson. |

## Looks the same and behaves differently

- A suspicion target measured from referral now uses the first referral. Some due dates appear earlier.
  A result marked as entered in error cannot be selected as new grounds for a suspicion.
  Two draft pathways now have a version 2. Neither has clinical approval.
- Each referral step limits notes to 2,000 characters. A refusal message can name the field without repeating the entry.
- The feed ignores visit and account numbers as patient identifiers. A locally typed patient number may no longer match
  its old entry. The [upgrade notes](../../electronic-health-record-service-with-rust/CHANGELOG.md) explain sender configuration.

## Known defects, and what to do instead

Older numbers lack their original type. Use the identity review process for uncertain matches.
No one has been assigned to handle tasks hidden by a patient's refusal. Raise that gap with the teaching site
before practising the task exercise. There has been no clinical sign-off.

## Words that changed on the screen, in each language

The examples above use English. For another locale, check the task notice, paging button and referral reason
against the site's screen. The corresponding text keys are `tkHidden`, `searchMore` and `wlWhy["still-open"]`.
Translations are machine-written and unreviewed.

## What was checked

On 29 December 2026, [browser tests](../../electronic-health-record-ui-with-svelte/tests/e2e/patients.spec.ts)
opened the English task and referral lists, allergy and suspicion forms, feed page and merge controls
in light and dark Chromium with synthetic responses. The service's role table and PostgreSQL task and
referral tests were checked separately. These checks did not use a live feed, a released image, a teaching
deployment or real records. A trainer still needs to walk through the [release checklist](checklist.md#notes-for-trainers).
