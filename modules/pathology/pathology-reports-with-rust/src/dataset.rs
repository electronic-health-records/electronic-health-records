//! What a report still lacks, against the items a dataset asks for. The dataset is the caller's, with its source.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// An item applies only if another one was answered with this value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OnlyIf {
    /// The other item.
    pub item: String,
    /// Its value.
    pub is: String,
}

/// One item of a dataset.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Item {
    /// Its key.
    pub key: String,
    /// When it applies, or absent when it always does.
    pub only_if: Option<OnlyIf>,
}

/// An answer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Answer {
    /// Recorded.
    Recorded {
        /// What was found.
        value: String,
    },
    /// It cannot be assessed.
    CannotAssess {
        /// Why.
        reason: String,
    },
}

/// What is lacking.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Lacking {
    /// Items that apply and have no answer.
    pub missing: Vec<String>,
    /// Items nobody can say apply, because the item they depend on has no value.
    pub undecided: Vec<String>,
    /// Problems with the dataset itself.
    pub dataset: Vec<String>,
}

impl Lacking {
    /// True only when nothing is lacking.
    #[must_use]
    pub const fn is_complete(&self) -> bool {
        self.missing.is_empty() && self.undecided.is_empty() && self.dataset.is_empty()
    }
}

fn answered(answer: Option<&Answer>) -> bool {
    match answer {
        Some(Answer::Recorded { value: text } | Answer::CannotAssess { reason: text }) => {
            !text.trim().is_empty()
        }
        None => false,
    }
}

fn parent<'a>(item: &Item, items: &'a [Item]) -> Option<&'a Item> {
    let only_if = item.only_if.as_ref()?;
    items.iter().find(|i| i.key == only_if.item)
}

/// Whether following the conditions from this item never comes to an end.
fn goes_round(item: &Item, items: &[Item]) -> bool {
    let mut at = item;
    for _ in items {
        match parent(at, items) {
            Some(next) => at = next,
            None => return false,
        }
    }
    true
}

fn applies(item: &Item, items: &[Item], answers: &BTreeMap<String, Answer>) -> Option<bool> {
    let Some(only_if) = &item.only_if else {
        return Some(true);
    };
    if goes_round(item, items) {
        return None;
    }
    // What hangs on an item that does not apply does not apply, whatever was left written there.
    if parent(item, items).and_then(|p| applies(p, items, answers)) == Some(false) {
        return Some(false);
    }
    match answers.get(&only_if.item) {
        Some(Answer::Recorded { value }) if !value.trim().is_empty() => {
            Some(value.trim().to_lowercase() == only_if.is.trim().to_lowercase())
        }
        _ => None,
    }
}

/// What a report still lacks. Pure.
#[must_use]
pub fn lacking(items: &[Item], answers: &BTreeMap<String, Answer>) -> Lacking {
    let mut out = Lacking::default();
    if items.is_empty() {
        out.dataset.push("the dataset asks for nothing".to_string());
    }
    for item in items {
        if item.key.trim().is_empty() || items.iter().filter(|i| i.key == item.key).count() != 1 {
            out.dataset
                .push(format!("{}: the key is blank or used twice", item.key));
        }
        if let Some(on) = &item.only_if
            && (on.item == item.key || !items.iter().any(|i| i.key == on.item))
        {
            out.dataset.push(format!(
                "{}: it depends on itself or on an item that is not there",
                item.key
            ));
        }
        if item.only_if.as_ref().is_some_and(|on| on.item != item.key) && goes_round(item, items) {
            out.dataset
                .push(format!("{}: its conditions go round in a circle", item.key));
        }
        if item
            .only_if
            .as_ref()
            .is_some_and(|on| on.is.trim().is_empty())
        {
            out.dataset
                .push(format!("{}: the answer it depends on is blank", item.key));
        }
        match applies(item, items, answers) {
            Some(true) if !answered(answers.get(&item.key)) => out.missing.push(item.key.clone()),
            Some(_) => {}
            None => out.undecided.push(item.key.clone()),
        }
    }
    out
}
