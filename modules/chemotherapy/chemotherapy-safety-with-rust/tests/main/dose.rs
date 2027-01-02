use chemotherapy_safety::dose::{Basis, Dose, Lowered, Measure, dose};

// Invented: 10 for each unit, within 5 percent, and a measure that lasts 100 seconds.
fn basis() -> Basis {
    Basis {
        source: "test".into(),
        for_one_unit: 10.0,
        most: None,
        tolerance_percent: 5.0,
        measure_lasts_seconds: 100,
    }
}

const TWO: Measure = Measure {
    value: 2.0,
    at_unix: 1000,
};

fn of(ordered: f64, basis: &Basis) -> Dose {
    dose(Some(ordered), Some(&TWO), None, basis, 1000)
}

fn unknown(d: &Dose) -> bool {
    matches!(d, Dose::Unknown { .. })
}

#[test]
fn an_order_agrees_up_to_the_tolerance() {
    let expected = 20.0;
    for (ordered, answer) in [
        (20.0, Dose::Agrees { expected }),
        (21.0, Dose::Agrees { expected }),
        (21.1, Dose::TooHigh { expected }),
        (200.0, Dose::TooHigh { expected }),
        (19.0, Dose::Agrees { expected }),
        (18.9, Dose::TooLow { expected }),
    ] {
        assert_eq!(of(ordered, &basis()), answer, "{ordered}");
    }
    let exact = Basis {
        tolerance_percent: 0.0,
        ..basis()
    };
    assert_eq!(of(20.0, &exact), Dose::Agrees { expected });
}

#[test]
fn the_most_at_once_is_a_ceiling() {
    let most = Basis {
        most: Some(15.0),
        ..basis()
    };
    assert_eq!(of(15.0, &most), Dose::Agrees { expected: 15.0 });
    assert_eq!(of(20.0, &most), Dose::TooHigh { expected: 15.0 });
    let high = Basis {
        most: Some(30.0),
        ..basis()
    };
    assert_eq!(of(20.0, &high), Dose::Agrees { expected: 20.0 });
}

#[test]
fn a_dose_lowered_on_purpose_says_why() {
    let lower = |to_percent, reason: &str| {
        let l = Lowered {
            to_percent,
            reason: reason.into(),
        };
        dose(Some(15.0), Some(&TWO), Some(&l), &basis(), 1000)
    };
    assert_eq!(lower(75.0, "kidneys"), Dose::Agrees { expected: 15.0 });
    assert_eq!(lower(50.0, "kidneys"), Dose::TooHigh { expected: 10.0 });
    for (to, reason) in [
        (75.0, "unknown"),
        (0.0, "a"),
        (100.0, "a"),
        (120.0, "a"),
        (f64::NAN, "a"),
    ] {
        assert!(unknown(&lower(to, reason)), "{to} {reason}");
    }
}

#[test]
fn an_old_measure_or_none_is_unknown() {
    let of = |m: Option<&Measure>, now| dose(Some(20.0), m, None, &basis(), now);
    assert_eq!(of(Some(&TWO), 1100), Dose::Agrees { expected: 20.0 });
    for now in [1101, 999, i64::MIN] {
        assert!(unknown(&of(Some(&TWO), now)), "{now}");
    }
    assert!(unknown(&of(None, 1000)));
    for value in [0.0, -2.0, f64::NAN, f64::INFINITY] {
        assert!(
            unknown(&of(
                Some(&Measure {
                    value,
                    at_unix: 1000
                }),
                1000
            )),
            "{value}"
        );
    }
}

#[test]
fn an_order_or_a_protocol_that_makes_no_sense_is_unknown() {
    // A tolerance that is too large a number to work out does not let every order pass.
    let huge = Basis {
        for_one_unit: 1e307,
        most: Some(1e307),
        tolerance_percent: 50.0,
        ..basis()
    };
    assert!(unknown(&of(1.0, &huge)));
    assert!(unknown(&dose(None, Some(&TWO), None, &basis(), 1000)));
    for ordered in [0.0, -20.0, f64::NAN] {
        assert!(unknown(&of(ordered, &basis())), "{ordered}");
    }
    for bad in [
        Basis {
            source: "n/a".into(),
            ..basis()
        },
        Basis {
            for_one_unit: 0.0,
            ..basis()
        },
        Basis {
            for_one_unit: f64::MAX,
            ..basis()
        },
        Basis {
            most: Some(0.0),
            ..basis()
        },
        Basis {
            tolerance_percent: -1.0,
            ..basis()
        },
        Basis {
            tolerance_percent: 100.0,
            ..basis()
        },
        Basis {
            tolerance_percent: f64::NAN,
            ..basis()
        },
    ] {
        assert!(unknown(&of(20.0, &bad)), "{bad:?}");
    }
}

#[test]
fn an_order_exactly_on_the_tolerance_agrees_whatever_binary_makes_of_the_numbers() {
    let measure = Measure {
        value: 1.1,
        at_unix: 1000,
    };
    for (tolerance, ordered) in [(0.0, 110.0), (5.0, 104.5), (5.0, 115.5)] {
        let basis = Basis {
            for_one_unit: 100.0,
            tolerance_percent: tolerance,
            ..basis()
        };
        assert_eq!(
            dose(Some(ordered), Some(&measure), None, &basis, 1000),
            Dose::Agrees { expected: 110.0 },
            "{tolerance} {ordered}"
        );
    }
}
