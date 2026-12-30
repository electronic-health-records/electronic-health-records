//! Advisory ignores lapse (OS-12). Every `RUSTSEC` ignore in a `deny.toml` must carry
//! `expires YYYY-MM-DD` on its line or in the comment directly above it; the test fails when a date is missing, has passed, or is more
//! than about six months ahead. An ignore is a decision to carry a known advisory; this makes the
//! decision be taken again on a date instead of being forgotten. It reads comments, so it proves a
//! date is written, not that the reason beside it is right.

use std::{fs, path::Path, time::SystemTime};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const FILES: [&str; 63] = [
    "deny.toml",
    "fuzz/deny.toml",
    "../electronic-health-record-matcher-with-rust/deny.toml",
    "../electronic-health-record-matcher-with-rust/fuzz/deny.toml",
    "../modules/revenue-cycle-management-service/revenue-cycle-management/deny.toml",
    "../modules/revenue-cycle-management-service/revenue-cycle-management-service-with-rust/deny.toml",
    "../modules/clinical-decision-support/clinical-decision-support-news2-with-rust/deny.toml",
    "../modules/clinical-decision-support/clinical-decision-support-engine-with-rust/deny.toml",
    "../modules/clinical-decision-support/clinical-decision-support-service-with-rust/deny.toml",
    "../modules/patient-administration-system/deny.toml",
    "../modules/intensive-care-unit/intensive-care-unit-scores-with-rust/deny.toml",
    "../modules/intensive-care-unit/intensive-care-unit-service-with-rust/deny.toml",
    "../modules/laboratory/laboratory-results-with-rust/deny.toml",
    "../modules/pharmacy/pharmacy-safety-with-rust/deny.toml",
    "../modules/emergency-department/emergency-flow-with-rust/deny.toml",
    "../modules/operating-theatre/theatre-safety-with-rust/deny.toml",
    "../modules/maternity-neonatal/maternity-observations-with-rust/deny.toml",
    "../modules/paediatrics/paediatrics-safety-with-rust/deny.toml",
    "../modules/task-management/ward-tasks-with-rust/deny.toml",
    "../modules/patient-flow/patient-flow-with-rust/deny.toml",
    "../modules/vaccinations/vaccination-safety-with-rust/deny.toml",
    "../modules/nutrition/nutrition-safety-with-rust/deny.toml",
    "../modules/oncology/oncology-safety-with-rust/deny.toml",
    "../modules/histology/histology-tracking-with-rust/deny.toml",
    "../modules/pathology/pathology-reports-with-rust/deny.toml",
    "../modules/gerontology/gerontology-assessment-with-rust/deny.toml",
    "../modules/psychology/psychology-measures-with-rust/deny.toml",
    "../modules/radiology/radiology-safety-with-rust/deny.toml",
    "../modules/neurology/neurology-safety-with-rust/deny.toml",
    "../modules/virology/virology-results-with-rust/deny.toml",
    "../modules/haematology/haematology-safety-with-rust/deny.toml",
    "../modules/gynaecology/gynaecology-safety-with-rust/deny.toml",
    "../modules/urology/urology-safety-with-rust/deny.toml",
    "../modules/nephrology/nephrology-safety-with-rust/deny.toml",
    "../modules/physiology/physiology-measures-with-rust/deny.toml",
    "../modules/kinesiology/kinesiology-measures-with-rust/deny.toml",
    "../modules/immunology/immunology-safety-with-rust/deny.toml",
    "../modules/dermatology/dermatology-safety-with-rust/deny.toml",
    "../modules/ophthalmology/ophthalmology-safety-with-rust/deny.toml",
    "../modules/gastroenterology/gastroenterology-safety-with-rust/deny.toml",
    "../modules/cardiology/cardiology-safety-with-rust/deny.toml",
    "../modules/endocrinology/endocrinology-safety-with-rust/deny.toml",
    "../modules/otolaryngology/otolaryngology-safety-with-rust/deny.toml",
    "../modules/neonatology/neonatology-safety-with-rust/deny.toml",
    "../modules/rheumatology/rheumatology-safety-with-rust/deny.toml",
    "../modules/anaesthetics/anaesthetics-safety-with-rust/deny.toml",
    "../modules/obstetrics/obstetrics-safety-with-rust/deny.toml",
    "../modules/geriatrics/geriatrics-safety-with-rust/deny.toml",
    "../modules/physical-therapy/physical-therapy-safety-with-rust/deny.toml",
    "../modules/hormone-therapy/hormone-therapy-safety-with-rust/deny.toml",
    "../modules/occupational-therapy/occupational-therapy-safety-with-rust/deny.toml",
    "../modules/speech-therapy/speech-therapy-safety-with-rust/deny.toml",
    "../modules/respiratory-therapy/respiratory-therapy-safety-with-rust/deny.toml",
    "../modules/cognitive-behaviour-therapy/cognitive-behaviour-therapy-safety-with-rust/deny.toml",
    "../modules/chemotherapy/chemotherapy-safety-with-rust/deny.toml",
    "../modules/radiotherapy/radiotherapy-safety-with-rust/deny.toml",
    "../modules/immunotherapy/immunotherapy-safety-with-rust/deny.toml",
    "../modules/acupuncture/acupuncture-safety-with-rust/deny.toml",
    "../modules/care-pathway/care-pathway-matcher-with-rust/deny.toml",
    "../modules/care-pathway/care-pathway-service-with-rust/deny.toml",
    "../modules/care-pathway/entity-ref-with-rust/deny.toml",
    "../modules/care-pathway/integrity-mac-with-rust/deny.toml",
    "../modules/care-pathway/authentication-verifier-with-rust/deny.toml",
];
const MAX_DAYS_AHEAD: i64 = 190;

/// Days since 1970-01-01 for a civil date (Howard Hinnant's algorithm).
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn today() -> i64 {
    let secs = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .expect("clock after 1970")
        .as_secs();
    i64::try_from(secs / 86_400).expect("fits")
}

/// `expires YYYY-MM-DD` in `line`, as days since the epoch.
fn expiry(line: &str) -> Option<i64> {
    let rest = line.split("expires ").nth(1)?;
    let date = rest.get(..10)?;
    let mut parts = date.split('-');
    let y: i64 = parts.next()?.parse().ok()?;
    let m: i64 = parts.next()?.parse().ok()?;
    let d: i64 = parts.next()?.parse().ok()?;
    ((1..=12).contains(&m) && (1..=31).contains(&d)).then(|| days_from_civil(y, m, d))
}

/// Every entry of the `ignore = [ ... ]` list, whatever its form (a quoted id, or a table with an `id`), each with the
/// comment lines directly above it. An entry is any line of the list that is not a comment, so a form this test has not
/// met is checked, not passed over.
fn ignores(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut inside = false;
    let mut above = String::new();
    for line in text.lines().map(str::trim) {
        if !inside {
            let Some(rest) = line.strip_prefix("ignore = [") else {
                continue;
            };
            // A list written on one line has no room for a date: it is one entry, and fails unless it is empty.
            match rest.split_once(']') {
                Some((entries, _)) if !entries.trim().is_empty() => out.push(line.to_string()),
                Some(_) => {}
                None => inside = true,
            }
        } else if line.starts_with(']') {
            inside = false;
        } else if line.starts_with('#') {
            above.push_str(line);
            above.push(' ');
        } else if !line.is_empty() {
            // The entry first, so that a problem names it before its comment.
            out.push(format!("{line} {}", std::mem::take(&mut above)));
        }
    }
    out
}

fn problems(text: &str, today: i64) -> Vec<String> {
    ignores(text)
        .into_iter()
        .filter_map(|line| match expiry(&line) {
            None => Some(format!("no `expires YYYY-MM-DD`: {}", line.trim())),
            Some(d) if d < today => Some(format!("expired: {}", line.trim())),
            Some(d) if d > today + MAX_DAYS_AHEAD => {
                Some(format!("expires too far ahead: {}", line.trim()))
            }
            Some(_) => None,
        })
        .collect()
}

#[test]
fn every_advisory_ignore_has_a_live_expiry() {
    let mut all = Vec::new();
    for file in FILES {
        let text = fs::read_to_string(Path::new(ROOT).join(file)).expect("deny.toml readable");
        for p in problems(&text, today()) {
            all.push(format!("{file}: {p}"));
        }
    }
    assert!(all.is_empty(), "{}", all.join("\n"));
}

#[test]
fn the_check_catches_a_missing_a_past_and_a_far_date() {
    let now = days_from_civil(2026, 10, 30);
    let text = r#"
ignore = [
    "RUSTSEC-2000-0001", # no date here
    "RUSTSEC-2000-0002", # expires 2026-10-29
    "RUSTSEC-2000-0003", # expires 2030-01-01
    "RUSTSEC-2000-0004", # fine; expires 2027-01-30
    "RUSTSEC-2000-0005", # expires 2026-13-40
]
"#;
    let p = problems(text, now);
    assert_eq!(p.len(), 4, "{p:?}");
    assert!(p[0].starts_with("no `expires") && p[0].contains("0001"));
    assert!(p[1].starts_with("expired") && p[1].contains("0002"));
    assert!(p[2].starts_with("expires too far") && p[2].contains("0003"));
    assert!(
        p[3].starts_with("no `expires") && p[3].contains("0005"),
        "a bad date is a missing date"
    );
}

/// The form `deny.toml` uses since 2026-11: a table with an `id`, and the date in the comment above. Until 2026-12-18
/// this test read only quoted ids, so it checked none of them.
#[test]
fn a_table_entry_is_checked_with_the_comment_above_it_and_no_other() {
    let now = days_from_civil(2026, 10, 30);
    let text = r#"
# Write it as `expires 2027-01-01`.
ignore = [
    # a reason. expires 2027-01-30
    { id = "RUSTSEC-2000-0001", reason = "fine" },
    { id = "RUSTSEC-2000-0002", reason = "the date above is another's" },
    # a reason. expires 2026-10-29
    { id = "RUSTSEC-2000-0003", reason = "past" },
    { crate = "a@1.0.0", reason = "a yanked crate, with no date" },
]
"#;
    let p = problems(text, now);
    assert_eq!(p.len(), 3, "{p:?}");
    assert!(p[0].starts_with("no `expires") && p[0].contains("0002"));
    assert!(p[1].starts_with("expired") && p[1].contains("0003"));
    assert!(p[2].starts_with("no `expires") && p[2].contains("a@1.0.0"));
    assert_eq!(problems("ignore = []", now).len(), 0);
    assert_eq!(problems("ignore = [\"RUSTSEC-2000-0001\"]", now).len(), 1);
}

#[test]
fn the_calendar_arithmetic_is_right() {
    assert_eq!(days_from_civil(1970, 1, 1), 0);
    assert_eq!(days_from_civil(2000, 3, 1), 11_017);
    assert_eq!(
        days_from_civil(2026, 10, 30) - days_from_civil(2026, 10, 29),
        1
    );
    assert_eq!(
        days_from_civil(2028, 3, 1) - days_from_civil(2028, 2, 28),
        2,
        "2028 is a leap year"
    );
}
