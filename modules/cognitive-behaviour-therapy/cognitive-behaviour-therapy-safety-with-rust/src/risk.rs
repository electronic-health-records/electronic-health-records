//! Was somebody asked whether they think of harming themselves? A session where nobody asked is not a "no".

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// What was said in one session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Said {
    /// Nobody asked, or nobody wrote it.
    NotAsked,
    /// They were asked and would not or could not say.
    NoAnswer,
    /// They said no.
    No,
    /// They said yes.
    Yes {
        /// Who took it on, such as the crisis team. Absent when nobody has.
        taken_on_by: Option<String>,
    },
}

/// One session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Session {
    /// When, seconds since 1970-01-01T00:00:00Z.
    pub at_unix: i64,
    /// What was said.
    pub said: Said,
}

/// The answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Risk {
    /// They said yes, and nobody has taken it on.
    ActNow,
    /// They said yes, and somebody has taken it on. It stands until they are asked again and say no.
    TakenOn {
        /// Who.
        by: String,
    },
    /// They said no in the last session. This does not say that they are safe.
    SaidNo,
    /// Not known. Never read as no.
    Unknown,
}

/// What is known now? Pure.
#[must_use]
pub fn risk(sessions: &[Session], now: i64) -> Risk {
    let held = || sessions.iter().filter(|s| s.at_unix <= now);
    let when =
        |wanted: fn(&Said) -> bool| held().filter(|s| wanted(&s.said)).map(|s| s.at_unix).max();
    let yes = when(|s| matches!(s, Said::Yes { .. }));
    let no = when(|s| *s == Said::No);
    if let Some(at) = yes.filter(|_| yes >= no) {
        let mut names = Vec::new();
        for said in held().filter(|s| s.at_unix == at).map(|s| &s.said) {
            if let Said::Yes { taken_on_by } = said {
                names.push(taken_on_by.as_ref().filter(|by| !says_nothing(by)));
            }
        }
        // Two answers at one moment: one that nobody took on is enough.
        return match names.into_iter().collect::<Option<Vec<&String>>>() {
            Some(all) => all
                .first()
                .map_or(Risk::ActNow, |by| Risk::TakenOn { by: (*by).clone() }),
            None => Risk::ActNow,
        };
    }
    let last = held().map(|s| s.at_unix).max();
    let silent = held().any(|s| Some(s.at_unix) == last && s.said != Said::No);
    if no.is_some() && no == last && !silent {
        Risk::SaidNo
    } else {
        Risk::Unknown
    }
}
