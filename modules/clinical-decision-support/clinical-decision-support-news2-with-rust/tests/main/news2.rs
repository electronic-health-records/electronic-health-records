use clinical_decision_support_news2::{Consciousness, News2, Observations, Risk, Spo2Scale, score};

/// Every parameter scores 0.
fn normal() -> Observations {
    Observations {
        age_years: Some(40),
        pregnant: Some(false),
        respiration_rate: Some(16.0),
        spo2: Some(98.0),
        spo2_scale: Some(Spo2Scale::One),
        supplemental_oxygen: Some(false),
        systolic_bp: Some(120.0),
        pulse: Some(70.0),
        consciousness: Some(Consciousness::Alert),
        temperature: Some(37.0),
    }
}

fn of(r: &News2, parameter: &str) -> Option<u8> {
    r.parameters
        .iter()
        .find(|p| p.parameter == parameter)
        .unwrap()
        .score
}

/// Both edges of every band of chart 1, so that a limit moved by one step fails.
#[test]
fn every_band_edge_matches_chart_1() {
    type Set = fn(&mut Observations, f64);
    type Row = (&'static str, Set, &'static [(f64, u8)]);
    let table: [Row; 5] = [
        (
            "respiration rate",
            |o, v| o.respiration_rate = Some(v),
            &[
                (8.0, 3),
                (9.0, 1),
                (11.0, 1),
                (12.0, 0),
                (20.0, 0),
                (21.0, 2),
                (24.0, 2),
                (25.0, 3),
            ],
        ),
        (
            "oxygen saturation",
            |o, v| o.spo2 = Some(v),
            &[
                (91.0, 3),
                (92.0, 2),
                (93.0, 2),
                (94.0, 1),
                (95.0, 1),
                (96.0, 0),
                (100.0, 0),
            ],
        ),
        (
            "systolic blood pressure",
            |o, v| o.systolic_bp = Some(v),
            &[
                (90.0, 3),
                (91.0, 2),
                (100.0, 2),
                (101.0, 1),
                (110.0, 1),
                (111.0, 0),
                (219.0, 0),
                (220.0, 3),
            ],
        ),
        (
            "pulse",
            |o, v| o.pulse = Some(v),
            &[
                (40.0, 3),
                (41.0, 1),
                (50.0, 1),
                (51.0, 0),
                (90.0, 0),
                (91.0, 1),
                (110.0, 1),
                (111.0, 2),
                (130.0, 2),
                (131.0, 3),
            ],
        ),
        (
            "temperature",
            |o, v| o.temperature = Some(v),
            &[
                (35.0, 3),
                (35.1, 1),
                (36.0, 1),
                (36.1, 0),
                (38.0, 0),
                (38.1, 1),
                (39.0, 1),
                (39.1, 2),
            ],
        ),
    ];
    for (name, set, cases) in table {
        for (value, expected) in cases {
            let mut o = normal();
            set(&mut o, *value);
            assert_eq!(of(&score(&o), name), Some(*expected), "{name} {value}");
        }
    }
}

#[test]
fn scale_2_matches_chart_1_on_air_and_on_oxygen() {
    let on = |v: f64, oxygen| {
        let o = Observations {
            spo2: Some(v),
            spo2_scale: Some(Spo2Scale::Two),
            supplemental_oxygen: oxygen,
            ..normal()
        };
        of(&score(&o), "oxygen saturation")
    };
    for (v, expected) in [
        (83.0, 3),
        (84.0, 2),
        (85.0, 2),
        (86.0, 1),
        (87.0, 1),
        (88.0, 0),
        (92.0, 0),
    ] {
        for oxygen in [None, Some(false), Some(true)] {
            assert_eq!(on(v, oxygen), Some(expected), "{v}");
        }
    }
    for (v, expected) in [(93.0, 1), (94.0, 1), (95.0, 2), (96.0, 2), (97.0, 3)] {
        assert_eq!(on(v, Some(true)), Some(expected), "{v} on oxygen");
        assert_eq!(on(v, Some(false)), Some(0), "{v} on air");
        assert_eq!(on(v, None), None, "{v} with neither recorded");
    }
}

#[test]
fn oxygen_scores_2_and_anything_but_alert_scores_3() {
    let o = Observations {
        supplemental_oxygen: Some(true),
        ..normal()
    };
    assert_eq!(score(&o).total, Some(2));
    for c in [
        Consciousness::Confusion,
        Consciousness::Voice,
        Consciousness::Pain,
        Consciousness::Unresponsive,
    ] {
        let r = score(&Observations {
            consciousness: Some(c),
            ..normal()
        });
        assert_eq!(
            (r.total, r.risk, r.red),
            (Some(3), Some(Risk::LowMedium), vec!["consciousness"])
        );
    }
}

#[test]
fn risk_follows_chart_2() {
    assert_eq!(score(&normal()).risk, Some(Risk::Low));
    // 2 + 2 = 4, no red.
    let four = Observations {
        supplemental_oxygen: Some(true),
        pulse: Some(120.0),
        ..normal()
    };
    assert_eq!(
        (score(&four).total, score(&four).risk),
        (Some(4), Some(Risk::Low))
    );
    let five = Observations {
        temperature: Some(38.5),
        ..four
    };
    assert_eq!(
        (score(&five).total, score(&five).risk),
        (Some(5), Some(Risk::Medium))
    );
    let six = Observations {
        systolic_bp: Some(105.0),
        ..five
    };
    assert_eq!(
        (score(&six).total, score(&six).risk),
        (Some(6), Some(Risk::Medium))
    );
    let seven = Observations {
        systolic_bp: Some(95.0),
        ..five
    };
    assert_eq!(
        (score(&seven).total, score(&seven).risk),
        (Some(7), Some(Risk::High))
    );
}

#[test]
fn a_missing_parameter_gives_no_total_and_never_counts_as_zero() {
    let mut missing: Vec<Observations> = Vec::new();
    missing.push(Observations {
        respiration_rate: None,
        ..normal()
    });
    missing.push(Observations {
        spo2: None,
        ..normal()
    });
    missing.push(Observations {
        spo2_scale: None,
        ..normal()
    });
    missing.push(Observations {
        supplemental_oxygen: None,
        ..normal()
    });
    missing.push(Observations {
        systolic_bp: None,
        ..normal()
    });
    missing.push(Observations {
        pulse: None,
        ..normal()
    });
    missing.push(Observations {
        consciousness: None,
        ..normal()
    });
    missing.push(Observations {
        temperature: None,
        ..normal()
    });
    for o in missing {
        let r = score(&o);
        assert_eq!((r.total, r.risk), (None, None));
        let unscored: Vec<_> = r.parameters.iter().filter(|p| p.score.is_none()).collect();
        assert_eq!(unscored.len(), 1);
        assert!(unscored[0].note.is_some());
    }
}

#[test]
fn an_incomplete_set_still_shows_the_risk_it_cannot_be_below() {
    let o = Observations {
        pulse: Some(140.0),
        temperature: None,
        ..normal()
    };
    let r = score(&o);
    assert_eq!(
        (r.total, r.at_least, r.risk_at_least),
        (None, Some(3), Some(Risk::LowMedium))
    );
    assert_eq!(r.red, vec!["pulse"]);
}

#[test]
fn it_refuses_children_pregnancy_and_unknown_age() {
    let refused = [
        Observations {
            age_years: Some(15),
            ..normal()
        },
        Observations {
            age_years: None,
            ..normal()
        },
        Observations {
            pregnant: Some(true),
            ..normal()
        },
    ];
    for o in refused {
        let r = score(&o);
        assert!(r.not_applicable.is_some());
        assert_eq!((r.total, r.at_least, r.risk_at_least), (None, None, None));
    }
    assert_eq!(
        score(&Observations {
            age_years: Some(16),
            ..normal()
        })
        .total,
        Some(0)
    );
}

#[test]
fn unknown_pregnancy_is_a_caution() {
    assert_eq!(
        score(&Observations {
            pregnant: None,
            ..normal()
        })
        .cautions
        .len(),
        1
    );
    assert!(score(&normal()).cautions.is_empty());
}

#[test]
fn an_impossible_or_between_bands_value_is_not_scored_and_not_rounded() {
    for v in [f64::NAN, f64::INFINITY, -1.0, 101.0, 91.5] {
        assert_eq!(
            of(
                &score(&Observations {
                    spo2: Some(v),
                    ..normal()
                }),
                "oxygen saturation"
            ),
            None,
            "{v}"
        );
    }
    for v in [35.05, 98.6, f64::NAN] {
        assert_eq!(
            of(
                &score(&Observations {
                    temperature: Some(v),
                    ..normal()
                }),
                "temperature"
            ),
            None,
            "{v}"
        );
    }
}

#[test]
fn the_json_names_are_the_ones_the_service_and_the_form_use() {
    let o: Observations = serde_json::from_str(
        r#"{"age_years":40,"spo2":90,"spo2_scale":"2","consciousness":"confusion","pulse":140}"#,
    )
    .unwrap();
    let r = serde_json::to_value(score(&o)).unwrap();
    assert_eq!(r["at_least"], 6);
    assert_eq!(r["risk_at_least"], "medium");
    assert_eq!(r["red"], serde_json::json!(["pulse", "consciousness"]));
    assert!(serde_json::from_str::<Observations>(r#"{"puls":140}"#).is_err());
}

/// The lowest value that is believed is scored, and only what is under it is refused.
#[test]
fn the_lowest_plausible_value_is_scored() {
    let mut o = normal();
    o.respiration_rate = Some(0.0);
    o.temperature = Some(20.0);
    let r = score(&o);
    assert_eq!(of(&r, "respiration rate"), Some(3));
    assert_eq!(of(&r, "temperature"), Some(3));
    o.respiration_rate = Some(-1.0);
    o.temperature = Some(19.9);
    let r = score(&o);
    assert_eq!(of(&r, "respiration rate"), None);
    assert_eq!(of(&r, "temperature"), None);
}
