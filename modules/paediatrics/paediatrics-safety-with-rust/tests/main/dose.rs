use paediatrics_safety::dose::{Dose, Rule, Weight, dose};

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

fn w(kg: f64, taken: i64) -> Weight {
    Weight {
        kg,
        taken_unix: taken,
    }
}

#[test]
fn the_dose_is_the_weight_times_the_rate() {
    assert_eq!(
        dose(Some(&w(20.0, NOW)), NOW, DAY, &rule()),
        Dose::Mg {
            mg: 200.0,
            capped: false
        }
    );
}

#[test]
fn the_ceiling_edge_is_not_capped_and_just_over_is() {
    assert_eq!(
        dose(Some(&w(50.0, NOW)), NOW, DAY, &rule()),
        Dose::Mg {
            mg: 500.0,
            capped: false
        }
    );
    assert_eq!(
        dose(Some(&w(50.1, NOW)), NOW, DAY, &rule()),
        Dose::Mg {
            mg: 500.0,
            capped: true
        }
    );
}

#[test]
fn no_weight_is_unknown_never_a_dose() {
    assert!(matches!(
        dose(None, NOW, DAY, &rule()),
        Dose::Unknown { .. }
    ));
}

#[test]
fn a_weight_that_is_not_usable_is_unknown() {
    for kg in [0.0, -3.0, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            dose(Some(&w(kg, NOW)), NOW, DAY, &rule()),
            Dose::Unknown { .. }
        ));
    }
}

#[test]
fn the_weight_age_edge() {
    assert!(matches!(
        dose(Some(&w(20.0, NOW - DAY)), NOW, DAY, &rule()),
        Dose::Mg { .. }
    ));
    assert!(matches!(
        dose(Some(&w(20.0, NOW - DAY - 1)), NOW, DAY, &rule()),
        Dose::Unknown { .. }
    ));
}

#[test]
fn a_weight_from_the_future_is_unknown() {
    assert!(matches!(
        dose(Some(&w(20.0, NOW + 1)), NOW, DAY, &rule()),
        Dose::Unknown { .. }
    ));
}

#[test]
fn a_rule_with_no_source_or_bad_numbers_is_refused() {
    let mut r = rule();
    r.source = "  ".into();
    assert!(matches!(
        dose(Some(&w(20.0, NOW)), NOW, DAY, &r),
        Dose::Unknown { .. }
    ));
    for bad in [0.0, -1.0, f64::NAN] {
        let mut r = rule();
        r.mg_per_kg = bad;
        assert!(matches!(
            dose(Some(&w(20.0, NOW)), NOW, DAY, &r),
            Dose::Unknown { .. }
        ));
        let mut r = rule();
        r.max_dose_mg = bad;
        assert!(matches!(
            dose(Some(&w(20.0, NOW)), NOW, DAY, &r),
            Dose::Unknown { .. }
        ));
    }
}

#[test]
fn times_that_overflow_are_unknown() {
    assert!(matches!(
        dose(Some(&w(20.0, i64::MIN)), i64::MAX, DAY, &rule()),
        Dose::Unknown { .. }
    ));
}
