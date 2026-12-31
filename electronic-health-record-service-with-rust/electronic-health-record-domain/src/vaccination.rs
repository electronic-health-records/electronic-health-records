//! Vaccinations (RC-5, `modules/vaccinations`): doses given, doses not given, and what somebody found out about the ones
//! before. The rules, with no database.
//!
//! An empty list says "not recorded", never "not vaccinated". A dose whose day, batch or vaccine is not known says why. Where
//! a person stands in a schedule ([`stand`]) is worked out by the vaccination module from published figures, **from what is
//! recorded here and nothing else**: it names its document, no clinician has reviewed it, and it never says that a dose is
//! safe for this person. Without a schedule switched on (`packs`), nothing is worked out.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use vaccination_safety::content::{self, Age, Course, Published};
use vaccination_safety::schedule as rules;
use vaccination_safety::screen;

/// The longest words of any field.
pub const TEXT_LIMIT: usize = 500;
/// The longest batch as printed.
pub const BATCH_LIMIT: usize = 80;

/// What a vaccine is against. The words of the published schedules are among these (a test checks).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[expect(missing_docs, reason = "each is the name of a disease")]
pub enum Disease {
    Cholera,
    #[serde(rename = "covid-19")]
    Covid19,
    Diphtheria,
    HepatitisA,
    HepatitisB,
    Hib,
    Hpv,
    Influenza,
    JapaneseEncephalitis,
    Measles,
    MeningococcalAcwy,
    MeningococcalB,
    Mpox,
    Mumps,
    Pertussis,
    Pneumococcal,
    Polio,
    Rabies,
    Rotavirus,
    Rsv,
    Rubella,
    Shingles,
    Tetanus,
    TickBorneEncephalitis,
    Tuberculosis,
    Typhoid,
    Varicella,
    YellowFever,
    /// Another, which the vaccine's name says.
    Other,
    /// Nobody knows which. It stands alone, and nothing is worked out beside it: the dose may have been any.
    NotKnown,
}

impl Disease {
    /// Every value.
    pub const ALL: [Disease; 30] = [
        Disease::Cholera,
        Disease::Covid19,
        Disease::Diphtheria,
        Disease::HepatitisA,
        Disease::HepatitisB,
        Disease::Hib,
        Disease::Hpv,
        Disease::Influenza,
        Disease::JapaneseEncephalitis,
        Disease::Measles,
        Disease::MeningococcalAcwy,
        Disease::MeningococcalB,
        Disease::Mpox,
        Disease::Mumps,
        Disease::Pertussis,
        Disease::Pneumococcal,
        Disease::Polio,
        Disease::Rabies,
        Disease::Rotavirus,
        Disease::Rsv,
        Disease::Rubella,
        Disease::Shingles,
        Disease::Tetanus,
        Disease::TickBorneEncephalitis,
        Disease::Tuberculosis,
        Disease::Typhoid,
        Disease::Varicella,
        Disease::YellowFever,
        Disease::Other,
        Disease::NotKnown,
    ];

    /// The word, as serde writes it.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Disease::Cholera => "cholera",
            Disease::Covid19 => "covid-19",
            Disease::Diphtheria => "diphtheria",
            Disease::HepatitisA => "hepatitis-a",
            Disease::HepatitisB => "hepatitis-b",
            Disease::Hib => "hib",
            Disease::Hpv => "hpv",
            Disease::Influenza => "influenza",
            Disease::JapaneseEncephalitis => "japanese-encephalitis",
            Disease::Measles => "measles",
            Disease::MeningococcalAcwy => "meningococcal-acwy",
            Disease::MeningococcalB => "meningococcal-b",
            Disease::Mpox => "mpox",
            Disease::Mumps => "mumps",
            Disease::Pertussis => "pertussis",
            Disease::Pneumococcal => "pneumococcal",
            Disease::Polio => "polio",
            Disease::Rabies => "rabies",
            Disease::Rotavirus => "rotavirus",
            Disease::Rsv => "rsv",
            Disease::Rubella => "rubella",
            Disease::Shingles => "shingles",
            Disease::Tetanus => "tetanus",
            Disease::TickBorneEncephalitis => "tick-borne-encephalitis",
            Disease::Tuberculosis => "tuberculosis",
            Disease::Typhoid => "typhoid",
            Disease::Varicella => "varicella",
            Disease::YellowFever => "yellow-fever",
            Disease::Other => "other",
            Disease::NotKnown => "not-known",
        }
    }

    /// The disease a word names.
    #[must_use]
    pub fn parse(word: &str) -> Option<Disease> {
        Disease::ALL.into_iter().find(|d| d.as_str() == word)
    }
}

/// What happened.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Outcome {
    /// A dose was given.
    Given,
    /// It was not: refused, postponed, not suitable.
    NotGiven,
    /// Somebody looked, and established that nothing was ever given before the day.
    NoneBefore,
}

impl Outcome {
    /// Every outcome.
    pub const ALL: [Outcome; 3] = [Outcome::Given, Outcome::NotGiven, Outcome::NoneBefore];
}

/// How it is known.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Evidence {
    /// The person who gave it, or did not, wrote this.
    GivenHere,
    /// Copied from a record made elsewhere: a red book, a card, a letter.
    SeenInARecord,
    /// Somebody said so, and no record was seen.
    Reported,
}

impl Evidence {
    /// Every kind.
    pub const ALL: [Evidence; 3] = [
        Evidence::GivenHere,
        Evidence::SeenInARecord,
        Evidence::Reported,
    ];
}

/// The state of an entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Status {
    /// It stands.
    Recorded,
    /// Recorded by mistake. It stays, and counts for nothing.
    EnteredInError,
}

impl Status {
    /// Every state.
    pub const ALL: [Status; 2] = [Status::Recorded, Status::EnteredInError];

    /// The stored word.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Recorded => "recorded",
            Status::EnteredInError => "entered-in-error",
        }
    }

    /// The state a stored word names.
    #[must_use]
    pub fn parse(word: &str) -> Option<Status> {
        Status::ALL.into_iter().find(|s| s.as_str() == word)
    }
}

/// An answer to a question before a dose.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Answer {
    /// Yes.
    Yes,
    /// No.
    No,
    /// Asked, and the person is not sure.
    NotSure,
}

impl Answer {
    /// Every answer.
    pub const ALL: [Answer; 3] = [Answer::Yes, Answer::No, Answer::NotSure];
}

/// The questions asked before a dose, and the answers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Asked {
    /// The published set that the questions are from.
    pub set: String,
    /// Whether the vaccine is a live one, which has more questions.
    pub live: bool,
    /// The answers, by the question's name. A question that is not here was not asked.
    pub answers: BTreeMap<String, Answer>,
}

/// One entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VaccinationRecord {
    /// What happened.
    pub outcome: Outcome,
    /// The vaccine, in words, as on the label or as told. Not for `none-before`.
    #[serde(default)]
    pub vaccine: Option<String>,
    /// What it is against. Not for `none-before`.
    #[serde(default)]
    pub against: Vec<Disease>,
    /// The day (`YYYY-MM-DD`).
    #[serde(default)]
    pub on: Option<String>,
    /// Why the day is not known: for a dose given, exactly when `on` is not there.
    #[serde(default)]
    pub on_not_known_because: Option<String>,
    /// How it is known.
    pub evidence: Evidence,
    /// Why a dose was not given, or how it was established that none was before.
    #[serde(default)]
    pub because: Option<String>,
    /// The batch on the label.
    #[serde(default)]
    pub batch: Option<String>,
    /// Why the batch is not recorded: for a dose given here, exactly when `batch` is not there.
    #[serde(default)]
    pub batch_not_recorded_because: Option<String>,
    /// When the vial expires, as printed: `YYYY-MM-DD`, or `YYYY-MM` for the end of that month.
    #[serde(default)]
    pub expires: Option<String>,
    /// Where in the body, in words.
    #[serde(default)]
    pub site: Option<String>,
    /// By which route, in words.
    #[serde(default)]
    pub route: Option<String>,
    /// How much, in words.
    #[serde(default)]
    pub dose: Option<String>,
    /// The questions asked before it.
    #[serde(default)]
    pub asked: Option<Asked>,
    /// The state of this entry.
    pub status: Status,
}

impl VaccinationRecord {
    /// Whether the vial had expired on the day the dose was given. `None` when either is not known.
    #[must_use]
    pub fn expired_when_given(&self) -> Option<bool> {
        if self.outcome != Outcome::Given {
            return None;
        }
        let expires = self.expires.as_deref()?;
        // A day after the end of the printed month, or after the printed day. ISO dates sort as text.
        let on = self.on.as_deref()?.get(..expires.len())?;
        Some(on > expires)
    }
}

fn words(out: &mut Vec<String>, what: &str, value: Option<&String>, limit: usize) {
    let Some(value) = value else { return };
    if value.trim().is_empty() {
        out.push(format!("{what} must not be blank"));
    } else if value.chars().count() > limit {
        out.push(format!("{what} must be up to {limit} characters"));
    }
}

/// Exactly one of a value and the reason there is none.
fn one_of(out: &mut Vec<String>, what: &str, value: bool, because: bool) {
    match (value, because) {
        (true, true) => out.push(format!("{what}: give it, or why it is not known, not both")),
        (false, false) => out.push(format!("{what}, or why it is not known, is required")),
        _ => {}
    }
}

fn faults_of_asked(out: &mut Vec<String>, asked: &Asked) {
    let Some(set) = content::find(&asked.set) else {
        out.push("asked.set is not a set of questions that this service holds".into());
        return;
    };
    let known = |id: &str| {
        set.questions
            .iter()
            .any(|q| q.id == id && (asked.live || !q.live_only))
    };
    if asked.answers.keys().any(|id| !known(id)) {
        out.push("asked.answers has a question that is not in the set for this vaccine".into());
    }
}

/// What is wrong with an entry, as sentences that name a field and never quote it. `today` is the site's day.
#[must_use]
pub fn validate(r: &VaccinationRecord, today: jiff::civil::Date) -> Vec<String> {
    let mut out = Vec::new();
    for (what, value, limit) in [
        ("vaccine", &r.vaccine, TEXT_LIMIT),
        ("on_not_known_because", &r.on_not_known_because, TEXT_LIMIT),
        ("because", &r.because, TEXT_LIMIT),
        ("batch", &r.batch, BATCH_LIMIT),
        (
            "batch_not_recorded_because",
            &r.batch_not_recorded_because,
            TEXT_LIMIT,
        ),
        ("site", &r.site, TEXT_LIMIT),
        ("route", &r.route, TEXT_LIMIT),
        ("dose", &r.dose, TEXT_LIMIT),
    ] {
        words(&mut out, what, value.as_ref(), limit);
    }
    if let Some(on) = &r.on {
        match crate::clock::parse_day(on) {
            None => out.push("on must be a YYYY-MM-DD day".into()),
            Some(d) if d > today => out.push("on must not be in the future".into()),
            Some(_) => {}
        }
    }
    let mut against = r.against.clone();
    against.sort_unstable();
    against.dedup();
    if against.len() != r.against.len() {
        out.push("against names one disease twice".into());
    }
    if r.against.contains(&Disease::NotKnown) && r.against.len() > 1 {
        out.push("against: not-known stands alone".into());
    }

    let given = r.outcome == Outcome::Given;
    let of_a_dose = r.batch.is_some()
        || r.batch_not_recorded_because.is_some()
        || r.expires.is_some()
        || r.site.is_some()
        || r.route.is_some()
        || r.dose.is_some();
    if !given && of_a_dose {
        out.push("batch, expires, site, route and dose are only for a dose given".into());
    }
    if r.outcome == Outcome::NoneBefore {
        if r.vaccine.is_some() || !r.against.is_empty() || r.asked.is_some() {
            out.push("vaccine, against and asked are not for none-before".into());
        }
    } else if r.vaccine.is_none() || r.against.is_empty() {
        out.push("vaccine and against are required".into());
    }
    if given {
        one_of(
            &mut out,
            "on",
            r.on.is_some(),
            r.on_not_known_because.is_some(),
        );
        if r.evidence == Evidence::GivenHere {
            one_of(
                &mut out,
                "batch",
                r.batch.is_some(),
                r.batch_not_recorded_because.is_some(),
            );
        }
        if r.because.is_some() {
            out.push("because is only for a dose not given, and for none-before".into());
        }
    } else {
        if r.on.is_none() || r.on_not_known_because.is_some() {
            out.push("on is required, and has no reason for being absent".into());
        }
        if r.because.is_none() {
            out.push("because is required".into());
        }
    }
    if let Some(expires) = &r.expires
        && !(expires.len() >= "YYYY-MM".len() && crate::dates::valid_birth_date(expires))
    {
        out.push("expires must be YYYY-MM-DD, or YYYY-MM".into());
    }
    if let Some(asked) = &r.asked {
        faults_of_asked(&mut out, asked);
    }
    out
}

/// What a list amounts to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Summary {
    /// `not-recorded` when nothing stands. It is never "not vaccinated".
    pub state: &'static str,
    /// Doses given.
    pub given: usize,
    /// Doses not given.
    pub not_given: usize,
    /// Doses given from a vial that had expired by then.
    pub expired_when_given: usize,
}

/// What the entries that stand amount to.
#[must_use]
pub fn summarise<'a>(all: impl Iterator<Item = &'a VaccinationRecord>) -> Summary {
    let standing: Vec<_> = all.filter(|r| r.status == Status::Recorded).collect();
    let count = |f: &dyn Fn(&VaccinationRecord) -> bool| standing.iter().filter(|r| f(r)).count();
    Summary {
        state: if standing.is_empty() {
            "not-recorded"
        } else {
            "recorded"
        },
        given: count(&|r| r.outcome == Outcome::Given),
        not_given: count(&|r| r.outcome == Outcome::NotGiven),
        expired_when_given: count(&|r| r.expired_when_given() == Some(true)),
    }
}

/// What the questions before one dose found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Found {
    /// `stop`, `caution`, `unknown` (something was not answered) or `nothing-found`.
    pub finding: &'static str,
    /// Answered "yes" to a reason not to give it.
    pub stop: Vec<String>,
    /// Answered "yes" to something that somebody must decide on.
    pub caution: Vec<String>,
    /// Not asked, or not sure.
    pub unanswered: Vec<String>,
}

/// What the questions before a dose found, when any set of questions was used.
#[must_use]
pub fn questions_found(r: &VaccinationRecord) -> Option<Found> {
    let asked = r.asked.as_ref()?;
    let set = content::find(&asked.set)?;
    let questions: Vec<screen::Question> = set
        .questions
        .iter()
        .filter(|q| asked.live || !q.live_only)
        .map(|q| screen::Question {
            id: q.id.into(),
            if_yes: q.if_yes,
            source: q.source.into(),
        })
        .collect();
    let answers = asked
        .answers
        .iter()
        .map(|(id, a)| {
            let answer = match a {
                Answer::Yes => screen::Answer::Yes,
                Answer::No => screen::Answer::No,
                Answer::NotSure => screen::Answer::NotSure,
            };
            (id.clone(), answer)
        })
        .collect();
    let seen = screen::screen(&questions, &answers);
    Some(Found {
        finding: match seen.result {
            screen::Finding::Stop => "stop",
            screen::Finding::Unknown => "unknown",
            screen::Finding::Caution => "caution",
            screen::Finding::NothingFound => "nothing-found",
        },
        stop: seen.stop,
        caution: seen.caution,
        unanswered: seen.unanswered,
    })
}

/// Where a person stands against one disease.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum State {
    /// Cannot be told: see `why`.
    Unknown,
    /// The schedule is not for somebody born on this day. It is not "nothing due".
    NotCovered,
    /// Not before `day`.
    NotYet,
    /// Due since `day`.
    Due,
    /// Overdue since `day`.
    Overdue,
    /// A dose is missing, and the person is past the age for it.
    PastLatestAge,
    /// Every dose of this schedule is recorded.
    Complete,
}

impl State {
    /// Every state.
    pub const ALL: [State; 7] = [
        State::Unknown,
        State::NotCovered,
        State::NotYet,
        State::Due,
        State::Overdue,
        State::PastLatestAge,
        State::Complete,
    ];
}

/// Why it cannot be told.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Why {
    /// Nothing is recorded of any dose, nor that there was none.
    NothingRecorded,
    /// Some entries may be withheld from this reader.
    EntriesWithheld,
    /// The day of birth is not known to the day.
    BirthDateNotKnown,
    /// A dose is recorded and which vaccine it was is not known.
    VaccineNotKnown,
    /// A dose against this disease has no day.
    DayNotKnown,
    /// The days recorded do not fit together.
    DaysDoNotFit,
}

impl Why {
    /// Every reason.
    pub const ALL: [Why; 6] = [
        Why::NothingRecorded,
        Why::EntriesWithheld,
        Why::BirthDateNotKnown,
        Why::VaccineNotKnown,
        Why::DayNotKnown,
        Why::DaysDoNotFit,
    ];
}

/// A dose that does not count in the schedule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NotCounted {
    /// The day it was given.
    pub on: String,
    /// `same-day`, `reported`, `too-young`, `too-old` or `too-soon`.
    pub why: &'static str,
}

/// Where a person stands against one disease, by a published schedule and what is recorded here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Standing {
    /// The disease.
    pub against: Disease,
    /// Where they stand.
    pub state: State,
    /// The day that `state` speaks of.
    pub day: Option<String>,
    /// Why it cannot be told.
    pub why: Option<Why>,
    /// The days of the doses that count.
    pub counted: Vec<String>,
    /// The doses that do not count, and why. Doses after the last of a course are not listed.
    pub not_counted: Vec<NotCounted>,
    /// What the figures leave out.
    pub note: &'static str,
    /// Where they are from.
    pub source: &'static str,
}

/// Day zero for the rules, which count days from any one fixed day.
const DAY_ZERO: jiff::civil::Date = jiff::civil::Date::constant(1970, 1, 1);

fn index(day: jiff::civil::Date) -> Option<i64> {
    DAY_ZERO.until(day).ok().map(|s| i64::from(s.get_days()))
}

fn day_at(index: i64) -> Option<String> {
    let span = jiff::Span::new().try_days(index).ok()?;
    DAY_ZERO.checked_add(span).ok().map(|d| d.to_string())
}

/// The day on which somebody born on `birth` reaches an age. When that month has no such day (29 February, the 31st) it is the
/// first day of the next one, so that nobody is taken for older than they are.
fn reaches(birth: jiff::civil::Date, age: Age) -> Option<jiff::civil::Date> {
    let years = jiff::Span::new()
        .years(i64::from(age.years))
        .months(i64::from(age.months));
    let mut day = birth.checked_add(years).ok()?;
    if day.day() < birth.day() {
        day = day.tomorrow().ok()?;
    }
    day.checked_add(jiff::Span::new().weeks(i64::from(age.weeks)))
        .ok()
}

/// A published course as the rules take it, for somebody born on `birth`.
fn schedule_for(course: &Course, birth: jiff::civil::Date) -> Option<rules::Schedule> {
    let born = index(birth)?;
    let days = |age: Age| index(reaches(birth, age)?)?.checked_sub(born);
    let mut steps = Vec::new();
    for d in course.doses {
        steps.push(rules::Step {
            earliest_age_days: days(d.counts_from)?,
            offered_age_days: days(d.offered_from)?,
            overdue_age_days: match d.should_have_by {
                Some(age) => Some(days(age)?),
                None => None,
            },
            // Given to somebody younger than an age: the last day is the one before.
            latest_age_days: match d.younger_than {
                Some(age) => Some(days(age)?.checked_sub(1_i64)?),
                None => None,
            },
            skip_if_late: d.skip_if_late,
            min_interval_days: d.counts_after_days,
            offered_interval_days: d.offered_after_days,
        });
    }
    Some(rules::Schedule {
        course: course.against.into(),
        steps,
        // A dose that somebody only said was given is not evidence that it was.
        count_reported: false,
        source: course.source.into(),
    })
}

fn history(standing: &[&VaccinationRecord]) -> rules::History {
    let entries: Vec<rules::Entry> = standing
        .iter()
        .filter(|r| r.outcome != Outcome::NoneBefore)
        .map(|r| rules::Entry {
            courses: r.against.iter().map(|d| d.as_str().to_string()).collect(),
            day: r
                .on
                .as_deref()
                .and_then(crate::clock::parse_day)
                .and_then(index),
            outcome: if r.outcome == Outcome::Given {
                rules::Outcome::Given
            } else {
                rules::Outcome::NotGiven {
                    reason: String::new(),
                }
            },
            evidence: if r.evidence == Evidence::Reported {
                rules::Evidence::Reported
            } else {
                rules::Evidence::Recorded
            },
        })
        .collect();
    if entries.iter().any(|e| e.outcome == rules::Outcome::Given) {
        rules::History::Entries(entries)
    } else {
        rules::History::NoneGiven
    }
}

/// Whether anybody looked at this disease: a dose of its own, or an entry that there was none before. A dose against
/// something else says nothing of it, and nor does one that was not given.
fn looked_at(standing: &[&VaccinationRecord], disease: Disease) -> bool {
    standing.iter().any(|r| {
        r.outcome == Outcome::NoneBefore
            || (r.outcome == Outcome::Given && r.against.contains(&disease))
    })
}

/// Why nothing can be told, before any schedule is looked at.
fn nothing_to_go_on(
    standing: &[&VaccinationRecord],
    whole: bool,
    birth: Option<jiff::civil::Date>,
) -> Option<Why> {
    let mut given = standing.iter().filter(|r| r.outcome == Outcome::Given);
    let looked = standing.iter().any(|r| r.outcome != Outcome::NotGiven);
    if !whole {
        Some(Why::EntriesWithheld)
    } else if birth.is_none() {
        Some(Why::BirthDateNotKnown)
    } else if !looked {
        // A dose that was not given says nothing of the ones before.
        Some(Why::NothingRecorded)
    } else if given.any(|r| r.against.contains(&Disease::NotKnown)) {
        Some(Why::VaccineNotKnown)
    } else {
        None
    }
}

/// Where a person stands in a published schedule, disease by disease, from what is recorded here. `whole` is false when an
/// entry may be withheld from this reader. `birth_date` counts only when it is known to the day.
///
/// Due means due by the schedule. It never means that the dose is safe for this person.
#[must_use]
pub fn stand(
    set: &Published,
    records: &[VaccinationRecord],
    whole: bool,
    birth_date: Option<&str>,
    today: jiff::civil::Date,
) -> Vec<Standing> {
    let standing: Vec<&VaccinationRecord> = records
        .iter()
        .filter(|r| r.status == Status::Recorded)
        .collect();
    let birth = birth_date.and_then(crate::clock::parse_day);
    let nothing = nothing_to_go_on(&standing, whole, birth);
    set.courses
        .iter()
        .filter_map(|course| {
            let mut out = Standing {
                against: Disease::parse(course.against)?,
                state: State::Unknown,
                day: None,
                why: nothing,
                counted: Vec::new(),
                not_counted: Vec::new(),
                note: course.note,
                source: course.source,
            };
            let too_early = birth
                .zip(course.born_from.and_then(crate::clock::parse_day))
                .is_some_and(|(b, from)| b < from);
            if too_early {
                out.state = State::NotCovered;
                out.why = None;
            } else if nothing.is_none() {
                if looked_at(&standing, out.against) {
                    one(&mut out, course, &standing, birth, today);
                } else {
                    out.why = Some(Why::NothingRecorded);
                }
            }
            Some(out)
        })
        .collect()
}

/// Work one disease out, into `out`.
fn one(
    out: &mut Standing,
    course: &Course,
    standing: &[&VaccinationRecord],
    birth: Option<jiff::civil::Date>,
    today: jiff::civil::Date,
) {
    let undated = standing
        .iter()
        .any(|r| r.outcome == Outcome::Given && r.on.is_none() && r.against.contains(&out.against));
    if undated {
        out.why = Some(Why::DayNotKnown);
        return;
    }
    out.why = Some(Why::DaysDoNotFit);
    let (Some(birth), Some(now)) = (birth, index(today)) else {
        return;
    };
    let Some(schedule) = schedule_for(course, birth) else {
        return;
    };
    let found = rules::standing(index(birth), &history(standing), &schedule, now);
    let (state, day) = match found.next {
        rules::Next::Unknown { .. } => return,
        rules::Next::NotYet { from_day } => (State::NotYet, Some(from_day)),
        rules::Next::Due { since_day } => (State::Due, Some(since_day)),
        rules::Next::Overdue { since_day } => (State::Overdue, Some(since_day)),
        rules::Next::PastLatestAge => (State::PastLatestAge, None),
        rules::Next::Complete => (State::Complete, None),
    };
    out.why = None;
    out.state = state;
    out.day = day.and_then(day_at);
    out.counted = found.counted.into_iter().filter_map(day_at).collect();
    out.not_counted = found
        .not_counted
        .into_iter()
        .filter_map(|n| {
            let why = match n.why {
                rules::Why::SameDay => "same-day",
                rules::Why::Reported => "reported",
                rules::Why::TooYoung => "too-young",
                rules::Why::TooOld => "too-old",
                rules::Why::TooSoon => "too-soon",
                // A booster that this schedule does not hold is no fault.
                rules::Why::Extra => return None,
            };
            Some(NotCounted {
                on: day_at(n.day)?,
                why,
            })
        })
        .collect();
}

#[cfg(test)]
mod tests {
    use super::*;
    use vaccination_safety::content::uk::ROUTINE;

    fn day(text: &str) -> jiff::civil::Date {
        crate::clock::parse_day(text).unwrap()
    }

    fn given(against: &[Disease], on: &str) -> VaccinationRecord {
        VaccinationRecord {
            outcome: Outcome::Given,
            vaccine: Some("a vaccine".into()),
            against: against.to_vec(),
            on: Some(on.into()),
            on_not_known_because: None,
            evidence: Evidence::SeenInARecord,
            because: None,
            batch: None,
            batch_not_recorded_because: None,
            expires: None,
            site: None,
            route: None,
            dose: None,
            asked: None,
            status: Status::Recorded,
        }
    }

    fn none_before(on: &str) -> VaccinationRecord {
        VaccinationRecord {
            outcome: Outcome::NoneBefore,
            vaccine: None,
            because: Some("the parent and the red book agree".into()),
            ..given(&[], on)
        }
    }

    fn faults(r: &VaccinationRecord) -> Vec<String> {
        validate(r, day("2026-12-24"))
    }

    fn at(records: &[VaccinationRecord], born: &str, today: &str, d: Disease) -> Standing {
        stand(&ROUTINE, records, true, Some(born), day(today))
            .into_iter()
            .find(|s| s.against == d)
            .unwrap()
    }

    #[test]
    fn every_word_is_serdes_and_every_course_of_a_schedule_has_one() {
        for d in Disease::ALL {
            assert_eq!(serde_json::json!(d), d.as_str());
            assert_eq!(Disease::parse(d.as_str()), Some(d));
        }
        for s in Status::ALL {
            assert_eq!(serde_json::json!(s), s.as_str());
        }
        for set in content::ALL {
            for c in set.courses {
                assert!(Disease::parse(c.against).is_some(), "{}", c.against);
            }
            let all = stand(set, &[], true, None, day("2026-12-24"));
            assert_eq!(all.len(), set.courses.len());
        }
    }

    #[test]
    fn a_dose_given_here_needs_its_batch_and_one_seen_elsewhere_does_not() {
        let seen = given(&[Disease::Measles], "2026-02-01");
        assert!(faults(&seen).is_empty(), "{:?}", faults(&seen));
        let here = VaccinationRecord {
            evidence: Evidence::GivenHere,
            ..seen
        };
        assert!(faults(&here)[0].contains("batch"));
        let told = VaccinationRecord {
            batch: Some("AB12".into()),
            ..here.clone()
        };
        assert!(faults(&told).is_empty());
        let why = VaccinationRecord {
            batch_not_recorded_because: Some("the label was torn".into()),
            ..here
        };
        assert!(faults(&why).is_empty());
        let both = VaccinationRecord {
            batch: Some("AB12".into()),
            ..why
        };
        assert!(faults(&both)[0].contains("not both"));
    }

    #[test]
    fn what_was_not_given_has_a_day_and_a_reason_and_nothing_of_a_dose() {
        let refused = VaccinationRecord {
            outcome: Outcome::NotGiven,
            evidence: Evidence::GivenHere,
            because: Some("a fever today".into()),
            ..given(&[Disease::Polio], "2026-02-01")
        };
        assert!(faults(&refused).is_empty(), "{:?}", faults(&refused));
        for bad in [
            VaccinationRecord {
                because: None,
                ..refused.clone()
            },
            VaccinationRecord {
                on: None,
                ..refused.clone()
            },
            VaccinationRecord {
                batch: Some("A".into()),
                ..refused.clone()
            },
            VaccinationRecord {
                against: vec![],
                ..refused
            },
            VaccinationRecord {
                because: None,
                ..none_before("2026-02-01")
            },
            VaccinationRecord {
                against: vec![Disease::Polio],
                ..none_before("2026-02-01")
            },
        ] {
            assert_eq!(faults(&bad).len(), 1, "{bad:?}: {:?}", faults(&bad));
        }
        assert!(faults(&none_before("2026-02-01")).is_empty());
    }

    #[test]
    fn a_dose_has_a_day_or_why_not_and_its_words_make_sense() {
        let dose = given(&[Disease::Polio], "2026-02-01");
        for bad in [
            VaccinationRecord {
                on: None,
                ..dose.clone()
            },
            VaccinationRecord {
                on: Some("2027-01-01".into()),
                ..dose.clone()
            },
            VaccinationRecord {
                on: Some("last spring".into()),
                ..dose.clone()
            },
            VaccinationRecord {
                vaccine: Some(" ".into()),
                ..dose.clone()
            },
            VaccinationRecord {
                batch: Some("x".repeat(BATCH_LIMIT + 1)),
                ..dose.clone()
            },
            VaccinationRecord {
                because: Some("why".into()),
                ..dose.clone()
            },
            VaccinationRecord {
                expires: Some("2027".into()),
                ..dose.clone()
            },
            VaccinationRecord {
                against: vec![Disease::Polio, Disease::Polio],
                ..dose.clone()
            },
            VaccinationRecord {
                against: vec![Disease::Polio, Disease::NotKnown],
                ..dose.clone()
            },
        ] {
            assert_eq!(faults(&bad).len(), 1, "{bad:?}: {:?}", faults(&bad));
        }
        let told = VaccinationRecord {
            on: None,
            on_not_known_because: Some("the card is lost".into()),
            ..dose
        };
        assert!(faults(&told).is_empty());
    }

    #[test]
    fn a_vial_is_expired_after_the_printed_day_or_the_end_of_the_printed_month() {
        let with = |on: &str, expires: &str| {
            VaccinationRecord {
                expires: Some(expires.into()),
                ..given(&[Disease::Polio], on)
            }
            .expired_when_given()
        };
        assert_eq!(with("2026-06-30", "2026-06-30"), Some(false));
        assert_eq!(with("2026-07-01", "2026-06-30"), Some(true));
        assert_eq!(with("2026-06-30", "2026-06"), Some(false));
        assert_eq!(with("2026-07-01", "2026-06"), Some(true));
        assert_eq!(
            given(&[Disease::Polio], "2026-07-01").expired_when_given(),
            None
        );
        let undated = VaccinationRecord {
            on: None,
            expires: Some("2026-06".into()),
            ..given(&[Disease::Polio], "2026-07-01")
        };
        assert_eq!(undated.expired_when_given(), None);
        let expired = VaccinationRecord {
            expires: Some("2026-06".into()),
            ..given(&[Disease::Polio], "2026-07-01")
        };
        assert_eq!(summarise([&expired].into_iter()).expired_when_given, 1);
        let refused = VaccinationRecord {
            outcome: Outcome::NotGiven,
            ..expired
        };
        assert_eq!(refused.expired_when_given(), None);
    }

    #[test]
    fn an_empty_list_and_one_all_in_error_are_not_recorded() {
        assert_eq!(summarise([].into_iter()).state, "not-recorded");
        let wrong = VaccinationRecord {
            status: Status::EnteredInError,
            ..given(&[Disease::Polio], "2026-02-01")
        };
        assert_eq!(summarise([&wrong].into_iter()).state, "not-recorded");
        let s = summarise([&given(&[Disease::Polio], "2026-02-01")].into_iter());
        assert_eq!((s.state, s.given, s.not_given), ("recorded", 1, 0));
    }

    #[test]
    fn the_questions_are_those_of_the_set_and_what_was_not_asked_is_said() {
        let asked = |live, answers: &[(&str, Answer)]| VaccinationRecord {
            asked: Some(Asked {
                set: ROUTINE.id.into(),
                live,
                answers: answers
                    .iter()
                    .map(|(k, a)| ((*k).to_string(), *a))
                    .collect(),
            }),
            ..given(&[Disease::Measles], "2026-02-01")
        };
        let general: Vec<&str> = ROUTINE
            .questions
            .iter()
            .filter(|q| !q.live_only)
            .map(|q| q.id)
            .collect();
        let no: Vec<(&str, Answer)> = general.iter().map(|q| (*q, Answer::No)).collect();
        assert_eq!(
            questions_found(&asked(false, &no)).unwrap().finding,
            "nothing-found"
        );
        // A live vaccine has more questions, and they were not asked.
        let live = questions_found(&asked(true, &no)).unwrap();
        assert_eq!((live.finding, live.unanswered.len()), ("unknown", 5));
        let yes = questions_found(&asked(false, &[(general[0], Answer::Yes)])).unwrap();
        assert!(yes.finding == "stop" || yes.finding == "unknown", "{yes:?}");
        assert_eq!(yes.stop.len() + yes.caution.len(), 1);
        assert_eq!(
            questions_found(&given(&[Disease::Polio], "2026-02-01")),
            None
        );
        assert!(faults(&asked(false, &no)).is_empty());
        assert_eq!(
            faults(&asked(false, &[("pregnant", Answer::No)])).len(),
            1,
            "only for a live one"
        );
        assert!(faults(&asked(true, &[("pregnant", Answer::No)])).is_empty());
        let mut other = asked(false, &no);
        other.asked.as_mut().unwrap().set = "mine".into();
        assert_eq!(faults(&other).len(), 1);
        assert_eq!(questions_found(&other), None);
    }

    #[test]
    fn nothing_recorded_is_unknown_and_never_due() {
        let why = |records: &[VaccinationRecord], whole, born: Option<&str>| {
            let all = stand(&ROUTINE, records, whole, born, day("2026-12-24"));
            let polio = all
                .into_iter()
                .find(|s| s.against == Disease::Polio)
                .unwrap();
            assert_eq!(polio.state, State::Unknown);
            polio.why.unwrap()
        };
        let born = Some("2026-01-10");
        let polio = given(&[Disease::Polio], "2026-03-10");
        assert_eq!(why(&[], true, born), Why::NothingRecorded);
        let refused = VaccinationRecord {
            outcome: Outcome::NotGiven,
            because: Some("w".into()),
            ..polio.clone()
        };
        assert_eq!(why(&[refused], true, born), Why::NothingRecorded);
        assert_eq!(
            why(std::slice::from_ref(&polio), false, born),
            Why::EntriesWithheld
        );
        for partial in [None, Some("2026"), Some("2026-01")] {
            assert_eq!(
                why(std::slice::from_ref(&polio), true, partial),
                Why::BirthDateNotKnown
            );
        }
        assert_eq!(
            why(&[given(&[Disease::NotKnown], "2026-03-10")], true, born),
            Why::VaccineNotKnown
        );
        let undated = VaccinationRecord { on: None, ..polio };
        assert_eq!(why(&[undated], true, born), Why::DayNotKnown);
        assert_eq!(
            why(&[given(&[Disease::Polio], "2025-12-31")], true, born),
            Why::DaysDoNotFit
        );
    }

    #[test]
    fn a_disease_with_no_dose_of_its_own_is_unknown_until_somebody_recorded_none_before() {
        let born = "2025-01-10";
        let flu = given(&[Disease::Influenza], "2026-10-01");
        for disease in [Disease::Polio, Disease::Tetanus, Disease::Measles] {
            let s = at(std::slice::from_ref(&flu), born, "2026-12-24", disease);
            assert_eq!(
                (s.state, s.why),
                (State::Unknown, Some(Why::NothingRecorded)),
                "{disease:?}"
            );
        }
        // A dose that was not given is no dose of its own either.
        let refused = VaccinationRecord {
            outcome: Outcome::NotGiven,
            because: Some("w".into()),
            ..given(&[Disease::Polio], "2026-03-10")
        };
        assert_eq!(
            at(&[flu.clone(), refused], born, "2026-12-24", Disease::Polio).why,
            Some(Why::NothingRecorded)
        );
        // Somebody looked and found none before: now it can be told.
        assert_eq!(
            at(
                &[flu, none_before("2026-09-01")],
                born,
                "2026-12-24",
                Disease::Polio
            )
            .state,
            State::Overdue
        );
    }

    #[test]
    fn the_first_dose_is_due_at_eight_weeks_and_the_next_four_weeks_after_it() {
        let born = "2026-01-10";
        let none = [none_before("2026-01-10")];
        let first = at(&none, born, "2026-03-06", Disease::Polio);
        assert_eq!(
            (first.state, first.day.as_deref()),
            (State::NotYet, Some("2026-03-07"))
        );
        assert_eq!(
            at(&none, born, "2026-03-07", Disease::Polio).state,
            State::Due
        );
        let one = [given(&[Disease::Polio], "2026-04-04")];
        let second = at(&one, born, "2026-04-05", Disease::Polio);
        assert_eq!(
            (second.state, second.day.as_deref()),
            (State::NotYet, Some("2026-05-02"))
        );
        assert_eq!(second.counted, ["2026-04-04"]);
        // By the first birthday all three should have been given: from the day after, it is overdue.
        assert_eq!(
            at(&one, born, "2027-01-10", Disease::Polio).state,
            State::Due
        );
        assert_eq!(
            at(&one, born, "2027-01-11", Disease::Polio).state,
            State::Overdue
        );
    }

    #[test]
    fn a_dose_only_reported_too_early_or_too_soon_does_not_count_and_says_so() {
        let born = "2026-01-10";
        let reported = VaccinationRecord {
            evidence: Evidence::Reported,
            ..given(&[Disease::Polio], "2026-03-10")
        };
        let early = given(&[Disease::Polio], "2026-02-01");
        // A first dose keeps no interval from one that was only reported; the next keeps 21 days from the one before.
        let first = given(&[Disease::Polio], "2026-03-30");
        let soon = given(&[Disease::Polio], "2026-04-19");
        let s = at(
            &[reported, early, first, soon],
            born,
            "2026-04-20",
            Disease::Polio,
        );
        let why: Vec<(&str, &str)> = s
            .not_counted
            .iter()
            .map(|n| (n.on.as_str(), n.why))
            .collect();
        assert_eq!(
            why,
            [
                ("2026-02-01", "too-young"),
                ("2026-03-10", "reported"),
                ("2026-04-19", "too-soon")
            ]
        );
        assert_eq!(s.counted, ["2026-03-30"]);
    }

    #[test]
    fn rotavirus_is_past_its_age_from_fifteen_weeks_and_hpv_is_only_for_those_born_later() {
        let none = [none_before("2026-01-10")];
        // Fifteen weeks after 10 January is 25 April: the last day is the 24th.
        assert_eq!(
            at(&none, "2026-01-10", "2026-04-24", Disease::Rotavirus).state,
            State::Due
        );
        assert_eq!(
            at(&none, "2026-01-10", "2026-04-25", Disease::Rotavirus).state,
            State::PastLatestAge
        );
        let old = at(
            &[none_before("2020-01-01")],
            "2006-08-31",
            "2026-12-24",
            Disease::Hpv,
        );
        assert_eq!((old.state, old.why), (State::NotCovered, None));
        assert_ne!(
            at(
                &[none_before("2020-01-01")],
                "2006-09-01",
                "2026-12-24",
                Disease::Hpv
            )
            .state,
            State::NotCovered
        );
        // Not covered is said even when nothing is recorded: it is a fact of the schedule.
        assert_eq!(
            at(&[], "1980-01-01", "2026-12-24", Disease::Measles).state,
            State::NotCovered
        );
    }

    #[test]
    fn an_age_is_never_reached_early_when_the_month_is_short() {
        let age = |years, months, weeks| Age {
            years,
            months,
            weeks,
        };
        assert_eq!(
            reaches(day("2024-02-29"), age(1, 0, 0)),
            Some(day("2025-03-01"))
        );
        assert_eq!(
            reaches(day("2026-08-31"), age(0, 6, 0)),
            Some(day("2027-03-01"))
        );
        assert_eq!(
            reaches(day("2026-01-10"), age(0, 0, 8)),
            Some(day("2026-03-07"))
        );
        assert_eq!(
            reaches(day("2026-01-10"), age(3, 4, 0)),
            Some(day("2029-05-10"))
        );
    }

    #[test]
    fn an_entry_in_error_counts_for_nothing_and_a_later_booster_is_no_fault() {
        let born = "2025-01-10";
        let wrong = VaccinationRecord {
            status: Status::EnteredInError,
            ..given(&[Disease::HepatitisB], "2025-03-10")
        };
        let doses =
            ["2025-03-10", "2025-04-10", "2025-05-10"].map(|d| given(&[Disease::HepatitisB], d));
        let mut all = vec![wrong];
        all.extend(doses);
        all.push(given(&[Disease::HepatitisB], "2026-05-10"));
        let s = at(&all, born, "2026-12-24", Disease::HepatitisB);
        assert_eq!(s.state, State::Complete);
        assert!(s.not_counted.is_empty(), "{s:?}");
        assert!(!s.note.is_empty() && s.source.contains("Green Book"));
    }

    #[test]
    fn a_state_is_read_back_from_its_word() {
        for status in Status::ALL {
            assert_eq!(Status::parse(status.as_str()), Some(status));
        }
        assert_eq!(Status::parse("given"), None);
    }

    #[test]
    fn the_limits_today_and_a_disease_not_known_alone_are_allowed() {
        let mut r = given(&[Disease::NotKnown], "2026-12-24");
        r.vaccine = Some("x".repeat(TEXT_LIMIT));
        r.batch = Some("x".repeat(BATCH_LIMIT));
        assert_eq!(faults(&r), Vec::<String>::new());
    }

    #[test]
    fn each_detail_of_a_dose_belongs_only_to_a_dose_given() {
        let says = "batch, expires, site, route and dose are only for a dose given";
        let details: [fn(&mut VaccinationRecord); 6] = [
            |r| r.batch = Some("B1".into()),
            |r| r.batch_not_recorded_because = Some("card lost".into()),
            |r| r.expires = Some("2027-01-01".into()),
            |r| r.site = Some("left arm".into()),
            |r| r.route = Some("intramuscular".into()),
            |r| r.dose = Some("0.5 mL".into()),
        ];
        for (n, detail) in details.iter().enumerate() {
            let mut r = none_before("2026-12-01");
            assert_eq!(faults(&r), Vec::<String>::new());
            detail(&mut r);
            assert!(faults(&r).iter().any(|f| f == says), "detail {n}");
        }
    }
}
