//! The documents of a project: whoever follows it hands some over, and
//! reads every version of them.

use std::sync::Arc;

use chrono::Utc;
use client_domain::{
    Document, DocumentId, DocumentRepository, OrganisationRepository, ProjectRepository, Saved,
    SentFile, ValidationError,
};
use sk_kernel::{Actor, AuditNote, Audited, CommandHandler, QueryHandler, Subject};

use crate::conversation::author;
use crate::projects::{labelled, project_for};
use crate::{ClientError, DocumentDto, DocumentStore};

/// How many times a deposit is tried when someone else hands the same
/// document over at the same moment.
const TRIES: usize = 3;

/// The documents, their files, and the projects they are about.
#[derive(Debug)]
pub struct DocumentHandler<D, S, P, O> {
    documents: Arc<D>,
    store: Arc<S>,
    projects: Arc<P>,
    organisations: Arc<O>,
}

impl<D, S, P, O> DocumentHandler<D, S, P, O> {
    pub fn new(documents: Arc<D>, store: Arc<S>, projects: Arc<P>, organisations: Arc<O>) -> Self {
        Self {
            documents,
            store,
            projects,
            organisations,
        }
    }
}

/// Someone hands a file over. It is a new version of `document`, or of the
/// document already called that way; otherwise a new document.
#[derive(Debug, Clone)]
pub struct DepositDocument {
    pub actor: Actor,
    pub project: String,
    pub document: Option<String>,
    pub file_name: String,
    pub bytes: Vec<u8>,
}

/// A document handed over, and the project as the journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DepositedDocument {
    pub document: DocumentDto,
    pub project: String,
}

impl Audited<DepositedDocument> for DepositDocument {
    fn audit(&self) -> AuditNote {
        AuditNote::new(
            &self.actor,
            "document_deposited",
            Subject::new("project", &self.project),
        )
    }

    fn complete(note: &mut AuditNote, output: &DepositedDocument) {
        note.label.clone_from(&output.project);
    }
}

impl<D, S, P, O> CommandHandler<DepositDocument> for DocumentHandler<D, S, P, O>
where
    D: DocumentRepository,
    S: DocumentStore,
    P: ProjectRepository,
    O: OrganisationRepository,
{
    type Output = DepositedDocument;
    type Error = ClientError;

    async fn handle(&self, command: DepositDocument) -> Result<DepositedDocument, ClientError> {
        let (project, organisation) = project_for(
            self.projects.as_ref(),
            self.organisations.as_ref(),
            &command.actor,
            &command.project,
        )
        .await?;
        let by = author(&command.actor, &organisation)?;
        let file = SentFile::check(&command.file_name, command.bytes)?;
        let renewed = command
            .document
            .map(|id| id.parse::<DocumentId>())
            .transpose()
            .map_err(|_| ClientError::UnknownDocument)?;

        for _ in 0..TRIES {
            let known = self.documents.of_project(project.id()).await?;

            let files: usize = known.iter().map(|document| document.versions().len()).sum();

            if files >= Document::MOST_FILES {
                return Err(ValidationError::TooManyFiles {
                    most: Document::MOST_FILES,
                }
                .into());
            }

            let same = match renewed {
                Some(id) => Some(
                    known
                        .into_iter()
                        .find(|document| document.id() == id)
                        .ok_or(ClientError::UnknownDocument)?,
                ),
                None => known
                    .into_iter()
                    .find(|document| document.is_called(&file.title)),
            };

            let document = match same {
                Some(mut document) => {
                    document.renew(&file, by.clone(), Utc::now());
                    document
                }
                None => Document::first(project.id(), &file, by.clone(), Utc::now()),
            };

            let Some(version) = document.versions().last() else {
                break;
            };

            // The file first: a version listed can always be read.
            self.store
                .put(
                    &document.key(version),
                    file.bytes.clone(),
                    file.format.media_type(),
                )
                .await?;

            if self.documents.save(&document).await? == Saved::Kept {
                return Ok(DepositedDocument {
                    document: DocumentDto::of(&document),
                    project: labelled(&project, &organisation),
                });
            }
        }

        Err(ValidationError::ChangedSince.into())
    }
}

/// The documents of a project, the last handed over first.
#[derive(Debug, Clone)]
pub struct ListDocuments {
    pub actor: Actor,
    pub project: String,
}

impl<D, S, P, O> QueryHandler<ListDocuments> for DocumentHandler<D, S, P, O>
where
    D: DocumentRepository,
    S: DocumentStore,
    P: ProjectRepository,
    O: OrganisationRepository,
{
    type Output = Vec<DocumentDto>;
    type Error = ClientError;

    async fn handle(&self, query: ListDocuments) -> Result<Vec<DocumentDto>, ClientError> {
        let (project, _) = project_for(
            self.projects.as_ref(),
            self.organisations.as_ref(),
            &query.actor,
            &query.project,
        )
        .await?;
        let mut documents = self.documents.of_project(project.id()).await?;
        documents.sort_by_key(|document| {
            std::cmp::Reverse(document.versions().last().map(|version| version.at))
        });
        Ok(documents.iter().map(DocumentDto::of).collect())
    }
}

/// The file of a version, for whoever follows the project it is about.
#[derive(Debug, Clone)]
pub struct OpenDocument {
    pub actor: Actor,
    pub project: String,
    pub document: String,
    /// The first one is 1.
    pub version: usize,
}

/// A file, as it is handed to its reader.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenedFile {
    pub name: String,
    pub media_type: &'static str,
    pub bytes: Vec<u8>,
}

impl<D, S, P, O> QueryHandler<OpenDocument> for DocumentHandler<D, S, P, O>
where
    D: DocumentRepository,
    S: DocumentStore,
    P: ProjectRepository,
    O: OrganisationRepository,
{
    type Output = OpenedFile;
    type Error = ClientError;

    async fn handle(&self, query: OpenDocument) -> Result<OpenedFile, ClientError> {
        let (project, _) = project_for(
            self.projects.as_ref(),
            self.organisations.as_ref(),
            &query.actor,
            &query.project,
        )
        .await?;
        let id = query
            .document
            .parse::<DocumentId>()
            .map_err(|_| ClientError::UnknownDocument)?;
        // Looked for among the project's own: an identifier alone opens
        // nothing.
        let documents = self.documents.of_project(project.id()).await?;
        let document = documents
            .iter()
            .find(|document| document.id() == id)
            .ok_or(ClientError::UnknownDocument)?;
        let version = document
            .version(query.version)
            .ok_or(ClientError::UnknownDocument)?;
        let bytes = self
            .store
            .get(&document.key(version))
            .await?
            .ok_or(ClientError::UnknownDocument)?;
        let extension = version.format.extension();

        // The first version goes by the document's name alone.
        let name = match query.version {
            1 => format!("{}.{extension}", document.name()),
            number => format!("{} (v{number}).{extension}", document.name()),
        };

        Ok(OpenedFile {
            name,
            media_type: version.format.media_type(),
            bytes,
        })
    }
}
