//! VC-3: the committed `spec/conformance.md` is exactly what the code produces, and the page says what the permission table
//! says. To accept a deliberate change: `EHR_BLESS=1 cargo test --test main conformance_page::`, then review the diff.

use electronic_health_record::{conformance, policy};
use std::{fs, path::Path};

const FILE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../spec/conformance.md");

#[test]
fn the_committed_page_is_what_the_code_produces() {
    let produced = conformance::rendered();
    if std::env::var("EHR_BLESS").is_ok_and(|v| v == "1") {
        fs::write(FILE, &produced).expect("write the page");
        return;
    }
    assert!(
        fs::read_to_string(Path::new(FILE)).is_ok_and(|text| text == produced),
        "spec/conformance.md is missing or stale: run `EHR_BLESS=1 cargo test --test main conformance_page::`, review and commit"
    );
}

/// The row of a kind of record, as its cells.
fn row<'a>(page: &'a str, kind: &str) -> Vec<&'a str> {
    let start = format!("| {kind} |");
    // The permission table only: a FHIR table above it has rows with some of the same names.
    let (_, table) = page
        .split_once("## Who may ever")
        .expect("the permission table");
    table
        .lines()
        .find(|l| l.starts_with(&start))
        .unwrap_or_else(|| panic!("no row for {kind}"))
        .trim_matches('|')
        .split('|')
        .map(str::trim)
        .collect()
}

#[test]
fn the_page_names_exactly_the_roles_the_table_allows() {
    use policy::{Action, Resource, Role};
    let page = conformance::rendered();
    for resource in Resource::ALL {
        let cells = row(&page, resource.name());
        assert_eq!(cells.len(), 6, "{}", resource.name());
        let readers: Vec<&str> = cells[2].split(", ").collect();
        for role in Role::ALL {
            let may = policy::permitted_actions(role, resource);
            let reads = may.contains(&Action::Read) || may.contains(&Action::Search);
            assert_eq!(
                readers.contains(&role.as_str()),
                reads,
                "{} {}",
                role.as_str(),
                resource.name()
            );
        }
    }
    // Two the page must get right: the front desk sees identity and no clinical content.
    assert!(row(&page, "PatientIdentity")[2].contains("receptionist"));
    assert!(!row(&page, "AllergyIntolerance")[2].contains("receptionist"));
    // Both releases, each with the patient resource.
    assert_eq!(page.matches("\n| Patient | ").count(), 2);
}
