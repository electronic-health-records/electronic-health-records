# Publish-age waivers

A new release of a dependency is not taken until it is two days old ([policy, section 5](policy.md#5-dependencies-and-supply-chain)).
This is the list of each time that wait was waived (EH-28). Add a row in the same commit as the waiver.

**What a row says:** the date; what was taken early; who allowed it; and whether the third-party versions the lock file
ended up with were compared, so that nothing young came in beside the package that was asked for. "Not recorded" means
the entry written at the time does not say. It does not mean the comparison was skipped, and it does not mean it was done.
The rows up to 2026-12-28 were written afterwards from the changelogs, and no lock file was re-read for them.

`scripts/check-publish-age-waivers.py` (in the `docs-gates` gate) fails when a `minimumReleaseAgeExclude` entry in a
`pnpm-workspace.yaml` is not named here, or when a changelog section uses one of the override spellings
(`PUBLISH_AGE=allow`, a publish age or release age set to 0, "Cooldown exception", "Approved exception", "skipped the
cooldown") and no row has its date. A waiver described in other words, or given on a command line and written nowhere,
is not caught.

## Standing exceptions

| Since | What | Allowed by | Third-party versions compared |
|---|---|---|---|
| 2026-12-18 | `@lilydesignsystem/*` (the maintainer's own design system), in the UIs of the record, revenue cycle management and patient administration | the maintainer | Not needed: pnpm exempts only the packages named |
| 2026-12-21 | `@lilydesignsystem/svelte-locale-picker@0.1.3`, `@sveltejs/kit@3.0.0` and `@sveltejs/adapter-auto@8.0.0`, in the care pathway UI | Not recorded: the lines came with the copied module | Not needed: pnpm exempts only the versions named |

## One-off waivers

Newest first. Each date is the date of the changelog entry that records it.

| Date | What | Allowed by | Third-party versions compared |
|---|---|---|---|
| 2026-12-26 | `axa` 0.31.1 and other releases of that day: a dependency refresh with the wait set to 0 for Cargo and pnpm | the maintainer | **No.** Four third-party packages under a day old came in (`fast-deep-equal`, `lru-cache`, `minimatch`, `uri-js-replace`). CI refused them; five UIs were put back the same day and the clinician UI kept them under a one-day exception |
| 2026-12-26 | Publishing the 0.4.0 release's crates to crates.io | the maintainer | Not recorded |
| 2026-12-20 | The lock file of the fuzz programs, after the matcher was renamed | Not recorded | Partly: the entry says it was for our own crate |
| 2026-12-20 | The newly published matcher, in the lock file | Not recorded | Yes: only our own crate was newly resolved |
| 2026-12-08 | `serde_json` 1.0.157 (three advisories) and `fhir` 4.2.9 | the maintainer | Not recorded |
| 2026-12-07 | Publishing the matcher, domain and service crates, each needing the one before | the maintainer | Not recorded |
| 2026-12-06 | `axa` 0.25.0, `axa-test` 0.16.0 and the `axa` crates beside them | the maintainer | Not recorded |
| 2026-11-27 | `axa` 0.24.1 and `axa-test` 0.15.1 | the maintainer | Yes: only those two lock entries moved |
| 2026-11-27 | `axa-cursor-pagination` 0.1.4 | the maintainer | Yes: only its entry changed; a `windows-sys` move was not taken |
| 2026-11-25 | The matcher 0.9.0 (our own crate) | the maintainer | Yes: one package in the lock file |
| 2026-11-24 | `axa` 0.23 and `axa-test` 0.14, with the `axa` crates beside them and patch bumps | the maintainer | Not recorded |
| 2026-11-24 | The matcher 0.8.1 (our own crate) | Not recorded | Not recorded |
| 2026-11-23 | `url` 2.5.9 (RUSTSEC-2026-0592) and `form_urlencoded` 1.2.3 | the maintainer | Yes: both changed packages are named |
| 2026-11-21 | `axa` 0.21.0 and `axa-test` 0.12.0 | Not recorded | Yes: nothing else moved |
| 2026-11-18 | `axa-api-tokens` 0.1.0 | the maintainer | Yes: the lock file gained that one package |
| 2026-11-17 | `jiff-tzdb` 1.0.0 | the maintainer | Not recorded |
| 2026-11-17 | `axa` 0.20 and `axa-test` 0.11 | the maintainer | Partly: the entry names what left the lock file |
| 2026-11-17 | `axa` 0.18.0 and 0.19.0, `axa-test` 0.9.0 and 0.10.0 | the maintainer | Not recorded |
| 2026-11-17 | `axa` 0.16.0, 0.16.1 and 0.17.0, `axa-test` 0.8.0 | the maintainer | Not recorded |
| 2026-11-16 | `@lilydesignsystem/svelte-theme-picker` 0.4.0 | the maintainer | Not needed: pnpm exempted that one version |
| 2026-11-16 | `@lilydesignsystem/svelte-headless` 0.9.0 and `svelte-picker-bar` 0.6.0 | the maintainer | Not recorded |
| 2026-11-16 | `axa` 0.15.0 and `axa-test` 0.6.0 | the maintainer | Not recorded |
| 2026-11-15 | `axa` 0.14.0 and `axa-test` 0.5.0 | the maintainer | Not recorded |
