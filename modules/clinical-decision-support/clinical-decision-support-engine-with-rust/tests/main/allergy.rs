use clinical_decision_support_engine::allergy::{Coding, Outcome, check};

fn c(code: &str) -> Coding {
    Coding {
        system: "http://example.org/drugs".into(),
        code: code.into(),
    }
}

#[test]
fn the_same_code_is_found_among_several() {
    let found = check(&[c("x"), c("b")], &[vec![c("a")], vec![c("b")]]);
    assert_eq!(found, Outcome::SameCode { coding: c("b") });
}

#[test]
fn the_same_code_in_another_system_is_not_the_same() {
    let other = Coding {
        system: "http://example.org/other".into(),
        code: "a".into(),
    };
    assert_eq!(
        check(&[c("a")], &[vec![other]]),
        Outcome::NoExactMatch {
            uncoded_allergies: 0
        }
    );
}

#[test]
fn no_recorded_allergy_status_is_unknown_and_not_clear() {
    assert!(matches!(check(&[c("a")], &[]), Outcome::Unknown { .. }));
}

#[test]
fn an_order_without_a_usable_code_is_unknown_even_if_both_are_blank() {
    assert!(matches!(
        check(&[], &[vec![c("a")]]),
        Outcome::Unknown { .. }
    ));
    assert!(matches!(
        check(&[c(" ")], &[vec![c(" ")]]),
        Outcome::Unknown { .. }
    ));
}

#[test]
fn an_allergy_without_a_code_is_counted_as_not_compared() {
    assert_eq!(
        check(&[c("a")], &[vec![], vec![c("b")]]),
        Outcome::NoExactMatch {
            uncoded_allergies: 1
        }
    );
}

/// H-005: "unknown" on both sides is not the same substance, and an allergy recorded as unknown was not compared.
#[test]
fn a_code_that_says_there_is_no_value_is_no_code() {
    for system in [
        "http://terminology.hl7.org/CodeSystem/v3-NullFlavor",
        "http://hl7.org/fhir/v3/NullFlavor",
        "urn:oid:2.16.840.1.113883.5.1008",
        "http://terminology.hl7.org/CodeSystem/data-absent-reason",
        "http://hl7.org/fhir/data-absent-reason",
    ] {
        let unknown = Coding {
            system: system.into(),
            code: "UNK".into(),
        };
        assert!(!unknown.is_comparable(), "{system}");
        assert!(
            matches!(
                check(std::slice::from_ref(&unknown), &[vec![unknown.clone()]]),
                Outcome::Unknown { .. }
            ),
            "{system}"
        );
        assert_eq!(
            check(&[c("a"), unknown.clone()], &[vec![unknown.clone()]]),
            Outcome::NoExactMatch {
                uncoded_allergies: 1
            },
            "{system}"
        );
        // Beside a code for a substance, it hides nothing.
        assert_eq!(
            check(&[unknown.clone(), c("a")], &[vec![unknown, c("a")]]),
            Outcome::SameCode { coding: c("a") },
            "{system}"
        );
    }
}
