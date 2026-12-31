use std::collections::HashMap;

use chrono::{DateTime, Utc};
use client_domain::{
    Document, DocumentId, DocumentRepository, FileFormat, ProjectId, Saved, Version,
};
use sk_kernel::RepositoryError;
use sqlx::PgPool;
use uuid::Uuid;

use super::{corrupted, signature, signed};

#[derive(Debug, sqlx::FromRow)]
struct VersionRow {
    document_id: Uuid,
    file_id: Uuid,
    deposited_at: DateTime<Utc>,
    client_id: Option<Uuid>,
    client_name: Option<String>,
    format: String,
    size: i64,
}

impl TryFrom<VersionRow> for Version {
    type Error = RepositoryError;

    fn try_from(row: VersionRow) -> Result<Self, RepositoryError> {
        let format = FileFormat::named(&row.format).ok_or_else(|| {
            RepositoryError::CorruptedRecord(format!("unknown format {}", row.format))
        })?;
        Ok(Self {
            file: row.file_id,
            at: row.deposited_at,
            by: signed(row.client_id, row.client_name),
            format,
            size: usize::try_from(row.size).unwrap_or_default(),
        })
    }
}

/// [`DocumentRepository`] backed by the `client_documents` and
/// `client_document_versions` tables.
#[derive(Debug, Clone)]
pub struct PgDocumentRepository {
    pool: PgPool,
}

impl PgDocumentRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl DocumentRepository for PgDocumentRepository {
    async fn save(&self, document: &Document) -> Result<Saved, RepositoryError> {
        let Some(version) = document.versions().last() else {
            return Ok(Saved::Kept);
        };

        let number = document.versions().len();
        let mut transaction = self.pool.begin().await.map_err(RepositoryError::storage)?;

        if number == 1 {
            // Its name may have been taken meanwhile, in the same project.
            let added = sqlx::query(
                "INSERT INTO client_documents (document_id, project_id, name) \
                 VALUES ($1, $2, $3) ON CONFLICT DO NOTHING",
            )
            .bind(document.id().as_uuid())
            .bind(document.project().as_uuid())
            .bind(document.name())
            .execute(&mut *transaction)
            .await
            .map_err(RepositoryError::storage)?;

            if added.rows_affected() == 0 {
                return Ok(Saved::Outdated);
            }
        }

        let (client, name) = signature(&version.by);
        let added = sqlx::query(
            "INSERT INTO client_document_versions (document_id, number, file_id, deposited_at, \
                 client_id, client_name, format, size) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8) ON CONFLICT DO NOTHING",
        )
        .bind(document.id().as_uuid())
        .bind(i32::try_from(number).map_err(RepositoryError::storage)?)
        .bind(version.file)
        .bind(version.at)
        .bind(client)
        .bind(name)
        .bind(version.format.extension())
        .bind(i64::try_from(version.size).map_err(RepositoryError::storage)?)
        .execute(&mut *transaction)
        .await
        .map_err(RepositoryError::storage)?;

        if added.rows_affected() == 0 {
            return Ok(Saved::Outdated);
        }

        transaction
            .commit()
            .await
            .map_err(RepositoryError::storage)?;
        Ok(Saved::Kept)
    }

    async fn of_project(&self, project: ProjectId) -> Result<Vec<Document>, RepositoryError> {
        let documents = sqlx::query_as::<_, (Uuid, String)>(
            "SELECT document_id, name FROM client_documents WHERE project_id = $1",
        )
        .bind(project.as_uuid())
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        let rows = sqlx::query_as::<_, VersionRow>(
            "SELECT document_id, file_id, deposited_at, client_id, client_name, format, size \
             FROM client_document_versions JOIN client_documents USING (document_id) \
             WHERE project_id = $1 ORDER BY document_id, number",
        )
        .bind(project.as_uuid())
        .fetch_all(&self.pool)
        .await
        .map_err(RepositoryError::storage)?;
        let mut versions = HashMap::<Uuid, Vec<Version>>::new();

        for row in rows {
            versions
                .entry(row.document_id)
                .or_default()
                .push(Version::try_from(row)?);
        }

        documents
            .into_iter()
            // One handed over between the two reads is for the next time.
            .filter_map(|(id, name)| Some((id, name, versions.remove(&id)?)))
            .map(|(id, name, versions)| {
                Document::restore(DocumentId::from_uuid(id), project, &name, versions)
                    .map_err(|error| corrupted(&error))
            })
            .collect()
    }
}
