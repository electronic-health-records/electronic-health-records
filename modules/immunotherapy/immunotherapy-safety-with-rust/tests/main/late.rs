use immunotherapy_safety::late::{Had, Late, Rule, late};

// Invented: up to 100 seconds after the last dose.
fn rule() -> Rule {
    Rule {
        source: "test".into(),
        within_seconds: 100,
    }
}

fn doses(first_unix: Option<i64>, last_unix: Option<i64>) -> Had {
    Had::Doses {
        first_unix,
        last_unix,
    }
}

fn of(began: i64) -> Late {
    late(Some(began), &doses(Some(1000), Some(2000)), &rule())
}

#[test]
fn a_symptom_can_come_long_after_the_last_dose() {
    for (began, expected) in [
        (999, Late::BeganBefore),
        (1000, Late::MayBeDue),
        (1500, Late::MayBeDue),
        (2000, Late::MayBeDue),
        (2100, Late::MayBeDue),
        (2101, Late::LongAfter),
    ] {
        assert_eq!(of(began), expected, "{began}");
    }
}

#[test]
fn one_dose_is_the_first_and_the_last() {
    let one = doses(Some(1000), Some(1000));
    assert_eq!(late(Some(1050), &one, &rule()), Late::MayBeDue);
}

#[test]
fn a_dose_whose_time_nobody_knows_is_never_no() {
    let no_first = doses(None, Some(2000));
    assert_eq!(late(Some(2050), &no_first, &rule()), Late::MayBeDue);
    assert_eq!(late(Some(2000), &no_first, &rule()), Late::MayBeDue);
    assert_eq!(late(Some(2101), &no_first, &rule()), Late::LongAfter);
    // It may have begun before the first.
    assert_eq!(late(Some(1999), &no_first, &rule()), Late::Unknown);
    let no_last = doses(Some(1000), None);
    assert_eq!(late(Some(999), &no_last, &rule()), Late::BeganBefore);
    assert_eq!(late(Some(9999), &no_last, &rule()), Late::Unknown);
    assert_eq!(late(Some(2050), &doses(None, None), &rule()), Late::Unknown);
    assert_eq!(
        late(None, &doses(Some(1000), Some(2000)), &rule()),
        Late::Unknown
    );
    assert_eq!(
        late(Some(2050), &doses(Some(2001), Some(2000)), &rule()),
        Late::Unknown
    );
    assert_eq!(
        late(Some(i64::MAX), &doses(None, Some(-1)), &rule()),
        Late::Unknown
    );
}

#[test]
fn never_is_said_only_by_somebody() {
    assert_eq!(
        late(None, &Had::Never { by: "A".into() }, &rule()),
        Late::NeverHad
    );
    for had in [
        Had::NotAsked,
        Had::Never {
            by: "unknown".into(),
        },
    ] {
        assert_eq!(late(Some(1500), &had, &rule()), Late::Unknown, "{had:?}");
    }
}

#[test]
fn a_rule_that_makes_no_sense_is_unknown() {
    for bad in [
        Rule {
            source: "?".into(),
            ..rule()
        },
        Rule {
            within_seconds: 0,
            ..rule()
        },
    ] {
        assert_eq!(
            late(Some(1500), &doses(Some(1000), Some(2000)), &bad),
            Late::Unknown,
            "{bad:?}"
        );
    }
}

#[test]
fn a_symptom_soon_after_the_first_dose_may_be_due_whatever_the_last_one_was() {
    let no_last = doses(Some(1000), None);
    assert_eq!(late(Some(1050), &no_last, &rule()), Late::MayBeDue);
    assert_eq!(late(Some(1100), &no_last, &rule()), Late::MayBeDue);
    assert_eq!(late(Some(1101), &no_last, &rule()), Late::Unknown);
}
