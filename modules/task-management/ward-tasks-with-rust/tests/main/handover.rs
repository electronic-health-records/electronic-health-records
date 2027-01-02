use ward_tasks::handover::{Ack, Handover, Item, status};

const AT: i64 = 1_000;

fn item(id: &str, urgent: bool, by: Option<&str>) -> Item {
    Item {
        id: id.into(),
        urgent,
        acknowledged: by.map(|b| Ack {
            by: b.into(),
            at_unix: AT + 5,
        }),
    }
}

fn h(items: Vec<Item>) -> Handover {
    Handover {
        from: "alice".into(),
        to: "bob".into(),
        items,
        declared_empty: false,
    }
}

#[test]
fn complete_only_when_the_named_person_acknowledged_every_item() {
    let done = h(vec![
        item("a", false, Some("bob")),
        item("b", true, Some(" bob ")),
    ]);
    assert!(status(&done, AT, AT + 10, 60).complete);
    let one_missing = h(vec![item("a", false, Some("bob")), item("b", false, None)]);
    let s = status(&one_missing, AT, AT + 10, 60);
    assert!(!s.complete);
    assert_eq!((s.acknowledged, s.unacknowledged), (1, 1));
}

#[test]
fn an_acknowledgement_by_someone_else_or_by_nobody_does_not_count() {
    for by in ["carol", "", "  ", "alice"] {
        let s = status(&h(vec![item("a", false, Some(by))]), AT, AT + 10, 60);
        assert!(!s.complete, "{by:?}");
        assert_eq!(s.unacknowledged, 1);
    }
}

#[test]
fn a_handover_to_oneself_or_with_a_blank_name_is_not_complete() {
    let mut same = h(vec![item("a", false, Some("alice"))]);
    same.to = "alice".into();
    assert!(!status(&same, AT, AT + 10, 60).complete);
    let mut blank = h(vec![item("a", false, Some("bob"))]);
    blank.to = "  ".into();
    assert!(!status(&blank, AT, AT + 10, 60).complete);
}

#[test]
fn an_empty_list_is_complete_only_when_it_was_declared_empty() {
    assert!(!status(&h(vec![]), AT, AT + 10, 60).complete);
    let mut declared = h(vec![]);
    declared.declared_empty = true;
    assert!(status(&declared, AT, AT + 10, 60).complete);
}

#[test]
fn declaring_empty_and_listing_items_is_a_contradiction() {
    let mut both = h(vec![item("a", false, Some("bob"))]);
    both.declared_empty = true;
    let s = status(&both, AT, AT + 10, 60);
    assert!(!s.complete);
    assert!(!s.problems.is_empty());
}

#[test]
fn an_urgent_item_is_overdue_only_after_the_deadline() {
    let list = h(vec![
        item("a", true, None),
        item("b", false, None),
        item("c", true, Some("bob")),
    ]);
    assert_eq!(status(&list, AT, AT + 60, 60).urgent_overdue, 0);
    assert_eq!(status(&list, AT, AT + 61, 60).urgent_overdue, 1);
}

#[test]
fn a_deadline_that_overflows_counts_nothing_overdue() {
    let list = h(vec![item("a", true, None)]);
    assert_eq!(status(&list, i64::MAX, 0, 60).urgent_overdue, 0);
}

#[test]
fn it_arrives_through_serde_and_still_needs_the_named_person() {
    let json = r#"{"from":"alice","to":"bob","items":[{"id":"a","urgent":false,"acknowledged":{"by":"","at_unix":1000}}],"declared_empty":false}"#;
    let parsed: Handover = serde_json::from_str(json).unwrap();
    assert!(!status(&parsed, AT, AT, 60).complete);
}

#[test]
fn an_acknowledgement_after_the_current_time_does_not_count() {
    let list = h(vec![item("a", true, Some("bob"))]);
    assert!(status(&list, AT, AT + 5, 60).complete);
    let s = status(&list, AT, AT + 4, 2);
    assert!(!s.complete);
    assert_eq!(
        (s.acknowledged, s.unacknowledged, s.urgent_overdue),
        (0, 1, 1)
    );
}

#[test]
fn a_handover_after_the_current_time_is_not_complete() {
    let mut declared = h(vec![]);
    declared.declared_empty = true;
    assert!(status(&declared, AT, AT, 60).complete);
    let s = status(&declared, AT + 1, AT, 60);
    assert!(!s.complete);
    assert_eq!(s.problems.len(), 1);
}

#[test]
fn either_person_left_blank_is_said() {
    for (from, to) in [("alice", " "), ("", "bob"), ("", "")] {
        let mut blank = h(vec![item("a", false, None)]);
        (blank.from, blank.to) = (from.into(), to.into());
        assert_eq!(
            status(&blank, AT, AT + 10, 60).problems,
            ["the outgoing or the incoming person is not named"],
            "{from:?} {to:?}"
        );
    }
}

#[test]
fn an_acknowledgement_before_handover_cannot_clear_an_urgent_item() {
    let list = h(vec![item("a", true, Some("bob"))]); // acknowledged at AT + 5
    let s = status(&list, AT + 6, AT + 10, 2);
    assert_eq!(
        (s.acknowledged, s.unacknowledged, s.urgent_overdue),
        (0, 1, 1)
    );
    assert!(!s.complete);
    assert!(status(&list, AT + 5, AT + 5, 2).complete);
}

#[test]
fn a_handover_to_oneself_written_in_other_capitals_is_not_complete() {
    let mut same = h(vec![item("a", false, Some("Alice"))]);
    same.to = "Alice".into();
    assert!(!status(&same, AT, AT + 10, 60).complete);
}

/// TM-5: "distinct named people". A word typed where nobody was named names nobody.
#[test]
fn a_word_for_nothing_names_nobody() {
    for nobody in ["unknown", "N/A", "-", "tbc"] {
        let mut to_nobody = h(vec![item("a", true, Some(nobody))]);
        to_nobody.to = nobody.into();
        let s = status(&to_nobody, AT, AT + 100, 60);
        assert!(!s.complete, "{nobody:?}");
        assert_eq!((s.unacknowledged, s.urgent_overdue), (1, 1), "{nobody:?}");
        let mut from_nobody = h(vec![item("a", false, Some("bob"))]);
        from_nobody.from = nobody.into();
        assert!(
            !status(&from_nobody, AT, AT + 10, 60).complete,
            "{nobody:?}"
        );
    }
}
