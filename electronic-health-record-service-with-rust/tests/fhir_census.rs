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

/// EH-25: no FHIR or interop code passes a recorded value through `f64`. Figures worked out from recorded values
/// (percentages, a body mass index, a mean) are `f64` and are not covered.
#[test]
fn no_interop_code_passes_a_quantity_through_f64() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut bad = Vec::new();
    let mut read = 0_usize;
    for entry in std::fs::read_dir(root.join("src/interop")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        read += 1;
        let text = std::fs::read_to_string(&path).unwrap();
        let code: String = text
            .split("#[cfg(test)]")
            .next()
            .unwrap_or("")
            .lines()
            .filter(|line| !line.trim_start().starts_with("//"))
            .collect::<Vec<_>>()
            .join("\n");
        if code.contains("f64") {
            bad.push(format!("{} uses f64 in FHIR/interop code", path.display()));
        }
    }
    assert!(read > 0, "no interop source was read");
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
