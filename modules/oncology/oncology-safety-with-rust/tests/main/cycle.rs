use oncology_safety::cycle::{Check, Limit, Previous, Protocol, Readiness, readiness};

// Invented numbers for an invented check: not a real protocol.
fn protocol() -> Protocol {
    Protocol {
        name: "test".into(),
        source: "invented for this test".into(),
        least_seconds_between_cycles: 1000,
        limits: vec![Limit {
            name: "count".into(),
            unit: "u".into(),
            lowest: Some(10.0),
            highest: Some(20.0),
            max_age_seconds: 100,
        }],
    }
}

fn check(value: f64, at: i64) -> Check {
    Check {
        name: "count".into(),
        value,
        unit: "u".into(),
        taken_unix: at,
    }
}

fn at(checks: &[Check]) -> Readiness {
    readiness(&protocol(), &Previous::None, checks, 5000)
}

fn unknown(r: &Readiness) -> bool {
    !r.is_clear() && r.stops.is_empty() && r.unknown.len() == 1
}

fn stopped(r: &Readiness) -> bool {
    !r.is_clear() && r.stops.len() == 1 && r.unknown.is_empty()
}

#[test]
fn the_edges_of_age_and_limit() {
    for v in [10.0, 15.0, 20.0] {
        assert!(at(&[check(v, 5000)]).is_clear(), "{v}");
    }
    for v in [9.99, 20.01] {
        assert!(stopped(&at(&[check(v, 5000)])), "{v}");
    }
    assert!(at(&[check(15.0, 4900)]).is_clear());
    assert!(unknown(&at(&[check(15.0, 4899)])));
}

#[test]
fn a_check_that_is_missing_or_old_is_never_a_pass() {
    assert!(unknown(&at(&[])));
    let mut other = check(15.0, 5000);
    other.name = "something else".into();
    assert!(unknown(&at(&[other])));
    assert!(unknown(&at(&[check(15.0, 5001)])));
    assert!(unknown(&at(&[check(f64::NAN, 5000)])));
    assert!(unknown(&at(&[check(15.0, i64::MIN)])));
    let mut unit = check(15.0, 5000);
    unit.unit = "v".into();
    assert!(unknown(&at(&[unit])));
}

#[test]
fn the_newest_check_counts_and_two_that_disagree_do_not() {
    assert!(stopped(&at(&[check(15.0, 4950), check(5.0, 4990)])));
    assert!(at(&[check(5.0, 4950), check(15.0, 4990)]).is_clear());
    assert!(unknown(&at(&[check(15.0, 4990), check(5.0, 4990)])));
    assert!(at(&[check(15.0, 4990), check(15.0, 4990)]).is_clear());
}

#[test]
fn the_time_since_the_last_cycle() {
    let r = |p: &Previous| readiness(&protocol(), p, &[check(15.0, 5000)], 5000);
    assert!(r(&Previous::StartedAt(4000)).is_clear());
    assert!(stopped(&r(&Previous::StartedAt(4001))));
    assert!(stopped(&r(&Previous::StartedAt(5000))));
    assert!(unknown(&r(&Previous::StartedAt(5001))));
    assert!(unknown(&r(&Previous::StartedAt(i64::MIN))));
    assert!(unknown(&r(&Previous::NotKnown)));
}

#[test]
fn a_protocol_that_cannot_be_used_clears_nothing() {
    let breaks: [fn(&mut Protocol); 9] = [
        |p| p.source = " ".into(),
        |p| p.least_seconds_between_cycles = 0,
        |p| p.limits.clear(),
        |p| p.limits[0].name = " ".into(),
        |p| p.limits[0].max_age_seconds = 0,
        |p| (p.limits[0].lowest, p.limits[0].highest) = (None, None),
        |p| p.limits[0].lowest = Some(f64::NAN),
        |p| p.limits[0].highest = Some(f64::INFINITY),
        |p| p.limits[0].lowest = Some(21.0),
    ];
    for (i, change) in breaks.iter().enumerate() {
        let mut p = protocol();
        change(&mut p);
        assert!(
            unknown(&readiness(&p, &Previous::None, &[check(15.0, 5000)], 5000)),
            "{i}"
        );
    }
}

#[test]
fn a_limit_of_one_value_or_on_one_side_only() {
    let mut p = protocol();
    p.limits[0].lowest = Some(20.0);
    assert!(readiness(&p, &Previous::None, &[check(20.0, 5000)], 5000).is_clear());
    p.limits[0].highest = None;
    assert!(readiness(&p, &Previous::None, &[check(1000.0, 5000)], 5000).is_clear());
    p.limits[0] = Limit {
        lowest: None,
        highest: Some(20.0),
        ..p.limits[0].clone()
    };
    assert!(readiness(&p, &Previous::None, &[check(-1.0, 5000)], 5000).is_clear());
}

#[test]
fn it_round_trips_through_json() {
    let r = at(&[]);
    let json = serde_json::to_string(&r).unwrap();
    assert_eq!(serde_json::from_str::<Readiness>(&json).unwrap(), r);
}

#[test]
fn a_newer_result_is_the_same_check_whatever_its_capitals() {
    let mut newer = check(3.0, 5000);
    newer.name = " Count ".into();
    assert!(stopped(&at(&[check(15.0, 4990), newer])));
}

#[test]
fn a_word_for_nothing_is_no_source_for_a_protocol() {
    let unsourced = Protocol {
        source: "N/A".into(),
        ..protocol()
    };
    let got = readiness(&unsourced, &Previous::None, &[check(15.0, 5000)], 5000);
    assert!(!got.is_clear(), "{got:?}");
}
