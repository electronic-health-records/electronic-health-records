# Changelog

## 2027-01-02 — "Record that they were told" waits until the patient is confirmed (AD-20, H-107)

- **Fixed:** on the access page, the button that records that a patient was told what their refusal does not stop was on while who the patient is could not be read, or was withheld and not yet checked. Every other button that changes something was off.
- **Not done or not verified:** not looked at in a browser.

## 2027-01-02 — A refused correction of a suspected diagnosis still says so after the reload (RS-1)

- **Fixed:** when somebody else had changed a suspicion first, the refusal message disappeared as the newer version was read, and the refused correction looked saved. The same for raising one that somebody else had just raised.
- **Not done or not verified:** what had been typed is still lost. Raising is not tested.

## 2027-01-02 — A correction goes against the version its form was filled from (ERV-6, H-108)

- **Fixed:** on fluid balance, nutrition and vaccinations, a correction was sent with the version the list showed at the moment of saving. If the list had been read again meanwhile (adding or lifting a label does that), the old form replaced somebody else's correction without a conflict.
- **Not done or not verified:** the behaviour is tested for fluid balance; for nutrition and vaccinations only the source line is checked. The form still shows the old values until it is opened again.

## 2027-01-02 — The emergency sheet says that a person has died, and the sheets mark entries written unseen (H-046, H-108)

- **Fixed:** the emergency sheet, on screen and printed, said nothing of a reported or registered death, nor that the death could not be checked.
- **Fixed:** the summary and emergency sheets showed entries written by somebody who could not see the record without the warning that the chart gives them.
- **Not done or not verified:** not looked at in a browser or on paper. The statement "no known allergies" on the summary was not changed.

## 2027-01-02 — A fluid amount typed "1,000" is no longer saved as 1 mL (H-111)

- **Fixed:** an amount with a thousands separator was read as a decimal, so a 1,000 mL bag was recorded as 1 mL. The amount is now asked for again.
- **Not done or not verified:** the message says that the amount was not answered, not why. Entries already saved this way were not looked for; a fluid entry of 1 to 3 mL is worth checking.

## 2027-01-02 — On a shared workstation, one person's session stays theirs (H-025)

- **Fixed:** after an idle sign-out, "Sign in" could let whoever was at the keyboard back in with no password, because Keycloak still held its own session. Sign-in now always asks (`prompt=login`).
- **Fixed:** another tab kept showing the chart after sign-out, and after somebody else signed in it saved under their name. Such a tab now goes to the start page, and what was typed in it is dropped.
- **Fixed:** the Back button after sign-out could bring the page back from the browser's cache. It is now loaded again.
- **Changed:** there is no silent single sign-on into this UI: each sign-in asks for the password, also for somebody already signed in to another system of the same provider.
- **Not done or not verified:** the Back-button reload was not seen in a browser. A deployment with another identity provider must check that it honours `prompt=login`. Signing out in one tab while the provider cannot be reached still leaves the provider's session.

## 2027-01-02 — Sending a referral leaves a half-typed note alone

- **Fixed:** a note being typed on one referral was closed and cleared when the reply to "Send referral" arrived, and read as sent beside "Referral sent".
- **Not done or not verified:** a conflict reply still closes an open note, since what it was written on has changed. Tested with a stubbed service.

## 2027-01-02 — The rest of the record locks its forms while a save is out

- **Fixed:** the same fault as below, in fourteen more places, among them fluid balance and conditions in relatives, where a typed entry could be wiped and then recorded twice, and emergency access reviews, where one review's answers could be lost or its refusal shown under another. A new test fails if a saving component gains a button that is not locked and not named as harmless.
- **Not done or not verified:** sending a referral still closes a note being typed on another one. "Enter another patient" on the add page can still remove a section that is saving. Select lists are not covered by the new test.

## 2027-01-02 — A slow save cannot be mistaken for another form's

- **Fixed:** pressing another button while a save was out let its reply act on the wrong form. A new vital sign could be reported as "Correction saved" with the correction never sent; a typed problem correction could be cleared and read as saved; a second assessment form could be discarded; a failed vaccination or nutrition save could be silent. The buttons and the form choice that do this are now off while a save is out.
- **Not done or not verified:** other sections were not checked for the same fault beyond the review that found these. Tested with a stubbed service, not a slow real one.

## 2027-01-02 — A voided allergy statement can be restated, and hidden implants are not read as a matter of role

- **Fixed:** after an allergy was recorded and ended, "no known allergies" no longer stood but only "Withdraw" was offered.
- **Fixed:** on the emergency sheet and the summary, implants that emergency access would show read as "not shown for your role or purpose", with no word that there may be some.
- **Not done or not verified:** tested against stubbed answers, not a running service.

## 2027-01-02 — A merge confirmation belongs to one record, and a saved entry still says so

- **Fixed (H-020)** — After a merge was stopped for refusals of treatment, correcting the id and pressing the confirm button merged the record first typed. The confirmation is now offered only while the field names the record whose refusals were counted, and its tick is cleared when the field changes.
- **Fixed (H-016)** — When an allergy or refusal was saved and the list then could not be read again, the section went, and its "saved" message with it. The list is kept and said to be possibly out of date.
- **Not done or not verified:** other sections that reload through the page (needs, death, photo) were not changed or checked for the same; no clinician has reviewed either.

## Unreleased

- **Fixed (clinical, H-103)** — The time a late entry happened was said in the reading device's time zone, not the site's, so it could show another day beside times on the site clock. Not done: only the allergy list is tested for it; the other lists rely on the type check that the zone is passed.
- **Fixed (clinical, H-115)** — A vital-sign correction cut off by an idle sign-out was put back into the new-entry form, where saving it recorded a new heart rate and left the wrong reading standing. It is now listed instead. Not done: not tried in a real browser with a live sign-in, and other forms that change an entry were not all checked again.
- **Fixed (clinical, H-117)** — "None recorded here" was shown beside "entries are withheld", a past-time list with everything withheld said nothing had been stored, and a patient whose readings or allergies failed to load was told there was nothing to ask about. Not done: not every list was checked; the new sentence is machine-written in 26 languages; not tried against a running service.

- **Fixed (clinical, H-016)** — With a birth date that no age can be counted from (one still to come, or unreadable), the banner said "Age: Birth date not recorded" beside that date. It now says "Age: not available". The service's new refusal of a future birth date has its message in 26 languages, machine-written and unreviewed.

- **Fixed (clinical, H-016)** — The patient's chart showed "Record read at HH:MM" and looked again each minute, but only for the identity, allergies, treatment refusals, needs, death report and referral replies. A line under the time now says that the sections further down are not read again by themselves. What is read, and how often, is unchanged. The new line is machine-written in 26 languages and unreviewed; no clinician has reviewed the English. Tested in the browser with a stubbed API.

- **EAD-34**. The shutdown test waits for the response headers, then sends the stop signal and checks the full response body and exit status. No change to server behaviour. Tested as a Node subprocess with a stand-in handler, without a container.

- **TO-9, H-059**. Check that a nurse can read past 200 tasks while the hidden count remains separate. English browser tests with synthetic responses only. No change to the UI or permissions and no clinical review.

- **Fixed (clinical, H-059)** — A refusal on any page clears the task list. A refresh that loses contact part way through keeps all previous pages with their original time and a warning. Tested with stubbed responses only.

## [0.6.0] - 2026-12-28

**NOT FOR CLINICAL USE.** See the [trainer notes](../operations/release/trainer-notes-0.6.0.md) before teaching with synthetic data. Nobody has validated these workflows with patients.

- **Changed (clinical, H-059)** — The tasks page says how many of a team's tasks are hidden for a patient's refusal, and that those records cannot be viewed for legal reasons. An empty list with hidden tasks no longer says that there are none. Machine-written in every language but English.
- **Changed (clinical, H-044)** — The referral worklist shows a referral marked as seen that is still open.
- **Fixed (clinical, H-059)** — A team's tasks past the first 200 can be read, with "Show more results". After a close the page reads as many pages again. Tested with made-up responses; not tried with 200 real tasks in a browser.

## [0.5.0] - 2026-12-27

**NOT FOR CLINICAL USE.** See the [trainer notes](../operations/release/trainer-notes-0.5.0.md) before teaching with synthetic data. Nobody has validated these workflows with patients.

- **Fixed (clinical, H-108)** — On `/patients/add`, an old identity or access check could open forms for the previous details after an edit. Staff can now check corrected details immediately. A late response cannot open forms, restore a warning or show a link for the previous check. Choosing another patient also discards pending list answers, even on a return to the same record.
- **Limits** — Requests already sent may still complete. Permissions and matching rules are unchanged. Tested with synthetic responses only, without a live record service or clinical validation.

- **Fixed (clinical, H-001)** — Editing either identity or comparing again clears the old score, decision, conflicts and notices. Late answers cannot replace a newer comparison. A missing similarity no longer breaks the table, and a measured zero still reads 0.00.
- **Limits** — Requests already sent may still run. No change to the matcher or automatic linking rules. Tested with synthetic responses only, without a live service or clinical validation.

- **Fixed (clinical, H-002)** — The reason for registering anyway could carry over to a different duplicate review. Editing the registration or checking it again clears the old comparison, chart links and override reason. A late duplicate response cannot restore them.
- **Limits** — An earlier request can still save a record. The page still reports an uncertain save and keeps its retry key. No change to matching or service rules. Tested with synthetic responses only, without a live service or clinical validation.

- **Fixed (clinical, H-002)** — Repeating an incomplete search could say “No patient matches” while waiting for the answer. Editing a search field or starting a fresh search now clears old matches, chart links and notices. Late replies cannot restore them. Asking for the next page still keeps the current matches.
- **Limits** — Requests already sent can still run. No change to matching or access rules. Tested with synthetic responses, without a live record service or clinical validation.

- **Fixed (H-013):** a failed *Show older entries* on *My record* no longer removes the button and leaves the access log looking complete (CQ-44).

- **Fixed (clinical, H-002):** a failed *Show more results* in patient search is said under the button, in the search's own words, and no longer stays after a retry works (CQ-44).

- **Fixed (H-056):** the home page no longer says that no clinical record exists (CQ-79). Machine-written in every language but English.

- **Fixed (clinical, H-043, H-107)** — When a retry confirmed a save but the reader could no longer see the entry, the allergy and referral forms kept the completed draft and its key. The next entry could then be refused. Both forms now clear on confirmation and give the next entry a fresh key. A refusal without confirmation or a lost answer keeps the draft and key.
- **Limits** — No change to permissions or service behaviour. Tested with synthetic responses only, without a live record service or clinical validation.

- **Fixed (clinical, H-076, H-016):** the patient banner heads its refusals line "Refusal of treatment recorded" only when it lists one, and gives a death check that got no answer a row of its own (CQ-43). No clinician has read it; looked at in Chromium only.

- **Added (clinical, H-102):** after 5 seconds with no answer, every page says that the server is slow and that what is missing is not to be taken as not recorded. Machine-written in every language but English. No clinical validation.
- **Fixed (clinical, H-050)** — A corrected result could inherit an open confirmation from the previous version. Changing patient or rechecking access now clears the old list and confirmation. A late reply cannot announce a signature or trigger a read on the new chart.
- **Limits** — A request already sent can still complete at the service. Sign-off rules and permissions are unchanged. Tests used synthetic responses only, with no clinical validation.

- **Fixed (clinical, H-109)** — A new vaccination on the same chart keeps its draft, retry key and uncertain-save warning when access to another list changes. Answers stay with the same schedule and questions. If selected questions are unavailable, staff can wait or deselect them before saving. Changing patient or losing permission to record clears the draft.
- **Limits** — A recheck still closes corrections and error marks. A full page reload loses unsaved work. No change to clinical rules or service permissions. Tests used synthetic data only, with no clinical validation.

- **Added (GN-8, H-001):** the reason "the given names may be one name in different languages", naming them in the reader's language. Machine-written in every language but English and read by no speaker.

- **Fixed (AD-92, H-111)** — A new fluid entry keeps its fields, retry key and previously sent time through an access recheck for the same patient. A patient switch or loss of access clears the draft. Corrections to stored entries are discarded on recheck.
- **Limits** — Reloading the page still loses unsaved work. Tests used synthetic responses only. No clinical review took place.

- **Fixed (clinical, H-110)** — When access to another list changes, a new nutrition assessment on the same chart keeps its values, retry key and any warning that the save outcome is unknown. Switching patient or losing permission to record clears it. A late reply to a discarded form cannot erase a new entry.
- **Limits** — Corrections and error marks still close on recheck. The service’s permissions and assessment rules are unchanged. Tests use synthetic responses only. No clinical validation.

- **Fixed (H-046)** — The chart checks death reports alongside the banner every visible minute and on return to the tab. A new warning hides the old claim that there are no reports. A failed check marks retained rows as stale, and a refusal clears them. A draft stays in place, but staff must review a changed report before acting on it.
- **Limits** — The two reads can still see different points in time. Service permissions and clinical rules are unchanged. Tests used synthetic responses only, with no clinical validation.

- **Added (PC-10, H-106):** a referral whose cancellation nobody has confirmed says that the patient may still be seen and that any appointment stands. One new sentence in 27 languages, machine-written but for English and read by no speaker.
- **Changed (FH-15, H-107):** a search that names exactly a patient who cannot be shown says that a record that matches exists, and no longer that nobody matches. One new sentence in 27 languages, machine-written but for English and read by no speaker.

- **Fixed (H-016)** — A delayed emergency access reply could put a success notice on another patient's chart and start fresh reads there. The form now discards the reply if it has closed or the patient has changed.
- **Scope** — Synthetic tests cover navigation, returning to the same patient, leaving the page and a timely grant. The server's access rules are unchanged. No live grants or clinical validation were involved.

- **Changed (FH-14, H-107):** the access page tells staff who may not see the choices about consent that this part of the record cannot be viewed for legal reasons.

## [0.4.0] - 2026-12-26

Goes with `electronic-health-record` 0.4.0. Not for clinical use. Detail, and what was not done or run, is in the [repository changelog](../CHANGELOG.md).

- **Added (`PD-2`, `PD-3`):** `FROM scratch` OCI container runtime (Debian 13.8, 7 system packages, `/usr/local/bin/node` only, UID `1000:1000`) and `EHR_*_FILE` secret loading in `container-server.mjs`.
- **Changed:** refreshed `pnpm-lock.yaml` (skipping cooldown at the maintainer's request; temporary `minimumReleaseAgeExclude` entries expire `2026-12-27`).

- **Changed (OQ-FH2, H-107):** where a patient's refusal closes a record or a part of it, the screens say that it cannot be viewed for legal reasons, and never that the patient refused or that the role does not allow it. Two new sentences and two changed in 27 languages, machine-written but for English and read by no speaker.

- **Added (UR-6, H-008):** a sign-in that the service refuses for want of a second factor is told to sign out and sign in again, not that the role does not allow it. One new sentence in 27 languages, machine-written but for English and read by no speaker.

- **Added (AD-52, H-020):** after a merge, the page says when the patient or a proxy is linked only to the record that went, with a link to the page where that is put right. One new sentence in 27 languages, machine-written but for English and read by no speaker.

- **Fixed (AD-65, H-016)** The identity editor offers a stored middle name such as Mary Jane as one “Goes by” choice while the field is unchanged.
- **Not verified** The browser test stubs the API. No live service or clinical review. Registration and edited middle names still split at spaces.

- **Added:** a given name, first or middle, narrows the patient search (GN-3, H-002).
- **Added:** separate boxes for the first given name and middle names, and "Goes by" for the one the person uses, said with the name in the banner, its strip, the search results and the emergency page (GN-1, H-016).
- **Fixed:** a first given name of two words typed at registration was stored as two names.
- **Added:** twins, triplets and more: two lists where identity is entered, and "Twin 2 of 2" with the name in the banner, its strip, the search results and the emergency page (MB-1, H-001).
- **Added:** beside a possible duplicate that may as well be a twin, registration asks (MB-2).
- **Added:** a vaccinations section on the patient page and on the page that adds to a record you may not see (RC-5, H-109).
- **Added:** a nutrition assessments section on the same two pages (EM-3, H-110).
- **Added:** a fluid balance section on the same two pages (EM-4, H-111).
- **Changed:** `@lilydesignsystem/svelte-theme-picker` 0.7.0 and `vite` 8.4.5 (Dependabot #13).
- **Changed:** the unit test gate measures coverage wherever it runs. Before, only CI did, and a fall under the floor was found after the push.

## [0.3.0] - 2026-12-23

Goes with `electronic-health-record` 0.3.0. Not for clinical use. Detail, and what was not done or run, is in the [repository changelog](../CHANGELOG.md).

- **Before upgrading:** put this version in place before the service's. With sessions in Redis, the Redis user must be allowed `EVAL`, and old and new replicas must not run side by side (AD-13).
- **Added:** a page to add to a record that you may not see, and a mark on entries written that way (H-107, H-108); Turkish, Thai, Estonian, Finnish and Icelandic, and more regional locales, which nobody has looked at on a screen.
- **Fixed:** a failed background read keeps the allergies and a half-typed form (AD-3); a network fault on "Stay signed in" keeps the page (AD-18); a new vital sign takes the time of saving (AD-19); consent cannot be changed before the patient is shown (AD-20); a page's first requests carry the chosen purpose (AD-17, in part).
- **Not done / not verified:** the container image was not built for this version; translations are machine-written and unreviewed.

## [0.2.1] - 2026-12-20

Synchronized with `electronic-health-record` 0.2.1. Not for clinical use. Detail, and what was not done or run, is in the [repository changelog](../CHANGELOG.md).

- **Changed:** applied the 13 UI npm group updates (including `svelte` 5.61.1, `@sveltejs/kit` 3.5.3, `vite` 8.4.4, `@playwright/test` 1.66.0, `svelte-check` 4.8.1) and documented the intentional `tabindex` on `/privacy` (0 warnings).
- **Not done / not verified:** the UI container image was not rebuilt in this release; translations remain machine-written and unreviewed.

## [0.1.0] - 2026-10-20

Scaffold. See the [repository changelog](../CHANGELOG.md) for what was and was not done.
