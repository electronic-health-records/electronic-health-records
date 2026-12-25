use rheumatology_safety::spacing::{Dose, Order, Rule, Taken, dose, order};

// Invented: at least 100 seconds between two doses.
fn rule() -> Rule {
    Rule {
        source: "test".into(),
        least_gap_seconds: 100,
    }
}

fn of(times: &[Option<i64>]) -> Dose {
    dose(&Taken::At(times.to_vec()), &rule(), 1000)
}

fn soon(until_unix: i64) -> Dose {
    Dose::TooSoon {
        until_unix: Some(until_unix),
    }
}

#[test]
fn an_order_that_is_too_often_is_told() {
    assert_eq!(order(Some(99), &rule()), Order::TooOften);
    assert_eq!(order(Some(100), &rule()), Order::FarEnoughApart);
    for says_nothing in [None, Some(0), Some(-1)] {
        assert_eq!(order(says_nothing, &rule()), Order::Unknown);
    }
}

#[test]
fn a_dose_is_too_soon_until_the_gap_has_passed() {
    assert_eq!(of(&[Some(901)]), soon(1001));
    assert_eq!(of(&[Some(900)]), Dose::GapPassed);
    assert_eq!(of(&[Some(1000), Some(100)]), soon(1100));
    assert_eq!(of(&[Some(100), Some(950)]), soon(1050));
}

#[test]
fn what_nobody_knows_is_unknown() {
    let never = |by: &str| dose(&Taken::Never { by: by.into() }, &rule(), 1000);
    assert_eq!(dose(&Taken::NotAsked, &rule(), 1000), Dose::Unknown);
    assert_eq!(never("N/A"), Dose::Unknown);
    assert_eq!(never("ann"), Dose::GapPassed);
    assert_eq!(of(&[]), Dose::Unknown);
    assert_eq!(of(&[None]), Dose::Unknown);
    assert_eq!(of(&[Some(100), None]), Dose::Unknown);
    assert_eq!(of(&[Some(100), Some(1001)]), Dose::Unknown);
    // A known one that is too recent is told, with no end.
    let soon = Dose::TooSoon { until_unix: None };
    assert_eq!(of(&[None, Some(950)]), soon);
}

#[test]
fn a_rule_that_makes_no_sense_is_unknown() {
    let taken = Taken::At(vec![Some(100)]);
    for (source, least_gap_seconds) in [("unknown", 100), ("test", 0)] {
        let r = Rule {
            source: source.into(),
            least_gap_seconds,
        };
        assert_eq!(order(Some(500), &r), Order::Unknown);
        assert_eq!(dose(&taken, &r, 1000), Dose::Unknown);
    }
    let endless = Rule {
        least_gap_seconds: i64::MAX,
        ..rule()
    };
    let soon = Dose::TooSoon { until_unix: None };
    assert_eq!(dose(&taken, &endless, 1000), soon);
}
