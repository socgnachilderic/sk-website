use portfolio_domain::{CaseStudy, PortfolioRepository, Slug, Technology};
use sk_kernel::RepositoryError;
use sqlx::PgPool;
use sqlx::types::Json;
use uuid::Uuid;

use super::rows::{
    CaseStudyRow, DiagramRow, FigureJson, Parts, TechnologyRow, TranslationRow, UsedRow, first_day,
};

/// Builds a static `SELECT` of case studies, completed by the given clause.
macro_rules! select_case_studies {
    ($clause:literal) => {
        concat!(
            "SELECT case_study_id, slug, kind, started, ended, team_size, visibility, visual, ",
            "client_project ",
            "FROM case_studies ",
            $clause,
        )
    };
}

/// A case study uses a technology that is not saved.
#[derive(Debug, thiserror::Error)]
#[error("no technology has the slug `{0}`")]
struct MissingTechnology(String);

/// [`PortfolioRepository`] backed by the `technologies`, `case_studies` and
/// `case_study_*` tables.
#[derive(Debug, Clone)]
pub struct PgPortfolioRepository {
    pool: PgPool,
}

impl PgPortfolioRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// The parts of the case studies with these identifiers.
    async fn parts(&self, ids: &[Uuid]) -> Result<Parts, RepositoryError> {
        let translations = sqlx::query_as::<_, TranslationRow>(
            "SELECT case_study_id, language, title, tagline, role, visual_alt, figures, body, rewritten \
             FROM case_study_translations WHERE case_study_id = ANY($1)",
        )
        .bind(ids)
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        let technologies = sqlx::query_as::<_, UsedRow>(
            "SELECT u.case_study_id, t.slug, u.main FROM case_study_technologies u \
             JOIN technologies t USING (technology_id) \
             WHERE u.case_study_id = ANY($1) ORDER BY u.case_study_id, u.position",
        )
        .bind(ids)
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        let diagrams = sqlx::query_as::<_, DiagramRow>(
            "SELECT case_study_id, name, svg FROM case_study_diagrams \
             WHERE case_study_id = ANY($1) ORDER BY case_study_id, name",
        )
        .bind(ids)
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(Parts::new(translations, technologies, diagrams))
    }

    async fn rebuild(&self, rows: Vec<CaseStudyRow>) -> Result<Vec<CaseStudy>, RepositoryError> {
        let ids: Vec<Uuid> = rows.iter().map(|row| row.case_study_id).collect();
        let mut parts = self.parts(&ids).await?;
        rows.iter().map(|row| parts.case_study(row)).collect()
    }
}

impl PortfolioRepository for PgPortfolioRepository {
    async fn save_technology(&self, technology: &Technology) -> Result<(), RepositoryError> {
        sqlx::query(
            "INSERT INTO technologies (slug, name) VALUES ($1, $2) \
             ON CONFLICT (slug) DO UPDATE SET name = EXCLUDED.name, updated_at = now()",
        )
        .bind(technology.slug().as_str())
        .bind(technology.name())
        .execute(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(())
    }

    async fn technologies(&self) -> Result<Vec<Technology>, RepositoryError> {
        sqlx::query_as::<_, TechnologyRow>(
            "SELECT slug, name FROM technologies ORDER BY lower(name)",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?
        .into_iter()
        .map(Technology::try_from)
        .collect()
    }

    /// An import knows nothing of the client's project: it never unties one.
    async fn save_case_study(&self, case_study: &CaseStudy) -> Result<(), RepositoryError> {
        let mut transaction = self.pool.begin().await.map_err(RepositoryError::storage)?;
        let period = case_study.period();
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO case_studies (slug, kind, started, ended, team_size, visibility, visual, \
                 client_project) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8) \
             ON CONFLICT (slug) DO UPDATE SET kind = EXCLUDED.kind, \
                 started = EXCLUDED.started, ended = EXCLUDED.ended, \
                 team_size = EXCLUDED.team_size, visibility = EXCLUDED.visibility, \
                 visual = EXCLUDED.visual, \
                 client_project = COALESCE(EXCLUDED.client_project, case_studies.client_project), \
                 updated_at = now() \
             RETURNING case_study_id",
        )
        .bind(case_study.slug().as_str())
        .bind(case_study.kind().code())
        .bind(first_day(period.start()))
        .bind(period.end().map(first_day))
        .bind(i16::try_from(case_study.team_size()).unwrap_or(i16::MAX))
        .bind(case_study.visibility().code())
        .bind(case_study.visual().as_str())
        .bind(case_study.client_project())
        .fetch_one(&mut *transaction)
        .await
        .map_err(RepositoryError::storage)?;

        for table in [
            "DELETE FROM case_study_translations WHERE case_study_id = $1",
            "DELETE FROM case_study_technologies WHERE case_study_id = $1",
            "DELETE FROM case_study_diagrams WHERE case_study_id = $1",
        ] {
            sqlx::query(table)
                .bind(id)
                .execute(&mut *transaction)
                .await
                .map_err(RepositoryError::storage)?;
        }

        for (language, text) in case_study.translations() {
            let figures: Vec<FigureJson> = text.figures().iter().map(FigureJson::from).collect();
            sqlx::query(
                "INSERT INTO case_study_translations \
                 (case_study_id, language, title, tagline, role, visual_alt, figures, body, rewritten) \
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
            )
            .bind(id)
            .bind(language.code())
            .bind(text.title())
            .bind(text.tagline())
            .bind(text.role())
            .bind(text.visual_alt())
            .bind(Json(figures))
            .bind(Json(text.body()))
            .bind(text.rewritten())
            .execute(&mut *transaction)
            .await
            .map_err(RepositoryError::storage)?;
        }

        for (position, used) in case_study.technologies().iter().enumerate() {
            let inserted = sqlx::query(
                "INSERT INTO case_study_technologies (case_study_id, technology_id, main, position) \
                 SELECT $1, technology_id, $3, $4 FROM technologies WHERE slug = $2",
            )
            .bind(id)
            .bind(used.technology.as_str())
            .bind(used.main)
            .bind(i16::try_from(position).unwrap_or(i16::MAX))
            .execute(&mut *transaction)
            .await
            .map_err(RepositoryError::storage)?;

            if inserted.rows_affected() == 0 {
                return Err(RepositoryError::storage(MissingTechnology(
                    used.technology.to_string(),
                )));
            }
        }

        for diagram in case_study.diagrams() {
            sqlx::query(
                "INSERT INTO case_study_diagrams (case_study_id, name, svg) VALUES ($1, $2, $3)",
            )
            .bind(id)
            .bind(diagram.name().as_str())
            .bind(diagram.svg().as_str())
            .execute(&mut *transaction)
            .await
            .map_err(RepositoryError::storage)?;
        }

        transaction.commit().await.map_err(RepositoryError::storage)
    }

    async fn find_case_study(&self, slug: &Slug) -> Result<Option<CaseStudy>, RepositoryError> {
        let rows = sqlx::query_as::<_, CaseStudyRow>(select_case_studies!("WHERE slug = $1"))
            .bind(slug.as_str())
            .fetch_all(&self.pool)
            .await
            .map_err(RepositoryError::storage)?;
        Ok(self.rebuild(rows).await?.into_iter().next())
    }

    async fn case_studies(&self) -> Result<Vec<CaseStudy>, RepositoryError> {
        let rows =
            sqlx::query_as::<_, CaseStudyRow>(select_case_studies!("ORDER BY started DESC, slug"))
                .fetch_all(&self.pool)
                .await
                .map_err(RepositoryError::storage)?;
        self.rebuild(rows).await
    }
}
