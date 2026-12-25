use otolaryngology_safety::hearing::{Ear, Found, Hearing, Point, Rule, Test, compare};

// Invented: 10 decibels count, at pitches 1 and 2.
fn rule() -> Rule {
    Rule {
        source: "test".into(),
        hertz: vec![1, 2],
        least_loss: 10,
    }
}

fn test(at_unix: i64, points: &[(u32, Found)]) -> Test {
    Test {
        ear: Some(Ear::Left),
        way: "Headphones".into(),
        at_unix,
        points: points
            .iter()
            .map(|(hertz, found)| Point {
                hertz: *hertz,
                found: *found,
            })
            .collect(),
    }
}

/// The first pitch goes from one to the other; the second stays.
fn of(was: Found, is: Found) -> Hearing {
    let same = (2, Found::Heard(20));
    compare(
        &test(100, &[(1, was), same]),
        &test(200, &[same, (1, is)]),
        &rule(),
    )
}

fn lost(hertz: &[u32]) -> Hearing {
    Hearing::Lost {
        hertz: hertz.to_vec(),
    }
}

fn unknown(h: &Hearing) -> bool {
    matches!(h, Hearing::Unknown { .. })
}

#[test]
fn a_loss_that_counts_is_told() {
    let heard = Found::Heard;
    assert_eq!(of(heard(20), heard(30)), lost(&[1]));
    assert_eq!(of(heard(20), heard(29)), Hearing::NoLoss);
    assert_eq!(of(heard(20), heard(-10)), Hearing::NoLoss);
    let (a, b) = (
        test(100, &[(1, heard(0)), (2, heard(0))]),
        test(200, &[(1, heard(50)), (2, heard(50))]),
    );
    assert_eq!(compare(&a, &b, &rule()), lost(&[1, 2]));
}

#[test]
fn no_answer_is_a_loss() {
    let (heard, silent) = (Found::Heard, Found::NoAnswerAt);
    assert_eq!(of(heard(20), silent(30)), lost(&[1]));
    // Too quiet a sound was tried to say.
    assert!(unknown(&of(heard(20), silent(29))));
    assert_eq!(of(silent(80), heard(80)), Hearing::NoLoss);
    assert!(unknown(&of(silent(80), heard(81))));
    assert!(unknown(&of(silent(80), silent(80))));
}

#[test]
fn a_pitch_that_was_not_tested_is_never_no_loss() {
    let heard = Found::Heard;
    assert!(unknown(&of(heard(20), Found::NotTested)));
    assert!(unknown(&of(heard(i32::MIN), heard(i32::MAX))));
    let whole = test(100, &[(1, heard(20)), (2, heard(20))]);
    let missing = test(200, &[(1, heard(20))]);
    assert!(unknown(&compare(&whole, &missing, &rule())));
    let twice = test(200, &[(1, heard(20)), (2, heard(20)), (2, heard(20))]);
    assert!(unknown(&compare(&whole, &twice, &rule())));
    // A loss that is known is told, whatever is missing.
    let worse = test(200, &[(1, heard(90))]);
    assert_eq!(compare(&whole, &worse, &rule()), lost(&[1]));
}

#[test]
fn only_like_is_compared_with_like() {
    let points = [(1, Found::Heard(20)), (2, Found::Heard(20))];
    let with = |change: fn(&mut Test)| {
        let mut b = test(200, &points);
        change(&mut b);
        compare(&test(100, &points), &b, &rule())
    };
    assert_eq!(with(|t| t.way = " headphones ".into()), Hearing::NoLoss);
    assert!(unknown(&with(|t| t.way = "speaker".into())));
    assert!(unknown(&with(|t| t.ear = Some(Ear::Right))));
    assert!(unknown(&with(|t| t.at_unix = 100)));
    let nobody = |at| Test {
        ear: None,
        ..test(at, &points)
    };
    assert!(unknown(&compare(&nobody(100), &nobody(200), &rule())));
    let unsaid = |at| Test {
        way: "N/A".into(),
        ..test(at, &points)
    };
    assert!(unknown(&compare(&unsaid(100), &unsaid(200), &rule())));
}

#[test]
fn a_rule_that_makes_no_sense_is_unknown() {
    let points = [(1, Found::Heard(20))];
    let (a, b) = (test(100, &points), test(200, &points));
    for (source, hertz, least_loss) in [
        ("unknown", vec![1], 10),
        ("test", vec![], 10),
        ("test", vec![1], 0),
    ] {
        let r = Rule {
            source: source.into(),
            hertz,
            least_loss,
        };
        assert!(unknown(&compare(&a, &b, &r)));
    }
}
