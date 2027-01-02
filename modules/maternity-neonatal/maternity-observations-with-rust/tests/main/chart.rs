use maternity_observations::chart::{
    Band, Chart, Observation, Parameter, Trigger, score, validate,
};

// A made-up chart for the tests: two invented parameters, not any published score.
fn chart() -> Chart {
    let band = |min, max, score| Band { min, max, score };
    Chart {
        name: "test chart".into(),
        source: "invented for the tests".into(),
        reviewed_by: None,
        parameters: vec![
            Parameter {
                name: "alpha".into(),
                unit: "u".into(),
                bands: vec![
                    band(None, Some(10.0), 2),
                    band(Some(10.0), Some(20.0), 0),
                    band(Some(20.0), None, 3),
                ],
            },
            Parameter {
                name: "beta".into(),
                unit: "v".into(),
                bands: vec![band(None, Some(5.0), 1), band(Some(5.0), None, 0)],
            },
        ],
        trigger_total: 4,
        trigger_single: 3,
    }
}

fn obs(name: &str, value: Option<f64>, unit: &str) -> Observation {
    Observation {
        name: name.into(),
        value,
        unit: unit.into(),
    }
}

fn both(a: f64, b: f64) -> Vec<Observation> {
    vec![obs("alpha", Some(a), "u"), obs("beta", Some(b), "v")]
}

#[test]
fn a_valid_chart_has_no_problems() {
    assert!(validate(&chart()).is_empty());
}

#[test]
fn both_edges_of_every_band() {
    let at = |a: f64| {
        score(&chart(), &both(a, 6.0))
            .parameters
            .first()
            .and_then(|p| p.score)
    };
    assert_eq!(at(9.99), Some(2));
    assert_eq!(at(10.0), Some(0));
    assert_eq!(at(19.99), Some(0));
    assert_eq!(at(20.0), Some(3));
    let beta = |b: f64| {
        score(&chart(), &both(15.0, b))
            .parameters
            .get(1)
            .and_then(|p| p.score)
    };
    assert_eq!(beta(4.99), Some(1));
    assert_eq!(beta(5.0), Some(0));
}

#[test]
fn a_complete_set_has_a_total_and_a_trigger_that_is_no_when_below() {
    let s = score(&chart(), &both(15.0, 6.0));
    assert_eq!(s.total, Some(0));
    assert_eq!(s.trigger, Trigger::No);
}

#[test]
fn the_total_edge_triggers() {
    // alpha 2 + beta 1 = 3: below 4. alpha 3 is a single trigger.
    assert_eq!(score(&chart(), &both(5.0, 4.0)).trigger, Trigger::No);
    let s = score(&chart(), &both(25.0, 6.0));
    assert_eq!(s.trigger, Trigger::Yes, "a single score of 3 triggers");
}

#[test]
fn the_total_trigger_at_exactly_the_limit() {
    let mut c = chart();
    c.trigger_single = 9;
    c.trigger_total = 3;
    assert_eq!(score(&c, &both(5.0, 4.0)).trigger, Trigger::Yes);
    c.trigger_total = 4;
    assert_eq!(score(&c, &both(5.0, 4.0)).trigger, Trigger::No);
}

#[test]
fn a_missing_observation_gives_no_total_and_never_a_quiet_chart() {
    let s = score(&chart(), &[obs("alpha", Some(15.0), "u")]);
    assert_eq!(s.total, None);
    assert_eq!(s.trigger, Trigger::Unknown);
    assert_eq!(
        s.parameters.get(1).map(|p| p.note.as_str()),
        Some("not recorded")
    );
}

#[test]
fn a_missing_observation_does_not_hide_a_trigger_the_floor_already_has() {
    let s = score(&chart(), &[obs("alpha", Some(25.0), "u")]);
    assert_eq!(s.total, None);
    assert_eq!(s.at_least, 3);
    assert_eq!(s.trigger, Trigger::Yes);
}

#[test]
fn a_different_unit_or_a_value_that_is_not_a_number_is_not_scored() {
    let s = score(
        &chart(),
        &[
            obs("alpha", Some(15.0), "x"),
            obs("beta", Some(f64::NAN), "v"),
        ],
    );
    assert!(s.parameters.iter().all(|p| p.score.is_none()));
    assert_eq!(s.trigger, Trigger::Unknown);
}

#[test]
fn a_gap_an_overlap_and_a_backwards_band_make_the_chart_unusable() {
    let mut gap = chart();
    gap.parameters[0].bands[1].max = Some(18.0);
    assert!(validate(&gap).iter().any(|p| p.contains("gap")));
    let mut overlap = chart();
    overlap.parameters[0].bands[1].max = Some(22.0);
    assert!(validate(&overlap).iter().any(|p| p.contains("overlap")));
    let mut backwards = chart();
    backwards.parameters[0].bands[1].min = Some(25.0);
    assert!(!validate(&backwards).is_empty());
    let scored = score(&gap, &both(15.0, 6.0));
    assert!(!scored.chart_problems.is_empty());
    assert_eq!(scored.trigger, Trigger::Unknown);
    assert_eq!(scored.total, None);
}

#[test]
fn a_chart_open_at_neither_end_has_a_hole_at_the_end() {
    let mut c = chart();
    c.parameters[1].bands = vec![
        Band {
            min: Some(0.0),
            max: Some(5.0),
            score: 1,
        },
        Band {
            min: Some(5.0),
            max: Some(9.0),
            score: 0,
        },
    ];
    let problems = validate(&c);
    assert!(problems.iter().any(|p| p.contains("below the lowest")));
    assert!(problems.iter().any(|p| p.contains("above the highest")));
}

#[test]
fn an_empty_chart_is_unusable() {
    let mut c = chart();
    c.parameters.clear();
    assert!(!validate(&c).is_empty());
}

#[test]
fn it_round_trips_through_json_and_says_who_reviewed_it() {
    let c = chart();
    let json = serde_json::to_string(&c).unwrap();
    let back: Chart = serde_json::from_str(&json).unwrap();
    assert_eq!(back, c);
    assert_eq!(back.reviewed_by, None);
}

#[test]
fn two_readings_with_one_name_are_not_scored_whatever_their_order() {
    for (a, b) in [(15.0, 25.0), (25.0, 15.0), (15.0, 15.0)] {
        let s = score(
            &chart(),
            &[
                obs("alpha", Some(a), "u"),
                obs("beta", Some(6.0), "v"),
                obs("alpha", Some(b), "u"),
            ],
        );
        assert_eq!(s.total, None, "{a} {b}");
        assert_eq!(s.trigger, Trigger::Unknown, "{a} {b}");
        assert_eq!(
            s.parameters.first().map(|p| p.note.as_str()),
            Some("recorded more than once: none was chosen")
        );
    }
}

#[test]
fn a_parameter_with_no_bands_or_a_limit_that_is_not_a_number_is_named_and_nothing_is_scored() {
    let mut none = chart();
    none.parameters[1].bands.clear();
    let mut limit = chart();
    limit.parameters[1].bands[0].max = Some(f64::NAN);
    for (c, why) in [
        (none, "beta: no bands"),
        (limit, "beta: a limit is not a number"),
    ] {
        assert_eq!(validate(&c), [why]);
        let s = score(&c, &both(15.0, 6.0));
        assert_eq!((s.total, s.trigger), (None, Trigger::Unknown));
        assert!(s.parameters.is_empty());
    }
}

#[test]
fn an_observation_with_no_value_is_not_a_score_of_zero() {
    let s = score(
        &chart(),
        &[obs("alpha", None, "u"), obs("beta", Some(6.0), "v")],
    );
    assert_eq!(s.parameters[0].score, None);
    assert_eq!(s.parameters[0].note, "no value");
    assert_eq!((s.total, s.trigger), (None, Trigger::Unknown));
}

#[test]
fn an_open_band_in_the_middle_overlaps() {
    let mut open_above = chart();
    open_above.parameters[0].bands[1].max = None;
    let mut open_below = chart();
    open_below.parameters[0].bands[1].min = None;
    for c in [open_above, open_below] {
        assert!(validate(&c).iter().any(|p| p == "alpha: bands overlap"));
    }
}

#[test]
fn a_value_that_is_not_a_number_is_said_to_be_one() {
    let s = score(&chart(), &both(f64::NAN, f64::INFINITY));
    for p in &s.parameters {
        assert_eq!(
            (p.score, p.note.as_str()),
            (None, "the value is not a number")
        );
    }
}

#[test]
fn unmatched_names_withhold_the_total_in_any_order_without_hiding_a_trigger() {
    for (alpha, trigger, floor) in [(15.0, Trigger::Unknown, 0), (25.0, Trigger::Yes, 3)] {
        let mut readings = both(alpha, 6.0);
        readings.push(obs("alpha ", Some(25.0), "u"));
        readings.push(obs("Alpha", Some(25.0), "u"));
        readings.push(obs("Alpha", Some(15.0), "u"));
        let s = score(&chart(), &readings);
        assert_eq!((s.total, s.trigger, s.at_least), (None, trigger, floor));
        assert_eq!(s.parameters.len(), 4);
        assert_eq!(s.parameters[2].name, "Alpha");
        assert_eq!(s.parameters[3].name, "alpha ");
        for p in &s.parameters[2..] {
            assert_eq!(p.score, None);
            assert_eq!(p.note, "name absent from the chart");
        }
        readings.reverse();
        assert_eq!(score(&chart(), &readings), s);
    }
}

#[test]
fn a_chart_cannot_use_a_blank_name_or_count_a_parameter_twice() {
    for name in [" ", "alpha"] {
        let mut c = chart();
        c.parameters[1].name = name.into();
        let s = score(&c, &both(15.0, 6.0));
        assert!(!s.chart_problems.is_empty());
        assert!(s.parameters.is_empty());
        assert_eq!((s.total, s.trigger), (None, Trigger::Unknown));
    }
}

#[test]
fn a_chart_with_no_source_scores_nothing() {
    let mut unsourced = chart();
    unsourced.source = " ".into();
    assert!(!validate(&unsourced).is_empty());
    let scored = score(&unsourced, &both(12.0, 6.0));
    assert_eq!((scored.total, scored.trigger), (None, Trigger::Unknown));
}

#[test]
fn a_word_for_nothing_is_no_source() {
    let mut unsourced = chart();
    unsourced.source = "N/A".into();
    assert!(!validate(&unsourced).is_empty());
}

/// H-005: the result says which chart made it, and who had reviewed that chart, also when nothing could be scored.
#[test]
fn the_result_names_its_chart() {
    let mut used = chart();
    used.reviewed_by = Some("a reviewer".into());
    let mut broken = used.clone();
    broken.parameters.clear();
    for c in [&used, &broken] {
        let s = score(c, &both(15.0, 6.0));
        assert_eq!(
            (
                s.chart_name.as_str(),
                s.chart_source.as_str(),
                s.reviewed_by.as_deref()
            ),
            ("test chart", "invented for the tests", Some("a reviewer"))
        );
    }
}
