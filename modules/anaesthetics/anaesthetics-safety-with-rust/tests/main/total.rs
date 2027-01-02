use anaesthetics_safety::total::{Given, Rule, Total, check};

// Invented: 2 mg for each kilogram and 100 mg for anybody, and a dose counts for 100 seconds.
fn rule() -> Rule {
    Rule {
        source: "test".into(),
        medicine: "alpha".into(),
        most_mg_per_kg: 2.0,
        most_mg: 100.0,
        counts_for_seconds: 100,
    }
}

fn dose(medicine: &str, mg: Option<f64>, at_unix: Option<i64>) -> Given {
    Given {
        medicine: medicine.into(),
        mg,
        at_unix,
    }
}

fn alpha(mg: f64) -> Given {
    dose(" Alpha ", Some(mg), Some(950))
}

fn of(given: &[Given]) -> Total {
    check(Some(given), 20.0, Some(40.0), &rule(), 1000)
}

fn unknown(t: &Total) -> bool {
    matches!(t, Total::Unknown { .. })
}

fn left(left_mg: f64) -> Total {
    Total::NotOver { left_mg }
}

#[test]
fn what_everyone_gave_counts_in_one_total() {
    assert_eq!(of(&[]), left(60.0));
    assert_eq!(of(&[alpha(30.0), alpha(30.0)]), left(0.0));
    assert_eq!(of(&[alpha(30.0), alpha(40.0)]), Total::Over { by_mg: 10.0 });
}

#[test]
fn a_heavy_person_has_no_more_than_anybody_may() {
    let given = [alpha(70.0)];
    let heavy = |next| check(Some(&given), next, Some(90.0), &rule(), 1000);
    assert_eq!(heavy(30.0), left(0.0));
    assert_eq!(heavy(40.0), Total::Over { by_mg: 10.0 });
}

#[test]
fn a_dose_stops_counting_only_when_its_time_is_known() {
    let at = |at_unix| of(&[dose("alpha", Some(70.0), at_unix)]);
    assert_eq!(at(Some(900)), left(60.0));
    let over = Total::Over { by_mg: 10.0 };
    for counts in [Some(901), None, Some(5000), Some(i64::MAX)] {
        assert_eq!(at(counts), over, "{counts:?}");
    }
}

#[test]
fn what_is_not_known_is_unknown() {
    let of_weight = |kg| check(Some(&[]), 20.0, kg, &rule(), 1000);
    for kg in [None, Some(0.0), Some(f64::NAN)] {
        assert!(unknown(&of_weight(kg)), "{kg:?}");
    }
    assert!(unknown(&check(None, 20.0, Some(40.0), &rule(), 1000)));
    for mg in [None, Some(-1.0), Some(f64::NAN)] {
        assert!(unknown(&of(&[dose("alpha", mg, Some(950))])), "{mg:?}");
    }
    for other in ["beta", ""] {
        assert!(unknown(&of(&[dose(other, Some(1.0), Some(950))])));
    }
    for next in [0.0, -1.0, f64::INFINITY] {
        assert!(unknown(&check(Some(&[]), next, Some(40.0), &rule(), 1000)));
    }
    // One that no longer counts hides nothing.
    assert_eq!(of(&[dose("beta", None, Some(100))]), left(60.0));
}

#[test]
fn over_is_told_whatever_else_is_not_known() {
    let over = |by_mg| Total::Over { by_mg };
    let vague = [
        alpha(70.0),
        dose("alpha", None, None),
        dose("beta", None, None),
    ];
    assert_eq!(of(&vague), over(10.0));
    // With no weight, only the most for anybody is known.
    let no_weight = |next| check(None, next, None, &rule(), 1000);
    assert_eq!(no_weight(110.0), over(10.0));
    assert!(unknown(&no_weight(100.0)));
}

#[test]
fn a_rule_that_makes_no_sense_is_unknown() {
    let good = rule();
    let bad = [
        Rule {
            source: "N/A".into(),
            ..good.clone()
        },
        Rule {
            medicine: " ".into(),
            ..good.clone()
        },
        Rule {
            most_mg_per_kg: 0.0,
            ..good.clone()
        },
        Rule {
            most_mg: f64::NAN,
            ..good.clone()
        },
        Rule {
            counts_for_seconds: 0,
            ..good
        },
    ];
    for r in bad {
        assert!(
            unknown(&check(Some(&[]), 1.0, Some(40.0), &r, 1000)),
            "{r:?}"
        );
    }
}

#[test]
fn a_total_exactly_on_the_most_in_decimals_is_not_over() {
    let rule = Rule {
        most_mg_per_kg: 3.0,
        most_mg: 500.0,
        ..rule()
    };
    let add = |given: f64, next, kg| check(Some(&[alpha(given)]), next, Some(kg), &rule, 1000);
    // A most from the weight: 70.1 kg at 3 mg is 210.3 mg.
    assert_eq!(add(200.0, 10.3, 70.1), left(0.0));
    assert_eq!(add(30.6, 19.8, 16.8), left(0.0));
    assert!(matches!(add(200.0, 10.4, 70.1), Total::Over { .. }));
}
