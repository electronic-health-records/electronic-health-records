use neonatology_safety::age::{Age, Rule, age};

// Invented: full term is 100 days, below 90 is short, corrected until 50 days after birth.
fn rule() -> Rule {
    Rule {
        source: "test".into(),
        short_below_days: 90,
        full_term_days: 100,
        least_days: 60,
        greatest_days: 120,
        correct_until_days: 50,
    }
}

fn of(pregnancy: u32, since_birth: u32) -> Age {
    age(Some(pregnancy), since_birth, &rule())
}

#[test]
fn a_baby_born_early_is_younger_than_the_days_since_birth() {
    assert_eq!(of(80, 30), Age::Corrected { days: 10 });
    assert_eq!(of(80, 5), Age::Corrected { days: -15 });
    assert_eq!(of(89, 49), Age::Corrected { days: 38 });
    assert_eq!(of(90, 30), Age::SinceBirth { days: 30 });
}

#[test]
fn from_the_age_the_caller_says_nothing_is_corrected() {
    assert_eq!(of(80, 50), Age::SinceBirth { days: 50 });
    assert_eq!(age(None, 50, &rule()), Age::SinceBirth { days: 50 });
}

#[test]
fn a_length_that_nobody_knows_is_never_full_term() {
    assert_eq!(age(None, 49, &rule()), Age::Unknown);
    assert_eq!(of(59, 10), Age::Unknown);
    assert_eq!(of(60, 40), Age::Corrected { days: 0 });
    assert_eq!(of(120, 10), Age::SinceBirth { days: 10 });
    assert_eq!(of(121, 10), Age::Unknown);
}

#[test]
fn a_rule_that_makes_no_sense_is_unknown() {
    let none = Rule {
        source: "unknown".into(),
        ..rule()
    };
    assert_eq!(age(Some(80), 30, &none), Age::Unknown);
    let with = |short_below_days| Rule {
        short_below_days,
        ..rule()
    };
    assert_eq!(age(Some(80), 30, &with(101)), Age::Unknown);
    assert_eq!(age(Some(80), 30, &with(100)), Age::Corrected { days: 10 });
}
