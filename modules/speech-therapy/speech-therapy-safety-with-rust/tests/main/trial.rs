use speech_therapy_safety::trial::{Rule, Swallow, Trial, Try, trial};

// Invented: two tries.
fn rule() -> Rule {
    Rule {
        source: "test".into(),
        least_tries: 2,
    }
}

fn saw(signs: &[&str]) -> Try {
    Try {
        signs: Some(signs.iter().map(|s| (*s).to_string()).collect()),
    }
}

const NOT_WATCHED: Try = Try { signs: None };

fn with(tries: &[Try]) -> Trial {
    Trial {
        by: "A".into(),
        fit_to_try: Some(true),
        tries: tries.to_vec(),
    }
}

fn unknown(s: &Swallow) -> bool {
    matches!(s, Swallow::Unknown { .. })
}

#[test]
fn no_sign_needs_enough_tries_that_somebody_watched() {
    let of = |tries: &[Try]| trial(Some(&with(tries)), &rule());
    assert_eq!(of(&[saw(&[]), saw(&[])]), Swallow::NoSignSeen);
    assert_eq!(of(&[saw(&[]), NOT_WATCHED, saw(&[])]), Swallow::NoSignSeen);
    for few in [vec![], vec![saw(&[])], vec![saw(&[]), NOT_WATCHED]] {
        assert!(unknown(&of(&few)), "{few:?}");
    }
    assert!(unknown(&trial(None, &rule())));
}

#[test]
fn somebody_drowsy_or_a_trial_that_nobody_watched_is_unknown() {
    let good = with(&[saw(&[]), saw(&[])]);
    for bad in [
        Trial {
            fit_to_try: Some(false),
            ..good.clone()
        },
        Trial {
            fit_to_try: None,
            ..good.clone()
        },
        Trial {
            by: "n/a".into(),
            ..good.clone()
        },
    ] {
        assert!(unknown(&trial(Some(&bad), &rule())), "{bad:?}");
    }
    for bad in [
        Rule {
            source: "?".into(),
            ..rule()
        },
        Rule {
            least_tries: 0,
            ..rule()
        },
    ] {
        assert!(unknown(&trial(Some(&good), &bad)), "{bad:?}");
    }
}

#[test]
fn a_sign_is_told_whatever_is_wrong_with_the_trial() {
    let poor = Trial {
        by: String::new(),
        fit_to_try: None,
        tries: vec![saw(&["cough"]), saw(&["wet voice", "cough"])],
    };
    let expected = Swallow::Trouble {
        signs: vec!["cough".into(), "wet voice".into()],
    };
    assert_eq!(
        trial(
            Some(&poor),
            &Rule {
                source: String::new(),
                least_tries: 0
            }
        ),
        expected
    );
}

#[test]
fn it_round_trips_through_json() {
    let answer = trial(None, &rule());
    let json = serde_json::to_string(&answer).unwrap();
    assert_eq!(serde_json::from_str::<Swallow>(&json).unwrap(), answer);
}
