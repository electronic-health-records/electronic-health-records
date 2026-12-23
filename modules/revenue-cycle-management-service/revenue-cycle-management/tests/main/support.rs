use revenue_cycle_management::*;

pub fn gbp(minor: i64) -> Money {
    Money::new(minor, Currency::new("GBP").unwrap())
}

pub fn usd(minor: i64) -> Money {
    Money::new(minor, Currency::new("USD").unwrap())
}

pub fn day(text: &str) -> Date {
    Date::parse(text).unwrap()
}

/// A code in a made-up system, so that no licensed code is needed.
pub fn code(text: &str) -> Code {
    Code::new(CodeSystem::Other("test".into()), text).unwrap()
}

pub fn line(id: &str, service: &str, amount: i64) -> ClaimLine {
    ClaimLine {
        id: id.into(),
        patient: None,
        date: day("2026-03-02"),
        code: code(service),
        modifiers: vec![],
        quantity: 1,
        diagnoses: vec![code("why")],
        amount: gbp(amount),
    }
}

pub fn claim(lines: Vec<ClaimLine>) -> Claim {
    Claim::new("claim-1", "patient-1", "cover-1", gbp(0).currency(), lines).unwrap()
}

pub fn insured() -> Coverage {
    Coverage {
        id: "cover-1".into(),
        patient: "patient-1".into(),
        payer: Payer::Insurer("insurer-1".into()),
        status: Some(CoverageStatus::Active),
        valid_from: Some(day("2026-01-01")),
        valid_to: Some(day("2026-12-31")),
    }
}
