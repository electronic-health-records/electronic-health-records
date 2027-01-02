use nutrition_safety::tube::{Check, Moved, Position, Rule, Tube, position};

const NOW: i64 = 1_000_000;

fn rule() -> Rule {
    Rule {
        methods: vec!["Alpha".into()],
        holds_seconds: 100,
        source: "test".into(),
    }
}

fn tube() -> Tube {
    Tube {
        placed_unix: Some(NOW - 500),
        moved: Moved::No,
        check: Some(Check {
            unix: NOW - 99,
            method: " alpha ".into(),
            by: "nurse 1".into(),
        }),
    }
}

fn refused(p: &Position) -> bool {
    matches!(p, Position::NotConfirmed { reason } if !reason.is_empty())
}

fn with(edit: impl Fn(&mut Tube)) -> bool {
    let mut t = tube();
    edit(&mut t);
    refused(&position(&t, &rule(), NOW))
}

fn checked(edit: impl Fn(&mut Check)) -> bool {
    with(|t| edit(t.check.as_mut().unwrap()))
}

#[test]
fn a_check_that_holds_confirms_the_position_until_it_ends() {
    let until_unix = NOW + 1;
    assert_eq!(
        position(&tube(), &rule(), NOW),
        Position::Confirmed { until_unix }
    );
    assert!(refused(&position(&tube(), &rule(), NOW + 1)));
}

#[test]
fn a_tube_nobody_checked_is_not_confirmed() {
    assert!(with(|t| t.check = None));
}

#[test]
fn a_check_by_nobody_or_by_a_method_not_accepted_does_not_count() {
    assert!(checked(|c| c.by = " ".into()));
    assert!(checked(|c| c.method = "beta".into()));
    let blank = Rule {
        methods: vec![String::new()],
        ..rule()
    };
    let mut t = tube();
    t.check.as_mut().unwrap().method = String::new();
    assert!(refused(&position(&t, &blank, NOW)));
}

#[test]
fn a_check_before_the_tube_was_placed_or_after_now_does_not_count() {
    assert!(with(|t| t.placed_unix = Some(NOW - 98)));
    assert!(!with(|t| t.placed_unix = Some(NOW - 99)));
    assert!(with(|t| t.placed_unix = None));
    assert!(checked(|c| c.unix = NOW + 1));
}

#[test]
fn a_tube_that_may_have_moved_since_the_check_is_not_confirmed() {
    assert!(with(|t| t.moved = Moved::At(NOW - 98)));
    assert!(with(|t| t.moved = Moved::At(NOW - 99)));
    assert!(!with(|t| t.moved = Moved::At(NOW - 100)));
    assert!(with(|t| t.moved = Moved::NotRecorded));
}

#[test]
fn a_rule_that_makes_no_sense_confirms_nothing() {
    for bad in [
        Rule {
            source: " ".into(),
            ..rule()
        },
        Rule {
            holds_seconds: 0,
            ..rule()
        },
        Rule {
            methods: vec![],
            ..rule()
        },
    ] {
        assert!(refused(&position(&tube(), &bad, NOW)));
    }
    let endless = Rule {
        holds_seconds: i64::MAX,
        ..rule()
    };
    assert!(refused(&position(&tube(), &endless, NOW)));
}

#[test]
fn a_check_made_this_moment_counts() {
    assert!(!checked(|c| c.unix = NOW));
}

#[test]
fn a_word_for_nothing_names_no_checker_and_no_source() {
    for word in ["unknown", "N/A", "-"] {
        assert!(checked(|c| c.by = word.into()), "{word}");
        let unsourced = Rule {
            source: word.into(),
            ..rule()
        };
        assert!(refused(&position(&tube(), &unsourced, NOW)), "{word}");
    }
}
