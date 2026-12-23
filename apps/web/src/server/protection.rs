//! What browsers are told to refuse: other people's scripts, the site shown
//! inside another one, files taken for what they are not. The server says it
//! itself, so it holds whatever proxy stands in front.

use std::sync::LazyLock;

use axum::extract::{Request, State};
use axum::http::HeaderValue;
use axum::http::header::{
    CONTENT_SECURITY_POLICY, HeaderMap, REFERRER_POLICY, STRICT_TRANSPORT_SECURITY,
    X_CONTENT_TYPE_OPTIONS,
};
use axum::middleware::Next;
use axum::response::Response;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use leptos::config::{Env, LeptosOptions};
use leptos::nonce::use_nonce;
use leptos::prelude::use_context;
use leptos_axum::ResponseOptions;
use sha2::{Digest, Sha256};

use crate::app::inline_scripts;

/// The site's own inline scripts, named by their content: a script put in the
/// page by a navigation in the browser has no nonce to show.
static OWN_SCRIPTS: LazyLock<String> = LazyLock::new(|| {
    inline_scripts()
        .map(|script| format!("'sha256-{}'", STANDARD.encode(Sha256::digest(script))))
        .join(" ")
});

/// Headers of every answer.
pub(super) async fn protect(State(secure): State<bool>, request: Request, next: Next) -> Response {
    let mut response = next.run(request).await;
    add_headers(response.headers_mut(), secure);
    response
}

fn add_headers(headers: &mut HeaderMap, secure: bool) {
    headers.insert(X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    headers.insert(
        REFERRER_POLICY,
        HeaderValue::from_static("strict-origin-when-cross-origin"),
    );
    headers.insert(
        "permissions-policy",
        HeaderValue::from_static("camera=(), microphone=(), geolocation=()"),
    );
    // A page brings its own policy; a file only has to stay out of frames.
    headers
        .entry(CONTENT_SECURITY_POLICY)
        .or_insert(HeaderValue::from_static("frame-ancestors 'none'"));

    if secure {
        headers.insert(
            STRICT_TRANSPORT_SECURITY,
            HeaderValue::from_static("max-age=31536000; includeSubDomains"),
        );
    }
}

/// Gives the page being rendered its content policy, with the nonce of the
/// scripts Leptos writes in it.
pub(super) fn guard_page(options: &LeptosOptions) {
    let nonce = use_nonce().map(|nonce| nonce.to_string());
    let policy = page_policy(nonce.as_deref(), options.env == Env::DEV);

    if let Some(response) = use_context::<ResponseOptions>()
        && let Ok(policy) = HeaderValue::from_str(&policy)
    {
        response.insert_header(CONTENT_SECURITY_POLICY, policy);
    }
}

fn page_policy(nonce: Option<&str>, development: bool) -> String {
    let nonce = nonce.map_or_else(String::new, |nonce| format!("'nonce-{nonce}' "));
    // The page reloads itself in development, told through a web socket.
    let reload = if development { " ws:" } else { "" };
    let own = &*OWN_SCRIPTS;
    [
        "default-src 'self'".to_owned(),
        // WebAssembly: the site's bundle and the decoder of the 3D model.
        format!("script-src 'self' 'wasm-unsafe-eval' {nonce}{own}"),
        // `style` attributes carry computed sizes and positions.
        "style-src 'self' 'unsafe-inline'".to_owned(),
        // `blob:` holds the textures unpacked from the 3D model.
        "img-src 'self' data: blob:".to_owned(),
        format!("connect-src 'self' blob:{reload}"),
        "object-src 'none'".to_owned(),
        "base-uri 'self'".to_owned(),
        "form-action 'self'".to_owned(),
        "frame-ancestors 'none'".to_owned(),
    ]
    .join("; ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_runs_its_own_scripts_and_no_other_inline_one() {
        let policy = page_policy(Some("abc"), false);
        let scripts = policy
            .split("; ")
            .find(|rule| rule.starts_with("script-src"))
            .expect("a rule for scripts");

        assert!(scripts.contains("'nonce-abc'"));
        assert_eq!(scripts.matches("'sha256-").count(), inline_scripts().len());
        assert!(!scripts.contains("'unsafe-inline'"));
        assert!(!policy.contains("ws:"));
    }

    #[test]
    fn a_file_keeps_out_of_frames_and_a_page_keeps_its_policy() {
        let mut file = HeaderMap::new();
        add_headers(&mut file, false);
        assert_eq!(file[CONTENT_SECURITY_POLICY], "frame-ancestors 'none'");
        assert!(!file.contains_key(STRICT_TRANSPORT_SECURITY));

        let mut page = HeaderMap::new();
        page.insert(
            CONTENT_SECURITY_POLICY,
            HeaderValue::from_static("default-src 'self'"),
        );
        add_headers(&mut page, true);
        assert_eq!(page[CONTENT_SECURITY_POLICY], "default-src 'self'");
        assert!(page.contains_key(STRICT_TRANSPORT_SECURITY));
    }
}
