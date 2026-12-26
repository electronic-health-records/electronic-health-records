use cognitive_behaviour_therapy_safety::risk::{Risk, Said, Session, risk};

fn of(sessions: &[(i64, Said)]) -> Risk {
    let list: Vec<Session> = sessions
        .iter()
        .map(|(at_unix, said)| Session {
            at_unix: *at_unix,
            said: said.clone(),
        })
        .collect();
    risk(&list, 100)
}

fn yes(by: Option<&str>) -> Said {
    Said::Yes {
        taken_on_by: by.map(Into::into),
    }
}

fn taken() -> Risk {
    Risk::TakenOn {
        by: "crisis team".into(),
    }
}

#[test]
fn a_yes_that_nobody_took_on_needs_somebody_now() {
    assert_eq!(of(&[(10, yes(None))]), Risk::ActNow);
    assert_eq!(of(&[(10, yes(Some("unknown")))]), Risk::ActNow);
    assert_eq!(of(&[(10, yes(Some("crisis team")))]), taken());
    // The newest yes counts: help for the one before is not help for this one.
    assert_eq!(
        of(&[(20, yes(None)), (10, yes(Some("crisis team")))]),
        Risk::ActNow
    );
    assert_eq!(
        of(&[(20, yes(Some("crisis team"))), (20, yes(None))]),
        Risk::ActNow
    );
}

#[test]
fn a_yes_stands_until_they_say_no() {
    for later in [Said::NotAsked, Said::NoAnswer] {
        assert_eq!(of(&[(10, yes(None)), (20, later.clone())]), Risk::ActNow);
        assert_eq!(of(&[(10, yes(Some("crisis team"))), (20, later)]), taken());
    }
    assert_eq!(of(&[(10, yes(None)), (20, Said::No)]), Risk::SaidNo);
    // At one moment, yes counts.
    assert_eq!(of(&[(10, Said::No), (10, yes(None))]), Risk::ActNow);
}

#[test]
fn a_session_where_nobody_asked_is_not_a_no() {
    assert_eq!(of(&[(10, Said::No)]), Risk::SaidNo);
    for last in [Said::NotAsked, Said::NoAnswer] {
        assert_eq!(of(&[(10, Said::No), (20, last.clone())]), Risk::Unknown);
        assert_eq!(of(&[(20, Said::No), (20, last.clone())]), Risk::Unknown);
        assert_eq!(of(&[(10, last)]), Risk::Unknown);
    }
    assert_eq!(of(&[]), Risk::Unknown);
}

#[test]
fn a_session_that_has_not_happened_says_nothing() {
    assert_eq!(of(&[(101, Said::No)]), Risk::Unknown);
    assert_eq!(of(&[(101, yes(None)), (100, Said::No)]), Risk::SaidNo);
}

#[test]
fn it_round_trips_through_json() {
    let answer = of(&[(10, yes(Some("crisis team")))]);
    let json = serde_json::to_string(&answer).unwrap();
    assert_eq!(serde_json::from_str::<Risk>(&json).unwrap(), answer);
}
