//! Twins, triplets and more (MB-1): what the marker says, and what it does to a pair.

use electronic_health_record_matcher::*;

const NUMBER: &str = "9434765919";

fn marked(kind: BirthKind, order: Option<u8>) -> Option<MultipleBirth> {
    Some(MultipleBirth { kind, order })
}

/// A baby with nothing but a placeholder name, as on the day of birth.
fn baby(given: &str, birth: Option<MultipleBirth>) -> Patient {
    Patient {
        names: vec![HumanName {
            family: Some("Okafor".into()),
            given: vec![given.into()],
            goes_by: None,
            no_middle_name: false,
        }],
        birth_date: Some("2026-12-25".into()),
        addresses: vec![Address {
            postal_code: Some("LS1 4AB".into()),
        }],
        multiple_birth: birth,
        ..Patient::default()
    }
}

fn numbered(mut p: Patient) -> Patient {
    p.identifiers.push(Identifier {
        system: NATIONAL_NUMBER_SYSTEM.into(),
        value: NUMBER.into(),
    });
    p
}

/// The result, which is the same whichever record comes first.
fn compare(a: &Patient, b: &Patient) -> MatchResult {
    let engine = MatchingEngine::default();
    let result = engine.compare(a, b);
    assert_eq!(result, engine.compare(b, a));
    result
}

fn differs(r: &MatchResult) -> bool {
    r.conflict_codes
        .contains(&ConflictCode::MultipleBirthDiffers)
}

#[test]
fn two_babies_of_one_birth_with_one_name_and_no_number_are_two_people() {
    let (first, second) = (
        baby("Baby", marked(BirthKind::Twin, Some(1))),
        baby("Baby", marked(BirthKind::Twin, Some(2))),
    );
    let r = compare(&first, &second);
    assert_eq!(r.decision, Decision::NonMatch);
    // The reason that decides comes first, and nothing says that a person may decide otherwise.
    assert_eq!(r.conflict_codes[0], ConflictCode::MultipleBirthDiffers);
    assert!(
        !r.conflict_codes.contains(&ConflictCode::NoSharedIdentifier),
        "{r:?}"
    );
    // With no marker the same two are for a person to decide, and that person can join them.
    let r = compare(&baby("Baby", None), &baby("Baby", None));
    assert_eq!(r.decision, Decision::Review);
    // Nor does it take the number of babies: an order on each is enough.
    let r = compare(
        &baby("Baby", marked(BirthKind::Multiple, Some(1))),
        &baby("Baby", marked(BirthKind::Triplet, Some(3))),
    );
    assert_eq!(r.decision, Decision::NonMatch);
}

#[test]
fn a_shared_verified_number_with_two_orders_is_for_a_person() {
    let r = compare(
        &numbered(baby("Ada", marked(BirthKind::Twin, Some(1)))),
        &numbered(baby("Ada", marked(BirthKind::Twin, Some(2)))),
    );
    assert_eq!(r.decision, Decision::Review);
    assert_eq!(r.conflict_codes, [ConflictCode::MultipleBirthDiffers]);
    // The same pair links by itself where the marker agrees, or where one record has none.
    for other in [marked(BirthKind::Twin, Some(1)), None] {
        let r = compare(
            &numbered(baby("Ada", marked(BirthKind::Twin, Some(1)))),
            &numbered(baby("Ada", other)),
        );
        assert_eq!(r.decision, Decision::AutoLink, "{other:?}");
        assert!(!differs(&r));
    }
}

#[test]
fn another_number_of_babies_stops_an_automatic_link_and_refuses_nothing() {
    for (a, b) in [
        (
            marked(BirthKind::Single, None),
            marked(BirthKind::Twin, Some(1)),
        ),
        (
            marked(BirthKind::Single, None),
            marked(BirthKind::Multiple, None),
        ),
        (
            marked(BirthKind::Twin, None),
            marked(BirthKind::Triplet, None),
        ),
        (
            marked(BirthKind::Twin, Some(1)),
            marked(BirthKind::Triplet, Some(1)),
        ),
    ] {
        let r = compare(&numbered(baby("Ada", a)), &numbered(baby("Ada", b)));
        assert_eq!(r.decision, Decision::Review, "{a:?} {b:?}");
        assert!(differs(&r));
        let r = compare(&baby("Ada", a), &baby("Ada", b));
        assert_eq!(r.decision, Decision::Review, "{a:?} {b:?}");
        assert!(differs(&r));
    }
    // A number that is not known disagrees with no number.
    let (a, b) = (
        marked(BirthKind::Multiple, Some(2)),
        marked(BirthKind::Twin, Some(2)),
    );
    assert!(!differs(&compare(&baby("Ada", a), &baby("Ada", b))));
}

#[test]
fn being_a_twin_is_no_evidence_that_two_records_are_one_person() {
    let plain = compare(&baby("Ada", None), &baby("Ida", None));
    for birth in [
        marked(BirthKind::Twin, None),
        marked(BirthKind::Twin, Some(1)),
        marked(BirthKind::Single, None),
    ] {
        let r = compare(&baby("Ada", birth), &baby("Ida", birth));
        assert_eq!(r, plain, "{birth:?}");
    }
    // Two people who are nothing alike stay a non-match, and the reason is still listed.
    let mut stranger = baby("Tomos", marked(BirthKind::Twin, Some(2)));
    stranger.names[0].family = Some("Pritchard".into());
    stranger.birth_date = Some("1951-02-03".into());
    let r = compare(&stranger, &baby("Ada", marked(BirthKind::Twin, Some(1))));
    assert_eq!(r.decision, Decision::NonMatch);
    assert!(differs(&r));
}

#[test]
fn an_order_that_cannot_be_true_is_no_order() {
    let possible = |kind, order| MultipleBirth { kind, order }.order_is_possible();
    assert!(possible(BirthKind::Twin, Some(1)) && possible(BirthKind::Twin, Some(2)));
    assert!(possible(BirthKind::Multiple, Some(12)) && possible(BirthKind::Single, None));
    for (kind, order) in [
        (BirthKind::Twin, 0),
        (BirthKind::Twin, 3),
        (BirthKind::Nonuplet, 10),
        (BirthKind::Multiple, 0),
        (BirthKind::Single, 1),
    ] {
        assert!(!possible(kind, Some(order)), "{kind:?} {order}");
        let r = compare(
            &baby("Ada", marked(kind, Some(order))),
            &baby("Ada", marked(kind, Some(1))),
        );
        assert_ne!(r.decision, Decision::NonMatch, "{kind:?} {order}");
    }
}

#[test]
fn a_kind_and_its_number_of_babies_agree() {
    for kind in BirthKind::ALL {
        if let Some(count) = kind.count() {
            assert_eq!(BirthKind::of(count.into()), Some(kind));
        }
    }
    assert_eq!(BirthKind::of(0), None);
    assert_eq!(BirthKind::of(10), Some(BirthKind::Multiple));
    assert_eq!(
        BirthKind::ALL
            .iter()
            .filter(|k| k.count().is_none())
            .count(),
        1
    );
}

#[test]
fn it_is_absent_from_the_json_until_somebody_records_it() {
    let json = serde_json::to_value(baby("Ada", None)).unwrap();
    assert!(json.get("multiple_birth").is_none());
    let json = serde_json::to_value(baby("Ada", marked(BirthKind::Triplet, Some(2)))).unwrap();
    assert_eq!(
        json["multiple_birth"],
        serde_json::json!({"kind": "triplet", "order": 2})
    );
    let twin: Patient = serde_json::from_str(r#"{"multiple_birth": {"kind": "twin"}}"#).unwrap();
    assert_eq!(twin.multiple_birth, marked(BirthKind::Twin, None));
    // A word that this does not know is refused, not read as something else.
    assert!(serde_json::from_str::<Patient>(r#"{"multiple_birth": {"kind": "twins"}}"#).is_err());
}
