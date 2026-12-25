//! Integration tests driving the public re-exported surface only —
//! everything reachable via `use care_pathway_matcher::…`.

use care_pathway_matcher::{
    CarePathway, CareSetting, CodeSystem, ConditionCode, Confidence, IdentifierScheme, MatchConfig,
    MatchingEngine, PathwayIdentifier,
};

/// Terse constructor for a [`PathwayIdentifier`] in these tests.
fn ident(scheme: IdentifierScheme, value: &str) -> PathwayIdentifier {
    PathwayIdentifier {
        scheme,
        value: value.into(),
    }
}

/// Terse constructor for a [`ConditionCode`] in these tests.
fn cond(system: CodeSystem, code: &str) -> ConditionCode {
    ConditionCode {
        system,
        code: code.into(),
    }
}

// Pins R-0 for the full set of deterministic schemes: each one, with a
// shared value, must short-circuit to score 1.0 / High regardless of name.
#[test]
fn r0_fires_for_every_deterministic_scheme() {
    let engine = MatchingEngine::default_config();
    for scheme in [
        IdentifierScheme::Doi,
        IdentifierScheme::Wikidata,
        IdentifierScheme::GuidelineId,
        IdentifierScheme::Uri,
        IdentifierScheme::Uuid,
    ] {
        let mut a = CarePathway::new("Left");
        let mut b = CarePathway::new("Right");
        a.identifiers.push(ident(scheme.clone(), "shared-123"));
        b.identifiers.push(ident(scheme.clone(), "shared-123"));
        let r = engine.match_care_pathways(&a, &b);
        assert!(
            r.breakdown.deterministic_match,
            "{scheme:?} should short-circuit"
        );
        assert_eq!(r.score, 1.0);
        assert_eq!(r.confidence, Confidence::High);
    }
}

// The complement of the above: provider-scoped (`PathwayCode`, `LocalId`)
// and `Custom` schemes are NOT globally unique, so a shared value must
// never short-circuit.
#[test]
fn provider_scoped_and_custom_schemes_do_not_short_circuit() {
    let engine = MatchingEngine::default_config();
    for scheme in [
        IdentifierScheme::PathwayCode,
        IdentifierScheme::LocalId,
        IdentifierScheme::Custom("MapOfMedicine".into()),
    ] {
        let mut a = CarePathway::new("Alpha pathway");
        let mut b = CarePathway::new("Beta pathway");
        a.identifiers.push(ident(scheme.clone(), "shared-123"));
        b.identifiers.push(ident(scheme.clone(), "shared-123"));
        let r = engine.match_care_pathways(&a, &b);
        assert!(
            !r.breakdown.deterministic_match,
            "{scheme:?} must not short-circuit"
        );
    }
}

// R-1 via the public API: same provider + codes that normalise equal
// ("STROKE-01" / "stroke 01") short-circuit despite differing names.
#[test]
fn same_provider_pathway_code_short_circuits() {
    let engine = MatchingEngine::default_config();
    let mut a = CarePathway::new("Stroke v1");
    let mut b = CarePathway::new("Stroke v2");
    a.provider_id = Some("trust-1".into());
    b.provider_id = Some("trust-1".into());
    a.pathway_code = Some("STROKE-01".into());
    b.pathway_code = Some("stroke 01".into());
    let r = engine.match_care_pathways(&a, &b);
    assert_eq!(r.score, 1.0);
    assert!(r.breakdown.deterministic_match);
}

// R-2 via the public API: identical `same_as` identity URLs short-circuit.
#[test]
fn same_as_url_overlap_short_circuits() {
    let engine = MatchingEngine::default_config();
    let mut a = CarePathway::new("Anything");
    let mut b = CarePathway::new("Anything Else");
    a.same_as = vec!["https://www.nice.org.uk/guidance/ng128".into()];
    b.same_as = vec!["https://www.nice.org.uk/guidance/ng128".into()];
    let r = engine.match_care_pathways(&a, &b);
    assert_eq!(r.score, 1.0);
    assert!(r.breakdown.deterministic_match);
}

// Probabilistic path: a strong name plus matching condition code and
// care setting (both scoring 1.0) push the pair over the threshold.
#[test]
fn condition_and_setting_corroborate_name() {
    let engine = MatchingEngine::default_config();
    let mut a = CarePathway::new("Acute Stroke Care Pathway");
    let mut b = CarePathway::new("Acute Stroke Pathway");
    a.condition_codes = vec![cond(CodeSystem::Icd10, "I63")];
    b.condition_codes = vec![cond(CodeSystem::Icd10, "i63")];
    a.care_setting = Some(CareSetting::Inpatient);
    b.care_setting = Some(CareSetting::Inpatient);
    let r = engine.match_care_pathways(&a, &b);
    assert_eq!(r.breakdown.condition_score, Some(1.0));
    assert_eq!(r.breakdown.care_setting_score, Some(1.0));
    assert!(r.is_match, "got {}", r.score);
}

// End-to-end renormalisation: identical names + shared SNOMED code score
// near-perfect, and the absent components (pathway code, keywords) report
// `None` in the breakdown rather than dragging the score down.
#[test]
fn renormalisation_ignores_absent_components() {
    let engine = MatchingEngine::default_config();
    let mut a = CarePathway::new("Sepsis Six Pathway");
    let mut b = CarePathway::new("Sepsis Six Pathway");
    a.condition_codes = vec![cond(CodeSystem::Snomed, "91302008")];
    b.condition_codes = vec![cond(CodeSystem::Snomed, "91302008")];
    let r = engine.match_care_pathways(&a, &b);
    assert!(r.score >= 0.99, "got {}", r.score);
    assert!(r.breakdown.name_score.is_some());
    assert_eq!(r.breakdown.condition_score, Some(1.0));
    assert!(r.breakdown.pathway_code_score.is_none());
    assert!(r.breakdown.keywords_score.is_none());
}

// Negative control through the public surface: unrelated pathways are
// neither probabilistic nor deterministic matches.
#[test]
fn unrelated_pathways_are_non_matches() {
    let engine = MatchingEngine::default_config();
    let a = CarePathway::new("Acute Stroke Care Pathway");
    let b = CarePathway::new("Antenatal Care Pathway");
    let r = engine.match_care_pathways(&a, &b);
    assert!(!r.is_match);
    assert!(!r.breakdown.deterministic_match);
}

// Pins that presets shift only the `is_match` decision, never the score:
// all three configs produce the same score, and a strict match implies a
// default and lenient match (thresholds are monotonically ordered).
#[test]
fn strict_and_lenient_change_is_match_not_score() {
    let mut a = CarePathway::new("Heart Failure Pathway");
    let mut b = CarePathway::new("Heart Failure Care Pathway");
    a.condition_codes = vec![cond(CodeSystem::Icd10, "I50")];
    b.condition_codes = vec![cond(CodeSystem::Icd10, "I50")];
    let default = MatchingEngine::new(MatchConfig::default()).match_care_pathways(&a, &b);
    let strict = MatchingEngine::new(MatchConfig::strict()).match_care_pathways(&a, &b);
    let lenient = MatchingEngine::new(MatchConfig::lenient()).match_care_pathways(&a, &b);
    assert!((default.score - strict.score).abs() < 1e-9);
    assert!((default.score - lenient.score).abs() < 1e-9);
    if strict.is_match {
        assert!(default.is_match && lenient.is_match);
    }
}

// Exercises the batch surface: `match_one_to_many` preserves order and
// length, `rank` puts the exact match first, and empty candidates yield
// empty results from both `match_one_to_many` and `find_matches`.
#[test]
fn one_to_many_surface() {
    let engine = MatchingEngine::default_config();
    let query = CarePathway::new("Acute Stroke Care Pathway");
    let cands = vec![
        CarePathway::new("Antenatal Care Pathway"),
        CarePathway::new("Acute Stroke Care Pathway"),
    ];
    let out = engine.match_one_to_many(&query, &cands);
    assert_eq!(out.len(), 2);
    assert!(out[1].score > out[0].score);
    let ranked = engine.rank(&query, &cands);
    assert_eq!(ranked[0].0, 1);
    assert!(engine.match_one_to_many(&query, &[]).is_empty());
    assert!(engine.find_matches(&query, &[]).is_empty());
}

// Pins that `MatchResult` (and its nested `breakdown`) serialise to JSON,
// the contract the service layer relies on for API responses.
#[test]
fn match_result_serialises_to_json() {
    let engine = MatchingEngine::default_config();
    let a = CarePathway::new("Acute Stroke Care Pathway");
    let b = CarePathway::new("Acute Stroke Pathway");
    let r = engine.match_care_pathways(&a, &b);
    let json = serde_json::to_string(&r).expect("serialize");
    assert!(json.contains("score"));
    assert!(json.contains("breakdown"));
}

/// A code with no letter or digit in it is no code: it neither raises nor
/// lowers the score, on one record or on both.
#[test]
fn a_blank_pathway_code_is_no_evidence_either_way() {
    let engine = MatchingEngine::default_config();
    let pair = |code_a: Option<&str>, code_b: Option<&str>| {
        let mut a = CarePathway::new("Stroke pathway");
        let mut b = CarePathway::new("Sepsis pathway");
        for (record, code) in [(&mut a, code_a), (&mut b, code_b)] {
            record.provider_id = Some("trust-1".into());
            record.pathway_code = code.map(Into::into);
        }
        engine.match_care_pathways(&a, &b)
    };
    let without = pair(None, None);
    assert!(!without.is_match, "got {}", without.score);
    for (a, b) in [
        (Some("-"), Some("  ")),
        (Some("-"), Some("-")),
        (Some("-"), Some("STROKE-01")),
        (Some("STROKE-01"), Some("")),
    ] {
        let with = pair(a, b);
        assert_eq!(with.breakdown.pathway_code_score, None, "{a:?} {b:?}");
        assert!((with.score - without.score).abs() < 1e-12, "{a:?} {b:?}");
        assert_eq!(with.is_match, without.is_match, "{a:?} {b:?}");
    }
}

/// Two codes of one provider that differ only in letters outside A to Z are
/// two codes. Dropping those letters made them one, which is a certain match.
#[test]
fn codes_that_differ_in_any_letter_are_different_codes() {
    let engine = MatchingEngine::default_config();
    let result = |code_a: &str, code_b: &str| {
        let mut a = CarePathway::new("Alpha");
        let mut b = CarePathway::new("Omega");
        for (record, code) in [(&mut a, code_a), (&mut b, code_b)] {
            record.provider_id = Some("trust-1".into());
            record.pathway_code = Some(code.into());
        }
        engine.match_care_pathways(&a, &b)
    };
    for (a, b) in [
        ("脳卒中-1", "糖尿病-1"),
        ("É-1", "È-1"),
        ("É-1", "1"),
        ("ที่-1", "ที-1"),
    ] {
        let r = result(a, b);
        assert!(!r.breakdown.deterministic_match, "{a} {b}");
        assert_eq!(r.breakdown.pathway_code_score, Some(0.0), "{a} {b}");
    }
    for (a, b) in [
        ("脳卒中-1", "脳卒中 1"),
        ("é-1", "E\u{301}1"),
        ("STROKE–01", "stroke ０１"),
    ] {
        assert!(result(a, b).breakdown.deterministic_match, "{a} {b}");
    }
}

/// A word written where there is no value ("N/A", "unknown", a dash) names
/// nothing: two records that hold it share no identity, and one that holds
/// it beside a real value is not contradicted by it.
#[test]
fn a_placeholder_is_not_an_identity() {
    let engine = MatchingEngine::default_config();
    let with = |name: &str, set: &dyn Fn(&mut CarePathway)| {
        let mut p = CarePathway::new(name);
        set(&mut p);
        p
    };
    let check = |what: &str, one: &dyn Fn(&mut CarePathway), other: &dyn Fn(&mut CarePathway)| {
        let plain = engine.match_care_pathways(&with("Alpha", &|_| {}), &with("Omega", &|_| {}));
        for (x, y) in [(one, one), (one, other), (other, one)] {
            let r = engine.match_care_pathways(&with("Alpha", x), &with("Omega", y));
            assert!(!r.breakdown.deterministic_match, "{what}");
            assert!((r.score - plain.score).abs() < 1e-12, "{what}");
            assert_eq!(r.evidence.contradictions, [], "{what}");
        }
    };
    for word in [
        "N/A",
        "n/a",
        "NA",
        "none",
        "None.",
        "NULL",
        "nil",
        "Unknown",
        "unk",
        "TBA",
        "T.B.C.",
        "tbd",
        "not known",
        "Not applicable",
        "not available",
        "not recorded",
        "-",
        "???",
    ] {
        check(
            word,
            &|p| {
                p.provider_id = Some("trust-1".into());
                p.pathway_code = Some(word.into());
            },
            &|p| {
                p.provider_id = Some("trust-1".into());
                p.pathway_code = Some("STROKE-01".into());
            },
        );
        check(
            word,
            &|p| {
                p.provider_id = Some(word.into());
                p.pathway_code = Some("STROKE-01".into());
            },
            &|p| {
                p.provider_id = Some("trust-1".into());
                p.pathway_code = Some("STROKE-01".into());
            },
        );
        for scheme in [
            IdentifierScheme::Doi,
            IdentifierScheme::Wikidata,
            IdentifierScheme::GuidelineId,
            IdentifierScheme::Uri,
            IdentifierScheme::Uuid,
        ] {
            check(
                word,
                &|p| p.identifiers.push(ident(scheme.clone(), word)),
                &|p| p.identifiers.push(ident(scheme.clone(), "real-1")),
            );
        }
        check(word, &|p| p.same_as = vec![word.into()], &|p| {
            p.same_as = vec!["https://example.org/1".into()];
        });
    }
    // A value that only holds such a word is a value.
    for code in ["NA-01", "NONE2", "Nilsson"] {
        let real = |p: &mut CarePathway| {
            p.provider_id = Some("trust-1".into());
            p.pathway_code = Some(code.into());
        };
        let r = engine.match_care_pathways(&with("Alpha", &real), &with("Omega", &real));
        assert!(r.breakdown.deterministic_match, "{code}");
    }
}

/// The audit of 2026-12-25, finding 3: a code of combining marks alone (here
/// one acute accent) names nothing. Two of them were a certain match.
#[test]
fn a_code_of_marks_alone_is_no_code() {
    let of = |name: &str, code: &str| {
        let mut p = CarePathway::new(name);
        p.provider_id = Some("demo".into());
        p.pathway_code = Some(code.into());
        p
    };
    let engine = MatchingEngine::default_config();
    for code in ["\u{301}", "-\u{301}", " \u{301}\u{300} "] {
        let r = engine.match_care_pathways(&of("Alpha", code), &of("Zulu", code));
        assert!(!r.breakdown.deterministic_match, "{code:?}");
        assert_eq!(r.breakdown.pathway_code_score, None, "{code:?}");
    }
    // A mark on a letter still tells two codes apart.
    let r = engine.match_care_pathways(&of("Alpha", "\u{c9}-1"), &of("Zulu", "E-1"));
    assert!(!r.breakdown.deterministic_match);
    let r = engine.match_care_pathways(&of("Alpha", "\u{c9}-1"), &of("Zulu", "E\u{301} 1"));
    assert!(r.breakdown.deterministic_match);
}

fn with_condition(system: CodeSystem, code: &str) -> CarePathway {
    let mut p = CarePathway::new("Stroke pathway");
    p.condition_codes = vec![ConditionCode {
        system,
        code: code.into(),
    }];
    p
}

/// The audit of 2026-12-25, finding 4: the system and the code of a condition
/// are compared as two things. Joined by a colon, these two were one.
#[test]
fn a_colon_does_not_make_two_conditions_one() {
    let engine = MatchingEngine::default_config();
    let custom = |s: &str| CodeSystem::Custom(s.into());
    let a = with_condition(custom("demo:a"), "b");
    let b = with_condition(custom("demo"), "a:b");
    for (x, y) in [(&a, &b), (&b, &a)] {
        let r = engine.match_care_pathways(x, y);
        assert_eq!(r.breakdown.condition_score, Some(0.0));
        assert!(!r.is_match, "got {}", r.score);
    }
    // Case and outer spaces still do not count, and a custom system by the
    // name of a known one is that one.
    let score = |x, y| {
        let r = engine.match_care_pathways(&x, &y);
        r.breakdown.condition_score
    };
    let known = || with_condition(CodeSystem::Icd10, "I63");
    assert_eq!(
        score(known(), with_condition(custom(" ICD10 "), "i63 ")),
        Some(1.0)
    );
    assert_eq!(
        score(known(), with_condition(custom("icd10:"), "I63")),
        Some(0.0)
    );
    assert_eq!(
        score(known(), with_condition(CodeSystem::Icd11, "I63")),
        Some(0.0)
    );
}

/// A blank condition code, or a word for "no value", is no condition: two
/// pathways that hold one share nothing by it.
#[test]
fn a_placeholder_is_no_condition() {
    let engine = MatchingEngine::default_config();
    for word in ["", "  ", "-", "N/A", "unknown"] {
        let of = || with_condition(CodeSystem::Snomed, word);
        let r = engine.match_care_pathways(&of(), &of());
        assert_eq!(r.breakdown.condition_score, None, "{word:?}");
    }
}

/// The audit of 2026-12-25, finding 5: weights that are each finite, and whose
/// sum is not, gave a score that is not a number.
#[test]
fn weights_whose_sum_is_not_finite_are_refused() {
    let config = |condition_weight| MatchConfig {
        name_weight: f64::MAX,
        condition_weight,
        ..MatchConfig::default()
    };
    assert!(config(f64::MAX).validated().is_err());
    let largest = config(0.0).validated();
    let engine = largest
        .map(MatchingEngine::new)
        .expect("a sum that is finite");
    let p = with_condition(CodeSystem::Icd10, "I63");
    let r = engine.match_care_pathways(&p, &p.clone());
    assert!((r.score - 1.0).abs() < 1e-9, "got {}", r.score);
}
