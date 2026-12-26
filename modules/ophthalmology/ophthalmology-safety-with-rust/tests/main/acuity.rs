use ophthalmology_safety::acuity::{Eye, Found, Help, Rule, Sight, Test, compare};

// Invented: a loss of 0.5 counts.
fn rule() -> Rule {
    Rule {
        source: "test".into(),
        least_loss: 0.5,
    }
}

fn test(at_unix: i64, found: Found) -> Test {
    Test {
        eye: Some(Eye::Left),
        help: Some(Help::Glasses),
        at_unix,
        found,
    }
}

fn none() -> Found {
    Found::NoLetters {
        what: "sees light".into(),
    }
}

fn of(was: Found, is: Found) -> Sight {
    compare(&test(100, was), &test(200, is), &rule())
}

fn with(change: impl Fn(&mut Test)) -> Sight {
    let mut after = test(200, Found::LogMar(0.0));
    change(&mut after);
    compare(&test(100, Found::LogMar(0.0)), &after, &rule())
}

fn unknown(s: &Sight) -> bool {
    matches!(s, Sight::Unknown { .. })
}

#[test]
fn a_higher_number_is_worse() {
    let to = |x| of(Found::LogMar(0.25), Found::LogMar(x));
    assert_eq!(to(0.75), Sight::Worse { by: Some(0.5) });
    assert_eq!(to(0.7), Sight::NotWorse);
    assert_eq!(to(-0.5), Sight::NotWorse);
}

#[test]
fn an_eye_that_lost_its_letters_is_worse() {
    assert_eq!(of(Found::LogMar(1.0), none()), Sight::Worse { by: None });
    assert_eq!(of(none(), Found::LogMar(1.0)), Sight::NotWorse);
    assert!(unknown(&of(none(), none())));
    let could_not = || Found::CouldNotTest {
        reason: "asleep".into(),
    };
    assert!(unknown(&of(Found::LogMar(0.0), could_not())));
    assert!(unknown(&of(could_not(), none())));
}

#[test]
fn only_like_is_compared_with_like() {
    assert_eq!(with(|_| {}), Sight::NotWorse);
    assert!(unknown(&with(|t| t.eye = Some(Eye::Right))));
    assert!(unknown(&with(|t| t.eye = None)));
    assert!(unknown(&with(|t| t.help = Some(Help::Pinhole))));
    assert!(unknown(&with(|t| t.help = None)));
    assert!(unknown(&with(|t| t.at_unix = 100)));
    let nobody_wrote = |eye, help| {
        let t = |at_unix| Test {
            eye,
            help,
            at_unix,
            found: Found::LogMar(0.0),
        };
        compare(&t(100), &t(200), &rule())
    };
    assert!(unknown(&nobody_wrote(None, Some(Help::None))));
    assert!(unknown(&nobody_wrote(Some(Eye::Left), None)));
}

#[test]
fn what_makes_no_sense_is_unknown() {
    assert!(unknown(&of(Found::LogMar(f64::NAN), none())));
    assert!(unknown(&of(none(), Found::LogMar(f64::NAN))));
    assert!(unknown(&of(
        Found::LogMar(0.0),
        Found::LogMar(f64::INFINITY)
    )));
    for (source, least_loss) in [("unknown", 0.5), ("test", 0.0), ("test", f64::NAN)] {
        let r = Rule {
            source: source.into(),
            least_loss,
        };
        let (a, b) = (test(100, Found::LogMar(0.0)), test(200, Found::LogMar(1.0)));
        assert!(unknown(&compare(&a, &b, &r)));
    }
}

#[test]
fn decimal_loss_counts_at_the_limit_and_reports_the_same_amount() {
    let rule = Rule {
        least_loss: 0.2,
        ..rule()
    };
    let check = |a, b| {
        compare(
            &test(100, Found::LogMar(a)),
            &test(200, Found::LogMar(b)),
            &rule,
        )
    };
    for n in -10..=36 {
        let before = f64::from(n) / 10.0;
        let after = f64::from(n + 2) / 10.0;
        assert_eq!(
            check(before, after),
            Sight::Worse { by: Some(0.2) },
            "{before} to {after}"
        );
        if after != 0.0 {
            assert_eq!(check(before, after.next_down()), Sight::NotWorse);
        }
        assert_eq!(check(after, before), Sight::NotWorse);
    }
}

#[test]
fn a_loss_that_cannot_be_represented_is_unknown() {
    let check = |before, after, least_loss| {
        compare(
            &test(100, Found::LogMar(before)),
            &test(200, Found::LogMar(after)),
            &Rule {
                least_loss,
                ..rule()
            },
        )
    };
    // The scale, the signed difference and the returned amount can each be too large.
    assert!(unknown(&check(1e-200, 1e200, 1.0)));
    assert!(unknown(&check(-1e38, 1e38, 1.0)));
    assert!(unknown(&check(-f64::MAX, f64::MAX, f64::MAX)));
    assert_eq!(
        check(-1e-200, 1e-200, 2e-200),
        Sight::Worse { by: Some(2e-200) }
    );
}
