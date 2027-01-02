//! From FHIR Observations to one set of NEWS2 parameters.
//!
//! The newest reading of each parameter is used or nothing is: when it is unusable, an older one does not take its
//! place. Readings too far apart are not one set. Units are never converted.

use crate::fhir::{codings, effective, list, text};
use clinical_decision_support_engine::allergy::Coding;
use clinical_decision_support_engine::news2::{
    Consciousness, News2, Observations, Spo2Scale, score,
};
use jiff::Timestamp;
use serde_json::Value;

const LOINC: &str = "http://loinc.org";
/// Project codes for what has no agreed binding yet (spec/16-open-questions.md, OQ-4).
pub const LOCAL: &str = "urn:clinical-decision-support:observation";

/// Oldest reading used: the longest interval between sets that the RCP recommends (12 hourly, for a score of 0).
pub const MAX_AGE_MINUTES: i64 = 720;
/// Readings this far apart still count as one set. An engineer's choice, not a clinical one (OQ-5).
pub const MAX_SPREAD_MINUTES: i64 = 60;
/// A clock may be this far ahead.
const MAX_AHEAD_MINUTES: i64 = 5;

/// The codes the prefetch query for the vital signs asks for.
#[must_use]
pub fn vital_codes() -> String {
    let loinc = [
        "9279-1", "2708-6", "59408-5", "85354-9", "8480-6", "8867-4", "8310-5",
    ]
    .map(|c| format!("{LOINC}|{c}"));
    let local = ["supplemental-oxygen", "acvpu"].map(|c| format!("{LOCAL}|{c}"));
    [loinc.as_slice(), local.as_slice()].concat().join(",")
}

/// The codes of what stands until somebody changes it. Asked for apart from the vital signs: days of those would push a
/// scale chosen at admission off the page.
#[must_use]
pub fn standing_codes() -> String {
    ["spo2-scale", "pregnant"]
        .map(|c| format!("{LOCAL}|{c}"))
        .join(",")
}

/// Why nothing was found.
const NOT_RECORDED: &str = "not recorded";

/// A scored set.
#[derive(Debug, Clone)]
pub struct Scored {
    /// The engine's result, its notes saying why a reading was not used.
    pub news2: News2,
    /// When the newest reading in the set was made.
    pub taken: Option<Timestamp>,
    /// Why no total is given although every parameter may be scored: the person may be pregnant.
    pub pregnancy_unknown: Option<PregnancyUnknown>,
}

/// Why it cannot be told whether the person is pregnant, when that is more than nobody having recorded it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PregnancyUnknown {
    /// Part of the record was not supplied, and it may say.
    Unsupplied,
    /// Something is recorded, and it cannot be read: no usable time, two answers at once, or not a yes or no.
    Unreadable,
}

type Reading<'a> = Result<(Timestamp, &'a Value), String>;

/// What in an observation holds the reading: the components with a wanted code, and the observation when its own code is
/// wanted. Pulse oximetry has its own code and value beside components for the flow and concentration of oxygen, so
/// having components never hides the observation's own value. With a wanted code but no value of its own, it counts
/// only when no component has the reading: it is then the newest, and unusable.
fn holders(o: &Value, wanted: impl Fn(&Coding) -> bool) -> Vec<&Value> {
    let has_code = |v: &Value| codings(v.get("code")).iter().any(&wanted);
    let mut found: Vec<&Value> = list(o, "component").filter(|c| has_code(c)).collect();
    if has_code(o) && (found.is_empty() || value_of(o).iter().any(Option::is_some)) {
        found.push(o);
    }
    found
}

/// The newest reading with one of these codes.
fn newest<'a>(
    observations: &[&'a Value],
    system: &str,
    codes: &[&str],
    now: Timestamp,
) -> Reading<'a> {
    let wanted = |c: &Coding| c.system == system && codes.contains(&c.code.as_str());
    let mut best: Option<(Timestamp, &Value)> = None;
    let mut conflict = false;
    let mut untimed = false;
    for o in observations {
        if !matches!(text(o, "status"), Some("final" | "amended" | "corrected")) {
            continue;
        }
        for holder in holders(o, wanted) {
            let Some(at) = effective(o) else {
                untimed = true;
                continue;
            };
            match best {
                Some((t, _)) if t > at => {}
                Some((t, other)) if t == at => {
                    conflict = conflict || meaning(other) != meaning(holder)
                }
                _ => {
                    best = Some((at, holder));
                    conflict = false;
                }
            }
        }
    }
    // An untimed reading might be the newest, so it is not passed over in silence.
    if untimed {
        return Err("a reading has no time, so the newest cannot be told".into());
    }
    let (at, holder) = best.ok_or(NOT_RECORDED)?;
    if conflict {
        return Err("two different readings at the same time".into());
    }
    if minutes(at, now) < MAX_AHEAD_MINUTES.checked_neg().unwrap_or(0) {
        return Err("the newest reading is in the future".into());
    }
    Ok((at, holder))
}

fn value_of(holder: &Value) -> [Option<&Value>; 3] {
    ["valueQuantity", "valueCodeableConcept", "valueBoolean"].map(|k| holder.get(k))
}

/// What a value says, apart from how it is written: a number with its comparator and unit code, the codes of a
/// concept, a yes or no. Two readings that say the same are one reading, whatever their words for the unit.
fn meaning(holder: &Value) -> impl PartialEq + '_ {
    let [quantity, concept, boolean] = value_of(holder);
    let quantity = quantity.map(|q| {
        let unit = text(q, "code").or_else(|| text(q, "unit"));
        (
            q.get("value").and_then(Value::as_f64),
            text(q, "comparator"),
            text(q, "system"),
            unit,
        )
    });
    let mut codes: Vec<(String, String)> = codings(concept)
        .into_iter()
        .map(|c| (c.system, c.code))
        .collect();
    codes.sort();
    codes.dedup();
    // With no code, the words are all there is.
    let words = concept.filter(|_| codes.is_empty());
    (quantity, codes, words, boolean)
}

/// Whole minutes from one time to another; a span too long to hold is as long as can be.
fn minutes(from: Timestamp, to: Timestamp) -> i64 {
    to.duration_since(from)
        .as_secs()
        .checked_div(60)
        .unwrap_or(i64::MAX)
}

fn quantity(holder: &Value, unit: &str) -> Result<f64, String> {
    let q = holder
        .get("valueQuantity")
        .ok_or("the newest reading has no value")?;
    if q.get("comparator").is_some() {
        return Err("the newest reading is a limit, not a value".into());
    }
    if text(q, "system") != Some("http://unitsofmeasure.org") || text(q, "code") != Some(unit) {
        return Err(format!("the newest reading is not in {unit}"));
    }
    q.get("value")
        .and_then(Value::as_f64)
        .ok_or_else(|| "the newest reading has no value".into())
}

fn boolean(holder: &Value) -> Result<bool, String> {
    holder
        .get("valueBoolean")
        .and_then(Value::as_bool)
        .ok_or_else(|| "the newest reading has no value".into())
}

fn local_code(holder: &Value) -> Result<String, String> {
    codings(holder.get("valueCodeableConcept"))
        .into_iter()
        .find(|c| c.system == LOCAL)
        .map(|c| c.code)
        .ok_or_else(|| "the newest reading has no value this service knows".into())
}

fn acvpu(holder: &Value) -> Result<Consciousness, String> {
    match local_code(holder)?.as_str() {
        "alert" => Ok(Consciousness::Alert),
        "confusion" => Ok(Consciousness::Confusion),
        "voice" => Ok(Consciousness::Voice),
        "pain" => Ok(Consciousness::Pain),
        "unresponsive" => Ok(Consciousness::Unresponsive),
        _ => Err("the newest reading has no value this service knows".into()),
    }
}

/// The newest systolic pressure. A blood pressure panel sent without one is still the newest blood pressure: an older
/// systolic does not stand in for it.
fn systolic<'a>(observations: &[&'a Value], now: Timestamp) -> Reading<'a> {
    let found = newest(observations, LOINC, &["8480-6"], now);
    // Anything else wrong with what was found is said as it is.
    if found.as_ref().is_err_and(|why| why != NOT_RECORDED) {
        return found;
    }
    let coded = |v: &Value, code: &str| {
        codings(v.get("code"))
            .iter()
            .any(|c| c.system == LOINC && c.code == code)
    };
    let passed_over = observations
        .iter()
        .filter(|o| matches!(text(o, "status"), Some("final" | "amended" | "corrected")))
        .filter(|o| coded(o, "85354-9") && !coded(o, "8480-6"))
        .filter(|o| !list(o, "component").any(|c| coded(c, "8480-6")))
        .any(|o| {
            let newer = |t: &Timestamp| effective(o).is_none_or(|at| at > *t);
            found.as_ref().map_or(true, |(t, _)| newer(t))
        });
    if passed_over {
        return Err("the newest blood pressure has no systolic value".into());
    }
    found
}

/// Score the newest set. With `standing_cut` the scales and pregnancies supplied are only part of those recorded, so one
/// that is not among them is not known, rather than not recorded.
#[must_use]
pub fn assess(
    observations: &[&Value],
    age_years: Option<u16>,
    standing_cut: bool,
    now: Timestamp,
) -> Scored {
    let loinc = |codes: &[&str]| newest(observations, LOINC, codes, now);
    let local = |code: &str| newest(observations, LOCAL, &[code], now);
    let readings: [(&str, Reading); 7] = [
        ("respiration rate", loinc(&["9279-1"])),
        ("oxygen saturation", loinc(&["2708-6", "59408-5"])),
        ("air or oxygen", local("supplemental-oxygen")),
        ("systolic blood pressure", systolic(observations, now)),
        ("pulse", loinc(&["8867-4"])),
        ("consciousness", local("acvpu")),
        ("temperature", loinc(&["8310-5"])),
    ];
    let taken = readings
        .iter()
        .filter_map(|(_, r)| r.as_ref().ok().map(|(at, _)| *at))
        .max();
    let mut notes: Vec<(&str, String)> = Vec::new();
    let usable: Vec<(&str, &Value)> = readings
        .into_iter()
        .filter_map(|(name, reading)| {
            let timely = reading.and_then(|(at, holder)| {
                let age = minutes(at, now);
                if age > MAX_AGE_MINUTES {
                    return Err(format!("the newest reading is {age} minutes old"));
                }
                match taken.map(|t| minutes(at, t)) {
                    Some(gap) if gap > MAX_SPREAD_MINUTES => Err(format!(
                        "the newest reading is {gap} minutes before the rest of the set"
                    )),
                    _ => Ok(holder),
                }
            });
            timely
                .map_err(|why| notes.push((name, why)))
                .ok()
                .map(|holder| (name, holder))
        })
        .collect();

    let mut o = Observations {
        age_years,
        ..Observations::default()
    };
    for (name, holder) in usable {
        let set = match name {
            "respiration rate" => quantity(holder, "/min").map(|v| o.respiration_rate = Some(v)),
            "oxygen saturation" => quantity(holder, "%").map(|v| o.spo2 = Some(v)),
            "air or oxygen" => boolean(holder).map(|v| o.supplemental_oxygen = Some(v)),
            "systolic blood pressure" => {
                quantity(holder, "mm[Hg]").map(|v| o.systolic_bp = Some(v))
            }
            "pulse" => quantity(holder, "/min").map(|v| o.pulse = Some(v)),
            "consciousness" => acvpu(holder).map(|v| o.consciousness = Some(v)),
            _ => quantity(holder, "Cel").map(|v| o.temperature = Some(v)),
        };
        if let Err(why) = set {
            notes.push((name, why));
        }
    }

    let mut cautions = Vec::new();
    // The scale is a standing decision, so its age does not matter. The RCP says scale 1 unless a clinician decides.
    o.spo2_scale = match local("spo2-scale")
        .and_then(|(_, h)| local_code(h))
        .as_deref()
    {
        Ok("1") => Some(Spo2Scale::One),
        Ok("2") => Some(Spo2Scale::Two),
        Err(why) if why == NOT_RECORDED && standing_cut => {
            notes.push((
                "oxygen saturation",
                "not all records were supplied, so which SpO2 scale applies is not known".into(),
            ));
            None
        }
        Err(why) if why == NOT_RECORDED => {
            cautions.push("No SpO2 scale is recorded, so scale 1 was used.".to_owned());
            Some(Spo2Scale::One)
        }
        _ => {
            notes.push((
                "oxygen saturation",
                "what is recorded about the SpO2 scale cannot be read, so the saturation is not scored"
                    .into(),
            ));
            None
        }
    };
    // A recorded pregnancy stops the score whatever its age; a recorded absence counts only while it is recent.
    let pregnancy = local("pregnant");
    let answer = pregnancy.and_then(|(at, h)| boolean(h).map(|pregnant| (at, pregnant)));
    let unknown = match &answer {
        Err(why) if why != NOT_RECORDED => Some(PregnancyUnknown::Unreadable),
        Err(_) if standing_cut => Some(PregnancyUnknown::Unsupplied),
        _ => None,
    };
    let denied = matches!(answer, Ok((_, false)));
    o.pregnant = answer.ok().and_then(|(at, pregnant)| {
        (pregnant || minutes(at, now) <= MAX_AGE_MINUTES).then_some(pregnant)
    });

    let mut news2 = score(&o);
    let pregnancy_unknown = unknown.filter(|_| news2.not_applicable.is_none());
    if pregnancy_unknown.is_some() {
        // The floor stays, so that a serious set is still loud.
        news2.total = None;
        news2.risk = None;
    }
    for p in &mut news2.parameters {
        if let Some((_, why)) = notes.iter().find(|(name, _)| *name == p.parameter) {
            p.note = Some(why.clone());
        }
    }
    if news2.not_applicable.is_none() {
        news2.cautions.append(&mut cautions);
    }
    let lapsed = denied && o.pregnant.is_none();
    if pregnancy_unknown == Some(PregnancyUnknown::Unreadable) || lapsed {
        // The engine says that nothing is recorded, which is not so here.
        news2.cautions.retain(|c| !c.contains("Pregnancy status"));
    }
    if lapsed && news2.not_applicable.is_none() {
        news2.cautions.push(
            "The last record of not being pregnant is over 12 hours old; NEWS2 must not be used in pregnancy."
                .to_owned(),
        );
    }
    Scored {
        news2,
        taken,
        pregnancy_unknown,
    }
}
