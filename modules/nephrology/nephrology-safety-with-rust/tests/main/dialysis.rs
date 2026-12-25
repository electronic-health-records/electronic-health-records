use nephrology_safety::dialysis::{Outcome, Plan, Session, Standing, standing};

fn session(at_unix: i64, outcome: Outcome) -> Session {
    Session {
        at_unix,
        outcome,
        by: "ann".into(),
    }
}

fn plan() -> Plan {
    Plan {
        source: "test".into(),
        longest_gap_seconds: 100,
    }
}

fn at(sessions: &[Session], now: i64) -> Standing {
    standing(sessions, Some(&plan()), now)
}

fn unknown(s: &Standing) -> bool {
    matches!(s, Standing::Unknown { .. })
}

#[test]
fn the_edge_of_the_gap() {
    let done = [session(50, Outcome::Whole), session(20, Outcome::Whole)];
    let in_time = Standing::InTime {
        due_by_unix: 150,
        not_counted: 0,
    };
    let overdue = Standing::Overdue {
        since_unix: 150,
        not_counted: 0,
    };
    assert_eq!(at(&done, 50), in_time);
    assert_eq!(at(&done, 150), in_time);
    assert_eq!(at(&done, 151), overdue);
}

#[test]
fn a_session_cut_short_or_missed_is_not_dialysis() {
    let nameless = Session {
        by: "unknown".into(),
        ..session(140, Outcome::Whole)
    };
    let list = [
        session(10, Outcome::Missed),
        session(50, Outcome::Whole),
        session(100, Outcome::CutShort),
        session(120, Outcome::Missed),
        nameless,
        session(161, Outcome::Whole),
    ];
    assert_eq!(
        at(&list, 160),
        Standing::Overdue {
            since_unix: 150,
            not_counted: 3
        }
    );
    assert_eq!(
        at(&list, 110),
        Standing::InTime {
            due_by_unix: 150,
            not_counted: 1
        }
    );
}

#[test]
fn with_no_session_or_no_plan_it_is_unknown() {
    let done = [session(50, Outcome::Whole)];
    assert!(unknown(&at(&[], 60)));
    assert!(unknown(&at(&[session(50, Outcome::CutShort)], 60)));
    assert!(unknown(&at(&done, 49)));
    assert!(unknown(&standing(&done, None, 60)));
    for (source, gap) in [("N/A", 100), ("test", 0), ("test", i64::MAX)] {
        let p = Plan {
            source: source.into(),
            longest_gap_seconds: gap,
        };
        assert!(unknown(&standing(&done, Some(&p), 60)), "{p:?}");
    }
}
