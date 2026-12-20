# revenue-cycle-management

Healthcare revenue cycle management as a pure Rust library: from a recorded activity to a settled balance.

- **Coverage**: is this person covered on this day? Yes, no with a reason, or unknown with what is missing.
- **Charge capture**: price activities from a list, and report every activity that could not be priced.
- **Claim scrubbing**: check a claim against a payer's rules (diagnosis, modifier, bundling, authorization, time limit).
- **Claim status**: draft to closed, with a history that is only added to. A claim is ready only after its checks.
- **Payments**: post remittances once, all or nothing; find underpayments, overpayments and denials.
- **Receivables**: age balances, clean claim rate, days in receivables, and monthly payment plans.

No IO, no clock, no floating point. Money is whole minor units with a currency, and arithmetic is checked. Prices and
payer rules are data that you pass in, so no country's billing is assumed.

```rust
use revenue_cycle_management::*;

fn main() -> Result<(), Error> {
    let gbp = Currency::new("GBP")?;
    let visit = Code::new(CodeSystem::Other("clinic".into()), "VISIT")?;
    let today = Date::parse("2026-03-10")?;

    // Price what was done.
    let prices = PriceList::new(gbp, vec![Price {
        code: visit.clone(),
        unit: Money::new(120_00, gbp),
        valid_from: Date::parse("2026-01-01")?,
        valid_to: None,
    }])?;
    let captured = capture(&[Activity {
        id: "activity-1".into(),
        patient: "patient-1".into(),
        date: Date::parse("2026-03-02")?,
        code: visit,
        modifiers: vec![],
        quantity: 1,
        diagnoses: vec![],
    }], &prices)?;
    assert!(captured.uncaptured.is_empty());

    // Check the claim, then send it.
    let cover = Coverage {
        id: "cover-1".into(),
        patient: "patient-1".into(),
        payer: Payer::Insurer("insurer-1".into()),
        status: Some(CoverageStatus::Active),
        valid_from: Some(Date::parse("2026-01-01")?),
        valid_to: None,
    };
    let lines = captured.charges.into_iter().map(ClaimLine::from).collect();
    let mut claim = Claim::new("claim-1", "patient-1", "cover-1", gbp, lines)?;
    let context = ScrubContext { coverage: &cover, authorizations: &[], on: today };
    assert!(claim.mark_ready(&Rules::default(), &context)?.is_clean());
    claim.advance(ClaimStatus::Submitted, today, None)?;

    // Post what came back.
    let mut account = Account::open(&claim);
    account.post(&Remittance {
        id: "remittance-1".into(),
        claim_id: "claim-1".into(),
        on: Date::parse("2026-04-01")?,
        lines: vec![RemittanceLine {
            line_id: "activity-1".into(),
            paid: Money::new(100_00, gbp),
            adjusted: Money::new(0, gbp),
            patient_owes: Money::new(20_00, gbp),
            denial: None,
        }],
    })?;
    assert_eq!(account.outstanding()?, Money::zero(gbp));
    assert_eq!(account.patient_balance()?, Money::new(20_00, gbp));
    Ok(())
}
```

## What it does not do

It sends and receives nothing: there is no X12, Healthcode, FHIR or card payment interface. It includes no code set, no
price list and no payer rule, and it checks the shape of a code, not whether the code exists. It does not convert
currencies, work out tax, take back a payment, or choose codes from clinical notes.

It is early software, not validated for real billing, and no billing professional has reviewed it. See the
[specification](https://github.com/electronic-health-records/electronic-health-records/blob/main/modules/revenue-cycle-management-service/revenue-cycle-management/spec/index.md).
