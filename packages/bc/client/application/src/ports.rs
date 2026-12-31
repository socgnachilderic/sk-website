use std::future::Future;

use client_domain::{ContactRequest, News, Person, Reader};
use sk_kernel::{Actor, Language, RepositoryError};
use uuid::Uuid;

/// An email that did not leave.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("the email could not be sent: {0}")]
pub struct MailError(pub String);

/// Why someone could not be given an account, or invited.
#[derive(Debug, thiserror::Error)]
pub enum ClientAccountError {
    #[error("the owner of the site cannot be a client")]
    Owner,
    #[error("the address cannot be given an account")]
    Refused,
    #[error(transparent)]
    Undelivered(#[from] MailError),
    #[error(transparent)]
    Repository(#[from] RepositoryError),
}

/// The accounts of the people who follow a project: the identity context,
/// behind a port.
pub trait ClientAccounts: Send + Sync {
    /// The account of the site's owner, once there is one.
    fn owner(&self) -> impl Future<Output = Result<Option<Uuid>, RepositoryError>> + Send;

    /// The account of `person`, opened when there is none, as a client's.
    fn open(
        &self,
        actor: &Actor,
        person: &Person,
        language: Language,
    ) -> impl Future<Output = Result<Uuid, ClientAccountError>> + Send;

    /// Emails `account` the link into the space of `organisation`, in the
    /// name of `actor`.
    fn invite(
        &self,
        actor: &Actor,
        account: Uuid,
        organisation: &str,
    ) -> impl Future<Output = Result<(), ClientAccountError>> + Send;
}

/// What a prospect is told when the owner does not take their project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclinedMessage {
    pub to: String,
    pub first_name: String,
    /// A word from the owner.
    pub note: Option<String>,
    pub language: Language,
}

/// What someone is told about a project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewsMail {
    pub reader: Reader,
    pub project: String,
    pub project_name: String,
    pub organisation_name: String,
    /// The oldest first.
    pub news: Vec<News>,
}

/// The emails around a request, then around a project.
pub trait ClientMailer: Send + Sync {
    /// Tells the owner a request arrived.
    fn tell_owner(
        &self,
        request: &ContactRequest,
    ) -> impl Future<Output = Result<(), MailError>> + Send;

    fn tell_declined(
        &self,
        message: &DeclinedMessage,
    ) -> impl Future<Output = Result<(), MailError>> + Send;

    fn tell_news(&self, mail: &NewsMail) -> impl Future<Output = Result<(), MailError>> + Send;
}

/// Keeps the files of the documents, out of anyone's reach: only the use
/// cases read them, once they know who asks.
pub trait DocumentStore: Send + Sync {
    fn put(
        &self,
        key: &str,
        bytes: Vec<u8>,
        media_type: &str,
    ) -> impl Future<Output = Result<(), DocumentStoreError>> + Send;

    fn get(
        &self,
        key: &str,
    ) -> impl Future<Output = Result<Option<Vec<u8>>, DocumentStoreError>> + Send;
}

/// The files cannot be reached.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("the files cannot be reached: {0}")]
pub struct DocumentStoreError(pub String);
