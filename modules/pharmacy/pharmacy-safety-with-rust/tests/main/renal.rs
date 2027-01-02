use pharmacy_safety::renal::{Limit, Rule, limit};

fn rules() -> Vec<Rule> {
    let r = |egfr_below, max_daily_mg| Rule {
        egfr_below,
        max_daily_mg,
        source: "test".into(),
    };
    vec![r(60.0, 800.0), r(30.0, 400.0)]
}

#[test]
fn the_edge_is_strictly_below() {
    assert_eq!(limit(Some(60.0), &rules()), Limit::NoAdjustment);
    assert_eq!(
        limit(Some(59.9), &rules()),
        Limit::Max {
            max_daily_mg: 800.0
        }
    );
    assert_eq!(
        limit(Some(30.0), &rules()),
        Limit::Max {
            max_daily_mg: 800.0
        }
    );
    assert_eq!(
        limit(Some(29.9), &rules()),
        Limit::Max {
            max_daily_mg: 400.0
        }
    );
}

#[test]
fn a_missing_or_unusable_egfr_is_unknown_never_no_adjustment() {
    for bad in [
        None,
        Some(f64::NAN),
        Some(0.0),
        Some(-5.0),
        Some(f64::INFINITY),
    ] {
        assert!(matches!(limit(bad, &rules()), Limit::Unknown { .. }));
    }
}

#[test]
fn no_rules_is_unknown_never_no_adjustment() {
    assert!(matches!(limit(Some(10.0), &[]), Limit::Unknown { .. }));
}

#[test]
fn a_rule_that_is_not_a_number_is_unknown() {
    let mut r = rules();
    r.push(Rule {
        egfr_below: f64::NAN,
        max_daily_mg: 1.0,
        source: "test".into(),
    });
    assert!(matches!(limit(Some(10.0), &r), Limit::Unknown { .. }));
}

#[test]
fn the_rule_order_does_not_matter() {
    let mut r = rules();
    r.reverse();
    assert_eq!(
        limit(Some(20.0), &r),
        Limit::Max {
            max_daily_mg: 400.0
        }
    );
}

#[test]
fn a_dose_limit_that_is_not_usable_is_unknown_and_a_limit_of_nothing_is_a_limit() {
    let with = |max_daily_mg| {
        let rule = Rule {
            egfr_below: 60.0,
            max_daily_mg,
            source: "test".into(),
        };
        limit(Some(10.0), &[rule])
    };
    for bad in [f64::NAN, f64::INFINITY, -1.0] {
        assert!(matches!(with(bad), Limit::Unknown { .. }), "{bad}");
    }
    assert_eq!(with(0.0), Limit::Max { max_daily_mg: 0.0 });
}

#[test]
fn a_rule_with_no_source_gives_no_limit() {
    let mut unsourced = rules();
    for r in &mut unsourced {
        r.source = " ".into();
    }
    assert!(matches!(
        limit(Some(45.0), &unsourced),
        Limit::Unknown { .. }
    ));
}

#[test]
fn a_word_for_nothing_is_no_source_for_a_renal_rule() {
    let mut unsourced = rules();
    for rule in &mut unsourced {
        rule.source = "N/A".into();
    }
    assert!(matches!(
        limit(Some(10.0), &unsourced),
        Limit::Unknown { .. }
    ));
}
