#![allow(
    clippy::unused_async_trait_impl,
    reason = "`#[server]` generates a browser-side stub with nothing to await"
)]

use leptos::prelude::*;

use super::PostView;
use crate::i18n::Locale;
use crate::shared::error::AppError;

/// The publications put forward, in a language of the site.
#[server]
pub(crate) async fn fetch_notable_posts(language: Locale) -> Result<Vec<PostView>, AppError> {
    use site_application::queries::GetNotablePosts;
    use sk_kernel::QueryHandler;

    use crate::server::session::app_state;

    let language = sk_kernel::Language::from(language);
    let posts = app_state()?
        .get_notable_posts
        .handle(GetNotablePosts { language })
        .await
        .map_err(|error| AppError::failed(&error, "read the notable posts"))?;
    Ok(posts.into_iter().map(PostView::from).collect())
}
