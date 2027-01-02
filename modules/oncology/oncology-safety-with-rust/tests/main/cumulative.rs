use oncology_safety::cumulative::{Course, History, Lifetime, Total, total};

// An invented agent and an invented limit.
fn lifetime() -> Lifetime {
    Lifetime {
        agent: "agent".into(),
        limit: 100.0,
        unit: "u".into(),
        source: "invented for this test".into(),
    }
}

fn course(dose: Option<f64>) -> Course {
    Course {
        agent: "agent".into(),
        dose,
        unit: "u".into(),
    }
}

fn whole() -> History {
    History::Whole {
        by: "somebody".into(),
    }
}

fn is_unknown(t: &Total) -> bool {
    matches!(t, Total::Unknown { .. })
}

#[test]
fn the_edge_of_the_limit() {
    let at = |next| total(&whole(), &[course(Some(50.0))], next, &lifetime());
    assert_eq!(
        at(50.0),
        Total::Within {
            total: 100.0,
            left: 0.0
        }
    );
    assert_eq!(
        at(25.0),
        Total::Within {
            total: 75.0,
            left: 25.0
        }
    );
    assert_eq!(at(51.0), Total::Over { at_least: 101.0 });
}

#[test]
fn a_history_nobody_established_is_never_within() {
    assert!(is_unknown(&total(
        &History::MayBeMissing,
        &[],
        1.0,
        &lifetime()
    )));
    assert!(is_unknown(&total(
        &History::Whole { by: " ".into() },
        &[],
        1.0,
        &lifetime()
    )));
    assert_eq!(
        total(&whole(), &[], 1.0, &lifetime()),
        Total::Within {
            total: 1.0,
            left: 99.0
        }
    );
}

#[test]
fn over_is_over_even_when_the_history_may_be_missing() {
    let courses = [course(Some(100.0)), course(None)];
    assert_eq!(
        total(&History::MayBeMissing, &courses, 1.0, &lifetime()),
        Total::Over { at_least: 101.0 }
    );
    let huge = [course(Some(f64::MAX)), course(Some(f64::MAX))];
    assert!(matches!(
        total(&whole(), &huge, 1.0, &lifetime()),
        Total::Over { .. }
    ));
}

#[test]
fn a_dose_nobody_knows_is_not_a_zero() {
    for dose in [None, Some(0.0), Some(-1.0), Some(f64::NAN)] {
        assert!(
            is_unknown(&total(&whole(), &[course(dose)], 1.0, &lifetime())),
            "{dose:?}"
        );
    }
}

#[test]
fn another_agent_or_unit_is_not_left_out_in_silence() {
    let agent = Course {
        agent: "another".into(),
        ..course(Some(1.0))
    };
    let unit = Course {
        unit: "v".into(),
        ..course(Some(1.0))
    };
    assert!(is_unknown(&total(&whole(), &[agent], 1.0, &lifetime())));
    assert!(is_unknown(&total(&whole(), &[unit], 1.0, &lifetime())));
}

#[test]
fn a_limit_or_a_next_dose_that_cannot_be_used() {
    assert!(is_unknown(&total(&whole(), &[], 0.0, &lifetime())));
    assert!(is_unknown(&total(
        &whole(),
        &[],
        1.0,
        &Lifetime {
            source: " ".into(),
            ..lifetime()
        }
    )));
    assert!(is_unknown(&total(
        &whole(),
        &[],
        1.0,
        &Lifetime {
            limit: f64::NAN,
            ..lifetime()
        }
    )));
}

#[test]
fn a_total_exactly_on_the_limit_in_decimals_is_within() {
    let lifetime = Lifetime {
        limit: 50.4,
        ..lifetime()
    };
    let add = |next| total(&whole(), &[course(Some(30.6))], next, &lifetime);
    assert_eq!(
        add(19.8),
        Total::Within {
            total: 50.4,
            left: 0.0
        }
    );
    assert_eq!(add(19.9), Total::Over { at_least: 50.5 });
}

#[test]
fn an_agent_is_the_same_whatever_its_capitals() {
    let mut given = course(Some(440.0));
    given.agent = " Agent ".into();
    let mut limit = lifetime();
    limit.limit = 450.0;
    let answer = total(&whole(), &[given], 50.0, &limit);
    assert!(matches!(answer, Total::Over { .. }), "{answer:?}");
}

#[test]
fn a_word_for_nothing_is_no_source_and_established_no_history() {
    let unnamed = History::Whole {
        by: "unknown".into(),
    };
    assert!(is_unknown(&total(&unnamed, &[], 1.0, &lifetime())));
    let unsourced = Lifetime {
        source: "N/A".into(),
        ..lifetime()
    };
    assert!(is_unknown(&total(&whole(), &[], 1.0, &unsourced)));
}
