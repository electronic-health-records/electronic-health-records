use laboratory_results::interpret::{Flag, Measurement, Range, interpret};

fn range() -> Range {
    // A made-up range for the tests: not a real analyte.
    Range {
        unit: "u".into(),
        low: Some(10.0),
        high: Some(20.0),
        critical_low: Some(5.0),
        critical_high: Some(30.0),
        source: "test".into(),
    }
}

fn m(value: Option<f64>, unit: &str) -> Measurement {
    Measurement {
        value,
        unit: unit.into(),
    }
}

fn flag(v: f64) -> Flag {
    interpret(&m(Some(v), "u"), &range())
}

#[test]
fn both_edges_of_every_band() {
    assert_eq!(flag(10.0), Flag::Normal);
    assert_eq!(flag(9.99), Flag::Low);
    assert_eq!(flag(20.0), Flag::Normal);
    assert_eq!(flag(20.01), Flag::High);
    assert_eq!(flag(5.01), Flag::Low);
    assert_eq!(flag(5.0), Flag::CriticalLow);
    assert_eq!(flag(4.0), Flag::CriticalLow);
    assert_eq!(flag(29.99), Flag::High);
    assert_eq!(flag(30.0), Flag::CriticalHigh);
    assert_eq!(flag(31.0), Flag::CriticalHigh);
}

#[test]
fn no_value_is_unknown_never_normal() {
    assert!(matches!(
        interpret(&m(None, "u"), &range()),
        Flag::Unknown { .. }
    ));
}

#[test]
fn a_value_that_is_not_a_number_is_unknown() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(flag(bad), Flag::Unknown { .. }));
    }
}

#[test]
fn a_different_unit_is_unknown_and_nothing_is_converted() {
    assert!(matches!(
        interpret(&m(Some(15.0), "mg/dL"), &range()),
        Flag::Unknown { .. }
    ));
    assert_eq!(interpret(&m(Some(15.0), " u "), &range()), Flag::Normal);
}

#[test]
fn no_range_is_unknown_never_normal() {
    let none = Range {
        unit: "u".into(),
        low: None,
        high: None,
        critical_low: None,
        critical_high: None,
        source: "test".into(),
    };
    assert!(matches!(
        interpret(&m(Some(15.0), "u"), &none),
        Flag::Unknown { .. }
    ));
}

#[test]
fn critical_limits_alone_are_no_reference_range() {
    for (low, high) in [
        (Some(5.0), Some(30.0)),
        (Some(5.0), None),
        (None, Some(30.0)),
    ] {
        let r = Range {
            low: None,
            high: None,
            critical_low: low,
            critical_high: high,
            ..range()
        };
        let flag = |v| interpret(&m(Some(v), "u"), &r);
        assert!(
            matches!(flag(15.0), Flag::Unknown { .. }),
            "{low:?} {high:?}"
        );
        if low.is_some() {
            assert_eq!(flag(5.0), Flag::CriticalLow);
            assert!(matches!(flag(5.01), Flag::Unknown { .. }));
        }
        if high.is_some() {
            assert_eq!(flag(30.0), Flag::CriticalHigh);
            assert!(matches!(flag(29.99), Flag::Unknown { .. }));
        }
    }
}

#[test]
fn a_one_sided_range_still_flags_that_side() {
    let only_high = Range {
        unit: "u".into(),
        low: None,
        high: Some(20.0),
        critical_low: None,
        critical_high: None,
        source: "test".into(),
    };
    let only_low = Range {
        low: Some(10.0),
        high: None,
        ..only_high.clone()
    };
    for (r, v) in [
        (&only_high, -100.0),
        (&only_high, 20.0),
        (&only_low, 100.0),
        (&only_low, 10.0),
    ] {
        assert!(
            matches!(interpret(&m(Some(v), "u"), r), Flag::Unknown { reason } if !reason.is_empty())
        );
    }
    assert_eq!(interpret(&m(Some(9.0), "u"), &only_low), Flag::Low);
    assert_eq!(interpret(&m(Some(21.0), "u"), &only_high), Flag::High);
}

#[test]
fn a_range_out_of_order_or_not_finite_is_unknown() {
    let mut r = range();
    r.low = Some(25.0);
    assert!(matches!(
        interpret(&m(Some(15.0), "u"), &r),
        Flag::Unknown { .. }
    ));
    let mut r = range();
    r.critical_high = Some(f64::NAN);
    assert!(matches!(
        interpret(&m(Some(15.0), "u"), &r),
        Flag::Unknown { .. }
    ));
}

#[test]
fn a_negative_value_is_not_refused() {
    let r = Range {
        unit: "u".into(),
        low: Some(-2.0),
        high: Some(2.0),
        critical_low: None,
        critical_high: None,
        source: "test".into(),
    };
    assert_eq!(interpret(&m(Some(-3.0), "u"), &r), Flag::Low);
}

#[test]
fn it_round_trips_through_json() {
    let f = flag(31.0);
    let json = serde_json::to_string(&f).unwrap();
    assert_eq!(serde_json::from_str::<Flag>(&json).unwrap(), f);
}

#[test]
fn a_critical_limit_does_not_supply_a_missing_ordinary_limit() {
    let no_low = Range {
        low: None,
        ..range()
    };
    let no_high = Range {
        high: None,
        ..range()
    };
    for r in [no_low, no_high] {
        let flag = |v| interpret(&m(Some(v), "u"), &r);
        assert_eq!(flag(5.0), Flag::CriticalLow);
        assert_eq!(flag(30.0), Flag::CriticalHigh);
        assert!(matches!(flag(15.0), Flag::Unknown { .. }));
    }
}

#[test]
fn a_range_with_a_misspelt_limit_is_not_read_as_one_without_it() {
    let text = r#"{"unit":"mmol/L","low":3.0,"high":5.0,"criticalHigh":6.0,"source":"x"}"#;
    assert!(serde_json::from_str::<Range>(text).is_err());
}
