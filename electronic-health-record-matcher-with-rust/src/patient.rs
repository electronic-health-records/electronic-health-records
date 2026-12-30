//! The thin, matchable patient identity record. This is also the API DTO.

use serde::{Deserialize, Serialize};

use crate::normalize::is_usable_name;

/// FHIR `Patient.gender` (administrative sex).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AdministrativeSex {
    /// Male.
    Male,
    /// Female.
    Female,
    /// Another administrative sex.
    Other,
    /// Not known, or no usable answer was given. Never read as a specific sex.
    Unknown,
}

/// A name. `given` keeps order: the first is the first given name and the rest are the middle names. `family` is a
/// single string.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HumanName {
    /// The family name, if known.
    #[serde(default)]
    pub family: Option<String>,
    /// The given names, in order: the first given name, then any middle names.
    #[serde(default)]
    pub given: Vec<String>,
    /// Which of `given` the person goes by, written as it is there. Many people use a middle name for most purposes.
    /// Absent means that nobody recorded it, and never that they go by the first.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub goes_by: Option<String>,
    /// Whether somebody explicitly recorded that this person has no middle name (GN-4).
    /// Absent or `false` means nobody recorded that, which is not the same as having none.
    /// Never set alongside middle names (`given.len() > 1`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub no_middle_name: bool,
}

impl HumanName {
    /// The middle names: every given name after the first.
    #[must_use]
    pub fn middle(&self) -> &[String] {
        self.given.get(1..).unwrap_or(&[])
    }

    /// Whether the name gone by, if there is one, is one of the given names.
    #[must_use]
    pub fn goes_by_is_a_given_name(&self) -> bool {
        self.goes_by.as_ref().is_none_or(|n| self.given.contains(n))
    }

    /// Whether `no_middle_name` agrees with `given`: never true when any middle name is recorded (GN-4).
    #[must_use]
    pub fn middle_name_is_consistent(&self) -> bool {
        !(self.no_middle_name && !self.middle().is_empty())
    }

    /// The given names another record may hold as this person's first: the first one, and the one gone by.
    /// One that is not among the given names is not used.
    pub(crate) fn may_be_first(&self) -> impl Iterator<Item = &String> {
        let first = self.given.iter().find(|s| is_usable_name(s));
        let used = self
            .goes_by
            .as_ref()
            .filter(|n| self.given.contains(n) && is_usable_name(n) && Some(*n) != first);
        first.into_iter().chain(used)
    }
}

/// An identifier such as an national health number or a medical record number.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Identifier {
    /// The identifier's system, such as the national health number system URI.
    pub system: String,
    /// The identifier's value within that system.
    pub value: String,
}

/// An address. Only the postcode takes part in matching.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Address {
    /// The postcode, if known.
    #[serde(default)]
    pub postal_code: Option<String>,
}

/// A phone number or email address.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Telecom {
    /// The kind of contact, such as `phone` or `email`.
    pub system: String,
    /// The number or address.
    pub value: String,
}

/// The identity record. `birth_date` is ISO 8601 and may be partial
/// (`YYYY`, `YYYY-MM`, `YYYY-MM-DD`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Patient {
    /// The record's id once it is stored; absent before.
    #[serde(default)]
    pub id: Option<String>,
    /// The person's names. A record may carry several.
    #[serde(default)]
    pub names: Vec<HumanName>,
    /// The birth date, if known.
    #[serde(default)]
    pub birth_date: Option<String>,
    /// The administrative sex, if known. Absent is not the same as unknown.
    #[serde(default)]
    pub sex: Option<AdministrativeSex>,
    /// Identifiers such as an national health number or a medical record number.
    #[serde(default)]
    pub identifiers: Vec<Identifier>,
    /// Addresses; only the postcode takes part in matching.
    #[serde(default)]
    pub addresses: Vec<Address>,
    /// Phone numbers and email addresses.
    #[serde(default)]
    pub telecom: Vec<Telecom>,
    /// The names and birth date are temporary, set by a person for someone who cannot yet be
    /// identified. They are held for care and are not evidence of who the person is: the matcher
    /// treats them as absent, because a safe temporary name looks like a real one.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub temporary_identity: bool,
    /// The date of death from a report the owner of this record holds, as `YYYY`, `YYYY-MM` or
    /// `YYYY-MM-DD`. Weak evidence of who the person is, and only that: it says nothing about whether
    /// the report is true, and the report itself lives apart from identity.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub death_date: Option<String>,
    /// Whether this person was born alone, or is a twin, a triplet or one of more, and in what order. Absent means that
    /// nobody recorded it, which is not the same as [`BirthKind::Single`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub multiple_birth: Option<MultipleBirth>,
}

/// How many babies one pregnancy had: every one of them, those who died included, as FHIR counts them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BirthKind {
    /// One baby. Somebody said so: not recorded is an absent [`Patient::multiple_birth`].
    Single,
    /// One of two.
    Twin,
    /// One of three.
    Triplet,
    /// One of four.
    Quadruplet,
    /// One of five.
    Quintuplet,
    /// One of six.
    Sextuplet,
    /// One of seven.
    Septuplet,
    /// One of eight.
    Octuplet,
    /// One of nine.
    Nonuplet,
    /// One of several, and how many is not known or is more than nine.
    Multiple,
}

impl BirthKind {
    /// Every kind, fewest babies first and [`BirthKind::Multiple`] last.
    pub const ALL: [Self; 10] = [
        Self::Single,
        Self::Twin,
        Self::Triplet,
        Self::Quadruplet,
        Self::Quintuplet,
        Self::Sextuplet,
        Self::Septuplet,
        Self::Octuplet,
        Self::Nonuplet,
        Self::Multiple,
    ];

    /// How many babies there were, or `None` where the kind does not say.
    #[must_use]
    pub const fn count(self) -> Option<u8> {
        match self {
            Self::Single => Some(1),
            Self::Twin => Some(2),
            Self::Triplet => Some(3),
            Self::Quadruplet => Some(4),
            Self::Quintuplet => Some(5),
            Self::Sextuplet => Some(6),
            Self::Septuplet => Some(7),
            Self::Octuplet => Some(8),
            Self::Nonuplet => Some(9),
            Self::Multiple => None,
        }
    }

    /// The kind for a number of babies: [`BirthKind::Multiple`] past nine, and `None` for zero.
    #[must_use]
    pub fn of(count: u32) -> Option<Self> {
        if count == 0 {
            return None;
        }
        Some(
            Self::ALL
                .into_iter()
                .find(|k| k.count().is_some_and(|c| u32::from(c) == count))
                .unwrap_or(Self::Multiple),
        )
    }
}

/// A person's place in the birth they came from: a twin, and which one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct MultipleBirth {
    /// How many babies there were.
    pub kind: BirthKind,
    /// Which of them this person was, counted from 1 in the order of birth. Absent where nobody recorded it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<u8>,
}

impl MultipleBirth {
    /// Whether the order can be true: absent, or from 1 to the number of babies, and never beside a single birth.
    #[must_use]
    pub fn order_is_possible(&self) -> bool {
        match (self.kind, self.order) {
            (_, None) => true,
            (BirthKind::Single, Some(_)) => false,
            (kind, Some(order)) => order >= 1 && kind.count().is_none_or(|count| order <= count),
        }
    }

    /// The order, where it can be true.
    fn usable_order(&self) -> Option<u8> {
        self.order.filter(|_| self.order_is_possible())
    }

    /// Whether the two cannot be one person's: both say which baby this was, and they are not the same one.
    #[must_use]
    pub fn is_another_baby(&self, other: &Self) -> bool {
        matches!((self.usable_order(), other.usable_order()), (Some(a), Some(b)) if a != b)
    }

    /// Whether the two disagree in any way: a different baby, another number of babies, or a single birth against one of
    /// several. A number that is not known disagrees with none but a single birth.
    #[must_use]
    pub fn differs(&self, other: &Self) -> bool {
        let single = |b: &Self| b.kind == BirthKind::Single;
        single(self) != single(other)
            || matches!((self.kind.count(), other.kind.count()), (Some(a), Some(b)) if a != b)
            || self.is_another_baby(other)
    }
}
