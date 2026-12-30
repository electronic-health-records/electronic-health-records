//! Where a person stands in a published vaccination schedule (RC-5): `GET /api/patients/{id}/vaccinations/schedule`. The
//! entries themselves have the routes of every kind of entry (`entries.rs`).
//!
//! It is worked out on each read from the vaccinations recorded here, by the figures of the schedule that the switched-on
//! country pack names, and is not stored. It says which documents the figures are from and that no clinician has reviewed
//! them. Nothing is worked out for a person recorded as having died, nor from a list that this reader may not have whole.

use super::entries::list_service;
use crate::api_error::ApiError;
use crate::auth::Agent;
use crate::policy::Subject;
use crate::pool::Pool;
use crate::vaccination::{self, Found, Standing, VaccinationRecord};
use crate::{death_store, packs, patients_store};
use axa::extract::{Json, Path};
use axa::prelude::*;
use axum::{
    Extension,
    http::HeaderMap,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use vaccination_safety::content::Published;

/// What the answer rests on.
pub const BASIS: &str = "what-is-recorded-here";

/// One document of a schedule.
#[derive(Debug, Serialize)]
pub struct DocumentAnswer {
    title: &'static str,
    edition: &'static str,
    url: &'static str,
}

/// One question before a dose.
#[derive(Debug, Serialize)]
pub struct QuestionAnswer {
    id: &'static str,
    text: &'static str,
    live_only: bool,
    source: &'static str,
}

/// The schedule that is switched on, and where it is from.
#[derive(Debug, Serialize)]
pub struct ScheduleAnswer {
    id: &'static str,
    title: &'static str,
    publisher: &'static str,
    read_on: &'static str,
    licence: &'static str,
    reviewed_by: Option<&'static str>,
    not_covered: &'static [&'static str],
    documents: Vec<DocumentAnswer>,
    questions: Vec<QuestionAnswer>,
}

impl From<&'static Published> for ScheduleAnswer {
    fn from(p: &'static Published) -> ScheduleAnswer {
        ScheduleAnswer {
            id: p.id,
            title: p.title,
            publisher: p.publisher,
            read_on: p.read_on,
            licence: p.licence,
            reviewed_by: p.reviewed_by,
            not_covered: p.not_covered,
            documents: p
                .documents
                .iter()
                .map(|d| DocumentAnswer {
                    title: d.title,
                    edition: d.edition,
                    url: d.url,
                })
                .collect(),
            questions: p
                .questions
                .iter()
                .map(|q| QuestionAnswer {
                    id: q.id,
                    text: q.text,
                    live_only: q.live_only,
                    source: q.source,
                })
                .collect(),
        }
    }
}

/// What the questions before one dose found.
#[derive(Debug, Serialize)]
pub struct FoundFor {
    /// The entry.
    id: String,
    /// What they found.
    #[serde(flatten)]
    found: Found,
}

/// Where a person stands.
#[derive(Debug, Serialize)]
pub struct VaccinationSchedule {
    /// [`BASIS`].
    pub basis: &'static str,
    /// The site's day.
    pub worked_out_on: String,
    /// The schedule, or `None` when none is switched on.
    pub schedule: Option<ScheduleAnswer>,
    /// Why nothing is worked out, when that is on purpose.
    pub stopped: Option<&'static str>,
    /// Disease by disease.
    pub standing: Vec<Standing>,
    /// What the questions before each dose found.
    pub questions_found: Vec<FoundFor>,
}

/// `GET /api/patients/{id}/vaccinations/schedule`. The same gate, masking and audit row as the list.
pub(super) async fn schedule(
    State(ctx): State<AppContext>,
    Extension(agent): Extension<Agent>,
    Extension(subject): Extension<Subject>,
    headers: HeaderMap,
    Path(patient): Path<String>,
) -> Response {
    let read = async {
        let list =
            list_service::<VaccinationRecord>(&ctx, &agent, &subject, &headers, &patient).await?;
        let person = patients_store::current(&ctx.pool(), &patient)
            .await
            .map_err(|e| ApiError::from(&e))?;
        let died = death_store::answer(&ctx.pool(), &patient)
            .await
            .map_err(|e| ApiError::from(&e))?
            .holds_contact();
        let today = crate::site::today();
        let whole = list.incomplete().is_none();
        let set = packs::vaccination_schedule();
        let questions_found = list
            .entries
            .iter()
            .filter(|e| e.record.status == vaccination::Status::Recorded)
            .filter_map(|e| {
                Some(FoundFor {
                    id: e.id.clone(),
                    found: vaccination::questions_found(&e.record)?,
                })
            })
            .collect();
        let records: Vec<VaccinationRecord> =
            list.entries.iter().map(|e| e.record.clone()).collect();
        let standing = match set {
            Some(set) if !died => vaccination::stand(
                set,
                &records,
                whole,
                person.patient.birth_date.as_deref(),
                today,
            ),
            _ => Vec::new(),
        };
        let said = list.say_whether_whole(VaccinationSchedule {
            basis: BASIS,
            worked_out_on: today.to_string(),
            schedule: set.map(ScheduleAnswer::from),
            stopped: died.then_some("death-recorded"),
            standing,
            questions_found,
        });
        Ok(Json(said).into_response())
    };
    read.await.unwrap_or_else(|e: ApiError| e.into_response())
}
