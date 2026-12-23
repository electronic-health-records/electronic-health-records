use intensive_care_unit_scores::cam_icu::{CamIcu, CamIcuInput, screen};

fn input(rass: i8, f1: Option<bool>, f2: Option<bool>, f4: Option<bool>) -> CamIcuInput {
    CamIcuInput {
        rass: Some(rass),
        acute_change_or_fluctuation: f1,
        inattention: f2,
        disorganised_thinking: f4,
    }
}

#[test]
fn features_1_and_2_with_an_altered_level_of_consciousness_are_positive() {
    assert_eq!(
        screen(&input(-1, Some(true), Some(true), Some(false))),
        CamIcu::Positive
    );
    assert_eq!(
        screen(&input(2, Some(true), Some(true), None)),
        CamIcu::Positive,
        "feature 3 alone is enough"
    );
}

#[test]
fn features_1_and_2_with_disorganised_thinking_at_rass_0_are_positive() {
    assert_eq!(
        screen(&input(0, Some(true), Some(true), Some(true))),
        CamIcu::Positive
    );
}

#[test]
fn rass_0_with_no_disorganised_thinking_is_negative() {
    assert_eq!(
        screen(&input(0, Some(true), Some(true), Some(false))),
        CamIcu::Negative
    );
}

#[test]
fn a_known_absent_feature_1_or_2_is_negative_whatever_is_missing() {
    assert_eq!(screen(&input(0, Some(false), None, None)), CamIcu::Negative);
    assert_eq!(screen(&input(0, None, Some(false), None)), CamIcu::Negative);
    assert_eq!(
        screen(&input(3, Some(false), Some(true), Some(true))),
        CamIcu::Negative
    );
}

#[test]
fn a_patient_who_cannot_be_roused_is_unassessable_and_never_negative() {
    for rass in [-4, -5] {
        assert_eq!(
            screen(&input(rass, Some(false), Some(false), Some(false))),
            CamIcu::Unassessable
        );
        assert_eq!(screen(&input(rass, None, None, None)), CamIcu::Unassessable);
    }
    assert_ne!(
        screen(&input(-3, Some(true), Some(true), None)),
        CamIcu::Unassessable,
        "RASS -3 can be assessed"
    );
}

#[test]
fn a_missing_answer_is_incomplete_and_names_what_is_missing() {
    match screen(&input(0, Some(true), None, None)) {
        CamIcu::Incomplete { missing } => {
            assert!(missing.iter().any(|m| m.contains("feature 2")));
            assert!(missing.iter().any(|m| m.contains("feature 4")));
        }
        other => panic!("expected incomplete, got {other:?}"),
    }
    match screen(&input(0, Some(true), Some(true), None)) {
        CamIcu::Incomplete { missing } => assert_eq!(
            missing,
            vec!["feature 4 (disorganised thinking)".to_string()]
        ),
        other => panic!("expected incomplete, got {other:?}"),
    }
}

#[test]
fn feature_4_is_not_asked_for_when_the_level_of_consciousness_is_already_altered() {
    match screen(&input(1, Some(true), None, None)) {
        CamIcu::Incomplete { missing } => assert!(!missing.iter().any(|m| m.contains("feature 4"))),
        other => panic!("expected incomplete, got {other:?}"),
    }
}

#[test]
fn no_rass_is_incomplete_and_an_impossible_rass_is_invalid() {
    assert!(matches!(
        screen(&CamIcuInput::default()),
        CamIcu::Incomplete { .. }
    ));
    assert_eq!(
        screen(&input(5, Some(true), Some(true), Some(true))),
        CamIcu::Invalid
    );
    assert_eq!(
        screen(&input(-6, Some(true), Some(true), Some(true))),
        CamIcu::Invalid
    );
}

#[test]
fn every_rass_value_gives_an_answer() {
    for rass in -5..=4 {
        let _ = screen(&input(rass, Some(true), Some(true), Some(true)));
    }
}

#[test]
fn every_feature_not_assessed_is_named() {
    // Feature 4 matters only at RASS 0, where feature 3 is absent.
    for (rass, wanted) in [
        (0, vec!["feature 1", "feature 2", "feature 4"]),
        (-1, vec!["feature 1", "feature 2"]),
    ] {
        let CamIcu::Incomplete { missing } = screen(&input(rass, None, None, None)) else {
            panic!("nothing was assessed, so there is no answer");
        };
        assert_eq!(missing.len(), wanted.len(), "{missing:?}");
        for (said, feature) in missing.iter().zip(wanted) {
            assert!(said.starts_with(feature), "{said}");
        }
    }
}
