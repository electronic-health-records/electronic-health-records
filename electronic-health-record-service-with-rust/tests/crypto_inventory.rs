//! PQ-1: the cryptography inventory (`governance/crypto-inventory.csv`) cannot go stale unnoticed. A locked crate or
//! npm package that looks cryptographic and that no row names fails here. The patterns go by name, so a dependency
//! with an unrelated name can still slip past: they are a net, not a proof.

use std::collections::BTreeSet;
use std::path::Path;

/// Whether a crate's name says it does cryptography or chooses what does.
fn looks_cryptographic(name: &str) -> bool {
    const EXACT: [&str; 18] = [
        "ring",
        "hmac",
        "hkdf",
        "md-5",
        "md5",
        "rsa",
        "ecdsa",
        "p256",
        "p384",
        "p521",
        "signature",
        "jsonwebtoken",
        "integrity-mac",
        "argon2",
        "bcrypt",
        "scrypt",
        "pbkdf2",
        "native-tls",
    ];
    const PART: [&str; 14] = [
        "rustls", "aws-lc", "openssl", "25519", "ed25519", "chacha", "poly1305", "paseto",
        "webpki", "ml-kem", "ml-dsa", "libcrux", "pqc", "blake",
    ];
    EXACT.contains(&name)
        || PART.iter().any(|p| name.contains(p))
        || name.starts_with("aes")
        || name
            .strip_prefix("sha")
            .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit()))
}

/// Whether an npm package's name says it does cryptography.
fn looks_cryptographic_npm(name: &str) -> bool {
    const EXACT: [&str; 1] = ["jose"];
    const PART: [&str; 16] = [
        "@noble/",
        "@hpke/",
        "crypto-js",
        "node-forge",
        "jsrsasign",
        "tweetnacl",
        "bcrypt",
        "bcryptjs",
        "argon2",
        "jsonwebtoken",
        "paseto",
        "liboqs",
        "ml-kem",
        "ml-dsa",
        "openssl",
        "webcrypto",
    ];
    EXACT.contains(&name) || PART.iter().any(|p| name.contains(p))
}

/// The package names in a `Cargo.lock`.
fn locked(lock: &str) -> BTreeSet<&str> {
    lock.lines()
        .filter_map(|l| l.strip_prefix("name = \"")?.strip_suffix('"'))
        .collect()
}

/// The package names in the `packages:` section of a `pnpm-lock.yaml`.
fn locked_npm(pnpm_lock: &str) -> BTreeSet<String> {
    let mut in_packages = false;
    let mut found = BTreeSet::new();
    for line in pnpm_lock.lines() {
        if line == "packages:" {
            in_packages = true;
            continue;
        }
        if !in_packages {
            continue;
        }
        if !line.is_empty() && !line.starts_with(' ') {
            break;
        }
        let Some(rest) = line.strip_prefix("  ") else {
            continue;
        };
        if rest.starts_with(' ') || rest.is_empty() {
            continue;
        }
        let Some(key) = rest.strip_suffix(':') else {
            continue;
        };
        let key = key
            .strip_prefix('\'')
            .and_then(|k| k.strip_suffix('\''))
            .unwrap_or(key);
        let name = if let Some(after_scope) = key.strip_prefix('@') {
            match after_scope.find('@') {
                Some(idx) => &key[..idx + 1],
                None => key,
            }
        } else {
            match key.find('@') {
                Some(idx) => &key[..idx],
                None => key,
            }
        };
        if !name.is_empty() {
            found.insert(name.to_string());
        }
    }
    found
}

/// The libraries the inventory names: its fourth column, split at `;`. No field before it holds a comma.
fn named(inventory: &str) -> BTreeSet<&str> {
    inventory
        .lines()
        .skip(1)
        .filter_map(|l| l.split(',').nth(3))
        .flat_map(|field| field.split(';'))
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect()
}

fn unnamed<'a>(lock: &'a str, inventory: &str) -> Vec<&'a str> {
    let named = named(inventory);
    locked(lock)
        .into_iter()
        .filter(|c| looks_cryptographic(c) && !named.contains(c))
        .collect()
}

fn unnamed_npm(pnpm_lock: &str, inventory: &str) -> Vec<String> {
    let named = named(inventory);
    locked_npm(pnpm_lock)
        .into_iter()
        .filter(|p| looks_cryptographic_npm(p) && !named.contains(p.as_str()))
        .collect()
}

fn read(relative: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

#[test]
fn every_cryptographic_crate_that_is_locked_is_in_the_inventory() {
    let inventory = read("../governance/crypto-inventory.csv");
    let cargo_locks = [
        "Cargo.lock",
        "fuzz/Cargo.lock",
        "../electronic-health-record-matcher-with-rust/Cargo.lock",
        "../modules/revenue-cycle-management-service/revenue-cycle-management/Cargo.lock",
        "../modules/revenue-cycle-management-service/revenue-cycle-management-service-with-rust/Cargo.lock",
        "../modules/clinical-decision-support/clinical-decision-support-news2-with-rust/Cargo.lock",
        "../modules/clinical-decision-support/clinical-decision-support-engine-with-rust/Cargo.lock",
        "../modules/clinical-decision-support/clinical-decision-support-service-with-rust/Cargo.lock",
        "../modules/patient-administration-system/Cargo.lock",
        "../modules/intensive-care-unit/intensive-care-unit-scores-with-rust/Cargo.lock",
        "../modules/intensive-care-unit/intensive-care-unit-service-with-rust/Cargo.lock",
        "../modules/laboratory/laboratory-results-with-rust/Cargo.lock",
        "../modules/pharmacy/pharmacy-safety-with-rust/Cargo.lock",
        "../modules/emergency-department/emergency-flow-with-rust/Cargo.lock",
        "../modules/operating-theatre/theatre-safety-with-rust/Cargo.lock",
        "../modules/maternity-neonatal/maternity-observations-with-rust/Cargo.lock",
        "../modules/paediatrics/paediatrics-safety-with-rust/Cargo.lock",
        "../modules/task-management/ward-tasks-with-rust/Cargo.lock",
        "../modules/patient-flow/patient-flow-with-rust/Cargo.lock",
        "../modules/vaccinations/vaccination-safety-with-rust/Cargo.lock",
        "../modules/nutrition/nutrition-safety-with-rust/Cargo.lock",
        "../modules/oncology/oncology-safety-with-rust/Cargo.lock",
        "../modules/histology/histology-tracking-with-rust/Cargo.lock",
        "../modules/pathology/pathology-reports-with-rust/Cargo.lock",
        "../modules/gerontology/gerontology-assessment-with-rust/Cargo.lock",
        "../modules/psychology/psychology-measures-with-rust/Cargo.lock",
        "../modules/radiology/radiology-safety-with-rust/Cargo.lock",
        "../modules/neurology/neurology-safety-with-rust/Cargo.lock",
        "../modules/virology/virology-results-with-rust/Cargo.lock",
        "../modules/haematology/haematology-safety-with-rust/Cargo.lock",
        "../modules/gynaecology/gynaecology-safety-with-rust/Cargo.lock",
        "../modules/urology/urology-safety-with-rust/Cargo.lock",
        "../modules/nephrology/nephrology-safety-with-rust/Cargo.lock",
        "../modules/physiology/physiology-measures-with-rust/Cargo.lock",
        "../modules/kinesiology/kinesiology-measures-with-rust/Cargo.lock",
        "../modules/immunology/immunology-safety-with-rust/Cargo.lock",
        "../modules/dermatology/dermatology-safety-with-rust/Cargo.lock",
        "../modules/ophthalmology/ophthalmology-safety-with-rust/Cargo.lock",
        "../modules/gastroenterology/gastroenterology-safety-with-rust/Cargo.lock",
        "../modules/cardiology/cardiology-safety-with-rust/Cargo.lock",
        "../modules/endocrinology/endocrinology-safety-with-rust/Cargo.lock",
        "../modules/otolaryngology/otolaryngology-safety-with-rust/Cargo.lock",
        "../modules/neonatology/neonatology-safety-with-rust/Cargo.lock",
        "../modules/rheumatology/rheumatology-safety-with-rust/Cargo.lock",
        "../modules/anaesthetics/anaesthetics-safety-with-rust/Cargo.lock",
        "../modules/obstetrics/obstetrics-safety-with-rust/Cargo.lock",
        "../modules/geriatrics/geriatrics-safety-with-rust/Cargo.lock",
        "../modules/physical-therapy/physical-therapy-safety-with-rust/Cargo.lock",
        "../modules/hormone-therapy/hormone-therapy-safety-with-rust/Cargo.lock",
        "../modules/occupational-therapy/occupational-therapy-safety-with-rust/Cargo.lock",
        "../modules/speech-therapy/speech-therapy-safety-with-rust/Cargo.lock",
        "../modules/respiratory-therapy/respiratory-therapy-safety-with-rust/Cargo.lock",
        "../modules/cognitive-behaviour-therapy/cognitive-behaviour-therapy-safety-with-rust/Cargo.lock",
        "../modules/chemotherapy/chemotherapy-safety-with-rust/Cargo.lock",
        "../modules/radiotherapy/radiotherapy-safety-with-rust/Cargo.lock",
        "../modules/immunotherapy/immunotherapy-safety-with-rust/Cargo.lock",
        "../modules/acupuncture/acupuncture-safety-with-rust/Cargo.lock",
        "../modules/care-pathway/care-pathway-matcher-with-rust/Cargo.lock",
        "../modules/care-pathway/care-pathway-service-with-rust/Cargo.lock",
        "../modules/care-pathway/entity-ref-with-rust/Cargo.lock",
        "../modules/care-pathway/integrity-mac-with-rust/Cargo.lock",
        "../modules/care-pathway/authentication-verifier-with-rust/Cargo.lock",
    ];
    let mut all_locked = BTreeSet::new();
    for path in cargo_locks {
        let lock = read(path);
        assert_eq!(
            unnamed(&lock, &inventory),
            Vec::<&str>::new(),
            "{path} has unnamed cryptographic crates"
        );
        for name in locked(&lock) {
            all_locked.insert(name.to_string());
        }
    }
    for path in [
        "../electronic-health-record-ui-with-svelte/pnpm-lock.yaml",
        "../modules/revenue-cycle-management-service/revenue-cycle-management-ui-with-svelte/pnpm-lock.yaml",
        "../modules/clinical-decision-support/clinical-decision-support-ui-with-svelte/pnpm-lock.yaml",
        "../modules/patient-administration-system/patient-administration-system-ui-with-svelte/pnpm-lock.yaml",
        "../modules/intensive-care-unit/intensive-care-unit-ui-with-svelte/pnpm-lock.yaml",
        "../modules/care-pathway/care-pathway-ui-with-svelte/pnpm-lock.yaml",
    ] {
        let pnpm_lock = read(path);
        assert_eq!(
            unnamed_npm(&pnpm_lock, &inventory),
            Vec::<String>::new(),
            "{path} has unnamed cryptographic packages"
        );
        all_locked.extend(locked_npm(&pnpm_lock));
    }
    // And no row names a dependency that has gone. `node:` names are Node built-ins used by the UI.
    let gone: Vec<&str> = named(&inventory)
        .into_iter()
        .filter(|n| !n.starts_with("node:") && !all_locked.contains(*n))
        .collect();
    assert_eq!(gone, Vec::<&str>::new());
}

#[test]
fn a_planted_dependency_is_noticed() {
    let inventory = read("../governance/crypto-inventory.csv");
    let lock = format!(
        "{}\n[[package]]\nname = \"openssl\"\n\n[[package]]\nname = \"sha9\"\n\n[[package]]\nname = \"sharded-slab\"\n",
        read("Cargo.lock")
    );
    assert_eq!(unnamed(&lock, &inventory), ["openssl", "sha9"]);
    let matcher_lock = format!(
        "{}\n[[package]]\nname = \"sha9\"\n",
        read("../electronic-health-record-matcher-with-rust/Cargo.lock")
    );
    assert_eq!(unnamed(&matcher_lock, &inventory), ["sha9"]);
    let pnpm_lock = read("../electronic-health-record-ui-with-svelte/pnpm-lock.yaml").replacen(
        "packages:\n",
        "packages:\n\n  jose@6.2.0:\n    resolution: {integrity: sha512-x}\n",
        1,
    );
    assert_eq!(unnamed_npm(&pnpm_lock, &inventory), ["jose"]);
}
