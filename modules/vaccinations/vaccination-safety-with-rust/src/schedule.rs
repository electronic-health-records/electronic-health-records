//! Where a person stands in a course of vaccination, by a schedule the caller supplies with its source.
//!
//! "Nobody looked" is **not** "never vaccinated": it is Unknown. A dose with no date, or with a blank course name, makes the
//! answer Unknown too, because it may or may not count. An appointment, an offer or a refusal is never a dose. A dose that does
//! not count is listed with the reason, never dropped.
//!
//! Days are whole days counted from any one fixed day, the same for every argument. The interval of a step runs from the last
//! dose given, whether or not that dose counted.
//!
//! When a dose **counts** and when it is **offered** are two things. A programme may offer a dose at eight weeks and still count
//! one given at six, or ask for four weeks between two and still count three. A dose that was given is judged by the first; the
//! next one is due by the second.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

const TOO_LARGE: &str = "a day is too large to work with";

/// How a dose is known. The order matters: of two on one day, the recorded one is looked at first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Evidence {
    /// In a record made by whoever gave it.
    Recorded,
    /// Somebody said so, and no record was seen.
    Reported,
}

/// What happened.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Outcome {
    /// The dose was given.
    Given,
    /// It was not: refused, postponed, missed.
    NotGiven {
        /// Why.
        reason: String,
    },
}

/// One entry in a vaccination record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    /// The courses the dose belongs to. A combined vaccine belongs to several.
    pub courses: Vec<String>,
    /// The day.
    pub day: Option<i64>,
    /// What happened.
    pub outcome: Outcome,
    /// How it is known.
    pub evidence: Evidence,
}

/// What is known of a person's vaccinations.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum History {
    /// Nobody looked, or it is not recorded.
    NotLooked,
    /// Somebody looked, and established that none was given.
    NoneGiven,
    /// These entries.
    Entries(Vec<Entry>),
}

/// One dose of a schedule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Step {
    /// The youngest age, in days, at which it counts.
    pub earliest_age_days: i64,
    /// The age, in days, from which it is offered.
    pub offered_age_days: i64,
    /// The age, in days, after which it is overdue, if the source gives one. Without one it is never called overdue, only due.
    pub overdue_age_days: Option<i64>,
    /// The oldest age, in days, at which it may be given, if there is one.
    pub latest_age_days: Option<i64>,
    /// Past the latest age, is this dose left out and the course carried on with the next? Otherwise the course stops there.
    pub skip_if_late: bool,
    /// The fewest days since any earlier dose of the course at which it counts.
    pub min_interval_days: i64,
    /// The days since any earlier dose of the course at which it is offered.
    pub offered_interval_days: i64,
}

/// A schedule for one course.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Schedule {
    /// The course.
    pub course: String,
    /// The doses, in order.
    pub steps: Vec<Step>,
    /// Does a dose that was only reported count?
    pub count_reported: bool,
    /// Where this comes from.
    pub source: String,
}

/// Why a dose does not count.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Why {
    /// Another entry has the same day: one dose written twice, or two on one day.
    SameDay,
    /// It was only reported, and the schedule does not count those.
    Reported,
    /// The course was already complete.
    Extra,
    /// The person was younger than the step allows.
    TooYoung,
    /// The person was older than the step allows.
    TooOld,
    /// Too soon after the dose before.
    TooSoon,
}

/// A dose that does not count.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotCounted {
    /// The day.
    pub day: i64,
    /// Why.
    pub why: Why,
}

/// The next dose.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Next {
    /// Cannot be told, and why. Never read as complete, nor as due.
    Unknown {
        /// Why.
        reason: String,
    },
    /// Not before this day.
    NotYet {
        /// The first day.
        from_day: i64,
    },
    /// Due.
    Due {
        /// Since this day.
        since_day: i64,
    },
    /// Overdue.
    Overdue {
        /// The last day on which it was not overdue.
        since_day: i64,
    },
    /// A dose is missing, and the person is past the age at which it may be given.
    PastLatestAge,
    /// Every dose of the schedule was given.
    Complete,
}

/// Where a person stands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Standing {
    /// The days of the doses that count.
    pub counted: Vec<i64>,
    /// The doses that do not, and why.
    pub not_counted: Vec<NotCounted>,
    /// Entries for this course that say the dose was not given.
    pub not_given: usize,
    /// The next dose.
    pub next: Next,
}

fn same(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

fn check_schedule(schedule: &Schedule) -> Result<(), &'static str> {
    if schedule.course.trim().is_empty() || schedule.source.trim().is_empty() {
        return Err("the schedule names no course or no source");
    }
    let usable = |s: &Step| {
        s.earliest_age_days >= 0
            && s.offered_age_days >= s.earliest_age_days
            && s.overdue_age_days.is_none_or(|o| o >= s.offered_age_days)
            && s.latest_age_days.is_none_or(|l| l >= s.offered_age_days)
            && s.min_interval_days >= 0
            && s.offered_interval_days >= s.min_interval_days
            && (!s.skip_if_late || s.latest_age_days.is_some())
    };
    // A course that ends in a dose that may be left out would call itself complete with that dose missing.
    let open_ended = schedule.steps.last().is_none_or(|s| s.skip_if_late);
    if open_ended || !schedule.steps.iter().all(usable) {
        return Err("the schedule has no doses, or a dose whose days make no sense");
    }
    Ok(())
}

/// The doses given in this course, in order of day.
fn given(
    history: &History,
    course: &str,
    birth: i64,
    today: i64,
) -> Result<Vec<(i64, Evidence)>, &'static str> {
    let entries = match history {
        History::NotLooked => return Err("nobody looked at the vaccination history"),
        History::NoneGiven => return Ok(Vec::new()),
        History::Entries(entries) if entries.is_empty() => {
            return Err("the history says there are entries and holds none");
        }
        History::Entries(entries) => entries,
    };
    let mut doses = Vec::new();
    for entry in entries.iter().filter(|e| e.outcome == Outcome::Given) {
        if entry.courses.is_empty() || entry.courses.iter().any(|c| says_nothing(c)) {
            return Err("a dose was given and what it was is not recorded");
        }
        if !entry.courses.iter().any(|c| same(c, course)) {
            continue;
        }
        let day = entry.day.ok_or("a dose has no date")?;
        if day < birth || day > today {
            return Err("a dose is dated before birth or after today");
        }
        doses.push((day, entry.evidence));
    }
    doses.sort_unstable();
    Ok(doses)
}

/// Is this dose left out at this age, so that the course goes on with the next?
fn left_out(step: &Step, age: i64) -> bool {
    step.skip_if_late && step.latest_age_days.is_some_and(|latest| age > latest)
}

/// Whether a dose that may be left out cannot be offered within its age at all, because of the spacing from the last
/// one: the course goes on to the next, as it will once that age has passed.
fn cannot_be_offered(step: &Step, birth: i64, last: Option<i64>) -> bool {
    let (true, Some(latest), Some(last)) = (step.skip_if_late, step.latest_age_days, last) else {
        return false;
    };
    match (
        birth.checked_add(latest),
        last.checked_add(step.offered_interval_days),
    ) {
        (Some(latest), Some(spaced)) => spaced > latest,
        _ => false,
    }
}

type Worked = (Vec<i64>, Vec<NotCounted>, Next);

fn work_out(
    birth: Option<i64>,
    history: &History,
    schedule: &Schedule,
    today: i64,
) -> Result<Worked, &'static str> {
    check_schedule(schedule)?;
    let birth = birth.ok_or("the date of birth is not known")?;
    if birth > today {
        return Err("the date of birth is after today");
    }
    let mut steps = schedule.steps.iter().peekable();
    let mut counted = Vec::new();
    let mut not_counted = Vec::new();
    let mut last: Option<i64> = None;
    for (day, evidence) in given(history, &schedule.course, birth, today)? {
        let age = day.checked_sub(birth).ok_or(TOO_LARGE)?;
        let gap = match last {
            Some(l) => Some(day.checked_sub(l).ok_or(TOO_LARGE)?),
            None => None,
        };
        while steps.next_if(|s| left_out(s, age)).is_some() {}
        let why = match steps.peek() {
            _ if gap == Some(0) => Some(Why::SameDay),
            _ if evidence == Evidence::Reported && !schedule.count_reported => Some(Why::Reported),
            None => Some(Why::Extra),
            Some(s) if age < s.earliest_age_days => Some(Why::TooYoung),
            Some(s) if s.latest_age_days.is_some_and(|l| age > l) => Some(Why::TooOld),
            Some(s) if gap.is_some_and(|g| g < s.min_interval_days) => Some(Why::TooSoon),
            Some(_) => None,
        };
        match why {
            Some(why) => not_counted.push(NotCounted { day, why }),
            None => {
                counted.push(day);
                steps.next();
            }
        }
        last = Some(day);
    }
    let age = today.checked_sub(birth).ok_or(TOO_LARGE)?;
    while steps
        .next_if(|s| left_out(s, age) || cannot_be_offered(s, birth, last))
        .is_some()
    {}
    let next = match steps.peek() {
        Some(step) => next_dose(step, birth, last, today)?,
        None => Next::Complete,
    };
    Ok((counted, not_counted, next))
}

fn next_dose(step: &Step, birth: i64, last: Option<i64>, today: i64) -> Result<Next, &'static str> {
    let at_age = |days: i64| birth.checked_add(days).ok_or(TOO_LARGE);
    let mut from = at_age(step.offered_age_days)?;
    if let Some(last) = last {
        let spaced = last.checked_add(step.offered_interval_days);
        from = from.max(spaced.ok_or(TOO_LARGE)?);
    }
    if let Some(latest) = step.latest_age_days {
        let latest = at_age(latest)?;
        if today > latest || from > latest {
            return Ok(Next::PastLatestAge);
        }
    }
    if today < from {
        return Ok(Next::NotYet { from_day: from });
    }
    if let Some(overdue) = step.overdue_age_days {
        // A dose that could not be given until after the overdue age is not overdue on the first day it can be.
        let overdue = at_age(overdue)?.max(from);
        if today > overdue {
            return Ok(Next::Overdue { since_day: overdue });
        }
    }
    Ok(Next::Due { since_day: from })
}

/// Work out where a person stands in a course. Pure.
///
/// Due means due by the schedule. It never means that the dose is safe for this person: see [`crate::screen`].
#[must_use]
pub fn standing(
    birth_day: Option<i64>,
    history: &History,
    schedule: &Schedule,
    today: i64,
) -> Standing {
    let not_given = match history {
        History::Entries(entries) => entries
            .iter()
            .filter(|e| {
                e.outcome != Outcome::Given && e.courses.iter().any(|c| same(c, &schedule.course))
            })
            .count(),
        History::NotLooked | History::NoneGiven => 0,
    };
    let (counted, not_counted, next) = work_out(birth_day, history, schedule, today)
        .unwrap_or_else(|reason| {
            let reason = reason.to_string();
            (Vec::new(), Vec::new(), Next::Unknown { reason })
        });
    Standing {
        counted,
        not_counted,
        not_given,
        next,
    }
}
