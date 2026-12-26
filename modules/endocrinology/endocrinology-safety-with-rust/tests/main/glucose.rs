use endocrinology_safety::glucose::{Level, Limits, Open, Reading, Shown, Unit, level, open};

// Invented limits.
fn limits() -> Limits {
    Limits {
        source: "test".into(),
        unit: Unit::MmolPerL,
        low: 20.0,
        high: 30.0,
        again_within_seconds: 100,
    }
}

fn number(x: f64) -> Shown {
    Shown::Number(x, Unit::MmolPerL)
}

fn of(readings: &[(i64, Shown)]) -> Open {
    let list: Vec<Reading> = readings
        .iter()
        .map(|(at_unix, shown)| Reading {
            at_unix: *at_unix,
            shown: *shown,
        })
        .collect();
    open(&list, &limits(), 1000)
}

fn by(at_unix: i64, overdue: bool) -> Open {
    Open::CheckBy {
        at_unix: Some(at_unix),
        overdue,
    }
}

#[test]
fn a_reading_is_low_between_or_high() {
    let l = |x| level(number(x), &limits());
    assert_eq!(l(19.5), Level::Low);
    assert_eq!(l(20.0), Level::Between);
    assert_eq!(l(30.0), Level::Between);
    assert_eq!(l(30.5), Level::High);
}

#[test]
fn a_word_on_the_meter_is_a_reading() {
    assert_eq!(level(Shown::TooHigh, &limits()), Level::High);
    assert_eq!(level(Shown::TooLow, &limits()), Level::Low);
    assert_eq!(level(Shown::Fault, &limits()), Level::Unknown);
}

#[test]
fn a_reading_is_compared_in_its_own_unit() {
    let other = Shown::Number(25.0, Unit::MgPerDl);
    assert_eq!(level(other, &limits()), Level::Unknown);
    let l = Limits {
        unit: Unit::MgPerDl,
        ..limits()
    };
    assert_eq!(level(other, &l), Level::Between);
}

#[test]
fn what_makes_no_sense_is_unknown() {
    for x in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(level(number(x), &limits()), Level::Unknown);
    }
    for (source, low, high) in [
        ("unknown", 20.0, 30.0),
        ("test", 0.0, 30.0),
        ("test", 20.0, 20.0),
        ("test", 20.0, f64::INFINITY),
        ("test", f64::NAN, 30.0),
    ] {
        let l = Limits {
            source: source.into(),
            low,
            high,
            ..limits()
        };
        assert_eq!(level(number(25.0), &l), Level::Unknown, "{l:?}");
    }
}

#[test]
fn a_low_reading_is_open_until_a_later_one_is_not_low() {
    let (low, good) = (number(10.0), number(25.0));
    assert_eq!(of(&[(900, low)]), by(1000, false));
    assert_eq!(of(&[(899, low)]), by(999, true));
    assert_eq!(of(&[(800, low), (950, Shown::TooLow)]), by(1050, false));
    assert_eq!(of(&[(900, low), (950, good)]), Open::No);
    assert_eq!(of(&[(950, good), (900, low)]), Open::No);
    assert_eq!(of(&[(900, good), (950, low)]), by(1050, false));
    // Two at one moment: the low one counts.
    assert_eq!(of(&[(950, low), (950, good)]), by(1050, false));
    assert_eq!(of(&[(1000, good)]), Open::No);
}

#[test]
fn a_reading_that_cannot_be_used_closes_nothing() {
    let (low, good) = (number(10.0), number(25.0));
    assert_eq!(of(&[(900, low), (950, Shown::Fault)]), by(1000, false));
    assert_eq!(of(&[(900, good), (950, Shown::Fault)]), Open::Unknown);
    assert_eq!(of(&[]), Open::Unknown);
    assert_eq!(of(&[(1001, good)]), Open::Unknown);
    assert_eq!(of(&[(900, low), (1001, good)]), by(1000, false));
    let l = Limits {
        again_within_seconds: i64::MAX,
        ..limits()
    };
    let list = [Reading {
        at_unix: 900,
        shown: low,
    }];
    let never = Open::CheckBy {
        at_unix: None,
        overdue: true,
    };
    assert_eq!(open(&list, &l, 1000), never);
}

#[test]
fn a_future_reading_prevents_no_and_never_clears_a_known_low() {
    for future in [Shown::TooLow, Shown::TooHigh, Shown::Fault, number(25.0)] {
        let mut readings = [(1000, number(25.0)), (1001, future)];
        assert_eq!(of(&readings), Open::Unknown);
        readings.reverse();
        assert_eq!(of(&readings), Open::Unknown);
        assert_eq!(of(&[(1001, future), (899, Shown::TooLow)]), by(999, true));
    }
    assert_eq!(of(&[(1000, Shown::TooLow)]), by(1100, false));
}
