//! `/admin/auth/link/{secret}`: the sign-in link printed by `sk-cli passkey-link`.
//!
//! Opening it does not use it (a mail scanner may follow links): the secret
//! moves into a short-lived cookie, out of the address bar and of any
//! `Referer`, and the account page registers the passkey, which uses it.

use axum::extract::Path;
use axum::http::HeaderMap;
use axum::http::header::{ACCEPT_LANGUAGE, CACHE_CONTROL, COOKIE, REFERRER_POLICY, SET_COOKIE};
use axum::response::{IntoResponse, Redirect, Response};
use chrono::Utc;
use identity_application::Secret;
use identity_application::queries::CheckLoginLink;
use identity_domain::access::LoginLink;
use sk_kernel::{Language, QueryHandler};

use super::{AppState, session};
use crate::app::routes::Page;
use crate::features::account::AccessFailure;
use crate::i18n::Locale;

pub(super) async fn open(
    state: AppState,
    Path(secret): Path<String>,
    headers: HeaderMap,
) -> Response {
    let header = |name| headers.get(name).and_then(|value| value.to_str().ok());
    let visitor_lang = Locale::negotiate(header(COOKIE), header(ACCEPT_LANGUAGE));
    let refused = |failure: AccessFailure| {
        tracing::warn!(?failure, "sign-in link refused");
        let reason = failure.link_reason();
        Redirect::to(&format!(
            "{}?link={reason}",
            Page::SignIn.path(visitor_lang)
        ))
        .into_response()
    };

    let response = match Secret::parse(&secret) {
        Err(_) => refused(AccessFailure::LinkUnknown),
        Ok(secret) => {
            let checked = state
                .access
                .handle(CheckLoginLink {
                    link: secret.clone(),
                })
                .await;
            match checked {
                Ok(destination) => {
                    tracing::info!("sign-in link opened");
                    let lang = match destination.language {
                        Language::French => Locale::fr,
                        Language::English => Locale::en,
                    };
                    let cookie = session::set(
                        session::LINK,
                        secret.expose(),
                        Utc::now() + LoginLink::LIFETIME,
                        state.site().is_secure(),
                    );
                    (
                        [(SET_COOKIE, cookie)],
                        Redirect::to(Page::Account.path(lang)),
                    )
                        .into_response()
                }
                Err(error) => refused(AccessFailure::from(error)),
            }
        }
    };
    (
        [
            (REFERRER_POLICY, "no-referrer"),
            (CACHE_CONTROL, "no-store"),
        ],
        response,
    )
        .into_response()
}
