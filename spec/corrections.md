# Corrections asked for by the audit of 2026-12-22

How the software must behave where the audit of 2026-12-22 (in git history: `git show 48771c510:docs/audits/2026-12-22.md`) found that it did not. **Built by 2026-12-23**, except the rules for
AD-1, AD-24, AD-25, AD-29 and AD-35, which wait for a person's decision, and AD-17 and AD-43, which are built in part. What each fix
left undone is in its task. The page that owns a behaviour has the detail; the ten general rules stay here.

No clinician has reviewed these rules. A rule that waits for a decision names its question in
[16](16-open-questions.md).

## Rules that hold everywhere

Most of the findings are one of these ten, missed in different places. Each applies to the record, to every module and to
the checks in CI.

| Rule | Found missing in |
| --- | --- |
| **COR-1.** A failed read is shown as a failure, never as zero, none, healthy or a shorter list. | AD-14, AD-23, AD-34 |
| **COR-2.** A background read that fails keeps the last good answer, says it may be old, and never closes an open form. A confirmed 401 or 403 clears the screen. | AD-3, AD-18 |
| **COR-3.** What is hidden from a person is counted for them, where the count itself is allowed to be seen. | AD-24 |
| **COR-4.** A missing, repeated, blank or future input is unknown. It never counts as normal, met, clear or complete. | AD-4, AD-5, AD-25, AD-26, AD-27, AD-28 |
| **COR-5.** A merge moves or keeps everything attached to both records, and every step offered on the surviving record works and is logged there. | AD-6, AD-21, AD-30 |
| **COR-6.** Every read that returns a record's content decides permission and masking for that record. A new route without the decision fails a test. | AD-7, AD-36 |
| **COR-7.** Nobody grants themselves access. | AD-2 |
| **COR-8.** A change reads what it changes inside its own transaction, under a lock or against a version. | AD-8, AD-11, AD-13, AD-32, AD-37, AD-38 |
| **COR-9.** A failure that may pass is tried again; one that cannot pass goes to a person. A listener or a key refresh never needs a restart to recover. | AD-14, AD-16, AD-31, AD-33 |
| **COR-10.** A guard that cannot do its check fails. A configuration that cannot be read changes nothing. A test that exists is run. | AD-12, AD-35, AD-40, AD-41, AD-42 |

## The record

| Rule | Task |
| --- | --- |
| The HL7 feed matches and corrects on patient-level identifier types only. A visit or account number never finds, changes or adds to a patient. | AD-1 (OQ-AD1) |
| A name of type maiden or alias never replaces the name shown; an empty repetition is skipped, not the end of the list. | AD-44 |
| An active care relationship whose subject is its author is refused, on create and update, for every kind. | AD-2 |
| A message the database can never accept is kept for a person and answered as refused, not as temporary. | AD-14 |
| An audit checkpoint is looked for in the archive before it is called missing. | AD-15 |
| PASETO keys load without a restart after a failed start, and a removed key stops working within a stated time. | AD-16 |
| The first request of a page carries the purpose the person chose. | AD-17 (OQ-AD2) |
| An identifier in a request is stored as parsed, not as typed. | AD-22 |
| A final result is changed only by an amendment, a correction or a withdrawal. | AD-44 |
| A date without a time is compared with the site's day. | AD-44 |

## The clinician UI

| Rule | Task |
| --- | --- |
| A new vital sign is measured "now" unless the user types a time. | AD-19 |
| No form that changes access is usable before the patient's identity is on screen, and each action asks for its own reason. | AD-20 |
| Requests that wait for one token refresh all get the new token, across processes too; a session that has ended is never saved again. | AD-13 |

## Decision support and the rule modules

| Rule | Task |
| --- | --- |
| The newest reading of a sign is used, with or without components. | AD-4 |
| A recorded SpO2 scale and a pregnancy are fetched whatever their age. If they may be missing, there is no total. | AD-5 |
| SOFA without urine output gives a renal floor. | AD-25 (OQ-AD4) |
| A result with no ordinary range is Unknown unless it crosses a critical limit. | AD-26 |

## Patient administration

| Rule | Task |
| --- | --- |
| A slot covered by an active absence is never free: not after a cancellation, not when created, not to a standby offer. | AD-8 |
| Leaving a group session works however full it is. | AD-9 |
| A series keeps its local time across clock changes, and its weeks are counted by days, not by calendar numbers. | AD-10 |
| A patient has at most one open admission. | AD-11 |
| A cancellation on the patient's side passes the urgent-pathway hold, whoever sends it. | AD-29 (OQ-AD5) |

## Care pathway and billing

| Rule | Task |
| --- | --- |
| A pathway with open enrolments cannot be deleted, and a merge moves them. | AD-6 |
| An export needs the same permission whichever interface asks, and belongs to the person who asked. | AD-7 |
| A suppressed figure cannot be worked out from the fields beside it. | AD-36 |
| Erasure reaches deleted rows, merged rows and stored exports, and reports a failure as one. | AD-38 |
| A claim line belongs to the claim's patient. | AD-39 |

## Coverage

The target is 99 percent of lines in every project, or a written reason beside each file that stays under it (AD-43). A figure states what
it leaves out. The service is measured with its database tests. Mutation runs show whether the covered lines are checked.
