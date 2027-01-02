use laboratory_results::delta::{Delta, Prior, Rule, delta};

fn rule() -> Rule {
    Rule {
        unit: "u".into(),
        max_change: 10.0,
        window_seconds: 3600,
        source: "test".into(),
    }
}

fn prior(value: f64, at: i64) -> Prior {
    Prior {
        value,
        unit: "u".into(),
        taken_unix: at,
    }
}

#[test]
fn the_size_edge_is_within_and_just_over_is_exceeded() {
    assert_eq!(
        delta(&prior(50.0, 0), 60.0, "u", 100, &rule()),
        Delta::Within
    );
    assert_eq!(
        delta(&prior(50.0, 0), 40.0, "u", 100, &rule()),
        Delta::Within
    );
    assert!(matches!(
        delta(&prior(50.0, 0), 60.1, "u", 100, &rule()),
        Delta::Exceeded { .. }
    ));
    assert!(matches!(
        delta(&prior(50.0, 0), 39.9, "u", 100, &rule()),
        Delta::Exceeded { .. }
    ));
}

#[test]
fn the_window_edge_applies_and_one_second_more_does_not() {
    assert_eq!(
        delta(&prior(50.0, 0), 55.0, "u", 3600, &rule()),
        Delta::Within
    );
    assert!(matches!(
        delta(&prior(50.0, 0), 55.0, "u", 3601, &rule()),
        Delta::NotComparable { .. }
    ));
}

#[test]
fn a_prior_that_is_not_before_is_not_comparable() {
    for now in [0, -5] {
        assert!(matches!(
            delta(&prior(50.0, 0), 55.0, "u", now, &rule()),
            Delta::NotComparable { .. }
        ));
    }
}

#[test]
fn a_different_unit_is_not_comparable_and_never_within() {
    assert!(matches!(
        delta(&prior(50.0, 0), 55.0, "mg", 100, &rule()),
        Delta::NotComparable { .. }
    ));
    let mut p = prior(50.0, 0);
    p.unit = "mg".into();
    assert!(matches!(
        delta(&p, 55.0, "u", 100, &rule()),
        Delta::NotComparable { .. }
    ));
}

#[test]
fn numbers_that_are_not_numbers_are_not_comparable() {
    assert!(matches!(
        delta(&prior(f64::NAN, 0), 55.0, "u", 100, &rule()),
        Delta::NotComparable { .. }
    ));
    assert!(matches!(
        delta(&prior(50.0, 0), f64::INFINITY, "u", 100, &rule()),
        Delta::NotComparable { .. }
    ));
    let mut r = rule();
    r.max_change = -1.0;
    assert!(matches!(
        delta(&prior(50.0, 0), 55.0, "u", 100, &r),
        Delta::NotComparable { .. }
    ));
}

#[test]
fn times_that_overflow_are_not_comparable() {
    assert!(matches!(
        delta(&prior(50.0, i64::MIN), 55.0, "u", i64::MAX, &rule()),
        Delta::NotComparable { .. }
    ));
}

#[test]
fn a_rule_that_allows_no_change_can_be_used() {
    let none = Rule {
        max_change: 0.0,
        ..rule()
    };
    assert_eq!(delta(&prior(50.0, 0), 50.0, "u", 100, &none), Delta::Within);
    assert!(matches!(
        delta(&prior(50.0, 0), 50.1, "u", 100, &none),
        Delta::Exceeded { .. }
    ));
}

#[test]
fn a_change_exactly_the_most_in_decimals_is_within() {
    let rule = Rule {
        max_change: 0.3,
        ..rule()
    };
    let from = |a, b| delta(&prior(a, 0), b, "u", 100, &rule);
    for (a, b) in [
        (4.1, 4.4),
        (4.4, 4.1),
        (-0.1, 0.2),
        (0.2, -0.1),
        (-4.4, -4.1),
    ] {
        assert_eq!(from(a, b), Delta::Within, "{a} to {b}");
    }
    assert!(matches!(from(4.1, 4.5), Delta::Exceeded { .. }));
    assert!(matches!(from(-0.2, 0.2), Delta::Exceeded { .. }));
}
