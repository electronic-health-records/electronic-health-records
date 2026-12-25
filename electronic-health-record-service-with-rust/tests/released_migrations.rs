//! FH-6: a migration that has been released is never edited, renumbered or removed.
//!
//! A site's database keeps the checksum of each migration it has run, and `sqlx` refuses to migrate a database whose
//! checksum differs from the file's, so an edited one stops every upgrade. `released_migrations.txt` lists each released
//! migration with that checksum (SHA-384 of the file). To change what a released one did, write a new one.
//!
//! At a release, once the version in `Cargo.toml` is the new one, add the migrations it releases with
//! `EHR_BLESS=released-migrations cargo test --test main released_migrations::`. That adds lines and changes none.

use std::collections::BTreeMap;

const LIST: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/released_migrations.txt");
const THROUGH: &str = "through ";

/// Numbered before the last released one and released after it, so a site upgrading runs it later than a new site does.
/// Both orders were run on 2026-12-25 and gave the same schema. Not a way out for a new one: number that after the rest.
const LATE: [i64; 1] = [20_261_223_000_061];

/// What the list says: the last release it covers, and each released migration's checksum by its number.
fn read(text: &str) -> (String, BTreeMap<i64, String>) {
    let mut through = String::new();
    let mut released = BTreeMap::new();
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(version) = line.strip_prefix(THROUGH) {
            through = version.to_string();
            continue;
        }
        let (number, checksum) = line.split_once(' ').expect("a number and a checksum");
        let before = released.insert(number.parse().expect("a number"), checksum.to_string());
        assert!(before.is_none(), "{number} is listed twice");
    }
    (through, released)
}

/// Everything that would stop a released database from migrating, in words.
fn problems(released: &BTreeMap<i64, String>, built: &BTreeMap<i64, String>) -> Vec<String> {
    let mut found = Vec::new();
    for (number, checksum) in released {
        match built.get(number) {
            None => found.push(format!(
                "{number} was released and is gone: put it back as it was"
            )),
            Some(now) if now != checksum => found.push(format!(
                "{number} was released and has been edited: put it back as it was, and write a new migration"
            )),
            Some(_) => {}
        }
    }
    if let Some((last, _)) = released.last_key_value() {
        found.extend(
            built
                .keys()
                .filter(|number| !released.contains_key(number) && *number < last)
                .filter(|number| !LATE.contains(number))
                .map(|number| {
                    format!(
                        "{number} is new and numbered before {last}, which was released: number it after"
                    )
                }),
        );
    }
    found
}

fn built() -> BTreeMap<i64, String> {
    electronic_health_record::MIGRATOR
        .iter()
        .map(|m| {
            let hex: String = m.checksum.iter().map(|b| format!("{b:02x}")).collect();
            (m.version, hex)
        })
        .collect()
}

#[test]
fn no_released_migration_is_edited_renumbered_or_removed() {
    let text = std::fs::read_to_string(LIST).expect("released_migrations.txt");
    let (through, released) = read(&text);
    let built = built();
    let found = problems(&released, &built);
    assert!(found.is_empty(), "{}", found.join("\n"));
    // What 0.3.0 released. The list only grows.
    assert!(released.len() >= 61, "{} are listed", released.len());

    let version = env!("CARGO_PKG_VERSION");
    if std::env::var("EHR_BLESS").is_ok_and(|v| v == "released-migrations") {
        let mut out = text.replace(
            &format!("{THROUGH}{through}"),
            &format!("{THROUGH}{version}"),
        );
        for (number, checksum) in built.iter().filter(|(n, _)| !released.contains_key(n)) {
            out.push_str(&format!("{number} {checksum}\n"));
        }
        std::fs::write(LIST, out).expect("write the list");
        return;
    }
    assert_eq!(
        through, version,
        "this is a new version: list the migrations it releases (see the top of tests/released_migrations.rs)"
    );
}

#[test]
fn an_edited_a_removed_and_a_backdated_migration_are_each_found() {
    let map = |rows: &[(i64, &str)]| -> BTreeMap<i64, String> {
        rows.iter().map(|(n, c)| (*n, (*c).to_string())).collect()
    };
    let released = map(&[(1, "aa"), (3, "cc")]);
    // The same, and a new one after them.
    assert!(problems(&released, &map(&[(1, "aa"), (3, "cc"), (4, "dd")])).is_empty());
    for (built, word) in [
        (map(&[(1, "ab"), (3, "cc")]), "edited"),
        (map(&[(1, "aa")]), "gone"),
        (map(&[(1, "aa"), (2, "bb"), (3, "cc")]), "numbered before"),
    ] {
        let found = problems(&released, &built);
        assert!(
            found.len() == 1 && found[0].contains(word),
            "{word}: {found:?}"
        );
    }
}
