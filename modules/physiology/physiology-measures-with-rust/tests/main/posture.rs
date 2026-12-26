use physiology_measures::posture::{Fall, Rule, Stood, Taken, fall};

fn taken(at_unix: i64, value: f64) -> Taken {
    Taken { at_unix, value }
}

// Invented: a fall of 5 counts, and standing for 60 seconds rules it out.
fn rule() -> Rule {
    Rule {
        source: "test".into(),
        least_fall: 5.0,
        rest_within_seconds: 30,
        stand_seconds: 60,
    }
}

fn up(readings: &[Taken]) -> Fall {
    let stood = Stood::Up {
        at_unix: 100,
        readings: readings.to_vec(),
    };
    fall(Some(taken(70, 50.0)), &stood, &rule())
}

fn unknown(f: &Fall) -> bool {
    matches!(f, Fall::Unknown { .. })
}

#[test]
fn the_greatest_fall_is_told_as_soon_as_it_is_seen() {
    assert_eq!(up(&[taken(100, 45.0)]), Fall::Fell { by: 5.0 });
    let several = [taken(110, 44.0), taken(120, 42.0), taken(160, 50.0)];
    assert_eq!(up(&several), Fall::Fell { by: 8.0 });
}

#[test]
fn did_not_fall_needs_a_reading_taken_long_enough() {
    assert_eq!(up(&[taken(160, 45.5)]), Fall::DidNot);
    assert_eq!(up(&[taken(160, 60.0)]), Fall::DidNot);
    assert!(unknown(&up(&[taken(159, 45.5)])));
    assert!(unknown(&up(&[])));
    // Taken before they stood, or no number: not a reading of somebody who stands.
    assert!(unknown(&up(&[taken(99, 40.0)])));
    assert!(unknown(&up(&[taken(110, 50.0), taken(160, f64::NAN)])));
}

#[test]
fn could_not_stand_is_never_did_not_fall() {
    let could_not = Stood::CouldNot {
        reason: "dizzy".into(),
    };
    let rest = Some(taken(70, 50.0));
    assert_eq!(fall(rest, &could_not, &rule()), Fall::CouldNotStand);
    assert!(unknown(&fall(rest, &Stood::NotRecorded, &rule())));
}

#[test]
fn the_reading_at_rest_is_from_just_before() {
    let stood = Stood::Up {
        at_unix: 100,
        readings: vec![taken(160, 50.0)],
    };
    let with = |rest| fall(rest, &stood, &rule());
    assert_eq!(with(Some(taken(100, 50.0))), Fall::DidNot);
    for rest in [
        None,
        Some(taken(69, 50.0)),
        Some(taken(101, 50.0)),
        Some(taken(70, f64::NAN)),
    ] {
        assert!(unknown(&with(rest)), "{rest:?}");
    }
}

#[test]
fn a_rule_that_makes_no_sense_is_unknown() {
    let stood = Stood::Up {
        at_unix: 100,
        readings: vec![taken(160, 10.0)],
    };
    let with = |change: &dyn Fn(&mut Rule)| {
        let mut r = rule();
        change(&mut r);
        unknown(&fall(Some(taken(100, 50.0)), &stood, &r))
    };
    assert!(!with(&|_| {}));
    assert!(with(&|r| r.source = "unknown".into()));
    assert!(with(&|r| r.least_fall = 0.0));
    assert!(with(&|r| r.least_fall = f64::INFINITY));
    assert!(with(&|r| r.rest_within_seconds = 0));
    assert!(with(&|r| r.stand_seconds = 0));
}

#[test]
fn an_unusable_reading_prevents_did_not_but_preserves_a_fall() {
    for bad in [
        taken(99, 42.0),
        taken(110, f64::NAN),
        taken(110, f64::INFINITY),
    ] {
        let mut readings = [bad, taken(160, 49.0)];
        let answer = up(&readings);
        assert!(matches!(&answer, Fall::Unknown { reason } if !reason.is_empty()));
        readings.reverse();
        assert_eq!(up(&readings), answer);
        assert_eq!(up(&[bad, taken(110, 43.0)]), Fall::Fell { by: 7.0 });
    }
}

#[test]
fn an_unrepresentable_difference_or_interval_is_unusable() {
    let at = i64::MIN;
    for bad in [taken(at, -f64::MAX), taken(i64::MAX, f64::MAX)] {
        let stood = Stood::Up {
            at_unix: at,
            readings: vec![bad, taken(at + 60, f64::MAX)],
        };
        assert!(unknown(&fall(Some(taken(at, f64::MAX)), &stood, &rule())));
    }
}

#[test]
fn decimal_falls_count_at_the_limit_and_keep_the_largest_fall() {
    let rule = Rule {
        least_fall: 0.1,
        ..rule()
    };
    for n in 1..=36 {
        let rest = Some(taken(70, f64::from(n + 1) / 10.0));
        let low = f64::from(n) / 10.0;
        let check = |readings: Vec<Taken>| {
            fall(
                rest,
                &Stood::Up {
                    at_unix: 100,
                    readings,
                },
                &rule,
            )
        };
        assert_eq!(check(vec![taken(160, low)]), Fall::Fell { by: 0.1 });
        assert_eq!(check(vec![taken(160, low.next_up())]), Fall::DidNot);
        assert_eq!(
            check(vec![
                taken(110, low),
                taken(120, f64::NAN),
                taken(160, f64::from(n - 1) / 10.0)
            ]),
            Fall::Fell { by: 0.2 }
        );
    }
}
