//! Demo: score NEWS2, or evaluate a rule, from JSON files.

#![forbid(unsafe_code)]
#![deny(
    clippy::arithmetic_side_effects,
    clippy::integer_division,
    clippy::modulo_arithmetic,
    clippy::default_numeric_fallback,
    clippy::as_conversions,
    clippy::cast_lossless,
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::checked_conversions,
    clippy::lossy_float_literal,
    clippy::float_cmp,
    clippy::string_slice,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::allow_attributes,
    clippy::allow_attributes_without_reason
)]

use clinical_decision_support_engine::{news2, rule};

type Outcome = Result<(), Box<dyn std::error::Error>>;

fn main() -> Outcome {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["news2", observations] => {
            let o = serde_json::from_str(&std::fs::read_to_string(observations)?)?;
            println!("{}", serde_json::to_string_pretty(&news2::score(&o))?);
        }
        ["rule", rule, facts] => {
            let rule = rule::Rule::from_json(&std::fs::read_to_string(rule)?)?;
            let facts = serde_json::from_str(&std::fs::read_to_string(facts)?)?;
            println!("{}", serde_json::to_string_pretty(&rule.evaluate(&facts))?);
        }
        _ => {
            eprintln!("usage: clinical-decision-support-engine news2 <observations.json>");
            eprintln!("       clinical-decision-support-engine rule <rule.json> <facts.json>");
            std::process::exit(2);
        }
    }
    Ok(())
}
