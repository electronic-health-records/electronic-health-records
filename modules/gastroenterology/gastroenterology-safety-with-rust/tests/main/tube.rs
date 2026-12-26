use gastroenterology_safety::tube::{Check, End, Rule, Tube, Use, may_use};

// Invented: way "a" is accepted and lasts 100 seconds.
fn rule() -> Rule {
    Rule {
        source: "test".into(),
        ways: vec!["A".into(), "unknown".into()],
        lasts_seconds: 100,
    }
}

fn check(at_unix: i64, end: End) -> Check {
    Check {
        at_unix,
        by: "ann".into(),
        way: "a".into(),
        end,
    }
}

fn of(moved: &[Option<i64>], checks: &[Check]) -> Use {
    let tube = Tube {
        put_in_unix: 1000,
        moved: moved.to_vec(),
        checks: checks.to_vec(),
    };
    may_use(&tube, &rule(), 1200)
}

fn first(u: &Use) -> bool {
    matches!(u, Use::CheckFirst { .. })
}

#[test]
fn a_tube_is_used_only_after_a_check_that_still_lasts() {
    assert_eq!(of(&[], &[check(1100, End::InPlace)]), Use::Checked);
    assert_eq!(of(&[], &[check(1200, End::InPlace)]), Use::Checked);
    assert!(first(&of(&[], &[])));
    assert!(first(&of(&[], &[check(1099, End::InPlace)])));
    assert!(first(&of(&[], &[check(1201, End::InPlace)])));
    let old = Rule {
        lasts_seconds: 1000,
        ..rule()
    };
    let tube = |at| Tube {
        put_in_unix: 1000,
        moved: vec![],
        checks: vec![check(at, End::InPlace)],
    };
    assert_eq!(may_use(&tube(1000), &old, 1200), Use::Checked);
    assert!(first(&may_use(&tube(999), &old, 1200)));
}

#[test]
fn a_tube_that_moved_since_its_check_is_checked_again() {
    let checked = [check(1150, End::InPlace)];
    assert_eq!(of(&[Some(1149)], &checked), Use::Checked);
    assert!(first(&of(&[Some(1150)], &checked)));
    assert!(first(&of(&[Some(1100), Some(1180)], &checked)));
    assert!(first(&of(&[None], &checked)));
}

#[test]
fn a_tube_found_elsewhere_is_not_used() {
    let (good, bad) = (check(1150, End::InPlace), check(1160, End::Elsewhere));
    assert_eq!(of(&[], &[good.clone(), bad.clone()]), Use::No);
    // Whoever made the check, however, and whatever another one of that moment says.
    let nameless = Check {
        by: "unknown".into(),
        way: "z".into(),
        ..bad.clone()
    };
    assert_eq!(of(&[None], &[check(1160, End::InPlace), nameless]), Use::No);
    // A later check that found it in place counts.
    assert_eq!(of(&[], &[bad, check(1170, End::InPlace)]), Use::Checked);
}

#[test]
fn a_check_that_does_not_count_needs_another() {
    let good = check(1150, End::InPlace);
    let later = |by: &str, way: &str, end| {
        let c = Check {
            by: by.into(),
            way: way.into(),
            ..check(1160, end)
        };
        of(&[], &[good.clone(), c])
    };
    assert_eq!(later("ann", " A ", End::InPlace), Use::Checked);
    assert!(first(&later("N/A", "a", End::InPlace)));
    assert!(first(&later("ann", "z", End::InPlace)));
    assert!(first(&later("ann", "unknown", End::InPlace)));
    assert!(first(&later("ann", "a", End::NotClear)));
    let tube = Tube {
        put_in_unix: 1000,
        moved: vec![],
        checks: vec![good.clone()],
    };
    let no_source = Rule {
        source: " ".into(),
        ..rule()
    };
    assert!(first(&may_use(&tube, &no_source, 1200)));
}

#[test]
fn a_check_after_now_cannot_authorise_use_or_clear_a_refusal() {
    for end in [End::Elsewhere, End::InPlace, End::NotClear] {
        let mut checks = [check(1200, End::InPlace), check(1201, end)];
        let answer = of(&[], &checks);
        assert!(matches!(&answer, Use::CheckFirst { reason } if reason.contains("after now")));
        checks.reverse();
        assert_eq!(of(&[], &checks), answer);
        checks[1].end = End::Elsewhere;
        assert_eq!(of(&[], &checks), Use::No);
    }
}
