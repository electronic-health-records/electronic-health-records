use vaccination_safety::trace::{Dose, Trace, trace};

fn dose(person: &str, product: Option<&str>, batch: Option<&str>) -> Dose {
    Dose {
        person: person.into(),
        product: product.map(String::from),
        batch: batch.map(String::from),
    }
}

fn run(doses: &[Dose]) -> (Vec<String>, Vec<String>, usize) {
    match trace(doses, "alpha", "B1") {
        Trace::Traced {
            affected,
            cannot_rule_out,
            no_person,
        } => (affected, cannot_rule_out, no_person),
        Trace::Unknown { reason } => panic!("{reason}"),
    }
}

#[test]
fn the_batch_is_found_whatever_its_case_and_another_is_left_out() {
    let (affected, maybe, _) = run(&[
        dose("p1", Some("Alpha"), Some(" b1 ")),
        dose("p2", Some("alpha"), Some("B2")),
        dose("p3", Some("beta"), None),
    ]);
    assert_eq!(affected, vec!["p1".to_string()]);
    assert!(maybe.is_empty());
}

#[test]
fn a_dose_with_no_batch_cannot_be_ruled_out() {
    let (affected, maybe, _) = run(&[
        dose("p1", Some("alpha"), None),
        dose("p2", Some("alpha"), Some(" ")),
        dose("p3", None, None),
        dose("p4", None, Some("B1")),
    ]);
    assert!(affected.is_empty());
    assert_eq!(maybe, ["p1", "p2", "p3", "p4"].map(String::from).to_vec());
}

#[test]
fn the_batch_with_another_product_cannot_be_ruled_out() {
    let (affected, maybe, _) = run(&[dose("p1", Some("beta"), Some("B1"))]);
    assert!(affected.is_empty());
    assert_eq!(maybe, vec!["p1".to_string()]);
}

#[test]
fn a_person_is_listed_once_and_as_affected_when_they_are() {
    let (affected, maybe, _) = run(&[
        dose("p1", Some("alpha"), None),
        dose("p1", Some("alpha"), Some("B1")),
        dose(" p1 ", Some("alpha"), Some("B1")),
    ]);
    assert_eq!(affected, vec!["p1".to_string()]);
    assert!(maybe.is_empty());
}

#[test]
fn a_dose_with_no_person_is_counted_not_dropped() {
    let (affected, maybe, no_person) = run(&[
        dose(" ", Some("alpha"), Some("B1")),
        dose("", Some("alpha"), None),
        dose("", Some("alpha"), Some("B2")),
    ]);
    assert!(affected.is_empty() && maybe.is_empty());
    assert_eq!(no_person, 2);
}

#[test]
fn a_recall_with_no_product_or_batch_is_unknown_never_nobody() {
    for (product, batch) in [("", "B1"), ("alpha", " ")] {
        assert!(matches!(trace(&[], product, batch), Trace::Unknown { .. }));
    }
}

#[test]
fn a_word_for_no_batch_cannot_be_ruled_out() {
    for word in ["unknown", "N/A", "Not recorded", "-"] {
        let (affected, maybe, no_person) = run(&[
            dose("p1", Some("alpha"), Some(word)),
            dose("p2", Some(word), Some("B1")),
            dose(word, Some("alpha"), Some("B1")),
        ]);
        assert!(affected.is_empty(), "{word}");
        assert_eq!(maybe, ["p1", "p2"].map(String::from).to_vec(), "{word}");
        assert_eq!(no_person, 1, "{word}");
        for (product, batch) in [(word, "B1"), ("alpha", word)] {
            assert!(matches!(trace(&[], product, batch), Trace::Unknown { .. }));
        }
    }
}

/// VX-6: a batch written with a space or a hyphen in one place and not the other cannot be ruled out.
#[test]
fn a_batch_written_with_other_punctuation_cannot_be_ruled_out() {
    let (affected, maybe, _) = run(&[
        dose("p1", Some("alpha"), Some("B 1")),
        dose("p2", Some("alpha"), Some("b-1")),
        dose("p3", Some("beta"), Some("B.1")),
        dose("p4", Some("alpha"), Some("B-2")),
    ]);
    assert!(affected.is_empty());
    assert_eq!(maybe, ["p1", "p2", "p3"].map(String::from).to_vec());
}
