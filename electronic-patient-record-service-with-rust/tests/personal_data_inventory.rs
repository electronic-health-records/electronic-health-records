//! `governance/personal-data-inventory.csv` classifies EVERY column of the database and stays true
//! to it (idea from the patient-administration-system project). Adding a column without
//! classifying it, or classifying one that does not exist, fails the database test, so personal
//! data cannot arrive by accident. The shape test needs no database.
//!
//! ```text
//! DB_URL=postgres://loco:loco@localhost:5543/electronic_patient_record_test \
//!   cargo test --test main personal_data_inventory:: -- --ignored --test-threads=1
//! ```

use sqlx::PgPool;
use sqlx::Row;
use std::collections::BTreeSet;
use std::path::Path;

const CATEGORIES: [&str; 8] = [
    "identifier",
    "staff-identifier",
    "health",
    "biometric",
    "preference",
    "free-text",
    "staff-trace",
    "none",
];
const RETENTION: [&str; 4] = ["record", "audit", "feed", "transient"];
/// What a research extract may do with a column (RD-5; the steps are in `spec/research-dataset/index.md`):
/// never let it leave, replace it with a research identifier, shift it by the patient's date offset, coarsen it,
/// let it out only through a field-by-field mapping (a JSON body), or release it as it is.
const RESEARCH_RELEASE: [&str; 6] = [
    "exclude",
    "pseudonymise",
    "date-shift",
    "generalise",
    "map",
    "release",
];
/// Categories whose value is about a person directly: none of them may be released, mapped or coarsened, and only a
/// reference to the patient may be pseudonymised.
const NEVER_RELEASED: [&str; 5] = [
    "identifier",
    "staff-identifier",
    "free-text",
    "biometric",
    "staff-trace",
];

fn inventory() -> Vec<[String; 6]> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("governance/personal-data-inventory.csv");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut lines = text.lines();
    assert_eq!(
        lines.next(),
        Some("table,column,category,purpose,retention_class,research_release"),
        "header"
    );
    lines
        .map(|l| {
            let f: Vec<&str> = l.split(',').collect();
            assert_eq!(
                f.len(),
                6,
                "malformed row (no commas in a purpose; every column needs a research release class): {l}"
            );
            std::array::from_fn(|i| f[i].to_string())
        })
        .collect()
}

#[test]
fn inventory_rows_are_well_formed_and_unique() {
    let mut seen = BTreeSet::new();
    for [t, c, cat, purpose, ret, release] in inventory() {
        assert!(
            CATEGORIES.contains(&cat.as_str()),
            "{t}.{c}: unknown category {cat:?}"
        );
        assert!(
            RESEARCH_RELEASE.contains(&release.as_str()),
            "{t}.{c}: unknown or missing research release class {release:?}"
        );
        if NEVER_RELEASED.contains(&cat.as_str()) {
            let patient_reference = cat == "identifier" && c.ends_with("patient_id");
            assert!(
                release == "exclude" || (release == "pseudonymise" && patient_reference),
                "{t}.{c}: a column of category {cat} may not be {release} in a research extract"
            );
        }
        assert!(
            RETENTION.contains(&ret.as_str()),
            "{t}.{c}: unknown retention class {ret:?}"
        );
        assert!(!purpose.trim().is_empty(), "{t}.{c}: no purpose");
        assert!(
            seen.insert((t.clone(), c.clone())),
            "{t}.{c} is listed twice"
        );
    }
    assert!(!seen.is_empty());
}

// A partition of `audit_events` holds the parent's columns, which are classified under the parent (OS-13);
// every column of every other table, and of the parent, must still be listed.
#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn every_database_column_is_classified_and_no_stale_row_remains() {
    let url = std::env::var("DB_URL").expect("DB_URL must be set for --ignored tests");
    let db = PgPool::connect(&url).await.expect("connect");
    electronic_patient_record::MIGRATOR
        .run(&db)
        .await
        .expect("migrate");
    let rows = sqlx::query(
        "SELECT table_name, column_name FROM information_schema.columns \
             WHERE table_schema = 'public' AND table_name NOT LIKE '\\_sqlx%' \
               AND table_name NOT IN (SELECT relname::text FROM pg_class WHERE relispartition)",
    )
    .fetch_all(&db)
    .await
    .unwrap();
    let actual: BTreeSet<(String, String)> = rows
        .iter()
        .map(|r| {
            (
                r.try_get("table_name").unwrap(),
                r.try_get("column_name").unwrap(),
            )
        })
        .collect();
    let listed: BTreeSet<(String, String)> =
        inventory().into_iter().map(|[t, c, ..]| (t, c)).collect();
    let unclassified: Vec<_> = actual.difference(&listed).collect();
    let stale: Vec<_> = listed.difference(&actual).collect();
    assert!(
        unclassified.is_empty(),
        "columns not in governance/personal-data-inventory.csv (classify them): {unclassified:?}"
    );
    assert!(
        stale.is_empty(),
        "inventory rows for columns that no longer exist: {stale:?}"
    );
}
