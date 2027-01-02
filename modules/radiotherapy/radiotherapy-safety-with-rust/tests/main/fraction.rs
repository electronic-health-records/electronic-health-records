use radiotherapy_safety::fraction::{Given, Next, Plan, So, next};

// Invented: three treatments, 100 seconds apart, to plan "v2".
fn plan() -> Plan {
    Plan {
        by: "A".into(),
        version: "v2".into(),
        treatments: 3,
        least_gap_seconds: 100,
    }
}

fn whole(at_unix: i64) -> Given {
    Given {
        at_unix: Some(at_unix),
        whole: Some(true),
    }
}

fn of(given: &[Given], now: i64) -> Next {
    next(&So::These(given.to_vec()), "v2", &plan(), now)
}

fn none() -> So {
    So::None { by: "A".into() }
}

#[test]
fn the_next_is_counted_and_there_is_none_after_the_last() {
    assert_eq!(next(&none(), " v2", &plan(), 1000), Next::Number(1));
    assert_eq!(of(&[whole(100)], 1000), Next::Number(2));
    assert_eq!(of(&[whole(300), whole(100)], 1000), Next::Number(3));
    let three = [whole(100), whole(300), whole(500)];
    assert_eq!(of(&three, 1000), Next::Complete);
    // Complete, whatever else is not known or is wrong.
    let unsure = vec![
        Given {
            at_unix: None,
            whole: None
        };
        4
    ];
    assert_eq!(
        next(&So::These(unsure), "v1", &plan(), 1000),
        Next::Complete
    );
}

#[test]
fn it_may_not_come_too_soon() {
    assert_eq!(of(&[whole(901)], 1000), Next::TooSoon { until_unix: 1001 });
    assert_eq!(of(&[whole(900)], 1000), Next::Number(2));
    // One whose time nobody knows does not hide it, nor is it passed over.
    let unknown = Given {
        at_unix: None,
        whole: Some(true),
    };
    assert_eq!(
        of(&[unknown.clone(), whole(950)], 1000),
        Next::TooSoon { until_unix: 1050 }
    );
    assert_eq!(of(&[unknown, whole(100)], 1000), Next::Unknown);
    assert_eq!(of(&[whole(i64::MAX)], 1000), Next::Unknown);
}

#[test]
fn another_plan_or_one_that_was_broken_off_needs_somebody() {
    assert_eq!(next(&none(), "v1", &plan(), 1000), Next::AnotherPlan);
    assert_eq!(next(&none(), "unknown", &plan(), 1000), Next::Unknown);
    let broken = Given {
        at_unix: Some(100),
        whole: Some(false),
    };
    assert_eq!(of(&[broken], 1000), Next::BrokenOff);
    let not_known = Given {
        at_unix: Some(100),
        whole: None,
    };
    assert_eq!(of(&[not_known], 1000), Next::Unknown);
}

#[test]
fn what_nobody_looked_at_or_prescribed_is_unknown() {
    for so in [So::NotAsked, So::None { by: "?".into() }, So::These(vec![])] {
        assert_eq!(next(&so, "v2", &plan(), 1000), Next::Unknown, "{so:?}");
    }
    for bad in [
        Plan {
            by: "n/a".into(),
            ..plan()
        },
        Plan {
            version: String::new(),
            ..plan()
        },
        Plan {
            treatments: 0,
            ..plan()
        },
        Plan {
            least_gap_seconds: -1,
            ..plan()
        },
    ] {
        assert_eq!(next(&none(), "v2", &bad, 1000), Next::Unknown, "{bad:?}");
    }
    let at_once = Plan {
        least_gap_seconds: 0,
        ..plan()
    };
    assert_eq!(
        next(&So::These(vec![whole(1000)]), "v2", &at_once, 1000),
        Next::Number(2)
    );
}

#[test]
fn a_course_with_a_broken_off_treatment_is_not_said_to_be_complete() {
    let mut short = whole(500);
    short.whole = Some(false);
    assert_eq!(of(&[whole(100), whole(300), short], 1000), Next::BrokenOff);
}
