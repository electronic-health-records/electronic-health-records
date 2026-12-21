//! A task workflow as data: states with a category, the moves between them, and a limit on how many tasks a state may hold.
//!
//! The ideas are the project-portfolio-management service's: the **category** of a state (not its name) is what a board
//! means; exactly one state is initial; at least one is done; a move to a waiting state needs a reason; a move that would
//! go over a work-in-progress limit is refused and changes nothing.
//!
//! No workflow is built in. A site supplies its own, and a workflow that cannot be analysed is refused before it is used.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// What a state means.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Category {
    /// Not started.
    Todo,
    /// Being worked on.
    Active,
    /// Waiting for something (blocked, awaiting a person or a result). A move here needs a reason.
    Waiting,
    /// Finished.
    Done,
}

/// One state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    /// Its key.
    pub key: String,
    /// What it means.
    pub category: Category,
    /// The most tasks it may hold, or absent for no limit.
    pub wip_limit: Option<u32>,
    /// True for the one state a new task starts in.
    pub is_initial: bool,
    /// True for a state a task does not leave.
    pub is_terminal: bool,
}

/// A permitted move.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Transition {
    /// From this state.
    pub from: String,
    /// To this state.
    pub to: String,
}

/// A workflow.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Workflow {
    /// Its name.
    pub name: String,
    /// Where it comes from.
    pub source: String,
    /// Its states.
    pub states: Vec<State>,
    /// Its moves.
    pub transitions: Vec<Transition>,
}

/// Why a move was refused.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Refusal {
    /// The workflow cannot be used, and why.
    WorkflowInvalid(Vec<String>),
    /// A state that is not in the workflow.
    UnknownState(String),
    /// The workflow has no such move.
    NotAllowed {
        /// From.
        from: String,
        /// To.
        to: String,
    },
    /// The target state is full.
    WipLimit {
        /// The state.
        state: String,
        /// Its limit.
        limit: u32,
    },
    /// A move to a waiting state needs a reason, and there was none.
    ReasonRequired,
}

fn find<'a>(workflow: &'a Workflow, key: &str) -> Option<&'a State> {
    workflow.states.iter().find(|s| s.key == key)
}

/// The problems with a workflow. An empty answer means it can be used.
#[must_use]
pub fn validate(workflow: &Workflow) -> Vec<String> {
    let mut problems = Vec::new();
    if workflow.states.is_empty() {
        problems.push("the workflow has no states".to_string());
        return problems;
    }
    let mut seen = BTreeSet::new();
    for s in &workflow.states {
        if s.key.trim().is_empty() {
            problems.push("a state has a blank key".to_string());
        }
        if !seen.insert(s.key.as_str()) {
            problems.push(format!("{}: the key is used twice", s.key));
        }
        if s.wip_limit == Some(0) {
            problems.push(format!("{}: a limit of zero lets nothing in", s.key));
        }
        if s.is_terminal && s.category != Category::Done {
            problems.push(format!("{}: a terminal state must be a done state", s.key));
        }
    }
    let initial = workflow.states.iter().filter(|s| s.is_initial).count();
    if initial != 1 {
        problems.push(format!(
            "there must be exactly one initial state, found {initial}"
        ));
    }
    if !workflow.states.iter().any(|s| s.category == Category::Done) {
        problems.push("there is no done state".to_string());
    }
    for t in &workflow.transitions {
        let (Some(_), Some(to)) = (find(workflow, &t.from), find(workflow, &t.to)) else {
            problems.push(format!(
                "a move names a state that does not exist: {} to {}",
                t.from, t.to
            ));
            continue;
        };
        if find(workflow, &t.from).is_some_and(|f| f.is_terminal) {
            problems.push(format!("{}: a move leaves a terminal state", t.from));
        }
        if to.is_initial {
            problems.push(format!("{}: a move goes back into the initial state", t.to));
        }
    }
    // Every state must be reachable from the initial one, or tasks put there would never be found.
    if let Some(start) = workflow.states.iter().find(|s| s.is_initial) {
        let mut reached: BTreeSet<&str> = BTreeSet::new();
        reached.insert(start.key.as_str());
        let mut grew = true;
        while grew {
            grew = false;
            for t in &workflow.transitions {
                if reached.contains(t.from.as_str()) && reached.insert(t.to.as_str()) {
                    grew = true;
                }
            }
        }
        for s in &workflow.states {
            if !reached.contains(s.key.as_str()) {
                problems.push(format!("{}: no sequence of moves reaches it", s.key));
            }
        }
    }
    problems
}

/// Check a move. `in_target` is how many tasks the target state holds now. A refused move changes nothing. Pure.
///
/// # Errors
/// The [`Refusal`] when the move is not allowed.
pub fn check_move(
    workflow: &Workflow,
    from: &str,
    to: &str,
    in_target: u32,
    reason: Option<&str>,
) -> Result<(), Refusal> {
    let problems = validate(workflow);
    if !problems.is_empty() {
        return Err(Refusal::WorkflowInvalid(problems));
    }
    let Some(from_state) = find(workflow, from) else {
        return Err(Refusal::UnknownState(from.to_string()));
    };
    let Some(target) = find(workflow, to) else {
        return Err(Refusal::UnknownState(to.to_string()));
    };
    if !workflow
        .transitions
        .iter()
        .any(|t| t.from == from_state.key && t.to == target.key)
    {
        return Err(Refusal::NotAllowed {
            from: from.to_string(),
            to: to.to_string(),
        });
    }
    if target.category == Category::Waiting && reason.is_none_or(|r| r.trim().is_empty()) {
        return Err(Refusal::ReasonRequired);
    }
    if let Some(limit) = target.wip_limit
        && in_target >= limit
    {
        return Err(Refusal::WipLimit {
            state: target.key.clone(),
            limit,
        });
    }
    Ok(())
}
