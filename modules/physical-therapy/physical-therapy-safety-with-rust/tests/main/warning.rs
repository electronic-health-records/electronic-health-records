use physical_therapy_safety::warning::{Answer, Rule, Warning, warning};

// Invented: two signs, and a "no" that lasts 100 seconds.
fn rule() -> Rule {
    Rule {
        source: "test".into(),
        signs: vec!["alpha".into(), "beta".into()],
        no_lasts_seconds: 100,
    }
}

fn said(sign: &str, has: Option<bool>, at_unix: i64) -> Answer {
    Answer {
        sign: sign.into(),
        has,
        at_unix,
    }
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_string()).collect()
}

fn unknown(list: &[&str]) -> Warning {
    Warning::Unknown {
        not_known: names(list),
    }
}

#[test]
fn none_is_said_only_when_every_sign_was_asked_about_lately() {
    let both = [
        said(" Alpha", Some(false), 900),
        said("beta", Some(false), 1000),
    ];
    assert_eq!(warning(&both, &rule(), 1000), Warning::NoneFound);
    // One moment later the first is too old.
    assert_eq!(warning(&both, &rule(), 1001), unknown(&["alpha"]));
    assert_eq!(warning(&both[..1], &rule(), 1000), unknown(&["beta"]));
    assert_eq!(warning(&[], &rule(), 1000), unknown(&["alpha", "beta"]));
}

#[test]
fn somebody_who_could_not_say_did_not_say_no() {
    let list = [said("alpha", None, 1000), said("beta", Some(false), 1000)];
    assert_eq!(warning(&list, &rule(), 1000), unknown(&["alpha"]));
}

#[test]
fn a_yes_stops_treatment_until_a_later_no() {
    let stop = |not_known: &[&str]| Warning::Stop {
        signs: names(&["alpha"]),
        not_known: names(not_known),
    };
    // However old it is, and whatever else is not known.
    assert_eq!(
        warning(&[said("alpha", Some(true), 1)], &rule(), 1000),
        stop(&["beta"])
    );
    let beta = said("beta", Some(false), 1000);
    let same = [
        said("alpha", Some(false), 950),
        said("alpha", Some(true), 950),
        beta.clone(),
    ];
    assert_eq!(warning(&same, &rule(), 1000), stop(&[]));
    let later = [
        said("alpha", Some(true), 950),
        said("alpha", Some(false), 951),
        beta,
    ];
    assert_eq!(warning(&later, &rule(), 1000), Warning::NoneFound);
}

#[test]
fn an_answer_from_the_future_is_no_answer() {
    let list = [
        said("alpha", Some(false), 1001),
        said("beta", Some(false), 1000),
    ];
    assert_eq!(warning(&list, &rule(), 1000), unknown(&["alpha"]));
}

#[test]
fn a_rule_that_makes_no_sense_is_unknown() {
    let list = [
        said("alpha", Some(false), 1000),
        said("beta", Some(false), 1000),
    ];
    let good = rule();
    for bad in [
        Rule {
            source: "TBC".into(),
            ..good.clone()
        },
        Rule {
            signs: vec![],
            ..good.clone()
        },
        Rule {
            signs: names(&["alpha", "n/a"]),
            ..good.clone()
        },
        Rule {
            no_lasts_seconds: 0,
            ..good
        },
    ] {
        assert_eq!(warning(&list, &bad, 1000), unknown(&[]), "{bad:?}");
    }
}

#[test]
fn it_round_trips_through_json() {
    let answer = warning(&[said("alpha", Some(true), 1000)], &rule(), 1000);
    let json = serde_json::to_string(&answer).unwrap();
    assert_eq!(serde_json::from_str::<Warning>(&json).unwrap(), answer);
}

#[test]
fn a_no_is_not_current_once_somebody_could_not_say_at_or_after_it() {
    let beta = said("beta", Some(false), 1000);
    for at in [950, 990] {
        let list = [
            said("alpha", Some(false), 950),
            said("alpha", None, at),
            beta.clone(),
        ];
        assert_eq!(warning(&list, &rule(), 1000), unknown(&["alpha"]), "{at}");
    }
    let answered_since = [
        said("alpha", None, 940),
        said("alpha", Some(false), 950),
        beta,
    ];
    assert_eq!(warning(&answered_since, &rule(), 1000), Warning::NoneFound);
}

/// PHT-2: a "yes" stops treatment. One written by a device whose clock runs ahead is still a "yes".
#[test]
fn a_yes_stamped_after_now_still_stops_treatment() {
    let list = [
        said("alpha", Some(false), 900),
        said("alpha", Some(true), 1001),
        said("beta", Some(false), 1000),
    ];
    assert_eq!(
        warning(&list, &rule(), 1000),
        Warning::Stop {
            signs: names(&["alpha"]),
            not_known: names(&[]),
        }
    );
}
