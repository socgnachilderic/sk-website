//! The site's static files (bundle, fonts, pictures), looked up before any
//! page. Leptos can serve them itself, but inside the reactive context of a
//! page: one drawn on the same thread at that moment, an error page above
//! all, could lend its status to a file that exists.

use std::convert::Infallible;

use axum::body::Body;
use axum::extract::Request;
use axum::response::Response;
use tower::Service;
use tower_http::services::ServeDir;

/// Serves the files of `root`, compressed at build time when they were, and
/// leaves every other address to `page`.
pub(super) fn site_files<P>(root: &str, page: P) -> ServeDir<P>
where
    P: Service<Request, Response = Response<Body>, Error = Infallible> + Clone,
{
    ServeDir::new(root)
        .append_index_html_on_directories(false)
        .precompressed_br()
        .precompressed_gzip()
        .fallback(page)
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use tower::{ServiceExt, service_fn};

    use super::*;

    const PUBLIC: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/public");

    async fn status_of(path: &str) -> StatusCode {
        let page = service_fn(|_: Request| async {
            let mut page = Response::new(Body::empty());
            *page.status_mut() = StatusCode::IM_A_TEAPOT;
            Ok::<_, Infallible>(page)
        });
        let request = Request::builder()
            .uri(path)
            .body(Body::empty())
            .expect("a valid request");

        site_files(PUBLIC, page)
            .oneshot(request)
            .await
            .expect("the service never fails")
            .status()
    }

    #[tokio::test]
    async fn only_what_is_no_file_reaches_the_page() {
        assert_eq!(status_of("/favicon.svg").await, StatusCode::OK);
        assert_eq!(status_of("/missing.svg").await, StatusCode::IM_A_TEAPOT);
        assert_eq!(status_of("/fr").await, StatusCode::IM_A_TEAPOT);
    }
}
