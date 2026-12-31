# Release checklist

**NOT FOR CLINICAL USE.** What a person does before and after a tag. The release workflow
([`release.yml`](../../.github/workflows/release.yml)) does the building and publishing. The teaching handoff is still open (AD-95). See also [when a release is bad](bad-release.md), [a release by hand](by-hand.md), and the [Trusted Publishing assessment](../../docs/security/trusted-publishing.md) (EH-29).

## Before the tag

1. CI passed on the commit.
2. The changelogs have an entry for the version, with what was not done or not tested. `scripts/release-notes.sh` fails without.
3. The migrations in it were read. A release with one cannot be undone by going back, so its notes say that it holds one.
   With the new version in `Cargo.toml`, list them: `EHR_BLESS=released-migrations cargo test --test main released_migrations::`
   in the service. A test fails until that is done, and fails whenever a listed one is edited, removed or numbered over (FH-6).
4. The [hazard log](../../governance/clinical-safety/hazard-log.csv) covers every clinical change in it, and the notes name the
   hazards that changed. The Clinical Safety Officer decides whether it may be used with patients, and nobody has been named.
5. Check the [notes for trainers](#notes-for-trainers) for this version against the
   [service](../../electronic-health-record-service-with-rust/CHANGELOG.md) and
   [UI](../../electronic-health-record-ui-with-svelte/CHANGELOG.md) changelogs and the
   [role matrix](../../spec/training/role-to-task.md). Open the changed screens with invented records.
   Record the version, roles, language, checks and gaps, including any use of simulated service responses.
   The [0.6.0 notes](trainer-notes-0.6.0.md) include exercises for tasks and referrals.
6. Refresh the list of known exploited vulnerabilities (`python3 scripts/refresh-known-exploited.py`). If it changed,
   commit it and let CI scan both images against it before tagging.

## Notes for trainers

A trainer needs to know which lesson is now wrong. A changelog is written for people who change the software, so each release
also has one short page for those who teach it. Leave out what no user can see. Name every role below: a role with nothing
new says "nothing changed", so that silence is not taken for it.

```markdown
# Version X.Y.Z: what changed for people who use it

**Before anyone uses it:** what must be taught first, or "nothing".

## <role>
| What changed | Where | What they did before | What they do now | Lesson or page to change |
|---|---|---|---|---|

## Looks the same and behaves differently
What a trained person would get wrong by doing what they did last week. Never leave this section out; say "nothing" if so.

## Known defects, and what to do instead

## Words that changed on the screen, in each language
Which translations nobody who speaks the language has read.
```

The roles are those of [who may read what](../../electronic-health-record-service-with-rust/who-may-read.md): clinician, nurse,
pharmacist, allied health professional, receptionist, clinical administrator, vaccinator, on-duty clinician, auditor, the
safety officers, and the patient and proxy. The person who writes the page opens each changed screen and does not work from
the changelog alone.

## After the tag

1. The images, checksums and attestations are there, and the image starts by its digest.
2. Give the version's page to the trainers before the release is put in front of users.
3. Before lessons resume, record the trainer and teaching host, verify the released image by digest on that host
   and run the changed exercises with synthetic records. Record which checks remain open (AD-95).

## Teaching handoff

The [0.5.0 trainer notes](trainer-notes-0.5.0.md) and [0.6.0 changes](trainer-notes-0.6.0.md) are available.
No trainer or teaching host has been identified. The workflow does not enforce the handoff.
