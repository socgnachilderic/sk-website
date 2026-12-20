#![allow(
    clippy::unused_async_trait_impl,
    reason = "`#[server]` generates a browser-side stub with nothing to await"
)]

use leptos::prelude::*;

use super::{ArticleAnswer, ArticleCardView, ArticlesView};

/// How many articles the home page puts forward at most.
#[cfg(feature = "ssr")]
const FEATURED: usize = 3;

#[cfg(feature = "ssr")]
fn language(code: &str) -> Result<sk_kernel::Language, ServerFnError> {
    code.parse()
        .map_err(|error: sk_kernel::UnknownLanguage| ServerFnError::new(error.to_string()))
}

#[cfg(feature = "ssr")]
fn failed(error: &blog_application::BlogError) -> ServerFnError {
    tracing::error!(?error, "cannot read the articles");
    ServerFnError::new("cannot read the articles")
}

/// The articles for a reader of a language of the site (`fr`, `en`), filed
/// under a topic when one is given. A topic that names nothing matches
/// nothing.
#[server]
pub(crate) async fn fetch_articles(
    language: String,
    topic: Option<String>,
) -> Result<ArticlesView, ServerFnError> {
    use blog_application::queries::ListArticles;
    use sk_kernel::QueryHandler;

    use crate::server::session::{actor, app_state};

    let topic = topic.map(|value| value.parse()).transpose();
    let valid = topic.is_ok();
    let mut list = app_state()?
        .blog
        .handle(ListArticles {
            actor: actor().await?,
            language: self::language(&language)?,
            topic: topic.ok().flatten(),
        })
        .await
        .map_err(|error| failed(&error))?;
    if !valid {
        list.articles.clear();
    }
    Ok(list.into())
}

/// The article at `slug` for a reader of `language`.
#[server]
pub(crate) async fn fetch_article(
    language: String,
    slug: String,
) -> Result<ArticleAnswer, ServerFnError> {
    use blog_application::queries::GetArticle;
    use sk_kernel::QueryHandler;

    use crate::server::session::{actor, app_state};

    let Ok(slug) = slug.parse() else {
        return Ok(ArticleAnswer::Missing);
    };
    let lookup = app_state()?
        .blog
        .handle(GetArticle {
            actor: actor().await?,
            language: self::language(&language)?,
            slug,
        })
        .await
        .map_err(|error| failed(&error))?;
    Ok(lookup.into())
}

/// The published articles the owner put forward, for the home page.
#[server]
pub(crate) async fn fetch_featured_articles(
    language: String,
) -> Result<Vec<ArticleCardView>, ServerFnError> {
    use blog_application::queries::FeaturedArticles;
    use sk_kernel::QueryHandler;

    use crate::server::session::app_state;

    let cards = app_state()?
        .blog
        .handle(FeaturedArticles {
            language: self::language(&language)?,
            limit: FEATURED,
        })
        .await
        .map_err(|error| failed(&error))?;
    Ok(cards.into_iter().map(Into::into).collect())
}
