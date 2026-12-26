use occupational_therapy_safety::splint::{Look, Rule, Splint, Worn, splint};

// Invented: at most 100 seconds, with a look every 40.
fn rule() -> Rule {
    Rule {
        source: "test".into(),
        longest_seconds: 100,
        look_every_seconds: 40,
    }
}

fn of(looks: &[(i64, Option<bool>)], now: i64) -> Splint {
    let looks = looks
        .iter()
        .map(|(at_unix, mark)| Look {
            at_unix: *at_unix,
            mark: *mark,
        })
        .collect();
    splint(
        &Worn::On {
            since_unix: 1000,
            looks,
        },
        &rule(),
        now,
    )
}

fn until(until_unix: i64) -> Splint {
    Splint::MayStay { until_unix }
}

#[test]
fn the_skin_has_to_be_looked_at_in_time() {
    assert_eq!(of(&[], 1000), until(1040));
    assert_eq!(of(&[], 1039), until(1040));
    assert_eq!(of(&[], 1040), Splint::LookNow);
    assert_eq!(of(&[(1030, Some(false))], 1069), until(1070));
    assert_eq!(of(&[(1030, Some(false))], 1070), Splint::LookNow);
    // A look that nobody wrote anything about is no look.
    assert_eq!(of(&[(1030, None)], 1040), Splint::LookNow);
}

#[test]
fn it_comes_off_when_its_time_is_up() {
    let looks = [(1035, Some(false)), (1070, Some(false))];
    assert_eq!(of(&looks, 1099), until(1100));
    assert_eq!(of(&looks, 1100), Splint::OffForTheTime);
    assert_eq!(of(&[], 1100), Splint::OffForTheTime);
}

#[test]
fn a_mark_takes_it_off_whatever_came_after() {
    let looks = [(1010, Some(true)), (1020, Some(false))];
    assert_eq!(of(&looks, 1020), Splint::OffForTheSkin);
    assert_eq!(of(&[(1000, Some(true))], 1000), Splint::OffForTheSkin);
    // One from before it was put on is about another time, and one from the future cannot be right.
    assert_eq!(
        of(&[(999, Some(true)), (1011, Some(true))], 1010),
        until(1040)
    );
    let none = Rule {
        source: String::new(),
        ..rule()
    };
    let marked = Worn::On {
        since_unix: 1000,
        looks: vec![Look {
            at_unix: 1001,
            mark: Some(true),
        }],
    };
    assert_eq!(splint(&marked, &none, 1010), Splint::OffForTheSkin);
}

#[test]
fn what_nobody_knows_is_not_may_stay() {
    assert_eq!(splint(&Worn::NotKnown, &rule(), 1000), Splint::Unknown);
    assert_eq!(splint(&Worn::Off, &rule(), 1000), Splint::NotOn);
    assert_eq!(of(&[], 999), Splint::Unknown);
    let on = Worn::On {
        since_unix: 1000,
        looks: vec![],
    };
    let good = rule();
    for bad in [
        Rule {
            source: "tbd".into(),
            ..good.clone()
        },
        Rule {
            longest_seconds: 0,
            ..good.clone()
        },
        Rule {
            look_every_seconds: 0,
            ..good.clone()
        },
        Rule {
            longest_seconds: i64::MAX,
            ..good.clone()
        },
        Rule {
            look_every_seconds: i64::MAX,
            ..good
        },
    ] {
        assert_eq!(splint(&on, &bad, 1000), Splint::Unknown, "{bad:?}");
    }
}
