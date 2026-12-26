use obstetrics_safety::loss::{AmountError, Level, Loss, Lost, Reached, Rule, total};

fn level(name: &str, from_ml: f64) -> Level {
    Level {
        name: name.into(),
        from_ml,
    }
}

// Invented: two levels, from 10 and from 20.
fn rule() -> Rule {
    Rule {
        source: "test".into(),
        levels: vec![level("first", 10.0), level("second", 20.0)],
    }
}

fn loss(what: &str, ml: Option<f64>) -> Loss {
    Loss {
        what: what.into(),
        ml,
        estimated: false,
    }
}

fn of(amounts: &[Option<f64>]) -> Lost {
    let losses: Vec<Loss> = amounts.iter().map(|ml| loss("pad", *ml)).collect();
    total(&losses, &rule())
}

fn reached(name: &str) -> Reached {
    Reached::Level(name.into())
}

#[test]
fn losses_are_added_up_and_reach_a_level() {
    assert_eq!(of(&[Some(4.0), Some(5.5)]).reached, Reached::BelowEvery);
    assert_eq!(of(&[Some(4.0), Some(6.0)]).reached, reached("first"));
    assert_eq!(of(&[Some(10.0), Some(9.5)]).reached, reached("first"));
    let lost = of(&[Some(10.0), Some(10.0), Some(5.0)]);
    assert_eq!(lost.reached, reached("second"));
    assert_eq!(lost.at_least_ml, Some(25.0));
    assert!(lost.not_measured.is_empty());
    assert_eq!(of(&[Some(0.0)]).reached, Reached::BelowEvery);
}

#[test]
fn a_loss_that_was_not_measured_is_never_nothing() {
    for ml in [None, Some(-1.0), Some(f64::NAN), Some(f64::INFINITY)] {
        let lost = total(&[loss("pad", Some(5.0)), loss("floor", ml)], &rule());
        assert_eq!(lost.reached, Reached::Unknown, "{ml:?}");
        assert_eq!(lost.at_least_ml, Some(5.0));
        assert_eq!(lost.not_measured, ["floor"]);
        // A level that what is known has reached is told.
        let more = total(&[loss("pad", Some(15.0)), loss("floor", ml)], &rule());
        assert_eq!(more.reached, reached("first"));
        assert_eq!(more.not_measured, ["floor"]);
    }
}

#[test]
fn no_loss_on_record_is_unknown() {
    assert_eq!(of(&[]).reached, Reached::Unknown);
}

#[test]
fn what_was_only_estimated_is_told() {
    let guess = Loss {
        estimated: true,
        ..loss("bed", Some(7.0))
    };
    let lost = total(&[guess, loss("pad", Some(5.0))], &rule());
    assert_eq!(
        (lost.at_least_ml, lost.estimated_ml),
        (Some(12.0), Some(7.0))
    );
}

#[test]
fn a_rule_that_makes_no_sense_reaches_no_level() {
    let with = |source: &str, levels: Vec<Level>| {
        let source = source.into();
        total(&[loss("pad", Some(50.0))], &Rule { source, levels }).reached
    };
    assert_eq!(with("test", vec![level("first", 10.0)]), reached("first"));
    assert_eq!(with("TBC", vec![level("first", 10.0)]), Reached::Unknown);
    for levels in [
        vec![],
        vec![level("?", 10.0)],
        vec![level("first", 0.0)],
        vec![level("first", f64::NAN)],
        vec![level("first", 10.0), level("second", 10.0)],
        vec![level("second", 20.0), level("first", 10.0)],
    ] {
        assert_eq!(with("test", levels.clone()), Reached::Unknown, "{levels:?}");
    }
}

#[test]
fn a_decimal_total_reaches_exactly_the_levels_it_should() {
    for n in 1..=36 {
        let first = f64::from(n) / 10.0;
        for k in 1..=36 {
            let second = f64::from(k) / 10.0;
            let limit = f64::from(n + k) / 10.0;
            let rule = Rule {
                source: "test".into(),
                levels: vec![level("exact", limit), level("higher", limit.next_up())],
            };
            let check = |a, b| total(&[loss("a", Some(a)), loss("b", Some(b))], &rule).reached;
            assert_eq!(check(first, second), reached("exact"), "{first} + {second}");
            assert_eq!(check(first, second.next_down()), Reached::BelowEvery);
        }
    }
}

#[test]
fn accumulating_small_entries_is_independent_of_order() {
    let mut losses = vec![loss("one", Some(0.1)); 100];
    losses.push(loss("other", Some(10.0)));
    for _ in 0..2 {
        let result = total(&losses, &rule());
        assert_eq!(result.reached, reached("second"));
        assert_eq!(result.at_least_ml, Some(20.0));
        losses.reverse();
    }
}

#[test]
fn a_missing_total_is_distinct_from_a_recorded_zero() {
    for lost in [of(&[]), of(&[None, Some(-1.0), Some(f64::NAN)])] {
        assert_eq!(lost.at_least_ml, None);
        assert_eq!(lost.estimated_ml, None);
        assert_eq!(lost.amount_error, Some(AmountError::NoUsableAmount));
        assert_eq!(lost.reached, Reached::Unknown);
        let json = serde_json::to_value(&lost).unwrap();
        assert_eq!(json["amount_error"], "NoUsableAmount");
        assert!(json["at_least_ml"].is_null());
    }
    let zero = of(&[Some(-0.0)]);
    assert_eq!(zero.at_least_ml, Some(0.0));
    assert_eq!(zero.estimated_ml, Some(0.0));
    assert_eq!(zero.amount_error, None);
    assert!(
        serde_json::to_value(zero)
            .unwrap()
            .get("amount_error")
            .is_none()
    );
}

#[test]
fn estimated_amounts_are_added_separately_and_rounded_once() {
    let estimate = |ml| Loss {
        estimated: true,
        ..loss("bed", Some(ml))
    };
    let entries = [
        estimate(0.1),
        loss("pad", Some(0.2)),
        estimate(0.7),
        loss("floor", None),
    ];
    let lost = total(
        &entries,
        &Rule {
            source: "test".into(),
            levels: vec![level("one", 1.0)],
        },
    );
    assert_eq!(lost.at_least_ml, Some(1.0));
    assert_eq!(lost.estimated_ml, Some(0.8));
    assert_eq!(lost.not_measured, ["floor"]);
    assert_eq!(lost.reached, reached("one"));
    let json = serde_json::to_value(&lost).unwrap();
    assert_eq!(json["estimated_ml"], 0.8);
    assert_eq!(serde_json::from_value::<Lost>(json).unwrap(), lost);
}

#[test]
fn an_overflow_does_not_erase_the_level_or_a_usable_subtotal() {
    let large = Loss {
        estimated: true,
        ..loss("estimate", Some(f64::MAX))
    };
    for also_estimated in [false, true] {
        let other = Loss {
            estimated: also_estimated,
            ..large.clone()
        };
        let lost = total(&[large.clone(), other], &rule());
        assert_eq!(lost.at_least_ml, None);
        assert_eq!(lost.amount_error, Some(AmountError::OutOfRange));
        assert_eq!(lost.estimated_ml, (!also_estimated).then_some(f64::MAX));
        assert_eq!(lost.reached, reached("second"));
    }
    let tiny = f64::from_bits(1);
    assert_eq!(of(&[Some(tiny)]).at_least_ml, Some(tiny));
    assert_eq!(
        of(&[Some(tiny), Some(f64::MAX)]).at_least_ml,
        Some(f64::MAX)
    );
}

#[test]
fn a_rounded_display_value_does_not_promote_a_level() {
    // The decimal sum falls just short of 10, even though the nearest f64 is 10.
    let lost = of(&[Some(9.0), Some(1.0_f64.next_down())]);
    assert_eq!(lost.at_least_ml, Some(10.0));
    assert_eq!(lost.reached, Reached::BelowEvery);
}
