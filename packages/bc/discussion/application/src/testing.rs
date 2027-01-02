//! Test doubles shared by the use case tests.

#![allow(
    clippy::unused_async_trait_impl,
    reason = "the ports are asynchronous; the in-memory doubles have nothing to await"
)]

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use chrono::{DateTime, Utc};
use discussion_domain::{
    Comment, CommentId, Commenter, Deed, DiscussionRepository, Report, State, Target,
};
use sk_document::{Document, FigureCheck, FigureProblem};
use sk_kernel::{Language, RepositoryError};
use uuid::Uuid;

use crate::{DiscussionHost, Notice, TargetName};

/// A poisoned lock only means another test thread panicked.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[derive(Debug, Default)]
pub(crate) struct InMemoryDiscussions {
    comments: Mutex<Vec<Comment>>,
    commenters: Mutex<HashMap<Uuid, Commenter>>,
    reports: Mutex<Vec<Report>>,
}

impl DiscussionRepository for InMemoryDiscussions {
    async fn save(&self, comment: &Comment) -> Result<(), RepositoryError> {
        let mut comments = lock(&self.comments);

        match comments.iter_mut().find(|kept| kept.id() == comment.id()) {
            Some(kept) => *kept = comment.clone(),
            None => comments.push(comment.clone()),
        }

        Ok(())
    }

    async fn find(&self, id: CommentId) -> Result<Option<Comment>, RepositoryError> {
        Ok(lock(&self.comments)
            .iter()
            .find(|comment| comment.id() == id)
            .cloned())
    }

    async fn about(&self, target: Target) -> Result<Vec<Comment>, RepositoryError> {
        Ok(lock(&self.comments)
            .iter()
            .filter(|comment| comment.target() == target)
            .cloned()
            .collect())
    }

    async fn all(&self) -> Result<Vec<Comment>, RepositoryError> {
        Ok(lock(&self.comments)
            .iter()
            .rev()
            .filter(|comment| comment.state() != State::Removed)
            .cloned()
            .collect())
    }

    async fn written_since(
        &self,
        account: Uuid,
        since: DateTime<Utc>,
    ) -> Result<Vec<DateTime<Utc>>, RepositoryError> {
        Ok(lock(&self.comments)
            .iter()
            .filter(|comment| comment.is_by(account) && comment.written_at() >= since)
            .map(Comment::written_at)
            .collect())
    }

    async fn hide_all_by(&self, account: Uuid) -> Result<(), RepositoryError> {
        for comment in lock(&self.comments).iter_mut() {
            if comment.is_by(account) && comment.state() != State::Removed {
                comment.decide(Deed::Hide).expect("a comment to hide");
            }
        }

        Ok(())
    }

    async fn commenter(&self, account: Uuid) -> Result<Commenter, RepositoryError> {
        Ok(lock(&self.commenters)
            .get(&account)
            .cloned()
            .unwrap_or_else(|| Commenter::newcomer(account)))
    }

    async fn blocked(&self) -> Result<Vec<Uuid>, RepositoryError> {
        Ok(lock(&self.commenters)
            .values()
            .filter(|commenter| commenter.is_blocked())
            .map(|commenter| commenter.account)
            .collect())
    }

    async fn save_commenter(&self, commenter: &Commenter) -> Result<(), RepositoryError> {
        lock(&self.commenters).insert(commenter.account, commenter.clone());
        Ok(())
    }

    async fn report(&self, report: &Report) -> Result<bool, RepositoryError> {
        let mut reports = lock(&self.reports);
        let is_first = reports.iter().all(|kept| kept.comment != report.comment);
        reports.push(report.clone());
        Ok(is_first)
    }

    async fn reports(&self) -> Result<Vec<Report>, RepositoryError> {
        Ok(lock(&self.reports).clone())
    }

    async fn settle(&self, id: CommentId) -> Result<(), RepositoryError> {
        lock(&self.reports).retain(|report| report.comment != id);
        Ok(())
    }

    async fn targets(&self) -> Result<Vec<Target>, RepositoryError> {
        Ok(lock(&self.comments).iter().map(Comment::target).collect())
    }

    async fn erase_about(&self, target: Target) -> Result<(), RepositoryError> {
        lock(&self.comments).retain(|comment| comment.target() != target);
        Ok(())
    }

    async fn erase_empty(&self, _before: DateTime<Utc>) -> Result<(), RepositoryError> {
        Ok(())
    }
}

/// A site that publishes the articles it is given, where everyone has a
/// name, and which keeps the emails it should send.
#[derive(Debug, Default)]
pub(crate) struct Host {
    pub(crate) articles: Mutex<Vec<Target>>,
    told: Mutex<Vec<Notice>>,
}

impl Host {
    /// What was told since the last look.
    pub(crate) fn told(&self) -> Vec<Notice> {
        std::mem::take(&mut lock(&self.told))
    }
}

impl FigureCheck for Host {
    fn check(&self, document: &Document) -> Result<(), FigureProblem> {
        if format!("{document:?}").contains("\\broken") {
            return Err(FigureProblem::Broken("unknown command".to_owned()));
        }

        Ok(())
    }
}

impl DiscussionHost for Host {
    async fn name_of(&self, account: Uuid) -> Result<Option<String>, RepositoryError> {
        Ok(Some(format!("Reader {}", account.as_u128())))
    }

    async fn published(
        &self,
        target: Target,
        _language: Language,
    ) -> Result<Option<TargetName>, RepositoryError> {
        Ok(lock(&self.articles).contains(&target).then(|| TargetName {
            title: "The cache".to_owned(),
            address: "/en/articles/the-cache".to_owned(),
        }))
    }

    async fn exists(&self, target: Target) -> Result<bool, RepositoryError> {
        Ok(lock(&self.articles).contains(&target))
    }

    fn tell(&self, notice: Notice) {
        lock(&self.told).push(notice);
    }
}
