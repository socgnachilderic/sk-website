use site_domain::{JourneyStep, Quote, QuoteRepository, QuoteSlug};
use sk_kernel::RepositoryError;
use sqlx::PgPool;
use uuid::Uuid;

use super::quote_rows::{self, JourneyRow, TranslationRow};

/// Builds a static `SELECT` of quote translations, completed by the given
/// joins and clauses.
macro_rules! select_translations {
    ($from:literal, $clause:literal) => {
        concat!(
            "SELECT ",
            $from,
            "q.slug, q.original_language, t.language, t.text, t.author, t.work, t.date, ",
            "t.translation_note FROM ",
            $clause,
        )
    };
}

/// A journey names a slug that no quote has.
#[derive(Debug, thiserror::Error)]
#[error("no quote has the slug `{0}`")]
struct MissingQuote(String);

/// [`QuoteRepository`] backed by the `quotes`, `quote_translations` and
/// `journey_quotes` tables.
#[derive(Debug, Clone)]
pub struct PgQuoteRepository {
    pool: PgPool,
}

impl PgQuoteRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl QuoteRepository for PgQuoteRepository {
    async fn save(&self, quote: &Quote) -> Result<(), RepositoryError> {
        let mut transaction = self.pool.begin().await.map_err(RepositoryError::storage)?;

        let quote_id: Uuid = sqlx::query_scalar(
            "INSERT INTO quotes (slug, original_language) VALUES ($1, $2) \
             ON CONFLICT (slug) DO UPDATE \
             SET original_language = EXCLUDED.original_language, updated_at = now() \
             RETURNING quote_id",
        )
        .bind(quote.slug().as_str())
        .bind(quote.original_language().as_str())
        .fetch_one(&mut *transaction)
        .await
        .map_err(RepositoryError::storage)?;

        sqlx::query("DELETE FROM quote_translations WHERE quote_id = $1")
            .bind(quote_id)
            .execute(&mut *transaction)
            .await
            .map_err(RepositoryError::storage)?;

        for (language, translation) in quote.translations() {
            sqlx::query(
                "INSERT INTO quote_translations \
                 (quote_id, language, text, author, work, date, translation_note) \
                 VALUES ($1, $2, $3, $4, $5, $6, $7)",
            )
            .bind(quote_id)
            .bind(language.code())
            .bind(translation.text())
            .bind(translation.author())
            .bind(translation.work())
            .bind(translation.date())
            .bind(translation.translation_note())
            .execute(&mut *transaction)
            .await
            .map_err(RepositoryError::storage)?;
        }

        transaction.commit().await.map_err(RepositoryError::storage)
    }

    async fn find(&self, slug: &QuoteSlug) -> Result<Option<Quote>, RepositoryError> {
        let rows = sqlx::query_as::<_, TranslationRow>(select_translations!(
            "",
            "quotes q JOIN quote_translations t USING (quote_id) WHERE q.slug = $1 \
             ORDER BY t.language"
        ))
        .bind(slug.as_str())
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;

        Ok(quote_rows::quotes(rows)?.into_iter().next())
    }

    async fn all(&self) -> Result<Vec<Quote>, RepositoryError> {
        let rows = sqlx::query_as::<_, TranslationRow>(select_translations!(
            "",
            "quotes q JOIN quote_translations t USING (quote_id) ORDER BY q.slug, t.language"
        ))
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        quote_rows::quotes(rows)
    }

    async fn delete(&self, slug: &QuoteSlug) -> Result<(), RepositoryError> {
        sqlx::query("DELETE FROM quotes WHERE slug = $1")
            .bind(slug.as_str())
            .execute(&self.pool)
            .await
            .map_err(RepositoryError::storage)?;
        Ok(())
    }

    async fn set_journey(&self, steps: &[(JourneyStep, QuoteSlug)]) -> Result<(), RepositoryError> {
        let mut transaction = self.pool.begin().await.map_err(RepositoryError::storage)?;

        sqlx::query("DELETE FROM journey_quotes")
            .execute(&mut *transaction)
            .await
            .map_err(RepositoryError::storage)?;

        for (step, slug) in steps {
            let inserted = sqlx::query(
                "INSERT INTO journey_quotes (step, quote_id) \
                 SELECT $1, quote_id FROM quotes WHERE slug = $2",
            )
            .bind(step.slug())
            .bind(slug.as_str())
            .execute(&mut *transaction)
            .await
            .map_err(RepositoryError::storage)?;

            if inserted.rows_affected() == 0 {
                // Dropping the transaction rolls it back.
                return Err(RepositoryError::storage(MissingQuote(slug.to_string())));
            }
        }

        transaction.commit().await.map_err(RepositoryError::storage)
    }

    async fn journey(&self) -> Result<Vec<(JourneyStep, Quote)>, RepositoryError> {
        let rows = sqlx::query_as::<_, JourneyRow>(select_translations!(
            "j.step, ",
            "journey_quotes j JOIN quotes q USING (quote_id) \
             JOIN quote_translations t USING (quote_id) ORDER BY j.step, t.language"
        ))
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;

        quote_rows::journey(rows)
    }
}
