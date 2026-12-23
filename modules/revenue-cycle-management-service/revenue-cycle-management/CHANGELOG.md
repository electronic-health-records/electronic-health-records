# Changelog

## [Unreleased]

- **Fixed (AD-39):** a line made from a charge lost the patient, so one patient's activity could go out on another's
  claim with no finding. `ClaimLine` has a new field, `patient`, which `From<Charge>` fills, and a claim refuses a line
  made for someone else: in `Claim::new`, in `Claim::replace_lines` and when it is read back.
- **Breaking:** code that writes out a `ClaimLine` must add `patient`. 0.1.1 cannot read a claim stored with the new field;
  this version reads claims stored before.
- **Not done / not verified:** a line with no patient, typed by hand or stored before, is not checked and gives no
  finding. Claims already sent are not looked at. The version is not raised and nothing is published.

## [0.1.1] - 2026-12-20

- The README's link to the specification follows the crate's new directory. No code change.

## [0.1.0] - 2026-12-20

- **Added:** coverage and eligibility, charge capture, claim scrubbing, claim status with history, remittance posting,
  underpayment review, denials, aged receivables, clean claim rate, days in receivables, and monthly payment plans.
- **Not done / not verified:** no exchange format, code set, price list or payer rule is included; not reviewed by a
  billing professional; no real claim has been processed. The electronic health record does not use it.
