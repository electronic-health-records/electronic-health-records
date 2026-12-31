# European Health Data Space: what the software must do

Regulation (EU) 2025/327, for an "EHR system" and its manufacturer. Read on 2026-12-22 from the Official Journal text
(Publications Office, CELEX 32025R0327) and the Commission's published drafts; it adds to the reading of 2026-12-10 in
[adoption](../adoption/european-health-data-space.md), which holds the Annex II table against this repository.

**A reading by an AI coding assistant, not legal advice; no lawyer or Clinical Safety Officer has reviewed it. No
conformity is claimed. Not for clinical use.** Chapter IV (secondary use) and national law were not read; most of the
exchange format annex and of the testing environment draft was only searched. Three corrigenda (in French, Croatian,
Latvian and Hungarian) were not read.

## In one paragraph

An EHR system must have a European interoperability component, which gives and receives the priority categories in the
European electronic health record exchange format, and a European logging component, which records every access with
the provider, the person, the categories of data, the time and the origin. The manufacturer declares conformity, marks
it CE and registers it. Patients get rights against the Member State's access services: to see their data, add to it,
ask for correction, move it, restrict who sees it, and see who accessed it.

**Who looked, and why.** Article 9(2) requires who accessed, when and which data, kept at least three years. It does
**not** require the purpose ("why"), and nor does Annex II 3.2. Our patient log shows the purpose anyway, which is
more than the text asks.

## Dates (Article 105)

| Date | What applies |
|---|---|
| 2027-03-26 | General application; common specifications and the exchange format due |
| 2029-03-26 | Rights and EHR-system duties for patient summaries, prescriptions and dispensations |
| 2031-03-26 | The same for imaging, test results and discharge reports; and systems made or offered as a service by the user |

## The rights and duties that touch this software

| Article | Requirement, shortened | Here | Task |
|---|---|---|---|
| 3 | The person reads their data at once, free, and downloads it in the exchange format | Own record in part; no download | EHDS-6 |
| 5 | The person adds information, clearly marked, and cannot alter professionals' entries | Amendment requests only | EHDS-7 |
| 6 | Rectification asked for easily, online | Amendment requests; not for a proxy | |
| 7 | Data goes to another provider "without hindrance from the healthcare provider or from the manufacturers" | Not built | IO-4, IO-8 |
| 8 | The person restricts access; the restriction "shall not be visible to healthcare providers" | Staff are told how many entries are withheld (OQ-PI5): **conflicts** for shared access | EHDS-5 |
| 9 | Who accessed, when, which data, for three years, with notifications | Log exists, searches and worklists included since 2026-12-22 (EHDS-1), and every entry names the kind of data accessed since 2026-12-30 (EHDS-4); no notifications | EHDS-1, EHDS-4, EHDS-8 |
| 11(5) | Emergency override logged, and easy for the person to find | Break-glass, review queue, flag in the log | |
| 12 | Professionals sign in with recognised electronic identification | PASETO or Keycloak; no European scheme | EHDS-10 |
| 13 | Each entry names the professional and the provider | Author and time; no provider on the tables checked | NA-12 |
| 14, 15 | Priority categories, exchange format | FHIR facades for a few resources | NA-13, IO-5, IO-11 |
| 25, 36 | Two components meeting the common specifications | One service with both concerns; whether that is independent enough is open | NA-13 |
| 30 to 49 | Documents, declaration, CE mark, registration, complaints, incidents (Art 44(7): three days), source code to authorities on request | None | NA-14, EHDS-12 |

No exemption for free or open-source software was found in the text. Who the manufacturer is for this project is
OQ-NA4, for a lawyer.

## The finding that does not wait for 2029

A clinician who saw a patient in the results of `GET /api/patients`, a FHIR search or `Patient/$match` was **not** in
that patient's access log: the one audit row named no patient (search) or named candidates only in its detail
(`$match`), and the log selects on the patient. Checked in the code and **fixed for those, and for the duplicate
refusal of registration and the lists across patients, on 2026-12-22** (EHDS-1): each patient shown has a row. An
auditor's reading of the trail is still not in the log of the patients it names.

## Implementing acts, as of 2026-12-22

**Adopted** (found through the Publications Office): 2026/771 (Board), 2026/2083 (MyHealth@EU), 2026/2098 (dataset
metadata), 2026/2099 (cross-border identification).

**Draft, not adopted:**

| Draft | Published | Comments close |
|---|---|---|
| Common specifications for the two EHR components | 2026-12-09 | **2027-01-20** |
| European exchange format | 2026-11-23 | 2026-12-21 (closed) |
| Digital testing environment | 2026-11-19 | 2026-12-17 (closed) |

This answers part of NA-13 early: the common specifications can be read now, as a draft that may change.

### What the component draft asks

Requirement ids from the draft of 2026-12-09. "State" is a first look, not an assessment.

| Ids | About | State here |
|---|---|---|
| GEN-010 to GEN-050 | Installation, documentation, safety, no undue burden, replacing the system | As Annex II 1.x, 2.5 and 2.6 in [adoption](../adoption/european-health-data-space.md) |
| IOP-010 to IOP-110 | Producing and receiving the format, download and upload, system and person authorisation; FHIR R4, DICOM for imaging | None, beyond a few FHIR reads |
| IOP-120, IOP-130 | Identity association; who made each entry | In part |
| IOP-140, IOP-150 | Quantum-safe encryption or equivalent; terminology with its version | TLS with a hybrid key exchange in places (SE-12); versions not on every coded element (EHDS-9) |
| LOG-010 | Identification of users, including an electronic identification scheme | No European scheme (EHDS-10) |
| LOG-020 | For each access: organisation name and identifier; the individual and role; priority categories; record and time; originating organisations; protected, in a standard format | Time, subject, role and record; no organisation identifier, category or origin (NA-12) |
| LOG-030 | Supply the person's log to the access service; the display may omit the individual | No interface to such a service |
| LOG-040, LOG-050 | Tools to review; retention and rights by origin and category | Review tools exist; one retention age (EHDS-11) |

## Tasks

In [tasks.md](../../tasks.md) under EHDS, with NA-12 to NA-14 kept as they are. EHDS-1 is done. EHDS-3 has a date:
2027-01-20.

## Sources

- <https://eur-lex.europa.eu/eli/reg/2025/327/oj> (read through <https://publications.europa.eu/resource/celex/32025R0327>)
- The Commission's "Have your say" initiatives 18579, 17512 and 17513 (drafts above)
