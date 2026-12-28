//! The metric registry (AN-4): one TOML file per metric, in `metrics/` beside this file, with every field
//! `spec/analytics/index.md` lists. [`parse`] refuses an entry that lacks any field, naming each one missing, so a
//! report runner (AN-5, not built) can never show a number whose meaning, owner, disclosure rule or age limit is
//! unknown (rule 4). A speed or volume metric must name its balancing metric (PM-5).
//!
//! [`check_registry`] holds the registry together: ids match file names, none repeats, and every balancing metric
//! named exists.
//!
//! **The entries are drafts by an AI coding agent.** No named owner has approved them; their `review_status` says
//! so, and a `reviewed` status needs who and when.

use serde::Deserialize;

/// The kinds of metric. A `speed` or `volume` metric needs a balancing metric.
pub const KINDS: [&str; 4] = ["speed", "volume", "quality", "safety"];

/// Where a metric's time comes from.
pub const TIME_BASES: [&str; 2] = ["recorded_at", "event_time"];

/// The review states.
pub const REVIEW_STATES: [&str; 3] = ["draft", "reviewed", "retired"];

/// A metric as written in its file. Every field is optional here only so that [`parse`] can name all that are
/// missing at once; a [`Metric`] it returns has them all.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    id: Option<String>,
    version: Option<u32>,
    kind: Option<String>,
    owner: Option<String>,
    definition: Option<String>,
    numerator: Option<String>,
    denominator: Option<String>,
    time_basis: Option<String>,
    source: Option<Vec<String>>,
    absent: Option<String>,
    min_cell: Option<u32>,
    rounding: Option<u32>,
    max_age: Option<String>,
    balancing: Option<String>,
    review_status: Option<Review>,
}

/// Who reviewed a metric version, and when.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Review {
    /// `draft`, `reviewed` or `retired`.
    pub status: String,
    /// Who reviewed it: required for `reviewed`.
    #[serde(default)]
    pub by: Option<String>,
    /// When, as a date: required for `reviewed`.
    #[serde(default)]
    pub on: Option<String>,
}

/// A metric with every field present.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Metric {
    /// Stable name.
    pub id: String,
    /// A change of meaning is a new version.
    pub version: u32,
    /// One of [`KINDS`].
    pub kind: String,
    /// A named role who approves each version.
    pub owner: String,
    /// A plain-English sentence a manager can check.
    pub definition: String,
    /// Which records are counted.
    pub numerator: String,
    /// What they are counted against; `none` for a plain count.
    pub denominator: String,
    /// One of [`TIME_BASES`].
    pub time_basis: String,
    /// Tables or views, each with its version.
    pub source: Vec<String>,
    /// What is shown when the source is missing or empty: a reason, never zero.
    pub absent: String,
    /// Counts from 1 to this less one are withheld.
    pub min_cell: u32,
    /// Shown counts are rounded to a multiple of this.
    pub rounding: u32,
    /// How old the data may be, in hours, before the number is shown as stale.
    pub max_age_hours: u32,
    /// The paired safety measure's id; `none` only for a quality or safety metric.
    pub balancing: String,
    /// Its review.
    pub review: Review,
}

/// Parse one metric file. Refuses, naming every problem: a missing field, an unknown kind, time basis or review
/// state, a speed or volume metric without a balancing metric, a `reviewed` status without who and when, a zero
/// version, minimum cell or rounding, an empty source list, and a `max_age` that is not hours (`24h`) or days
/// (`7d`).
///
/// # Errors
///
/// Every problem found, as text.
pub fn parse(text: &str) -> Result<Metric, Vec<String>> {
    let e: Entry = toml::from_str(text).map_err(|e| vec![e.to_string()])?;
    let mut problems = Vec::new();
    let mut need = |name: &str, present: bool| {
        if !present {
            problems.push(format!("missing field {name}"));
        }
    };
    need("id", e.id.as_deref().is_some_and(|s| !s.trim().is_empty()));
    need("version", e.version.is_some());
    need("kind", e.kind.is_some());
    need(
        "owner",
        e.owner.as_deref().is_some_and(|s| !s.trim().is_empty()),
    );
    need(
        "definition",
        e.definition
            .as_deref()
            .is_some_and(|s| !s.trim().is_empty()),
    );
    need(
        "numerator",
        e.numerator.as_deref().is_some_and(|s| !s.trim().is_empty()),
    );
    need(
        "denominator",
        e.denominator
            .as_deref()
            .is_some_and(|s| !s.trim().is_empty()),
    );
    need("time_basis", e.time_basis.is_some());
    need("source", e.source.is_some());
    need(
        "absent",
        e.absent.as_deref().is_some_and(|s| !s.trim().is_empty()),
    );
    need("min_cell", e.min_cell.is_some());
    need("rounding", e.rounding.is_some());
    need("max_age", e.max_age.is_some());
    need(
        "balancing",
        e.balancing.as_deref().is_some_and(|s| !s.trim().is_empty()),
    );
    need("review_status", e.review_status.is_some());
    if let Some(k) = &e.kind
        && !KINDS.contains(&k.as_str())
    {
        problems.push(format!("kind {k:?} is not one of {KINDS:?}"));
    }
    if let (Some(k), Some(b)) = (&e.kind, &e.balancing)
        && (k == "speed" || k == "volume")
        && b.trim() == "none"
    {
        problems.push(format!("a {k} metric needs a balancing metric, not none"));
    }
    if let Some(t) = &e.time_basis
        && !TIME_BASES.contains(&t.as_str())
    {
        problems.push(format!("time_basis {t:?} is not one of {TIME_BASES:?}"));
    }
    if e.version == Some(0) {
        problems.push("version must be 1 or more".into());
    }
    if e.min_cell == Some(0) {
        problems.push("min_cell must be 1 or more".into());
    }
    if e.rounding == Some(0) {
        problems.push("rounding must be 1 or more".into());
    }
    if e.source.as_ref().is_some_and(Vec::is_empty) {
        problems.push("source names no table or view".into());
    }
    let max_age_hours = e.max_age.as_deref().and_then(hours);
    if e.max_age.is_some() && max_age_hours.is_none() {
        problems.push("max_age must be hours or days, such as 24h or 7d".into());
    }
    if let Some(r) = &e.review_status {
        if !REVIEW_STATES.contains(&r.status.as_str()) {
            problems.push(format!(
                "review_status {:?} is not one of {REVIEW_STATES:?}",
                r.status
            ));
        }
        if r.status == "reviewed" && (r.by.is_none() || r.on.is_none()) {
            problems.push("a reviewed metric says who reviewed it (by) and when (on)".into());
        }
    }
    if !problems.is_empty() {
        return Err(problems);
    }
    match (e, max_age_hours) {
        (
            Entry {
                id: Some(id),
                version: Some(version),
                kind: Some(kind),
                owner: Some(owner),
                definition: Some(definition),
                numerator: Some(numerator),
                denominator: Some(denominator),
                time_basis: Some(time_basis),
                source: Some(source),
                absent: Some(absent),
                min_cell: Some(min_cell),
                rounding: Some(rounding),
                max_age: Some(_),
                balancing: Some(balancing),
                review_status: Some(review),
            },
            Some(max_age_hours),
        ) => Ok(Metric {
            id,
            version,
            kind,
            owner,
            definition,
            numerator,
            denominator,
            time_basis,
            source,
            absent,
            min_cell,
            rounding,
            max_age_hours,
            balancing,
            review,
        }),
        _ => Err(vec!["a field was checked present and then missing".into()]),
    }
}

/// `24h` or `7d` as hours.
fn hours(text: &str) -> Option<u32> {
    let t = text.trim();
    let (n, per) = match t.strip_suffix('h') {
        Some(n) => (n, 1),
        None => (t.strip_suffix('d')?, 24),
    };
    n.parse::<u32>().ok().filter(|n| *n > 0)?.checked_mul(per)
}

/// The registry's files, by name, as shipped with this crate.
pub const FILES: [(&str, &str); 4] = [
    (
        "referral-acknowledgement-time.toml",
        include_str!("metrics/referral-acknowledgement-time.toml"),
    ),
    (
        "referral-unacknowledged-open.toml",
        include_str!("metrics/referral-unacknowledged-open.toml"),
    ),
    (
        "result-signoff-delay.toml",
        include_str!("metrics/result-signoff-delay.toml"),
    ),
    (
        "unsigned-results-by-age-band.toml",
        include_str!("metrics/unsigned-results-by-age-band.toml"),
    ),
];

/// Check the registry as a whole: each file parses, its id is its file name, no id is used twice, and every
/// balancing metric named (other than `none`) is itself in the registry, so a speed or volume figure is never shown
/// without its safety pair existing.
///
/// # Errors
///
/// Every problem found, each naming its file.
pub fn check_registry(files: &[(&str, &str)]) -> Result<Vec<Metric>, Vec<String>> {
    let mut problems = Vec::new();
    let mut metrics = Vec::new();
    for (name, text) in files {
        match parse(text) {
            Ok(m) => {
                if format!("{}.toml", m.id) != *name {
                    problems.push(format!("{name}: id {} is not the file name", m.id));
                }
                if metrics.iter().any(|o: &Metric| o.id == m.id) {
                    problems.push(format!("{name}: id {} is used twice", m.id));
                }
                metrics.push(m);
            }
            Err(e) => problems.extend(e.into_iter().map(|p| format!("{name}: {p}"))),
        }
    }
    for m in &metrics {
        if m.balancing != "none" && !metrics.iter().any(|o| o.id == m.balancing) {
            problems.push(format!(
                "{}: balancing metric {} is not in the registry",
                m.id, m.balancing
            ));
        }
    }
    if problems.is_empty() {
        Ok(metrics)
    } else {
        Err(problems)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIELDS: [&str; 15] = [
        "id",
        "version",
        "kind",
        "owner",
        "definition",
        "numerator",
        "denominator",
        "time_basis",
        "source",
        "absent",
        "min_cell",
        "rounding",
        "max_age",
        "balancing",
        "review_status",
    ];

    #[test]
    fn every_entry_parses_and_is_a_draft_with_a_balancing_metric() {
        let metrics = check_registry(&FILES).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(metrics.len(), FILES.len());
        for m in metrics {
            assert_eq!(m.review.status, "draft", "{}: nobody has reviewed it", m.id);
            assert_ne!(m.balancing, "none", "{}", m.id);
            assert!(m.min_cell > 1, "{}", m.id);
        }
    }

    #[test]
    fn a_balancing_metric_missing_from_the_registry_is_refused() {
        let without_pair: Vec<(&str, &str)> = FILES
            .iter()
            .copied()
            .filter(|(n, _)| *n != "referral-unacknowledged-open.toml")
            .collect();
        let problems = check_registry(&without_pair).unwrap_err();
        assert_eq!(
            problems,
            [
                "referral-acknowledgement-time: balancing metric referral-unacknowledged-open is not in the registry"
            ]
        );
        let twice = [FILES[0], FILES[0]];
        assert!(
            check_registry(&twice)
                .unwrap_err()
                .iter()
                .any(|p| p.contains("used twice"))
        );
        let misnamed = [("other.toml", FILES[0].1)];
        assert!(check_registry(&misnamed).unwrap_err()[0].contains("is not the file name"));
    }

    /// The registry directory holds exactly the files [`FILES`] ships.
    #[test]
    fn every_file_in_the_directory_is_shipped() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/metrics");
        let mut on_disk: Vec<String> = std::fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        on_disk.sort();
        let mut shipped: Vec<String> = FILES.iter().map(|(n, _)| (*n).to_string()).collect();
        shipped.sort();
        assert_eq!(on_disk, shipped);
    }

    /// Rule 4: each field, removed, is refused by name.
    #[test]
    fn an_entry_missing_any_field_is_refused_naming_it() {
        let text = FILES[0].1;
        for field in FIELDS {
            let without: String = if field == "review_status" {
                text.split("[review_status]").next().unwrap().to_string()
            } else {
                text.lines()
                    .filter(|l| !l.starts_with(&format!("{field} =")))
                    .collect::<Vec<_>>()
                    .join("\n")
            };
            let problems = parse(&without).expect_err(field);
            assert!(
                problems.contains(&format!("missing field {field}")),
                "{field}: {problems:?}"
            );
        }
    }

    #[test]
    fn a_speed_metric_without_a_balance_and_a_review_without_a_reviewer_are_refused() {
        let text = FILES[0].1;
        let unbalanced = text
            .lines()
            .map(|l| {
                if l.starts_with("balancing =") {
                    "balancing = \"none\""
                } else {
                    l
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        assert!(parse(&unbalanced).unwrap_err()[0].contains("needs a balancing metric"));
        let reviewed = text.replace("status = \"draft\"", "status = \"reviewed\"");
        assert!(parse(&reviewed).unwrap_err()[0].contains("who reviewed it"));
        let bad_age = text
            .lines()
            .map(|l| {
                if l.starts_with("max_age =") {
                    "max_age = \"soon\""
                } else {
                    l
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        assert!(parse(&bad_age).unwrap_err()[0].contains("max_age"));
        assert!(parse("nonsense = 1").is_err(), "an unknown field");
    }

    /// Each field that is there and wrong is named, by file, and the entry is refused.
    #[test]
    fn a_field_with_a_value_it_cannot_have_is_refused() {
        let (name, good) = FILES[0];
        let with = |field: &str, value: &str| -> String {
            good.lines()
                .map(|l| {
                    if l.split('=').next().is_some_and(|k| k.trim() == field) {
                        format!("{field} = {value}")
                    } else {
                        l.to_string()
                    }
                })
                .collect::<Vec<_>>()
                .join("\n")
        };
        for (field, value, why) in [
            ("kind", "\"guess\"", "is not one of"),
            ("time_basis", "\"someday\"", "is not one of"),
            ("version", "0", "version must be 1 or more"),
            ("min_cell", "0", "min_cell must be 1 or more"),
            ("rounding", "0", "rounding must be 1 or more"),
            ("source", "[]", "names no table or view"),
            ("status", "\"fine\"", "is not one of"),
            ("status", "\"reviewed\"", "says who reviewed it"),
        ] {
            let text = with(field, value);
            assert_ne!(text, good, "{field} is on a line of its own");
            let problems = check_registry(&[(name, &text)]).unwrap_err();
            assert!(
                problems
                    .iter()
                    .any(|p| p.starts_with(name) && p.contains(why)),
                "{field} = {value}: {problems:?}"
            );
        }
    }

    #[test]
    fn a_speed_or_volume_metric_and_a_reviewed_one_say_what_they_must() {
        // The first shipped file, with its own line for one key swapped.
        let with = |key: &str, line: &str| {
            let text: Vec<&str> = FILES[0]
                .1
                .lines()
                .map(|l| {
                    if l.starts_with(&format!("{key} ")) {
                        line
                    } else {
                        l
                    }
                })
                .collect();
            parse(&text.join("\n")).unwrap_err()
        };
        for kind in ["speed", "volume"] {
            let text = FILES[0]
                .1
                .replace("balancing = ", "balancing = \"none\" # ");
            let text: Vec<String> = text
                .lines()
                .map(|l| {
                    if l.starts_with("kind ") {
                        format!("kind = \"{kind}\"")
                    } else {
                        l.to_string()
                    }
                })
                .collect();
            assert_eq!(
                parse(&text.join("\n")).unwrap_err(),
                [format!(
                    "a {kind} metric needs a balancing metric, not none"
                )]
            );
        }
        let half = ["a reviewed metric says who reviewed it (by) and when (on)"];
        for one_of_the_two in ["by = \"Dr A\"", "on = \"2026-12-01\""] {
            let review = format!("status = \"reviewed\"\n{one_of_the_two}");
            assert_eq!(with("status", &review), half);
        }
        assert_eq!(
            with("max_age", r#"max_age = "0h""#),
            ["max_age must be hours or days, such as 24h or 7d"]
        );
    }
}
