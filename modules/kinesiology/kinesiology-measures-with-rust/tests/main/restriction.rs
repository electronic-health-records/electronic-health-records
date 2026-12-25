use kinesiology_measures::restriction::{Lifted, May, Recorded, Restriction, may, to_review};

fn restriction(id: &str, movement: &str) -> Restriction {
    Restriction {
        id: id.into(),
        movement: movement.into(),
        from_unix: 100,
        review_by_unix: Some(200),
        lifted: None,
    }
}

fn lifted(at_unix: i64, by: &str) -> Restriction {
    Restriction {
        lifted: Some(Lifted {
            at_unix,
            by: by.into(),
        }),
        ..restriction("r1", "bend hip")
    }
}

fn moves(list: &[&str]) -> Vec<String> {
    list.iter().map(ToString::to_string).collect()
}

fn of(movements: &[&str], list: &[Restriction]) -> May {
    may(&moves(movements), &Recorded::These(list.to_vec()), 300)
}

fn no(ids: &[&str]) -> May {
    May::No {
        restrictions: moves(ids),
    }
}

fn unknown(m: &May) -> bool {
    matches!(m, May::Unknown { .. })
}

#[test]
fn a_restriction_against_a_movement_is_told() {
    let list = [
        restriction("r1", " Bend Hip "),
        restriction("r2", "lift arm"),
        restriction("r3", "turn hip"),
    ];
    assert_eq!(
        of(&["walk", "bend hip", "turn hip"], &list),
        no(&["r1", "r3"])
    );
    assert_eq!(of(&["walk"], &list), May::NothingAgainst);
}

#[test]
fn a_review_date_that_passed_lifts_nothing() {
    assert_eq!(
        of(&["bend hip"], &[restriction("r1", "bend hip")]),
        no(&["r1"])
    );
}

#[test]
fn a_restriction_holds_until_a_named_person_lifts_it() {
    for gone in [lifted(100, "ann"), lifted(300, "ann")] {
        assert_eq!(of(&["bend hip"], &[gone]), May::NothingAgainst);
    }
    for still in [
        lifted(99, "ann"),
        lifted(301, "ann"),
        lifted(200, "unknown"),
    ] {
        assert_eq!(of(&["bend hip"], &[still]), no(&["r1"]));
    }
}

#[test]
fn what_nobody_recorded_is_unknown() {
    let walk = moves(&["walk"]);
    let none_by = |by: &str| Recorded::NoneNeeded { by: by.into() };
    assert!(unknown(&may(&walk, &Recorded::NotRecorded, 300)));
    assert!(unknown(&may(&walk, &none_by("N/A"), 300)));
    assert_eq!(may(&walk, &none_by("ann"), 300), May::NothingAgainst);
    assert!(unknown(&may(&[], &none_by("ann"), 300)));
    assert!(unknown(&of(&["walk"], &[])));
    let known = restriction("r1", "bend hip");
    assert!(unknown(&of(
        &["walk", "unknown"],
        std::slice::from_ref(&known)
    )));
    assert!(unknown(&of(&["walk"], &[restriction("r2", "?")])));
    // One that is known is told, whatever else is missing.
    let list = [known, restriction("r2", "?")];
    assert_eq!(of(&["bend hip", ""], &list), no(&["r1"]));
}

#[test]
fn a_restriction_nobody_looked_at_again_is_listed() {
    let list = [
        restriction("passed", "a"),
        Restriction {
            review_by_unix: None,
            ..restriction("no-plan", "a")
        },
        Restriction {
            review_by_unix: Some(300),
            ..restriction("in-time", "a")
        },
        lifted(200, "ann"),
    ];
    let ids: Vec<&str> = to_review(&list, 300)
        .iter()
        .map(|r| r.id.as_str())
        .collect();
    assert_eq!(ids, ["passed", "no-plan"]);
}
