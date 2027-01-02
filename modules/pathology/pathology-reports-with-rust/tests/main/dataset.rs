use pathology_reports::dataset::{Answer, Item, Lacking, OnlyIf, lacking};
use std::collections::BTreeMap;

fn item(key: &str, only_if: Option<(&str, &str)>) -> Item {
    Item {
        key: key.into(),
        only_if: only_if.map(|(item, is)| OnlyIf {
            item: item.into(),
            is: is.into(),
        }),
    }
}

// Invented items: not a real dataset.
fn items() -> Vec<Item> {
    vec![item("seen", None), item("how-much", Some(("seen", "yes")))]
}

fn value(v: &str) -> Answer {
    Answer::Recorded { value: v.into() }
}

fn with(answers: &[(&str, Answer)]) -> Lacking {
    let map: BTreeMap<String, Answer> = answers
        .iter()
        .map(|(k, v)| ((*k).to_string(), v.clone()))
        .collect();
    lacking(&items(), &map)
}

#[test]
fn a_report_with_every_answer_is_complete() {
    assert!(with(&[("seen", value("yes")), ("how-much", value("3"))]).is_complete());
    assert!(with(&[("seen", value("no"))]).is_complete());
    let cannot = Answer::CannotAssess {
        reason: "the sample was too small".into(),
    };
    assert!(with(&[("seen", value("yes")), ("how-much", cannot)]).is_complete());
}

#[test]
fn a_blank_is_not_an_answer() {
    let blanks = [value(" "), Answer::CannotAssess { reason: " ".into() }];
    for blank in blanks {
        let l = with(&[("seen", value("yes")), ("how-much", blank)]);
        assert_eq!(l.missing, ["how-much"]);
        assert!(!l.is_complete());
    }
    assert_eq!(with(&[("seen", value("yes"))]).missing, ["how-much"]);
}

#[test]
fn an_item_that_depends_on_a_missing_one_is_undecided() {
    let l = with(&[]);
    assert_eq!(
        (l.missing.as_slice(), l.undecided.as_slice()),
        (&["seen".to_string()][..], &["how-much".to_string()][..])
    );
    let l = with(&[("seen", value(" "))]);
    assert_eq!((l.missing.len(), l.undecided.len()), (1, 1));
    let l = with(&[(
        "seen",
        Answer::CannotAssess {
            reason: "torn".into(),
        },
    )]);
    assert_eq!((l.missing.len(), l.undecided.len()), (0, 1));
    assert!(!l.is_complete());
}

#[test]
fn a_dataset_of_any_size_can_be_used() {
    let answers: BTreeMap<String, Answer> =
        ["a", "b", "c"].map(|k| (k.to_string(), value("x"))).into();
    let items = [
        item("a", None),
        item("b", None),
        item("c", Some(("a", "x"))),
    ];
    for n in 1..=3 {
        assert!(lacking(&items[..n], &answers).is_complete(), "{n}");
    }
}

#[test]
fn a_dataset_that_cannot_be_used_completes_nothing() {
    let none = BTreeMap::new();
    assert!(!lacking(&[], &none).is_complete());
    let answers: BTreeMap<String, Answer> =
        [("a".to_string(), value("x")), (" ".to_string(), value("x"))].into();
    for bad in [
        vec![item("a", None), item("a", None)],
        vec![item(" ", None)],
        vec![item("a", Some(("a", "x")))],
        vec![item("a", None), item("b", Some(("z", "x")))],
    ] {
        assert!(!lacking(&bad, &answers).dataset.is_empty(), "{bad:?}");
    }
}

#[test]
fn a_condition_holds_whatever_the_capitals_and_a_blank_one_is_a_fault() {
    let l = with(&[("seen", value("Yes"))]);
    assert_eq!(l.missing, ["how-much"]);
    let blank = vec![item("seen", None), item("how-much", Some(("seen", " ")))];
    let answers = BTreeMap::from([("seen".to_string(), value("yes"))]);
    assert!(!lacking(&blank, &answers).is_complete());
}

/// PTH-2: what depends on an item that does not apply does not apply either, whatever was left in the one between.
#[test]
fn a_condition_on_an_item_that_does_not_apply_does_not_apply() {
    let items = [
        item("seen", None),
        item("kind", Some(("seen", "yes"))),
        item("depth", Some(("kind", "deep"))),
    ];
    let mut answers = BTreeMap::from([("seen".to_string(), value("no"))]);
    assert!(
        lacking(&items, &answers).is_complete(),
        "{:?}",
        lacking(&items, &answers)
    );
    answers.insert("kind".to_string(), value("deep"));
    assert!(
        lacking(&items, &answers).is_complete(),
        "{:?}",
        lacking(&items, &answers)
    );
    answers.insert("seen".to_string(), value("yes"));
    assert_eq!(lacking(&items, &answers).missing, ["depth"]);
}

/// A circle of conditions is a fault in the dataset, not a loop.
#[test]
fn a_circle_of_conditions_is_a_fault() {
    let items = [item("a", Some(("b", "x"))), item("b", Some(("a", "x")))];
    let l = lacking(&items, &BTreeMap::new());
    assert!(!l.dataset.is_empty() && !l.is_complete(), "{l:?}");
}
