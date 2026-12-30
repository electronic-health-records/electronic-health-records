//! Behaviour that a mutation run found no other test noticing (CQ-30, docs/maintainability/mutation-testing.md).

use electronic_health_record_matcher::normalize::parse_date;
use electronic_health_record_matcher::*;

fn person(given: &str, family: &str) -> Patient {
    Patient {
        names: vec![HumanName {
            family: Some(family.into()),
            given: vec![given.into()],
            goes_by: None,
            no_middle_name: false,
        }],
        birth_date: Some("1980-03-14".into()),
        sex: Some(AdministrativeSex::Male),
        addresses: vec![Address {
            postal_code: Some("CF10 1AA".into()),
        }],
        telecom: vec![Telecom {
            system: "phone".into(),
            value: "029 2000 0000".into(),
        }],
        ..Default::default()
    }
}

fn similarity(result: &MatchResult, field: &str) -> Option<f64> {
    result
        .fields
        .iter()
        .find(|f| f.field == field)
        .expect("a compared field")
        .similarity
}

/// Two records that each say `J` agree on an initial, which is less than agreeing on a name.
#[test]
fn the_same_initial_twice_is_not_the_same_given_name() {
    let r = MatchingEngine::default().compare(&person("J", "Jones"), &person("J", "Jones"));
    let given = similarity(&r, "given_name").expect("both have a given name");
    assert!((given - 0.8).abs() < 1e-9, "{given}");
}

#[test]
fn a_birth_date_exactly_at_the_minimum_does_not_block_a_link() {
    let numbered = Patient {
        identifiers: vec![Identifier {
            system: NATIONAL_NUMBER_SYSTEM.into(),
            value: "9434765919".into(),
        }],
        ..person("David", "Jones")
    };
    let engine = MatchingEngine::try_new(MatchConfig {
        min_birth_date_for_auto: 1.0,
        ..Default::default()
    })
    .expect("a valid configuration");
    let r = engine.compare(&numbered, &numbered);
    assert_eq!(r.decision, Decision::AutoLink, "{r:?}");
}

#[test]
fn evidence_exactly_at_the_floor_is_not_thin() {
    let engine = MatchingEngine::try_new(MatchConfig {
        min_evidence_weight: 1.0,
        weights: Weights {
            death_date: 0.0,
            ..Default::default()
        },
        ..Default::default()
    })
    .expect("a valid configuration");
    let p = person("David", "Jones");
    let r = engine.compare(&p, &p);
    assert_eq!(
        r.conflict_codes,
        [ConflictCode::NoSharedIdentifier],
        "{r:?}"
    );
}

/// The other language of a name is weighed only when the names as spelled fall short of the minimum.
#[test]
fn a_name_that_reaches_the_minimum_as_spelled_is_not_explained_by_its_language() {
    let (a, b) = (person("John", "Jones"), person("Sion", "Jones"));
    let default = MatchingEngine::default().compare(&a, &b);
    let translated = |r: &MatchResult| {
        r.conflict_codes
            .iter()
            .any(|c| matches!(c, ConflictCode::OneNameInLanguages { .. }))
    };
    assert!(translated(&default), "{default:?}");

    // `John` and `Sion` as spelled: two letters of four, in order, and no prefix.
    let spelled = (0.5_f64 + 0.5 + 1.0) / 3.0;
    let engine = MatchingEngine::try_new(MatchConfig {
        min_given_for_auto: spelled,
        ..Default::default()
    })
    .expect("a valid configuration");
    let r = engine.compare(&a, &b);
    assert!(!translated(&r), "{r:?}");
}

#[test]
fn every_kind_of_telephone_counts_as_a_telephone() {
    for system in ["phone", "sms", "mobile", "SMS"] {
        let with = Patient {
            telecom: vec![Telecom {
                system: system.into(),
                value: "07700 900123".into(),
            }],
            ..person("David", "Jones")
        };
        let r = MatchingEngine::default().compare(&with, &with);
        assert_eq!(similarity(&r, "telecom"), Some(1.0), "{system}");
    }
}

#[test]
fn a_year_of_more_than_four_digits_is_not_a_date() {
    for text in ["01980", "001980-03-14", "198", "+198"] {
        assert_eq!(parse_date(text), None, "{text}");
    }
}

#[test]
fn each_language_names_itself() {
    let names: Vec<&str> = [
        NameLanguage::English,
        NameLanguage::Welsh,
        NameLanguage::Irish,
        NameLanguage::French,
        NameLanguage::German,
        NameLanguage::Spanish,
        NameLanguage::Italian,
        NameLanguage::Portuguese,
        NameLanguage::Polish,
    ]
    .into_iter()
    .map(NameLanguage::in_itself)
    .collect();
    assert_eq!(
        names,
        [
            "English",
            "Cymraeg",
            "Gaeilge",
            "Français",
            "Deutsch",
            "Español",
            "Italiano",
            "Português",
            "Polski"
        ]
    );
}
