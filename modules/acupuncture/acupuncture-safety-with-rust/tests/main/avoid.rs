use acupuncture_safety::avoid::{Avoid, Has, Row, Table, avoid};

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_string()).collect()
}

fn row(point: &str, condition: &str) -> Row {
    Row {
        point: point.into(),
        condition: condition.into(),
    }
}

// Invented: leave "p1" alone with "alpha", and "p2" with "beta".
fn table() -> Table {
    Table {
        source: "test".into(),
        conditions: names(&["alpha", "beta"]),
        rows: vec![row("p1", "alpha"), row("p2", "Beta")],
    }
}

fn has(alpha: Option<bool>, beta: Option<bool>) -> Vec<Has> {
    vec![
        Has {
            condition: "Alpha".into(),
            has: alpha,
        },
        Has {
            condition: "beta ".into(),
            has: beta,
        },
    ]
}

fn of(planned: &[&str], answers: &[Has]) -> Avoid {
    avoid(&names(planned), answers, &table())
}

fn unknown(list: &[&str]) -> Avoid {
    Avoid::Unknown {
        not_known: names(list),
    }
}

#[test]
fn a_point_is_left_alone_only_with_its_condition() {
    let leave = |rows: &[Row], not_known: &[&str]| Avoid::Leave {
        rows: rows.to_vec(),
        not_known: names(not_known),
    };
    assert_eq!(
        of(&["P1", "p3"], &has(Some(true), Some(false))),
        leave(&[row("p1", "alpha")], &[])
    );
    assert_eq!(
        of(&["p2"], &has(Some(true), Some(false))),
        Avoid::NothingAgainst
    );
    assert_eq!(
        of(&["p1", "p2"], &has(Some(false), Some(false))),
        Avoid::NothingAgainst
    );
    assert_eq!(
        of(&["p1"], &has(Some(true), None)),
        leave(&[row("p1", "alpha")], &["beta"])
    );
}

#[test]
fn a_condition_that_nobody_asked_about_is_not_absent() {
    assert_eq!(of(&["p1"], &has(None, Some(false))), unknown(&["alpha"]));
    assert_eq!(of(&["p1"], &[]), unknown(&["alpha", "beta"]));
    // Even when no planned point turns on it: the plan may change.
    assert_eq!(of(&["p3"], &has(Some(false), None)), unknown(&["beta"]));
}

#[test]
fn of_two_answers_yes_counts() {
    let mut both = has(Some(false), Some(false));
    both.extend(has(Some(true), None));
    assert!(matches!(of(&["p1"], &both), Avoid::Leave { .. }));
}

#[test]
fn a_plan_or_a_table_that_makes_no_sense_is_unknown() {
    let fine = has(Some(false), Some(false));
    assert_eq!(of(&[], &fine), unknown(&[]));
    assert_eq!(of(&["p1", "?"], &fine), unknown(&[]));
    for bad in [
        Table {
            source: "n/a".into(),
            ..table()
        },
        Table {
            conditions: vec![],
            rows: vec![],
            ..table()
        },
        Table {
            conditions: names(&["alpha", "beta", "-"]),
            ..table()
        },
        Table {
            rows: vec![row("", "alpha")],
            ..table()
        },
        // This row could never apply, because nobody is asked about it.
        Table {
            rows: vec![row("p1", "gamma")],
            ..table()
        },
    ] {
        assert_eq!(avoid(&names(&["p1"]), &fine, &bad), unknown(&[]), "{bad:?}");
    }
    let no_rows = Table {
        rows: vec![],
        ..table()
    };
    assert_eq!(
        avoid(&names(&["p1"]), &fine, &no_rows),
        Avoid::NothingAgainst
    );
}
