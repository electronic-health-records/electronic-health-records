use pharmacy_safety::interaction::{Interaction, Severity, check};

fn kb() -> Vec<Interaction> {
    let i = |a: &str, b: &str, severity| Interaction {
        a: a.into(),
        b: b.into(),
        severity,
        note: "test".into(),
        source: "test".into(),
    };
    vec![
        i("alpha", "beta", Severity::Moderate),
        i("alpha", "gamma", Severity::Contraindicated),
    ]
}

fn list(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| (*s).to_string()).collect()
}

#[test]
fn a_pair_in_the_knowledge_base_is_found_whatever_the_order_and_case() {
    let r = check(&list(&["BETA", " Alpha "]), &kb());
    assert_eq!(r.found.len(), 1);
    assert_eq!(
        r.found.first().map(|i| i.severity),
        Some(Severity::Moderate)
    );
    assert!(r.unchecked.is_empty());
}

#[test]
fn the_most_serious_comes_first() {
    let r = check(&list(&["alpha", "beta", "gamma"]), &kb());
    assert_eq!(r.found.len(), 2);
    assert_eq!(
        r.found.first().map(|i| i.severity),
        Some(Severity::Contraindicated)
    );
}

#[test]
fn a_medicine_the_knowledge_base_does_not_know_is_unchecked_not_clear() {
    let r = check(&list(&["alpha", "delta"]), &kb());
    assert!(r.found.is_empty());
    assert_eq!(r.unchecked, vec!["delta".to_string()]);
}

#[test]
fn an_empty_knowledge_base_checks_nothing() {
    let r = check(&list(&["alpha", "beta"]), &[]);
    assert!(r.found.is_empty());
    assert_eq!(r.unchecked, vec!["alpha".to_string(), "beta".to_string()]);
}

#[test]
fn a_duplicate_entry_changes_nothing() {
    let r = check(&list(&["alpha", "alpha", "beta"]), &kb());
    assert_eq!(r.found.len(), 1);
    assert!(r.unchecked.is_empty());
}

#[test]
fn a_medicine_with_no_name_is_unchecked_never_clear() {
    let r = check(&list(&["alpha", ""]), &kb());
    assert!(r.found.is_empty());
    assert_eq!(r.unchecked, vec![String::new()]);

    // Several blanks are one entry, and hide nothing that is found.
    let r = check(&list(&["alpha", "", "  ", "beta"]), &kb());
    assert_eq!(r.found.len(), 1);
    assert_eq!(r.unchecked, vec![String::new()]);
}

#[test]
fn a_blank_name_in_the_knowledge_base_matches_no_blank_medicine() {
    let knowledge = vec![Interaction {
        a: "alpha".into(),
        b: " ".into(),
        severity: Severity::Major,
        note: "test".into(),
        source: "test".into(),
    }];
    let r = check(&list(&["alpha", ""]), &knowledge);
    assert!(r.found.is_empty());
    assert_eq!(r.unchecked, vec![String::new()]);
}

#[test]
fn the_severity_order_is_the_order_of_seriousness() {
    assert!(Severity::Minor < Severity::Moderate);
    assert!(Severity::Moderate < Severity::Major);
    assert!(Severity::Major < Severity::Contraindicated);
}
