use clinical_decision_support_engine::rule::{
    Condition, Fact, Facts, Operator, Rule, RuleError, Status, Truth,
};

const EXAMPLE: &str = include_str!("../../../knowledge/example-analyte.json");

fn example() -> Rule {
    Rule::from_json(EXAMPLE).unwrap()
}

fn fact(number: f64, unit: &str, age: u32) -> Fact {
    Fact {
        number: Some(number),
        unit: Some(unit.into()),
        age_minutes: Some(age),
        ..Fact::default()
    }
}

fn facts(analyte: Option<Fact>, exempt: Option<bool>) -> Facts {
    let mut f = Facts::new();
    if let Some(a) = analyte {
        f.insert("example-analyte".into(), a);
    }
    if exempt.is_some() {
        f.insert(
            "example-exemption".into(),
            Fact {
                flag: exempt,
                ..Fact::default()
            },
        );
    }
    f
}

#[test]
fn the_example_fires_only_when_everything_is_known_and_holds() {
    let rule = example();
    let high = || Some(fact(11.0, "mmol/L", 5));
    assert!(rule.evaluate(&facts(high(), Some(false))).fires);
    assert_eq!(
        rule.evaluate(&facts(high(), Some(true))).truth,
        Truth::False
    );
    assert_eq!(rule.evaluate(&facts(high(), None)).truth, Truth::Unknown);
    assert_eq!(
        rule.evaluate(&facts(Some(fact(10.0, "mmol/L", 5)), Some(false)))
            .truth,
        Truth::False
    );
}

#[test]
fn wrong_unit_stale_untimed_and_missing_evidence_are_unknown_with_a_reason() {
    let untimed = Fact {
        age_minutes: None,
        ..fact(11.0, "mmol/L", 0)
    };
    let no_unit = Fact {
        unit: None,
        ..fact(11.0, "mmol/L", 0)
    };
    let cases = [
        (Some(fact(11.0, "mg/dL", 5)), "mg/dL"),
        (Some(fact(11.0, "mmol/L", 1441)), "1441 minutes old"),
        (Some(untimed), "no time"),
        (Some(no_unit), "no unit"),
        (Some(fact(f64::NAN, "mmol/L", 5)), "no measurement"),
        (None, "not recorded"),
    ];
    for (analyte, why) in cases {
        let e = example().evaluate(&facts(analyte, Some(false)));
        assert_eq!((e.fires, e.truth), (false, Truth::Unknown));
        assert!(
            e.steps[0].note.contains(why),
            "{} should say {why}",
            e.steps[0].note
        );
    }
}

#[test]
fn evidence_exactly_at_the_age_limit_is_used() {
    assert!(
        example()
            .evaluate(&facts(Some(fact(11.0, "mmol/L", 1440)), Some(false)))
            .fires
    );
}

#[test]
fn all_any_and_not_follow_three_valued_logic() {
    let flag = |name: &str| Condition::Flag { fact: name.into() };
    let mut f = Facts::new();
    f.insert(
        "t".into(),
        Fact {
            flag: Some(true),
            ..Fact::default()
        },
    );
    f.insert(
        "f".into(),
        Fact {
            flag: Some(false),
            ..Fact::default()
        },
    );
    let value = |when: Condition| Rule { when, ..example() }.evaluate(&f).truth;
    use Condition::{All, Any, Not};
    assert_eq!(value(All(vec![flag("u"), flag("f")])), Truth::False);
    assert_eq!(value(All(vec![flag("u"), flag("t")])), Truth::Unknown);
    assert_eq!(value(All(vec![flag("t"), flag("t")])), Truth::True);
    assert_eq!(value(Any(vec![flag("u"), flag("t")])), Truth::True);
    assert_eq!(value(Any(vec![flag("u"), flag("f")])), Truth::Unknown);
    assert_eq!(value(Any(vec![flag("f"), flag("f")])), Truth::False);
    assert_eq!(value(Not(Box::new(flag("u")))), Truth::Unknown);
    assert_eq!(value(Not(Box::new(flag("f")))), Truth::True);
}

#[test]
fn each_operator_is_right_at_its_limit() {
    for (operator, at_limit) in [
        (Operator::Below, Truth::False),
        (Operator::AtMost, Truth::True),
        (Operator::AtLeast, Truth::True),
        (Operator::Above, Truth::False),
    ] {
        let when = Condition::Compare {
            fact: "example-analyte".into(),
            operator,
            value: 10.0,
            unit: "mmol/L".into(),
            max_age_minutes: 60,
        };
        let rule = Rule { when, ..example() };
        assert_eq!(
            rule.evaluate(&facts(Some(fact(10.0, "mmol/L", 1)), None))
                .truth,
            at_limit,
            "{operator:?}"
        );
    }
}

#[test]
fn the_explanation_shows_every_leaf_even_after_the_answer_is_settled() {
    let e = example().evaluate(&facts(Some(fact(1.0, "mmol/L", 5)), None));
    assert_eq!((e.truth, e.steps.len()), (Truth::False, 2));
}

#[test]
fn a_draft_or_retired_rule_never_fires() {
    for status in [Status::Draft, Status::Retired] {
        let e = Rule {
            status,
            ..example()
        }
        .evaluate(&facts(Some(fact(11.0, "mmol/L", 5)), Some(false)));
        assert_eq!((e.fires, e.truth), (false, Truth::True));
    }
}

#[test]
fn a_rule_without_a_source_or_with_an_unknown_field_is_refused() {
    let mut rule = example();
    rule.source.limits = " ".into();
    assert!(matches!(rule.validate(), Err(RuleError::Invalid(_))));
    let misspelt = EXAMPLE.replace("max_age_minutes", "max_age_minuts");
    assert!(matches!(
        Rule::from_json(&misspelt),
        Err(RuleError::Json(_))
    ));
    let rule = Rule {
        when: Condition::All(vec![]),
        ..example()
    };
    assert!(rule.validate().is_err());
    let rule = Rule {
        summary: "x".repeat(140),
        ..example()
    };
    assert!(rule.validate().is_err());
    let rule = Rule {
        summary: "x".repeat(139),
        ..example()
    };
    assert!(rule.validate().is_ok());
}
