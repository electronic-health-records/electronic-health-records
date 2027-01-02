# Changelog

Each entry says what was not done or not verified.

## 2027-01-02 - A drug code under the reaction is compared, and two false reasons are gone

- **Fixed (clinical, H-005):** an order with the code recorded under an allergy's `reaction.substance` gave no card.
- **Fixed (clinical, H-007):** one reading sent twice with different words for its unit or code was "two different readings", and the set had no total.
- **Fixed (clinical, H-009):** a "not pregnant" over 12 hours old was reported as "not recorded".
- **Not done / not verified:** no real CDS Hooks client was tried, and no clinician has reviewed the wording.

## 2027-01-02 - A blood pressure with no systolic is not passed over, and the score shows its limits

- **Fixed (clinical, H-014):** a newer blood pressure panel without a systolic reading was ignored and an older systolic scored.
- **Fixed (clinical, H-015):** the NEWS2 calculator showed a score without its limits or source.
- **Not done / not verified:** no real CDS Hooks client was tried, and no clinician has reviewed either.

## 2027-01-02 - A recorded SpO2 scale that cannot be read is no longer called unrecorded

- **Fixed (clinical):** two scales recorded at once, or a code that is not 1 or 2, left the saturation unscored with the note "which SpO2 scale applies is not recorded", as if nobody had decided. The note now says that what is recorded cannot be read.
- **Not done / not verified:** no real CDS Hooks client was tried, and no clinician has reviewed the wording.

## 2027-01-02 - A pregnancy record that cannot be read no longer gives a normal score

- **Fixed (clinical, H-009):** a pregnancy recorded with only a date or a period, in words, or twice at once with two answers, was taken for "not recorded". A normal set then gave "NEWS2 is 0: low clinical risk" for a person recorded as pregnant. Such a record now gives no total, only the risk it cannot be below, and the card says that a pregnancy record cannot be read.
- **Trade-off:** an unreadable "not pregnant" also withholds the total.
- **Not done / not verified:** no real CDS Hooks client was tried, and no clinician has reviewed the wording or the trade-off. H-009 stays open.

## 2026-12-25 - An allergy or order coded "unknown" is not taken for a substance (EN-5)

- **Fixed (clinical, H-005):** HL7 has codes that say there is no value, such as `UNK`. The allergy check took them for substances. An allergy with only such a code was not compared with anything, and no card said so; with the same code on the order, a critical card warned of an allergy to what was ordered. Both are now reported as having no code.
- **Fixed (clinical, H-005):** a code of only spaces, on an order or an allergy, also gave no card. It is now reported in the same way.
- **Added:** `Coding::is_comparable` in the engine.
- **Not done / not verified:** a local code that means unknown is still taken for a substance, because nothing says which those are. No real CDS Hooks client was tried, and no clinician has reviewed this. H-005 stays open.

## 2026-12-23 - An allergy entered in error does not count as an allergy status (AD-28)

- **Fixed (clinical, H-005):** when every entry on the allergy list was entered in error (on the wrong patient, say), signing an order gave no card. It now gives the warning that no allergy status is recorded, and says that the only entries were mistakes.
- **Changed:** a test that expected no card for such a list now expects the warning. A refuted, resolved or inactive entry still counts: somebody asked.
- **Not done / not verified:** no real CDS Hooks client was tried, and no clinician has reviewed this. H-005 stays open.

## 2026-12-23 - A scale or pregnancy recorded long ago is still found (AD-5)

- **Fixed (clinical):** one search asked for the newest 100 observations of every kind, so after two or three days of vital
  signs a scale 2 chosen at admission was no longer in it. A saturation of 97% on oxygen then scored 0 instead of 3, with a
  total, and a pregnant patient was scored. The scale and pregnancy now have a search of their own, `standing`.
- **Fixed (clinical):** when only part of that list is supplied and the scale or pregnancy is not in it, there is no total.
  The card says why and still gives the risk that the score cannot be below.
- **Breaking:** a client must send `prefetch.standing`; without it the answer is 412. A client that reads the discovery
  document each time needs no change; one that kept the old queries does.
- **Changed:** a patient with a scale or pregnancy on record but no vital sign gets no card, where one said "0 of 7".
- **Not done / not verified:** whether unrecorded pregnancy should stop the score is still open (OQ-6). A server that cuts the
  list without a next link cannot be noticed. No real CDS Hooks client was tried. H-008 and H-009 are updated, their
  status is unchanged, and no clinician has reviewed this.

## 2026-12-23 - The newest oxygen saturation is scored, also when it has components (AD-4)

- **Fixed (clinical):** an observation with components was skipped, with nothing said, when the reading was its own value. A
  saturation of 86% that also gave the flow of oxygen lost its place to a 97% from 40 minutes before, so the score was too
  low. It is now used. When an observation's own value and its component differ, neither is.
- **Not done:** the flow and concentration of oxygen are not read, so "air or oxygen" still needs its own observation. A
  reading under a code the service does not know is still skipped, and the card does not say so. H-007 is updated;
  its status is unchanged and no clinician has reviewed this.
- **Not verified:** the shape is that of the US Core profile 9.0.0, tried with made-up data, not a real record's.

## 2026-12-20 - NEWS2 is a crate of its own, and the repository runs these gates

- **Added:** `clinical-decision-support-news2-with-rust`, split from the engine. It depends on serde alone; the engine re-exports
  it, so the service, its API and the UI are unchanged. The same tests pass, and one more holds the JSON names.
- **Added:** the repository's workflow, hooks, Dependabot, minimum-Rust check and `cargo deny` cover this module (SF-4).
- **Fixed:** `scripts/check-hazard-log.py --base`, run from this directory, compared this log with the record's own. It
  now reads this module's, and the sign-off job runs it.
- **Not done / not verified:** GitHub has not run the new jobs. NEWS2 is not published: its terms are open (OQ-3). Clinical: no
  band, risk or message changed; hazards H-001, H-004, H-009 and H-010 name their tests at the new path.

## 2026-12-20 - axa, Lily, the site's Clinical Safety Officer, and a new home

- **Changed:** the service uses axa for middleware, problems, versions, health, logs and shutdown; the UI uses the Lily
  Design System's controls and its light and dark themes. Refusals for a wrong method, a timeout or a cross-site write are
  now problem documents too.
- **Added:** `CDS_CLINICAL_SAFETY_OFFICER`, `GET /api/site`, and the officer, or their absence, on the knowledge page.
- **Moved:** the whole project is now `modules/clinical-decision-support` in the electronic-health-records repository.
- **Not done / not verified:** the repository's own CI, hooks and Dependabot do not cover this module (SF-4). No theme
  picker and no other Lily theme. Naming an officer signs nothing off. No person has tried the new controls with assistive
  technology. Clinical: H-013 added, proposed and unreviewed; H-012 updated.

## 2026-12-20 - Scaffold

- **Added:** the engine (NEWS2, exact-code allergy check, rules as data in three-valued logic); the service (CDS Hooks
  2.0 discovery, two hooks, feedback, native API); the UI (knowledge page, NEWS2 calculator); specification, plan, tasks,
  hazard log, gates and a CI workflow. Structure and working rules follow electronic-health-records.
- **Not done / not verified:** no clinical review of anything. No authentication, TLS, audit, database, container image,
  translation, mobile app or release. No test against a real CDS Hooks client or the CDS Hooks sandbox. The CI workflow
  has not run, because the repository is on no forge. Clinical: hazards H-001 to H-012 are proposed and unreviewed.
