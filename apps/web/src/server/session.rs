//! The cookies that carry a session or a sign-in link, and who sends a
//! request. Both cookies are `HttpOnly` and `SameSite=Lax`: scripts cannot
//! read them, and other sites cannot post with them.

use axum::http::header::{COOKIE, SET_COOKIE};
use axum::http::{HeaderMap, HeaderValue};
use chrono::{DateTime, Utc};
use identity_application::Secret;
use identity_application::queries::Authenticate;
use leptos::prelude::*;
use sk_kernel::{Actor, Grant, QueryHandler};

use super::AppState;

/// The session of a signed-in browser.
pub(crate) const SESSION: &str = "sk_session";
/// A sign-in link being used, between opening it and registering a passkey.
pub(crate) const LINK: &str = "sk_link";
/// A recruiter's sign-in or invitation link, between opening it and the
/// click that uses it.
pub(crate) const ENTRY: &str = "sk_entry";

/// The secret a cookie of the request carries, if it can be one.
pub(crate) fn read(headers: &HeaderMap, name: &str) -> Option<Secret> {
    headers
        .get_all(COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|header| header.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(key, _)| *key == name)
        .and_then(|(_, value)| Secret::parse(value).ok())
}

/// A `Set-Cookie` value keeping `value` until `expires_at`.
pub(crate) fn set(name: &str, value: &str, expires_at: DateTime<Utc>, secure: bool) -> String {
    let max_age = (expires_at - Utc::now()).num_seconds().max(0);
    format!(
        "{name}={value}; Path=/; Max-Age={max_age}; HttpOnly; SameSite=Lax{}",
        if secure { "; Secure" } else { "" }
    )
}

/// A `Set-Cookie` value removing the cookie.
pub(crate) fn clear(name: &str, secure: bool) -> String {
    format!(
        "{name}=; Path=/; Max-Age=0; HttpOnly; SameSite=Lax{}",
        if secure { "; Secure" } else { "" }
    )
}

/// The application state, in a server function or a page rendered by the
/// server.
///
/// # Errors
///
/// When the state was not provided, which is a wiring mistake.
pub(crate) fn app_state() -> Result<AppState, ServerFnError> {
    use_context::<AppState>()
        .ok_or_else(|| ServerFnError::new("application state is not configured"))
}

/// The secret of a cookie of the current request.
///
/// # Errors
///
/// When the request cannot be read.
pub(crate) async fn cookie(name: &str) -> Result<Option<Secret>, ServerFnError> {
    let headers: HeaderMap = leptos_axum::extract().await?;
    Ok(read(&headers, name))
}

/// The last address a proxy added to `X-Forwarded-For`: the visitor's, as
/// the proxy saw it. The ones before could be written by anybody.
pub(crate) fn forwarded_for(headers: &HeaderMap) -> Option<std::net::IpAddr> {
    headers
        .get_all("x-forwarded-for")
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|header| header.split(','))
        .next_back()
        .and_then(|address| address.trim().parse().ok())
}

/// The address the current request comes from, for counting failed
/// sign-ins; `None` when it cannot be told.
pub(crate) async fn origin() -> Option<std::net::IpAddr> {
    use std::net::SocketAddr;

    use axum::extract::ConnectInfo;

    if app_state().ok()?.site().behind_proxy() {
        let headers: HeaderMap = leptos_axum::extract().await.ok()?;
        forwarded_for(&headers)
    } else {
        let ConnectInfo(peer) = leptos_axum::extract::<ConnectInfo<SocketAddr>>()
            .await
            .ok()?;
        Some(peer.ip())
    }
}

/// Adds a `Set-Cookie` header to the response.
pub(crate) fn send(cookie: &str) {
    if let (Some(response), Ok(value)) = (
        use_context::<leptos_axum::ResponseOptions>(),
        HeaderValue::from_str(cookie),
    ) {
        response.append_header(SET_COOKIE, value);
    }
}

/// Sends the cookie of a session just opened.
///
/// # Errors
///
/// When the state was not provided, which is a wiring mistake.
pub(crate) fn open(issued: &identity_application::IssuedSecret) -> Result<(), ServerFnError> {
    let secure = app_state()?.site().is_secure();
    send(&set(SESSION, &issued.secret, issued.expires_at, secure));
    Ok(())
}

/// Answers `403 Forbidden`: the request lacks the rights it needs.
pub(crate) fn forbid() {
    if let Some(response) = use_context::<leptos_axum::ResponseOptions>() {
        response.set_status(axum::http::StatusCode::FORBIDDEN);
    }
}

/// The owner sending the current request, for a private page being read.
/// Anyone else is refused (`403`), and a page being rendered is sent to the
/// sign-in page in `language` instead (`302`).
///
/// # Errors
///
/// When the caller is not the owner, or the session cannot be read.
pub(crate) async fn owner_or_sign_in(language: &str) -> Result<Actor, ServerFnError> {
    use crate::app::routes::Page;
    use crate::i18n::Locale;

    let actor = actor().await?;
    if actor.holds(Grant::Owner) {
        return Ok(actor);
    }
    forbid();
    let lang = Locale::from_code(language).unwrap_or(Locale::FALLBACK);
    leptos_axum::redirect(Page::SignIn.path(lang));
    Err(ServerFnError::new("the owner's session is required"))
}

/// Who sends the current request.
///
/// # Errors
///
/// When the session cannot be read from storage.
pub(crate) async fn actor() -> Result<Actor, ServerFnError> {
    let state = app_state()?;
    let session = cookie(SESSION).await?;
    state
        .access
        .handle(Authenticate { session })
        .await
        .map_err(|error| {
            tracing::error!(?error, "cannot read the session");
            ServerFnError::new("cannot read the session")
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_visitor_is_the_last_address_the_proxy_added() {
        let mut headers = HeaderMap::new();
        assert_eq!(forwarded_for(&headers), None);

        headers.insert(
            "x-forwarded-for",
            HeaderValue::from_static("10.0.0.1, 203.0.113.7"),
        );
        assert_eq!(forwarded_for(&headers), "203.0.113.7".parse().ok());

        headers.insert(
            "x-forwarded-for",
            HeaderValue::from_static("not an address"),
        );
        assert_eq!(forwarded_for(&headers), None);
    }

    #[test]
    fn reads_a_cookie_among_others() {
        let secret = Secret::generate();
        let mut headers = HeaderMap::new();
        headers.insert(
            COOKIE,
            format!("lang=fr; {SESSION}={}; theme=dark", secret.expose())
                .parse()
                .expect("valid header"),
        );

        assert_eq!(read(&headers, SESSION), Some(secret));
        assert_eq!(read(&headers, LINK), None);
    }

    #[test]
    fn ignores_what_cannot_be_a_secret() {
        let mut headers = HeaderMap::new();
        headers.insert(
            COOKIE,
            format!("{SESSION}=forged").parse().expect("valid header"),
        );

        assert_eq!(read(&headers, SESSION), None);
    }

    #[test]
    fn cookies_are_out_of_reach_of_scripts_and_other_sites() {
        let cookie = set(
            SESSION,
            "value",
            Utc::now() + chrono::TimeDelta::hours(1),
            true,
        );

        assert!(cookie.starts_with("sk_session=value; Path=/; Max-Age=3"));
        assert!(cookie.ends_with("; HttpOnly; SameSite=Lax; Secure"));
        assert!(!clear(LINK, false).contains("Secure"));
        assert!(clear(LINK, false).contains("Max-Age=0"));
    }
}
