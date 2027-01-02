use paediatrics_safety::dose::{Dose, Rule, Weight, dose};
use paediatrics_safety::weight;

const NOW: i64 = 1_000_000;
const DAY: i64 = 86_400;

fn rule() -> Rule {
    // Invented numbers for the tests: not a real medicine.
    Rule {
        mg_per_kg: 10.0,
        max_dose_mg: 500.0,
        source: "test".into(),
    }
}

// Invented: more than twice, or less than half, is out of line.
fn line() -> weight::Rule {
    weight::Rule {
        source: "test".into(),
        most_times: 2.0,
        within_seconds: DAY,
    }
}

fn w(kg: f64, taken: i64) -> Weight {
    Weight {
        kg,
        taken_unix: taken,
    }
}

#[test]
fn the_dose_is_the_weight_times_the_rate() {
    assert_eq!(
        dose(Some(&w(20.0, NOW)), None, &line(), NOW, DAY, &rule()),
        Dose::Mg {
            mg: 200.0,
            capped: false,
            weight_compared: false,
        }
    );
}

#[test]
fn the_ceiling_edge_is_not_capped_and_just_over_is() {
    assert_eq!(
        dose(Some(&w(50.0, NOW)), None, &line(), NOW, DAY, &rule()),
        Dose::Mg {
            mg: 500.0,
            capped: false,
            weight_compared: false,
        }
    );
    assert_eq!(
        dose(Some(&w(50.1, NOW)), None, &line(), NOW, DAY, &rule()),
        Dose::Mg {
            mg: 500.0,
            capped: true,
            weight_compared: false,
        }
    );
}

#[test]
fn no_weight_is_unknown_never_a_dose() {
    assert!(matches!(
        dose(None, None, &line(), NOW, DAY, &rule()),
        Dose::Unknown { .. }
    ));
}

#[test]
fn a_weight_that_is_not_usable_is_unknown() {
    for kg in [0.0, -3.0, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            dose(Some(&w(kg, NOW)), None, &line(), NOW, DAY, &rule()),
            Dose::Unknown { .. }
        ));
    }
}

#[test]
fn the_weight_age_edge() {
    assert!(matches!(
        dose(Some(&w(20.0, NOW - DAY)), None, &line(), NOW, DAY, &rule()),
        Dose::Mg { .. }
    ));
    assert!(matches!(
        dose(
            Some(&w(20.0, NOW - DAY - 1)),
            None,
            &line(),
            NOW,
            DAY,
            &rule()
        ),
        Dose::Unknown { .. }
    ));
}

#[test]
fn a_weight_from_the_future_is_unknown() {
    assert!(matches!(
        dose(Some(&w(20.0, NOW + 1)), None, &line(), NOW, DAY, &rule()),
        Dose::Unknown { .. }
    ));
}

#[test]
fn a_rule_with_no_source_or_bad_numbers_is_refused() {
    let mut r = rule();
    r.source = "  ".into();
    assert!(matches!(
        dose(Some(&w(20.0, NOW)), None, &line(), NOW, DAY, &r),
        Dose::Unknown { .. }
    ));
    for bad in [0.0, -1.0, f64::NAN] {
        let mut r = rule();
        r.mg_per_kg = bad;
        assert!(matches!(
            dose(Some(&w(20.0, NOW)), None, &line(), NOW, DAY, &r),
            Dose::Unknown { .. }
        ));
        let mut r = rule();
        r.max_dose_mg = bad;
        assert!(matches!(
            dose(Some(&w(20.0, NOW)), None, &line(), NOW, DAY, &r),
            Dose::Unknown { .. }
        ));
    }
}

#[test]
fn times_that_overflow_are_unknown() {
    assert!(matches!(
        dose(
            Some(&w(20.0, i64::MIN)),
            None,
            &line(),
            i64::MAX,
            DAY,
            &rule()
        ),
        Dose::Unknown { .. }
    ));
}

/// H-006: a slip of the decimal point stops the dose, and weighing again lets it through.
#[test]
fn a_weight_out_of_line_with_the_last_one_gives_no_dose() {
    let with = |kg, last: Option<Weight>| {
        dose(Some(&w(kg, NOW)), last.as_ref(), &line(), NOW, DAY, &rule())
    };
    for slip in [200.0, 2.0] {
        let answer = with(slip, Some(w(20.0, NOW - 10)));
        assert!(matches!(answer, Dose::Unknown { .. }), "{slip}");
    }
    let mg = |weight_compared| Dose::Mg {
        mg: 200.0,
        capped: false,
        weight_compared,
    };
    assert_eq!(with(20.0, Some(w(19.0, NOW - 10))), mg(true));
    // Nothing to compare with: a dose, that says so.
    assert_eq!(with(20.0, None), mg(false));
    assert_eq!(with(20.0, Some(w(200.0, NOW - DAY - 1))), mg(false));
    let heavy = Dose::Mg {
        mg: 500.0,
        capped: true,
        weight_compared: true,
    };
    assert_eq!(with(60.0, Some(w(60.0, NOW - 10))), heavy);
}

#[test]
fn a_dose_or_a_weight_exactly_on_its_limit_is_on_it() {
    let rule = Rule {
        mg_per_kg: 0.1,
        max_dose_mg: 0.3,
        source: "test".into(),
    };
    assert_eq!(
        dose(Some(&w(3.0, NOW)), None, &line(), NOW, DAY, &rule),
        Dose::Mg {
            mg: 0.3,
            capped: false,
            weight_compared: false,
        }
    );
    let three = weight::Rule {
        most_times: 3.0,
        ..line()
    };
    assert_eq!(
        weight::compare(&w(2.1, NOW), Some(&w(0.7, NOW - 10)), &three),
        weight::Line::In
    );
}

#[test]
fn a_word_for_nothing_is_no_source() {
    for source in ["N/A", "unknown", "?"] {
        let rule = Rule {
            source: source.into(),
            ..rule()
        };
        let got = dose(Some(&w(20.0, NOW)), None, &line(), NOW, DAY, &rule);
        assert!(matches!(got, Dose::Unknown { .. }), "{source}: {got:?}");
        let unsourced = weight::Rule {
            source: source.into(),
            ..line()
        };
        let got = weight::compare(&w(20.0, NOW), Some(&w(20.0, NOW)), &unsourced);
        assert!(matches!(got, weight::Line::Unknown { .. }), "{source}");
    }
}
