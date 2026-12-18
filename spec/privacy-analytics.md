# Privacy-preserving data analysis, including homomorphic encryption

**A direction from the author's instruction of 2026-11-04 (plan.md §27). Nothing here is built, and no library was run.** The aim: analyse patient data (quality, research, service planning) without the analyst or the compute host seeing the records in the clear.

## What homomorphic encryption is, and is not

Homomorphic encryption (HE) lets a program compute on encrypted values and return an encrypted result that only the key holder can open. **Partially** homomorphic schemes do one operation (addition or multiplication); **fully** homomorphic (FHE) schemes do both, so in principle any computation. Common schemes: BFV and CKKS (arithmetic on integers or approximate reals) and TFHE (bit-level, with bootstrapping).
The bounds, from the sources read: encrypted queries are **orders of magnitude slower** than plaintext; ciphertexts can be **megabytes for one value**; library support for common statistical operations is limited (a 2026 Chalmers thesis); HE "adds massive computational cost" (a 2024 thesis). Standards are thin: the HomomorphicEncryption.org security standard dates from 2018, and ISO/IEC 18033-6 covers only two partially homomorphic schemes (exponential ElGamal and Paillier). Libraries named in the search: Microsoft SEAL and OpenFHE; whether `tfhe-rs` suits this project was not established.
HE does not make an answer safe to publish. A result of "1 patient" is still a disclosure. The usual pairing is HE with **differential privacy** or small-number suppression on the output.

## Where it could help here, and where it must not go

- **Could help:** narrow, aggregate analyses (counts, sums, means, simple models) over data a third party must not see in the clear: a multi-site comparison, an outside analyst, a cloud compute host.
- **Must not touch the clinical path.** The record stays as it is (encrypted at rest, plaintext to the service); no read or write for care goes through HE. It is for **secondary use** only.
- **Not a substitute** for access control, audit or a lawful basis. Whether data encrypted this way is still personal data is a question for the data protection officer (OQ-HE1).

## Options for secondary-use analysis, compared

| Option | Idea | For | Against |
|---|---|---|---|
| De-identified extract | Remove identifiers, release rows | Simple, fast | Re-identification risk; rows leave the controller |
| Trusted research environment | Analyst works inside a locked environment, only checked outputs leave | Established in practice | Staff to run it; output checking is manual |
| Federated analysis | Each site computes locally, shares aggregates | No rows move | Needs software at every site; aggregates can still leak |
| Differential privacy | Add calibrated noise to outputs | A formal guarantee | Accuracy cost; a privacy budget to manage |
| Secure enclaves | Compute in hardware-protected memory | Fast | Trust in the hardware vendor; side-channel history |
| **Homomorphic encryption** | Compute on ciphertext | Host never sees plaintext | Slow, large, limited operations, key management, immature standards |

## Design rules (proposed)

1. A **secondary-use export** is a separate, audited job with a stated purpose; it reads under that purpose, never under a care relationship.
2. **The data owner holds the decryption key.** An analyst who needs the result asks the owner to decrypt a checked aggregate. Key custody and rotation follow the integrity-key practice already in the service; this is a new key with its own plan.
3. **Output rules:** aggregates only, a minimum cell size, and a noise or suppression step before any result leaves.
4. **Start with a spike on synthetic data** (`XP-8`): an encrypted mean and count across two simulated sites, measuring time and size against plaintext and against differential privacy; adopt only if the result is useful at a cost the sites accept.
5. **Post-1.0.** This is not on the path to 1.0.

## A secondary-use export: purpose, cell size, keys and the DPO (XP-9, design note, 2026-12-12, unreviewed)

What a first secondary-use export would need, built from what the service already has. The deeper designs are [analytics](analytics/index.md) (a reporting database and a pseudonymised exploration environment) and the [research dataset](research-dataset/index.md) (de-identified data pooled across organisations); this note settles the four points XP-9 names and changes nothing in either. Nothing here is built.

**1. Purpose of use.** The policy already has a `research` purpose ("research or other secondary use", `policy.rs`), and **no role may claim it** (`access_table.csv` has no `research` row), so today nothing can be read for research at all. The only secondary use that works is `reporting`, held by `aggregate-reporter` alone, for whole-service counts (AR-1). Proposed:

- Keep `research` unclaimable by any care role. A secondary-use export is a job (as OF-4 export jobs are) run under `research`, or a narrower purpose if a site needs to tell research from planning, by a role that holds nothing else, as `aggregate-reporter` does. A clinician who is also a researcher signs in to two roles and is audited under each.
- The job names its approved project (an identifier from the site's approval, not free text), and every audit row of the job carries it, so "who read this patient, and why" answers "project X" and not "research".
- A patient's objection to secondary use is applied when the job reads, not by the recipient (analytics Rule 13). Where the law gives one (EHDS Article 71 from 2029, England's national data opt-out), it needs a recorded kind of consent that does not exist yet (OQ-AN5).

**2. Minimum cell size.** One rule, one place: the AR-1 rule (`aggregates.rs`: zero shown, 1 to 10 suppressed with a reason, the rest rounded to 5) is the single implementation, and an export's aggregate output goes through it, not a copy. Its values are a placeholder for each deployment to set (OQ-AR1). A total from which a suppressed cell could be found by subtraction (research-dataset Rule 9) is handled by `show_parts` in the same file (RD-4, 2026-12-13): the complement is suppressed until the hidden parts together reach the threshold, or the total goes; no route uses it yet. A point it does not cover: a breakdown (by age band, sex or place) multiplies small cells, so each breakdown is a separate decision. Row-level output (pseudonymised rows for an approved analyst) is not "aggregates only" and is outside this rule: it belongs in an environment from which only checked aggregates leave, as analytics proposes.

**3. Key custody.** The service has three kinds of key today: the audit chain's MAC key (`EHR_INTEGRITY_MAC_KEY`, CR-06), the export files' key (`EHR_EXPORT_KEY`, CR-14) and the sign-in keys. A secondary-use export adds a **pseudonymisation key**, which turns a patient's identity into a stable token so rows about one person can be linked without naming them. Proposed rules:

- It is a **separate key** from the other three, so that leaking or rotating one does not reveal or break another. Using the audit MAC key for tokens would let anyone with the audit key recompute them.
- The **controller holds it**, outside the database, as with the export key (OQ-OF2); an analyst or recipient never does. Across organisations, a linkage unit holds it instead (research-dataset §Governance).
- **Rotating it breaks linkage** between exports made before and after. That may be wanted (a new project gets tokens that cannot be joined to an old one's), so a key per project is the default, and a shared key is a decision with a reason.
- It gets a row in the cryptography inventory when it exists. A keyed hash (HMAC-SHA-256) needs no post-quantum change.

**4. The data protection officer's question (OQ-HE1, broadened).** The question is not only about homomorphic encryption: is anything a secondary-use export produces still personal data? The reading already in the research-dataset page (the Court of Justice in *EDPS v SRB*, C-413/23 P, 2025, from commentary) is that pseudonymised data stays personal data for whoever holds the key. So the proposal is to treat every row-level export, encrypted or pseudonymised, as personal data, needing a lawful basis and an Article 9 condition; and to treat only aggregates past the cell rule as possibly anonymous, which is the data protection officer's call and not the software's.

**For a deployer in the European Union (OQ-NA1).** From 26 March 2029 the European Health Data Space's secondary-use chapter applies through health data access bodies, permits and secure processing environments (as summarised in the research-dataset page, from law-firm summaries). A deployer may then be asked to supply data to such a body. The design above (a purpose per job, the opt-out applied at read, a project identifier in the audit, a separate key the controller holds) is meant to fit that route; whether it does was not checked against the regulation's text.

**What would be built first, if this is taken up:** a role and a policy row for `research` with a test that no care role may claim it; then a job that writes one aggregate through the AR-1 rule under a project identifier, with the audit rows tested. Pseudonymised rows only after the DPO's answer.

## A research extract: the five parameters and who decides each (RD-2, design note, 2026-12-13, unreviewed)

Refines the XP-9 note above for a row-level research extract ([research dataset](research-dataset/index.md)). Each parameter has a
proposal and a named decider. **None is decided**: the "Decided by" column stays empty until the named role records the
decision, and the project never fills it in. Nothing here is built.

| Parameter | Proposal (the author's, unreviewed) | Who decides | Decided by | Where it would live |
| --- | --- | --- | --- | --- |
| Minimum cell size | The AR-1 rule as the one implementation: 1 to 10 suppressed with a reason, never 0; complementary suppression by `show_parts` (RD-4). The value 10 is a placeholder | Data access committee and data protection officer (OQ-RD3, OQ-AR1) | | `aggregates.rs`, one constant per deployment |
| *k* on quasi-identifiers (age band, sex, region, year of first encounter) | No default; an extract is refused until *k* is set. The release's smallest equivalence class and share of unique records are reported with it | Data access committee (OQ-RD3) | | the extract job's settings, logged with each release |
| Date-shift method | One random offset per patient, the same for every date of that patient, so intervals and order stay true; across organisations derived by the linkage unit from the token, never by a site from the identity; birth year in bands, ages over 89 as "90 or older". The offset range is not proposed | Data protection officer, with the linkage unit for cross-site extracts | | the linkage unit; within one site, a key held like the pseudonymisation key |
| Excluded labels | Every record carrying any of the six labels (`R`, `V`, `PSY`, `HIV`, `SUD`, `ETH`, `policy::Label::ALL`) is left out whole, plus the protected categories of [protected information](access-control/protected-information.md); and every column whose `research_release` is `exclude` (RD-5) | Data protection officer and Caldicott guardian or local equivalent; a patient panel for any narrowing | | the personal data inventory and the policy's label list |
| Linkage-key custody | A pseudonymisation key separate from the audit MAC, export and sign-in keys, held by the controller outside the database, one per project by default (XP-9 §3); across organisations, a linkage unit holds the second key and issues research identifiers | Controller (single site); contributing organisations (OQ-RD6) for a linkage unit | | outside the database; a row in the cryptography inventory once it exists |

**What a reviewer should check first:** that excluding every labelled record does not bias a study of exactly those
conditions (a study of HIV care cannot run on this extract, by design, and needs its own approval route), and that a
per-project key matches what the approving body expects.

## Not done, not verified

No library was installed or benchmarked; the speed and size figures are from two theses found by search, not from our data. The standards status is from search results. Rust bindings or maturity of any library were not checked. Legal status of encrypted personal data was not researched. Open questions: OQ-HE1, OQ-HE2. Tasks: `XP-8`, `XP-9`. The XP-9 note (2026-12-12) is a design read from the code and the two related pages; the EHDS dates come from those pages' law-firm summaries, and no law was read for it.
