use paediatrics_safety::dose::Weight;
use paediatrics_safety::weight::{Line, Rule, compare};

// Invented: more than twice, or less than half, is out of line.
fn rule() -> Rule {
    Rule {
        source: "test".into(),
        most_times: 2.0,
        within_seconds: 100,
    }
}

fn weight(kg: f64, taken_unix: i64) -> Weight {
    Weight { kg, taken_unix }
}

fn of(kg: f64) -> Line {
    compare(&weight(kg, 1000), Some(&weight(8.0, 950)), &rule())
}

fn unknown(l: &Line) -> bool {
    matches!(l, Line::Unknown { .. })
}

#[test]
fn a_weight_far_from_the_last_one_is_out_of_line() {
    assert_eq!(of(80.0), Line::Out { times: 10.0 });
    assert_eq!(of(2.0), Line::Out { times: 0.25 });
    for kg in [4.0, 8.0, 16.0] {
        assert_eq!(of(kg), Line::In, "{kg}");
    }
    for kg in [3.9, 16.1] {
        assert!(matches!(of(kg), Line::Out { .. }), "{kg}");
    }
}

#[test]
fn with_nothing_to_compare_it_is_unknown_and_never_in_line() {
    let new = weight(8.0, 1000);
    assert!(unknown(&compare(&new, None, &rule())));
    let last_at = |at| compare(&new, Some(&weight(8.0, at)), &rule());
    for at in [900, 1000] {
        assert_eq!(last_at(at), Line::In, "{at}");
    }
    for at in [899, 1001, i64::MIN] {
        assert!(unknown(&last_at(at)), "{at}");
    }
    for kg in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(unknown(&of(kg)), "{kg}");
        assert!(
            unknown(&compare(&new, Some(&weight(kg, 950)), &rule())),
            "{kg}"
        );
    }
}

#[test]
fn a_rule_that_makes_no_sense_is_unknown() {
    let good = rule();
    for bad in [
        Rule {
            source: " ".into(),
            ..good.clone()
        },
        Rule {
            most_times: 1.0,
            ..good.clone()
        },
        Rule {
            most_times: f64::NAN,
            ..good
        },
    ] {
        let answer = compare(&weight(8.0, 1000), Some(&weight(8.0, 950)), &bad);
        assert!(unknown(&answer), "{bad:?}");
    }
}
