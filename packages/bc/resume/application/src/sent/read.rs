use std::sync::Arc;

use chrono::{DateTime, Utc};
use resume_domain::{PresentationId, SnapshotContent, SnapshotId, SnapshotRepository, ViewEvent};
use sk_kernel::{Actor, Grant, Language, QueryHandler};

use super::{ReaderAccess, ReaderAccessCheck};
use crate::ResumeError;

/// Opens a sent presentation: the owner always may; a recruiter only the
/// one they were invited to, while their access lasts, and their visit is
/// recorded.
#[derive(Debug, Clone)]
pub struct ReadSentPresentation {
    pub actor: Actor,
    pub id: String,
}

/// A sent presentation, as it was sent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SentPresentationDto {
    pub id: String,
    pub language: Language,
    pub title: String,
    pub sent_at: DateTime<Utc>,
    pub content: SnapshotContent,
}

/// What a reader gets. Someone who was never invited learns nothing more
/// than for an address that names nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reading {
    Readable(Box<SentPresentationDto>),
    SignInRequired,
    Expired,
    Revoked,
    NotFound,
}

#[derive(Debug)]
pub struct ReadSentPresentationHandler<S, A> {
    snapshots: Arc<S>,
    access: Arc<A>,
}

impl<S, A> ReadSentPresentationHandler<S, A> {
    pub fn new(snapshots: Arc<S>, access: Arc<A>) -> Self {
        Self { snapshots, access }
    }
}

impl<S, A> QueryHandler<ReadSentPresentation> for ReadSentPresentationHandler<S, A>
where
    S: SnapshotRepository,
    A: ReaderAccessCheck,
{
    type Output = Reading;
    type Error = ResumeError;

    async fn handle(&self, query: ReadSentPresentation) -> Result<Reading, ResumeError> {
        let Ok(account) = query.actor.signed_in() else {
            return Ok(Reading::SignInRequired);
        };
        let Ok(id) = query.id.parse::<SnapshotId>() else {
            return Ok(Reading::NotFound);
        };
        if !query.actor.holds(Grant::Owner) {
            match self.access.access(account, id).await? {
                ReaderAccess::Granted => {}
                ReaderAccess::Expired => return Ok(Reading::Expired),
                ReaderAccess::Revoked => return Ok(Reading::Revoked),
                ReaderAccess::None => return Ok(Reading::NotFound),
            }
        }
        let Some(snapshot) = self.snapshots.find(id).await? else {
            return Ok(Reading::NotFound);
        };
        if !query.actor.holds(Grant::Owner) {
            self.snapshots
                .record_view(ViewEvent {
                    snapshot: id,
                    account,
                    viewed_at: Utc::now(),
                })
                .await?;
        }
        Ok(Reading::Readable(Box::new(SentPresentationDto {
            id: snapshot.id.to_string(),
            language: snapshot.language,
            title: snapshot.title,
            sent_at: snapshot.sent_at,
            content: snapshot.content,
        })))
    }
}

/// What was sent from a presentation, the latest first.
#[derive(Debug, Clone)]
pub struct ListSent {
    pub actor: Actor,
    pub presentation: String,
}

impl<S, A> QueryHandler<ListSent> for ReadSentPresentationHandler<S, A>
where
    S: SnapshotRepository,
    A: ReaderAccessCheck,
{
    type Output = Vec<SentSummaryDto>;
    type Error = ResumeError;

    async fn handle(&self, query: ListSent) -> Result<Vec<SentSummaryDto>, ResumeError> {
        query.actor.require(Grant::Owner)?;
        let Ok(id) = query.presentation.parse::<PresentationId>() else {
            return Ok(Vec::new());
        };
        let mut sent = Vec::new();
        for snapshot in self.snapshots.of_presentation(id).await? {
            let views = self.snapshots.views(snapshot.id).await?;
            sent.push(SentSummaryDto {
                id: snapshot.id.as_uuid(),
                title: snapshot.title,
                sent_at: snapshot.sent_at,
                views: views
                    .into_iter()
                    .map(|view| ViewDto {
                        account: view.account,
                        viewed_at: view.viewed_at,
                    })
                    .collect(),
            });
        }
        Ok(sent)
    }
}

/// What was sent once, and who read it when.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SentSummaryDto {
    pub id: uuid::Uuid,
    pub title: String,
    pub sent_at: DateTime<Utc>,
    /// The latest first.
    pub views: Vec<ViewDto>,
}

/// One visit of a sent presentation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ViewDto {
    pub account: uuid::Uuid,
    pub viewed_at: chrono::DateTime<chrono::Utc>,
}
