//! `/auth/link/{secret}`: the link of an invitation, or a sign-in link a
//! recruiter, a client or a member asked for, or the link that ends a
//! sign-up. It carries no language: the site answers in the
//! account's.
//!
//! Opening it does not use it (a mail scanner may follow links): the secret
//! moves into a short-lived cookie, out of the address bar and of any
//! `Referer`, and the page it leads to uses it with one click.

use axum::extract::Path;
use axum::http::HeaderMap;
use axum::http::header::{CACHE_CONTROL, REFERRER_POLICY, SET_COOKIE};
use axum::response::{IntoResponse, Redirect, Response};
use chrono::{TimeDelta, Utc};
use identity_application::invitations::PreviewLink;
use identity_application::members::PreviewSignUp;
use identity_application::{IdentityError, Secret};
use identity_domain::access::LoginLinkError;
use sk_kernel::QueryHandler;

use super::{AppState, session};
use crate::app::routes::{Detail, Page};
use crate::i18n::Locale;

/// How long the opened link waits in its cookie for the click that uses it.
const WAITS: TimeDelta = TimeDelta::hours(1);

pub(super) async fn open(
    state: AppState,
    Path(secret): Path<String>,
    headers: HeaderMap,
) -> Response {
    let visitor_lang = crate::server::language::visitor_language(&headers);
    let refused = |reason: &str| {
        tracing::warn!(reason, "sign-in link refused");
        Redirect::to(&format!(
            "{}?entry={reason}",
            Page::SignIn.path(visitor_lang)
        ))
        .into_response()
    };

    let response = match Secret::parse(&secret) {
        Err(_) => refused("unknown"),
        Ok(secret) => match state
            .invitations
            .handle(PreviewLink {
                link: secret.clone(),
            })
            .await
        {
            Ok(preview) => {
                tracing::info!("sign-in link opened");

                let lang = Locale::from(preview.language);

                let cookie = session::set(
                    session::ENTRY,
                    secret.expose(),
                    Utc::now() + WAITS,
                    state.site().is_secure(),
                );

                let to = match preview.target {
                    Some(target) => Detail::Presentation.path(lang, &target.to_string()),
                    None if preview.purpose.enters_client_space() => {
                        format!("{}?entry=ready", Page::ClientSpace.path(lang))
                    }
                    None => format!("{}?entry=ready", Page::SignIn.path(lang)),
                };

                ([(SET_COOKIE, cookie)], Redirect::to(&to)).into_response()
            }
            // Someone new, whose sign-up it ends.
            Err(IdentityError::UnknownLink) => {
                match state
                    .membership
                    .handle(PreviewSignUp {
                        link: secret.clone(),
                    })
                    .await
                {
                    Ok(sign_up) => {
                        let cookie = session::set(
                            session::ENTRY,
                            secret.expose(),
                            Utc::now() + WAITS,
                            state.site().is_secure(),
                        );
                        let join = Page::Join.path(Locale::from(sign_up.language));
                        (
                            [(SET_COOKIE, cookie)],
                            Redirect::to(&format!("{join}?entry=ready")),
                        )
                            .into_response()
                    }
                    Err(IdentityError::Link(error)) => {
                        let reason = match error {
                            LoginLinkError::Expired => "expired",
                            LoginLinkError::Used => "used",
                        };

                        Redirect::to(&format!("{}?entry={reason}", Page::Join.path(visitor_lang)))
                            .into_response()
                    }
                    Err(_) => refused("unknown"),
                }
            }
            Err(IdentityError::Link(LoginLinkError::Expired)) => refused("expired"),
            Err(IdentityError::Link(LoginLinkError::Used)) => refused("used"),
            Err(_) => refused("unknown"),
        },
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
