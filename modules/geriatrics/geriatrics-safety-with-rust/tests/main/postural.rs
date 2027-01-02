use geriatrics_safety::postural::{Postural, Reading, Rule, Stood, check};

// Invented: a fall of 5 or of 3 counts, after 10 seconds of standing.
fn rule() -> Rule {
    Rule {
        source: "test".into(),
        systolic_fall: 5.0,
        diastolic_fall: 3.0,
        lying_within_seconds: 100,
        stand_seconds: 10,
    }
}

fn reading(systolic: f64, diastolic: f64, at_unix: i64) -> Reading {
    Reading {
        systolic,
        diastolic,
        at_unix,
    }
}

fn lying() -> Reading {
    reading(50.0, 30.0, 950)
}

fn up(readings: &[Reading]) -> Stood {
    Stood::At {
        up_unix: 1000,
        readings: readings.to_vec(),
    }
}

fn of(readings: &[Reading]) -> Postural {
    check(Some(&lying()), &up(readings), &rule(), 1100)
}

fn falls(systolic_by: f64, diastolic_by: f64) -> Postural {
    Postural::Falls {
        systolic_by,
        diastolic_by,
    }
}

fn unknown(p: &Postural) -> bool {
    matches!(p, Postural::Unknown { .. })
}

#[test]
fn a_fall_of_either_figure_is_told() {
    assert_eq!(of(&[reading(45.0, 30.0, 1010)]), falls(5.0, 0.0));
    assert_eq!(of(&[reading(52.0, 27.0, 1010)]), falls(-2.0, 3.0));
    assert_eq!(of(&[reading(45.5, 27.5, 1010)]), Postural::NoFallSeen);
    // One that comes back up was still a fall, however soon it was.
    let back = [reading(40.0, 28.0, 1000), reading(50.0, 30.0, 1010)];
    assert_eq!(of(&back), falls(10.0, 2.0));
}

#[test]
fn no_fall_needs_a_reading_after_standing_long_enough() {
    assert!(unknown(&of(&[])));
    assert!(unknown(&of(&[reading(50.0, 30.0, 1009)])));
    let two = [reading(50.0, 30.0, 1010), reading(50.0, 30.0, 1001)];
    assert_eq!(of(&two), Postural::NoFallSeen);
}

#[test]
fn somebody_who_did_not_stand_is_unknown() {
    let could_not = Stood::CouldNot {
        reason: "pain".into(),
    };
    for stood in [Stood::NotTried, could_not] {
        assert!(unknown(&check(Some(&lying()), &stood, &rule(), 1100)));
    }
}

#[test]
fn a_reading_that_cannot_be_right_is_unknown() {
    let good = reading(50.0, 30.0, 1010);
    let low = reading(40.0, 30.0, 1020);
    for bad in [
        reading(f64::NAN, 30.0, 1010),
        reading(f64::INFINITY, 30.0, 1010),
        reading(50.0, 0.0, 1010),
        reading(50.0, f64::NAN, 1010),
        reading(30.0, 30.0, 1010),
        reading(50.0, 30.0, 999),
        reading(50.0, 30.0, 1101),
    ] {
        assert!(unknown(&of(&[good.clone(), bad.clone()])), "{bad:?}");
        // It hides no fall that another shows.
        assert_eq!(of(&[bad, low.clone()]), falls(10.0, 0.0));
    }
    // It shows no fall of its own.
    assert!(unknown(&of(&[reading(20.0, 10.0, 999)])));
}

#[test]
fn the_reading_lying_down_comes_shortly_before_standing() {
    let standing = up(&[reading(50.0, 30.0, 1010)]);
    let with = |lying: Option<Reading>| check(lying.as_ref(), &standing, &rule(), 1100);
    for at in [900, 1000] {
        let lay = reading(50.0, 30.0, at);
        assert_eq!(with(Some(lay)), Postural::NoFallSeen, "{at}");
    }
    for at in [899, 1001, i64::MIN] {
        assert!(unknown(&with(Some(reading(50.0, 30.0, at)))), "{at}");
    }
    assert!(unknown(&with(None)));
    assert!(unknown(&with(Some(reading(30.0, 50.0, 950)))));
}

#[test]
fn a_rule_that_makes_no_sense_is_unknown() {
    let standing = up(&[reading(20.0, 10.0, 1010)]);
    let good = rule();
    for bad in [
        Rule {
            source: "TBC".into(),
            ..good.clone()
        },
        Rule {
            systolic_fall: 0.0,
            ..good.clone()
        },
        Rule {
            diastolic_fall: f64::NAN,
            ..good.clone()
        },
        Rule {
            lying_within_seconds: -1,
            ..good.clone()
        },
        Rule {
            stand_seconds: -1,
            ..good
        },
    ] {
        assert!(
            unknown(&check(Some(&lying()), &standing, &bad, 1100)),
            "{bad:?}"
        );
    }
    let at_once = Rule {
        lying_within_seconds: 0,
        stand_seconds: 0,
        ..rule()
    };
    let lay = reading(50.0, 30.0, 1000);
    let standing = up(&[reading(50.0, 30.0, 1000)]);
    let answer = check(Some(&lay), &standing, &at_once, 1100);
    assert_eq!(answer, Postural::NoFallSeen);
}

#[test]
fn either_decimal_fall_counts_at_its_limit() {
    let rule = Rule {
        systolic_fall: 0.1,
        diastolic_fall: 0.1,
        ..rule()
    };
    for n in 1..=36 {
        let high = f64::from(n + 101) / 10.0;
        let low = f64::from(n + 1) / 10.0;
        let resting = reading(high, low, 950);
        let check_one = |s, d| check(Some(&resting), &up(&[reading(s, d, 1010)]), &rule, 1100);
        let s = f64::from(n + 100) / 10.0;
        let d = f64::from(n) / 10.0;
        assert_eq!(check_one(s, low), falls(0.1, 0.0));
        assert_eq!(check_one(high, d), falls(0.0, 0.1));
        assert_eq!(check_one(s.next_up(), d.next_up()), Postural::NoFallSeen);
    }
}

/// "The first reading that shows it" is the first in time, in whatever order the readings are passed.
#[test]
fn the_first_fall_is_the_first_in_time() {
    let readings = [reading(30.0, 20.0, 1060), reading(45.0, 30.0, 1010)];
    assert_eq!(of(&readings), falls(5.0, 0.0));
}
