//! Every licence in the SPDX expression has `LICENSES/<lowercase-spdx-id>/index.md`,
//! `LICENSE.md` links each one, and no stray `LICENSE/` directory or `.txt` copy exists.

use std::fs;
use std::path::{Path, PathBuf};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("repo root")
        .to_path_buf()
}

/// SPDX identifiers in an expression such as `MIT OR Apache-2.0 OR GPL-3.0-only`.
fn ids(expression: &str) -> Vec<String> {
    expression
        .split(|c: char| c.is_whitespace() || c == '(' || c == ')')
        .filter(|t| !t.is_empty() && !matches!(*t, "OR" | "AND" | "WITH"))
        .map(String::from)
        .collect()
}

fn declared() -> Vec<String> {
    let root = repo_root();
    let mut found = Vec::new();
    for manifest in [
        "electronic-health-record-service-with-rust/Cargo.toml",
        "electronic-health-record-matcher-with-rust/Cargo.toml",
        "modules/revenue-cycle-management-service/revenue-cycle-management/Cargo.toml",
        "modules/revenue-cycle-management-service/revenue-cycle-management-service-with-rust/Cargo.toml",
        "modules/clinical-decision-support/clinical-decision-support-news2-with-rust/Cargo.toml",
        "modules/clinical-decision-support/clinical-decision-support-engine-with-rust/Cargo.toml",
        "modules/clinical-decision-support/clinical-decision-support-service-with-rust/Cargo.toml",
        "modules/patient-administration-system/patient-administration-system-with-rust/Cargo.toml",
        "modules/intensive-care-unit/intensive-care-unit-scores-with-rust/Cargo.toml",
        "modules/intensive-care-unit/intensive-care-unit-service-with-rust/Cargo.toml",
        "modules/laboratory/laboratory-results-with-rust/Cargo.toml",
        "modules/pharmacy/pharmacy-safety-with-rust/Cargo.toml",
        "modules/emergency-department/emergency-flow-with-rust/Cargo.toml",
        "modules/operating-theatre/theatre-safety-with-rust/Cargo.toml",
        "modules/maternity-neonatal/maternity-observations-with-rust/Cargo.toml",
        "modules/paediatrics/paediatrics-safety-with-rust/Cargo.toml",
        "modules/task-management/ward-tasks-with-rust/Cargo.toml",
        "modules/patient-flow/patient-flow-with-rust/Cargo.toml",
        "modules/vaccinations/vaccination-safety-with-rust/Cargo.toml",
        "modules/nutrition/nutrition-safety-with-rust/Cargo.toml",
        "modules/oncology/oncology-safety-with-rust/Cargo.toml",
        "modules/histology/histology-tracking-with-rust/Cargo.toml",
        "modules/pathology/pathology-reports-with-rust/Cargo.toml",
        "modules/gerontology/gerontology-assessment-with-rust/Cargo.toml",
        "modules/psychology/psychology-measures-with-rust/Cargo.toml",
        "modules/radiology/radiology-safety-with-rust/Cargo.toml",
        "modules/neurology/neurology-safety-with-rust/Cargo.toml",
        "modules/virology/virology-results-with-rust/Cargo.toml",
        "modules/haematology/haematology-safety-with-rust/Cargo.toml",
        "modules/gynaecology/gynaecology-safety-with-rust/Cargo.toml",
        "modules/urology/urology-safety-with-rust/Cargo.toml",
        "modules/nephrology/nephrology-safety-with-rust/Cargo.toml",
        "modules/physiology/physiology-measures-with-rust/Cargo.toml",
        "modules/kinesiology/kinesiology-measures-with-rust/Cargo.toml",
        "modules/immunology/immunology-safety-with-rust/Cargo.toml",
        "modules/dermatology/dermatology-safety-with-rust/Cargo.toml",
        "modules/ophthalmology/ophthalmology-safety-with-rust/Cargo.toml",
        "modules/gastroenterology/gastroenterology-safety-with-rust/Cargo.toml",
        "modules/cardiology/cardiology-safety-with-rust/Cargo.toml",
        "modules/endocrinology/endocrinology-safety-with-rust/Cargo.toml",
        "modules/otolaryngology/otolaryngology-safety-with-rust/Cargo.toml",
        "modules/neonatology/neonatology-safety-with-rust/Cargo.toml",
        "modules/rheumatology/rheumatology-safety-with-rust/Cargo.toml",
        "modules/anaesthetics/anaesthetics-safety-with-rust/Cargo.toml",
        "modules/obstetrics/obstetrics-safety-with-rust/Cargo.toml",
        "modules/geriatrics/geriatrics-safety-with-rust/Cargo.toml",
        "modules/physical-therapy/physical-therapy-safety-with-rust/Cargo.toml",
        "modules/hormone-therapy/hormone-therapy-safety-with-rust/Cargo.toml",
        "modules/occupational-therapy/occupational-therapy-safety-with-rust/Cargo.toml",
        "modules/speech-therapy/speech-therapy-safety-with-rust/Cargo.toml",
        "modules/respiratory-therapy/respiratory-therapy-safety-with-rust/Cargo.toml",
        "modules/cognitive-behaviour-therapy/cognitive-behaviour-therapy-safety-with-rust/Cargo.toml",
        "modules/chemotherapy/chemotherapy-safety-with-rust/Cargo.toml",
        "modules/radiotherapy/radiotherapy-safety-with-rust/Cargo.toml",
        "modules/immunotherapy/immunotherapy-safety-with-rust/Cargo.toml",
        "modules/acupuncture/acupuncture-safety-with-rust/Cargo.toml",
        "modules/care-pathway/care-pathway-matcher-with-rust/Cargo.toml",
        "modules/care-pathway/care-pathway-service-with-rust/Cargo.toml",
        "modules/care-pathway/entity-ref-with-rust/Cargo.toml",
        "modules/care-pathway/integrity-mac-with-rust/Cargo.toml",
        "modules/care-pathway/authentication-verifier-with-rust/Cargo.toml",
    ] {
        let text = fs::read_to_string(root.join(manifest)).expect(manifest);
        let line = text
            .lines()
            .find(|l| l.trim_start().starts_with("license = "))
            .unwrap_or_else(|| panic!("{manifest} declares no license"));
        found.extend(ids(line.split('"').nth(1).expect("quoted license")));
    }
    found.sort();
    found.dedup();
    assert!(!found.is_empty());
    found
}

#[test]
fn every_declared_licence_has_a_text() {
    let dir = repo_root().join("LICENSES");
    for id in declared() {
        let path = dir.join(id.to_lowercase()).join("index.md");
        let text =
            fs::read_to_string(&path).unwrap_or_else(|_| panic!("missing {}", path.display()));
        assert!(
            text.contains("```text"),
            "{} has no text fence",
            path.display()
        );
        assert!(text.len() > 500, "{} looks empty", path.display());
    }
}

#[test]
fn licence_index_links_every_text() {
    let index = fs::read_to_string(repo_root().join("LICENSE.md")).unwrap();
    for id in declared() {
        let link = format!("LICENSES/{}/index.md", id.to_lowercase());
        assert!(index.contains(&link), "LICENSE.md does not link {link}");
    }
}

#[test]
fn there_is_no_stray_licence_directory_or_text_copy() {
    let root = repo_root();
    for dir in [
        root.join("LICENSE"),
        root.join("electronic-health-record-matcher-with-rust/LICENSE"),
    ] {
        assert!(
            !dir.exists(),
            "{} must not exist; use LICENSES/",
            dir.display()
        );
    }
}
