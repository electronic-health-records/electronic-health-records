# Downtime snapshot (CA-7)

A design, written 2026-12-14, for the read-only copy of the record that staff use when the service is down. **Nothing here
is built.** No clinician, information governance lead or security lead has reviewed it. Each decision it needs is an open
question below, with a recommendation; the code waits for the answers.

Why: the draft [downtime procedure](../../operations/downtime/README.md) and hazard H-102 name the lack of a snapshot as
the largest gap. During an outage staff today have nothing from the record. SAFER Contingency Planning 1.3 asks for
paper or other means to replace key functions during downtime, and is "not met"
([SAFER guides](../clinical-safety/safer-guides.md)). [plan.md](../../plan.md) §6.5 asks for a per-location encrypted
export, refreshed on a schedule; this page turns that into rules.

## What it holds

For each patient in scope (OQ-DS2), at the time it was made:

| Section | From | Rule |
| --- | --- | --- |
| Identity | the patient record | Name, date of birth, identifiers, and the temporary-identity alert when it is set (TT-1). A record merged away is not listed; its survivor is |
| Allergies | the allergy list | Active and "no known allergies", each with its status; a late entry shows both times (CA-9) |
| Refusals of treatment | the refusal list | Everything the emergency sheet shows, in the same order; entered-in-error left out |
| Needs | the adjustment list | Active needs |
| Implants | the implant list | In place, with the MRI status (OM-8) |
| A report of death | the death record | When one stands, at the top |

Medicines and the administration record (plan §6.5) are **not built**; when they are, they join this table, and the
snapshot says until then that it holds no medicines, never an empty list.

Rules that carry over from the record:

1. **Absent is not none.** A section that could not be read when the snapshot was made says so in words, at the top of
   that patient's page, and never shows as empty. A section with nothing recorded says "none recorded", never "none".
2. **Its age is on every page**, in large type: when it was made, on the site's clock with UTC beside it, and the words
   "This is a copy. Anything recorded after this time is not here." (the task's acceptance).
3. **It is read-only.** Nothing in it writes to the record. Back-entry after the outage follows the procedure.
4. **Labels are kept.** An entry hidden by a security label (EH-8) is left out, and the page says that some entries are
   withheld, as the live screens do. Break-the-glass is not possible in a file.
5. **Wording is the record's.** The snapshot uses the same strings as the screens, in the site's locale and English,
   machine-written where the screens are.

## How it is made and kept

- **A command, not a route.** `electronic-patient-record snapshot --scope <scope> --out <file>` reads the database
  directly, so it can run from a scheduler on the same host or a replica. No API route exports the whole record.
- **One file per scope**, self-contained HTML with print styles and no script, so that any browser opens it with the
  service, the network and the identity provider all down; and the same content as JSON for a later offline app
  (OQ-MP4).
- **Encrypted at rest** (OQ-DS1): written encrypted to the public keys of the downtime machines, with a maintained tool
  in a standard format, never a scheme of our own ([post-quantum rules](../post-quantum-cryptography/index.md) 1, 6, 7).
  The file says which algorithm and key it was made for. A plain file is never written to disk, even briefly.
- **On a schedule** (OQ-DS3), with the previous file kept until the new one is complete, so that an outage during a run
  leaves the last good copy.
- **Audited.** Each run writes one audit event: a bulk read, with the scope, the count of patients and the purpose
  `downtime`. Opening the file cannot be audited, because nothing runs; that is a known limit (below).
- **Monitored.** A metric for the age of the last good snapshot, and an alert when it is older than twice the interval,
  with a runbook section ([runbook](../../operations/monitoring/runbook.md)).

## Hazards and limits

- **A stale or partial copy read as current or complete.** The age banner, the "could not be read" rule and the alert
  are the controls. Proposed hazard H-104 (open).
- **The file is a bulk copy of patient data.** It is the most valuable thing to steal. Encryption, key custody on named
  machines, deletion of old copies and the deployer's physical controls are the controls; a data protection impact
  assessment is the deployer's (OQ-DS1). Not a clinical hazard, a security one; it goes in the threat model.
- **Opening it is not audited.** The deployer controls who can sit at a downtime machine.
- **Paper.** A printed snapshot is outside every control here; the procedure says to collect and shred it after the
  outage.

## Tests it needs (when built)

- A run against a seeded database writes a file that opens with no network, holds every section, and shows its age.
- A section that fails to read is said, not empty; a labelled entry is withheld and counted.
- A run that fails halfway leaves the previous file in place.
- No plain copy is written to disk (the test watches the output directory).
- The audit event is written with the count and no names.
- An accessibility check (axe) of the HTML, and a print check.

## Open questions

| Id | Question | Recommendation | Who |
| --- | --- | --- | --- |
| OQ-DS1 | How is the file encrypted, and who holds the keys? | A maintained tool with a published format (for example age, or OpenPGP via a maintained library), to one key per downtime machine, the keys listed in configuration; a lost machine's key is removed and the next run leaves it out. Checked against the post-quantum rules before choosing | security lead, information governance lead |
| OQ-DS2 | Which patients are in it, and what is a "location"? The record has no encounters or wards yet | Until encounters exist (M7): every patient with an active treating relationship to a care team, one file per team; later, per ward from current admissions | maintainer, clinical safety officer |
| OQ-DS3 | How often is it made, and how many old copies are kept? | Every 60 minutes, one previous copy kept; the alert at 2 hours. A setting, because a site's outage plan decides | clinical safety officer, operations lead |
| OQ-DS4 | Where do downtime machines sit, and how do they get the file when the network is down? | The deployer's: at least one per ward on a separate power supply, pulling the file each run, so that it is already there when the service goes down | deployer |

## Not done, not verified

Nothing is built or tested. The sections and rules are taken from what the record already holds; no clinician has said
they are the right ones for a downtime. Medicines and the administration record are missing because the record does
not have them yet.
