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
