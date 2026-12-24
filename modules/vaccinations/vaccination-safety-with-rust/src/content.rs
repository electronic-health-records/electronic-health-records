//! Published clinical content, copied from the documents named here and nowhere else.
//!
//! Every figure names the document it came from. **No clinician has reviewed the copying**, and [`Published::reviewed_by`] says
//! so until one does. Guidance changes: a caller shows the edition and the day it was read beside every answer. The rules in
//! the other modules hold no clinical figure; they take one from here, or from the caller.

pub mod uk;

use crate::screen::IfYes;

/// Every set held here. One that is superseded stays, because a record may name the set that its answers are to.
pub const ALL: &[Published] = &[uk::ROUTINE];

/// The set with this name.
#[must_use]
pub fn find(id: &str) -> Option<&'static Published> {
    ALL.iter().find(|p| p.id == id)
}

/// An age, in whole years, months and weeks. The caller turns it into a day with the date of birth and a calendar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Age {
    /// Years.
    pub years: u8,
    /// Months.
    pub months: u8,
    /// Weeks.
    pub weeks: u8,
}

/// One dose of a published course.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dose {
    /// The youngest age at which it counts.
    pub counts_from: Age,
    /// The age from which it is offered.
    pub offered_from: Age,
    /// The age by which the source says it should have been given, if the source says.
    pub should_have_by: Option<Age>,
    /// Given only to somebody younger than this, if the source says.
    pub younger_than: Option<Age>,
    /// Past that age, does the course go on with the next dose?
    pub skip_if_late: bool,
    /// The fewest days since the dose before at which it counts.
    pub counts_after_days: i64,
    /// The days since the dose before at which it is offered.
    pub offered_after_days: i64,
}

/// A published course of doses against one disease.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Course {
    /// The disease, as a word that a program can compare.
    pub against: &'static str,
    /// Only for people born on or after this day (`YYYY-MM-DD`), if it is not for everybody.
    pub born_from: Option<&'static str>,
    /// The doses, in order.
    pub doses: &'static [Dose],
    /// Which document says so, and where in it.
    pub source: &'static str,
    /// What the figures leave out, which a reader must know. Never empty.
    pub note: &'static str,
}

/// A published question before a dose.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Asked {
    /// A stable name.
    pub id: &'static str,
    /// The words. They are ours, and say what the source says.
    pub text: &'static str,
    /// What a "yes" means.
    pub if_yes: IfYes,
    /// Asked only before a live vaccine.
    pub live_only: bool,
    /// Which document says so, and where in it.
    pub source: &'static str,
}

/// A document that was read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Document {
    /// Its title.
    pub title: &'static str,
    /// Its edition, as the document gives it.
    pub edition: &'static str,
    /// Where it was read.
    pub url: &'static str,
}

/// A set of published content.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Published {
    /// A stable name, which changes when the figures do.
    pub id: &'static str,
    /// Its title.
    pub title: &'static str,
    /// Who publishes the documents.
    pub publisher: &'static str,
    /// The documents.
    pub documents: &'static [Document],
    /// The day they were read (`YYYY-MM-DD`).
    pub read_on: &'static str,
    /// The licence and the acknowledgement that it asks for.
    pub licence: &'static str,
    /// The clinician who checked the figures against the documents. `None`: nobody has.
    pub reviewed_by: Option<&'static str>,
    /// What the documents cover and this does not, in words for a reader.
    pub not_covered: &'static [&'static str],
    /// The courses.
    pub courses: &'static [Course],
    /// The questions before a dose.
    pub questions: &'static [Asked],
    /// The coldest a vaccine may be kept, in degrees Celsius.
    pub store_from_celsius: f64,
    /// The warmest, in degrees Celsius.
    pub store_to_celsius: f64,
}
