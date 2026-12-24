//! The United Kingdom's routine childhood schedule, and the questions before a dose, from the UK Health Security Agency.
//!
//! For children born on or after 1 January 2025, whose whole routine is the one published now, and for two single doses in
//! adolescence. Everybody else is **not covered**, which is not the same as nothing due. **No clinician has reviewed this.**

use super::{Age, Asked, Course, Document, Dose, Published};
use crate::screen::IfYes;

const fn weeks(weeks: u8) -> Age {
    Age {
        years: 0,
        months: 0,
        weeks,
    }
}

const fn years(years: u8, months: u8) -> Age {
    Age {
        years,
        months,
        weeks: 0,
    }
}

/// Three doses in the first year, then the first booster before school.
const PRIMARY_AND_BOOSTER: &[Dose] = &[
    Dose {
        counts_from: weeks(6),
        offered_from: weeks(8),
        should_have_by: Some(years(1, 0)),
        younger_than: None,
        skip_if_late: false,
        counts_after_days: 0,
        offered_after_days: 0,
    },
    Dose {
        counts_from: weeks(6),
        offered_from: weeks(12),
        should_have_by: Some(years(1, 0)),
        younger_than: None,
        skip_if_late: false,
        counts_after_days: 21,
        offered_after_days: 28,
    },
    Dose {
        counts_from: weeks(6),
        offered_from: weeks(16),
        should_have_by: Some(years(1, 0)),
        younger_than: None,
        skip_if_late: false,
        counts_after_days: 21,
        offered_after_days: 28,
    },
    Dose {
        counts_from: years(3, 4),
        offered_from: years(3, 4),
        should_have_by: None,
        younger_than: None,
        skip_if_late: false,
        counts_after_days: 365,
        offered_after_days: 365,
    },
];

/// Three doses in the first year, then one after the first birthday.
const PRIMARY_AND_HIB_BOOSTER: &[Dose] = &[
    Dose {
        counts_from: weeks(6),
        offered_from: weeks(8),
        should_have_by: Some(years(1, 0)),
        younger_than: None,
        skip_if_late: false,
        counts_after_days: 0,
        offered_after_days: 0,
    },
    Dose {
        counts_from: weeks(6),
        offered_from: weeks(12),
        should_have_by: Some(years(1, 0)),
        younger_than: None,
        skip_if_late: false,
        counts_after_days: 21,
        offered_after_days: 28,
    },
    Dose {
        counts_from: weeks(6),
        offered_from: weeks(16),
        should_have_by: Some(years(1, 0)),
        younger_than: None,
        skip_if_late: false,
        counts_after_days: 21,
        offered_after_days: 28,
    },
    Dose {
        counts_from: years(1, 0),
        offered_from: years(1, 6),
        should_have_by: Some(years(2, 0)),
        younger_than: None,
        skip_if_late: false,
        counts_after_days: 21,
        offered_after_days: 28,
    },
];

/// Three doses in the first year.
const PRIMARY: &[Dose] = &[
    Dose {
        counts_from: weeks(6),
        offered_from: weeks(8),
        should_have_by: Some(years(1, 0)),
        younger_than: None,
        skip_if_late: false,
        counts_after_days: 0,
        offered_after_days: 0,
    },
    Dose {
        counts_from: weeks(6),
        offered_from: weeks(12),
        should_have_by: Some(years(1, 0)),
        younger_than: None,
        skip_if_late: false,
        counts_after_days: 21,
        offered_after_days: 28,
    },
    Dose {
        counts_from: weeks(6),
        offered_from: weeks(16),
        should_have_by: Some(years(1, 0)),
        younger_than: None,
        skip_if_late: false,
        counts_after_days: 21,
        offered_after_days: 28,
    },
];

/// Two doses in the first year, then one after the first birthday.
const MENINGOCOCCAL_B: &[Dose] = &[
    Dose {
        counts_from: weeks(6),
        offered_from: weeks(8),
        should_have_by: Some(years(1, 0)),
        younger_than: Some(years(2, 0)),
        skip_if_late: false,
        counts_after_days: 0,
        offered_after_days: 0,
    },
    Dose {
        counts_from: weeks(6),
        offered_from: weeks(12),
        should_have_by: Some(years(1, 0)),
        younger_than: Some(years(2, 0)),
        skip_if_late: false,
        counts_after_days: 21,
        offered_after_days: 28,
    },
    Dose {
        counts_from: years(1, 0),
        offered_from: years(1, 0),
        should_have_by: None,
        younger_than: Some(years(2, 0)),
        skip_if_late: false,
        counts_after_days: 28,
        offered_after_days: 28,
    },
];

/// One dose in the first year, left out when it was missed, then one after the first birthday.
const PNEUMOCOCCAL: &[Dose] = &[
    Dose {
        counts_from: weeks(12),
        offered_from: weeks(16),
        should_have_by: Some(years(1, 0)),
        younger_than: Some(years(1, 0)),
        skip_if_late: true,
        counts_after_days: 0,
        offered_after_days: 0,
    },
    Dose {
        counts_from: years(1, 0),
        offered_from: years(1, 0),
        should_have_by: None,
        younger_than: Some(years(2, 0)),
        skip_if_late: false,
        counts_after_days: 0,
        offered_after_days: 28,
    },
];

/// Two doses, each with an age limit.
const ROTAVIRUS: &[Dose] = &[
    Dose {
        counts_from: weeks(6),
        offered_from: weeks(8),
        should_have_by: None,
        younger_than: Some(weeks(15)),
        skip_if_late: false,
        counts_after_days: 0,
        offered_after_days: 0,
    },
    Dose {
        counts_from: weeks(6),
        offered_from: weeks(12),
        should_have_by: None,
        younger_than: Some(weeks(24)),
        skip_if_late: false,
        counts_after_days: 28,
        offered_after_days: 28,
    },
];

/// One dose from the first birthday and one from eighteen months.
const MMR: &[Dose] = &[
    Dose {
        counts_from: years(1, 0),
        offered_from: years(1, 0),
        should_have_by: Some(years(2, 0)),
        younger_than: None,
        skip_if_late: false,
        counts_after_days: 0,
        offered_after_days: 0,
    },
    Dose {
        counts_from: years(1, 6),
        offered_from: years(1, 6),
        should_have_by: Some(years(2, 0)),
        younger_than: None,
        skip_if_late: false,
        counts_after_days: 28,
        offered_after_days: 28,
    },
];

/// Two doses from the first birthday.
const VARICELLA: &[Dose] = &[
    Dose {
        counts_from: years(1, 0),
        offered_from: years(1, 0),
        should_have_by: Some(years(2, 0)),
        younger_than: None,
        skip_if_late: false,
        counts_after_days: 0,
        offered_after_days: 0,
    },
    Dose {
        counts_from: years(1, 0),
        offered_from: years(1, 6),
        should_have_by: Some(years(2, 0)),
        younger_than: None,
        skip_if_late: false,
        counts_after_days: 28,
        offered_after_days: 28,
    },
];

/// One dose in adolescence.
const MENINGOCOCCAL_ACWY: &[Dose] = &[Dose {
    counts_from: years(10, 0),
    offered_from: years(14, 0),
    should_have_by: None,
    younger_than: Some(years(25, 0)),
    skip_if_late: false,
    counts_after_days: 0,
    offered_after_days: 0,
}];

/// One dose in adolescence.
const HPV: &[Dose] = &[Dose {
    counts_from: years(9, 0),
    offered_from: years(12, 0),
    should_have_by: None,
    younger_than: Some(years(25, 0)),
    skip_if_late: false,
    counts_after_days: 0,
    offered_after_days: 0,
}];

const COURSES: &[Course] = &[
    Course {
        against: "diphtheria",
        born_from: Some("2025-01-01"),
        doses: PRIMARY_AND_BOOSTER,
        source: "Green Book chapter 11, 30 March 2026: tables 1 and 2, and Intervals between vaccines; chapter 15, 30 May 2025: Primary immunisation, Reinforcing immunisation, Delayed or missed vaccinations",
        note: "The dose at 18 months is given for Hib and does not count here: chapter 15 asks for two more after it. A second booster is due around 14 years and is not worked out here. In a child who started late, the first booster counts one year after the third dose. The first dose may count from six weeks; it is offered at eight.",
    },
    Course {
        against: "tetanus",
        born_from: Some("2025-01-01"),
        doses: PRIMARY_AND_BOOSTER,
        source: "Green Book chapter 11, 30 March 2026: tables 1 and 2, and Intervals between vaccines; chapter 15, 30 May 2025: Primary immunisation, Reinforcing immunisation, Delayed or missed vaccinations",
        note: "The dose at 18 months is given for Hib and does not count here: chapter 15 asks for two more after it. A second booster is due around 14 years and is not worked out here. In a child who started late, the first booster counts one year after the third dose. The first dose may count from six weeks; it is offered at eight.",
    },
    Course {
        against: "pertussis",
        born_from: Some("2025-01-01"),
        doses: PRIMARY_AND_BOOSTER,
        source: "Green Book chapter 11, 30 March 2026: tables 1 and 2, and Intervals between vaccines; chapter 15, 30 May 2025: Primary immunisation, Reinforcing immunisation, Delayed or missed vaccinations",
        note: "The dose at 18 months is given for Hib and does not count here: chapter 15 asks for two more after it. A second booster is due around 14 years and is not worked out here. In a child who started late, the first booster counts one year after the third dose. The first dose may count from six weeks; it is offered at eight.",
    },
    Course {
        against: "polio",
        born_from: Some("2025-01-01"),
        doses: PRIMARY_AND_BOOSTER,
        source: "Green Book chapter 11, 30 March 2026: tables 1 and 2, and Intervals between vaccines; chapter 15, 30 May 2025: Primary immunisation, Reinforcing immunisation, Delayed or missed vaccinations",
        note: "The dose at 18 months is given for Hib and does not count here: chapter 15 asks for two more after it. A second booster is due around 14 years and is not worked out here. In a child who started late, the first booster counts one year after the third dose. The first dose may count from six weeks; it is offered at eight. Oral polio vaccine given abroad since 2016 does not count, and this cannot tell it apart.",
    },
    Course {
        against: "hib",
        born_from: Some("2025-01-01"),
        doses: PRIMARY_AND_HIB_BOOSTER,
        source: "Green Book chapter 11, 30 March 2026: tables 1 and 2, and Intervals between vaccines; Hib chapter, 4 March 2026: Primary immunisation",
        note: "The last dose is not needed when one of the first three was given after the first birthday; this still asks for it. Not needed from ten years of age.",
    },
    Course {
        against: "hepatitis-b",
        born_from: Some("2025-01-01"),
        doses: PRIMARY,
        source: "Green Book chapter 11, 30 March 2026: tables 1 and 2, and Intervals between vaccines",
        note: "A baby born to a mother with hepatitis B needs more doses, from birth, and those are not worked out here.",
    },
    Course {
        against: "meningococcal-b",
        born_from: Some("2025-01-01"),
        doses: MENINGOCOCCAL_B,
        source: "Green Book chapter 22, 22 October 2026: table 2, and Vaccination of individuals with unknown or incomplete vaccination status; chapter 11, 30 March 2026: Intervals between vaccines",
        note: "A child who had fewer than two doses before the first birthday needs two after it, four weeks apart; this may ask for three in all. Not worked out from the second birthday.",
    },
    Course {
        against: "pneumococcal",
        born_from: Some("2025-01-01"),
        doses: PNEUMOCOCCAL,
        source: "Green Book pneumococcal chapter, 16 October 2026: Dosage and schedule, and the advice for children with an unknown or incomplete history",
        note: "A dose before 12 weeks does not count. A child in a clinical risk group needs more doses. Offered at 65 years as well, which is not worked out here.",
    },
    Course {
        against: "rotavirus",
        born_from: Some("2025-01-01"),
        doses: ROTAVIRUS,
        source: "Green Book chapter 27b, August 2015: Dosage and schedule; schedule from 1 September 2026, footnote 2",
        note: "A live vaccine. The result of the SCID screening is checked first. A baby whose first dose was given by mistake at 15 weeks or later should still have the second before 24 weeks; this does not offer it.",
    },
    Course {
        against: "measles",
        born_from: Some("2025-01-01"),
        doses: MMR,
        source: "Green Book chapter 11, 30 March 2026: tables 1 and 2, and Schedule flexibility; chapter 21, 2 April 2026: Young children",
        note: "A dose before the first birthday does not count. Chapter 21 also accepts two doses before 18 months when they are three months apart; chapter 11 asks for one after 18 months, and this follows chapter 11. MMR and MMRV both count.",
    },
    Course {
        against: "mumps",
        born_from: Some("2025-01-01"),
        doses: MMR,
        source: "Green Book chapter 11, 30 March 2026: tables 1 and 2, and Schedule flexibility; chapter 21, 2 April 2026: Young children",
        note: "A dose before the first birthday does not count. Chapter 21 also accepts two doses before 18 months when they are three months apart; chapter 11 asks for one after 18 months, and this follows chapter 11. MMR and MMRV both count.",
    },
    Course {
        against: "rubella",
        born_from: Some("2025-01-01"),
        doses: MMR,
        source: "Green Book chapter 11, 30 March 2026: tables 1 and 2, and Schedule flexibility; chapter 21, 2 April 2026: Young children",
        note: "A dose before the first birthday does not count. Chapter 21 also accepts two doses before 18 months when they are three months apart; chapter 11 asks for one after 18 months, and this follows chapter 11. MMR and MMRV both count.",
    },
    Course {
        against: "varicella",
        born_from: Some("2025-01-01"),
        doses: VARICELLA,
        source: "Green Book varicella chapter, 7 April 2026: Recommendations for the use of the vaccine; chapter 11, 30 March 2026: tables 1 and 2",
        note: "A dose before the first birthday does not count. MMRV and the single vaccine both count.",
    },
    Course {
        against: "meningococcal-acwy",
        born_from: None,
        doses: MENINGOCOCCAL_ACWY,
        source: "Green Book chapter 11, 30 March 2026: table 2; chapter 22, 22 October 2026: table 2",
        note: "One dose after the age of 10. Somebody with asplenia, splenic dysfunction or a complement disorder needs more.",
    },
    Course {
        against: "hpv",
        born_from: Some("2006-09-01"),
        doses: HPV,
        source: "Green Book chapter 18a, 19 June 2023: Recommendations for the use of the vaccine; chapter 11, 30 March 2026: table 2, note 1",
        note: "One dose. Somebody who is immunosuppressed or has HIV needs three. Women born before 1 September 2006 may be eligible to their 25th birthday, and are not worked out here.",
    },
];

const QUESTIONS: &[Asked] = &[
    Asked {
        id: "anaphylaxis-to-previous-dose",
        text: "Has the person had a confirmed anaphylactic reaction to an earlier dose of a vaccine with the same antigens?",
        if_yes: IfYes::Stop,
        live_only: false,
        source: "Green Book chapter 6, August 2017: Previous anaphylaxis to a vaccine or to a vaccine component",
    },
    Asked {
        id: "anaphylaxis-to-component",
        text: "Has the person had a confirmed anaphylactic reaction to anything this vaccine contains?",
        if_yes: IfYes::Stop,
        live_only: false,
        source: "Green Book chapter 6, August 2017: Previous anaphylaxis to a vaccine or to a vaccine component",
    },
    Asked {
        id: "severe-latex-allergy",
        text: "Has the person had a severe (anaphylactic) allergy to latex?",
        if_yes: IfYes::Caution,
        live_only: false,
        source: "Green Book chapter 6, August 2017: Severe latex allergy",
    },
    Asked {
        id: "acutely-unwell",
        text: "Is the person acutely unwell today, for example with a fever above 38.5 °C?",
        if_yes: IfYes::Caution,
        live_only: false,
        source: "Green Book chapter 6, August 2017: Temporary deferral of immunisation",
    },
    Asked {
        id: "neurological-deterioration",
        text: "Is there a neurological condition that is getting worse now?",
        if_yes: IfYes::Caution,
        live_only: false,
        source: "Green Book chapter 6, August 2017: Temporary deferral of immunisation",
    },
    Asked {
        id: "immunodeficiency",
        text: "Does the person have a primary or acquired immunodeficiency?",
        if_yes: IfYes::Stop,
        live_only: true,
        source: "Green Book chapter 6, August 2017: Primary or acquired immunodeficiency",
    },
    Asked {
        id: "immunosuppressive-treatment",
        text: "Is the person having, or has the person had in the last 12 months, treatment that suppresses the immune system?",
        if_yes: IfYes::Stop,
        live_only: true,
        source: "Green Book chapter 6, August 2017: Immunosuppressive therapy (including biologics)",
    },
    Asked {
        id: "mother-immunosuppressed",
        text: "For a baby under 6 months: did the mother have immunosuppressive biological treatment during the pregnancy?",
        if_yes: IfYes::Stop,
        live_only: true,
        source: "Green Book chapter 6, August 2017: Immunosuppressive therapy (including biologics)",
    },
    Asked {
        id: "pregnant",
        text: "Is the person pregnant?",
        if_yes: IfYes::Stop,
        live_only: true,
        source: "Green Book chapter 6, August 2017: Pregnancy and breastfeeding",
    },
    Asked {
        id: "immunoglobulin",
        text: "Has the person had immunoglobulin or another blood product in the last 3 months?",
        if_yes: IfYes::Caution,
        live_only: true,
        source: "Green Book chapter 6, August 2017: Deferral of vaccination following immunoglobulin treatment",
    },
];

const DOCUMENTS: &[Document] = &[
    Document {
        title: "Complete routine immunisation schedule",
        edition: "from 1 September 2026",
        url: "https://www.gov.uk/government/publications/the-complete-routine-immunisation-schedule",
    },
    Document {
        title: "Green Book chapter 3: storage, distribution and disposal of vaccines",
        edition: "June 2013",
        url: "https://www.gov.uk/government/publications/storage-distribution-and-disposal-of-vaccines-the-green-book-chapter-3",
    },
    Document {
        title: "Green Book chapter 6: contraindications and special considerations",
        edition: "August 2017",
        url: "https://www.gov.uk/government/publications/contraindications-and-special-considerations-the-green-book-chapter-6",
    },
    Document {
        title: "Green Book chapter 11: the UK immunisation schedule",
        edition: "30 March 2026",
        url: "https://www.gov.uk/government/publications/immunisation-schedule-the-green-book-chapter-11",
    },
    Document {
        title: "Green Book chapter 15: diphtheria",
        edition: "30 May 2025",
        url: "https://www.gov.uk/government/publications/diphtheria-the-green-book-chapter-15",
    },
    Document {
        title: "Green Book chapter: Haemophilus influenzae type b",
        edition: "4 March 2026",
        url: "https://www.gov.uk/government/publications/haemophilus-influenzae-type-hib-the-green-book-chapter-16",
    },
    Document {
        title: "Green Book chapter 18a: human papillomavirus",
        edition: "19 June 2023",
        url: "https://www.gov.uk/government/publications/human-papillomavirus-hpv-the-green-book-chapter-18a",
    },
    Document {
        title: "Green Book chapter 21: measles",
        edition: "2 April 2026",
        url: "https://www.gov.uk/government/publications/measles-the-green-book-chapter",
    },
    Document {
        title: "Green Book chapter 22: meningococcal",
        edition: "22 October 2026",
        url: "https://www.gov.uk/government/publications/meningococcal-the-green-book-chapter-22",
    },
    Document {
        title: "Green Book chapter: pneumococcal",
        edition: "16 October 2026",
        url: "https://www.gov.uk/government/publications/pneumococcal-the-green-book-chapter-25",
    },
    Document {
        title: "Green Book chapter 27b: rotavirus",
        edition: "August 2015",
        url: "https://www.gov.uk/government/publications/rotavirus-the-green-book-chapter-27b",
    },
    Document {
        title: "Green Book chapter: varicella",
        edition: "7 April 2026",
        url: "https://www.gov.uk/government/publications/varicella-the-green-book-chapter",
    },
];

/// The published content.
pub const ROUTINE: Published = Published {
    id: "uk-routine-2026-09",
    title: "UK routine immunisation schedule",
    publisher: "UK Health Security Agency",
    documents: DOCUMENTS,
    read_on: "2026-12-24",
    licence: "Contains public sector information licensed under the Open Government Licence v3.0: https://www.nationalarchives.gov.uk/doc/open-government-licence/version/3/",
    reviewed_by: None,
    not_covered: &[
        "children born before 1 January 2025, except for the two doses in adolescence",
        "the booster at about 14 years against tetanus, diphtheria and polio",
        "influenza, COVID-19, shingles, RSV and the pneumococcal dose at 65",
        "vaccines in pregnancy, for travel or for work",
        "extra doses for people with a medical condition or at higher risk, BCG, and babies of mothers with hepatitis B",
        "spacing between different live vaccines, and tuberculin tests",
    ],
    courses: COURSES,
    questions: QUESTIONS,
    store_from_celsius: 2.0,
    store_to_celsius: 8.0,
};

#[cfg(test)]
mod tests {
    use super::*;

    /// Worked out while compiling everywhere else, so nothing else runs them.
    #[test]
    fn an_age_has_the_parts_it_was_given_and_no_others() {
        let age = |years, months, weeks| Age {
            years,
            months,
            weeks,
        };
        assert_eq!(weeks(8), age(0, 0, 8));
        assert_eq!(years(3, 4), age(3, 4, 0));
    }
}
