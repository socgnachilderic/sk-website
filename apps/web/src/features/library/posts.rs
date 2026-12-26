#![allow(
    clippy::unused_async_trait_impl,
    reason = "`#[server]` generates a browser-side stub with nothing to await"
)]

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use super::Way;
use crate::shared::error::AppError;
use crate::shared::i18n::Bilingual;

/// The networks a publication may come from: code, name as it writes it.
pub(crate) const NETWORKS: [(&str, &str); 6] = [
    ("linkedin", "LinkedIn"),
    ("github", "GitHub"),
    ("x", "X"),
    ("mastodon", "Mastodon"),
    ("youtube", "YouTube"),
    ("blog", "Blog"),
];

/// A publication in one language.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct PostText {
    pub(crate) title: String,
    pub(crate) excerpt: String,
}

/// A publication as the owner edits it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct PostEntry {
    /// `None` until it is saved.
    pub(crate) slug: Option<String>,
    pub(crate) network: String,
    pub(crate) url: String,
    /// `YYYY-MM`.
    pub(crate) published: String,
    pub(crate) texts: Bilingual<PostText>,
}

/// Every publication, in the order of the home page.
#[server]
pub(crate) async fn list_owner_posts() -> Result<Vec<PostEntry>, AppError> {
    use site_application::queries::OwnerPosts;
    use sk_kernel::QueryHandler;

    use crate::features::site_pages::failure;
    use crate::server::session::{actor, app_state};

    let posts = app_state()?
        .library
        .handle(OwnerPosts {
            actor: actor().await?,
        })
        .await
        .map_err(|error| failure(error, "list the publications"))?;
    Ok(posts
        .into_iter()
        .map(|post| PostEntry {
            slug: Some(post.slug),
            network: post.network,
            url: post.url,
            published: post.published,
            texts: Bilingual::of(post.texts.into_iter().map(|text| {
                (
                    text.language,
                    PostText {
                        title: text.title,
                        excerpt: text.excerpt,
                    },
                )
            })),
        })
        .collect())
}

/// Saves a publication: a new one, put last, without a slug.
#[server(input = leptos::server_fn::codec::Json)]
pub(crate) async fn save_post(post: PostEntry) -> Result<(), AppError> {
    use site_application::commands::SavePost;
    use sk_kernel::{CommandHandler, ContentTopic};

    use super::parsed;
    use crate::features::site_pages::failure;
    use crate::server::session::{actor, app_state};

    let texts = post.texts.each(|told| {
        site_domain::PostText::new(&told.title, &told.excerpt)
            .map_err(|error| AppError::rule(&error))
    })?;
    let state = app_state()?;
    state
        .post_writer
        .handle(SavePost {
            actor: actor().await?,
            slug: post.slug.as_deref().map(parsed).transpose()?,
            network: parsed(&post.network)?,
            url: post.url,
            published: parsed(&post.published)?,
            texts,
        })
        .await
        .map_err(|error| failure(error, "save the publication"))?;
    state.cache.forget(ContentTopic::Site);
    Ok(())
}

/// Takes a publication off the home page. It stays on its network.
#[server]
pub(crate) async fn remove_post(slug: String) -> Result<(), AppError> {
    use site_application::commands::RemovePost;
    use sk_kernel::{CommandHandler, ContentTopic};

    use super::parsed;
    use crate::features::site_pages::failure;
    use crate::server::session::{actor, app_state};

    let state = app_state()?;
    state
        .post_writer
        .handle(RemovePost {
            actor: actor().await?,
            slug: parsed(&slug)?,
        })
        .await
        .map_err(|error| failure(error, "remove the publication"))?;
    state.cache.forget(ContentTopic::Site);
    Ok(())
}

/// Moves a publication by one place.
#[server]
pub(crate) async fn move_post(slug: String, way: Way) -> Result<(), AppError> {
    use site_application::commands::MovePost;
    use sk_kernel::{CommandHandler, ContentTopic};

    use super::parsed;
    use crate::features::site_pages::failure;
    use crate::server::session::{actor, app_state};

    let state = app_state()?;
    state
        .post_writer
        .handle(MovePost {
            actor: actor().await?,
            slug: parsed(&slug)?,
            towards: way.into(),
        })
        .await
        .map_err(|error| failure(error, "move the publication"))?;
    state.cache.forget(ContentTopic::Site);
    Ok(())
}
