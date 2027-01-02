use gynaecology_safety::pregnancy::{Evidence, Holds, Pregnancy, What, pregnancy};

fn holds() -> Holds {
    Holds {
        test_seconds: 100,
        said_seconds: Some(10),
        source: "invented for this test".into(),
    }
}

fn on(what: What, at: i64) -> Evidence {
    Evidence {
        what,
        by: "somebody".into(),
        at_unix: at,
    }
}

fn cannot(at: i64) -> Evidence {
    on(
        What::CannotBe {
            reason: "an operation".into(),
        },
        at,
    )
}

fn of(evidence: &[Evidence]) -> Pregnancy {
    pregnancy(evidence, &holds(), 1000)
}

fn may_be(p: &Pregnancy) -> bool {
    matches!(p, Pregnancy::MayBe { .. })
}

fn not_until(until: i64) -> Pregnancy {
    Pregnancy::NotPregnant {
        until_unix: Some(until),
    }
}

#[test]
fn nothing_recorded_is_may_be() {
    assert!(may_be(&of(&[])));
}

#[test]
fn a_negative_test_holds_for_a_time() {
    assert_eq!(of(&[on(What::NegativeTest, 900)]), not_until(1000));
    assert_eq!(of(&[on(What::NegativeTest, 1000)]), not_until(1100));
    assert!(may_be(&of(&[on(What::NegativeTest, 899)])));
    assert_eq!(
        of(&[on(What::NegativeTest, 950), on(What::NegativeTest, 910)]),
        not_until(1050)
    );
}

#[test]
fn what_the_person_said_counts_only_if_the_rule_says_so() {
    assert_eq!(of(&[on(What::SaidNot, 990)]), not_until(1000));
    assert!(may_be(&of(&[on(What::SaidNot, 989)])));
    let strict = Holds {
        said_seconds: None,
        ..holds()
    };
    assert!(may_be(&pregnancy(
        &[on(What::SaidNot, 1000)],
        &strict,
        1000
    )));
}

#[test]
fn a_reason_why_it_cannot_be_needs_who_recorded_it() {
    assert_eq!(
        of(&[cannot(1)]),
        Pregnancy::NotPregnant { until_unix: None }
    );
    assert_eq!(
        of(&[cannot(1), on(What::NegativeTest, 950)]),
        Pregnancy::NotPregnant { until_unix: None }
    );
    assert!(may_be(&of(&[Evidence {
        by: " ".into(),
        ..cannot(1)
    }])));
    assert!(may_be(&of(&[on(What::CannotBe { reason: " ".into() }, 1)])));
}

#[test]
fn a_pregnancy_stands_until_its_end_is_recorded() {
    assert_eq!(of(&[on(What::Pregnant, 1)]), Pregnancy::Pregnant);
    assert_eq!(
        of(&[on(What::NegativeTest, 950), on(What::Pregnant, 960)]),
        Pregnancy::Pregnant
    );
    assert_eq!(
        of(&[on(What::Ended, 400), on(What::Pregnant, 400)]),
        Pregnancy::Pregnant
    );
    assert!(may_be(&of(&[
        on(What::Pregnant, 400),
        on(What::Ended, 950)
    ])));
    let after = [
        on(What::Pregnant, 400),
        on(What::Ended, 950),
        on(What::NegativeTest, 960),
    ];
    assert_eq!(of(&after), not_until(1060));
    let before = [
        on(What::Pregnant, 400),
        on(What::Ended, 950),
        on(What::NegativeTest, 950),
    ];
    assert!(may_be(&of(&before)));
}

#[test]
fn evidence_that_disagrees_is_may_be() {
    for later in [
        on(What::NegativeTest, 960),
        on(What::SaidNot, 1000),
        cannot(960),
    ] {
        assert!(may_be(&of(&[on(What::Pregnant, 900), later])));
    }
}

#[test]
fn what_cannot_be_used_is_may_be() {
    assert!(may_be(&of(&[on(What::NegativeTest, 1001)])));
    let nowhere = Holds {
        source: " ".into(),
        ..holds()
    };
    assert!(may_be(&pregnancy(
        &[on(What::NegativeTest, 1000)],
        &nowhere,
        1000
    )));
    let no_time = Holds {
        test_seconds: 0,
        ..holds()
    };
    assert!(may_be(&pregnancy(
        &[on(What::NegativeTest, 1000)],
        &no_time,
        1000
    )));
    let endless = Holds {
        test_seconds: i64::MAX,
        ..holds()
    };
    assert!(may_be(&pregnancy(
        &[on(What::NegativeTest, 1000)],
        &endless,
        1000
    )));
}

#[test]
fn it_round_trips_through_json() {
    let e = vec![cannot(1), on(What::Ended, 2)];
    let json = serde_json::to_string(&e).unwrap();
    assert_eq!(serde_json::from_str::<Vec<Evidence>>(&json).unwrap(), e);
}

#[test]
fn a_word_for_nothing_is_no_source_and_nobody() {
    for word in ["unknown", "N/A", "?"] {
        let unsourced = Holds {
            source: word.into(),
            ..holds()
        };
        let got = pregnancy(&[on(What::NegativeTest, 1000)], &unsourced, 1000);
        assert!(may_be(&got), "{word}");
        let mut unnamed = on(What::NegativeTest, 1000);
        unnamed.by = word.into();
        assert!(may_be(&of(&[unnamed])), "{word}");
    }
}
