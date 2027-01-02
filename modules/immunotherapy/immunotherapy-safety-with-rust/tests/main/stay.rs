use immunotherapy_safety::stay::{Look, Rule, Stay, stay};

// Invented: 100 seconds.
fn rule() -> Rule {
    Rule {
        source: "test".into(),
        least_seconds: 100,
    }
}

fn look(at_unix: i64, reaction: Option<bool>) -> Look {
    Look {
        by: "A".into(),
        at_unix,
        reaction,
    }
}

fn of(looks: &[Look], now: i64) -> Stay {
    stay(Some(1000), looks, &rule(), now)
}

#[test]
fn nobody_leaves_before_the_wait_is_over_and_somebody_looked() {
    let good = |at| [look(at, Some(false))];
    assert_eq!(of(&good(1099), 1099), Stay::Wait { until_unix: 1100 });
    assert_eq!(of(&good(1099), 1100), Stay::LookFirst);
    assert_eq!(of(&good(1100), 1100), Stay::MayLeave);
    assert_eq!(of(&[], 1100), Stay::LookFirst);
    assert_eq!(of(&[look(1100, None)], 1100), Stay::LookFirst);
    // A look that has not happened, or that nobody made, is no look.
    assert_eq!(of(&good(1201), 1200), Stay::LookFirst);
    let nobody = Look {
        by: "n/a".into(),
        ..look(1100, Some(false))
    };
    assert_eq!(of(&[nobody], 1100), Stay::LookFirst);
}

#[test]
fn a_reaction_keeps_them_whatever_came_after() {
    let looks = [look(1000, Some(true)), look(1150, Some(false))];
    assert_eq!(of(&looks, 1000), Stay::Reaction);
    assert_eq!(of(&looks, 1200), Stay::Reaction);
    // Whatever the rule says.
    let bad = Rule {
        source: String::new(),
        ..rule()
    };
    assert_eq!(stay(Some(1000), &looks, &bad, 1200), Stay::Reaction);
    // One before the injection is about something else.
    assert_eq!(
        of(&[look(999, Some(true)), look(1150, Some(false))], 1200),
        Stay::MayLeave
    );
}

#[test]
fn a_time_or_a_rule_that_makes_no_sense_is_unknown() {
    let looks = [look(1100, Some(false))];
    assert_eq!(stay(None, &looks, &rule(), 1100), Stay::Unknown);
    assert_eq!(stay(Some(1101), &looks, &rule(), 1100), Stay::Unknown);
    for bad in [
        Rule {
            source: "tbd".into(),
            ..rule()
        },
        Rule {
            least_seconds: 0,
            ..rule()
        },
        Rule {
            least_seconds: i64::MAX,
            ..rule()
        },
    ] {
        assert_eq!(
            stay(Some(1000), &looks, &bad, 1100),
            Stay::Unknown,
            "{bad:?}"
        );
    }
}

#[test]
fn it_round_trips_through_json() {
    let answer = of(&[], 1050);
    let json = serde_json::to_string(&answer).unwrap();
    assert_eq!(serde_json::from_str::<Stay>(&json).unwrap(), answer);
}

/// IMT-4: a reaction keeps them. One written by a device whose clock is ahead is still a reaction.
#[test]
fn a_reaction_stamped_after_now_still_keeps_them() {
    let looks = [look(1100, Some(false)), look(1201, Some(true))];
    assert_eq!(of(&looks, 1200), Stay::Reaction);
}
