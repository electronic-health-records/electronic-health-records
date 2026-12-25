use ward_tasks::workflow::{Category, Refusal, State, Transition, Workflow, check_move, validate};

fn state(key: &str, category: Category, wip: Option<u32>, initial: bool, terminal: bool) -> State {
    State {
        key: key.into(),
        category,
        wip_limit: wip,
        is_initial: initial,
        is_terminal: terminal,
    }
}

fn t(from: &str, to: &str) -> Transition {
    Transition {
        from: from.into(),
        to: to.into(),
    }
}

// An invented workflow for the tests.
fn wf() -> Workflow {
    Workflow {
        name: "test".into(),
        source: "invented for the tests".into(),
        states: vec![
            state("new", Category::Todo, None, true, false),
            state("doing", Category::Active, Some(2), false, false),
            state("waiting", Category::Waiting, None, false, false),
            state("done", Category::Done, None, false, true),
        ],
        transitions: vec![
            t("new", "doing"),
            t("doing", "waiting"),
            t("waiting", "doing"),
            t("doing", "done"),
        ],
    }
}

#[test]
fn a_good_workflow_has_no_problems() {
    assert!(validate(&wf()).is_empty());
}

#[test]
fn the_wip_edge_is_one_below_the_limit_allowed_and_the_limit_refused() {
    assert_eq!(check_move(&wf(), "new", "doing", 1, None), Ok(()));
    assert_eq!(
        check_move(&wf(), "new", "doing", 2, None),
        Err(Refusal::WipLimit {
            state: "doing".into(),
            limit: 2
        })
    );
}

#[test]
fn a_move_to_a_waiting_state_needs_a_reason() {
    for reason in [None, Some(""), Some("  ")] {
        assert_eq!(
            check_move(&wf(), "doing", "waiting", 0, reason),
            Err(Refusal::ReasonRequired)
        );
    }
    assert_eq!(
        check_move(&wf(), "doing", "waiting", 0, Some("waiting for a result")),
        Ok(())
    );
}

#[test]
fn a_move_the_workflow_does_not_have_is_refused() {
    assert!(matches!(
        check_move(&wf(), "new", "done", 0, None),
        Err(Refusal::NotAllowed { .. })
    ));
    assert!(matches!(
        check_move(&wf(), "done", "doing", 0, None),
        Err(Refusal::NotAllowed { .. })
    ));
}

#[test]
fn an_unknown_state_is_refused() {
    assert_eq!(
        check_move(&wf(), "new", "zeta", 0, None),
        Err(Refusal::UnknownState("zeta".into()))
    );
    assert_eq!(
        check_move(&wf(), "zeta", "doing", 0, None),
        Err(Refusal::UnknownState("zeta".into()))
    );
}

#[test]
fn an_invalid_workflow_refuses_every_move() {
    let mut w = wf();
    w.states.retain(|s| s.category != Category::Done);
    assert!(matches!(
        check_move(&w, "new", "doing", 0, None),
        Err(Refusal::WorkflowInvalid(_))
    ));
}

#[test]
fn the_problems_a_board_cannot_be_analysed_with() {
    let mut no_initial = wf();
    no_initial.states[0].is_initial = false;
    assert!(
        validate(&no_initial)
            .iter()
            .any(|p| p.contains("exactly one initial"))
    );
    let mut two_initial = wf();
    two_initial.states[1].is_initial = true;
    assert!(
        validate(&two_initial)
            .iter()
            .any(|p| p.contains("exactly one initial"))
    );
    let mut duplicate = wf();
    duplicate.states[1].key = "new".into();
    assert!(
        validate(&duplicate)
            .iter()
            .any(|p| p.contains("used twice"))
    );
    let mut zero = wf();
    zero.states[1].wip_limit = Some(0);
    assert!(validate(&zero).iter().any(|p| p.contains("limit of zero")));
    let mut bad_terminal = wf();
    bad_terminal.states[1].is_terminal = true;
    assert!(
        validate(&bad_terminal)
            .iter()
            .any(|p| p.contains("terminal"))
    );
    assert!(
        !validate(&Workflow {
            name: "x".into(),
            source: "x".into(),
            states: vec![],
            transitions: vec![]
        })
        .is_empty()
    );
}

#[test]
fn a_move_to_a_missing_state_or_out_of_a_terminal_or_back_to_the_start_is_a_problem() {
    let mut w = wf();
    w.transitions.push(t("doing", "zeta"));
    assert!(validate(&w).iter().any(|p| p.contains("does not exist")));
    let mut w = wf();
    w.transitions.push(t("done", "doing"));
    assert!(validate(&w).iter().any(|p| p.contains("leaves a terminal")));
    let mut w = wf();
    w.transitions.push(t("doing", "new"));
    assert!(
        validate(&w)
            .iter()
            .any(|p| p.contains("back into the initial"))
    );
}

#[test]
fn a_state_nobody_can_reach_is_a_problem() {
    let mut w = wf();
    w.states
        .push(state("orphan", Category::Active, None, false, false));
    assert!(
        validate(&w)
            .iter()
            .any(|p| p.contains("orphan") && p.contains("reaches"))
    );
}

#[test]
fn a_workflow_with_no_done_state_is_told_so() {
    let mut w = wf();
    w.states.retain(|s| s.category != Category::Done);
    w.transitions.retain(|t| t.to != "done");
    assert_eq!(validate(&w), ["there is no done state"]);
}
