use haematology_safety::group::Group;
use haematology_safety::unit::{Against, Patient, Unit, against};
use std::collections::{BTreeMap, BTreeSet};

fn unit() -> Unit {
    Unit {
        number: "u1".into(),
        group: "Y".into(),
        use_until_unix: 1000,
        reserved_for: Some("p1".into()),
        properties: ["washed".to_string()].into(),
    }
}

fn patient() -> Patient {
    Patient {
        id: "p1".into(),
        wristband: Some(" p1 ".into()),
        group: Group::Confirmed { group: "X".into() },
        needs: Some(BTreeSet::new()),
    }
}

// Invented groups: X may have X or Y.
fn table() -> BTreeMap<String, BTreeSet<String>> {
    [(
        "X".to_string(),
        BTreeSet::from(["X".to_string(), "Y".to_string()]),
    )]
    .into()
}

fn of(u: &Unit, p: &Patient) -> Vec<Against> {
    against(u, p, &table(), 999)
}

#[test]
fn a_unit_with_every_check_right_has_nothing_against_it() {
    assert!(of(&unit(), &patient()).is_empty());
    let needs = Patient {
        needs: Some(["washed".to_string()].into()),
        ..patient()
    };
    assert!(of(&unit(), &needs).is_empty());
}

#[test]
fn a_check_nobody_made_is_against_it() {
    for wristband in [None, Some(" ".to_string())] {
        assert_eq!(
            of(
                &unit(),
                &Patient {
                    wristband,
                    ..patient()
                }
            ),
            [Against::WristbandNotRead]
        );
    }
    for reserved_for in [None, Some(String::new())] {
        assert_eq!(
            of(
                &Unit {
                    reserved_for,
                    ..unit()
                },
                &patient()
            ),
            [Against::NotReserved]
        );
    }
    for group in [
        Group::NotConfirmed { group: "X".into() },
        Group::Conflict,
        Group::Unknown { reason: "r".into() },
    ] {
        assert_eq!(
            of(&unit(), &Patient { group, ..patient() }),
            [Against::GroupNotConfirmed]
        );
    }
}

#[test]
fn needs_nobody_established_are_against_it() {
    assert_eq!(
        of(
            &unit(),
            &Patient {
                needs: None,
                ..patient()
            }
        ),
        [Against::NeedsNotKnown]
    );
    let needs = Some(BTreeSet::from([
        "treated".to_string(),
        "washed".to_string(),
    ]));
    assert_eq!(
        of(&unit(), &Patient { needs, ..patient() }),
        [Against::Lacks {
            property: "treated".into()
        }]
    );
}

#[test]
fn each_thing_that_is_wrong_is_told() {
    let bad_unit = Unit {
        number: " ".into(),
        group: "Z".into(),
        use_until_unix: 999,
        reserved_for: Some("p2".into()),
        properties: BTreeSet::new(),
    };
    let bad_patient = Patient {
        wristband: Some("p2".into()),
        needs: None,
        ..patient()
    };
    assert_eq!(
        of(&bad_unit, &bad_patient),
        [
            Against::WristbandDiffers,
            Against::GroupNotAllowed,
            Against::NoNumber,
            Against::ReservedForAnother,
            Against::OutOfDate,
            Against::NeedsNotKnown,
        ]
    );
}

#[test]
fn a_group_that_is_not_in_the_table_is_not_allowed() {
    let p = Patient {
        group: Group::Confirmed { group: "Q".into() },
        ..patient()
    };
    assert_eq!(of(&unit(), &p), [Against::GroupNotAllowed]);
}

#[test]
fn the_edge_of_the_date() {
    assert!(against(&unit(), &patient(), &table(), 999).is_empty());
    assert_eq!(
        against(&unit(), &patient(), &table(), 1000),
        [Against::OutOfDate]
    );
}

#[test]
fn a_word_for_nobody_is_no_match_with_the_same_word() {
    for word in ["unknown", "N/A", "Not known", "?"] {
        let nobody = Patient {
            id: word.into(),
            wristband: Some(word.into()),
            ..patient()
        };
        let for_nobody = Unit {
            number: word.into(),
            reserved_for: Some(word.into()),
            ..unit()
        };
        assert_eq!(
            of(&for_nobody, &nobody),
            [
                Against::WristbandNotRead,
                Against::NoNumber,
                Against::NotReserved
            ],
            "{word}"
        );
    }
}
