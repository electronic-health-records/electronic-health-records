use psychology_measures::score::{Question, Questionnaire, Raised, Total, raised, total};
use std::collections::BTreeMap;

fn question(key: &str, reversed: bool, raise_from: Option<u32>) -> Question {
    Question {
        key: key.into(),
        lowest: 0,
        highest: 3,
        reversed,
        raise_from,
    }
}

// An invented questionnaire.
fn form() -> Questionnaire {
    Questionnaire {
        name: "test".into(),
        version: "1".into(),
        source: "invented for this test".into(),
        questions: vec![
            question("a", false, None),
            question("b", true, None),
            question("danger", false, Some(1)),
        ],
    }
}

fn answers(given: &[(&str, u32)]) -> BTreeMap<String, u32> {
    given.iter().map(|(k, v)| ((*k).to_string(), *v)).collect()
}

#[test]
fn a_total_turns_round_the_reversed_questions() {
    assert_eq!(
        total(&form(), &answers(&[("a", 2), ("b", 3), ("danger", 0)])),
        Total::Is(2)
    );
    assert_eq!(
        total(&form(), &answers(&[("a", 2), ("b", 0), ("danger", 0)])),
        Total::Is(5)
    );
}

#[test]
fn a_blank_gives_a_range_and_no_total() {
    let missing = vec!["b".to_string()];
    for given in [
        answers(&[("a", 2), ("danger", 1)]),
        answers(&[("a", 2), ("b", 4), ("danger", 1)]),
    ] {
        assert_eq!(
            total(&form(), &given),
            Total::Between {
                lowest: 3,
                highest: 6,
                missing: missing.clone()
            }
        );
    }
}

#[test]
fn an_answer_that_needs_somebody_is_raised_whatever_the_total() {
    let r = raised(&form(), &answers(&[("a", 0), ("b", 3), ("danger", 1)]));
    assert_eq!(r.raised, ["danger"]);
    assert!(!r.nothing_to_raise());
    assert!(raised(&form(), &answers(&[("a", 3), ("b", 0), ("danger", 0)])).nothing_to_raise());
}

#[test]
fn it_is_raised_when_there_is_no_total() {
    let given = answers(&[("danger", 3)]);
    assert!(matches!(total(&form(), &given), Total::Between { .. }));
    assert_eq!(raised(&form(), &given).raised, ["danger"]);
    let mut unusable = form();
    unusable.source = String::new();
    assert_eq!(raised(&unusable, &given).raised, ["danger"]);
}

#[test]
fn a_marked_question_left_blank_is_not_a_no() {
    for given in [answers(&[("a", 0), ("b", 3)]), answers(&[("danger", 4)])] {
        let r = raised(&form(), &given);
        assert_eq!(
            r,
            Raised {
                raised: vec![],
                not_known: vec!["danger".into()]
            }
        );
        assert!(!r.nothing_to_raise());
    }
}

#[test]
fn a_mark_on_a_reversed_question_is_on_the_answer_as_given() {
    let mut f = form();
    f.questions[1].raise_from = Some(3);
    assert_eq!(
        raised(&f, &answers(&[("b", 3), ("danger", 0)])).raised,
        ["b"]
    );
}

#[test]
fn a_mark_may_be_at_either_end_of_the_scale() {
    for mark in [0, 3] {
        let mut f = form();
        f.questions[2].raise_from = Some(mark);
        assert_eq!(raised(&f, &answers(&[("danger", 3)])).raised, ["danger"]);
        assert!(
            raised(&f, &answers(&[("danger", 3)])).not_known.is_empty(),
            "{mark}"
        );
    }
}

#[test]
fn a_questionnaire_that_cannot_be_used_says_nothing() {
    let breaks: [fn(&mut Questionnaire); 7] = [
        |f| f.source = " ".into(),
        |f| f.questions.clear(),
        |f| f.questions[0].key = " ".into(),
        |f| f.questions[0].key = "b".into(),
        |f| f.questions[0].highest = 0,
        |f| f.questions[2].raise_from = Some(4),
        |f| {
            f.questions[2].lowest = 2;
            f.questions[2].raise_from = Some(1);
        },
    ];
    for (i, change) in breaks.iter().enumerate() {
        let mut f = form();
        change(&mut f);
        let given = answers(&[("a", 0), ("b", 0), ("danger", 0)]);
        assert!(matches!(total(&f, &given), Total::Unknown { .. }), "{i}");
        assert!(!raised(&f, &given).nothing_to_raise(), "{i}");
    }
}

#[test]
fn a_total_that_is_too_large_is_unknown() {
    let mut f = form();
    for q in &mut f.questions {
        q.highest = u32::MAX;
    }
    let given = answers(&[("a", u32::MAX), ("b", 0), ("danger", 0)]);
    assert!(matches!(total(&f, &given), Total::Unknown { .. }));
}

#[test]
fn it_round_trips_through_json() {
    let json = serde_json::to_string(&form()).unwrap();
    assert_eq!(
        serde_json::from_str::<Questionnaire>(&json).unwrap(),
        form()
    );
}

#[test]
fn a_word_for_nothing_is_no_source_for_a_questionnaire() {
    let mut unsourced = form();
    unsourced.source = "unknown".into();
    let got = total(&unsourced, &answers(&[("a", 2), ("b", 3), ("danger", 0)]));
    assert!(!matches!(got, Total::Is(_)), "{got:?}");
}
