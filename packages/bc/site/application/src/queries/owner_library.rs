use std::sync::Arc;

use site_domain::{NotablePostRepository, QuoteRepository, ReadingRepository};
use sk_kernel::{Actor, Grant, QueryHandler};

use crate::SiteError;
use crate::dto::{OwnerBookDto, OwnerPostDto, OwnerQuoteDto};

/// The whole library, with where each quote is used; the owner's alone.
#[derive(Debug, Clone)]
pub struct OwnerQuotes {
    pub actor: Actor,
}

/// The reading notebook in every language, in its order; the owner's alone.
#[derive(Debug, Clone)]
pub struct OwnerBooks {
    pub actor: Actor,
}

/// Every publication in every language, in their order; the owner's alone.
#[derive(Debug, Clone)]
pub struct OwnerPosts {
    pub actor: Actor,
}

/// What the owner works on: quotes, books and publications, never cached.
#[derive(Debug)]
pub struct LibraryQueryHandler<Q, R, P> {
    quotes: Arc<Q>,
    reading: Arc<R>,
    posts: Arc<P>,
}

impl<Q, R, P> LibraryQueryHandler<Q, R, P> {
    pub fn new(quotes: Arc<Q>, reading: Arc<R>, posts: Arc<P>) -> Self {
        Self {
            quotes,
            reading,
            posts,
        }
    }
}

impl<Q, R, P> QueryHandler<OwnerQuotes> for LibraryQueryHandler<Q, R, P>
where
    Q: QuoteRepository,
    R: ReadingRepository,
    P: NotablePostRepository,
{
    type Output = Vec<OwnerQuoteDto>;
    type Error = SiteError;

    async fn handle(&self, query: OwnerQuotes) -> Result<Vec<OwnerQuoteDto>, SiteError> {
        query.actor.require(Grant::Owner)?;
        let journey = self.quotes.journey().await?;
        let books = self.reading.books().await?;
        Ok(self
            .quotes
            .all()
            .await?
            .iter()
            .map(|quote| OwnerQuoteDto::new(quote, &journey, &books))
            .collect())
    }
}

impl<Q, R, P> QueryHandler<OwnerBooks> for LibraryQueryHandler<Q, R, P>
where
    Q: QuoteRepository,
    R: ReadingRepository,
    P: NotablePostRepository,
{
    type Output = Vec<OwnerBookDto>;
    type Error = SiteError;

    async fn handle(&self, query: OwnerBooks) -> Result<Vec<OwnerBookDto>, SiteError> {
        query.actor.require(Grant::Owner)?;
        let books = self.reading.books().await?;
        Ok(books
            .iter()
            .map(|(book, _)| OwnerBookDto::new(book))
            .collect())
    }
}

impl<Q, R, P> QueryHandler<OwnerPosts> for LibraryQueryHandler<Q, R, P>
where
    Q: QuoteRepository,
    R: ReadingRepository,
    P: NotablePostRepository,
{
    type Output = Vec<OwnerPostDto>;
    type Error = SiteError;

    async fn handle(&self, query: OwnerPosts) -> Result<Vec<OwnerPostDto>, SiteError> {
        query.actor.require(Grant::Owner)?;
        let posts = self.posts.posts().await?;
        Ok(posts.iter().map(OwnerPostDto::new).collect())
    }
}

#[cfg(test)]
mod tests {
    use site_domain::JourneyStep;

    use super::*;
    use crate::testing::{
        InMemoryPosts, InMemoryQuoteRepository, InMemoryReading, book, owner, quote, slug,
    };

    #[tokio::test]
    async fn the_owner_sees_where_each_quote_is_used() {
        let quotes = Arc::new(InMemoryQuoteRepository::default());
        quotes.save(&quote("delphi")).await.expect("saved");
        quotes.save(&quote("gall")).await.expect("saved");
        quotes
            .set_journey(&[(JourneyStep::Api, slug("gall"))])
            .await
            .expect("saved");
        let reading = Arc::new(InMemoryReading::default());
        reading
            .replace_books(&[book("maxims", "delphi")])
            .await
            .expect("saved");
        let library = LibraryQueryHandler::new(quotes, reading, Arc::new(InMemoryPosts::default()));

        let shown = library
            .handle(OwnerQuotes { actor: owner() })
            .await
            .expect("read");

        assert_eq!(shown[0].books, ["maxims"]);
        assert_eq!(shown[0].steps, [] as [&str; 0]);
        assert_eq!(shown[1].steps, ["api"]);
        assert_eq!(shown[1].texts.len(), 2);
        assert!(matches!(
            library
                .handle(OwnerBooks {
                    actor: Actor::Visitor
                })
                .await,
            Err(SiteError::Denied(_))
        ));
    }
}
