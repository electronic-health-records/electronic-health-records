use std::collections::BTreeSet;
use vaccination_safety::content::{ALL, Age, Course, Published, find, uk};

const UK: Published = uk::ROUTINE;

/// Longest and shortest a span can be, in days, so that two ages compare without a calendar.
fn days(a: Age) -> (i64, i64) {
    let (y, m, w) = (i64::from(a.years), i64::from(a.months), i64::from(a.weeks));
    (y * 365 + m * 28 + w * 7, y * 366 + m * 31 + w * 7)
}

fn course(against: &str) -> &'static Course {
    UK.courses.iter().find(|c| c.against == against).unwrap()
}

/// One dose as a line: counts from, offered from, should have by, younger than, days it counts after and is offered after.
fn line(c: &Course) -> Vec<String> {
    let age = |a: Age| match (a.years, a.months, a.weeks) {
        (0, 0, w) => format!("{w}w"),
        (y, 0, 0) => format!("{y}y"),
        (y, m, _) => format!("{y}y{m}m"),
    };
    let or = |a: Option<Age>| a.map_or("-".to_string(), age);
    c.doses
        .iter()
        .map(|d| {
            format!(
                "{} {} {} {} {}/{}",
                age(d.counts_from),
                age(d.offered_from),
                or(d.should_have_by),
                or(d.younger_than),
                d.counts_after_days,
                d.offered_after_days
            )
        })
        .collect()
}

#[test]
fn nobody_has_reviewed_it_and_it_says_where_it_is_from_and_what_it_leaves_out() {
    assert_eq!(UK.reviewed_by, None);
    assert_eq!(UK.id, "uk-routine-2026-09");
    assert!(UK.licence.contains("Open Government Licence v3.0"));
    assert!(!UK.not_covered.is_empty());
    assert!(UK.documents.iter().all(|d| {
        d.url
            .starts_with("https://www.gov.uk/government/publications/")
            && !d.edition.is_empty()
            && !d.title.is_empty()
    }));
    for c in UK.courses {
        assert!(c.source.contains("Green Book"), "{}", c.against);
        assert!(!c.note.is_empty(), "{}", c.against);
    }
}

#[test]
fn each_course_is_the_one_in_the_document() {
    let primary = ["6w 8w 1y - 0/0", "6w 12w 1y - 21/28", "6w 16w 1y - 21/28"];
    for d in ["diphtheria", "tetanus", "pertussis", "polio"] {
        assert_eq!(line(course(d))[..3], primary, "{d}");
        assert_eq!(line(course(d))[3..], ["3y4m 3y4m - - 365/365"], "{d}");
    }
    assert_eq!(line(course("hib"))[..3], primary);
    assert_eq!(line(course("hib"))[3..], ["1y 1y6m 2y - 21/28"]);
    assert_eq!(line(course("hepatitis-b")), primary);
    assert_eq!(
        line(course("meningococcal-b")),
        ["6w 8w 1y 2y 0/0", "6w 12w 1y 2y 21/28", "1y 1y - 2y 28/28"]
    );
    assert_eq!(
        line(course("pneumococcal")),
        ["12w 16w 1y 1y 0/0", "1y 1y - 2y 0/28"]
    );
    assert_eq!(
        line(course("rotavirus")),
        ["6w 8w - 15w 0/0", "6w 12w - 24w 28/28"]
    );
    for d in ["measles", "mumps", "rubella"] {
        assert_eq!(
            line(course(d)),
            ["1y 1y 2y - 0/0", "1y6m 1y6m 2y - 28/28"],
            "{d}"
        );
    }
    assert_eq!(
        line(course("varicella")),
        ["1y 1y 2y - 0/0", "1y 1y6m 2y - 28/28"]
    );
    assert_eq!(line(course("meningococcal-acwy")), ["10y 14y - 25y 0/0"]);
    assert_eq!(line(course("hpv")), ["9y 12y - 25y 0/0"]);
    assert_eq!(course("hpv").born_from, Some("2006-09-01"));
    assert_eq!(course("measles").born_from, Some("2025-01-01"));
}

#[test]
fn the_figures_of_a_course_are_in_order() {
    let diseases: BTreeSet<_> = UK.courses.iter().map(|c| c.against).collect();
    assert_eq!(
        diseases.len(),
        UK.courses.len(),
        "one course for each disease"
    );
    for c in UK.courses {
        for d in c.doses {
            let offered = days(d.offered_from);
            assert!(days(d.counts_from).0 <= offered.1, "{}", c.against);
            assert!(d.should_have_by.is_none_or(|a| offered.1 <= days(a).1));
            assert!(d.younger_than.is_none_or(|a| offered.1 <= days(a).0));
            assert!(0 <= d.counts_after_days && d.counts_after_days <= d.offered_after_days);
            assert!(!d.skip_if_late || d.younger_than.is_some());
        }
        assert!(!c.doses.last().unwrap().skip_if_late, "{}", c.against);
    }
}

#[test]
fn the_questions_are_named_once_and_the_ones_before_a_live_vaccine_say_so() {
    let ids: BTreeSet<_> = UK.questions.iter().map(|q| q.id).collect();
    assert_eq!(ids.len(), UK.questions.len());
    assert!(UK.questions.iter().all(|q| q.source.contains("chapter 6")));
    let live: Vec<_> = UK
        .questions
        .iter()
        .filter(|q| q.live_only)
        .map(|q| q.id)
        .collect();
    assert_eq!(
        live,
        [
            "immunodeficiency",
            "immunosuppressive-treatment",
            "mother-immunosuppressed",
            "pregnant",
            "immunoglobulin"
        ]
    );
    assert_eq!((UK.store_from_celsius, UK.store_to_celsius), (2.0, 8.0));
}

#[test]
fn a_set_is_found_by_its_name_and_no_two_share_one() {
    assert_eq!(find("uk-routine-2026-09").map(|p| p.title), Some(UK.title));
    assert!(find("uk-routine").is_none());
    let ids: BTreeSet<_> = ALL.iter().map(|p| p.id).collect();
    assert_eq!(ids.len(), ALL.len());
}
