use client_domain::Author;
use sk_kernel::{Person, PersonalRecords, Records, RepositoryError};
use sqlx::PgPool;
use sqlx::types::Json;

use super::signature;

/// The clients' share of what the site keeps about a person: what they
/// asked, the organisations they speak for, and what they wrote, decided and
/// handed over on the projects.
#[derive(Debug, Clone)]
pub struct PgClientRecords {
    pool: PgPool,
}

impl PgClientRecords {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl PersonalRecords for PgClientRecords {
    async fn gather(&self, person: &Person) -> Result<Records, RepositoryError> {
        let Json(records): Json<Records> = sqlx::query_scalar(
            r"SELECT jsonb_build_object(
                'contact_requests', (SELECT coalesce(jsonb_agg(jsonb_build_object('received_at', received_at, 'first_name', first_name,
                        'last_name', last_name, 'company', company, 'need', need, 'state', state) ORDER BY received_at), '[]')
                    FROM contact_requests WHERE lower(email) = lower($2)),
                'organisations', (SELECT coalesce(jsonb_agg(jsonb_build_object('name', name, 'invited_at', invited_at) ORDER BY invited_at), '[]')
                    FROM organisation_members JOIN organisations USING (organisation_id)
                    WHERE account_id = $1),
                'project_messages', (SELECT coalesce(jsonb_agg(jsonb_build_object('project', name, 'sent_at', sent_at, 'text', text) ORDER BY sent_at), '[]')
                    FROM client_messages JOIN client_projects USING (project_id)
                    WHERE client_id = $1),
                'project_decisions', (SELECT coalesce(jsonb_agg(jsonb_build_object('project', name, 'at', occurred_at, 'decision', kind,
                        'note', note) ORDER BY occurred_at), '[]')
                    FROM client_project_events JOIN client_projects USING (project_id)
                    WHERE client_id = $1),
                'project_documents', (SELECT coalesce(jsonb_agg(jsonb_build_object('project', p.name, 'document', d.name, 'version', number,
                        'deposited_at', deposited_at, 'format', format, 'bytes', size) ORDER BY deposited_at), '[]')
                    FROM client_document_versions JOIN client_documents d USING (document_id)
                    JOIN client_projects p USING (project_id) WHERE client_id = $1),
                'feedback', (SELECT coalesce(jsonb_agg(jsonb_build_object('project', name, 'written_at', written_at, 'text', text,
                        'agreed_at', agreed_at, 'shown_organisation', shown_organisation, 'published_at', published_at) ORDER BY written_at), '[]')
                    FROM client_feedback JOIN client_projects USING (project_id)
                    WHERE author_id = $1),
                'case_study_answers', (SELECT coalesce(jsonb_agg(jsonb_build_object('project', name, 'answered_at', answered_at,
                        'agreed', agreed, 'kept_private', kept_private) ORDER BY answered_at), '[]')
                    FROM client_story_agreements JOIN client_projects USING (project_id)
                    WHERE client_id = $1),
                'projects_followed', (SELECT coalesce(jsonb_agg(jsonb_build_object('project', name, 'read_until', read_until,
                        'emailed_until', told_until) ORDER BY name), '[]')
                    FROM client_project_followers JOIN client_projects USING (project_id)
                    WHERE account_id = $1),
                'emails_refused', (SELECT coalesce(jsonb_agg(topic ORDER BY topic), '[]')
                    FROM client_news_refused WHERE account_id = $1))",
        )
        .bind(person.account)
        .bind(&person.email)
        .fetch_one(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        Ok(records)
    }

    async fn rename(&self, person: &Person) -> Result<(), RepositoryError> {
        sqlx::query(
            "UPDATE organisation_members SET first_name = $2, last_name = $3 WHERE account_id = $1",
        )
        .bind(person.account)
        .bind(&person.first_name)
        .bind(&person.last_name)
        .execute(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        sqlx::query("UPDATE client_feedback SET author_name = $2 WHERE author_id = $1")
            .bind(person.account)
            .bind(format!("{} {}", person.first_name, person.last_name))
            .execute(&self.pool)
            .await
            .map_err(RepositoryError::storage)?;
        Ok(())
    }

    /// What they wrote and decided belongs to the project: it stays, signed
    /// by nobody ([`Author::erased`]). What they think of the collaboration
    /// is theirs, and leaves with them.
    async fn erase(&self, person: &Person) -> Result<(), RepositoryError> {
        let erased = Author::erased();
        let (nobody, nameless) = signature(&erased);
        let mut transaction = self.pool.begin().await.map_err(RepositoryError::storage)?;

        for unsign in [
            "UPDATE client_messages SET client_id = $2, client_name = $3 WHERE client_id = $1",
            "UPDATE client_project_events SET client_id = $2, client_name = $3 WHERE client_id = $1",
            "UPDATE client_story_agreements SET client_id = $2, client_name = $3 WHERE client_id = $1",
            "UPDATE client_document_versions SET client_id = $2, client_name = $3 WHERE client_id = $1",
        ] {
            sqlx::query(unsign)
                .bind(person.account)
                .bind(nobody)
                .bind(nameless)
                .execute(&mut *transaction)
                .await
                .map_err(RepositoryError::storage)?;
        }

        sqlx::query("DELETE FROM client_feedback WHERE author_id = $1")
            .bind(person.account)
            .execute(&mut *transaction)
            .await
            .map_err(RepositoryError::storage)?;
        sqlx::query("DELETE FROM organisation_members WHERE account_id = $1")
            .bind(person.account)
            .execute(&mut *transaction)
            .await
            .map_err(RepositoryError::storage)?;
        sqlx::query("DELETE FROM contact_requests WHERE lower(email) = lower($1)")
            .bind(&person.email)
            .execute(&mut *transaction)
            .await
            .map_err(RepositoryError::storage)?;
        transaction.commit().await.map_err(RepositoryError::storage)
    }
}
