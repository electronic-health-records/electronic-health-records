use nutrition_safety::content::{GLIM_LICENCE, glim};
use nutrition_safety::criteria::{
    Criteria, Findings, LowBmi, Met, Muscle, Outcome, Reference, Seen, Stage, assess, bmi,
};
use nutrition_safety::weight::Change;

fn lost(percent: f64, days: i64) -> Change {
    Change::Changed {
        percent: -percent,
        days,
        estimated: false,
    }
}

/// Everything looked at, and nothing found.
fn well() -> Findings {
    Findings {
        age_years: Some(50),
        weight: lost(0.0, 100),
        bmi: Some(25.0),
        reference: Some(Reference::General),
        muscle: Muscle::NotReduced,
        reduced_intake: Seen::No,
        inflammation: Seen::No,
    }
}

fn stage(f: &Findings) -> Option<Stage> {
    match assess(f, &glim()).outcome {
        Outcome::Met { stage } => Some(stage),
        _ => None,
    }
}

#[test]
fn nothing_found_when_everything_was_looked_at_is_not_met() {
    assert_eq!(assess(&well(), &glim()).outcome, Outcome::NotMet);
}

#[test]
fn it_takes_one_of_each_kind() {
    let seen_only = Findings {
        weight: lost(8.0, 100),
        ..well()
    };
    assert_eq!(assess(&seen_only, &glim()).outcome, Outcome::NotMet);
    let cause_only = Findings {
        inflammation: Seen::Yes,
        ..well()
    };
    assert_eq!(assess(&cause_only, &glim()).outcome, Outcome::NotMet);
    for f in [
        Findings {
            inflammation: Seen::Yes,
            ..seen_only.clone()
        },
        Findings {
            reduced_intake: Seen::Yes,
            ..seen_only
        },
    ] {
        assert_eq!(stage(&f), Some(Stage::Moderate));
    }
}

#[test]
fn weight_loss_at_each_edge_of_the_table() {
    let at = |percent, days| {
        assess(
            &Findings {
                weight: lost(percent, days),
                ..well()
            },
            &glim(),
        )
        .weight_loss
    };
    assert_eq!(at(5.0, 183), Met::No);
    assert_eq!(at(5.1, 183), Met::Yes);
    assert_eq!(at(10.0, 183), Met::Yes);
    assert_eq!(at(10.1, 183), Met::Severe);
    // Over a longer time it takes more.
    assert_eq!(at(10.0, 184), Met::No);
    assert_eq!(at(10.1, 184), Met::Yes);
    assert_eq!(at(20.0, 184), Met::Yes);
    assert_eq!(at(20.1, 184), Met::Severe);
    // A gain is not a loss.
    assert_eq!(at(-12.0, 100), Met::No);
    assert_eq!(at(f64::NAN, 100), Met::Unknown);
}

#[test]
fn low_bmi_at_each_edge_by_age_and_by_reference() {
    let at = |age, bmi, reference| {
        let f = Findings {
            age_years: Some(age),
            bmi: Some(bmi),
            reference: Some(reference),
            ..well()
        };
        assess(&f, &glim()).low_bmi
    };
    use Reference::{Asia, General};
    for (age, bmi, reference, met) in [
        (69, 20.0, General, Met::No),
        (69, 19.9, General, Met::Yes),
        (69, 18.5, General, Met::Yes),
        (69, 18.4, General, Met::Severe),
        (70, 22.0, General, Met::No),
        (70, 21.9, General, Met::Yes),
        (70, 20.0, General, Met::Yes),
        (70, 19.9, General, Met::Severe),
        (69, 18.5, Asia, Met::No),
        (69, 18.4, Asia, Met::Yes),
        (70, 20.0, Asia, Met::No),
        (70, 19.9, Asia, Met::Yes),
        (70, 12.0, Asia, Met::Yes),
    ] {
        assert_eq!(at(age, bmi, reference), met, "{age} {bmi} {reference:?}");
    }
    let nan = Findings {
        bmi: Some(f64::NAN),
        ..well()
    };
    assert_eq!(assess(&nan, &glim()).low_bmi, Met::Unknown);
}

#[test]
fn what_nobody_looked_at_is_unknown_and_never_not_met() {
    let nothing = Findings {
        weight: Change::Unknown {
            reason: "a weight is missing".into(),
        },
        bmi: None,
        reference: None,
        muscle: Muscle::NotAssessed,
        reduced_intake: Seen::NotAssessed,
        inflammation: Seen::NotAssessed,
        ..well()
    };
    let Outcome::Unknown { missing } = assess(&nothing, &glim()).outcome else {
        panic!("unknown");
    };
    assert_eq!(
        missing,
        [
            "weight-loss",
            "low-bmi",
            "reduced-muscle",
            "reduced-intake",
            "inflammation"
        ]
    );
    // One of the seen kind not looked at: the rest do not add up to "not met".
    let half = Findings {
        muscle: Muscle::NotAssessed,
        inflammation: Seen::Yes,
        ..well()
    };
    assert_eq!(
        assess(&half, &glim()).outcome,
        Outcome::Unknown {
            missing: vec!["reduced-muscle".into()]
        }
    );
    // But no cause at all is "not met", whatever else is missing.
    let no_cause = Findings {
        muscle: Muscle::NotAssessed,
        ..well()
    };
    assert_eq!(assess(&no_cause, &glim()).outcome, Outcome::NotMet);
    // A weight that has to be checked is not a weight.
    let check = Findings {
        weight: Change::Check {
            reason: "weigh again".into(),
        },
        ..well()
    };
    assert_eq!(assess(&check, &glim()).weight_loss, Met::Unknown);
}

#[test]
fn a_stage_that_could_be_worse_says_at_least() {
    let ill = Findings {
        inflammation: Seen::Yes,
        weight: lost(8.0, 100),
        ..well()
    };
    assert_eq!(stage(&ill), Some(Stage::Moderate));
    let muscle = |m| {
        stage(&Findings {
            muscle: m,
            ..ill.clone()
        })
    };
    assert_eq!(muscle(Muscle::NotAssessed), Some(Stage::AtLeastModerate));
    assert_eq!(muscle(Muscle::MildToModerate), Some(Stage::Moderate));
    assert_eq!(muscle(Muscle::Severe), Some(Stage::Severe));
    // The figures for Asia have no severe grade.
    let asia = Findings {
        reference: Some(Reference::Asia),
        bmi: Some(15.0),
        ..ill
    };
    assert_eq!(stage(&asia), Some(Stage::AtLeastModerate));
}

#[test]
fn a_child_and_an_unknown_age_have_no_answer() {
    for age_years in [None, Some(17)] {
        let f = Findings {
            age_years,
            inflammation: Seen::Yes,
            bmi: Some(12.0),
            ..well()
        };
        let r = assess(&f, &glim());
        assert!(
            matches!(r.outcome, Outcome::Unknown { .. }),
            "{age_years:?}"
        );
        assert_eq!(r.low_bmi, Met::Unknown);
    }
    let adult = Findings {
        age_years: Some(18),
        ..well()
    };
    assert_eq!(assess(&adult, &glim()).outcome, Outcome::NotMet);
}

#[test]
fn criteria_that_make_no_sense_say_nothing() {
    let changes: [fn(&mut Criteria); 9] = [
        |c| c.source = " ".into(),
        |c| c.from_age_years = -1,
        |c| c.older_from_years = 1,
        |c| c.recent_days = 0,
        |c| c.loss_recent_percent = 11.0,
        |c| c.loss_recent_percent = 0.0,
        |c| c.severe_bmi.younger = 0.0,
        |c| c.severe_longer_percent = f64::NAN,
        |c| {
            c.severe_bmi = LowBmi {
                younger: 21.0,
                older: 20.0,
            }
        },
    ];
    for change in changes {
        let mut c = glim();
        change(&mut c);
        assert!(matches!(
            assess(&well(), &c).outcome,
            Outcome::Unknown { .. }
        ));
    }
}

#[test]
fn body_mass_index_needs_both_and_never_guesses() {
    assert_eq!(bmi(Some(80.0), Some(200.0)), Some(20.0));
    assert_eq!(bmi(None, Some(200.0)), None);
    assert_eq!(bmi(Some(80.0), None), None);
    assert_eq!(bmi(Some(0.0), Some(200.0)), None);
    assert_eq!(bmi(Some(80.0), Some(f64::NAN)), None);
}

#[test]
fn the_source_and_its_licence_are_named() {
    assert!(glim().source.contains("tables 3 and 4"));
    assert!(GLIM_LICENCE.contains("CC BY 4.0"));
}

/// At 2 metres, which is all that was tried before, the square and the double of the height are one number.
#[test]
fn body_mass_index_divides_by_the_square_of_the_height() {
    let of = |kg, cm| bmi(Some(kg), Some(cm)).unwrap();
    assert!((of(50.0, 160.0) - 19.531_25).abs() < 1e-9);
    assert!((of(90.0, 150.0) - 40.0).abs() < 1e-9);
}

#[test]
fn only_the_figures_for_asia_with_a_low_index_leave_the_stage_open() {
    let ill = Findings {
        weight: lost(8.0, 100),
        inflammation: Seen::Yes,
        ..well()
    };
    let asia = Findings {
        reference: Some(Reference::Asia),
        ..ill.clone()
    };
    assert_eq!(assess(&asia, &glim()).low_bmi, Met::No);
    assert_eq!(stage(&asia), Some(Stage::Moderate));
    let general = Findings {
        bmi: Some(19.0),
        ..ill
    };
    assert_eq!(assess(&general, &glim()).low_bmi, Met::Yes);
    assert_eq!(stage(&general), Some(Stage::Moderate));
}

#[test]
fn a_body_mass_index_exactly_on_a_figure_is_not_below_it() {
    for (kg, height_cm) in [(64.8, 180.0), (51.2, 160.0)] {
        assert_eq!(
            bmi(Some(kg), Some(height_cm)),
            Some(20.0),
            "{kg} at {height_cm}"
        );
        let f = Findings {
            bmi: bmi(Some(kg), Some(height_cm)),
            ..well()
        };
        assert_eq!(assess(&f, &glim()).low_bmi, Met::No);
    }
    // Every height from 100.0 to 220.0 cm, at a weight that gives exactly 20 or 22.
    for tenths in (1000_u32..=2200).step_by(5) {
        let cm = f64::from(tenths) / 10.0;
        for on in [20_u32, 22] {
            // kg = on * (cm / 100)^2, in exact decimal arithmetic.
            let kg = f64::from(on * tenths * tenths) / 1_000_000.0;
            assert_eq!(bmi(Some(kg), Some(cm)), Some(f64::from(on)), "{kg} at {cm}");
        }
    }
}

#[test]
fn a_body_mass_index_of_nothing_or_less_is_unknown_and_a_word_is_no_source() {
    for bad in [0.0, -1.0] {
        let f = Findings {
            bmi: Some(bad),
            ..well()
        };
        assert_eq!(assess(&f, &glim()).low_bmi, Met::Unknown, "{bad}");
    }
    let unsourced = Criteria {
        source: "N/A".into(),
        ..glim()
    };
    assert_ne!(assess(&well(), &unsourced).outcome, Outcome::NotMet);
}

/// A height converted from inches carries more digits than an integer holds once it is squared. The index is still said.
#[test]
fn a_converted_height_with_many_digits_still_gives_an_index() {
    let index = bmi(Some(45.359_237), Some(66.0 * 2.54)).expect("an index");
    assert!((index - 16.140_3).abs() < 0.001, "{index}");
}
