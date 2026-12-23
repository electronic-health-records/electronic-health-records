use super::support::*;
use revenue_cycle_management::*;

fn activity(id: &str, service: &str, quantity: u32) -> Activity {
    Activity {
        id: id.into(),
        patient: "patient-1".into(),
        date: day("2026-03-02"),
        code: code(service),
        modifiers: vec![],
        quantity,
        diagnoses: vec![],
    }
}

fn price(service: &str, minor: i64, from: &str, to: Option<&str>) -> Price {
    Price {
        code: code(service),
        unit: gbp(minor),
        valid_from: day(from),
        valid_to: to.map(day),
    }
}

fn list(prices: Vec<Price>) -> PriceList {
    PriceList::new(gbp(0).currency(), prices).unwrap()
}

#[test]
fn every_activity_is_charged_or_listed_with_a_reason() {
    let prices = list(vec![
        price("visit", 5_000, "2026-01-01", None),
        price("twice", 1, "2026-01-01", None),
        price("twice", 2, "2026-02-01", None),
        price("old", 1, "2025-01-01", Some("2026-03-01")),
        price("free", 0, "2026-03-02", Some("2026-03-02")),
    ]);
    let given = [
        activity("a", "visit", 3),
        activity("b", "unknown", 1),
        activity("c", "twice", 1),
        activity("d", "old", 1),
        activity("e", "free", 1),
        activity("f", "visit", 0),
        activity("a", "visit", 3),
    ];
    let result = capture(&given, &prices).unwrap();
    assert_eq!(result.charges.len() + result.uncaptured.len(), given.len());
    let charged: Vec<_> = result
        .charges
        .iter()
        .map(|c| (c.activity.id.as_str(), c.amount))
        .collect();
    assert_eq!(charged, [("a", gbp(15_000)), ("e", gbp(0))]);
    let left: Vec<_> = result
        .uncaptured
        .iter()
        .map(|u| (u.activity_id.as_str(), u.reason))
        .collect();
    assert_eq!(
        left,
        [
            ("b", UncapturedReason::NoPrice),
            ("c", UncapturedReason::SeveralPrices),
            ("d", UncapturedReason::NoPrice),
            ("f", UncapturedReason::NoQuantity),
            ("a", UncapturedReason::RepeatedActivity),
        ]
    );
}

#[test]
fn a_charge_that_overflows_is_an_error() {
    let prices = list(vec![price("visit", i64::MAX, "2026-01-01", None)]);
    assert!(matches!(
        capture(&[activity("a", "visit", 2)], &prices),
        Err(Error::OutOfRange { .. })
    ));
}

#[test]
fn a_price_list_has_one_currency_and_no_negative_price() {
    let mut other = price("visit", 1, "2026-01-01", None);
    other.unit = usd(1);
    assert!(matches!(
        PriceList::new(gbp(0).currency(), vec![other]),
        Err(Error::CurrencyMismatch { .. })
    ));
    let negative = price("visit", -1, "2026-01-01", None);
    assert!(matches!(
        PriceList::new(gbp(0).currency(), vec![negative]),
        Err(Error::Invalid { .. })
    ));
}

#[test]
fn eligibility_says_unknown_when_evidence_is_missing() {
    let on = day("2026-03-02");
    assert_eq!(insured().eligibility(on), Eligibility::Eligible);
    let nothing = Coverage {
        status: None,
        valid_from: None,
        ..insured()
    };
    assert_eq!(
        nothing.eligibility(on),
        Eligibility::Unknown(vec![MissingEvidence::Status, MissingEvidence::ValidFrom])
    );
    // Known evidence against the cover outranks what is missing.
    assert_eq!(
        nothing.eligibility(day("2027-01-01")),
        Eligibility::NotEligible(IneligibleReason::Ended)
    );
    assert_eq!(
        insured().eligibility(day("2025-12-31")),
        Eligibility::NotEligible(IneligibleReason::NotStarted)
    );
    for (status, reason) in [
        (CoverageStatus::Suspended, IneligibleReason::Suspended),
        (CoverageStatus::Cancelled, IneligibleReason::Cancelled),
    ] {
        let cover = Coverage {
            status: Some(status),
            ..insured()
        };
        assert_eq!(cover.eligibility(on), Eligibility::NotEligible(reason));
    }
    // The first and the last day both count.
    assert_eq!(
        insured().eligibility(day("2026-01-01")),
        Eligibility::Eligible
    );
    assert_eq!(
        insured().eligibility(day("2026-12-31")),
        Eligibility::Eligible
    );
    let own = Coverage {
        payer: Payer::SelfPay,
        ..nothing
    };
    assert_eq!(own.eligibility(on), Eligibility::Eligible);
}

#[test]
fn a_price_list_read_from_json_is_checked_like_any_other() {
    let read = |minor: i64, currency: &str| {
        let mut json =
            serde_json::to_value(list(vec![price("visit", 1, "2026-01-01", None)])).unwrap();
        json["prices"][0]["unit"] = serde_json::to_value(gbp(minor)).unwrap();
        json["currency"] = currency.into();
        serde_json::from_value::<PriceList>(json)
    };
    let good = read(5, "GBP").unwrap();
    assert_eq!(good.currency().to_string(), "GBP");
    assert!(read(-1, "GBP").is_err(), "a price below zero");
    assert!(read(5, "USD").is_err(), "a price in another currency");
    assert!(read(5, "gbp").is_err(), "not a currency");
}
