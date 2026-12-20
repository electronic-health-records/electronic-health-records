//! Why a request is refused. A refusal names a field and a reason, never a patient's value.

use axa::problem::Problem;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};

/// A refused request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    /// HTTP status.
    pub status: StatusCode,
    /// What is wrong.
    pub detail: String,
}

impl Refusal {
    /// The request is not what the endpoint takes.
    #[must_use]
    pub fn bad_request(detail: impl Into<String>) -> Self {
        Self {
            status: StatusCode::BAD_REQUEST,
            detail: detail.into(),
        }
    }

    /// The FHIR data the service needs was not supplied (412, as CDS Hooks says).
    #[must_use]
    pub fn missing_data(detail: impl Into<String>) -> Self {
        Self {
            status: StatusCode::PRECONDITION_FAILED,
            detail: detail.into(),
        }
    }

    /// The data is about somebody else.
    #[must_use]
    pub fn other_patient(what: &str) -> Self {
        Self {
            status: StatusCode::UNPROCESSABLE_ENTITY,
            detail: format!("{what} is not about the patient in context, so nothing was evaluated"),
        }
    }

    /// There is no such thing.
    #[must_use]
    pub fn not_found(detail: impl Into<String>) -> Self {
        Self {
            status: StatusCode::NOT_FOUND,
            detail: detail.into(),
        }
    }
}

impl IntoResponse for Refusal {
    fn into_response(self) -> Response {
        Problem::new(self.status)
            .with_detail(self.detail)
            .into_response()
    }
}
