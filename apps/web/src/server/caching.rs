//! `Cache-Control` for static files. Pages are rendered per request and keep
//! the default (no header).

use axum::extract::{Request, State};
use axum::http::HeaderValue;
use axum::http::header::CACHE_CONTROL;
use axum::middleware::Next;
use axum::response::Response;

/// How long browsers may keep static files.
#[derive(Debug, Clone, Copy)]
pub(super) struct CachePolicy {
    /// The bundle names carry a hash of their content (release builds), so a
    /// new version has a new name and the old one can be kept forever.
    pub(super) hashed_bundle: bool,
}

const FOREVER: &str = "public, max-age=31536000, immutable";
const A_MONTH: &str = "public, max-age=2592000";
const A_DAY: &str = "public, max-age=86400";

impl CachePolicy {
    fn for_path(self, path: &str) -> Option<&'static str> {
        if path.starts_with("/pkg/") {
            self.hashed_bundle.then_some(FOREVER)
        } else if path.starts_with("/character/") || path.starts_with("/media/") {
            // Always hashed: `apps/web/character/build.sh` names the
            // character's files, the media store its images.
            Some(FOREVER)
        } else if path.starts_with("/fonts/") {
            Some(A_MONTH)
        } else if path.starts_with("/og/")
            || path.starts_with("/favicon")
            || path.starts_with("/logo")
            || path.starts_with("/apple-touch-icon")
        {
            Some(A_DAY)
        } else {
            None
        }
    }
}

pub(super) async fn cache_control(
    State(policy): State<CachePolicy>,
    request: Request,
    next: Next,
) -> Response {
    let directive = policy.for_path(request.uri().path());
    let mut response = next.run(request).await;

    if let Some(directive) = directive
        && response.status().is_success()
    {
        response
            .headers_mut()
            .insert(CACHE_CONTROL, HeaderValue::from_static(directive));
    }

    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bundle_is_immutable_only_when_its_names_are_hashed() {
        let hashed = CachePolicy {
            hashed_bundle: true,
        };
        let plain = CachePolicy {
            hashed_bundle: false,
        };
        assert_eq!(hashed.for_path("/pkg/sk-website.0a1b.wasm"), Some(FOREVER));
        assert_eq!(plain.for_path("/pkg/sk-website.wasm"), None);
    }

    #[test]
    fn the_character_and_the_images_are_always_immutable() {
        let plain = CachePolicy {
            hashed_bundle: false,
        };
        assert_eq!(
            plain.for_path("/character/character.0a1b2c3d.glb"),
            Some(FOREVER)
        );
        assert_eq!(
            plain.for_path("/media/0123456789abcdef0123456789abcdef.jpg"),
            Some(FOREVER)
        );
    }

    #[test]
    fn pages_are_not_cached() {
        let policy = CachePolicy {
            hashed_bundle: true,
        };
        assert_eq!(policy.for_path("/fr"), None);
        assert_eq!(
            policy.for_path("/fonts/albert-sans-latin.woff2"),
            Some(A_MONTH)
        );
        assert_eq!(policy.for_path("/og/fr.png"), Some(A_DAY));
    }
}
