use pharmacy_safety::reconcile::{Decision, reconcile};
use std::collections::BTreeMap;

fn list(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| (*s).to_string()).collect()
}

fn decisions(items: Vec<(&str, Decision)>) -> BTreeMap<String, Decision> {
    items.into_iter().map(|(k, v)| (k.to_string(), v)).collect()
}

#[test]
fn nothing_decided_is_everything_undecided_and_not_complete() {
    let r = reconcile(&list(&["alpha", "beta"]), &BTreeMap::new());
    assert_eq!(r.undecided, list(&["alpha", "beta"]));
    assert!(!r.complete);
}

#[test]
fn every_medicine_decided_is_complete() {
    let d = decisions(vec![
        ("alpha", Decision::Continue),
        (
            "Beta",
            Decision::Stop {
                reason: "no longer needed".into(),
            },
        ),
    ]);
    let r = reconcile(&list(&["alpha", " beta "]), &d);
    assert!(r.complete);
    assert_eq!(r.decided.len(), 2);
}

#[test]
fn a_change_or_stop_with_a_blank_reason_is_undecided() {
    let d = decisions(vec![
        (
            "alpha",
            Decision::Change {
                reason: "  ".into(),
            },
        ),
        ("beta", Decision::Stop { reason: "".into() }),
    ]);
    let r = reconcile(&list(&["alpha", "beta"]), &d);
    assert_eq!(r.undecided.len(), 2);
    assert!(!r.complete);
}

#[test]
fn a_decision_about_something_not_on_the_list_is_unexpected_not_ignored() {
    let d = decisions(vec![
        ("alpha", Decision::Continue),
        ("zeta", Decision::Continue),
    ]);
    let r = reconcile(&list(&["alpha"]), &d);
    assert_eq!(r.unexpected, list(&["zeta"]));
    assert!(r.complete);
}

#[test]
fn an_empty_list_is_not_complete() {
    assert!(!reconcile(&[], &BTreeMap::new()).complete);
}

#[test]
fn it_arrives_through_serde_with_a_blank_reason_and_still_counts_as_undecided() {
    let d: BTreeMap<String, Decision> =
        serde_json::from_str(r#"{"alpha":{"Stop":{"reason":" "}}}"#).unwrap();
    assert!(!reconcile(&list(&["alpha"]), &d).complete);
}

#[test]
fn decisions_that_clash_leave_the_medicine_undecided() {
    let stop = || Decision::Stop {
        reason: "bleeding".into(),
    };
    for (first, second) in [(stop(), Decision::Continue), (Decision::Continue, stop())] {
        let d = decisions(vec![("Alpha", first), ("alpha", second)]);
        let r = reconcile(&list(&["alpha"]), &d);
        assert_eq!(r.undecided, list(&["alpha"]));
        assert!(!r.complete);
    }
    // The same decision written twice is one decision.
    let d = decisions(vec![("Alpha", stop()), ("alpha", stop())]);
    assert!(reconcile(&list(&["alpha"]), &d).complete);
}

#[test]
fn a_medicine_with_no_name_on_the_list_is_undecided_whatever_was_decided() {
    let d = decisions(vec![
        ("alpha", Decision::Continue),
        ("", Decision::Continue),
    ]);
    let r = reconcile(&list(&["alpha", " "]), &d);
    assert_eq!(r.decided, list(&["alpha"]));
    assert_eq!(r.undecided, list(&[""]));
    assert!(!r.complete);
}

/// RX-4: a medicine listed with no name is undecided, and a word for nothing is no name.
#[test]
fn a_medicine_listed_as_unknown_is_undecided_whatever_was_decided() {
    for nameless in ["unknown", "N/A", "-"] {
        let r = reconcile(
            &list(&[nameless]),
            &decisions(vec![(nameless, Decision::Continue)]),
        );
        assert!(r.decided.is_empty(), "{nameless:?}");
        assert!(!r.complete, "{nameless:?}");
    }
}
