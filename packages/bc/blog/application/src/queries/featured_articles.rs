use blog_domain::{ArticleRepository, Language, TopicRepository};
use sk_kernel::{Actor, QueryHandler};

use super::{BlogQueryHandler, card, newest_first};
use crate::{ArticleCard, BlogError};

/// The articles the owner put forward on the home page, published ones only,
/// the latest first, at most `limit`.
#[derive(Debug, Clone)]
pub struct FeaturedArticles {
    pub language: Language,
    pub limit: usize,
}

impl<R: ArticleRepository + TopicRepository> QueryHandler<FeaturedArticles>
    for BlogQueryHandler<R>
{
    type Output = Vec<ArticleCard>;
    type Error = BlogError;

    async fn handle(&self, query: FeaturedArticles) -> Result<Vec<ArticleCard>, BlogError> {
        // The home page is the same for everyone: drafts never reach it,
        // not even for the owner.
        let reader = Actor::Visitor;
        let (articles, topics) = self.readable(&reader).await?;
        let mut cards: Vec<_> = articles
            .iter()
            .filter(|article| article.is_featured())
            .filter_map(|article| card(article, &topics, query.language, &reader))
            .collect();
        newest_first(&mut cards);
        cards.truncate(query.limit);
        Ok(cards)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::blog;

    #[tokio::test]
    async fn only_featured_and_published_articles_reach_the_home_page() {
        let handler = BlogQueryHandler::new(blog().await);

        let featured = handler
            .handle(FeaturedArticles {
                language: Language::French,
                limit: 3,
            })
            .await
            .expect("listed");

        let titles: Vec<_> = featured.iter().map(|card| card.title.as_str()).collect();
        assert_eq!(titles, ["Le cache"]);
    }
}
