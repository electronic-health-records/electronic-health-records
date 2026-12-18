# Architecture decision records

Why this project is built the way it is, one decision a file. Each record gives the source its reasons were read
from; where no reason was ever written down, it says so rather than supplying one. Records 0002 onward were written
on 2026-12-13 from existing text (QI-2) and have not been confirmed by the maintainer as the full reasoning.

| Record | Decision | Status |
| --- | --- | --- |
| [0001](0001-record-decisions.md) | Record architecture decisions | Recorded 2026-12-13 |
| [0002](0002-rust-and-the-reference-stack.md) | Rust, Axum and axa, from a reference project | In force (as built); recorded after the fact |
| [0003](0003-fhir-r4.md) | FHIR R4 on the wire; R5 only where decided | In force |
| [0004](0004-append-only-record.md) | The clinical record and the audit trail are append-only, held by the database | In force |
| [0005](0005-version-by-header.md) | The API is versioned by a header, never by the path | In force |
| [0006](0006-matcher-as-a-separate-crate.md) | Patient matching is a separate, pure library, and its Patient is the API identity type | In force |
| [0007](0007-domain-crate.md) | Rules that need no database live in a domain crate | In force since 2026-11-17 |
| [0008](0008-postgresql.md) | PostgreSQL is the one store | In force (19 since 2026-12-05) |
| [0009](0009-backend-for-frontend.md) | The browser holds no token | In force |
| [0010](0010-keycloak-for-staff-sign-in.md) | Staff sign in through OIDC; Keycloak is the one built | In force since 2026-10-20 |
| [0011](0011-country-rules-as-data.md) | A country's rules are a pack of data, never code | Proposed (2026-10-30); a first slice built; not confirmed by the maintainer |
| [0012](0012-missing-is-not-zero.md) | Absent evidence is null with a reason, never zero | In force |
| [0013](0013-podman.md) | Podman, not Docker | In force |
| [0014](0014-openehr-not-the-store.md) | openEHR is not the persistence model for 1.0 | In force (to revisit at M6) |
| [0015](0015-electronic-patient-record-is-a-separate-project.md) | electronic-patient-record stays a separate project | In force since 2026-12-18 |

A new decision: copy the shape of any record, take the next number, and link it here. A changed decision gets a new
record that names the one it supersedes; the old one stays, with its status changed to "superseded by NNNN".
