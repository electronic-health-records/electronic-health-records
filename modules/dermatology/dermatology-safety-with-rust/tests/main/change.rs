use dermatology_safety::change::{Change, Look, Rule, Seen, compare};

// Invented: a growth of 2 mm counts.
fn rule() -> Rule {
    Rule {
        source: "test".into(),
        least_growth_mm: 2.0,
    }
}

fn look(at_unix: i64, longest_mm: f64) -> Look {
    Look {
        mark: "m1".into(),
        at_unix,
        seen: Seen::Measured { longest_mm },
        looks_different: Some(false),
    }
}

fn with(change: impl Fn(&mut Look)) -> Change {
    let mut after = look(200, 5.0);
    change(&mut after);
    compare(&look(100, 5.0), &after, &rule())
}

fn unknown(c: &Change) -> bool {
    matches!(c, Change::Unknown { .. })
}

#[test]
fn growth_that_reaches_the_least_is_told() {
    let to = |mm| compare(&look(100, 5.0), &look(200, mm), &rule());
    assert_eq!(to(7.0), Change::Grew { by_mm: 2.0 });
    assert_eq!(to(6.5), Change::NoneSeen);
    assert_eq!(to(3.0), Change::NoneSeen);
}

#[test]
fn a_mark_that_looks_different_is_told_at_any_size() {
    for mm in [5.0, 1.0, f64::NAN] {
        let c = with(|l| {
            l.seen = Seen::Measured { longest_mm: mm };
            l.looks_different = Some(true);
        });
        assert_eq!(c, Change::LooksDifferent);
    }
    let grew = with(|l| {
        l.seen = Seen::Measured { longest_mm: 9.0 };
        l.looks_different = None;
    });
    assert_eq!(grew, Change::Grew { by_mm: 4.0 });
    assert!(unknown(&with(|l| l.looks_different = None)));
}

#[test]
fn a_mark_not_found_is_never_unchanged() {
    assert_eq!(with(|l| l.seen = Seen::NotFound), Change::NotFoundNow);
    let nobody = with(|l| {
        l.seen = Seen::NotLookedAt {
            reason: "bandaged".into(),
        };
        l.looks_different = Some(true);
    });
    assert!(unknown(&nobody));
    let mut before = look(100, 5.0);
    before.seen = Seen::NotFound;
    assert!(unknown(&compare(&before, &look(200, 5.0), &rule())));
}

#[test]
fn only_one_mark_is_compared_with_itself() {
    assert_eq!(with(|l| l.mark = " M1 ".into()), Change::NoneSeen);
    assert!(unknown(&with(|l| l.mark = "m2".into())));
    assert!(unknown(&with(|l| l.at_unix = 100)));
    let mut a = look(100, 5.0);
    a.mark = "unknown".into();
    let b = Look {
        at_unix: 200,
        ..a.clone()
    };
    assert!(unknown(&compare(&a, &b, &rule())));
}

#[test]
fn a_size_or_a_rule_that_makes_no_sense_is_unknown() {
    for mm in [0.0, -1.0, f64::INFINITY] {
        assert!(unknown(&with(
            |l| l.seen = Seen::Measured { longest_mm: mm }
        )));
    }
    for (source, least_growth_mm) in [("N/A", 2.0), ("test", 0.0), ("test", f64::NAN)] {
        let r = Rule {
            source: source.into(),
            least_growth_mm,
        };
        assert!(unknown(&compare(&look(100, 5.0), &look(200, 9.0), &r)));
    }
}

#[test]
fn decimal_growth_counts_at_the_limit_and_preserves_a_change_in_appearance() {
    let rule = Rule {
        least_growth_mm: 0.1,
        ..rule()
    };
    for n in 1..=36 {
        let before = look(100, f64::from(n) / 10.0);
        let next = f64::from(n + 1) / 10.0;
        let check = |after: &Look| compare(&before, after, &rule);
        assert_eq!(check(&look(200, next)), Change::Grew { by_mm: 0.1 });
        let mut short = look(200, next.next_down());
        assert_eq!(check(&short), Change::NoneSeen);
        short.looks_different = Some(true);
        assert_eq!(check(&short), Change::LooksDifferent);
    }
}
