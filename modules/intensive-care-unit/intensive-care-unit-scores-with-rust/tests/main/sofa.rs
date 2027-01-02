use intensive_care_unit_scores::sofa::{SofaInput, Vasopressors, score};

fn full() -> SofaInput {
    SofaInput {
        pao2_fio2_mmhg: Some(450.0),
        respiratory_support: Some(false),
        platelets_10e9_per_l: Some(200.0),
        bilirubin_umol_per_l: Some(10.0),
        mean_arterial_pressure_mmhg: Some(80.0),
        vasopressors: Some(none()),
        glasgow_coma_scale: Some(15),
        creatinine_umol_per_l: Some(80.0),
        urine_ml_per_day: Some(1500.0),
    }
}

fn none() -> Vasopressors {
    Vasopressors {
        dopamine: 0.0,
        dobutamine: 0.0,
        epinephrine: 0.0,
        norepinephrine: 0.0,
    }
}

#[test]
fn sofa_input_rejects_unknown_fields_but_allows_missing_values() {
    use serde_json::{from_value, json, to_value};

    for input in [json!({}), json!({"urine_ml_per_day": null})] {
        assert_eq!(
            from_value::<SofaInput>(input).unwrap(),
            SofaInput::default()
        );
    }
    let mut input = to_value(full()).unwrap();
    assert_eq!(from_value::<SofaInput>(input.clone()).unwrap(), full());
    input["vasopressors"]["dopamin"] = json!(1.0);
    assert!(from_value::<SofaInput>(input).is_err());
    assert!(from_value::<SofaInput>(json!({"urine_ml_per_dya": null})).is_err());
}

#[test]
fn the_table_is_named_and_is_not_sofa_2() {
    assert!(intensive_care_unit_scores::sofa::TABLE.contains("original"));
    assert!(!intensive_care_unit_scores::sofa::TABLE.contains("SOFA-2"));
}

#[test]
fn a_well_patient_scores_zero_with_a_total() {
    let s = score(&full());
    assert_eq!(s.total, Some(0));
    assert_eq!(s.at_least, 0);
}

#[test]
fn a_missing_value_gives_no_total_and_never_counts_as_zero() {
    for blank in 0..9 {
        let mut i = full();
        match blank {
            0 => i.pao2_fio2_mmhg = None,
            1 => i.platelets_10e9_per_l = None,
            2 => i.bilirubin_umol_per_l = None,
            3 => i.vasopressors = None,
            4 => i.glasgow_coma_scale = None,
            5 => i.creatinine_umol_per_l = None,
            // Optional inputs: no respiratory support known does not matter at 450; urine and MAP are not needed here.
            6 => i.respiratory_support = None,
            7 => i.urine_ml_per_day = None,
            _ => i.mean_arterial_pressure_mmhg = None,
        }
        let s = score(&i);
        if blank <= 5 || blank == 8 {
            assert_eq!(s.total, None, "case {blank}");
        } else {
            assert_eq!(s.total, Some(0), "case {blank}");
        }
    }
}

#[test]
fn the_floor_holds_what_is_known_when_something_is_missing() {
    let mut i = full();
    i.glasgow_coma_scale = Some(7); // 3
    i.platelets_10e9_per_l = None;
    let s = score(&i);
    assert_eq!(s.total, None);
    assert_eq!(s.at_least, 3);
}

#[test]
fn respiration_bands_have_both_edges() {
    let at = |r: f64, support: Option<bool>| {
        let mut i = full();
        i.pao2_fio2_mmhg = Some(r);
        i.respiratory_support = support;
        score(&i).respiration.score
    };
    assert_eq!(at(400.0, Some(true)), Some(0));
    assert_eq!(at(399.9, Some(true)), Some(1));
    assert_eq!(at(300.0, Some(true)), Some(1));
    assert_eq!(at(299.9, Some(true)), Some(2));
    assert_eq!(at(200.0, Some(true)), Some(2));
    assert_eq!(at(199.9, Some(true)), Some(3));
    assert_eq!(at(100.0, Some(true)), Some(3));
    assert_eq!(at(99.9, Some(true)), Some(4));
}

#[test]
fn below_200_without_support_scores_2_and_unknown_support_gives_no_score() {
    let mut i = full();
    i.pao2_fio2_mmhg = Some(80.0);
    i.respiratory_support = Some(false);
    assert_eq!(score(&i).respiration.score, Some(2));
    i.respiratory_support = None;
    let s = score(&i).respiration;
    assert_eq!(s.score, None);
    assert_eq!(s.at_least, 2);
}

#[test]
fn platelet_bands_have_both_edges() {
    let at = |p: f64| {
        let mut i = full();
        i.platelets_10e9_per_l = Some(p);
        score(&i).coagulation.score
    };
    assert_eq!(at(150.0), Some(0));
    assert_eq!(at(149.9), Some(1));
    assert_eq!(at(100.0), Some(1));
    assert_eq!(at(99.9), Some(2));
    assert_eq!(at(50.0), Some(2));
    assert_eq!(at(49.9), Some(3));
    assert_eq!(at(20.0), Some(3));
    assert_eq!(at(19.9), Some(4));
    assert_eq!(at(0.0), Some(4));
}

#[test]
fn bilirubin_bands_have_both_edges() {
    let at = |b: f64| {
        let mut i = full();
        i.bilirubin_umol_per_l = Some(b);
        score(&i).liver.score
    };
    assert_eq!(at(19.0), Some(0));
    assert_eq!(at(20.0), Some(1));
    assert_eq!(at(32.0), Some(1));
    assert_eq!(at(33.0), Some(2));
    assert_eq!(at(101.0), Some(2));
    assert_eq!(at(102.0), Some(3));
    assert_eq!(at(204.0), Some(3));
    assert_eq!(at(204.5), Some(3));
    assert_eq!(at(205.0), Some(4));
}

#[test]
fn creatinine_bands_have_both_edges() {
    let at = |c: f64| {
        let mut i = full();
        i.creatinine_umol_per_l = Some(c);
        i.urine_ml_per_day = None;
        score(&i).renal.score
    };
    assert_eq!(at(109.0), Some(0));
    assert_eq!(at(110.0), Some(1));
    assert_eq!(at(170.0), Some(1));
    assert_eq!(at(171.0), Some(2));
    assert_eq!(at(299.0), Some(2));
    assert_eq!(at(300.0), Some(3));
    assert_eq!(at(440.0), Some(3));
    assert_eq!(at(441.0), Some(4));
}

#[test]
fn a_low_urine_output_raises_the_renal_score_and_never_lowers_it() {
    let with = |c: f64, u: f64| {
        let mut i = full();
        i.creatinine_umol_per_l = Some(c);
        i.urine_ml_per_day = Some(u);
        score(&i).renal.score
    };
    assert_eq!(with(80.0, 500.0), Some(0));
    assert_eq!(with(80.0, 499.0), Some(3));
    assert_eq!(with(80.0, 200.0), Some(3));
    assert_eq!(with(80.0, 199.0), Some(4));
    assert_eq!(with(80.0, 0.0), Some(4));
    assert_eq!(with(500.0, 2000.0), Some(4));
}

#[test]
fn urine_alone_gives_the_renal_floor_when_creatinine_is_missing() {
    let mut i = full();
    i.creatinine_umol_per_l = None;
    i.urine_ml_per_day = Some(100.0);
    let r = score(&i).renal;
    assert_eq!(r.score, None);
    assert_eq!(r.at_least, 4);
}

#[test]
fn glasgow_coma_scale_bands_and_the_impossible() {
    let at = |g: u8| {
        let mut i = full();
        i.glasgow_coma_scale = Some(g);
        score(&i).central_nervous_system.score
    };
    assert_eq!(at(15), Some(0));
    assert_eq!(at(14), Some(1));
    assert_eq!(at(13), Some(1));
    assert_eq!(at(12), Some(2));
    assert_eq!(at(10), Some(2));
    assert_eq!(at(9), Some(3));
    assert_eq!(at(6), Some(3));
    assert_eq!(at(5), Some(4));
    assert_eq!(at(3), Some(4));
    assert_eq!(at(2), None);
    assert_eq!(at(16), None);
    assert_eq!(at(0), None);
}

#[test]
fn cardiovascular_drugs_decide_before_the_pressure() {
    let with = |v: Vasopressors, map: Option<f64>| {
        let mut i = full();
        i.vasopressors = Some(v);
        i.mean_arterial_pressure_mmhg = map;
        score(&i).cardiovascular.score
    };
    assert_eq!(with(none(), Some(70.0)), Some(0));
    assert_eq!(with(none(), Some(69.9)), Some(1));
    assert_eq!(
        with(
            Vasopressors {
                dobutamine: 0.1,
                ..none()
            },
            Some(90.0)
        ),
        Some(2)
    );
    assert_eq!(
        with(
            Vasopressors {
                dopamine: 5.0,
                ..none()
            },
            Some(90.0)
        ),
        Some(2)
    );
    assert_eq!(
        with(
            Vasopressors {
                dopamine: 5.1,
                ..none()
            },
            Some(90.0)
        ),
        Some(3)
    );
    assert_eq!(
        with(
            Vasopressors {
                epinephrine: 0.1,
                ..none()
            },
            Some(90.0)
        ),
        Some(3)
    );
    assert_eq!(
        with(
            Vasopressors {
                norepinephrine: 0.1,
                ..none()
            },
            None
        ),
        Some(3)
    );
    assert_eq!(
        with(
            Vasopressors {
                dopamine: 15.0,
                ..none()
            },
            Some(90.0)
        ),
        Some(3)
    );
    assert_eq!(
        with(
            Vasopressors {
                dopamine: 15.1,
                ..none()
            },
            Some(90.0)
        ),
        Some(4)
    );
    assert_eq!(
        with(
            Vasopressors {
                epinephrine: 0.11,
                ..none()
            },
            Some(90.0)
        ),
        Some(4)
    );
    assert_eq!(
        with(
            Vasopressors {
                norepinephrine: 0.11,
                ..none()
            },
            Some(90.0)
        ),
        Some(4)
    );
}

#[test]
fn unknown_catecholamines_with_a_low_pressure_give_a_floor_not_a_score() {
    let mut i = full();
    i.vasopressors = None;
    i.mean_arterial_pressure_mmhg = Some(60.0);
    let c = score(&i).cardiovascular;
    assert_eq!(c.score, None);
    assert_eq!(c.at_least, 1);
}

#[test]
fn no_catecholamine_and_a_missing_pressure_is_not_normal() {
    let mut i = full();
    i.mean_arterial_pressure_mmhg = None;
    assert_eq!(score(&i).cardiovascular.score, None);
}

#[test]
fn an_impossible_number_is_not_scored() {
    for bad in [f64::NAN, f64::INFINITY, -1.0] {
        let mut i = full();
        i.platelets_10e9_per_l = Some(bad);
        assert_eq!(score(&i).coagulation.score, None);
        let mut i = full();
        i.bilirubin_umol_per_l = Some(bad);
        assert_eq!(score(&i).liver.score, None);
        let mut i = full();
        i.creatinine_umol_per_l = Some(bad);
        assert_eq!(score(&i).renal.score, None);
        let mut i = full();
        i.pao2_fio2_mmhg = Some(bad);
        assert_eq!(score(&i).respiration.score, None);
        let mut i = full();
        i.mean_arterial_pressure_mmhg = Some(bad);
        assert_eq!(score(&i).cardiovascular.score, None);
        let mut i = full();
        i.vasopressors = Some(Vasopressors {
            dopamine: bad,
            ..none()
        });
        assert_eq!(score(&i).cardiovascular.score, None);
    }
    let mut i = full();
    i.pao2_fio2_mmhg = Some(0.0);
    assert_eq!(
        score(&i).respiration.score,
        None,
        "a ratio of zero is not a measurement"
    );
}

#[test]
fn the_worst_patient_scores_24() {
    let i = SofaInput {
        pao2_fio2_mmhg: Some(50.0),
        respiratory_support: Some(true),
        platelets_10e9_per_l: Some(5.0),
        bilirubin_umol_per_l: Some(300.0),
        mean_arterial_pressure_mmhg: Some(40.0),
        vasopressors: Some(Vasopressors {
            norepinephrine: 0.5,
            ..none()
        }),
        glasgow_coma_scale: Some(3),
        creatinine_umol_per_l: Some(600.0),
        urine_ml_per_day: Some(10.0),
    };
    assert_eq!(score(&i).total, Some(24));
}

#[test]
fn the_same_input_always_gives_the_same_answer() {
    assert_eq!(score(&full()), score(&full()));
}

#[test]
fn the_answer_round_trips_through_json() {
    let s = score(&full());
    let json = serde_json::to_string(&s).unwrap();
    assert_eq!(
        serde_json::from_str::<intensive_care_unit_scores::sofa::Sofa>(&json).unwrap(),
        s
    );
}

#[test]
fn an_impossible_urine_output_is_unknown_and_never_a_low_or_a_good_one() {
    for impossible in [-1.0, f64::NAN, f64::INFINITY] {
        let mut i = full();
        i.urine_ml_per_day = Some(impossible);
        let s = score(&i);
        assert_eq!((s.renal.score, s.renal.at_least), (None, 0));
        assert_eq!(s.total, None);
    }
}

#[test]
fn unknown_catecholamines_with_a_pressure_of_70_or_more_have_no_floor() {
    for (pressure, at_least) in [(69.9, 1), (70.0, 0), (80.0, 0)] {
        let mut i = full();
        i.vasopressors = None;
        i.mean_arterial_pressure_mmhg = Some(pressure);
        let c = score(&i).cardiovascular;
        assert_eq!((c.score, c.at_least), (None, at_least), "{pressure}");
    }
}

/// ICU-S3: the floor is the lowest the score could be, so one impossible input does not hide what another proves.
#[test]
fn an_impossible_input_does_not_lower_what_another_input_proves() {
    let mut i = full();
    i.mean_arterial_pressure_mmhg = Some(-1.0);
    i.vasopressors = Some(Vasopressors {
        norepinephrine: 0.5,
        ..none()
    });
    let c = score(&i).cardiovascular;
    assert_eq!((c.score, c.at_least), (None, 4));

    let mut i = full();
    i.vasopressors = Some(Vasopressors {
        dopamine: f64::NAN,
        epinephrine: 0.05,
        ..none()
    });
    let c = score(&i).cardiovascular;
    assert_eq!((c.score, c.at_least), (None, 3));

    let mut i = full();
    i.urine_ml_per_day = Some(-1.0);
    i.creatinine_umol_per_l = Some(500.0);
    let r = score(&i).renal;
    assert_eq!((r.score, r.at_least), (None, 4));
}

#[test]
fn a_renal_score_says_when_urine_output_was_not_recorded() {
    let mut input = full();
    input.urine_ml_per_day = None;
    let scored = serde_json::to_string(&score(&input)).unwrap();
    assert!(scored.contains("urine output not recorded"), "{scored}");
}
