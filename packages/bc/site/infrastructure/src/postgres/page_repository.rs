use std::collections::BTreeMap;

use site_domain::{
    CopyLine, CopySpot, PageName, PageRepository, PageText, SitePage, ValidationError,
};
use sk_document::Document;
use sk_kernel::{Language, RepositoryError};
use sqlx::PgPool;
use sqlx::types::Json;

#[derive(Debug, sqlx::FromRow)]
struct CopyRow {
    spot: String,
    language: String,
    text: String,
}

impl TryFrom<CopyRow> for CopyLine {
    type Error = RepositoryError;

    fn try_from(row: CopyRow) -> Result<Self, RepositoryError> {
        let corrupted =
            |error: ValidationError| RepositoryError::CorruptedRecord(format!("{error}"));
        Self::new(
            row.spot.parse().map_err(corrupted)?,
            language(&row.language)?,
            &row.text,
        )
        .map_err(corrupted)
    }
}

#[derive(Debug, sqlx::FromRow)]
struct PageTextRow {
    language: String,
    title: String,
    lede: Option<String>,
    body: Json<Document>,
}

fn language(code: &str) -> Result<Language, RepositoryError> {
    code.parse()
        .map_err(|_| RepositoryError::CorruptedRecord(format!("language {code}")))
}

/// [`PageRepository`] backed by the `copy_lines`, `site_pages` and
/// `site_page_texts` tables.
#[derive(Debug, Clone)]
pub struct PgPageRepository {
    pool: PgPool,
}

impl PgPageRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl PageRepository for PgPageRepository {
    async fn copy(&self) -> Result<Vec<CopyLine>, RepositoryError> {
        sqlx::query_as::<_, CopyRow>(
            "SELECT spot, language, text FROM copy_lines ORDER BY spot, language",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?
        .into_iter()
        .map(CopyLine::try_from)
        .collect()
    }

    async fn save_copy(
        &self,
        lines: &[CopyLine],
        reset: &[(CopySpot, Language)],
    ) -> Result<(), RepositoryError> {
        let mut transaction = self.pool.begin().await.map_err(RepositoryError::storage)?;

        for line in lines {
            sqlx::query(
                "INSERT INTO copy_lines (spot, language, text) VALUES ($1, $2, $3) \
                 ON CONFLICT (spot, language) DO UPDATE \
                 SET text = EXCLUDED.text, updated_at = now()",
            )
            .bind(line.spot().as_str())
            .bind(line.language().code())
            .bind(line.text())
            .execute(&mut *transaction)
            .await
            .map_err(RepositoryError::storage)?;
        }

        for (spot, language) in reset {
            sqlx::query("DELETE FROM copy_lines WHERE spot = $1 AND language = $2")
                .bind(spot.as_str())
                .bind(language.code())
                .execute(&mut *transaction)
                .await
                .map_err(RepositoryError::storage)?;
        }

        transaction.commit().await.map_err(RepositoryError::storage)
    }

    async fn page(&self, name: PageName) -> Result<SitePage, RepositoryError> {
        let published: Option<bool> =
            sqlx::query_scalar("SELECT published FROM site_pages WHERE name = $1")
                .bind(name.code())
                .fetch_optional(&self.pool)
                .await
                .map_err(RepositoryError::storage)?;

        let Some(published) = published else {
            return Ok(SitePage::blank(name));
        };

        let corrupted =
            |error: String| RepositoryError::CorruptedRecord(format!("page {name}: {error}"));
        let texts = sqlx::query_as::<_, PageTextRow>(
            "SELECT language, title, lede, body FROM site_page_texts WHERE name = $1",
        )
        .bind(name.code())
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?
        .into_iter()
        .map(|row| {
            let body = row
                .body
                .0
                .checked()
                .map_err(|error| corrupted(error.to_string()))?;
            let text = PageText::new(&row.title, row.lede.as_deref(), body)
                .map_err(|error| corrupted(error.to_string()))?;
            Ok((language(&row.language)?, text))
        })
        .collect::<Result<BTreeMap<_, _>, RepositoryError>>()?;
        SitePage::new(name, texts, published).map_err(|error| corrupted(error.to_string()))
    }

    async fn save_page(&self, page: &SitePage) -> Result<(), RepositoryError> {
        let mut transaction = self.pool.begin().await.map_err(RepositoryError::storage)?;
        sqlx::query(
            "INSERT INTO site_pages (name, published) VALUES ($1, $2) \
             ON CONFLICT (name) DO UPDATE \
             SET published = EXCLUDED.published, updated_at = now()",
        )
        .bind(page.name().code())
        .bind(page.is_published())
        .execute(&mut *transaction)
        .await
        .map_err(RepositoryError::storage)?;

        for (language, text) in page.texts() {
            sqlx::query(
                "INSERT INTO site_page_texts (name, language, title, lede, body) \
                 VALUES ($1, $2, $3, $4, $5) \
                 ON CONFLICT (name, language) DO UPDATE SET title = EXCLUDED.title, \
                     lede = EXCLUDED.lede, body = EXCLUDED.body",
            )
            .bind(page.name().code())
            .bind(language.code())
            .bind(text.title())
            .bind(text.lede())
            .bind(Json(text.body()))
            .execute(&mut *transaction)
            .await
            .map_err(RepositoryError::storage)?;
        }

        transaction.commit().await.map_err(RepositoryError::storage)
    }
}
