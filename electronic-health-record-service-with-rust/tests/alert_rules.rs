//! Alert rules name only figures the service serves (QI-53). `operations/monitoring/alerts.yml` is read as text and
//! every `ehr_…` name in it (with a histogram's `_bucket`, `_sum` or `_count` taken off) must be a name
//! `src/metrics.rs` writes. A renamed or removed figure would otherwise leave an alert that can never fire. What the
//! rules do with the figures is tested by promtool (`operations/monitoring/README.md`), not here. Every alert also needs a
//! section in `operations/monitoring/runbook.md` under its exact name.

use std::collections::BTreeSet;
use std::path::Path;

fn names_in(text: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut rest = text;
    while let Some(at) = rest.find("ehr_") {
        let tail = &rest[at..];
        let end = tail
            .find(|c: char| !(c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'))
            .unwrap_or(tail.len());
        let name = &tail[..end];
        let base = ["_bucket", "_sum", "_count"]
            .iter()
            .find_map(|s| name.strip_suffix(s))
            .unwrap_or(name);
        out.insert(base.to_string());
        rest = &tail[end..];
    }
    out
}

#[test]
fn every_figure_an_alert_names_is_one_the_service_serves() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let rules = std::fs::read_to_string(root.join("../operations/monitoring/alerts.yml")).unwrap();
    let served = std::fs::read_to_string(root.join("src/metrics.rs")).unwrap();
    let named = names_in(&rules);
    assert!(named.len() >= 8, "the census read too little: {named:?}");
    let missing: Vec<_> = named
        .iter()
        .filter(|n| !served.contains(&format!("\"{n}\"")))
        .collect();
    assert!(
        missing.is_empty(),
        "alerts name figures the service does not serve: {missing:?}"
    );
}

/// The alert names in the rules file: each `- alert: Name` line.
fn alerts_in(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|line| line.trim().strip_prefix("- alert:"))
        .map(|name| name.trim().to_string())
        .collect()
}

#[test]
fn every_alert_has_a_runbook_section() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let rules = std::fs::read_to_string(root.join("../operations/monitoring/alerts.yml")).unwrap();
    let runbook =
        std::fs::read_to_string(root.join("../operations/monitoring/runbook.md")).unwrap();
    let alerts = alerts_in(&rules);
    assert!(alerts.len() >= 8, "the census read too little: {alerts:?}");
    let headings: BTreeSet<&str> = runbook
        .lines()
        .filter_map(|line| line.strip_prefix("## "))
        .collect();
    let missing: Vec<_> = alerts
        .iter()
        .filter(|a| !headings.contains(a.as_str()))
        .collect();
    assert!(
        missing.is_empty(),
        "alerts with no section in operations/monitoring/runbook.md: {missing:?}"
    );
}

/// promtool runs the tests; this makes sure that there is one: an alert with none was found on 2026-12-24.
#[test]
fn every_alert_has_a_promtool_test_that_expects_it() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let read = |name: &str| {
        std::fs::read_to_string(root.join("../operations/monitoring").join(name)).unwrap()
    };
    let missing = not_expected(&alerts_in(&read("alerts.yml")), &read("alerts.test.yml"));
    assert!(
        missing.is_empty(),
        "alerts that no case in operations/monitoring/alerts.test.yml expects to fire: {missing:?}"
    );
}

/// The alerts that no case expects to fire. A case that expects silence (`exp_alerts: []`) does not count.
fn not_expected(alerts: &[String], tests: &str) -> Vec<String> {
    let lines: Vec<&str> = tests.lines().map(str::trim).collect();
    let fired: BTreeSet<&str> = lines
        .windows(2)
        .filter(|w| w[1] == "exp_alerts:")
        .filter_map(|w| w[0].strip_prefix("alertname:"))
        .map(str::trim)
        .collect();
    alerts
        .iter()
        .filter(|a| !fired.contains(a.as_str()))
        .cloned()
        .collect()
}

#[test]
fn an_alert_only_tested_for_silence_is_not_tested() {
    let alerts = ["EhrA", "EhrB", "EhrC"].map(String::from);
    let tests = "alertname: EhrA\nexp_alerts:\n- x\nalertname: EhrB\nexp_alerts: []\n";
    assert_eq!(not_expected(&alerts, tests), ["EhrB", "EhrC"]);
}

#[test]
fn the_census_sees_a_figure_that_is_not_served() {
    let named = names_in("expr: increase(ehr_no_such_figure_total[5m]) > 0 and ehr_x_bucket");
    assert!(named.contains("ehr_no_such_figure_total"));
    assert!(named.contains("ehr_x"));
}
