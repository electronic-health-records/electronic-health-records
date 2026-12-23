use patient_flow::discharge::{Answer, Discharge, status};
use std::collections::BTreeMap;

const NOW: i64 = 1_000_000;

fn criteria() -> Vec<String> {
    ["one", "two"].iter().map(|s| (*s).to_string()).collect()
}

fn answers(list: Vec<(&str, Answer)>) -> BTreeMap<String, Answer> {
    list.into_iter().map(|(k, v)| (k.to_string(), v)).collect()
}

fn met_all() -> BTreeMap<String, Answer> {
    answers(vec![
        ("one", Answer::Met),
        (
            "two",
            Answer::NotApplicable {
                reason: "none".into(),
            },
        ),
    ])
}

#[test]
fn nothing_recorded_is_not_ready_and_never_met() {
    assert_eq!(
        status(&criteria(), &BTreeMap::new(), None, None, NOW),
        Discharge::NotReady {
            unrecorded: 2,
            not_met: 0
        }
    );
}

#[test]
fn every_criterion_met_or_not_applicable_with_a_reason_is_ready_and_the_wait_is_counted() {
    assert_eq!(
        status(&criteria(), &met_all(), Some(NOW - 90), None, NOW),
        Discharge::Ready {
            waiting_seconds: Some(90)
        }
    );
}

#[test]
fn ready_with_no_ready_time_has_an_unknown_wait_never_zero() {
    assert_eq!(
        status(&criteria(), &met_all(), None, None, NOW),
        Discharge::Ready {
            waiting_seconds: None
        }
    );
}

#[test]
fn one_not_met_stops_it() {
    let a = answers(vec![
        ("one", Answer::Met),
        (
            "two",
            Answer::NotMet {
                reason: "no transport".into(),
            },
        ),
    ]);
    assert_eq!(
        status(&criteria(), &a, Some(NOW), None, NOW),
        Discharge::NotReady {
            unrecorded: 0,
            not_met: 1
        }
    );
}

#[test]
fn a_blank_reason_is_unrecorded_even_through_serde() {
    let a: BTreeMap<String, Answer> =
        serde_json::from_str(r#"{"one":"Met","two":{"NotApplicable":{"reason":" "}}}"#).unwrap();
    assert_eq!(
        status(&criteria(), &a, Some(NOW), None, NOW),
        Discharge::NotReady {
            unrecorded: 1,
            not_met: 0
        }
    );
}

#[test]
fn no_criteria_is_never_ready() {
    assert!(matches!(
        status(&[], &BTreeMap::new(), Some(NOW), None, NOW),
        Discharge::NotReady { .. }
    ));
}

#[test]
fn a_patient_who_left_has_left() {
    assert_eq!(
        status(&criteria(), &BTreeMap::new(), None, Some(NOW), NOW),
        Discharge::Left
    );
}

#[test]
fn a_ready_time_in_the_future_is_unknown() {
    assert!(matches!(
        status(&criteria(), &met_all(), Some(NOW + 1), None, NOW),
        Discharge::Unknown { .. }
    ));
    assert!(matches!(
        status(&criteria(), &met_all(), Some(i64::MAX), None, i64::MIN),
        Discharge::Unknown { .. }
    ));
}

#[test]
fn a_leaving_time_after_the_current_time_is_unknown_never_left() {
    let at = |left| status(&criteria(), &met_all(), None, Some(left), NOW);
    assert_eq!(at(NOW), Discharge::Left);
    assert!(matches!(at(NOW + 1), Discharge::Unknown { .. }));
}
