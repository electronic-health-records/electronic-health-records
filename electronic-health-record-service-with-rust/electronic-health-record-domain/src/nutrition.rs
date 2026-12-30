//! Nutrition assessments (EM-3, in part): what somebody weighed, measured, saw and judged about a person's nutrition on one
//! day, and what the published GLIM criteria say of it.
//!
//! What nobody looked at is `not-assessed` and never "no"; a weight or a height that is not there has a reason. The criteria
//! and their figures are the nutrition module's (`nutrition_safety`), copied from the report that it names, for adults only and
//! **reviewed by no clinician**. "Met" is what the criteria say of what was recorded. **It is not a diagnosis.**
//!
//! No screening tool is here. The name of the one that was used, and its result, are kept in the words of whoever used it.

use crate::observations;
use nutrition_safety::content;
use nutrition_safety::criteria::{self, Findings, Met, Outcome as Criterion, Stage};
use nutrition_safety::weight::{self, Change};
use serde::{Deserialize, Serialize};

pub use nutrition_safety::content::{GLIM_INFLAMMATION, GLIM_MUSCLE, GLIM_REDUCED_INTAKE};

/// The longest text of one field.
pub const TEXT_LIMIT: usize = 500;

/// A change in weight above this percent, either way, is something to check and not a change to act on. **This is ours**, to
/// catch a mistyped weight or the wrong unit; it is from no document.
pub const LARGEST_CHANGE_PERCENT: f64 = 60.0;

/// How a weight was got.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum How {
    /// On a scale.
    Measured,
    /// Estimated, or as the person told it.
    Estimated,
    /// Not recorded. It is treated as an estimate.
    NotRecorded,
}

impl How {
    /// Every word.
    pub const ALL: [How; 3] = [How::Measured, How::Estimated, How::NotRecorded];
}

/// Muscle, as somebody judged or measured it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Muscle {
    /// Nobody looked.
    NotAssessed,
    /// Not reduced.
    NotReduced,
    /// A mild to moderate deficit.
    MildToModerate,
    /// A severe deficit.
    Severe,
}

impl Muscle {
    /// Every word.
    pub const ALL: [Muscle; 4] = [
        Muscle::NotAssessed,
        Muscle::NotReduced,
        Muscle::MildToModerate,
        Muscle::Severe,
    ];
}

/// Looked at, or not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Seen {
    /// Nobody looked, or nobody could tell.
    NotAssessed,
    /// It is not there.
    No,
    /// It is there.
    Yes,
}

impl Seen {
    /// Every word.
    pub const ALL: [Seen; 3] = [Seen::NotAssessed, Seen::No, Seen::Yes];
}

/// Which body mass index figures apply. The person who assesses says; it is never guessed from anything on the record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Reference {
    /// The general figures.
    General,
    /// The figures that the report gives for Asia.
    Asia,
}

impl Reference {
    /// Every word.
    pub const ALL: [Reference; 2] = [Reference::General, Reference::Asia];
}

/// What a screening tool found.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Found {
    /// At risk, by the tool.
    AtRisk,
    /// Not at risk, by the tool.
    NotAtRisk,
    /// The result does not say, or could not be worked out.
    NotKnown,
}

impl Found {
    /// Every word.
    pub const ALL: [Found; 3] = [Found::AtRisk, Found::NotAtRisk, Found::NotKnown];
}

/// Whether the entry stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Status {
    /// It stands.
    Recorded,
    /// It was a mistake. It stays, and counts for nothing.
    EnteredInError,
}

impl Status {
    /// Every status.
    pub const ALL: [Status; 2] = [Status::Recorded, Status::EnteredInError];

    /// The word, as stored.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Recorded => "recorded",
            Status::EnteredInError => "entered-in-error",
        }
    }

    /// The status with this word.
    #[must_use]
    pub fn parse(word: &str) -> Option<Status> {
        Status::ALL.into_iter().find(|s| s.as_str() == word)
    }
}

/// A weight from before.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Earlier {
    /// Kilograms.
    pub kg: f64,
    /// The day, `YYYY-MM-DD`, before the day of the assessment.
    pub on: String,
    /// How it was got.
    pub how: How,
}

/// A screening tool that somebody used elsewhere, in their words.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Screening {
    /// Its name and version.
    pub tool: String,
    /// Its result, as it was given.
    pub result: String,
    /// What that result means, by the tool.
    pub found: Found,
}

/// One assessment on one day.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NutritionRecord {
    /// The day, `YYYY-MM-DD`.
    pub assessed_on: String,
    /// Kilograms.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weight_kg: Option<f64>,
    /// How the weight was got. Required with a weight.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weight_how: Option<How>,
    /// Why there is no weight.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weight_not_known_because: Option<String>,
    /// Centimetres.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height_cm: Option<f64>,
    /// Why there is no height.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height_not_known_because: Option<String>,
    /// A weight from before. Without one, a loss of weight cannot be told.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub earlier: Option<Earlier>,
    /// Which body mass index figures apply. Without it, a low index cannot be told.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference: Option<Reference>,
    /// Muscle.
    pub muscle: Muscle,
    /// Eating or absorbing less, as the report describes it.
    pub reduced_intake: Seen,
    /// Inflammation from a disease or an injury, as the report describes it.
    pub inflammation: Seen,
    /// A screening tool that was used.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub screening: Option<Screening>,
    /// Anything else.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Whether it stands.
    pub status: Status,
}

/// The range that the vital signs take for a LOINC code: a weight or a height outside it is refused there and here.
fn range(loinc: &str) -> (f64, f64) {
    observations::supported(loinc).map_or((f64::NAN, f64::NAN), |s| (s.min, s.max))
}

/// The LOINC code of a body weight, whose range the vital signs hold.
const WEIGHT: &str = "29463-7";
/// The LOINC code of a body height.
const HEIGHT: &str = "8302-2";

fn in_range(out: &mut Vec<String>, what: &str, value: f64, loinc: &str) {
    let (min, max) = range(loinc);
    // Written so that a value that is not a number is outside.
    if !(value >= min && value <= max) {
        out.push(format!("{what} must be from {min} to {max}"));
    }
}

fn words(out: &mut Vec<String>, what: &str, value: Option<&String>) {
    let Some(value) = value else { return };
    if value.trim().is_empty() {
        out.push(format!("{what} must not be blank"));
    } else if value.chars().count() > TEXT_LIMIT {
        out.push(format!("{what} must be up to {TEXT_LIMIT} characters"));
    }
}

fn one_of(out: &mut Vec<String>, what: &str, value: bool, because: bool) {
    match (value, because) {
        (true, true) => out.push(format!("{what}: give it, or why it is not known, not both")),
        (false, false) => out.push(format!("{what}, or why it is not known, is required")),
        _ => {}
    }
}

/// What is wrong with an entry, as sentences that name a field and never quote it. `today` is the site's day.
#[must_use]
pub fn validate(r: &NutritionRecord, today: jiff::civil::Date) -> Vec<String> {
    let mut out = Vec::new();
    let screening = r.screening.as_ref();
    for (what, value) in [
        (
            "weight_not_known_because",
            r.weight_not_known_because.as_ref(),
        ),
        (
            "height_not_known_because",
            r.height_not_known_because.as_ref(),
        ),
        ("screening.tool", screening.map(|s| &s.tool)),
        ("screening.result", screening.map(|s| &s.result)),
        ("note", r.note.as_ref()),
    ] {
        words(&mut out, what, value);
    }
    let assessed = crate::clock::parse_day(&r.assessed_on);
    match assessed {
        None => out.push("assessed_on must be a YYYY-MM-DD day".into()),
        Some(d) if d > today => out.push("assessed_on must not be in the future".into()),
        Some(_) => {}
    }
    one_of(
        &mut out,
        "weight_kg",
        r.weight_kg.is_some(),
        r.weight_not_known_because.is_some(),
    );
    one_of(
        &mut out,
        "height_cm",
        r.height_cm.is_some(),
        r.height_not_known_because.is_some(),
    );
    if r.weight_kg.is_some() != r.weight_how.is_some() {
        out.push("weight_how is required with a weight, and only then".into());
    }
    if let Some(kg) = r.weight_kg {
        in_range(&mut out, "weight_kg", kg, WEIGHT);
    }
    if let Some(cm) = r.height_cm {
        in_range(&mut out, "height_cm", cm, HEIGHT);
    }
    if let Some(earlier) = &r.earlier {
        in_range(&mut out, "earlier.kg", earlier.kg, WEIGHT);
        match crate::clock::parse_day(&earlier.on) {
            None => out.push("earlier.on must be a YYYY-MM-DD day".into()),
            Some(d) if assessed.is_some_and(|a| d >= a) => {
                out.push("earlier.on must be before assessed_on".into());
            }
            Some(_) => {}
        }
    }
    out
}

/// What a list amounts to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Summary {
    /// `not-recorded` when nothing stands. It is never "well nourished".
    pub state: &'static str,
    /// Assessments that stand.
    pub assessments: usize,
}

/// What the entries that stand amount to.
#[must_use]
pub fn summarise<'a>(all: impl Iterator<Item = &'a NutritionRecord>) -> Summary {
    let assessments = all.filter(|r| r.status == Status::Recorded).count();
    Summary {
        state: if assessments == 0 {
            "not-recorded"
        } else {
            "recorded"
        },
        assessments,
    }
}

/// Where the criteria are from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Source {
    /// The document.
    pub title: &'static str,
    /// Where it was read.
    pub url: &'static str,
    /// The day it was read.
    pub read_on: &'static str,
    /// The acknowledgement that its licence asks for.
    pub licence: &'static str,
    /// The clinician who reviewed the copying. Nobody has.
    pub reviewed_by: Option<&'static str>,
    /// The youngest age in years that it is for.
    pub from_age_years: i64,
}

/// Where the criteria are from.
#[must_use]
pub fn source() -> Source {
    Source {
        title: content::GLIM_TITLE,
        url: content::GLIM_URL,
        read_on: content::GLIM_READ_ON,
        licence: content::GLIM_LICENCE,
        reviewed_by: None,
        from_age_years: content::glim().from_age_years,
    }
}

/// The change in weight, as far as it can be told.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WeightChange {
    /// `unknown`, `check` (the numbers are not plausible: weigh again) or `changed`.
    pub state: &'static str,
    /// Percent of the earlier weight, to one decimal. Below zero is a loss.
    pub percent: Option<f64>,
    /// Days between the two.
    pub days: Option<i64>,
    /// Either weight was not measured.
    pub estimated: Option<bool>,
}

/// What the criteria say of one assessment.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Applied {
    /// Whole years on the day of the assessment; `None` when the birth date is not known to the day.
    pub age_years: Option<i64>,
    /// Body mass index in kg/m², to two decimals.
    pub bmi: Option<f64>,
    /// The change in weight.
    pub weight_change: WeightChange,
    /// Weight lost: `unknown`, `no`, `yes` or `severe`, as are the four below.
    pub weight_loss: &'static str,
    /// A low body mass index.
    pub low_bmi: &'static str,
    /// Little muscle.
    pub reduced_muscle: &'static str,
    /// Eating or absorbing less.
    pub reduced_intake: &'static str,
    /// Inflammation.
    pub inflammation: &'static str,
    /// `unknown`, `not-covered` (the criteria are for adults), `not-met` or `met`.
    pub outcome: &'static str,
    /// When met: `moderate`, `at-least-moderate` or `severe`.
    pub stage: Option<&'static str>,
    /// When unknown: what nobody could tell.
    pub missing: Vec<String>,
}

fn word(met: Met) -> &'static str {
    match met {
        Met::Unknown => "unknown",
        Met::No => "no",
        Met::Yes => "yes",
        Met::Severe => "severe",
    }
}

/// Whole years from `birth` to `day`. `None` when `day` is before it.
fn years(birth: jiff::civil::Date, day: jiff::civil::Date) -> Option<i64> {
    let whole = i64::from(day.year()).checked_sub(i64::from(birth.year()))?;
    let had_it = (day.month(), day.day()) >= (birth.month(), birth.day());
    whole
        .checked_sub(i64::from(!had_it))
        .filter(|years| *years >= 0)
}

/// Day zero for the rules, which count days from any one fixed day.
const DAY_ZERO: jiff::civil::Date = jiff::civil::Date::constant(1970, 1, 1);

fn number(day: jiff::civil::Date) -> Option<i64> {
    DAY_ZERO.until(day).ok().map(|s| i64::from(s.get_days()))
}

fn rounded(value: f64, places: f64) -> f64 {
    (value * places).round() / places
}

fn how(h: How) -> weight::How {
    match h {
        How::Measured => weight::How::Measured,
        How::Estimated => weight::How::Estimated,
        How::NotRecorded => weight::How::NotRecorded,
    }
}

fn weight_change(r: &NutritionRecord) -> Change {
    let day = |d: &str| crate::clock::parse_day(d).and_then(number);
    let (Some(kg), Some(got), Some(earlier)) = (r.weight_kg, r.weight_how, r.earlier.as_ref())
    else {
        return Change::Unknown {
            reason: "a weight is missing".into(),
        };
    };
    let (Some(then), Some(now)) = (day(&earlier.on), day(&r.assessed_on)) else {
        return Change::Unknown {
            reason: "a day is missing".into(),
        };
    };
    let (min_kg, max_kg) = range(WEIGHT);
    weight::change(
        &weight::Reading {
            kg: Some(earlier.kg),
            day: then,
            how: how(earlier.how),
        },
        &weight::Reading {
            kg: Some(kg),
            day: now,
            how: how(got),
        },
        &weight::Limits {
            min_kg,
            max_kg,
            max_change_percent: LARGEST_CHANGE_PERCENT,
            source: "this project: the range of the vital signs, and a guard against a slip".into(),
        },
    )
}

/// What the GLIM criteria say of one assessment. `birth_date` counts only when it is known to the day.
#[must_use]
pub fn apply(r: &NutritionRecord, birth_date: Option<&str>) -> Applied {
    let glim = content::glim();
    let assessed = crate::clock::parse_day(&r.assessed_on);
    let age_years = birth_date
        .and_then(crate::clock::parse_day)
        .zip(assessed)
        .and_then(|(birth, day)| years(birth, day));
    let change = weight_change(r);
    let bmi = criteria::bmi(r.weight_kg, r.height_cm);
    let seen = |s: Seen| match s {
        Seen::NotAssessed => criteria::Seen::NotAssessed,
        Seen::No => criteria::Seen::No,
        Seen::Yes => criteria::Seen::Yes,
    };
    let result = criteria::assess(
        &Findings {
            age_years,
            weight: change.clone(),
            bmi,
            reference: r.reference.map(|f| match f {
                Reference::General => criteria::Reference::General,
                Reference::Asia => criteria::Reference::Asia,
            }),
            muscle: match r.muscle {
                Muscle::NotAssessed => criteria::Muscle::NotAssessed,
                Muscle::NotReduced => criteria::Muscle::NotReduced,
                Muscle::MildToModerate => criteria::Muscle::MildToModerate,
                Muscle::Severe => criteria::Muscle::Severe,
            },
            reduced_intake: seen(r.reduced_intake),
            inflammation: seen(r.inflammation),
        },
        &glim,
    );
    let (outcome, stage, missing) = match result.outcome {
        _ if age_years.is_some_and(|age| age < glim.from_age_years) => {
            ("not-covered", None, Vec::new())
        }
        Criterion::Unknown { missing } => ("unknown", None, missing),
        Criterion::NotMet => ("not-met", None, Vec::new()),
        Criterion::Met { stage } => {
            let stage = match stage {
                Stage::Moderate => "moderate",
                Stage::AtLeastModerate => "at-least-moderate",
                Stage::Severe => "severe",
            };
            ("met", Some(stage), Vec::new())
        }
    };
    Applied {
        age_years,
        bmi: bmi.map(|b| rounded(b, 100.0)),
        weight_change: match change {
            Change::Unknown { .. } => WeightChange {
                state: "unknown",
                percent: None,
                days: None,
                estimated: None,
            },
            Change::Check { .. } => WeightChange {
                state: "check",
                percent: None,
                days: None,
                estimated: None,
            },
            Change::Changed {
                percent,
                days,
                estimated,
            } => WeightChange {
                state: "changed",
                percent: Some(rounded(percent, 10.0)),
                days: Some(days),
                estimated: Some(estimated),
            },
        },
        weight_loss: word(result.weight_loss),
        low_bmi: word(result.low_bmi),
        reduced_muscle: word(result.reduced_muscle),
        reduced_intake: word(result.reduced_intake),
        inflammation: word(result.inflammation),
        outcome,
        stage,
        missing,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    const TODAY: jiff::civil::Date = date(2026, 12, 24);

    fn assessment() -> NutritionRecord {
        NutritionRecord {
            assessed_on: "2026-12-01".into(),
            weight_kg: Some(60.0),
            weight_how: Some(How::Measured),
            weight_not_known_because: None,
            height_cm: Some(170.0),
            height_not_known_because: None,
            earlier: Some(Earlier {
                kg: 66.0,
                on: "2026-09-01".into(),
                how: How::Measured,
            }),
            reference: Some(Reference::General),
            muscle: Muscle::NotReduced,
            reduced_intake: Seen::Yes,
            inflammation: Seen::NotAssessed,
            screening: None,
            note: None,
            status: Status::Recorded,
        }
    }

    #[test]
    fn every_word_is_serdes() {
        for s in Status::ALL {
            assert_eq!(serde_json::json!(s), s.as_str());
            assert_eq!(Status::parse(s.as_str()), Some(s));
        }
        assert_eq!(Status::parse("x"), None);
        let as_words = |v: serde_json::Value| v.to_string();
        assert_eq!(
            as_words(serde_json::json!(How::ALL)),
            r#"["measured","estimated","not-recorded"]"#
        );
        assert_eq!(
            as_words(serde_json::json!(Seen::ALL)),
            r#"["not-assessed","no","yes"]"#
        );
        assert_eq!(
            as_words(serde_json::json!(Reference::ALL)),
            r#"["general","asia"]"#
        );
        assert_eq!(
            as_words(serde_json::json!(Found::ALL)),
            r#"["at-risk","not-at-risk","not-known"]"#
        );
        assert_eq!(
            as_words(serde_json::json!(Muscle::ALL)),
            r#"["not-assessed","not-reduced","mild-to-moderate","severe"]"#
        );
    }

    #[test]
    fn a_weight_and_a_height_are_there_or_say_why_not_and_are_plausible() {
        assert_eq!(validate(&assessment(), TODAY), Vec::<String>::new());
        let mut r = assessment();
        r.weight_kg = None;
        r.weight_how = None;
        assert!(validate(&r, TODAY)[0].contains("weight_kg, or why"));
        r.weight_not_known_because = Some("in traction".into());
        assert_eq!(validate(&r, TODAY), Vec::<String>::new());
        r.weight_kg = Some(60.0);
        let both = validate(&r, TODAY);
        assert!(
            both[0].contains("not both") && both[1].contains("weight_how"),
            "{both:?}"
        );

        for (kg, cm, bad) in [
            (0.2, 20.0, 0),
            (0.19, 19.9, 2),
            (700.0, 280.0, 0),
            (700.1, 280.1, 2),
            (f64::NAN, f64::INFINITY, 2),
            // A height in metres.
            (60.0, 1.7, 1),
        ] {
            let mut r = assessment();
            r.weight_kg = Some(kg);
            r.height_cm = Some(cm);
            assert_eq!(validate(&r, TODAY).len(), bad, "{kg} {cm}");
        }
    }

    #[test]
    fn the_days_are_real_in_order_and_not_to_come() {
        let mut r = assessment();
        r.assessed_on = "2026-12-25".into();
        assert_eq!(
            validate(&r, TODAY),
            ["assessed_on must not be in the future"]
        );
        r.assessed_on = "2026-02-30".into();
        assert_eq!(
            validate(&r, TODAY),
            ["assessed_on must be a YYYY-MM-DD day"]
        );
        for (on, kg, want) in [
            ("2026-12-01", 66.0, "earlier.on must be before assessed_on"),
            ("2026-11", 66.0, "earlier.on must be a YYYY-MM-DD day"),
            ("2026-11-30", 0.0, "earlier.kg must be from 0.2 to 700"),
        ] {
            let mut r = assessment();
            r.earlier = Some(Earlier {
                kg,
                on: on.into(),
                how: How::Estimated,
            });
            assert_eq!(validate(&r, TODAY), [want]);
        }
    }

    #[test]
    fn a_text_is_not_blank_or_too_long_and_is_never_quoted() {
        let mut r = assessment();
        r.note = Some(" ".into());
        r.screening = Some(Screening {
            tool: "x".repeat(TEXT_LIMIT + 1),
            result: "2".into(),
            found: Found::AtRisk,
        });
        let said = validate(&r, TODAY);
        assert_eq!(
            said,
            [
                "screening.tool must be up to 500 characters",
                "note must not be blank"
            ]
        );
    }

    #[test]
    fn an_empty_list_and_one_all_in_error_are_not_recorded() {
        let mut wrong = assessment();
        wrong.status = Status::EnteredInError;
        assert_eq!(summarise([].iter()).state, "not-recorded");
        assert_eq!(summarise([&wrong].into_iter()).state, "not-recorded");
        let one = summarise([&wrong, &assessment()].into_iter());
        assert_eq!((one.state, one.assessments), ("recorded", 1));
    }

    #[test]
    fn the_criteria_are_met_only_with_one_of_each_kind_and_the_grade_says_what_was_looked_at() {
        // 9.1 percent in three months, and eating less. The index is 20.76, not low at this age.
        let met = apply(&assessment(), Some("1980-05-05"));
        assert_eq!((met.outcome, met.stage), ("met", Some("moderate")));
        assert_eq!(
            (met.weight_loss, met.low_bmi, met.inflammation),
            ("yes", "no", "unknown")
        );
        assert_eq!((met.age_years, met.bmi), (Some(46), Some(20.76)));
        assert_eq!(
            met.weight_change,
            WeightChange {
                state: "changed",
                percent: Some(-9.1),
                days: Some(91),
                estimated: Some(false)
            }
        );
        let mut r = assessment();
        r.muscle = Muscle::NotAssessed;
        assert_eq!(
            apply(&r, Some("1980-05-05")).stage,
            Some("at-least-moderate")
        );
        r.muscle = Muscle::Severe;
        assert_eq!(apply(&r, Some("1980-05-05")).stage, Some("severe"));
        // The same index is low from 70 years.
        assert_eq!(apply(&assessment(), Some("1956-12-01")).low_bmi, "yes");
        assert_eq!(apply(&assessment(), Some("1956-12-02")).low_bmi, "no");
        r.reduced_intake = Seen::No;
        r.inflammation = Seen::No;
        assert_eq!(apply(&r, Some("1980-05-05")).outcome, "not-met");
    }

    #[test]
    fn what_nobody_looked_at_is_unknown_and_named_and_never_not_met() {
        let mut r = assessment();
        r.earlier = None;
        r.reference = None;
        r.muscle = Muscle::NotAssessed;
        r.reduced_intake = Seen::NotAssessed;
        let a = apply(&r, Some("1980-05-05"));
        assert_eq!(a.outcome, "unknown");
        assert_eq!(
            a.missing,
            [
                "weight-loss",
                "low-bmi",
                "reduced-muscle",
                "reduced-intake",
                "inflammation"
            ]
        );
        assert_eq!(
            (a.weight_change.state, a.weight_change.percent),
            ("unknown", None)
        );
        for birth in [None, Some("1980"), Some("1980-05")] {
            let a = apply(&assessment(), birth);
            assert_eq!(
                (a.outcome, a.age_years, &a.missing),
                ("unknown", None, &vec!["age".to_string()])
            );
        }
        // Born after the day: no age.
        assert_eq!(apply(&assessment(), Some("2026-12-02")).age_years, None);
    }

    #[test]
    fn the_criteria_are_for_adults_and_a_child_is_not_covered() {
        assert_eq!(
            apply(&assessment(), Some("2008-12-02")).outcome,
            "not-covered"
        );
        assert_eq!(apply(&assessment(), Some("2008-12-01")).outcome, "met");
    }

    #[test]
    fn a_change_that_is_not_plausible_is_something_to_check_and_an_estimate_says_so() {
        let mut r = assessment();
        r.earlier = Some(Earlier {
            kg: 155.0,
            on: "2026-09-01".into(),
            how: How::Measured,
        });
        let a = apply(&r, Some("1980-05-05"));
        assert_eq!((a.weight_change.state, a.weight_loss), ("check", "unknown"));
        r.earlier = Some(Earlier {
            kg: 66.0,
            on: "2026-09-01".into(),
            how: How::NotRecorded,
        });
        assert_eq!(
            apply(&r, Some("1980-05-05")).weight_change.estimated,
            Some(true)
        );
        r.weight_how = None;
        r.weight_kg = None;
        assert_eq!(apply(&r, Some("1980-05-05")).weight_change.state, "unknown");
        r = assessment();
        r.assessed_on = "x".into();
        assert_eq!(apply(&r, Some("1980-05-05")).weight_change.state, "unknown");
    }

    #[test]
    fn a_note_of_the_limit_and_an_assessment_made_today_are_allowed() {
        let mut r = assessment();
        r.note = Some("x".repeat(TEXT_LIMIT));
        r.assessed_on = "2026-12-24".into();
        assert_eq!(validate(&r, TODAY), Vec::<String>::new());
    }
}
