use pharmacy_safety::allergy::{AllergyCheck, AllergyStatus, CrossReaction, check};

fn cross() -> Vec<CrossReaction> {
    vec![CrossReaction {
        allergen: "alpha".into(),
        substance: "beta".into(),
        source: "test".into(),
    }]
}

#[test]
fn not_asked_is_unknown_and_never_clear() {
    assert!(matches!(
        check(&AllergyStatus::NotAsked, "alpha", &cross()),
        AllergyCheck::Unknown { .. }
    ));
}

#[test]
fn asked_and_none_known_is_clear() {
    assert_eq!(
        check(&AllergyStatus::NoKnownAllergies, "alpha", &cross()),
        AllergyCheck::Clear
    );
}

#[test]
fn a_direct_match_ignores_case_and_spaces() {
    let s = AllergyStatus::Known(vec!["  Alpha ".into()]);
    assert_eq!(
        check(&s, "ALPHA", &[]),
        AllergyCheck::Conflict {
            substance: "ALPHA".into(),
            allergen: "Alpha".into()
        }
    );
}

#[test]
fn a_cross_reaction_is_a_conflict_in_the_supplied_direction_only() {
    let s = AllergyStatus::Known(vec!["alpha".into()]);
    assert!(matches!(
        check(&s, "beta", &cross()),
        AllergyCheck::Conflict { .. }
    ));
    let reverse = AllergyStatus::Known(vec!["beta".into()]);
    assert_eq!(check(&reverse, "alpha", &cross()), AllergyCheck::Clear);
}

#[test]
fn a_list_that_names_none_is_unknown() {
    for list in [vec![], vec!["".to_string()], vec!["  ".to_string()]] {
        assert!(matches!(
            check(&AllergyStatus::Known(list), "alpha", &[]),
            AllergyCheck::Unknown { .. }
        ));
    }
}

#[test]
fn no_match_is_clear() {
    let s = AllergyStatus::Known(vec!["gamma".into()]);
    assert_eq!(check(&s, "alpha", &cross()), AllergyCheck::Clear);
}

#[test]
fn a_blank_beside_a_named_allergy_is_unknown_and_hides_no_conflict() {
    for list in [["gamma", " "], ["", "gamma"]] {
        let s = AllergyStatus::Known(list.map(String::from).to_vec());
        assert!(matches!(
            check(&s, "alpha", &cross()),
            AllergyCheck::Unknown { .. }
        ));
        assert!(matches!(
            check(&s, "gamma", &cross()),
            AllergyCheck::Conflict { .. }
        ));
    }
}

#[test]
fn a_medicine_with_no_name_is_unknown_never_clear() {
    for status in [
        AllergyStatus::NoKnownAllergies,
        AllergyStatus::Known(vec!["gamma".into()]),
    ] {
        assert!(matches!(
            check(&status, "  ", &cross()),
            AllergyCheck::Unknown { .. }
        ));
    }
}

#[test]
fn a_cross_reaction_of_another_allergen_or_to_another_medicine_is_no_conflict() {
    // The table says alpha and beta. Half of the pair is not the pair.
    let gamma = AllergyStatus::Known(vec!["gamma".into()]);
    assert_eq!(check(&gamma, "beta", &cross()), AllergyCheck::Clear);
    let alpha = AllergyStatus::Known(vec!["alpha".into()]);
    assert_eq!(check(&alpha, "gamma", &cross()), AllergyCheck::Clear);
}

#[test]
fn a_word_for_no_name_is_a_blank_and_never_clear() {
    for word in ["unknown", "N/A", "Not known", "?", "TBC"] {
        for list in [vec![word], vec!["gamma", word]] {
            let s = AllergyStatus::Known(list.iter().map(ToString::to_string).collect());
            let found = check(&s, "alpha", &cross());
            assert!(matches!(found, AllergyCheck::Unknown { .. }), "{word}");
        }
        let found = check(&AllergyStatus::NoKnownAllergies, word, &[]);
        assert!(matches!(found, AllergyCheck::Unknown { .. }), "{word}");
    }
    let s = AllergyStatus::Known(vec!["unknown".into(), "alpha".into()]);
    let found = check(&s, "alpha", &[]);
    assert!(matches!(found, AllergyCheck::Conflict { .. }));
}
