# Revenue cycle management: specification

Crate `revenue-cycle-management`, version 0.2.0, 2026-12-23. A pure Rust library. The README shows its use.

## Boundary

Billing is out of scope for version 1.0 of the electronic health record ([scope](../../../../spec/02-scope.md)). This module does not
change that: the record's service does not depend on it, no patient-facing page shows it, and the record still stores no
price, balance or card data. A [service](../../revenue-cycle-management-service-with-rust/spec/index.md) and a [UI](../../revenue-cycle-management-ui-with-svelte/spec/index.md) use this crate; it knows nothing of them. Whether a port ever joins them is open question OQ-PP4. People, payers and source records
are opaque references here; the module never needs a name, a birth date or a note.

## Rules for the whole module

- **RCM-1.** No IO, clock, randomness or floating point. The caller passes "today" in. The same input gives the same output.
- **RCM-2.** Missing evidence is reported as missing. It is never zero, never agreement, and unknown eligibility blocks a claim.
- **RCM-3.** The core is neutral. Currency, prices, payer rules, time limits and code systems are the caller's data. No code
  set is included, because several are licensed.
- **RCM-4.** An error names a field or a figure and a reason, never a supplied value other than a currency or a status.
- **RCM-5.** A stored value read back passes the same checks as a new one.
- **RCM-6.** A scrubbing finding asks a person to look at the record. It never proposes a code to add.

## Figures

As [checked arithmetic](../../../../spec/rust-checked-arithmetic/index.md) asks. No figure has a fallback: a failed operation is an error.

| Figure | Unit and type | Valid range | Unknown or undefined | Rounding |
|---|---|---|---|---|
| `unit_price`, line `amount`, payments, takebacks, refunds | minor units, `i64`, with a currency | 0 and up (positive for a refund, or at least one positive figure on a takeback line) | an unpriced activity is listed | none |
| `claim_total`, `outstanding`, `patient_balance` | minor units, `i64` | any; below zero is a credit | not applicable | none |
| `quantity` | `u32` | 1 and up on a claim line | 0 is listed as uncaptured | none |
| `clean_claim_rate` | hundredths of one per cent, `u32` | 0 to 10,000 | `None` when none were sent | nearest, half up, once |
| `days_in_receivables` | tenths of a day, `u64` | 0 and up | `None` when nothing was charged | nearest, half up, once |
| `instalment` | minor units, `i64` | 1 and up | not applicable | none: the remainder goes one unit each to the first instalments |

## Behaviour

| Id | Rule | Test (in `tests/main`) |
|---|---|---|
| RCM-10 | Every activity given to `capture` is charged or listed with one reason. Two prices for one day are listed, not chosen between. | `capture::every_activity_is_charged_or_listed_with_a_reason` |
| RCM-11 | Eligibility is yes, no with a reason, or unknown with what is missing. Known evidence against outranks missing evidence. First and last days count. | `capture::eligibility_says_unknown_when_evidence_is_missing` |
| RCM-20 | A claim becomes ready only by passing its checks in the same call. | `claims::a_claim_cannot_be_called_ready_without_its_checks`, `claims::unknown_eligibility_blocks_a_claim` |
| RCM-21 | Lines change only in a draft, and a corrected claim is checked again. | `claims::a_rejected_claim_is_corrected_and_checked_again` |
| RCM-22 | History is only added to, in date order, and is replayed when a claim is read back. | `claims::a_step_cannot_be_dated_before_the_last_one`, `claims::a_stored_claim_reads_back_and_an_impossible_one_does_not` |
| RCM-23 | Payer rules: diagnosis, modifier, time limit, bundle, authorization units. | `claims::each_payer_rule_is_found_on_its_line`, `claims::a_component_is_found_on_the_same_day_only_and_a_modifier_lifts_it`, `claims::authorization_units_are_used_once` |
| RCM-24 | A line made from a charge keeps the patient it was done for, and a claim for someone else refuses it: when it is made, when its lines change and when it is read back. A line that names no patient is not checked. | `claims::another_patients_activity_is_refused_wherever_a_claim_is_made`, `claims::a_line_that_names_nobody_reads_back_as_it_was_written` |
| RCM-30 | On each line, the charge equals paid, adjusted, patient share and outstanding together. | `payments::each_line_always_adds_up_to_its_charge` |
| RCM-31 | A notice is posted once, and wholly or not at all. | `payments::a_notice_is_posted_once_and_wholly_or_not_at_all` |
| RCM-32 | A line with no contract amount is listed as not judged. A line no notice has named is listed as undecided, never as underpaid (RCM-2), and a refusal follows the notice with the latest day, not the latest posted. | `payments::an_underpayment_is_found_and_a_line_without_a_contract_is_not_judged`, `payments::a_line_no_notice_has_named_is_undecided_and_not_underpaid`, `payments::an_older_notice_posted_late_does_not_undo_a_newer_one` |
| RCM-33 | Payer takebacks and patient refunds are posted as entries of their own, once per reference and wholly or not at all; neither takes back more than was paid, and RCM-30 still holds on every line. A takeback dated before the claim's first remittance is refused, and each line keeps every takeback's reference, day and reason. A takeback does not make a line denied: whether a paid line reopens as a refusal is for billing review. | `payments::takebacks_and_refunds_keep_every_line_balanced`, `payments::a_takeback_follows_the_first_notice_and_its_reason_stays_on_the_line` |
| RCM-40 | Credits are kept apart from debts when balances are aged. | `payments::balances_fall_in_one_band_and_credits_stay_apart` |
| RCM-41 | Instalments add up to the balance exactly and differ by at most one unit. | `payments::instalments_add_up_to_the_balance` |

Authorization units are taken from the first agreement with enough left, line by line; one line never draws on two. That
can refuse a claim that another order would allow, and a person then decides.

## Claim status

```mermaid
stateDiagram-v2
  [*] --> Draft
  Draft --> Ready: checks pass
  Draft --> Void
  Ready --> Draft
  Ready --> Submitted
  Ready --> Void
  Submitted --> Accepted
  Submitted --> Rejected
  Rejected --> Draft
  Rejected --> Closed
  Accepted --> Paid
  Accepted --> PartlyPaid
  Accepted --> Denied
  Denied --> Appealed
  Denied --> Paid
  Denied --> Closed
  PartlyPaid --> Appealed
  PartlyPaid --> Paid
  PartlyPaid --> Closed
  Appealed --> Paid
  Appealed --> PartlyPaid
  Appealed --> Denied
  Paid --> Closed
```

## Not built

- Any exchange: X12, Healthcode, FHIR `Claim` and `Coverage`, commissioner returns, accounting or card payments.
- Any payer's rules, tariff, code set or grouper, and any check that a code exists.
- Coding from notes, prior authorization requests, interest, tax, currency conversion.
- Storage, access control and audit: the caller's.
- A link between a claim's status and its account: the caller advances the claim after it posts a notice.

## Not verified

The statuses, bands and measures follow general descriptions of revenue cycle management that the maintainer supplied on
2026-12-20, not a standard or a payer's manual. No billing professional has reviewed them, and no real claim has been
processed. The shapes of codes were written from general knowledge, not checked against each system's publication; the
SNOMED CT check digit is not tested.
