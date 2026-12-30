//! CQ-13: the FHIR controller renders what the services return; it does not call a JSON handler
//! and read its answer back. Database-free: it reads the source.

#[test]
fn fhir_calls_services_not_json_handlers() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/controllers/fhir.rs");
    let text = std::fs::read_to_string(path).unwrap();
    let code = text.split("#[cfg(test)]").next().unwrap_or("");
    let mut found = Vec::new();
    for (n, line) in code.lines().enumerate() {
        let l = line.replace(' ', "");
        for banned in [
            "read_back(",
            "patients::read(",
            "patients::search(",
            "patients::create(",
            "patients::update(",
            "allergies::list(",
            "to_bytes(",
        ] {
            if l.contains(banned) {
                found.push(format!("fhir.rs:{}: {}", n + 1, line.trim()));
            }
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// IO-15: storage stays FHIR-version-neutral, so R6 (or any release) is a new rendering at the edge and never a data
/// migration. No migration stores a FHIR resource (none mentions `resourceType`), and the domain crate, whose types are
/// the stored bodies, depends on no FHIR crate.
#[test]
fn storage_holds_no_fhir_resource_and_the_domain_depends_on_no_fhir_crate() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut found = Vec::new();
    for entry in std::fs::read_dir(root.join("migrations")).unwrap() {
        let path = entry.unwrap().path();
        let text = std::fs::read_to_string(&path).unwrap();
        if text.to_ascii_lowercase().contains("resourcetype") {
            found.push(format!("{} stores a FHIR resource", path.display()));
        }
    }
    let manifest =
        std::fs::read_to_string(root.join("electronic-health-record-domain/Cargo.toml")).unwrap();
    let dependencies = manifest
        .split("[dependencies]")
        .nth(1)
        .and_then(|s| s.split("\n[").next())
        .expect("the domain manifest has a [dependencies] table");
    for line in dependencies.lines() {
        let name = line.split('=').next().unwrap().trim();
        if name.starts_with("fhir") {
            found.push(format!("the domain crate depends on {name}"));
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// EH-25: no clinical ratio or FHIR quantity builder in the service or domain passes through `f64`.
#[test]
fn no_ratio_or_fhir_quantity_passes_through_f64() {
    use electronic_health_record::decimal::{Decimal, Ratio};
    use std::cmp::Ordering;

    // 1/3 vs 33333333333333333/100000000000000000 collapse in f64; Ratio keeps them distinct.
    let a = Ratio::new(Decimal::parse("1").unwrap(), Decimal::parse("3").unwrap()).unwrap();
    let b = Ratio::new(
        Decimal::parse("33333333333333333").unwrap(),
        Decimal::parse("100000000000000000").unwrap(),
    )
    .unwrap();
    assert_eq!(a.cmp_numeric(&b), Some(Ordering::Greater));

    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut bad = Vec::new();
    for dir in [
        root.join("src/interop"),
        root.join("electronic-health-record-domain/src"),
    ] {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().and_then(|e| e.to_str()) != Some("rs") {
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap();
            let code: String = text
                .split("#[cfg(test)]")
                .next()
                .unwrap_or("")
                .lines()
                .filter(|line| !line.trim_start().starts_with("//"))
                .collect::<Vec<_>>()
                .join("\n");
            if path.starts_with(root.join("src/interop")) && code.contains("f64") {
                bad.push(format!("{} uses f64 in FHIR/interop code", path.display()));
            }
            // Any struct named Ratio in domain/service must never hold f64.
            if let Some((_, after)) = code.split_once("struct Ratio") {
                let block = after.split('}').next().unwrap_or("");
                if block.contains("f64") || block.contains("f32") {
                    bad.push(format!(
                        "{} defines Ratio with float fields",
                        path.display()
                    ));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
