use nutrition_safety::weight::{Change, How, Limits, Reading, change};

fn at(kg: Option<f64>, day: i64) -> Reading {
    Reading {
        kg,
        day,
        how: How::Measured,
    }
}

/// Invented limits.
fn limits() -> Limits {
    Limits {
        min_kg: 10.0,
        max_kg: 200.0,
        max_change_percent: 50.0,
        source: "test".into(),
    }
}

fn from_to(before: f64, after: f64) -> Change {
    change(&at(Some(before), 1), &at(Some(after), 11), &limits())
}

#[test]
fn a_loss_is_below_zero_and_a_gain_above() {
    let c = |percent| Change::Changed {
        percent,
        days: 10,
        estimated: false,
    };
    assert_eq!(from_to(80.0, 60.0), c(-25.0));
    assert_eq!(from_to(80.0, 100.0), c(25.0));
    assert_eq!(from_to(80.0, 80.0), c(0.0));
}

#[test]
fn a_missing_weight_is_unknown_never_no_change() {
    for (a, b) in [(None, Some(80.0)), (Some(80.0), None), (None, None)] {
        assert!(matches!(
            change(&at(a, 1), &at(b, 11), &limits()),
            Change::Unknown { .. }
        ));
    }
}

#[test]
fn an_estimate_is_said_to_be_one_and_so_is_a_weight_with_no_method() {
    for how in [How::Estimated, How::NotRecorded] {
        let mut a = at(Some(80.0), 1);
        a.how = how;
        let b = at(Some(80.0), 11);
        for (first, second) in [(&a, &b), (&b, &a)] {
            let (mut first, mut second) = (first.clone(), second.clone());
            (first.day, second.day) = (1, 11);
            assert!(matches!(
                change(&first, &second, &limits()),
                Change::Changed {
                    estimated: true,
                    ..
                }
            ));
        }
    }
}

#[test]
fn a_weight_out_of_range_is_checked_and_never_worked_with() {
    for bad in [9.9, 200.1, 0.0, -5.0, f64::NAN, f64::INFINITY] {
        assert!(matches!(from_to(bad, 80.0), Change::Check { .. }));
        assert!(matches!(from_to(80.0, bad), Change::Check { .. }));
    }
}

#[test]
fn a_change_too_large_to_believe_is_checked_at_the_edge() {
    assert!(matches!(from_to(80.0, 40.0), Change::Changed { .. }));
    assert!(matches!(from_to(80.0, 39.0), Change::Check { .. }));
    assert!(matches!(from_to(80.0, 121.0), Change::Check { .. }));
}

#[test]
fn weights_on_one_day_or_out_of_order_are_unknown() {
    let w = |day| at(Some(80.0), day);
    for (a, b) in [(1, 1), (2, 1), (i64::MIN, i64::MAX)] {
        assert!(matches!(
            change(&w(a), &w(b), &limits()),
            Change::Unknown { .. }
        ));
    }
}

#[test]
fn limits_that_make_no_sense_are_unknown() {
    let with = |edit: &dyn Fn(&mut Limits)| {
        let mut l = limits();
        edit(&mut l);
        let c = change(&at(Some(80.0), 1), &at(Some(80.0), 11), &l);
        matches!(c, Change::Unknown { .. })
    };
    assert!(with(&|l| l.source = " ".into()));
    assert!(with(&|l| l.min_kg = 0.0));
    assert!(with(&|l| l.max_kg = f64::NAN));
    assert!(with(&|l| l.min_kg = 201.0));
    assert!(with(&|l| l.max_change_percent = f64::INFINITY));
}

#[test]
fn a_range_of_one_weight_can_be_used() {
    let one = Limits {
        min_kg: 80.0,
        max_kg: 80.0,
        ..limits()
    };
    let same = change(&at(Some(80.0), 1), &at(Some(80.0), 11), &one);
    assert!(matches!(same, Change::Changed { .. }));
}

#[test]
fn a_percentage_that_is_exact_in_decimals_is_exact() {
    for (before, after, percent) in [
        (62.0, 58.9, -5.0),
        (61.0, 54.9, -10.0),
        (58.0, 46.4, -20.0),
        (80.4, 88.44, 10.0),
    ] {
        assert_eq!(
            from_to(before, after),
            Change::Changed {
                percent,
                days: 10,
                estimated: false
            },
            "{before} to {after}"
        );
    }
}

#[test]
fn a_word_for_nothing_is_no_source_for_the_limits() {
    let unsourced = Limits {
        source: "N/A".into(),
        ..limits()
    };
    let got = change(&at(Some(80.0), 1), &at(Some(80.0), 11), &unsourced);
    assert!(matches!(got, Change::Unknown { .. }), "{got:?}");
}
