use intensive_care_unit_scores::bundle::{BlankReason, Day, Status, summarise};

#[test]
fn an_element_nobody_recorded_is_unrecorded_and_never_done() {
    let s = summarise(&Day::default());
    assert_eq!(
        (s.done, s.not_done, s.not_applicable, s.unrecorded),
        (0, 0, 0, 6)
    );
    assert!(!s.complete);
}

#[test]
fn a_day_is_complete_only_when_every_element_is_done_or_not_applicable() {
    let mut d = Day {
        a_pain: Some(Status::Done),
        b_awakening_and_breathing: Some(Status::Done),
        c_sedation_choice: Some(Status::Done),
        d_delirium: Some(Status::Done),
        e_mobility: Some(Status::Done),
        f_family: Some(Status::not_applicable("no family; the patient is unbefriended").unwrap()),
    };
    let s = summarise(&d);
    assert_eq!((s.done, s.not_applicable), (5, 1));
    assert!(s.complete);
    d.e_mobility = Some(Status::not_done("unstable spine, not yet cleared").unwrap());
    let s = summarise(&d);
    assert_eq!(s.not_done, 1);
    assert!(!s.complete, "a reason does not make a missed element done");
}

#[test]
fn one_unrecorded_element_makes_the_day_incomplete() {
    let d = Day {
        a_pain: Some(Status::Done),
        b_awakening_and_breathing: Some(Status::Done),
        c_sedation_choice: Some(Status::Done),
        d_delirium: Some(Status::Done),
        e_mobility: Some(Status::Done),
        f_family: None,
    };
    let s = summarise(&d);
    assert_eq!(s.unrecorded, 1);
    assert!(!s.complete);
}

#[test]
fn a_reason_is_required_to_say_not_done_or_not_applicable() {
    assert_eq!(Status::not_done("  "), Err(BlankReason));
    assert_eq!(Status::not_applicable(""), Err(BlankReason));
    assert!(Status::not_done("why").is_ok());
}

#[test]
fn a_blank_reason_that_arrives_through_serde_counts_as_unrecorded() {
    let day: Day = serde_json::from_str(
        r#"{"a_pain":{"NotApplicable":{"reason":"  "}},"b_awakening_and_breathing":{"NotDone":{"reason":""}},
            "c_sedation_choice":"Done","d_delirium":"Done","e_mobility":"Done","f_family":"Done"}"#,
    )
    .unwrap();
    let s = summarise(&day);
    assert_eq!(
        (s.done, s.not_done, s.not_applicable, s.unrecorded),
        (4, 0, 0, 2)
    );
    assert!(!s.complete, "a blank reason must not make the day complete");
}

#[test]
fn a_reason_that_says_nothing_is_no_reason() {
    for word in ["-", "N/A", "unknown", "\u{200B}"] {
        assert_eq!(Status::not_done(word), Err(BlankReason), "{word:?}");
        assert_eq!(Status::not_applicable(word), Err(BlankReason), "{word:?}");
        let status = Some(Status::NotApplicable {
            reason: word.into(),
        });
        let day = Day {
            a_pain: status.clone(),
            b_awakening_and_breathing: status.clone(),
            c_sedation_choice: status.clone(),
            d_delirium: status.clone(),
            e_mobility: status.clone(),
            f_family: status,
        };
        let s = summarise(&day);
        assert_eq!((s.not_applicable, s.unrecorded), (0, 6), "{word:?}");
        assert!(!s.complete, "{word:?}");
    }
}
