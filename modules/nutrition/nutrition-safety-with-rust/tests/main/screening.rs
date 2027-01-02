use nutrition_safety::screening::{Band, Choice, Due, Item, Last, Screening, Tool, due, score};
use std::collections::BTreeMap;

/// An invented tool.
fn tool() -> Tool {
    let item = |id: &str| Item {
        id: id.into(),
        choices: [("none", 0), ("some", 1), ("much", 3)]
            .map(|(answer, points)| Choice {
                answer: answer.into(),
                points,
            })
            .to_vec(),
    };
    Tool {
        items: vec![item("one"), item("two")],
        bands: [(0, "green", 30), (2, "amber", 7), (4, "red", 1)]
            .map(|(from_points, name, repeat_after_days)| Band {
                from_points,
                name: name.into(),
                repeat_after_days,
            })
            .to_vec(),
        source: "test".into(),
    }
}

fn answers(list: &[(&str, &str)]) -> BTreeMap<String, String> {
    list.iter()
        .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
        .collect()
}

fn run(list: &[(&str, &str)]) -> Screening {
    score(&tool(), &answers(list))
}

fn complete(points: u32, band: &str, repeat_after_days: i64) -> Screening {
    Screening::Complete {
        points,
        band: band.into(),
        repeat_after_days,
    }
}

#[test]
fn the_band_changes_at_its_edge() {
    assert_eq!(
        run(&[("one", "some"), ("two", "none")]),
        complete(1, "green", 30)
    );
    assert_eq!(
        run(&[("one", "some"), ("two", "some")]),
        complete(2, "amber", 7)
    );
    assert_eq!(
        run(&[("one", "much"), ("two", "none")]),
        complete(3, "amber", 7)
    );
    assert_eq!(
        run(&[("one", "much"), ("two", "some")]),
        complete(4, "red", 1)
    );
}

#[test]
fn a_missing_answer_is_incomplete_and_never_no_points() {
    assert_eq!(
        run(&[("one", "none")]),
        Screening::Incomplete {
            at_least: "green".into(),
            missing: vec!["two".into()]
        }
    );
    // What is already known is shown.
    assert_eq!(
        run(&[("two", "much")]),
        Screening::Incomplete {
            at_least: "amber".into(),
            missing: vec!["one".into()]
        }
    );
}

#[test]
fn an_answer_the_tool_does_not_offer_is_missing() {
    assert!(matches!(
        run(&[("one", "none"), ("two", "perhaps")]),
        Screening::Incomplete { missing, .. } if missing == vec!["two".to_string()]
    ));
}

#[test]
fn an_answer_to_a_question_the_tool_does_not_have_is_unknown() {
    assert!(matches!(
        run(&[("one", "none"), ("two", "none"), ("three", "much")]),
        Screening::Unknown { .. }
    ));
}

#[test]
fn a_tool_that_makes_no_sense_is_unknown_never_low() {
    let with = |change: &dyn Fn(&mut Tool)| {
        let mut t = tool();
        change(&mut t);
        let r = score(&t, &answers(&[("one", "none"), ("two", "none")]));
        matches!(r, Screening::Unknown { .. })
    };
    assert!(!with(&|_| {}));
    assert!(with(&|t| t.source = " ".into()));
    assert!(with(&|t| t.items.clear()));
    assert!(with(&|t| t.items[1].id = "one".into()));
    assert!(with(&|t| t.items[0].choices.clear()));
    assert!(with(&|t| t.items[0].choices[1].answer = "none".into()));
    assert!(with(&|t| t.bands.clear()));
    assert!(with(&|t| t.bands[0].name = String::new()));
    assert!(with(&|t| t.bands.reverse()));
    assert!(with(&|t| t.bands[1].from_points = 4));
    assert!(with(&|t| t.bands[1].repeat_after_days = 0));
    // A total under the lowest band.
    assert!(with(&|t| t.bands[0].from_points = 1));
}

#[test]
fn points_too_many_to_add_are_unknown() {
    let mut t = tool();
    for item in &mut t.items {
        item.choices[2].points = u32::MAX;
    }
    let a = answers(&[("one", "much"), ("two", "much")]);
    assert!(matches!(score(&t, &a), Screening::Unknown { .. }));
}

#[test]
fn a_person_nobody_screened_is_due_never_low_risk() {
    assert_eq!(due(None, 100), Due::NeverScreened);
}

#[test]
fn a_repeat_is_due_on_its_day() {
    let last = Some(Last {
        day: 100,
        repeat_after_days: 7,
    });
    assert_eq!(due(last, 106), Due::NotYet { on_day: 107 });
    assert_eq!(due(last, 107), Due::Since { day: 107 });
}

#[test]
fn a_last_screening_that_makes_no_sense_is_unknown() {
    for (day, repeat_after_days) in [(101, 7), (100, 0), (100, i64::MAX)] {
        let last = Some(Last {
            day,
            repeat_after_days,
        });
        assert!(matches!(due(last, 100), Due::Unknown { .. }));
    }
}

#[test]
fn a_tool_whose_source_says_nothing_gives_no_score() {
    let unsourced = Tool {
        source: "unknown".into(),
        ..tool()
    };
    let got = score(&unsourced, &answers(&[("one", "some"), ("two", "some")]));
    assert!(!matches!(got, Screening::Complete { .. }), "{got:?}");
}

/// NU-1: the lowest band it can end in. A question whose every choice scores cannot end up scoring nothing.
#[test]
fn the_lowest_band_counts_the_least_a_missing_question_can_score() {
    let mut t = tool();
    for choice in &mut t.items[1].choices {
        choice.points = choice.points.checked_add(2).unwrap();
    }
    match score(&t, &answers(&[("one", "some")])) {
        Screening::Incomplete { at_least, .. } => assert_eq!(at_least, "amber"),
        other => panic!("{other:?}"),
    }
}
