use std::collections::BTreeMap;
use theatre_safety::checklist::{Answer, progress};

fn items() -> Vec<String> {
    ["one", "two", "three"]
        .iter()
        .map(|s| (*s).to_string())
        .collect()
}

fn answers(list: Vec<(&str, Answer)>) -> BTreeMap<String, Answer> {
    list.into_iter().map(|(k, v)| (k.to_string(), v)).collect()
}

#[test]
fn nothing_answered_is_all_unrecorded_and_may_not_proceed() {
    let p = progress(&items(), &BTreeMap::new());
    assert_eq!((p.done, p.unrecorded), (0, 3));
    assert!(!p.may_proceed);
}

#[test]
fn every_item_done_or_not_applicable_with_a_reason_may_proceed() {
    let a = answers(vec![
        ("one", Answer::Done),
        ("two", Answer::Done),
        (
            "three",
            Answer::NotApplicable {
                reason: "no implant".into(),
            },
        ),
    ]);
    let p = progress(&items(), &a);
    assert!(p.may_proceed);
    assert_eq!((p.done, p.not_applicable), (2, 1));
}

#[test]
fn one_item_not_done_stops_the_phase_whatever_the_reason() {
    let a = answers(vec![
        ("one", Answer::Done),
        ("two", Answer::Done),
        (
            "three",
            Answer::NotDone {
                reason: "waiting for the scan".into(),
            },
        ),
    ]);
    let p = progress(&items(), &a);
    assert_eq!(p.not_done, 1);
    assert!(!p.may_proceed);
}

#[test]
fn a_blank_reason_is_unrecorded_even_through_serde() {
    let a: BTreeMap<String, Answer> = serde_json::from_str(
        r#"{"one":"Done","two":"Done","three":{"NotApplicable":{"reason":"  "}}}"#,
    )
    .unwrap();
    let p = progress(&items(), &a);
    assert_eq!(p.unrecorded, 1);
    assert!(!p.may_proceed);
}

#[test]
fn an_answer_about_an_item_not_in_the_phase_is_ignored() {
    let a = answers(vec![("zeta", Answer::Done)]);
    assert_eq!(progress(&items(), &a).done, 0);
}

#[test]
fn a_phase_with_no_items_may_not_proceed() {
    assert!(!progress(&[], &BTreeMap::new()).may_proceed);
}

#[test]
fn not_done_with_a_blank_reason_is_unrecorded() {
    let reason = String::from("  ");
    let a = answers(vec![("one", Answer::NotDone { reason })]);
    let p = progress(&items(), &a);
    assert_eq!((p.not_done, p.unrecorded), (0, 3));
}

#[test]
fn a_reason_that_says_nothing_leaves_the_item_unrecorded() {
    for reason in ["-", ".", "unknown", "N/A"] {
        let a = answers(vec![
            ("one", Answer::Done),
            ("two", Answer::Done),
            (
                "three",
                Answer::NotApplicable {
                    reason: reason.into(),
                },
            ),
        ]);
        let p = progress(&items(), &a);
        assert!(!p.may_proceed, "{reason}");
        assert_eq!(p.unrecorded, 1, "{reason}");
    }
}
