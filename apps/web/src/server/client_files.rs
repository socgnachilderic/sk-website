//! The files of the clients' projects: `/client-files/{project}` takes one,
//! `/client-files/{project}/{document}/{version}` hands it back. Both ask the
//! use case who may: the store itself is out of reach, and an address of
//! someone else's project answers as one that names nothing.

use axum::body::Bytes;
use axum::extract::{Path, Query};
use axum::http::header::CONTENT_TYPE;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use client_application::{
    ClientError, DepositDocument, DocumentStore, DocumentStoreError, OpenDocument,
};
use client_domain::{SentFile, ValidationError};
use sk_kernel::{CommandHandler, QueryHandler};
use sk_media::ObjectStore;
use sk_media::s3::S3Store;

use super::pdf::{attachment, reader};
use crate::features::clients::SENT_AS;
use crate::server::AppState;

/// The largest request a deposit makes.
pub(super) const DEPOSIT_LIMIT: usize = SentFile::HEAVIEST + 1024;

/// [`DocumentStore`] over the media store, in a folder no public address
/// leads to; every file is out of reach when no store is set.
#[derive(Debug, Clone)]
pub(crate) struct ClientFiles(pub(super) Option<S3Store>);

impl ClientFiles {
    fn store(&self) -> Result<&S3Store, DocumentStoreError> {
        self.0
            .as_ref()
            .ok_or_else(|| DocumentStoreError("no store is set".to_owned()))
    }
}

impl DocumentStore for ClientFiles {
    async fn put(
        &self,
        key: &str,
        bytes: Vec<u8>,
        media_type: &str,
    ) -> Result<(), DocumentStoreError> {
        self.store()?
            .put(key, bytes, media_type)
            .await
            .map_err(|error| DocumentStoreError(error.0))
    }

    async fn get(&self, key: &str) -> Result<Option<Vec<u8>>, DocumentStoreError> {
        self.store()?
            .get(key)
            .await
            .map_err(|error| DocumentStoreError(error.0))
    }
}

/// What the address of a deposit says of the file.
#[derive(Debug, serde::Deserialize)]
pub(super) struct Deposit {
    name: String,
    /// The document it is a new version of.
    document: Option<String>,
}

pub(super) async fn deposit(
    state: AppState,
    Path(project): Path<String>,
    Query(deposit): Query<Deposit>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    // A type another site's form cannot send.
    if headers.get(CONTENT_TYPE).is_none_or(|sent| sent != SENT_AS) {
        return StatusCode::UNSUPPORTED_MEDIA_TYPE.into_response();
    }

    let Some(actor) = reader(&state, &headers).await else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };

    let deposited = CommandHandler::handle(
        state.document_writer.as_ref(),
        DepositDocument {
            actor,
            project,
            document: deposit.document,
            file_name: deposit.name,
            bytes: body.to_vec(),
        },
    )
    .await;

    match deposited {
        Ok(_) => StatusCode::NO_CONTENT.into_response(),
        Err(error) => refusal(&error).into_response(),
    }
}

pub(super) async fn open(
    state: AppState,
    Path((project, document, version)): Path<(String, String, usize)>,
    headers: HeaderMap,
) -> Response {
    let Some(actor) = reader(&state, &headers).await else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };

    let opened = QueryHandler::handle(
        state.documents.as_ref(),
        OpenDocument {
            actor,
            project,
            document,
            version,
        },
    )
    .await;

    match opened {
        Ok(file) => attachment(&file.name, file.media_type, file.bytes),
        Err(error) => refusal(&error).into_response(),
    }
}

/// The status a failure answers; the page tells the reader why from it.
fn refusal(error: &ClientError) -> StatusCode {
    match error {
        // Whoever is not signed in learns no more than a stranger.
        ClientError::Denied(_)
        | ClientError::UnknownProject
        | ClientError::UnknownDocument
        | ClientError::UnknownMember => StatusCode::NOT_FOUND,
        ClientError::Invalid(ValidationError::FileTooHeavy) => StatusCode::PAYLOAD_TOO_LARGE,
        ClientError::Invalid(
            ValidationError::TooManyFiles { .. } | ValidationError::ChangedSince,
        ) => StatusCode::CONFLICT,
        ClientError::Invalid(_) => StatusCode::UNSUPPORTED_MEDIA_TYPE,
        ClientError::Store(_) => {
            tracing::error!(%error, "cannot reach the files of the projects");
            StatusCode::SERVICE_UNAVAILABLE
        }
        error => {
            tracing::error!(%error, "cannot serve a file of a project");
            StatusCode::INTERNAL_SERVER_ERROR
        }
    }
}

#[cfg(test)]
mod tests {
    use sk_kernel::AccessDenied;

    use super::*;

    #[test]
    fn a_stranger_learns_nothing_from_a_refusal() {
        for error in [
            ClientError::Denied(AccessDenied::SignInRequired),
            ClientError::UnknownProject,
            ClientError::UnknownDocument,
        ] {
            assert_eq!(refusal(&error), StatusCode::NOT_FOUND);
        }

        assert_eq!(
            refusal(&ValidationError::FileRefused.into()),
            StatusCode::UNSUPPORTED_MEDIA_TYPE
        );
    }
}
