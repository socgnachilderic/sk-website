use std::collections::{BTreeMap, HashMap};

use chrono::{Datelike, NaiveDate};
use site_domain::{NotablePost, NotablePostRepository, PostText, ValidationError};
use sk_kernel::{InvalidValue, Language, RepositoryError, YearMonth};
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, sqlx::FromRow)]
struct PostRow {
    notable_post_id: Uuid,
    slug: String,
    network: String,
    url: String,
    published: NaiveDate,
}

#[derive(Debug, sqlx::FromRow)]
struct PostTextRow {
    notable_post_id: Uuid,
    language: String,
    title: String,
    excerpt: String,
}

fn corrupted(slug: &str) -> impl Fn(ValidationError) -> RepositoryError + '_ {
    move |error| RepositoryError::CorruptedRecord(format!("post {slug}: {error}"))
}

/// The first day of `month`, as stored.
fn first_day(month: YearMonth) -> NaiveDate {
    NaiveDate::from_ymd_opt(i32::from(month.year()), u32::from(month.month()), 1)
        .expect("a valid month has a first day")
}

fn month_of(date: NaiveDate) -> Result<YearMonth, InvalidValue> {
    let wrong = || InvalidValue::Month {
        value: date.to_string(),
    };
    YearMonth::new(
        u16::try_from(date.year()).map_err(|_| wrong())?,
        u8::try_from(date.month()).map_err(|_| wrong())?,
    )
}

/// [`NotablePostRepository`] backed by the `notable_posts` and
/// `notable_post_texts` tables.
#[derive(Debug, Clone)]
pub struct PgNotablePostRepository {
    pool: PgPool,
}

impl PgNotablePostRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl NotablePostRepository for PgNotablePostRepository {
    async fn replace_posts(&self, posts: &[NotablePost]) -> Result<(), RepositoryError> {
        let mut transaction = self.pool.begin().await.map_err(RepositoryError::storage)?;
        sqlx::query("DELETE FROM notable_posts")
            .execute(&mut *transaction)
            .await
            .map_err(RepositoryError::storage)?;

        for (position, post) in (0_i16..).zip(posts) {
            let id: Uuid = sqlx::query_scalar(
                "INSERT INTO notable_posts (slug, network, url, published, position) \
                 VALUES ($1, $2, $3, $4, $5) RETURNING notable_post_id",
            )
            .bind(post.slug().as_str())
            .bind(post.network().code())
            .bind(post.url())
            .bind(first_day(post.published()))
            .bind(position)
            .fetch_one(&mut *transaction)
            .await
            .map_err(RepositoryError::storage)?;

            for (language, text) in post.texts() {
                sqlx::query(
                    "INSERT INTO notable_post_texts (notable_post_id, language, title, excerpt) \
                     VALUES ($1, $2, $3, $4)",
                )
                .bind(id)
                .bind(language.code())
                .bind(text.title())
                .bind(text.excerpt())
                .execute(&mut *transaction)
                .await
                .map_err(RepositoryError::storage)?;
            }
        }

        transaction.commit().await.map_err(RepositoryError::storage)
    }

    async fn posts(&self) -> Result<Vec<NotablePost>, RepositoryError> {
        let rows = sqlx::query_as::<_, PostRow>(
            "SELECT notable_post_id, slug, network, url, published FROM notable_posts \
             ORDER BY position, slug",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        let mut texts: HashMap<Uuid, Vec<PostTextRow>> = HashMap::new();

        for row in sqlx::query_as::<_, PostTextRow>(
            "SELECT notable_post_id, language, title, excerpt FROM notable_post_texts",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?
        {
            texts.entry(row.notable_post_id).or_default().push(row);
        }

        rows.into_iter()
            .map(|row| {
                let wrong = corrupted(&row.slug);
                let invalid = |error: InvalidValue| wrong(error.into());
                let post_texts = texts
                    .remove(&row.notable_post_id)
                    .unwrap_or_default()
                    .into_iter()
                    .map(|text| {
                        let language: Language = text.language.parse().map_err(|_| {
                            RepositoryError::CorruptedRecord(format!(
                                "post {}: language {}",
                                row.slug, text.language
                            ))
                        })?;
                        Ok((
                            language,
                            PostText::new(&text.title, &text.excerpt).map_err(&wrong)?,
                        ))
                    })
                    .collect::<Result<BTreeMap<_, _>, RepositoryError>>()?;
                NotablePost::new(
                    row.slug.parse().map_err(invalid)?,
                    row.network.parse().map_err(&wrong)?,
                    &row.url,
                    month_of(row.published).map_err(invalid)?,
                    post_texts,
                )
                .map_err(&wrong)
            })
            .collect()
    }
}
