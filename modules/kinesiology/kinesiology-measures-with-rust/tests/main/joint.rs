use kinesiology_measures::joint::{Compared, Found, Measure, MovedBy, Rule, Side, compare};

// Invented: a difference of 10 degrees counts.
fn rule() -> Rule {
    Rule {
        source: "test".into(),
        least_difference: 10.0,
        within_seconds: 100,
    }
}

fn measure(side: Side, degrees: f64) -> Measure {
    Measure {
        joint: "Knee".into(),
        movement: "bend".into(),
        side: Some(side),
        moved_by: MovedBy::Patient,
        at_unix: 1000,
        found: Found::Degrees(degrees),
    }
}

fn with(change: impl Fn(&mut Measure)) -> Compared {
    let mut b = measure(Side::Right, 50.0);
    change(&mut b);
    compare(&measure(Side::Left, 100.0), &b, &rule())
}

fn unknown(c: &Compared) -> bool {
    matches!(c, Compared::Unknown { .. })
}

#[test]
fn the_side_that_moves_less_is_told_in_either_order() {
    let (left, right) = (measure(Side::Left, 60.0), measure(Side::Right, 70.0));
    let less = Compared::Less {
        side: Side::Left,
        by: 10.0,
    };
    assert_eq!(compare(&left, &right, &rule()), less);
    assert_eq!(compare(&right, &left, &rule()), less);
    let near = measure(Side::Right, 69.5);
    assert_eq!(compare(&left, &near, &rule()), Compared::Alike);
    assert_eq!(compare(&near, &left, &rule()), Compared::Alike);
}

#[test]
fn a_joint_that_could_not_be_tested_is_never_alike() {
    let hurts = with(|m| {
        m.found = Found::CouldNotTest {
            reason: "pain".into(),
        };
    });
    assert!(unknown(&hurts));
    for degrees in [f64::NAN, 360.5, -360.5] {
        assert!(unknown(&with(|m| m.found = Found::Degrees(degrees))));
        let (a, b) = (measure(Side::Left, degrees), measure(Side::Right, 90.0));
        assert!(unknown(&compare(&a, &b, &rule())));
    }
    assert!(!unknown(&with(|m| m.found = Found::Degrees(360.0))));
}

#[test]
fn only_like_is_compared_with_like() {
    assert!(!unknown(&with(|m| m.joint = " knee ".into())));
    assert!(unknown(&with(|m| m.joint = "hip".into())));
    assert!(unknown(&with(|m| m.movement = "turn".into())));
    assert!(unknown(&with(|m| m.moved_by = MovedBy::Examiner)));
    assert!(unknown(&with(|m| m.side = None)));
    assert!(unknown(&with(|m| m.side = Some(Side::Left))));
    assert!(!unknown(&with(|m| m.at_unix = 1100)));
    assert!(!unknown(&with(|m| m.at_unix = 900)));
    assert!(unknown(&with(|m| m.at_unix = 1101)));
    assert!(unknown(&with(|m| m.at_unix = 899)));
    assert!(unknown(&with(|m| m.at_unix = i64::MIN)));
    // The same word for nothing on both is not the same joint.
    let mut a = measure(Side::Left, 60.0);
    a.joint = "unknown".into();
    let b = Measure {
        side: Some(Side::Right),
        ..a.clone()
    };
    assert!(unknown(&compare(&a, &b, &rule())));
}

#[test]
fn a_rule_that_makes_no_sense_is_unknown() {
    let (a, b) = (measure(Side::Left, 60.0), measure(Side::Right, 90.0));
    for (source, least_difference) in [("N/A", 10.0), ("test", 0.0), ("test", f64::INFINITY)] {
        let r = Rule {
            source: source.into(),
            least_difference,
            ..rule()
        };
        assert!(unknown(&compare(&a, &b, &r)), "{r:?}");
    }
}

#[test]
fn decimal_differences_identify_the_same_side_in_either_order() {
    let rule = Rule {
        least_difference: 0.2,
        ..rule()
    };
    for n in -36..=36 {
        let left = measure(Side::Left, f64::from(n) / 10.0);
        let next = f64::from(n + 2) / 10.0;
        let at_limit = measure(Side::Right, next);
        let short = measure(Side::Right, next.next_down());
        let less = Compared::Less {
            side: Side::Left,
            by: 0.2,
        };
        assert_eq!(compare(&left, &at_limit, &rule), less);
        assert_eq!(compare(&at_limit, &left, &rule), less);
        assert_eq!(compare(&left, &short, &rule), Compared::Alike);
        assert_eq!(compare(&short, &left, &rule), Compared::Alike);
    }
}
