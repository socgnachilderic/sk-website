use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use resume_domain::{
    Presentation, PresentationId, PresentationRepository, Selection, Subject, Telling,
};
use sk_kernel::{Language, RepositoryError, Shelf, Slug};
use sqlx::PgPool;
use uuid::Uuid;

/// [`PresentationRepository`] backed by the `presentations` and
/// `presentation_selections` tables.
#[derive(Debug, Clone)]
pub struct PgPresentationRepository {
    pool: PgPool,
}

impl PgPresentationRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    async fn load(&self, rows: Vec<PresentationRow>) -> Result<Vec<Presentation>, RepositoryError> {
        let ids: Vec<Uuid> = rows.iter().map(|row| row.presentation_id).collect();
        let mut selections: BTreeMap<Uuid, Vec<SelectionRow>> = BTreeMap::new();

        for row in sqlx::query_as::<_, SelectionRow>(
            "SELECT presentation_id, subject, slug, angle, own_text \
             FROM presentation_selections WHERE presentation_id = ANY($1) \
             ORDER BY presentation_id, position",
        )
        .bind(&ids)
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?
        {
            selections.entry(row.presentation_id).or_default().push(row);
        }

        rows.into_iter()
            .map(|row| {
                let chosen = selections.remove(&row.presentation_id).unwrap_or_default();
                row.into_presentation(chosen)
            })
            .collect()
    }
}

#[derive(Debug, sqlx::FromRow)]
struct PresentationRow {
    presentation_id: Uuid,
    language: String,
    title: String,
    hook: Option<String>,
    archived_at: Option<DateTime<Utc>>,
    trashed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, sqlx::FromRow)]
struct SelectionRow {
    presentation_id: Uuid,
    subject: String,
    slug: String,
    angle: Option<String>,
    own_text: Option<String>,
}

impl PresentationRow {
    fn into_presentation(self, chosen: Vec<SelectionRow>) -> Result<Presentation, RepositoryError> {
        let id = self.presentation_id;
        let corrupted = |error: &dyn std::fmt::Display| {
            RepositoryError::CorruptedRecord(format!("presentation {id}: {error}"))
        };
        let selections = chosen
            .into_iter()
            .map(|row| {
                let slug = row
                    .slug
                    .parse::<Slug>()
                    .map_err(|error| corrupted(&error))?;
                let subject =
                    Subject::new(&row.subject, slug).map_err(|error| corrupted(&error))?;

                let telling = match (row.angle, row.own_text) {
                    (Some(angle), _) => {
                        Telling::Angle(angle.parse().map_err(|error| corrupted(&error))?)
                    }
                    (None, Some(text)) => Telling::OwnText(text),
                    (None, None) => Telling::AsCatalogued,
                };

                Selection::new(subject, telling).map_err(|error| corrupted(&error))
            })
            .collect::<Result<_, _>>()?;
        let language = self
            .language
            .parse::<Language>()
            .map_err(|error| corrupted(&error))?;
        Presentation::new(
            PresentationId::from_uuid(id),
            language,
            &self.title,
            self.hook.as_deref(),
            selections,
        )
        .map(|presentation| presentation.shelved(Shelf::restore(self.archived_at, self.trashed_at)))
        .map_err(|error| corrupted(&error))
    }
}

fn position(value: usize) -> i16 {
    i16::try_from(value).unwrap_or(i16::MAX)
}

impl PresentationRepository for PgPresentationRepository {
    async fn all(&self) -> Result<Vec<Presentation>, RepositoryError> {
        let rows = sqlx::query_as::<_, PresentationRow>(
            "SELECT presentation_id, language, title, hook, archived_at, trashed_at FROM presentations \
             ORDER BY updated_at DESC, presentation_id",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        self.load(rows).await
    }

    async fn find(&self, id: PresentationId) -> Result<Option<Presentation>, RepositoryError> {
        let rows = sqlx::query_as::<_, PresentationRow>(
            "SELECT presentation_id, language, title, hook, archived_at, trashed_at FROM presentations \
             WHERE presentation_id = $1",
        )
        .bind(id.as_uuid())
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(self.load(rows).await?.pop())
    }

    async fn save(&self, presentation: &Presentation) -> Result<(), RepositoryError> {
        let id = presentation.id().as_uuid();
        let mut transaction = self.pool.begin().await.map_err(RepositoryError::storage)?;
        sqlx::query(
            "INSERT INTO presentations \
                 (presentation_id, language, title, hook, archived_at, trashed_at) \
             VALUES ($1, $2, $3, $4, $5, $6) \
             ON CONFLICT (presentation_id) DO UPDATE \
             SET language = $2, title = $3, hook = $4, archived_at = $5, trashed_at = $6, \
                 updated_at = now()",
        )
        .bind(id)
        .bind(presentation.language().code())
        .bind(presentation.title())
        .bind(presentation.hook())
        .bind(presentation.shelf().archived())
        .bind(presentation.shelf().trashed())
        .execute(&mut *transaction)
        .await
        .map_err(RepositoryError::storage)?;
        sqlx::query("DELETE FROM presentation_selections WHERE presentation_id = $1")
            .bind(id)
            .execute(&mut *transaction)
            .await
            .map_err(RepositoryError::storage)?;

        for (index, selection) in presentation.selections().iter().enumerate() {
            let (angle, own_text) = match selection.telling() {
                Telling::AsCatalogued => (None, None),
                Telling::Angle(angle) => (Some(angle.as_str()), None),
                Telling::OwnText(text) => (None, Some(text.as_str())),
            };

            sqlx::query(
                "INSERT INTO presentation_selections \
                 (presentation_id, position, subject, slug, angle, own_text) \
                 VALUES ($1, $2, $3, $4, $5, $6)",
            )
            .bind(id)
            .bind(position(index))
            .bind(selection.subject().kind())
            .bind(selection.subject().slug().as_str())
            .bind(angle)
            .bind(own_text)
            .execute(&mut *transaction)
            .await
            .map_err(RepositoryError::storage)?;
        }

        transaction.commit().await.map_err(RepositoryError::storage)
    }

    async fn delete(&self, id: PresentationId) -> Result<(), RepositoryError> {
        sqlx::query("DELETE FROM presentations WHERE presentation_id = $1")
            .bind(id.as_uuid())
            .execute(&self.pool)
            .await
            .map_err(RepositoryError::storage)?;
        Ok(())
    }
}
