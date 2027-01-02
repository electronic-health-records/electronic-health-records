# Changelog

## [Unreleased]

- **Fixed:** a line the payer had not decided was reported as underpaid by the whole contract amount; it is listed as
  `undecided`. A notice posted after one with a later day erased that day's refusal, or brought back a settled one.
- **Breaking:** code that builds a `LineBalance` or `PaymentReview` itself must add `last_notice` and `undecided`.
- **Not done / not verified:** amounts from a late notice are still added; two notices of one day are taken in the order
  posted. No billing professional has reviewed this.

- **Fixed:** a takeback dated before the claim's first remittance was accepted, and its reason was neither kept nor
  returned. It is now refused, and each `LineBalance` has `taken_back` (`LineTakeback`: reference, day, reason).
- **Breaking:** code that builds a `LineBalance` itself must add `taken_back`.
- **Not done / not verified:** a takeback still does not make a line `denied`; whether a paid claim reopens as a
  refusal is for billing review (RV-2). No billing professional has reviewed this.
- **Added (RV-4):** payer takebacks (`Takeback`, `TakebackLine`, `Account::post_takeback`) and patient refunds
  (`Account::post_patient_refund`, `Account::patient_paid`, `Account::patient_refunded`) as entries of their own,
  each idempotent per reference and atomic, keeping `RCM-30` (`charged == paid + adjusted + patient_owes + outstanding`)
  and non-negative `paid`/`adjusted`/`patient_owes` on every line (`RCM-33`).
- **Not done / not verified:** no billing professional has reviewed these rules; no real claim, takeback, or refund has
  been processed; no UI form posts takebacks or refunds yet.

## [0.2.0] - 2026-12-23

- **Fixed (AD-39):** a line made from a charge lost the patient, so one patient's activity could go out on another's
  claim with no finding. `ClaimLine` has a new field, `patient`, which `From<Charge>` fills, and a claim refuses a line
  made for someone else: in `Claim::new`, in `Claim::replace_lines` and when it is read back.
- **Breaking:** code that writes out a `ClaimLine` must add `patient`. 0.1.1 cannot read a claim stored with the new field;
  this version reads claims stored before.
- **Not done / not verified:** a line with no patient, typed by hand or stored before, is not checked and gives no
  finding. Claims already sent are not looked at.
## [0.1.1] - 2026-12-20

- The README's link to the specification follows the crate's new directory. No code change.

## [0.1.0] - 2026-12-20

- **Added:** coverage and eligibility, charge capture, claim scrubbing, claim status with history, remittance posting,
  underpayment review, denials, aged receivables, clean claim rate, days in receivables, and monthly payment plans.
- **Not done / not verified:** no exchange format, code set, price list or payer rule is included; not reviewed by a
  billing professional; no real claim has been processed. The electronic health record does not use it.
