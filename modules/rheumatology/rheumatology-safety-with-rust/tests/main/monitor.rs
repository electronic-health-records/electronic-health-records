use rheumatology_safety::monitor::{Asked, Outcome, Problem, Rule, Test, Tests, check};

fn asked(name: &str, within_seconds: i64) -> Asked {
    Asked {
        name: name.into(),
        within_seconds,
    }
}

// Invented tests and times.
fn rule() -> Rule {
    Rule {
        source: "test".into(),
        tests: vec![asked("Alpha", 100), asked("beta", 500)],
    }
}

fn looked(by: &str, acceptable: bool) -> Outcome {
    Outcome::LookedAt {
        by: by.into(),
        acceptable,
    }
}

fn test(name: &str, taken_unix: i64, outcome: Outcome) -> Test {
    Test {
        name: name.into(),
        taken_unix,
        outcome,
    }
}

/// The second test is in order; the first is as given.
fn of(alphas: &[(i64, Outcome)]) -> Tests {
    let mut list = vec![test("beta", 500, looked("ann", true))];
    list.extend(alphas.iter().map(|(at, o)| test(" alpha ", *at, o.clone())));
    check(&list, &rule(), 1000)
}

fn problem(p: Problem) -> Tests {
    Tests::Problems {
        list: vec![("Alpha".into(), p)],
    }
}

#[test]
fn recent_and_acceptable_tests_are_in_order() {
    assert_eq!(of(&[(900, looked("ann", true))]), Tests::InOrder);
    assert_eq!(of(&[(1000, looked("ann", true))]), Tests::InOrder);
}

#[test]
fn each_problem_is_told() {
    assert_eq!(of(&[]), problem(Problem::None));
    assert_eq!(of(&[(1001, looked("ann", true))]), problem(Problem::Future));
    assert_eq!(of(&[(899, looked("ann", true))]), problem(Problem::TooOld));
    assert_eq!(of(&[(950, Outcome::NotBack)]), problem(Problem::NotBack));
    assert_eq!(
        of(&[(950, Outcome::NotLookedAt)]),
        problem(Problem::NotLookedAt)
    );
    assert_eq!(
        of(&[(950, looked("N/A", true))]),
        problem(Problem::NotLookedAt)
    );
    assert_eq!(
        of(&[(950, looked("ann", false))]),
        problem(Problem::NotAcceptable)
    );
    assert_eq!(
        of(&[(950, looked("N/A", false))]),
        problem(Problem::NotAcceptable)
    );
    let none = vec![
        ("Alpha".into(), Problem::None),
        ("beta".into(), Problem::None),
    ];
    assert_eq!(check(&[], &rule(), 1000), Tests::Problems { list: none });
}

#[test]
fn an_older_good_result_does_not_stand_in() {
    let good = (950, looked("ann", true));
    assert_eq!(
        of(&[good.clone(), (960, Outcome::NotBack)]),
        problem(Problem::NotBack)
    );
    assert_eq!(
        of(&[(960, looked("ann", false)), good.clone()]),
        problem(Problem::NotAcceptable)
    );
    assert_eq!(
        of(&[(940, looked("ann", false)), good.clone()]),
        Tests::InOrder
    );
    // Two of one moment: the worse one counts.
    let both = [good, (950, Outcome::NotBack), (950, looked("ann", false))];
    assert_eq!(of(&both), problem(Problem::NotAcceptable));
}

#[test]
fn a_rule_that_makes_no_sense_is_unknown() {
    let list = [test("alpha", 950, looked("ann", true))];
    let with = |source: &str, tests: Vec<Asked>| {
        let r = Rule {
            source: source.into(),
            tests,
        };
        check(&list, &r, 1000)
    };
    assert_eq!(with("test", vec![asked("alpha", 100)]), Tests::InOrder);
    assert_eq!(with("unknown", vec![asked("alpha", 100)]), Tests::Unknown);
    assert_eq!(with("test", vec![]), Tests::Unknown);
    let nameless = vec![asked("alpha", 100), asked("?", 100)];
    assert_eq!(with("test", nameless), Tests::Unknown);
}

#[test]
fn a_future_test_prevents_an_older_pass_and_preserves_other_problems() {
    for outcome in [looked("ann", false), looked("ann", true), Outcome::NotBack] {
        let mut tests = [(1000, looked("ann", true)), (1001, outcome)];
        let answer = of(&tests);
        assert_eq!(answer, problem(Problem::Future));
        tests.reverse();
        assert_eq!(of(&tests), answer);
        tests[1].1 = looked("ann", false);
        assert_eq!(of(&tests), problem(Problem::NotAcceptable));
    }
    let valid = [
        test("alpha", 1000, looked("ann", true)),
        test("beta", 1000, looked("ann", true)),
        test("other", 1001, Outcome::NotBack),
    ];
    assert_eq!(check(&valid, &rule(), 1000), Tests::InOrder);
}
