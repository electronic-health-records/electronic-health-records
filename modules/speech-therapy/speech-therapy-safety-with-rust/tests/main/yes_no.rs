use speech_therapy_safety::yes_no::{Asked, Reliable, Rule, reliable};

// Invented: two of each kind, and the check lasts 100 seconds.
fn rule() -> Rule {
    Rule {
        source: "test".into(),
        least_of_each: 2,
        lasts_seconds: 100,
    }
}

fn q(right: bool, answered: Option<bool>) -> Asked {
    Asked { right, answered }
}

fn good() -> Vec<Asked> {
    [true, false, true, false]
        .iter()
        .map(|r| q(*r, Some(*r)))
        .collect()
}

fn of(asked: &[Asked]) -> Reliable {
    reliable(asked, 1000, &rule(), 1000)
}

#[test]
fn every_answer_has_to_be_right_and_there_have_to_be_enough_of_each() {
    assert_eq!(of(&good()), Reliable::Yes);
    assert_eq!(of(&good()[..3]), Reliable::Unknown);
    assert_eq!(of(&good()[1..]), Reliable::Unknown);
    assert_eq!(of(&[]), Reliable::Unknown);
}

#[test]
fn somebody_who_says_yes_to_everything_is_not_relied_on() {
    let only_yes = [q(true, Some(true)); 4];
    assert_eq!(of(&only_yes), Reliable::Unknown);
    let everything = [
        q(true, Some(true)),
        q(true, Some(true)),
        q(false, Some(true)),
        q(false, Some(true)),
    ];
    assert_eq!(of(&everything), Reliable::No);
    let mut one_wrong = good();
    one_wrong.push(q(true, Some(false)));
    assert_eq!(of(&one_wrong), Reliable::No);
}

#[test]
fn no_answer_is_not_a_right_answer() {
    let mut list = good();
    list.push(q(false, None));
    assert_eq!(of(&list), Reliable::Unknown);
}

#[test]
fn the_check_does_not_last() {
    let at = |now| reliable(&good(), 1000, &rule(), now);
    assert_eq!(at(1100), Reliable::Yes);
    for now in [1101, 999, i64::MIN] {
        assert_eq!(at(now), Reliable::Unknown, "{now}");
    }
    for bad in [
        Rule {
            source: "nil".into(),
            ..rule()
        },
        Rule {
            least_of_each: 0,
            ..rule()
        },
        Rule {
            lasts_seconds: 0,
            ..rule()
        },
    ] {
        assert_eq!(
            reliable(&good(), 1000, &bad, 1000),
            Reliable::Unknown,
            "{bad:?}"
        );
    }
}
