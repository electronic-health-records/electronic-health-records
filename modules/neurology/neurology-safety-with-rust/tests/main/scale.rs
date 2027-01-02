use neurology_safety::scale::{Change, Found, Part, Total, change, total};
use std::collections::BTreeMap;

fn part(key: &str) -> Part {
    Part {
        key: key.into(),
        lowest: 1,
        highest: 5,
    }
}

// An invented scale.
fn scale() -> Vec<Part> {
    vec![part("a"), part("b")]
}

fn score(a: u32, b: u32) -> BTreeMap<String, Found> {
    [
        ("a".to_string(), Found::Score(a)),
        ("b".to_string(), Found::Score(b)),
    ]
    .into()
}

fn untested(reason: &str) -> BTreeMap<String, Found> {
    [
        ("a".to_string(), Found::Score(3)),
        (
            "b".to_string(),
            Found::CouldNotTest {
                reason: reason.into(),
            },
        ),
    ]
    .into()
}

#[test]
fn a_scale_with_every_part_has_a_total() {
    assert_eq!(total(&scale(), &score(1, 5)), Total::Is(6));
}

#[test]
fn a_part_that_could_not_be_tested_gives_no_total() {
    assert_eq!(
        total(&scale(), &untested("swollen shut")),
        Total::None {
            could_not_test: vec!["b".into()],
            missing: vec![]
        }
    );
}

#[test]
fn a_part_with_no_usable_finding_is_missing() {
    let missing = Total::None {
        could_not_test: vec![],
        missing: vec!["b".into()],
    };
    for found in [
        untested(" "),
        score(3, 0),
        score(3, 6),
        BTreeMap::from([("a".to_string(), Found::Score(3))]),
    ] {
        assert_eq!(total(&scale(), &found), missing);
    }
    assert!(matches!(total(&[], &score(1, 1)), Total::None { .. }));
}

#[test]
fn a_total_that_is_too_large_is_none() {
    let big = vec![
        Part {
            highest: u32::MAX,
            ..part("a")
        },
        part("b"),
    ];
    assert!(matches!(
        total(&big, &score(u32::MAX, 1)),
        Total::None { .. }
    ));
}

#[test]
fn a_part_that_got_worse_is_named_when_the_total_is_the_same() {
    let c = change(&scale(), false, &score(3, 3), &score(2, 4));
    assert_eq!(
        c,
        Change {
            worse: vec!["a".into()],
            better: vec!["b".into()],
            not_compared: vec![]
        }
    );
    let c = change(&scale(), true, &score(3, 3), &score(2, 4));
    assert_eq!(
        c,
        Change {
            worse: vec!["b".into()],
            better: vec!["a".into()],
            not_compared: vec![]
        }
    );
    assert_eq!(
        change(&scale(), true, &score(3, 3), &score(3, 3)),
        Change::default()
    );
}

#[test]
fn a_part_not_scored_both_times_is_not_unchanged() {
    for (before, now) in [
        (score(3, 3), untested("tube")),
        (untested("tube"), score(3, 3)),
    ] {
        assert_eq!(change(&scale(), false, &before, &now).not_compared, ["b"]);
    }
}

/// A part listed twice would be added twice. There is no total, and it is not compared.
#[test]
fn a_part_listed_twice_gives_no_total_and_is_not_compared() {
    let twice = vec![part("a"), part("a"), part("b")];
    match total(&twice, &score(1, 5)) {
        Total::None { missing, .. } => assert_eq!(missing, ["a"]),
        other => panic!("{other:?}"),
    }
    let c = change(&twice, true, &score(1, 5), &score(2, 5));
    assert_eq!(
        (c.worse.len(), c.not_compared.as_slice()),
        (0, &["a".to_string()][..])
    );
}
