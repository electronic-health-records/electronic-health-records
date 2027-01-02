use radiology_safety::screening::{Against, Answer, Asked, Implant, ImplantSafety, against};

fn questions() -> Vec<String> {
    vec!["first".into(), "second".into()]
}

fn asked(second: Option<Answer>, at: i64) -> Asked {
    let mut answers = std::collections::BTreeMap::from([("first".to_string(), Answer::No)]);
    if let Some(answer) = second {
        answers.insert("second".to_string(), answer);
    }
    Asked {
        by: "somebody".into(),
        at_unix: at,
        answers,
    }
}

fn with(asked: Option<&Asked>) -> Against {
    against(&questions(), asked, Some(&[]), 100, 1000)
}

#[test]
fn every_no_and_no_implant_leaves_nothing_against_it() {
    assert!(with(Some(&asked(Some(Answer::No), 1000))).is_nothing());
}

#[test]
fn a_question_nobody_asked_is_not_a_no() {
    for (answer, why) in [
        (None, "not asked"),
        (Some(Answer::NotKnown), "not known"),
        (Some(Answer::Yes), "yes"),
    ] {
        let a = with(Some(&asked(answer, 1000)));
        assert_eq!(a.needs_a_person, [format!("second: {why}")]);
        assert!(!a.is_nothing());
    }
    assert_eq!(with(None).needs_a_person.len(), 2);
    let nobody = Asked {
        by: " ".into(),
        ..asked(Some(Answer::No), 1000)
    };
    assert_eq!(with(Some(&nobody)).needs_a_person.len(), 2);
    let unnamed = Asked {
        by: "N/A".into(),
        ..asked(Some(Answer::No), 1000)
    };
    assert_eq!(with(Some(&unnamed)).needs_a_person.len(), 2);
    assert!(!against(&[], None, Some(&[]), 100, 1000).is_nothing());
}

#[test]
fn answers_hold_for_a_time() {
    assert!(with(Some(&asked(Some(Answer::No), 900))).is_nothing());
    for at in [899, 1001, i64::MIN] {
        assert!(
            !with(Some(&asked(Some(Answer::No), at))).is_nothing(),
            "{at}"
        );
    }
}

#[test]
fn implants() {
    let of = |safety| {
        let implants = [Implant {
            name: "clip".into(),
            safety,
        }];
        against(
            &questions(),
            Some(&asked(Some(Answer::No), 1000)),
            Some(&implants),
            100,
            1000,
        )
    };
    assert!(of(ImplantSafety::Safe).is_nothing());
    assert_eq!(of(ImplantSafety::Unsafe).stops, ["clip: not safe"]);
    assert!(!of(ImplantSafety::Unsafe).is_nothing());
    assert_eq!(
        of(ImplantSafety::Conditional).needs_a_person,
        ["clip: safe under conditions"]
    );
    assert_eq!(
        of(ImplantSafety::NotKnown).needs_a_person,
        ["clip: safety not known"]
    );
    let nobody_asked = against(
        &questions(),
        Some(&asked(Some(Answer::No), 1000)),
        None,
        100,
        1000,
    );
    assert_eq!(nobody_asked.needs_a_person, ["nobody asked about implants"]);
}

#[test]
fn it_round_trips_through_json() {
    let a = with(None);
    let json = serde_json::to_string(&a).unwrap();
    assert_eq!(serde_json::from_str::<Against>(&json).unwrap(), a);
}
