use respiratory_therapy_safety::target::{Breathing, Reading, Saturation, Target, saturation};

// Invented: from 40 to 60 percent, and a reading that lasts 100 seconds.
fn target() -> Target {
    Target {
        by: "A".into(),
        low: 40.0,
        high: 60.0,
    }
}

fn reading(percent: f64, breathing: Breathing) -> Reading {
    Reading {
        percent,
        at_unix: 1000,
        breathing,
    }
}

fn of(percent: f64, breathing: Breathing) -> Saturation {
    saturation(
        Some(&reading(percent, breathing)),
        Some(&target()),
        100,
        1000,
    )
}

#[test]
fn both_edges_are_in_the_range() {
    for breathing in [Breathing::NotKnown, Breathing::Air, Breathing::Oxygen] {
        assert_eq!(of(39.9, breathing), Saturation::Below);
        assert_eq!(of(40.0, breathing), Saturation::Within);
        assert_eq!(of(60.0, breathing), Saturation::Within);
    }
}

#[test]
fn too_much_oxygen_is_told_only_when_they_are_given_it() {
    assert_eq!(of(60.1, Breathing::Oxygen), Saturation::AboveOnOxygen);
    assert_eq!(of(100.0, Breathing::Air), Saturation::AboveOnAir);
    assert_eq!(of(60.1, Breathing::NotKnown), Saturation::Unknown);
}

#[test]
fn a_range_that_nobody_prescribed_is_unknown() {
    let r = reading(50.0, Breathing::Air);
    assert_eq!(saturation(Some(&r), None, 100, 1000), Saturation::Unknown);
    for bad in [
        Target {
            by: "unknown".into(),
            ..target()
        },
        Target {
            low: 61.0,
            ..target()
        },
        Target {
            low: 0.0,
            ..target()
        },
        Target {
            high: 100.1,
            ..target()
        },
        Target {
            high: f64::NAN,
            ..target()
        },
    ] {
        assert_eq!(
            saturation(Some(&r), Some(&bad), 100, 1000),
            Saturation::Unknown,
            "{bad:?}"
        );
    }
    let one = Target {
        low: 50.0,
        high: 50.0,
        ..target()
    };
    assert_eq!(
        saturation(Some(&r), Some(&one), 100, 1000),
        Saturation::Within
    );
}

#[test]
fn an_old_reading_or_one_that_cannot_be_right_is_unknown() {
    let r = reading(50.0, Breathing::Air);
    assert_eq!(
        saturation(Some(&r), Some(&target()), 100, 1100),
        Saturation::Within
    );
    for now in [1101, 999, i64::MIN] {
        assert_eq!(
            saturation(Some(&r), Some(&target()), 100, now),
            Saturation::Unknown,
            "{now}"
        );
    }
    assert_eq!(
        saturation(None, Some(&target()), 100, 1000),
        Saturation::Unknown
    );
    for bad in [0.0, -1.0, 100.1, f64::NAN, f64::INFINITY] {
        assert_eq!(of(bad, Breathing::Oxygen), Saturation::Unknown, "{bad}");
    }
}

#[test]
fn it_round_trips_through_json() {
    let answer = of(60.1, Breathing::NotKnown);
    let json = serde_json::to_string(&answer).unwrap();
    assert_eq!(serde_json::from_str::<Saturation>(&json).unwrap(), answer);
}
