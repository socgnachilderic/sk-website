use std::future::Future;

use discussion_domain::{CommentId, Target};
use sk_document::FigureCheck;
use sk_kernel::{Language, RepositoryError};
use uuid::Uuid;

/// What is commented, as a reader of a language finds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetName {
    pub title: String,
    /// Where it is read, on the site.
    pub address: String,
}

/// Why someone is told of a comment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoticeKind {
    /// To the owner: a newcomer's comment waits for them.
    Waiting,
    /// To the owner: a reader finds it out of place, and says why.
    Reported(String),
    /// To someone of the thread: it was answered.
    Answered { to: Uuid },
}

/// A comment someone is told of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    pub kind: NoticeKind,
    pub comment: CommentId,
    pub target: Target,
    /// Who wrote the comment; none once they left.
    pub by: Option<String>,
    pub text: String,
}

/// What the discussions ask of the rest of the site.
pub trait DiscussionHost: FigureCheck {
    /// The name `account` appears under.
    fn name_of(
        &self,
        account: Uuid,
    ) -> impl Future<Output = Result<Option<String>, RepositoryError>> + Send;

    /// What `target` is called and where it is read, in `language` when it
    /// is told in it; `None` unless everyone may read it now.
    fn published(
        &self,
        target: Target,
        language: Language,
    ) -> impl Future<Output = Result<Option<TargetName>, RepositoryError>> + Send;

    /// Whether `target` still exists, published or not.
    fn exists(&self, target: Target) -> impl Future<Output = Result<bool, RepositoryError>> + Send;

    /// Hands over an email to send. Whoever writes a comment does not wait
    /// for it, nor learns that it did not leave.
    fn tell(&self, notice: Notice);
}
