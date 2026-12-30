//! Middle names, and the given name a person goes by (GN-1; spec/index.md, section 2, rule 9).

use electronic_health_record_matcher::*;

fn person(given: &[&str], goes_by: Option<&str>, family: &str) -> Patient {
    Patient {
        names: vec![HumanName {
            family: Some(family.into()),
            given: given.iter().map(|s| (*s).to_string()).collect(),
            goes_by: goes_by.map(str::to_string),
            no_middle_name: false,
        }],
        birth_date: Some("1961-04-09".into()),
        ..Default::default()
    }
}

fn compare(a: &Patient, b: &Patient) -> MatchResult {
    let engine = MatchingEngine::default();
    let result = engine.compare(a, b);
    assert_eq!(result, engine.compare(b, a), "the order changes the answer");
    result
}

#[test]
fn a_middle_name_is_every_given_name_after_the_first() {
    let name = |given: &[&str]| person(given, None, "Smith").names.remove(0);
    assert!(name(&[]).middle().is_empty());
    assert!(name(&["James"]).middle().is_empty());
    assert_eq!(
        name(&["James", "Robert", "Lee"]).middle(),
        ["Robert", "Lee"]
    );
}

#[test]
fn the_name_gone_by_is_one_of_the_given_names_or_is_not_recorded() {
    let name = |by: Option<&str>| person(&["James", "Robert"], by, "Smith").names.remove(0);
    for fits in [None, Some("James"), Some("Robert")] {
        assert!(name(fits).goes_by_is_a_given_name(), "{fits:?}");
    }
    for not in ["Bob", "robert", "", "Smith", "James Robert"] {
        assert!(!name(Some(not)).goes_by_is_a_given_name(), "{not:?}");
    }
}

#[test]
fn it_is_left_out_of_the_json_until_recorded_and_an_older_record_reads_as_not_recorded() {
    let without = serde_json::to_value(person(&["James"], None, "Smith")).unwrap();
    assert!(without["names"][0].get("goes_by").is_none(), "{without}");
    let with = person(&["James", "Robert"], Some("Robert"), "Smith");
    let json = serde_json::to_value(&with).unwrap();
    assert_eq!(json["names"][0]["goes_by"], "Robert");
    assert_eq!(serde_json::from_value::<Patient>(json).unwrap(), with);
    let old: HumanName = serde_json::from_str(r#"{"family":"Smith","given":["James"]}"#).unwrap();
    assert_eq!(old.goes_by, None);
}

/// The commonest duplicate: registered in full in one place and by the name they use in another. A person decides,
/// because James Robert and Robert can also be two people.
#[test]
fn registered_in_full_and_by_the_middle_name_goes_to_a_person() {
    for by in [None, Some("Robert")] {
        let full = person(&["James", "Robert"], by, "Smith");
        let result = compare(&full, &person(&["Robert"], None, "Smith"));
        assert_eq!(result.decision, Decision::Review, "{by:?}");
        assert!(
            result
                .conflict_codes
                .contains(&ConflictCode::ExtraGivenName),
            "{result:?}"
        );
    }
}

#[test]
fn a_middle_name_gone_by_that_sounds_alike_goes_to_a_person() {
    let other = person(&["Lee"], None, "Woo");
    let (without, with) = (
        person(&["James", "Li"], None, "Wu"),
        person(&["James", "Li"], Some("Li"), "Wu"),
    );
    assert!(!compare(&without, &other).phonetic_match);
    let result = compare(&with, &other);
    assert!(result.phonetic_match);
    assert_eq!(result.decision, Decision::Review, "{result:?}");
}

/// A record can hold what a service would refuse; it is then no name to compare.
#[test]
fn a_name_gone_by_that_is_not_a_given_name_is_not_compared() {
    let other = person(&["Lee"], None, "Woo");
    let with = person(&["James"], Some("Li"), "Wu");
    assert!(!compare(&with, &other).phonetic_match);
}

#[test]
fn a_middle_name_gone_by_typed_as_the_family_name_is_seen_as_swapped() {
    let other = person(&["Taylor"], None, "Morgan");
    let with = person(&["Alexander", "Morgan"], Some("Morgan"), "Taylor");
    let result = compare(&with, &other);
    assert!(
        result.conflict_codes.contains(&ConflictCode::NamesSwapped),
        "{result:?}"
    );
    assert_ne!(result.decision, Decision::AutoLink);
}

/// It is how somebody likes to be called, so agreeing or differing says nothing about who they are.
#[test]
fn it_adds_nothing_to_the_score_and_takes_nothing_away() {
    let score = |a: Option<&str>, b: Option<&str>| {
        let (a, b) = (
            person(&["James", "Robert"], a, "Smith"),
            person(&["James", "Robert"], b, "Smith"),
        );
        let result = compare(&a, &b);
        (result.score, result.decision, result.conflict_codes)
    };
    let plain = score(None, None);
    for (a, b) in [
        (Some("Robert"), None),
        (Some("Robert"), Some("Robert")),
        (Some("Robert"), Some("James")),
        // Not one of the given names: it is not used.
        (Some("Zebedee"), None),
    ] {
        assert_eq!(score(a, b), plain, "{a:?} {b:?}");
    }
}

#[test]
fn no_middle_name_round_trips_refuses_contradiction_and_adds_no_score() {
    let mut a = person(&["James"], None, "Smith");
    a.names[0].no_middle_name = true;
    assert!(a.names[0].middle_name_is_consistent());
    let json = serde_json::to_value(&a).unwrap();
    assert_eq!(json["names"][0]["no_middle_name"], true);
    assert_eq!(serde_json::from_value::<Patient>(json).unwrap(), a);

    // Absent or false is omitted from JSON; older records deserialize as false (not recorded).
    let unrecorded = person(&["James"], None, "Smith");
    let plain_json = serde_json::to_value(&unrecorded).unwrap();
    assert!(plain_json["names"][0].get("no_middle_name").is_none());
    let old: HumanName = serde_json::from_str(r#"{"family":"Smith","given":["James"]}"#).unwrap();
    assert!(!old.no_middle_name);

    // Contradiction: a middle name recorded alongside no_middle_name is inconsistent.
    let mut bad = person(&["James", "Robert"], None, "Smith");
    bad.names[0].no_middle_name = true;
    assert!(!bad.names[0].middle_name_is_consistent());

    // Agreeing or differing on no_middle_name adds nothing to the score; a record with a middle name
    // against one stating no_middle_name still goes to Review via ExtraGivenName.
    let plain_res = compare(&unrecorded, &unrecorded);
    let stated_res = compare(&a, &a);
    assert_eq!(
        (
            plain_res.score,
            plain_res.decision,
            plain_res.conflict_codes
        ),
        (
            stated_res.score,
            stated_res.decision,
            stated_res.conflict_codes
        )
    );
    let with_middle = person(&["James", "Robert"], None, "Smith");
    let vs = compare(&a, &with_middle);
    assert_eq!(vs.decision, Decision::Review);
    assert!(vs.conflict_codes.contains(&ConflictCode::ExtraGivenName));
}
