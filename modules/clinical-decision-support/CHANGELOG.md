# Changelog

Each entry says what was not done or not verified.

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
