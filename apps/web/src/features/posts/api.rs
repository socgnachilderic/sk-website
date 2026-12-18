#![allow(
    clippy::unused_async_trait_impl,
    reason = "`#[server]` generates a browser-side stub with nothing to await"
)]

use leptos::prelude::*;

use super::PostView;

/// The publications put forward, in a language of the site (`fr`, `en`).
#[server]
pub(crate) async fn fetch_notable_posts(language: String) -> Result<Vec<PostView>, ServerFnError> {
    use site_application::queries::GetNotablePosts;
    use sk_kernel::{Language, QueryHandler, UnknownLanguage};

    use crate::server::session::app_state;

    let language: Language = language
        .parse()
        .map_err(|error: UnknownLanguage| ServerFnError::new(error.to_string()))?;
    let posts = app_state()?
        .get_notable_posts
        .handle(GetNotablePosts { language })
        .await
        .map_err(|error| {
            tracing::error!(?error, "cannot read the notable posts");
            ServerFnError::new("cannot read the notable posts")
        })?;
    Ok(posts.into_iter().map(PostView::from).collect())
}
