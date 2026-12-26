use occupational_therapy_safety::equipment::{Home, Item, Needs, Place, home};

fn there(shown: Option<bool>) -> Place {
    Place::There {
        by: "A".into(),
        shown,
    }
}

fn of(items: &[(&str, Place)]) -> Home {
    home(&Needs::These(
        items
            .iter()
            .map(|(name, place)| Item {
                name: (*name).into(),
                place: place.clone(),
            })
            .collect(),
    ))
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_string()).collect()
}

fn unknown(list: &[&str]) -> Home {
    Home::Unknown {
        not_known: names(list),
    }
}

#[test]
fn ready_needs_everything_there_and_shown() {
    assert_eq!(
        of(&[("bed", there(Some(true))), ("rail", there(Some(true)))]),
        Home::Ready
    );
    let mixed = of(&[
        ("bed", Place::NotThere),
        ("rail", there(Some(false))),
        ("seat", Place::NotChecked),
        ("ramp", there(Some(true))),
    ]);
    let expected = Home::NotReady {
        not_there: names(&["bed"]),
        not_shown: names(&["rail"]),
        not_known: names(&["seat"]),
    };
    assert_eq!(mixed, expected);
}

#[test]
fn each_thing_that_is_wanting_is_enough() {
    let not_ready = |not_there: &[&str], not_shown: &[&str]| Home::NotReady {
        not_there: names(not_there),
        not_shown: names(not_shown),
        not_known: vec![],
    };
    assert_eq!(of(&[("bed", Place::NotThere)]), not_ready(&["bed"], &[]));
    assert_eq!(of(&[("bed", there(Some(false)))]), not_ready(&[], &["bed"]));
}

#[test]
fn what_nobody_looked_at_is_not_ready() {
    assert_eq!(of(&[("bed", Place::NotChecked)]), unknown(&["bed"]));
    assert_eq!(of(&[("bed", there(None))]), unknown(&["bed"]));
    let nobody = Place::There {
        by: "unknown".into(),
        shown: Some(true),
    };
    assert_eq!(of(&[("bed", nobody)]), unknown(&["bed"]));
    assert_eq!(of(&[("?", there(Some(true)))]), unknown(&["?"]));
}

#[test]
fn nothing_needed_is_said_only_by_somebody() {
    assert_eq!(home(&Needs::Nothing { by: "A".into() }), Home::Ready);
    for needs in [
        Needs::NotAsked,
        Needs::Nothing { by: "-".into() },
        Needs::These(vec![]),
    ] {
        assert_eq!(home(&needs), unknown(&[]), "{needs:?}");
    }
}

#[test]
fn it_round_trips_through_json() {
    let answer = of(&[("bed", Place::NotThere), ("seat", Place::NotChecked)]);
    let json = serde_json::to_string(&answer).unwrap();
    assert_eq!(serde_json::from_str::<Home>(&json).unwrap(), answer);
}
