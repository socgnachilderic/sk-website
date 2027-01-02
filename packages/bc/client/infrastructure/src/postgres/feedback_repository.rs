use chrono::{DateTime, Utc};
use client_domain::{
    Agreement, Feedback, FeedbackAuthor, FeedbackId, FeedbackRecord, FeedbackRepository,
    KeptPrivate, ProjectId, StoryAgreement, StoryAnswer, StoryDecision,
};
use sk_kernel::RepositoryError;
use sqlx::PgPool;
use uuid::Uuid;

use super::{corrupted, signature, signed};

#[derive(Debug, sqlx::FromRow)]
struct FeedbackRow {
    feedback_id: Uuid,
    project_id: Uuid,
    author_id: Uuid,
    author_name: String,
    text: String,
    language: String,
    written_at: DateTime<Utc>,
    agreed_at: Option<DateTime<Utc>>,
    shown_organisation: Option<String>,
    published_at: Option<DateTime<Utc>>,
}

impl TryFrom<FeedbackRow> for Feedback {
    type Error = RepositoryError;

    fn try_from(row: FeedbackRow) -> Result<Self, RepositoryError> {
        let language = row.language.parse().map_err(|_| {
            RepositoryError::CorruptedRecord(format!("feedback language {}", row.language))
        })?;
        Self::restore(FeedbackRecord {
            id: FeedbackId::from_uuid(row.feedback_id),
            project: ProjectId::from_uuid(row.project_id),
            by: FeedbackAuthor {
                account: row.author_id,
                name: row.author_name,
            },
            text: row.text,
            language,
            written_at: row.written_at,
            agreement: row.agreed_at.map(|at| Agreement {
                at,
                organisation: row.shown_organisation,
            }),
            published_at: row.published_at,
        })
        .map_err(|error| corrupted(&error))
    }
}

#[derive(Debug, sqlx::FromRow)]
struct StoryRow {
    asked_at: DateTime<Utc>,
    agreed: Option<bool>,
    answered_at: Option<DateTime<Utc>>,
    client_id: Option<Uuid>,
    client_name: Option<String>,
    kept_private: Vec<String>,
}

impl StoryRow {
    fn story(self, project: ProjectId) -> Result<StoryAgreement, RepositoryError> {
        let answer = match (self.agreed, self.answered_at) {
            (Some(agreed), Some(at)) => Some(StoryAnswer {
                by: signed(self.client_id, self.client_name),
                at,
                decision: if agreed {
                    StoryDecision::Agreed(
                        KeptPrivate::new(self.kept_private).map_err(|error| corrupted(&error))?,
                    )
                } else {
                    StoryDecision::Declined
                },
            }),
            _ => None,
        };

        Ok(StoryAgreement::restore(project, self.asked_at, answer))
    }
}

macro_rules! select_feedback {
    ($clause:literal) => {
        concat!(
            "SELECT feedback_id, project_id, author_id, author_name, text, language, written_at, ",
            "agreed_at, shown_organisation, published_at FROM client_feedback ",
            $clause,
        )
    };
}

/// [`FeedbackRepository`] backed by the `client_feedback` and
/// `client_story_agreements` tables.
#[derive(Debug, Clone)]
pub struct PgFeedbackRepository {
    pool: PgPool,
}

impl PgFeedbackRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl FeedbackRepository for PgFeedbackRepository {
    async fn save(&self, feedback: &Feedback) -> Result<(), RepositoryError> {
        let agreement = feedback.agreement();
        sqlx::query(
            "INSERT INTO client_feedback (feedback_id, project_id, author_id, author_name, text, \
                 language, written_at, agreed_at, shown_organisation, published_at) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10) \
             ON CONFLICT (project_id, author_id) DO UPDATE SET author_name = EXCLUDED.author_name, \
                 text = EXCLUDED.text, language = EXCLUDED.language, \
                 written_at = EXCLUDED.written_at, agreed_at = EXCLUDED.agreed_at, \
                 shown_organisation = EXCLUDED.shown_organisation, \
                 published_at = EXCLUDED.published_at",
        )
        .bind(feedback.id().as_uuid())
        .bind(feedback.project().as_uuid())
        .bind(feedback.by().account)
        .bind(&feedback.by().name)
        .bind(feedback.text())
        .bind(feedback.language().code())
        .bind(feedback.written_at())
        .bind(agreement.map(|agreement| agreement.at))
        .bind(agreement.and_then(|agreement| agreement.organisation.as_deref()))
        .bind(feedback.published_at())
        .execute(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(())
    }

    async fn remove(&self, id: FeedbackId) -> Result<(), RepositoryError> {
        sqlx::query("DELETE FROM client_feedback WHERE feedback_id = $1")
            .bind(id.as_uuid())
            .execute(&self.pool)
            .await
            .map_err(RepositoryError::storage)?;
        Ok(())
    }

    async fn find(&self, id: FeedbackId) -> Result<Option<Feedback>, RepositoryError> {
        sqlx::query_as::<_, FeedbackRow>(select_feedback!("WHERE feedback_id = $1"))
            .bind(id.as_uuid())
            .fetch_optional(&self.pool)
            .await
            .map_err(RepositoryError::storage)?
            .map(Feedback::try_from)
            .transpose()
    }

    async fn of_project(&self, project: ProjectId) -> Result<Vec<Feedback>, RepositoryError> {
        sqlx::query_as::<_, FeedbackRow>(select_feedback!(
            "WHERE project_id = $1 ORDER BY written_at"
        ))
        .bind(project.as_uuid())
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?
        .into_iter()
        .map(Feedback::try_from)
        .collect()
    }

    async fn published(&self) -> Result<Vec<Feedback>, RepositoryError> {
        sqlx::query_as::<_, FeedbackRow>(select_feedback!(
            "WHERE published_at IS NOT NULL ORDER BY published_at DESC"
        ))
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?
        .into_iter()
        .map(Feedback::try_from)
        .collect()
    }

    async fn story(&self, project: ProjectId) -> Result<Option<StoryAgreement>, RepositoryError> {
        sqlx::query_as::<_, StoryRow>(
            "SELECT asked_at, agreed, answered_at, client_id, client_name, kept_private \
             FROM client_story_agreements WHERE project_id = $1",
        )
        .bind(project.as_uuid())
        .fetch_optional(&self.pool)
        .await
        .map_err(RepositoryError::storage)?
        .map(|row| row.story(project))
        .transpose()
    }

    async fn save_story(&self, story: &StoryAgreement) -> Result<(), RepositoryError> {
        let answer = story.answered();
        let (client, name) = answer.map_or((None, None), |answer| signature(&answer.by));
        sqlx::query(
            "INSERT INTO client_story_agreements (project_id, asked_at, agreed, answered_at, \
                 client_id, client_name, kept_private) \
             VALUES ($1, $2, $3, $4, $5, $6, $7) \
             ON CONFLICT (project_id) DO UPDATE SET asked_at = EXCLUDED.asked_at, \
                 agreed = EXCLUDED.agreed, answered_at = EXCLUDED.answered_at, \
                 client_id = EXCLUDED.client_id, client_name = EXCLUDED.client_name, \
                 kept_private = EXCLUDED.kept_private",
        )
        .bind(story.project().as_uuid())
        .bind(story.asked_at())
        .bind(answer.map(|_| story.standing().is_some()))
        .bind(answer.map(|answer| answer.at))
        .bind(client)
        .bind(name)
        .bind(story.standing().map(KeptPrivate::words).unwrap_or_default())
        .execute(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(())
    }
}
