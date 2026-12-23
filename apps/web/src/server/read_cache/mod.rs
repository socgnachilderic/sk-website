//! What the public pages read again and again, kept in memory between
//! requests: the case studies, the résumé, the owner's identity, the quotes,
//! the reading notebook and the posts.
//!
//! A [`Cached`] handler answers from memory what it already read for the
//! same question, asked by the same audience (never the same person: what
//! is kept is shared by everyone of that audience, so private data is never
//! cached). A change of content empties its topic: `sk-cli` announces its
//! imports on [`CONTENT_CHANNEL`], which [`listen`] hears; a few minutes'
//! life is the safety net for a notice missed.

mod keys;

use std::any::{Any, type_name};
use std::sync::Arc;
use std::time::Duration;

use moka::future::Cache;
use sk_kernel::{CONTENT_CHANNEL, ContentTopic, QueryHandler};
use sqlx::PgPool;
use sqlx::postgres::PgListener;

/// How long an answer is kept at most.
const LIFE: Duration = Duration::from_mins(10);
/// How many answers are kept at most; the least used go first.
const CAPACITY: u64 = 2_000;
/// The wait before listening again once the connection was lost.
const RETRY: Duration = Duration::from_secs(5);

type Key = (ContentTopic, String);
type Value = Arc<dyn Any + Send + Sync>;

/// A question whose answer may be kept: the same for everyone who asks it
/// with the same [`Cacheable::key`].
pub(crate) trait Cacheable {
    /// What the answer is drawn from: a change there forgets it.
    const TOPIC: ContentTopic;

    /// Everything the answer depends on: the audience, not the person.
    fn key(&self) -> String;
}

/// Answers kept in memory, by topic.
#[derive(Clone)]
pub struct ReadCache {
    entries: Cache<Key, Value>,
}

impl std::fmt::Debug for ReadCache {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ReadCache")
            .field("entries", &self.entries.entry_count())
            .finish()
    }
}

impl Default for ReadCache {
    fn default() -> Self {
        Self {
            entries: Cache::builder()
                .max_capacity(CAPACITY)
                .time_to_live(LIFE)
                .support_invalidation_closures()
                .build(),
        }
    }
}

impl ReadCache {
    /// The answer kept under `key`, or the one `load` reads, kept for next
    /// time. A failure is never kept.
    async fn remember<T, E, F>(&self, key: Key, load: impl FnOnce() -> F) -> Result<T, E>
    where
        F: Future<Output = Result<T, E>>,
        T: Clone + Send + Sync + 'static,
    {
        if let Some(kept) = self.entries.get(&key).await
            && let Some(answer) = kept.downcast_ref::<T>()
        {
            return Ok(answer.clone());
        }

        let answer = load().await?;
        self.entries.insert(key, Arc::new(answer.clone())).await;
        Ok(answer)
    }

    /// Forgets every answer drawn from `topic`.
    pub fn forget(&self, topic: ContentTopic) {
        if let Err(error) = self
            .entries
            .invalidate_entries_if(move |(kept, _), _| *kept == topic)
        {
            tracing::error!(%error, "cannot forget a topic: forgetting everything");
            self.entries.invalidate_all();
        }
    }

    fn forget_everything(&self) {
        self.entries.invalidate_all();
    }
}

/// A query handler that answers from [`ReadCache`] when it can.
#[derive(Debug)]
pub(crate) struct Cached<H> {
    inner: Arc<H>,
    cache: ReadCache,
}

impl<H> Cached<H> {
    pub(crate) fn new(inner: Arc<H>, cache: ReadCache) -> Self {
        Self { inner, cache }
    }
}

impl<Q, H> QueryHandler<Q> for Cached<H>
where
    Q: Cacheable + Send,
    H: QueryHandler<Q>,
    H::Output: Clone + Send + Sync + 'static,
{
    type Output = H::Output;
    type Error = H::Error;

    async fn handle(&self, query: Q) -> Result<Self::Output, Self::Error> {
        // Two questions may share a key's words: the query's type tells them apart.
        let key = (Q::TOPIC, format!("{}:{}", type_name::<Q>(), query.key()));
        self.cache.remember(key, || self.inner.handle(query)).await
    }
}

/// Forgets what changed, as `sk-cli` announces it, until the server stops.
/// Notices missed while the connection was down are made up for by
/// forgetting everything once it is back.
pub async fn listen(pool: PgPool, cache: ReadCache) {
    loop {
        match hear(&pool, &cache).await {
            Ok(()) => return,
            Err(error) => {
                tracing::warn!(%error, "lost the content notices: listening again soon");
                tokio::time::sleep(RETRY).await;
                cache.forget_everything();
            }
        }
    }
}

async fn hear(pool: &PgPool, cache: &ReadCache) -> Result<(), sqlx::Error> {
    let mut listener = PgListener::connect_with(pool).await?;
    listener.listen(CONTENT_CHANNEL).await?;

    loop {
        let notice = listener.recv().await?;

        match notice.payload().parse::<ContentTopic>() {
            Ok(topic) => {
                tracing::info!(%topic, "content changed: forgetting what was kept");
                cache.forget(topic);
            }
            Err(error) => tracing::warn!(%error, "an unknown content notice"),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;

    struct Question(&'static str);

    impl Cacheable for Question {
        const TOPIC: ContentTopic = ContentTopic::Portfolio;

        fn key(&self) -> String {
            self.0.to_owned()
        }
    }

    #[derive(Debug, thiserror::Error)]
    #[error("broken")]
    struct Broken;

    /// Counts how often it is really asked; fails when asked `broken`.
    #[derive(Default)]
    struct Counting(AtomicUsize);

    impl QueryHandler<Question> for Counting {
        type Output = String;
        type Error = Broken;

        fn handle(&self, query: Question) -> impl Future<Output = Result<String, Broken>> + Send {
            self.0.fetch_add(1, Ordering::SeqCst);
            std::future::ready(if query.0 == "broken" {
                Err(Broken)
            } else {
                Ok(query.0.to_uppercase())
            })
        }
    }

    fn cached() -> (Cached<Counting>, Arc<Counting>, ReadCache) {
        let inner = Arc::new(Counting::default());
        let cache = ReadCache::default();
        (Cached::new(inner.clone(), cache.clone()), inner, cache)
    }

    #[tokio::test]
    async fn the_same_question_is_answered_from_memory() {
        let (handler, inner, _) = cached();

        assert_eq!(handler.handle(Question("fr")).await.expect("read"), "FR");
        assert_eq!(handler.handle(Question("fr")).await.expect("read"), "FR");
        assert_eq!(handler.handle(Question("en")).await.expect("read"), "EN");

        assert_eq!(inner.0.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn a_failure_is_not_kept() {
        let (handler, inner, _) = cached();

        assert!(handler.handle(Question("broken")).await.is_err());
        assert!(handler.handle(Question("broken")).await.is_err());

        assert_eq!(inner.0.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn a_change_of_its_topic_forgets_it() {
        let (handler, inner, cache) = cached();
        handler.handle(Question("fr")).await.expect("read");

        cache.forget(ContentTopic::Site);
        cache.entries.run_pending_tasks().await;
        handler.handle(Question("fr")).await.expect("read");
        assert_eq!(inner.0.load(Ordering::SeqCst), 1, "another topic changed");

        cache.forget(ContentTopic::Portfolio);
        cache.entries.run_pending_tasks().await;
        handler.handle(Question("fr")).await.expect("read");
        assert_eq!(inner.0.load(Ordering::SeqCst), 2);
    }
}
