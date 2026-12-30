//! One name in two languages (GN-8): David and Dafydd are put before a person, who is told why, and never linked for it.

use electronic_health_record_matcher::*;

const NUMBER: &str = "9434765919";

fn person(given: &[&str], family: &str) -> Patient {
    Patient {
        names: vec![HumanName {
            family: Some(family.into()),
            given: given.iter().map(|g| (*g).to_string()).collect(),
            goes_by: None,
            no_middle_name: false,
        }],
        birth_date: Some("1980-03-14".into()),
        ..Default::default()
    }
}

fn numbered(given: &str, family: &str) -> Patient {
    Patient {
        identifiers: vec![Identifier {
            system: NATIONAL_NUMBER_SYSTEM.into(),
            value: NUMBER.into(),
        }],
        ..person(&[given], family)
    }
}

fn compare(a: &Patient, b: &Patient) -> MatchResult {
    let result = MatchingEngine::default().compare(a, b);
    assert_eq!(result, MatchingEngine::default().compare(b, a));
    result
}

fn languages(result: &MatchResult) -> Vec<NameLanguage> {
    result
        .conflict_codes
        .iter()
        .filter_map(|c| match c {
            ConflictCode::OneNameInLanguages { languages } => Some(languages.iter()),
            _ => None,
        })
        .flatten()
        .collect()
}

#[test]
fn one_name_in_two_languages_goes_to_a_person_and_the_reason_names_both() {
    for (a, b, other) in [
        ("David", "Dafydd", NameLanguage::Welsh),
        ("Jane", "Si\u{e2}n", NameLanguage::Welsh),
        ("Jane", "Sian", NameLanguage::Welsh),
        ("Joan", "Siobh\u{e1}n", NameLanguage::Irish),
        ("WILLIAM", "guillaume", NameLanguage::French),
        ("Henry", "Enrique", NameLanguage::Spanish),
        ("George", "Jerzy", NameLanguage::Polish),
    ] {
        let r = compare(&person(&[a], "Jones"), &person(&[b], "Jones"));
        assert_eq!(r.decision, Decision::Review, "{a} {b}: {r:?}");
        assert_eq!(languages(&r), [NameLanguage::English, other], "{a} {b}");
    }
    let r = compare(&person(&["David"], "Jones"), &person(&["Dafydd"], "Jones"));
    assert!(
        r.conflicts
            .iter()
            .any(|c| c.contains("one name in different languages (English, Welsh)")),
        "{:?}",
        r.conflicts
    );
    let given = r.fields.iter().find(|f| f.field == "given_name").unwrap();
    assert_eq!(given.similarity, Some(0.8), "what a nickname scores");
}

#[test]
fn it_links_nothing_by_itself_whatever_else_agrees_or_is_configured() {
    let alike = |given: &str| Patient {
        sex: Some(AdministrativeSex::Male),
        addresses: vec![Address {
            postal_code: Some("SW1A 1AA".into()),
        }],
        telecom: vec![Telecom {
            system: "email".into(),
            value: "jones@example.org".into(),
        }],
        ..person(&[given], "Jones")
    };
    let lax = MatchConfig {
        auto_link_threshold: 0.0,
        review_threshold: 0.0,
        min_given_for_auto: 0.79,
        min_evidence_weight: 0.0,
        ..Default::default()
    };
    for engine in [
        MatchingEngine::default(),
        MatchingEngine::try_new(lax).unwrap(),
    ] {
        let r = engine.compare(&alike("David"), &alike("Dafydd"));
        assert_eq!(r.decision, Decision::Review, "{r:?}");
    }
}

#[test]
fn a_shared_number_decides_as_it_did_before() {
    // The number links them with one family name, whatever the given names are: the reason does not take that away.
    let r = compare(&numbered("David", "Jones"), &numbered("Dafydd", "Jones"));
    assert_eq!((r.decision, languages(&r)), (Decision::AutoLink, vec![]));
    // With another family name too, both names differ. That the given names may be one name does not make it a link, also
    // where a nickname's score would pass.
    let lax = MatchConfig {
        min_given_for_auto: 0.79,
        ..Default::default()
    };
    for engine in [
        MatchingEngine::default(),
        MatchingEngine::try_new(lax).unwrap(),
    ] {
        let r = engine.compare(&numbered("David", "Jones"), &numbered("Dafydd", "Pugh"));
        assert_eq!(r.decision, Decision::Review, "{r:?}");
        assert!(
            r.conflict_codes
                .contains(&ConflictCode::SameNationalNumberDifferentNames)
        );
        assert_eq!(languages(&r), [NameLanguage::English, NameLanguage::Welsh]);
    }
}

#[test]
fn other_names_say_nothing_about_languages() {
    for (a, b) in [
        (vec!["David"], vec!["David"]),
        (vec!["David"], vec!["Dave"]),
        // Spelled alike enough to agree as they are: nothing needs explaining.
        (vec!["Andrew"], vec!["Andrzej"]),
        // Both are John, in Welsh and in French; the list joins each with English only.
        (vec!["Ieuan"], vec!["Jean"]),
        // The same two names on both records.
        (vec!["Mary", "Maria"], vec!["Mary", "Maria"]),
    ] {
        let r = compare(&person(&a, "Jones"), &person(&b, "Jones"));
        assert_eq!(languages(&r), [], "{a:?} {b:?}");
    }
    // Two people who only share the idea of a name.
    let mut other = person(&["Dafydd"], "Pugh");
    other.birth_date = Some("1951-11-02".into());
    let r = compare(&person(&["David"], "Jones"), &other);
    assert_eq!(
        (r.decision, languages(&r)),
        (Decision::NonMatch, vec![]),
        "{r:?}"
    );
}
