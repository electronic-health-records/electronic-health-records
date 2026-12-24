//! What the fluid entries of a period amount to (EM-4, NF-6): `GET /api/patients/{id}/fluid-entries/balance?from=&to=`. The
//! entries themselves have the routes of every kind of entry (`entries.rs`).
//!
//! It is worked out on each read and is not stored. It holds no target and no opinion. A reader from whom an entry is or may
//! be withheld is told that the numbers are partial, because a total would otherwise pass for the whole.

use super::entries::list_service;
use crate::api_error::ApiError;
use crate::auth::Agent;
use crate::fluid::{self, Balance, FluidRecord, State as Reading};
use crate::policy::Subject;
use axa::extract::{Json, Path, Query};
use axa::prelude::*;
use axum::{
    Extension,
    http::HeaderMap,
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};

/// What the answer rests on.
pub const BASIS: &str = "amounts-as-recorded-by-the-time-they-ended";

/// The period asked for.
#[derive(Debug, Deserialize)]
pub(super) struct Period {
    /// Its start, RFC 3339 with an offset or `Z`. Required, and outside the period itself.
    from: Option<String>,
    /// Its end. Required, and inside the period.
    to: Option<String>,
}

impl Period {
    /// The two times. There is no default: which hours a chart covers is for the reader to say.
    fn times(&self) -> Result<(jiff::Timestamp, jiff::Timestamp), ApiError> {
        let read = |text: &Option<String>| text.as_deref().and_then(crate::clock::parse_rfc3339);
        match (read(&self.from), read(&self.to)) {
            (Some(from), Some(to)) if from < to => Ok((from, to)),
            (Some(_), Some(_)) => Err(ApiError::bad_request("from must be before to")),
            _ => Err(ApiError::bad_request(
                "from and to must each be an RFC 3339 time with an offset or Z",
            )),
        }
    }
}

/// What the entries of the period amount to.
#[derive(Debug, Serialize)]
pub struct FluidBalance {
    /// [`BASIS`].
    pub basis: &'static str,
    /// The start, in UTC.
    pub from: String,
    /// The end, in UTC.
    pub to: String,
    /// The numbers, and how far they can be read.
    #[serde(flatten)]
    pub balance: Balance,
}

/// `GET /api/patients/{id}/fluid-entries/balance`. The same gate, masking and audit row as the list.
pub(super) async fn balance(
    State(ctx): State<AppContext>,
    Extension(agent): Extension<Agent>,
    Extension(subject): Extension<Subject>,
    headers: HeaderMap,
    Path(patient): Path<String>,
    Query(period): Query<Period>,
) -> Response {
    let read = async {
        // Before the record is opened: a question that cannot be answered reads nothing.
        let (from, to) = period.times()?;
        let list = list_service::<FluidRecord>(&ctx, &agent, &subject, &headers, &patient).await?;
        let mut balance = fluid::balance(list.entries.iter().map(|e| &e.record), from, to)
            .ok_or_else(|| ApiError::bad_request("the period cannot be added up"))?;
        if list.incomplete().is_some() {
            balance.state = Reading::Partial;
        }
        let said = list.say_whether_whole(FluidBalance {
            basis: BASIS,
            from: crate::clock::rfc3339_z(from),
            to: crate::clock::rfc3339_z(to),
            balance,
        });
        Ok(Json(said).into_response())
    };
    read.await.unwrap_or_else(|e: ApiError| e.into_response())
}
