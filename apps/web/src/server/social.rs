//! `/auth/with/{provider}` sends the browser to the identity provider, on
//! its way to an account held elsewhere (Google, GitHub); `/auth/callback` is
//! where it comes back, signed in or with its sign-up to finish. Neither
//! carries a language, since the provider knows a single address.

use axum::extract::{Path, Query};
use axum::http::HeaderMap;
use axum::http::header::{CACHE_CONTROL, REFERRER_POLICY, SET_COOKIE};
use axum::response::{AppendHeaders, IntoResponse, Redirect, Response};
use chrono::{TimeDelta, Utc};
use identity_application::members::{EnterWithProvider, Entered};
use identity_application::ports::{ProviderError, SocialAnswer, SocialProviders};
use identity_application::{IdentityError, Secret};
use sk_kernel::CommandHandler;

use super::{AppState, session};
use crate::app::routes::Page;
use crate::i18n::Locale;

/// How long there is to sign in at the provider.
const WAITS: TimeDelta = TimeDelta::minutes(10);

/// What the provider adds to the address it sends the browser back to:
/// a code, or nothing of use when the person gave up.
#[derive(Debug, serde::Deserialize)]
pub(super) struct Answer {
    code: Option<String>,
    state: Option<String>,
}

pub(super) async fn leave(state: AppState, Path(provider): Path<String>) -> Response {
    let proof = Secret::generate();

    let Some(address) = state.provider.address(&provider, &proof).await else {
        return axum::http::StatusCode::NOT_FOUND.into_response();
    };

    let cookie = session::set(
        session::PROOF,
        proof.expose(),
        Utc::now() + WAITS,
        state.site().is_secure(),
    );
    (
        [(SET_COOKIE, cookie), (CACHE_CONTROL, "no-store".to_owned())],
        Redirect::to(&address),
    )
        .into_response()
}

pub(super) async fn come_back(
    state: AppState,
    Query(answer): Query<Answer>,
    headers: HeaderMap,
) -> Response {
    let secure = state.site().is_secure();
    let lang = super::language::visitor_language(&headers);
    let join = |entry: &str| format!("{}?entry={entry}", Page::Join.path(lang));
    let proof = session::read(&headers, session::PROOF);

    let (to, cookie) = match (answer.code, answer.state, proof) {
        (Some(code), Some(returned), Some(proof)) => {
            let entered = state
                .membership
                .handle(EnterWithProvider {
                    answer: SocialAnswer {
                        code,
                        state: returned,
                    },
                    proof,
                    language: lang.into(),
                })
                .await;

            match entered {
                Ok(Entered::SignedIn { session, language }) => {
                    tracing::info!("signed in with a provider");
                    let cookie = session::set(
                        session::SESSION,
                        &session.secret,
                        session.expires_at,
                        secure,
                    );
                    (Page::Account.path(Locale::from(language)), Some(cookie))
                }
                Ok(Entered::SigningUp(sign_up)) => {
                    let cookie =
                        session::set(session::ENTRY, &sign_up.secret, sign_up.expires_at, secure);
                    (join("ready"), Some(cookie))
                }
                Ok(Entered::LinkSent) => (join("sent"), None),
                Err(error) => (join(refused(&error)), None),
            }
        }
        _ => (join("refused"), None),
    };

    let mut cookies = vec![(SET_COOKIE, session::clear(session::PROOF, secure))];
    cookies.extend(cookie.map(|cookie| (SET_COOKIE, cookie)));
    (
        [
            (REFERRER_POLICY, "no-referrer"),
            (CACHE_CONTROL, "no-store"),
        ],
        AppendHeaders(cookies),
        Redirect::to(&to),
    )
        .into_response()
}

/// Why nobody was signed in, as the page is told.
fn refused(error: &IdentityError) -> &'static str {
    match error {
        IdentityError::NotForOwner => "owner",
        IdentityError::Provider(ProviderError::Refused(reason)) => {
            tracing::warn!(%reason, "a provider's answer was refused");
            "refused"
        }
        error => {
            tracing::error!(%error, "cannot sign in with a provider");
            "failed"
        }
    }
}
