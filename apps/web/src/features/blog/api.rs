#![allow(
    clippy::unused_async_trait_impl,
    reason = "`#[server]` generates a browser-side stub with nothing to await"
)]

use leptos::prelude::*;

use super::{ArticleAnswer, ArticleCardView, ArticlesView, Form};
use crate::i18n::Locale;
use crate::shared::error::AppError;

/// How many articles the home page puts forward at most.
#[cfg(feature = "ssr")]
const FEATURED: usize = 3;

#[cfg(feature = "ssr")]
fn failed(error: &blog_application::BlogError) -> AppError {
    AppError::failed(error, "read the articles")
}

/// The articles, or the workshops, for a reader of a language of the site,
/// filed under a topic when one is given. A topic that names nothing matches
/// nothing.
#[server]
pub(crate) async fn fetch_articles(
    language: Locale,
    form: Form,
    topic: Option<String>,
) -> Result<ArticlesView, AppError> {
    use blog_application::queries::ListArticles;
    use sk_kernel::QueryHandler;

    use crate::server::session::{actor, app_state};

    let topic = topic.map(|value| value.parse()).transpose();
    let valid = topic.is_ok();
    let mut list = app_state()?
        .blog
        .handle(ListArticles {
            actor: actor().await?,
            language: language.into(),
            form: form.into(),
            topic: topic.ok().flatten(),
        })
        .await
        .map_err(|error| failed(&error))?;

    if !valid {
        list.articles.clear();
    }

    Ok(list.into())
}

/// The article, or the workshop, at `slug` for a reader of `language`.
#[server]
pub(crate) async fn fetch_article(
    language: Locale,
    form: Form,
    slug: String,
) -> Result<ArticleAnswer, AppError> {
    use blog_application::ArticleLookup;
    use blog_application::queries::GetArticle;
    use discussion_domain::TargetKind;
    use sk_kernel::QueryHandler;

    use crate::features::discussion::discussion_about;
    use crate::features::document::name_technologies;
    use crate::server::session::{actor, app_state};

    let Ok(slug) = slug.parse() else {
        return Ok(ArticleAnswer::Missing);
    };

    let state = app_state()?;
    let actor = actor().await?;
    let lookup = state
        .blog
        .handle(GetArticle {
            actor: actor.clone(),
            language: language.into(),
            form: form.into(),
            slug,
        })
        .await
        .map_err(|error| failed(&error))?;

    let published = match &lookup {
        ArticleLookup::Found(article) if article.published.is_some() => Some(article.id),
        _ => None,
    };

    let mut answer = ArticleAnswer::from(lookup);

    if let ArticleAnswer::Found(article) = &mut answer {
        name_technologies(&mut article.blocks, &state, &actor, language).await;

        if let Some(id) = published {
            article.discussion = discussion_about(TargetKind::Article, id, &state, &actor).await;
        }
    }

    Ok(answer)
}

/// The published articles the owner put forward, for the home page.
#[server]
pub(crate) async fn fetch_featured_articles(
    language: Locale,
) -> Result<Vec<ArticleCardView>, AppError> {
    use blog_application::queries::FeaturedArticles;
    use sk_kernel::QueryHandler;

    use crate::server::session::app_state;

    let cards = app_state()?
        .blog
        .handle(FeaturedArticles {
            language: language.into(),
            limit: FEATURED,
        })
        .await
        .map_err(|error| failed(&error))?;
    Ok(cards.into_iter().map(Into::into).collect())
}
