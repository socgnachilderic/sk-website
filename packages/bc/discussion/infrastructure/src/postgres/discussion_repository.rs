use chrono::{DateTime, Utc};
use discussion_domain::{
    Author, Comment, CommentId, CommentRecord, CommentText, Commenter, DiscussionRepository,
    Reason, Report, State, Target, TargetKind,
};
use sk_kernel::RepositoryError;
use sqlx::PgPool;
use uuid::Uuid;

fn target(kind: &str, id: Uuid) -> Result<Target, RepositoryError> {
    TargetKind::ALL
        .into_iter()
        .find(|known| known.code() == kind)
        .map(|kind| Target { kind, id })
        .ok_or_else(|| RepositoryError::CorruptedRecord(format!("a comment about a {kind}")))
}

#[derive(Debug, sqlx::FromRow)]
struct CommentRow {
    comment_id: Uuid,
    target_kind: String,
    target_id: Uuid,
    answers: Option<Uuid>,
    author_id: Option<Uuid>,
    author_name: Option<String>,
    by_owner: bool,
    text: Option<String>,
    language: String,
    written_at: DateTime<Utc>,
    edited_at: Option<DateTime<Utc>>,
    state: String,
}

impl TryFrom<CommentRow> for Comment {
    type Error = RepositoryError;

    fn try_from(row: CommentRow) -> Result<Self, RepositoryError> {
        Ok(Self::restore(CommentRecord {
            id: CommentId::from_uuid(row.comment_id),
            target: target(&row.target_kind, row.target_id)?,
            answers: row.answers.map(CommentId::from_uuid),
            author: row
                .author_id
                .zip(row.author_name)
                .map(|(account, name)| Author {
                    account,
                    name,
                    is_owner: row.by_owner,
                }),
            text: row.text.map(CommentText::restore),
            language: row.language.parse().map_err(|_| {
                RepositoryError::CorruptedRecord(format!("language {}", row.language))
            })?,
            written_at: row.written_at,
            edited_at: row.edited_at,
            state: State::ALL
                .into_iter()
                .find(|state| state.code() == row.state)
                .ok_or_else(|| {
                    RepositoryError::CorruptedRecord(format!("comment in state {}", row.state))
                })?,
        }))
    }
}

/// Every query reads the same columns: only what follows `FROM` changes.
macro_rules! select_comments {
    ($rest:literal) => {
        concat!(
            "SELECT comment_id, target_kind, target_id, answers, author_id, author_name, \
                    by_owner, text, language, written_at, edited_at, state \
             FROM comments ",
            $rest
        )
    };
}

/// [`DiscussionRepository`] backed by the `comments`, `commenters` and
/// `comment_reports` tables.
#[derive(Debug, Clone)]
pub struct PgDiscussionRepository {
    pool: PgPool,
}

impl PgDiscussionRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl DiscussionRepository for PgDiscussionRepository {
    async fn save(&self, comment: &Comment) -> Result<(), RepositoryError> {
        let author = comment.author();
        sqlx::query(
            "INSERT INTO comments (comment_id, target_kind, target_id, answers, author_id, \
                 author_name, by_owner, text, language, written_at, edited_at, state) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12) \
             ON CONFLICT (comment_id) DO UPDATE SET text = EXCLUDED.text, \
                 edited_at = EXCLUDED.edited_at, state = EXCLUDED.state",
        )
        .bind(comment.id().as_uuid())
        .bind(comment.target().kind.code())
        .bind(comment.target().id)
        .bind(comment.answers().map(CommentId::as_uuid))
        .bind(author.map(|author| author.account))
        .bind(author.map(|author| author.name.as_str()))
        .bind(author.is_some_and(|author| author.is_owner))
        .bind(comment.text().map(CommentText::source))
        .bind(comment.language().code())
        .bind(comment.written_at())
        .bind(comment.edited_at())
        .bind(comment.state().code())
        .execute(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(())
    }

    async fn find(&self, id: CommentId) -> Result<Option<Comment>, RepositoryError> {
        sqlx::query_as::<_, CommentRow>(select_comments!("WHERE comment_id = $1"))
            .bind(id.as_uuid())
            .fetch_optional(&self.pool)
            .await
            .map_err(RepositoryError::storage)?
            .map(Comment::try_from)
            .transpose()
    }

    async fn about(&self, target: Target) -> Result<Vec<Comment>, RepositoryError> {
        sqlx::query_as::<_, CommentRow>(select_comments!(
            "WHERE target_kind = $1 AND target_id = $2 ORDER BY written_at, comment_id"
        ))
        .bind(target.kind.code())
        .bind(target.id)
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?
        .into_iter()
        .map(Comment::try_from)
        .collect()
    }

    async fn all(&self) -> Result<Vec<Comment>, RepositoryError> {
        sqlx::query_as::<_, CommentRow>(select_comments!(
            "WHERE state <> 'removed' ORDER BY written_at DESC, comment_id"
        ))
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?
        .into_iter()
        .map(Comment::try_from)
        .collect()
    }

    async fn written_since(
        &self,
        account: Uuid,
        since: DateTime<Utc>,
    ) -> Result<Vec<DateTime<Utc>>, RepositoryError> {
        sqlx::query_scalar(
            "SELECT written_at FROM comments WHERE author_id = $1 AND written_at >= $2",
        )
        .bind(account)
        .bind(since)
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)
    }

    async fn hide_all_by(&self, account: Uuid) -> Result<(), RepositoryError> {
        let mut transaction = self.pool.begin().await.map_err(RepositoryError::storage)?;

        for hide in [
            "UPDATE comments SET state = 'hidden' \
             WHERE author_id = $1 AND state IN ('waiting', 'published')",
            "DELETE FROM comment_reports r USING comments c \
             WHERE r.comment_id = c.comment_id AND c.author_id = $1",
        ] {
            sqlx::query(hide)
                .bind(account)
                .execute(&mut *transaction)
                .await
                .map_err(RepositoryError::storage)?;
        }

        transaction.commit().await.map_err(RepositoryError::storage)
    }

    async fn commenter(&self, account: Uuid) -> Result<Commenter, RepositoryError> {
        let known = sqlx::query_as::<_, (Option<DateTime<Utc>>, Option<DateTime<Utc>>, bool)>(
            "SELECT trusted_at, blocked_at, refuses_news FROM commenters WHERE account_id = $1",
        )
        .bind(account)
        .fetch_optional(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(match known {
            Some((trusted_at, blocked_at, refuses_news)) => Commenter {
                account,
                trusted_at,
                blocked_at,
                refuses_news,
            },
            None => Commenter::newcomer(account),
        })
    }

    async fn blocked(&self) -> Result<Vec<Uuid>, RepositoryError> {
        sqlx::query_scalar("SELECT account_id FROM commenters WHERE blocked_at IS NOT NULL")
            .fetch_all(&self.pool)
            .await
            .map_err(RepositoryError::storage)
    }

    async fn save_commenter(&self, commenter: &Commenter) -> Result<(), RepositoryError> {
        sqlx::query(
            "INSERT INTO commenters (account_id, trusted_at, blocked_at, refuses_news) \
             VALUES ($1, $2, $3, $4) \
             ON CONFLICT (account_id) DO UPDATE SET trusted_at = EXCLUDED.trusted_at, \
                 blocked_at = EXCLUDED.blocked_at, refuses_news = EXCLUDED.refuses_news",
        )
        .bind(commenter.account)
        .bind(commenter.trusted_at)
        .bind(commenter.blocked_at)
        .bind(commenter.refuses_news)
        .execute(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(())
    }

    async fn report(&self, report: &Report) -> Result<bool, RepositoryError> {
        sqlx::query_scalar(
            "WITH kept AS ( \
                 INSERT INTO comment_reports (comment_id, reporter_id, reason, reported_at) \
                 VALUES ($1, $2, $3, $4) \
                 ON CONFLICT (comment_id, reporter_id) DO NOTHING) \
             SELECT NOT EXISTS (SELECT 1 FROM comment_reports WHERE comment_id = $1)",
        )
        .bind(report.comment.as_uuid())
        .bind(report.by)
        .bind(report.reason.as_str())
        .bind(report.at)
        .fetch_one(&self.pool)
        .await
        .map_err(RepositoryError::storage)
    }

    async fn reports(&self) -> Result<Vec<Report>, RepositoryError> {
        sqlx::query_as::<_, (Uuid, Option<Uuid>, String, DateTime<Utc>)>(
            "SELECT comment_id, reporter_id, reason, reported_at FROM comment_reports \
             ORDER BY reported_at, report_id",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?
        .into_iter()
        .map(|(comment, by, reason, at)| {
            Ok(Report {
                comment: CommentId::from_uuid(comment),
                by,
                reason: Reason::new(&reason)
                    .map_err(|error| RepositoryError::CorruptedRecord(error.to_string()))?,
                at,
            })
        })
        .collect()
    }

    async fn settle(&self, id: CommentId) -> Result<(), RepositoryError> {
        sqlx::query("DELETE FROM comment_reports WHERE comment_id = $1")
            .bind(id.as_uuid())
            .execute(&self.pool)
            .await
            .map_err(RepositoryError::storage)?;
        Ok(())
    }

    async fn targets(&self) -> Result<Vec<Target>, RepositoryError> {
        sqlx::query_as::<_, (String, Uuid)>("SELECT DISTINCT target_kind, target_id FROM comments")
            .fetch_all(&self.pool)
            .await
            .map_err(RepositoryError::storage)?
            .into_iter()
            .map(|(kind, id)| target(&kind, id))
            .collect()
    }

    async fn erase_about(&self, target: Target) -> Result<(), RepositoryError> {
        sqlx::query("DELETE FROM comments WHERE target_kind = $1 AND target_id = $2")
            .bind(target.kind.code())
            .bind(target.id)
            .execute(&self.pool)
            .await
            .map_err(RepositoryError::storage)?;
        Ok(())
    }

    async fn erase_empty(&self, before: DateTime<Utc>) -> Result<(), RepositoryError> {
        sqlx::query(
            "DELETE FROM comments c WHERE state = 'removed' AND written_at < $1 \
             AND NOT EXISTS (SELECT 1 FROM comments a WHERE a.answers = c.comment_id)",
        )
        .bind(before)
        .execute(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(())
    }
}
