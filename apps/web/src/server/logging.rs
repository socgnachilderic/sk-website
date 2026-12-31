//! The server's journal: one line per request, the events of the use
//! cases within it, and panics, as text in development and JSON lines in
//! production (`LOG_FORMAT=json`), filtered by `RUST_LOG`.
//!
//! Lines never carry what identifies a visitor: no address, no query
//! string, no cookie, and the secret of a sign-in link is masked.

use std::borrow::Cow;
use std::time::Instant;

use axum::extract::Request;
use axum::http::HeaderName;
use axum::middleware::Next;
use axum::response::Response;
use tracing::Instrument;
use tracing_subscriber::EnvFilter;

/// What is logged when `RUST_LOG` is not set.
const DEFAULT_FILTER: &str = "info";
/// The header that names a request, set by `SetRequestIdLayer`.
pub(super) const REQUEST_ID: HeaderName = HeaderName::from_static("x-request-id");
/// Requests for these files are logged only with `RUST_LOG=debug`: they
/// follow every page.
const ASSETS: [&str; 6] = [
    "/pkg/",
    "/fonts/",
    "/character/",
    "/og/",
    "/favicon",
    "/logo",
];
/// Addresses whose last segment is a secret.
const SECRET_PATHS: [&str; 2] = ["/auth/passkey/", "/auth/link/"];

/// Starts the journal; call once, before anything logs.
pub fn init() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| DEFAULT_FILTER.into());
    let json = std::env::var("LOG_FORMAT").is_ok_and(|format| format.eq_ignore_ascii_case("json"));
    let builder = tracing_subscriber::fmt().with_env_filter(filter);

    if json {
        builder
            .json()
            .flatten_event(true)
            .with_current_span(true)
            .init();
    } else {
        builder.init();
    }

    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic| {
        tracing::error!(%panic, "panicked");
        default_hook(panic);
    }));
}

/// Logs each request once answered: method, path, status and duration, at
/// a level that follows the status. The use cases' events within it carry
/// its id.
pub(super) async fn log_request(request: Request, next: Next) -> Response {
    let started = Instant::now();
    let method = request.method().clone();
    let path = loggable_path(request.uri().path()).into_owned();
    let id = request
        .headers()
        .get(&REQUEST_ID)
        .and_then(|id| id.to_str().ok())
        .unwrap_or_default()
        .to_owned();
    let asset = ASSETS.iter().any(|prefix| path.starts_with(prefix));
    let span = tracing::info_span!("request", %id, %method, %path);

    let response = next.run(request).instrument(span.clone()).await;

    let status = response.status().as_u16();
    let elapsed_ms = started.elapsed().as_millis();
    let _entered = span.enter();

    match status {
        500.. => tracing::error!(status, elapsed_ms, "answered"),
        400.. if !asset => tracing::warn!(status, elapsed_ms, "answered"),
        _ if asset => tracing::debug!(status, elapsed_ms, "answered"),
        _ => tracing::info!(status, elapsed_ms, "answered"),
    }

    response
}

/// The path as it may be written down: the secret of a sign-in link is
/// masked.
fn loggable_path(path: &str) -> Cow<'_, str> {
    SECRET_PATHS
        .iter()
        .find(|prefix| path.starts_with(*prefix) && path.len() > prefix.len())
        .map_or(Cow::Borrowed(path), |prefix| {
            Cow::Owned(format!("{prefix}…"))
        })
}

#[cfg(test)]
mod tests {
    use super::loggable_path;

    #[test]
    fn a_sign_in_link_loses_its_secret() {
        assert_eq!(loggable_path("/auth/passkey/s3cr3t"), "/auth/passkey/…");
        assert_eq!(loggable_path("/auth/link/s3cr3t"), "/auth/link/…");
    }

    #[test]
    fn other_paths_are_kept() {
        assert_eq!(loggable_path("/fr/projects/maduka"), "/fr/projects/maduka");
        assert_eq!(loggable_path("/auth/link/"), "/auth/link/");
    }
}
