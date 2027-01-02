use gynaecology_safety::recall::{Outcome, Recall, Stopped, Test, recall};
use std::collections::BTreeMap;

fn test(at: i64, outcome: Outcome) -> Test {
    Test {
        taken_unix: at,
        outcome,
    }
}

fn result(at: i64, words: &str) -> Test {
    test(at, Outcome::Result(words.into()))
}

fn of(tests: &[Test], now: i64) -> Recall {
    let intervals = BTreeMap::from([
        ("clear".to_string(), 100),
        ("none".to_string(), 0),
        ("long".to_string(), i64::MAX),
    ]);
    recall(tests, None, &intervals, now)
}

fn needs_a_person(r: &Recall) -> bool {
    matches!(r, Recall::NeedsAPerson { .. })
}

#[test]
fn the_next_test_is_counted_from_the_newest() {
    let tests = [result(500, "clear"), result(100, "clear")];
    assert_eq!(
        of(&tests, 500),
        Recall::DueAt {
            at_unix: 600,
            overdue: false
        }
    );
    assert_eq!(
        of(&tests, 600),
        Recall::DueAt {
            at_unix: 600,
            overdue: false
        }
    );
    assert_eq!(
        of(&tests, 601),
        Recall::DueAt {
            at_unix: 600,
            overdue: true
        }
    );
}

#[test]
fn a_test_that_could_not_be_read_needs_a_repeat() {
    assert_eq!(
        of(
            &[result(100, "clear"), test(150, Outcome::CouldNotRead)],
            160
        ),
        Recall::Repeat
    );
    assert_eq!(
        of(
            &[result(170, "clear"), test(150, Outcome::CouldNotRead)],
            180
        ),
        Recall::DueAt {
            at_unix: 270,
            overdue: false
        }
    );
}

#[test]
fn a_test_with_no_result_is_waited_for() {
    assert_eq!(
        of(&[result(100, "clear"), test(150, Outcome::Waiting)], 160),
        Recall::Waiting
    );
}

#[test]
fn no_test_is_not_up_to_date() {
    assert_eq!(of(&[], 100), Recall::NoTest);
}

#[test]
fn what_the_intervals_do_not_cover_needs_a_person() {
    for words in ["changed", "none", "long"] {
        assert!(needs_a_person(&of(&[result(100, words)], 160)), "{words}");
    }
    assert!(needs_a_person(&of(&[result(161, "clear")], 160)));
    assert!(needs_a_person(&of(
        &[result(100, "clear"), test(100, Outcome::Waiting)],
        160
    )));
}

#[test]
fn recall_stops_only_for_a_reason_and_by_somebody() {
    let stop = |reason: &str, by: &str| {
        let s = Stopped {
            reason: reason.into(),
            by: by.into(),
        };
        recall(&[], Some(&s), &BTreeMap::new(), 100)
    };
    assert_eq!(stop("they asked", "ann"), Recall::Stopped);
    assert!(needs_a_person(&stop(" ", "ann")));
    assert!(needs_a_person(&stop("they asked", "")));
}

#[test]
fn a_word_for_nothing_stops_no_recall() {
    let stopped = Stopped {
        reason: "moved away".into(),
        by: "unknown".into(),
    };
    let got = recall(&[], Some(&stopped), &BTreeMap::new(), 100);
    assert!(needs_a_person(&got), "{got:?}");
}
