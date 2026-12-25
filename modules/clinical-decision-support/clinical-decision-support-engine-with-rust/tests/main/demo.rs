//! The demo program: each command reads its files and prints an answer, and anything else prints how to use it.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn run(args: &[&Path]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_clinical-decision-support-engine"))
        .args(args)
        .output()
        .unwrap()
}

fn saved(name: &str, json: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::write(&path, json).unwrap();
    path
}

fn printed(out: &Output) -> serde_json::Value {
    assert!(out.status.success(), "{out:?}");
    serde_json::from_slice(&out.stdout).unwrap()
}

#[test]
fn news2_scores_the_observations_in_a_file() {
    let file = saved(
        "observations.json",
        r#"{"age_years": 40, "pregnant": false, "respiration_rate": 25.0}"#,
    );
    let answer = printed(&run(&[Path::new("news2"), &file]));
    let parameters = answer["parameters"].as_array().unwrap();
    let rate = parameters
        .iter()
        .find(|p| p["parameter"] == "respiration rate")
        .unwrap();
    assert_eq!(rate["score"], 3);
}

#[test]
fn rule_evaluates_a_rule_on_the_facts_in_a_file() {
    let rule = Path::new(env!("CARGO_MANIFEST_DIR")).join("../knowledge/example-analyte.json");
    let facts = saved("facts.json", r#"{"example-exemption": {"flag": true}}"#);
    let answer = printed(&run(&[Path::new("rule"), &rule, &facts]));
    assert_eq!(answer["fires"], false);
}

#[test]
fn anything_else_says_how_to_use_it_and_fails() {
    let out = run(&[Path::new("news2")]);
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("usage:"));
}
