use nutrition_safety::intake::{Intake, Met, compare};

fn unknown(i: &Intake) -> bool {
    matches!(i.met, Met::Unknown { .. })
}

#[test]
fn a_meal_nobody_recorded_is_not_nothing_eaten() {
    let i = compare(&[Some(40), None], Some(100));
    assert!(unknown(&i));
    assert_eq!((i.at_least, i.unrecorded), (Some(40), 1));
}

#[test]
fn a_target_is_missed_only_when_every_meal_is_recorded() {
    let i = compare(&[Some(40), Some(59)], Some(100));
    assert_eq!(i.met, Met::No { short_by: 1 });
    // Nothing eaten, and recorded as such, is an answer.
    assert_eq!(
        compare(&[Some(0)], Some(100)).met,
        Met::No { short_by: 100 }
    );
}

#[test]
fn a_target_reached_is_met_at_the_edge_and_with_meals_unrecorded() {
    assert_eq!(compare(&[Some(40), Some(60)], Some(100)).met, Met::Yes);
    let i = compare(&[Some(101), None], Some(100));
    assert_eq!((i.met, i.unrecorded), (Met::Yes, 1));
}

#[test]
fn no_target_or_no_meals_expected_is_unknown_never_met() {
    assert!(unknown(&compare(&[Some(40)], None)));
    assert!(unknown(&compare(&[Some(40)], Some(0))));
    assert!(unknown(&compare(&[], Some(100))));
}

#[test]
fn amounts_too_large_to_add_are_unknown() {
    let i = compare(&[Some(u32::MAX), Some(1)], Some(100));
    assert!(unknown(&i));
    assert_eq!(i.at_least, None);
}
