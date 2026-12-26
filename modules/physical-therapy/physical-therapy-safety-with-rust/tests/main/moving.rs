use physical_therapy_safety::moving::{Assessed, Moving, Since, moving};

// Invented: two people and a "frame", found at 1000, which lasts 100 seconds.
fn need() -> Assessed {
    Assessed {
        by: "A".into(),
        at_unix: 1000,
        people: 2,
        equipment: vec!["Frame".into()],
    }
}

fn here(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_string()).collect()
}

fn with(since: Since, now: i64) -> Moving {
    moving(Some(&need()), 100, since, 2, &here(&["frame "]), now)
}

fn unknown(m: &Moving) -> bool {
    matches!(m, Moving::Unknown { .. })
}

#[test]
fn enough_needs_the_people_and_the_equipment() {
    let of = |people, equipment: &[&str]| {
        moving(
            Some(&need()),
            100,
            Since::Nothing,
            people,
            &here(equipment),
            1000,
        )
    };
    assert_eq!(of(2, &["frame"]), Moving::Enough);
    assert_eq!(of(3, &["belt", "FRAME"]), Moving::Enough);
    let short = |people_short, missing: &[&str]| Moving::NotEnough {
        people_short,
        equipment_missing: here(missing),
    };
    assert_eq!(of(1, &["frame"]), short(Some(1), &[]));
    assert_eq!(of(2, &["belt"]), short(None, &["Frame"]));
    assert_eq!(of(0, &[]), short(Some(2), &["Frame"]));
}

#[test]
fn what_happened_since_makes_the_old_answer_unknown() {
    assert_eq!(with(Since::Last(999), 1050), Moving::Enough);
    for since in [Since::Last(1000), Since::Last(1020), Since::NotAsked] {
        assert!(unknown(&with(since, 1050)), "{since:?}");
    }
}

#[test]
fn an_old_or_missing_assessment_is_unknown() {
    assert_eq!(with(Since::Nothing, 1100), Moving::Enough);
    for now in [1101, 999, i64::MIN] {
        assert!(unknown(&with(Since::Nothing, now)), "{now}");
    }
    assert!(unknown(&moving(
        None,
        100,
        Since::Nothing,
        9,
        &here(&["frame"]),
        1000
    )));
    let nobody = Assessed {
        by: "unknown".into(),
        ..need()
    };
    let no_name = Assessed {
        equipment: vec!["?".into()],
        ..need()
    };
    for bad in [nobody, no_name] {
        assert!(unknown(&moving(
            Some(&bad),
            100,
            Since::Nothing,
            9,
            &here(&["frame", "?"]),
            1000
        )));
    }
}
