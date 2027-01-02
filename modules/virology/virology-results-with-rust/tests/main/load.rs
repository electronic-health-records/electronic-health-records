use virology_results::load::{Change, Load, Taken, change};

fn taken(load: Load) -> Taken {
    Taken {
        load: Some(load),
        unit: "copies".into(),
        test: "t".into(),
    }
}

fn of(a: Load, b: Load) -> Change {
    change(&taken(a), &taken(b), 1.0)
}

fn none(c: &Change) -> bool {
    matches!(c, Change::NotComparable { .. })
}

#[test]
fn a_change_of_a_power_of_ten() {
    assert_eq!(of(Load::Is(1000.0), Load::Is(100.0)), Change::Fell);
    assert_eq!(of(Load::Is(100.0), Load::Is(1000.0)), Change::Rose);
    assert_eq!(of(Load::Is(1000.0), Load::Is(101.0)), Change::Little);
    assert_eq!(of(Load::Is(101.0), Load::Is(1000.0)), Change::Little);
    assert_eq!(of(Load::Is(50.0), Load::Is(50.0)), Change::Little);
}

#[test]
fn under_the_limit_is_not_zero() {
    assert_eq!(of(Load::Under(20.0), Load::Under(20.0)), Change::BothUnder);
    assert_eq!(of(Load::Is(1000.0), Load::Under(20.0)), Change::Fell);
    assert_eq!(of(Load::Under(20.0), Load::Is(1000.0)), Change::Rose);
    assert!(none(&of(Load::Is(50.0), Load::Under(20.0))));
    assert!(none(&of(Load::Under(20.0), Load::Is(50.0))));
}

#[test]
fn over_the_limit_is_not_the_limit() {
    assert_eq!(of(Load::Is(10.0), Load::Over(1000.0)), Change::Rose);
    assert_eq!(of(Load::Over(1000.0), Load::Is(10.0)), Change::Fell);
    assert!(none(&of(Load::Is(900.0), Load::Over(1000.0))));
    assert!(none(&of(Load::Over(1000.0), Load::Over(1000.0))));
}

#[test]
fn what_cannot_be_compared() {
    let a = taken(Load::Is(1000.0));
    let b = taken(Load::Is(10.0));
    assert!(none(&change(
        &a,
        &Taken {
            load: None,
            ..b.clone()
        },
        1.0
    )));
    assert!(none(&change(
        &Taken {
            load: None,
            ..a.clone()
        },
        &b,
        1.0
    )));
    assert!(none(&change(
        &a,
        &Taken {
            unit: "other".into(),
            ..b.clone()
        },
        1.0
    )));
    assert!(none(&change(
        &a,
        &Taken {
            test: "other".into(),
            ..b.clone()
        },
        1.0
    )));
    for least in [0.0, -1.0, f64::NAN] {
        assert!(none(&change(&a, &b, least)));
    }
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(none(&of(Load::Is(bad), Load::Is(10.0))), "{bad}");
        assert!(none(&of(Load::Is(10.0), Load::Under(bad))), "{bad}");
    }
}

#[test]
fn a_change_of_exactly_the_least_counts_whatever_the_numbers() {
    for (a, b) in [(40.0, 4.0), (120.0, 12.0), (70.0, 7.0)] {
        assert_eq!(of(Load::Is(a), Load::Is(b)), Change::Fell, "{a} to {b}");
        assert_eq!(of(Load::Is(b), Load::Is(a)), Change::Rose, "{b} to {a}");
    }
    assert_eq!(of(Load::Is(40.0), Load::Is(4.01)), Change::Little);
}

#[test]
fn loads_with_no_unit_or_no_test_named_are_not_compared() {
    for word in ["", " ", "unknown"] {
        for blank_unit in [true, false] {
            let mut a = taken(Load::Is(1000.0));
            let mut b = taken(Load::Is(10.0));
            for t in [&mut a, &mut b] {
                if blank_unit {
                    t.unit = word.into();
                } else {
                    t.test = word.into();
                }
            }
            assert!(none(&change(&a, &b, 1.0)), "{word:?} {blank_unit}");
        }
    }
}
