use hormone_therapy_safety::companion::{Companion, Exempt, Rule, companion};

fn rule() -> Rule {
    Rule {
        source: "test".into(),
        hormone: "alpha".into(),
        companions: vec!["beta".into(), "gamma".into()],
    }
}

fn of(taken: &[&str], exempt: &Exempt) -> Companion {
    let list: Vec<String> = taken.iter().map(|s| (*s).to_string()).collect();
    companion(Some(&list), exempt, &rule())
}

fn exempt() -> Exempt {
    Exempt::Yes { by: "A".into() }
}

#[test]
fn a_hormone_alone_is_told() {
    assert_eq!(of(&["Alpha"], &Exempt::No), Companion::Missing);
    assert_eq!(of(&["alpha", "delta"], &Exempt::No), Companion::Missing);
    for with in ["beta", " GAMMA "] {
        for e in [Exempt::No, Exempt::NotAsked, exempt()] {
            assert_eq!(of(&["alpha", with], &e), Companion::Beside, "{with} {e:?}");
        }
    }
}

#[test]
fn no_companion_is_needed_only_when_somebody_found_that() {
    assert_eq!(of(&["alpha"], &exempt()), Companion::NotNeeded);
    assert_eq!(of(&["alpha"], &Exempt::NotAsked), Companion::Unknown);
    let nobody = Exempt::Yes {
        by: "not known".into(),
    };
    assert_eq!(of(&["alpha"], &nobody), Companion::Unknown);
}

#[test]
fn a_list_that_nobody_took_or_with_an_unnamed_medicine_is_unknown() {
    assert_eq!(companion(None, &Exempt::No, &rule()), Companion::Unknown);
    assert_eq!(of(&[], &Exempt::No), Companion::NotTaken);
    assert_eq!(of(&["beta"], &Exempt::No), Companion::NotTaken);
    // The one without a name may be the hormone, or its companion.
    assert_eq!(of(&["beta", "?"], &Exempt::No), Companion::Unknown);
    assert_eq!(of(&["alpha", "unknown"], &Exempt::No), Companion::Unknown);
}

#[test]
fn a_rule_that_makes_no_sense_is_unknown() {
    let good = rule();
    for bad in [
        Rule {
            source: "n/a".into(),
            ..good.clone()
        },
        Rule {
            hormone: String::new(),
            ..good.clone()
        },
        Rule {
            companions: vec![],
            ..good.clone()
        },
        Rule {
            companions: vec!["beta".into(), "-".into()],
            ..good.clone()
        },
        Rule {
            companions: vec!["Alpha".into()],
            ..good
        },
    ] {
        let list = ["alpha".to_string(), "beta".to_string()];
        assert_eq!(
            companion(Some(&list), &Exempt::No, &bad),
            Companion::Unknown,
            "{bad:?}"
        );
    }
}

#[test]
fn it_round_trips_through_json() {
    let answer = of(&["alpha"], &Exempt::NotAsked);
    let json = serde_json::to_string(&answer).unwrap();
    assert_eq!(serde_json::from_str::<Companion>(&json).unwrap(), answer);
}
