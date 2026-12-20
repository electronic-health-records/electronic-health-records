## 2. Scope

**In scope for 1.0:** CDS Hooks services on `patient-view`, `order-select` and `order-sign`; scores with a published, licensed
source; rules as data with review and versions; feedback and alert analytics; a UI to read the knowledge and try it.

**Out of scope:** a drug knowledge base (licensed; integrate one); machine-learned predictions; diagnosis; anything that
acts without a person (`systemActions`); the patient record itself; advice addressed to patients.

**Boundary with electronic-health-records.** That project is the record and the CDS Hooks **client** (its tasks OR-5 and
OE-6, not built on 2026-12-20). This one is a CDS Hooks **service**. They share a repository,
and no code and no database; the standard is the contract.

**Medical device boundary.** Software that drives a clinical decision may be a medical device. That has not been assessed
(OQ-2), and nothing here may be used in care until it is.
