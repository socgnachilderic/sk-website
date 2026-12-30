//! The workshop shows itself to its owner only: to anyone else, each of its
//! addresses answers as an address the site does not know, `404` and the same
//! page, instead of asking to sign in. What protects it stays the check of
//! every use case; this only keeps it from being pointed at.

use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::http::header::{CACHE_CONTROL, HeaderValue};
use axum::middleware::Next;
use axum::response::Response;
use identity_application::queries::Authenticate;
use sk_kernel::{Grant, QueryHandler};

use super::{AppState, session};
use crate::app::routes::{in_workshop, split_language};

pub(super) async fn hide(State(state): State<AppState>, request: Request, next: Next) -> Response {
    let asked = split_language(request.uri().path())
        .is_some_and(|(_, segments)| in_workshop(segments.trim_start_matches('/')));

    if !asked {
        return next.run(request).await;
    }

    let session = session::read(request.headers(), session::SESSION);
    let actor = state.access.handle(Authenticate { session }).await;
    let is_owner = actor.is_ok_and(|actor| actor.holds(Grant::Owner));
    let mut response = next.run(request).await;

    // While the site has no owner, the workshop leads to the setup.
    if !is_owner && !response.status().is_redirection() {
        *response.status_mut() = StatusCode::NOT_FOUND;
        response
            .headers_mut()
            .insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    }

    response
}
