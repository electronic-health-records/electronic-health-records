//! What the published criteria for malnutrition say of each nutrition assessment (EM-3):
//! `GET /api/patients/{id}/nutrition-assessments/criteria`. The entries themselves have the routes of every kind of entry
//! (`entries.rs`).
//!
//! It is worked out on each read, one assessment at a time and from nothing else on the record but the birth date, and is not
//! stored. It names the report that the figures are from and says that no clinician has reviewed them. It is not a diagnosis.

use super::entries::list_service;
use crate::api_error::ApiError;
use crate::auth::Agent;
use crate::nutrition::{self, Applied, NutritionRecord, Source};
use crate::patients_store;
use crate::policy::Subject;
use crate::pool::Pool;
use axa::extract::{Json, Path};
use axa::prelude::*;
use axum::{
    Extension,
    http::HeaderMap,
    response::{IntoResponse, Response},
};
use serde::Serialize;

/// What the answer rests on.
pub const BASIS: &str = "each-assessment-as-recorded";

/// What the criteria say of one assessment.
#[derive(Debug, Serialize)]
pub struct AppliedTo {
    /// The entry.
    id: String,
    /// The version of it that was read.
    version: i32,
    /// The day of the assessment.
    assessed_on: String,
    /// What they say.
    #[serde(flatten)]
    applied: Applied,
}

/// The criteria, and what they say.
#[derive(Debug, Serialize)]
pub struct NutritionCriteria {
    /// [`BASIS`].
    pub basis: &'static str,
    /// Where the criteria are from.
    pub source: Source,
    /// Assessment by assessment. One entered in error is not here.
    pub assessments: Vec<AppliedTo>,
}

/// `GET /api/patients/{id}/nutrition-assessments/criteria`. The same gate, masking and audit row as the list.
pub(super) async fn criteria(
    State(ctx): State<AppContext>,
    Extension(agent): Extension<Agent>,
    Extension(subject): Extension<Subject>,
    headers: HeaderMap,
    Path(patient): Path<String>,
) -> Response {
    let read = async {
        let list =
            list_service::<NutritionRecord>(&ctx, &agent, &subject, &headers, &patient).await?;
        let person = patients_store::current(&ctx.pool(), &patient)
            .await
            .map_err(|e| ApiError::from(&e))?;
        let birth_date = person.patient.birth_date.as_deref();
        let assessments = list
            .entries
            .iter()
            .filter(|e| e.record.status == nutrition::Status::Recorded)
            .map(|e| AppliedTo {
                applied: nutrition::apply(&e.record, birth_date),
                id: e.id.clone(),
                version: e.version,
                assessed_on: e.record.assessed_on.clone(),
            })
            .collect();
        let said = list.say_whether_whole(NutritionCriteria {
            basis: BASIS,
            source: nutrition::source(),
            assessments,
        });
        Ok(Json(said).into_response())
    };
    read.await.unwrap_or_else(|e: ApiError| e.into_response())
}
