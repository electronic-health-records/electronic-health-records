# Intended use and clinical scope (DRAFT for the manufacturer)

**Not signed, and nobody stands behind it.** An AI coding assistant wrote this on 2026-12-27 from
[the purpose](../../spec/01-purpose-and-vision.md), [the scope](../../spec/02-scope.md) and
[the users](../../spec/03-stakeholders-and-users.md). No manufacturer exists (OQ-UR1), and no clinician or regulatory adviser
has read it. It is not a claim that the software is, or is not, a medical device.

## Today

**The software is not for use in the care of anyone.** It is a pre-release scaffold, for development, evaluation,
demonstration and testing with made-up patients. Real patient data must not be entered.

## Proposed for a first release

Everything below is a proposal for whoever signs (OQ-UR2). It says what a release might be for, not what has been shown to
work.

**What it is.** An electronic health record: it keeps what clinicians record about a patient, shows it to those entitled to
see it, and keeps a log of who did.

**What it is for.** To identify a patient, and to record and show their allergies, problems, vital signs, results, referrals,
needs, refusals of treatment and related entries, so that a clinician can read them when deciding. The clinician decides.

**Who uses it.** Clinicians, nurses and allied health professionals, pharmacists, registration staff, clinical safety and
privacy officers, and patients and their proxies for their own record. Each with an account and a role at one organisation.

**Where.** Ambulatory care first: outpatient and general practice settings. Inpatient care later, and not by implication.

**Which patients.** **Not decided, and nothing in the project decides it.** No function has been validated for any age or
group. Two functions rest on published content for particular people: a childhood vaccination schedule (United Kingdom), and
malnutrition criteria written for adults. Whoever signs must say whether children, newborns and pregnancy are in.

## What it must not be used for

| Use | Why not | Hazards |
|---|---|---|
| The care of real patients, today | Unvalidated, with no officer, safety case or backups shown to work at a site | H-056 |
| Taking an empty or unread list as "none" | An entry may never have been recorded, or may not have loaded or be shown to this reader | H-076 |
| The only source for medicines | It holds no medicines list and prescribes nothing | |
| Ordering tests or treatment | It takes no orders | |
| Monitoring or alarms | Nothing in it watches a patient in real time, and no device feeds it | |
| Deciding a diagnosis, a dose or a priority | Marks such as high or low, and schedules that fall due, are prompts to look, not advice | |
| Emergency department triage, or intensive care charting | Not built into the record; the separate modules are not part of it | |
| The only record during an outage | A site needs its own downtime procedure; a copy goes out of date | |

This list is what the author could see. It is not a study of foreseeable misuse with users (AS-16).

## What the signer decides

1. The care settings, users and patient groups that are in, and those that are excluded by name.
2. For each function, whether it is in the release, and whether it is a medical device
   ([the features to ask about](../../spec/adoption/uk-roadmap.md) and [the feature-by-feature worksheet](medical-device-assessment.md)).
3. Whether the list of excluded uses is complete, and how a site and its users are told of it.
4. When this statement is reviewed again: at least with each release that changes what a clinician sees or does.
