//! `/auth/my-data`: everything the site keeps about whoever is signed in,
//! in a file they take away.

use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use identity_application::IdentityError;
use identity_application::members::GatherMyData;
use sk_kernel::QueryHandler;

use super::AppState;
use super::pdf::{attachment, reader};

pub(super) async fn download(state: AppState, headers: HeaderMap) -> Response {
    let Some(actor) = reader(&state, &headers).await else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };

    let gathered = match state.account.handle(GatherMyData { actor }).await {
        Ok(gathered) => gathered,
        Err(IdentityError::AccessDenied(_) | IdentityError::NoSession) => {
            return StatusCode::FORBIDDEN.into_response();
        }
        Err(error) => {
            tracing::error!(%error, "cannot gather someone's data");
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    };

    // Spaced out: it is read as well as kept.
    match serde_json::to_string_pretty(&gathered) {
        Ok(written) => {
            let day = chrono::Utc::now().format("%Y-%m-%d");
            attachment(&format!("skc-{day}.json"), "application/json", written)
        }
        Err(error) => {
            tracing::error!(%error, "cannot write someone's data");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}
