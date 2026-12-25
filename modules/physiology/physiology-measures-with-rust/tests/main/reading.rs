use physiology_measures::reading::{Limits, Reading, Use, check};

// Invented: a value from 10 to 20.
fn limits() -> Limits {
    Limits {
        source: "test".into(),
        unit: "u".into(),
        lowest: 10.0,
        highest: 20.0,
        fresh_seconds: 100,
    }
}

fn reading(value: f64) -> Reading {
    Reading {
        value: Some(value),
        unit: " u ".into(),
        at_unix: 900,
        by: "ann".into(),
    }
}

fn of(r: &Reading) -> Use {
    check(Some(r), &limits(), 1000)
}

fn to_check(u: &Use) -> bool {
    matches!(u, Use::Check { .. })
}

fn missing(u: &Use) -> bool {
    matches!(u, Use::Missing { .. })
}

#[test]
fn a_measurement_that_is_possible_and_of_now_is_usable() {
    for value in [10.0, 15.0, 20.0] {
        assert_eq!(of(&reading(value)), Use::Usable { value });
    }
}

#[test]
fn a_value_that_cannot_be_is_to_be_checked() {
    for value in [0.0, 9.5, 20.5, f64::NAN, f64::INFINITY] {
        assert!(to_check(&of(&reading(value))), "{value}");
    }
    let other_unit = Reading {
        unit: "v".into(),
        ..reading(15.0)
    };
    assert!(to_check(&of(&other_unit)));
    let nobody = Reading {
        by: "unknown".into(),
        ..reading(15.0)
    };
    assert!(to_check(&of(&nobody)));
}

#[test]
fn no_value_is_missing_never_zero() {
    assert!(missing(&check(None, &limits(), 1000)));
    let empty = Reading {
        value: None,
        ..reading(0.0)
    };
    assert!(missing(&of(&empty)));
}

#[test]
fn an_old_measurement_is_not_of_now() {
    let r = reading(15.0);
    assert_eq!(check(Some(&r), &limits(), 1001), Use::Old { at_unix: 900 });
    assert_eq!(check(Some(&r), &limits(), 900), Use::Usable { value: 15.0 });
    assert!(to_check(&check(Some(&r), &limits(), 899)));
    let long_ago = Reading {
        at_unix: i64::MIN,
        ..r
    };
    assert_eq!(of(&long_ago), Use::Old { at_unix: i64::MIN });
}

#[test]
fn limits_that_make_no_sense_are_no_limits() {
    let with = |change: &dyn Fn(&mut Limits)| {
        let mut l = limits();
        change(&mut l);
        missing(&check(Some(&reading(15.0)), &l, 1000))
    };
    assert!(!with(&|_| {}));
    assert!(with(&|l| l.source = "N/A".into()));
    assert!(with(&|l| l.unit = String::new()));
    assert!(with(&|l| l.lowest = f64::NEG_INFINITY));
    assert!(with(&|l| l.highest = f64::INFINITY));
    assert!(with(&|l| l.lowest = 20.0));
    assert!(with(&|l| l.fresh_seconds = 0));
}
