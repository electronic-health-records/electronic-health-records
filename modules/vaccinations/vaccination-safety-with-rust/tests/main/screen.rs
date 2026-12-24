use std::collections::BTreeMap;
use vaccination_safety::screen::{Answer, Finding, IfYes, Question, Screen, screen};

fn questions() -> Vec<Question> {
    [("one", IfYes::Stop), ("two", IfYes::Caution)]
        .map(|(id, if_yes)| Question {
            id: id.into(),
            if_yes,
            source: "test".into(),
        })
        .to_vec()
}

fn ask(answers: &[(&str, Answer)]) -> Screen {
    let answers: BTreeMap<String, Answer> = answers
        .iter()
        .map(|(k, v)| ((*k).to_string(), *v))
        .collect();
    screen(&questions(), &answers)
}

#[test]
fn an_unanswered_question_is_unknown_and_never_clear() {
    let s = ask(&[("one", Answer::No)]);
    assert_eq!(s.result, Finding::Unknown);
    assert_eq!(s.unanswered, vec!["two".to_string()]);
    assert_eq!(ask(&[]).unanswered.len(), 2);
}

#[test]
fn not_sure_is_unanswered_never_no() {
    let s = ask(&[("one", Answer::NotSure), ("two", Answer::No)]);
    assert_eq!(s.result, Finding::Unknown);
    assert_eq!(s.unanswered, vec!["one".to_string()]);
}

#[test]
fn a_reason_to_stop_shows_whatever_is_missing() {
    let s = ask(&[("one", Answer::Yes)]);
    assert_eq!(s.result, Finding::Stop);
    assert_eq!(s.stop, vec!["one".to_string()]);
    assert_eq!(s.unanswered, vec!["two".to_string()]);
}

#[test]
fn a_caution_needs_everything_answered_and_is_never_nothing_found() {
    let s = ask(&[("one", Answer::No), ("two", Answer::Yes)]);
    assert_eq!(s.result, Finding::Caution);
    // With a question open it is Unknown, and the caution is still listed.
    let s = ask(&[("two", Answer::Yes)]);
    assert_eq!(s.result, Finding::Unknown);
    assert_eq!(s.caution, vec!["two".to_string()]);
}

#[test]
fn all_answered_no_finds_nothing() {
    let s = ask(&[("one", Answer::No), ("two", Answer::No)]);
    assert_eq!(s.result, Finding::NothingFound);
}

#[test]
fn no_questions_is_unknown_never_nothing_found() {
    assert_eq!(screen(&[], &BTreeMap::new()).result, Finding::Unknown);
}

#[test]
fn an_answer_to_a_question_not_on_the_list_is_not_ignored() {
    let s = ask(&[
        ("one", Answer::No),
        ("two", Answer::No),
        ("three", Answer::Yes),
    ]);
    assert_eq!(s.result, Finding::Unknown);
    assert_eq!(s.unexpected, vec!["three".to_string()]);
}

#[test]
fn a_question_with_no_name_is_unanswered_even_with_a_blank_answer() {
    let questions: Vec<Question> =
        serde_json::from_str(r#"[{"id":" ","if_yes":"Stop","source":"test"}]"#).unwrap();
    let answers: BTreeMap<String, Answer> = serde_json::from_str(r#"{" ":"No"}"#).unwrap();
    assert_eq!(screen(&questions, &answers).result, Finding::Unknown);
}
