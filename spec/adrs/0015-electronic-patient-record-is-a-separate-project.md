# ADR 0015: electronic-patient-record stays a separate project

**Status:** In force since 2026-12-18.

## Context

This project was named electronic patient record (EPR) until 2026-12-18, when it became electronic health record (EHR) at
`electronic-health-records/electronic-health-records`. The earlier repositories, `electronic-patient-record/electronic-patient-record`
and `electronic-patient-record/electronic-patient-record.github.io`, still exist on GitHub, and so do the crates published
under the earlier name on crates.io.

## Decision

Keep `electronic-patient-record` as a separate project. Its organisation, repositories, site and published crates are not
renamed, transferred into `electronic-health-records`, or deleted as part of this project's rename.

## Consequences

- The two projects have their own repositories, issues, releases and sites. This project's links, git remotes and releases
  name `electronic-health-records`; a change here does not reach the other project by itself.
- GitHub does not redirect the earlier addresses to this project, because nothing was transferred.
- The service still takes the matcher from crates.io as `electronic-patient-record-matcher` until the matcher is published
  under its new name. That is a dependency on a published crate, not a reason to merge the projects.
- Not decided: what the other project is for from now on, who maintains it, and whether a fix, above all a safety or security
  fix, made in one is carried to the other.

## Source

The maintainer's instruction of 2026-12-18: "keep separate project for electronic-patient-record". No reason was written down.
