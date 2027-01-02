use std::future::Future;

use chrono::{DateTime, Utc};
use sk_kernel::RepositoryError;
use uuid::Uuid;

use crate::{Comment, CommentId, Commenter, Report, Target};

/// Persistence port for the discussions.
pub trait DiscussionRepository: Send + Sync {
    /// Keeps a comment, replacing it when it is known.
    fn save(&self, comment: &Comment) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    fn find(
        &self,
        id: CommentId,
    ) -> impl Future<Output = Result<Option<Comment>, RepositoryError>> + Send;

    /// Everything written under `target`, whatever its state, the oldest
    /// first.
    fn about(
        &self,
        target: Target,
    ) -> impl Future<Output = Result<Vec<Comment>, RepositoryError>> + Send;

    /// Every comment but the removed ones, the latest first.
    fn all(&self) -> impl Future<Output = Result<Vec<Comment>, RepositoryError>> + Send;

    /// When `account` wrote its comments since `since`.
    fn written_since(
        &self,
        account: Uuid,
        since: DateTime<Utc>,
    ) -> impl Future<Output = Result<Vec<DateTime<Utc>>, RepositoryError>> + Send;

    /// Hides all that `account` wrote and that is read or waits.
    fn hide_all_by(
        &self,
        account: Uuid,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    /// How `account` stands: a newcomer when nothing is known of it.
    fn commenter(
        &self,
        account: Uuid,
    ) -> impl Future<Output = Result<Commenter, RepositoryError>> + Send;

    /// Those the owner blocked.
    fn blocked(&self) -> impl Future<Output = Result<Vec<Uuid>, RepositoryError>> + Send;

    fn save_commenter(
        &self,
        commenter: &Commenter,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    /// Keeps a report, and says whether it is the first about its comment.
    /// An account reports a comment once.
    fn report(&self, report: &Report)
    -> impl Future<Output = Result<bool, RepositoryError>> + Send;

    /// The reports waiting for the owner, the oldest first.
    fn reports(&self) -> impl Future<Output = Result<Vec<Report>, RepositoryError>> + Send;

    /// Forgets the reports about a comment: the owner decided.
    fn settle(&self, id: CommentId) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    /// What has comments, removed ones included.
    fn targets(&self) -> impl Future<Output = Result<Vec<Target>, RepositoryError>> + Send;

    /// Erases all that was written under what no longer exists.
    fn erase_about(
        &self,
        target: Target,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    /// Erases the places of the comments removed before `before` that hold
    /// no answer.
    fn erase_empty(
        &self,
        before: DateTime<Utc>,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;
}
