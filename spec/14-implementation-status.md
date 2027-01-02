## 14. Implementation Status

**Not for clinical use.** The repository is still the M0 scaffold in its release status, but code now exists for patient
identity, consent, care relationships, allergies, observations, amendment requests, closed-loop referrals, photos, merge and
unmerge, break-the-glass, an HL7 ADT feed and a hash-chained audit trail. What is built and what is not is stated per feature in each project's `spec/index.md`
([service](../electronic-health-record-service-with-rust/spec/index.md),
[matcher](../electronic-health-record-matcher-with-rust/spec/index.md),
[UI](../electronic-health-record-ui-with-svelte/spec/index.md)) and in the entries of [`CHANGELOG.md`](../CHANGELOG.md),
which also say what was not run. The table that stood here was hand-written and went stale; the counts below are generated.
CI runs on GitHub on each push; a run's result is on the repository's Actions page, not here.

Where a Rust test row reports ignored tests, the total includes them. Both counts cover the same source
directories. An ignored test may need PostgreSQL, the Java FHIR validator or another prerequisite.
The [local CI guide](local-ci.md) describes which suites run at each stage.

<!-- generated:start -->
<!-- This block is written by scripts/generate-status.sh; do not edit it by hand. -->

**Generated facts** (counted from the source tree by `scripts/generate-status.sh`;
no network, database or compilation; counts are source lines, not test runs):

| Fact | Value | Method |
|---|---|---|
| Service version | 0.6.0 | `version` in the service `Cargo.toml` |
| Matcher version | 0.15.0 | `version` in the matcher `Cargo.toml` |
| Revenue cycle management version | 0.2.0 | `version` in the module's `Cargo.toml` |
| Front-end version | 0.6.0 | `version` in the front-end `package.json` |
| Migrations | 69 | files named `*.sql` in `migrations` |
| Route registrations | 200 | `.add(` calls in `src/controllers/*.rs` |
| Service tests | 1710 total, including 467 ignored | `#[test]`, `#[tokio::test]` and `#[ignore]` lines |
| Matcher tests | 191 total, including 0 ignored | `#[test]`, `#[tokio::test]` and `#[ignore]` lines |
| Revenue cycle management tests | 42 | `#[test]` lines in the module |
| Revenue cycle management service tests | 8 | the same patterns in its service |
| Revenue cycle management UI tests | 15 unit, 7 browser | `it(` / `test(` lines in its UI |
| Clinical decision support tests | 73 | `#[test]` and `#[tokio::test]` lines in the module |
| Patient administration tests | 2227 total, including 944 ignored | `#[test]`, `#[tokio::test]` and `#[ignore]` lines |
| Patient administration UI tests | 280 unit, 140 browser | `it(` / `test(` lines in its UI |
| Intensive care unit tests | 62 | `#[test]` and `#[tokio::test]` lines in the module |
| Forty-six pure-rule module tests (laboratory, pharmacy, emergency department, operating theatre, maternity and neonatal, paediatrics, task management, patient flow, vaccinations, nutrition, oncology, histology, pathology, gerontology, psychology, radiology, neurology, virology, haematology, gynaecology, urology, nephrology, physiology, kinesiology, immunology, dermatology, ophthalmology, gastroenterology, cardiology, endocrinology, otolaryngology, neonatology, rheumatology, anaesthetics, obstetrics, geriatrics, physical therapy, hormone therapy, occupational therapy, speech therapy, respiratory therapy, cognitive behaviour therapy, chemotherapy, radiotherapy, immunotherapy, acupuncture) | 647 | `#[test]` lines in the forty-six modules, counting shared source once |
| Care pathway tests (matcher, service and three vendored libraries) | 980 total, including 168 ignored | `#[test]`, `#[tokio::test]` and `#[ignore]` lines |
| Intensive care unit UI tests | 21 unit, 10 browser | `it(` / `test(` lines in its UI |
| Front-end unit tests (vitest) | 896 | `it(` / `test(` lines in `tests/unit` |
| Front-end end-to-end tests (Playwright) | 259 | `test(` lines in `tests/e2e` |
| Hazards | 114, of which 89 open and 0 accepted or closed; 102 name a test | `scripts/check-hazard-log.py --counts` |
| Locales | 66 | entries of `LOCALES` in `src/lib/locales.ts` |

**Task boxes in [`tasks.md`](../tasks.md)** (ticked / open, by prefix):

| Prefix | Ticked | Open |
|---|---|---|
| SF | 6 | 3 |
| ID | 3 | 5 |
| AU | 1 | 2 |
| RC | 1 | 11 |
| SE | 4 | 9 |
| DO | 0 | 8 |
| OR | 0 | 9 |
| IO | 2 | 17 |
| CA | 1 | 8 |
| AS | 3 | 15 |
| CQ | 53 | 20 |
| TR | 3 | 10 |
| PN | 3 | 8 |
| EM | 1 | 15 |
| PA | 2 | 15 |
| EC | 1 | 12 |
| OS | 4 | 10 |
| OF | 3 | 4 |
| PC | 4 | 6 |
| PR | 9 | 0 |
| LC | 21 | 6 |
| XP | 8 | 10 |
| VC | 10 | 2 |
| SM | 4 | 1 |
| MT | 1 | 3 |
| DX | 4 | 6 |
| PM | 0 | 5 |
| TO | 2 | 7 |
| QA | 9 | 8 |
| RA | 0 | 7 |
| PI | 3 | 7 |
| HM | 2 | 3 |
| VW | 2 | 4 |
| BV | 5 | 4 |
| SG | 4 | 1 |
| SW | 5 | 2 |
| TT | 1 | 6 |
| PX | 6 | 0 |
| WL | 11 | 1 |
| RS | 6 | 2 |
| AX | 10 | 0 |
| IW | 0 | 8 |
| SC | 0 | 7 |
| CN | 0 | 7 |
| OE | 0 | 8 |
| NF | 0 | 9 |
| MA | 0 | 8 |
| PP | 0 | 10 |
| AN | 1 | 9 |
| PH | 0 | 10 |
| RD | 3 | 4 |
| TH | 0 | 1 |
| IH | 12 | 0 |
| DEP | 0 | 2 |
| TL | 6 | 9 |
| MP | 4 | 29 |
| CF | 0 | 4 |
| EH | 15 | 15 |
| AG | 2 | 14 |
| QI | 27 | 53 |
| RF | 2 | 10 |
| DR | 2 | 18 |
| DM | 0 | 5 |
| PQ | 2 | 1 |
| HO | 14 | 10 |
| OM | 1 | 15 |
| AR | 1 | 1 |
| NA | 16 | 6 |
| AC | 14 | 2 |
| RV | 4 | 3 |
| ER | 11 | 2 |
| FH | 11 | 7 |
| EHDS | 2 | 10 |
| AD | 92 | 13 |
| EAD | 0 | 0 |
| ERV | 23 | 0 |
| NV | 4 | 1 |
| UR | 9 | 0 |
| MB | 3 | 0 |
| GN | 6 | 2 |
| PD | 5 | 1 |
| **Total** | **510** | **586** |

<!-- generated:end -->
