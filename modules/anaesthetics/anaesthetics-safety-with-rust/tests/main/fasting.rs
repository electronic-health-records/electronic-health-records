use anaesthetics_safety::fasting::{Answer, Fasting, Kind, Rule, check};

fn kind(name: &str, least_seconds: i64) -> Kind {
    Kind {
        name: name.into(),
        least_seconds,
    }
}

// Invented: 100 seconds without alpha and 50 without beta.
fn rule() -> Rule {
    Rule {
        source: "test".into(),
        kinds: vec![kind("alpha", 100), kind("beta", 50)],
    }
}

fn of(answers: &[(&str, Option<i64>)]) -> Fasting {
    let answers: Vec<Answer> = answers
        .iter()
        .map(|(kind, none_since_unix)| Answer {
            kind: (*kind).into(),
            none_since_unix: *none_since_unix,
        })
        .collect();
    check(&answers, &rule(), 1000)
}

fn soon(kinds: &[&str], until_unix: Option<i64>) -> Fasting {
    Fasting::TooSoon {
        kinds: kinds.iter().map(ToString::to_string).collect(),
        until_unix,
    }
}

fn unknown(kinds: &[&str]) -> Fasting {
    Fasting::Unknown {
        kinds: kinds.iter().map(ToString::to_string).collect(),
    }
}

#[test]
fn a_kind_that_is_too_recent_is_told() {
    let long_ago = ("beta", Some(100));
    assert_eq!(of(&[("alpha", Some(900)), long_ago]), Fasting::LongEnough);
    let one = soon(&["alpha"], Some(1001));
    assert_eq!(of(&[(" Alpha ", Some(901)), long_ago]), one);
    // The longest wait decides, whichever kind it is.
    let both = [("alpha", Some(910)), ("beta", Some(990))];
    assert_eq!(of(&both), soon(&["alpha", "beta"], Some(1040)));
    // The latest of two answers about one kind counts.
    let twice = [("alpha", Some(100)), ("alpha", Some(950)), long_ago];
    assert_eq!(of(&twice), soon(&["alpha"], Some(1050)));
}

#[test]
fn a_kind_that_nobody_asked_about_is_unknown() {
    assert_eq!(of(&[]), unknown(&["alpha", "beta"]));
    assert_eq!(of(&[("alpha", Some(100))]), unknown(&["beta"]));
    let no_time = [("alpha", Some(100)), ("beta", None)];
    assert_eq!(of(&no_time), unknown(&["beta"]));
    let later = [("alpha", Some(100)), ("beta", Some(1001))];
    assert_eq!(of(&later), unknown(&["beta"]));
    let one_of_two = [("alpha", Some(100)), ("beta", None), ("beta", Some(100))];
    assert_eq!(of(&one_of_two), unknown(&["beta"]));
    // One that is too recent is told, with no end to the wait.
    let known = [("alpha", Some(950))];
    assert_eq!(of(&known), soon(&["alpha"], None));
}

#[test]
fn a_kind_that_the_rule_does_not_name_is_unknown() {
    let fasted = [("alpha", Some(100)), ("beta", Some(100))];
    assert_eq!(of(&fasted), Fasting::LongEnough);
    let more = [fasted[0], fasted[1], ("gamma", Some(100))];
    assert_eq!(of(&more), unknown(&["gamma"]));
}

#[test]
fn a_rule_that_makes_no_sense_is_unknown() {
    let answers = [Answer {
        kind: "alpha".into(),
        none_since_unix: Some(100),
    }];
    let with = |source: &str, kinds: Vec<Kind>| {
        let source = source.into();
        check(&answers, &Rule { source, kinds }, 1000)
    };
    assert_eq!(with("test", vec![kind("alpha", 100)]), Fasting::LongEnough);
    assert_eq!(with("unknown", vec![kind("alpha", 100)]), unknown(&[]));
    assert_eq!(with("test", vec![]), unknown(&[]));
    assert_eq!(with("test", vec![kind("alpha", 0)]), unknown(&[]));
    let nameless = vec![kind("alpha", 100), kind("N/A", 100)];
    assert_eq!(with("test", nameless), unknown(&[]));
    let endless = vec![kind("alpha", i64::MAX)];
    assert_eq!(with("test", endless), soon(&["alpha"], None));
}
