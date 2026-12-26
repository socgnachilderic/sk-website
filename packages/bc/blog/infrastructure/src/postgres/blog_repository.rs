use blog_domain::{Article, ArticleRepository, Language, Slug, Topic, TopicRepository};
use sk_kernel::RepositoryError;
use sqlx::types::Json;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::rows::{self, ArticleRow, ArticleTopicRow, TopicNameRow, VersionRow};

/// [`ArticleRepository`] and [`TopicRepository`] backed by the `blog_*`
/// tables.
#[derive(Debug, Clone)]
pub struct PgBlogRepository {
    pool: PgPool,
}

impl PgBlogRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// The articles among `ids`, the latest written first.
    async fn load(&self, ids: &[Uuid]) -> Result<Vec<Article>, RepositoryError> {
        let articles: Vec<ArticleRow> = sqlx::query_as(
            "SELECT a.article_id, a.form, a.featured, a.created_at, a.archived_at, a.trashed_at \
             FROM blog_articles a \
             WHERE a.article_id = ANY($1) \
             ORDER BY (SELECT max(v.written_at) FROM blog_versions v \
                       WHERE v.article_id = a.article_id) DESC, a.article_id",
        )
        .bind(ids)
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        let topics: Vec<ArticleTopicRow> = sqlx::query_as(
            "SELECT article_id, topic_slug FROM blog_article_topics \
             WHERE article_id = ANY($1) ORDER BY article_id, position",
        )
        .bind(ids)
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        let versions: Vec<VersionRow> = sqlx::query_as(
            "SELECT article_id, language, slug, title, summary, body, written_at, \
                    published_title, published_summary, published_body, \
                    first_published_at, last_published_at \
             FROM blog_versions WHERE article_id = ANY($1)",
        )
        .bind(ids)
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        rows::articles(articles, topics, versions)
    }

    async fn write_versions(
        transaction: &mut Transaction<'_, Postgres>,
        article: &Article,
    ) -> Result<(), RepositoryError> {
        sqlx::query("DELETE FROM blog_versions WHERE article_id = $1")
            .bind(article.id())
            .execute(&mut **transaction)
            .await
            .map_err(RepositoryError::storage)?;

        for version in article.versions() {
            let draft = version.draft();
            let publication = version.publication();
            sqlx::query(
                "INSERT INTO blog_versions (article_id, language, slug, title, summary, body, \
                     written_at, published_title, published_summary, published_body, \
                     first_published_at, last_published_at) \
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)",
            )
            .bind(article.id())
            .bind(version.language().code())
            .bind(version.slug().as_str())
            .bind(draft.title())
            .bind(draft.summary())
            .bind(Json(draft.body()))
            .bind(version.written())
            .bind(publication.map(|publication| publication.text().title()))
            .bind(publication.map(|publication| publication.text().summary()))
            .bind(publication.map(|publication| Json(publication.text().body())))
            .bind(publication.map(blog_domain::Publication::first))
            .bind(publication.map(blog_domain::Publication::last))
            .execute(&mut **transaction)
            .await
            .map_err(RepositoryError::storage)?;
        }

        Ok(())
    }
}

impl ArticleRepository for PgBlogRepository {
    async fn save(&self, article: &Article) -> Result<(), RepositoryError> {
        let mut transaction = self.pool.begin().await.map_err(RepositoryError::storage)?;
        sqlx::query(
            "INSERT INTO blog_articles \
                 (article_id, featured, created_at, archived_at, trashed_at, form) \
             VALUES ($1, $2, $3, $4, $5, $6) \
             ON CONFLICT (article_id) DO UPDATE SET featured = EXCLUDED.featured, \
                 archived_at = EXCLUDED.archived_at, trashed_at = EXCLUDED.trashed_at",
        )
        .bind(article.id())
        .bind(article.is_featured())
        .bind(article.created())
        .bind(article.shelf().archived())
        .bind(article.shelf().trashed())
        .bind(article.form().code())
        .execute(&mut *transaction)
        .await
        .map_err(RepositoryError::storage)?;
        sqlx::query("DELETE FROM blog_article_topics WHERE article_id = $1")
            .bind(article.id())
            .execute(&mut *transaction)
            .await
            .map_err(RepositoryError::storage)?;

        for (position, topic) in (0_i16..).zip(article.topics()) {
            sqlx::query(
                "INSERT INTO blog_article_topics (article_id, topic_slug, position) \
                 VALUES ($1, $2, $3)",
            )
            .bind(article.id())
            .bind(topic.as_str())
            .bind(position)
            .execute(&mut *transaction)
            .await
            .map_err(RepositoryError::storage)?;
        }

        Self::write_versions(&mut transaction, article).await?;
        transaction.commit().await.map_err(RepositoryError::storage)
    }

    async fn find(&self, id: Uuid) -> Result<Option<Article>, RepositoryError> {
        Ok(self.load(&[id]).await?.into_iter().next())
    }

    async fn find_by_slug(
        &self,
        language: Language,
        slug: &Slug,
    ) -> Result<Option<Article>, RepositoryError> {
        let id: Option<Uuid> = sqlx::query_scalar(
            "SELECT article_id FROM blog_versions WHERE language = $1 AND slug = $2",
        )
        .bind(language.code())
        .bind(slug.as_str())
        .fetch_optional(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;

        match id {
            Some(id) => self.find(id).await,
            None => Ok(None),
        }
    }

    async fn all(&self) -> Result<Vec<Article>, RepositoryError> {
        let ids: Vec<Uuid> = sqlx::query_scalar("SELECT article_id FROM blog_articles")
            .fetch_all(&self.pool)
            .await
            .map_err(RepositoryError::storage)?;
        self.load(&ids).await
    }

    async fn delete(&self, id: Uuid) -> Result<(), RepositoryError> {
        sqlx::query("DELETE FROM blog_articles WHERE article_id = $1")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(RepositoryError::storage)?;
        Ok(())
    }
}

impl TopicRepository for PgBlogRepository {
    async fn save_topic(&self, topic: &Topic) -> Result<(), RepositoryError> {
        let mut transaction = self.pool.begin().await.map_err(RepositoryError::storage)?;
        // A new topic goes last; a known one keeps its place.
        sqlx::query(
            "INSERT INTO blog_topics (slug, position) \
             VALUES ($1, (SELECT coalesce(max(position) + 1, 0) FROM blog_topics)) \
             ON CONFLICT (slug) DO NOTHING",
        )
        .bind(topic.slug().as_str())
        .execute(&mut *transaction)
        .await
        .map_err(RepositoryError::storage)?;

        for (language, name) in topic.names() {
            sqlx::query(
                "INSERT INTO blog_topic_names (topic_slug, language, name) VALUES ($1, $2, $3) \
                 ON CONFLICT (topic_slug, language) DO UPDATE SET name = EXCLUDED.name",
            )
            .bind(topic.slug().as_str())
            .bind(language.code())
            .bind(name)
            .execute(&mut *transaction)
            .await
            .map_err(RepositoryError::storage)?;
        }

        transaction.commit().await.map_err(RepositoryError::storage)
    }

    async fn topics(&self) -> Result<Vec<Topic>, RepositoryError> {
        let slugs: Vec<String> =
            sqlx::query_scalar("SELECT slug FROM blog_topics ORDER BY position, slug")
                .fetch_all(&self.pool)
                .await
                .map_err(RepositoryError::storage)?;
        let names: Vec<TopicNameRow> =
            sqlx::query_as("SELECT topic_slug, language, name FROM blog_topic_names")
                .fetch_all(&self.pool)
                .await
                .map_err(RepositoryError::storage)?;
        rows::topics(slugs, names)
    }

    async fn delete_topic(&self, slug: &Slug) -> Result<(), RepositoryError> {
        // Its names and the articles' filings go with it (ON DELETE CASCADE).
        sqlx::query("DELETE FROM blog_topics WHERE slug = $1")
            .bind(slug.as_str())
            .execute(&self.pool)
            .await
            .map_err(RepositoryError::storage)?;
        Ok(())
    }
}
