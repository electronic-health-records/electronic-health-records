use obstetrics_safety::loss::{Level, Loss, Lost, Reached, Rule, total};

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
    assert_eq!(lost.at_least_ml, 25.0);
    assert!(lost.not_measured.is_empty());
    assert_eq!(of(&[Some(0.0)]).reached, Reached::BelowEvery);
}

#[test]
fn a_loss_that_was_not_measured_is_never_nothing() {
    for ml in [None, Some(-1.0), Some(f64::NAN), Some(f64::INFINITY)] {
        let lost = total(&[loss("pad", Some(5.0)), loss("floor", ml)], &rule());
        assert_eq!(lost.reached, Reached::Unknown, "{ml:?}");
        assert_eq!(lost.at_least_ml, 5.0);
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
    assert_eq!((lost.at_least_ml, lost.estimated_ml), (12.0, 7.0));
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
