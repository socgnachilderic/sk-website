use std::sync::Arc;

use chrono::{DateTime, Utc};
use resume_domain::{
    PresentationId, PresentationSnapshot, ReadingSpot, SentSection, SnapshotContent, SnapshotId,
    SnapshotRepository, ViewEvent,
};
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
        let (snapshot, reader) =
            match open(&*self.snapshots, &*self.access, &query.actor, &query.id).await? {
                Opened::Snapshot { snapshot, reader } => (snapshot, reader),
                Opened::Refused(reading) => return Ok(reading),
            };

        if let Some(account) = reader {
            self.snapshots
                .record_view(ViewEvent {
                    snapshot: snapshot.id,
                    account,
                    viewed_at: Utc::now(),
                })
                .await?;
        }

        Ok(Reading::Readable(Box::new(SentPresentationDto::from(
            *snapshot,
        ))))
    }
}

impl From<PresentationSnapshot> for SentPresentationDto {
    fn from(snapshot: PresentationSnapshot) -> Self {
        Self {
            id: snapshot.id.to_string(),
            language: snapshot.language,
            title: snapshot.title,
            sent_at: snapshot.sent_at,
            content: snapshot.content,
        }
    }
}

/// A sent presentation as the actor may open it.
pub(super) enum Opened {
    /// Readable; `reader` is the invited recruiter, `None` for the owner.
    Snapshot {
        snapshot: Box<PresentationSnapshot>,
        reader: Option<uuid::Uuid>,
    },
    /// Not readable by them, and why, as [`Reading`] tells it.
    Refused(Reading),
}

/// Opens what was sent at `id`: the owner always may; a recruiter only what
/// they were invited to, while their access lasts.
pub(super) async fn open<S: SnapshotRepository, A: ReaderAccessCheck>(
    snapshots: &S,
    access: &A,
    actor: &Actor,
    id: &str,
) -> Result<Opened, ResumeError> {
    let Ok(account) = actor.signed_in() else {
        return Ok(Opened::Refused(Reading::SignInRequired));
    };

    let Ok(id) = id.parse::<SnapshotId>() else {
        return Ok(Opened::Refused(Reading::NotFound));
    };

    let owner = actor.holds(Grant::Owner);

    if !owner {
        match access.access(account, id).await? {
            ReaderAccess::Granted => {}
            ReaderAccess::Expired => return Ok(Opened::Refused(Reading::Expired)),
            ReaderAccess::Revoked => return Ok(Opened::Refused(Reading::Revoked)),
            ReaderAccess::None => return Ok(Opened::Refused(Reading::NotFound)),
        }
    }

    Ok(match snapshots.find(id).await? {
        Some(snapshot) => Opened::Snapshot {
            snapshot: Box::new(snapshot),
            reader: (!owner).then_some(account),
        },
        None => Opened::Refused(Reading::NotFound),
    })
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
            let downloads = self.snapshots.downloads(snapshot.id).await?;
            let readings = self.snapshots.readings(snapshot.id).await?;
            sent.push(SentSummaryDto {
                spots: SpotDto::of(&snapshot.content),
                readings: readings
                    .into_iter()
                    .map(|reading| ReadingDto {
                        account: reading.account,
                        spot: reading.spot.to_string(),
                        seconds: reading.seconds,
                        opens: reading.opens,
                        last_at: reading.last_at,
                    })
                    .collect(),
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
                downloads: downloads
                    .into_iter()
                    .map(|download| DownloadDto {
                        account: download.account,
                        downloaded_at: download.downloaded_at,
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
    /// The latest first.
    pub downloads: Vec<DownloadDto>,
    /// Where a reader can stay, in reading order.
    pub spots: Vec<SpotDto>,
    /// What each reader did at each spot.
    pub readings: Vec<ReadingDto>,
}

/// A spot of what was sent, named for the owner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpotDto {
    /// `hook`, `profile` or `section-N`.
    pub spot: String,
    /// `hook`, `profile`, `item` or `project`.
    pub kind: &'static str,
    /// The part's title; empty for the hook.
    pub title: String,
}

impl SpotDto {
    fn of(content: &SnapshotContent) -> Vec<Self> {
        ReadingSpot::of(content)
            .into_iter()
            .filter_map(|spot| {
                let (kind, title) = match spot {
                    ReadingSpot::Hook => ("hook", String::new()),
                    ReadingSpot::Profile => ("profile", content.profile.as_ref()?.title.clone()),
                    ReadingSpot::Section(index) => {
                        match content.sections.get(usize::from(index))? {
                            SentSection::Item(item) => ("item", item.title.clone()),
                            SentSection::Project(project) => ("project", project.title.clone()),
                        }
                    }
                };

                Some(Self {
                    spot: spot.to_string(),
                    kind,
                    title,
                })
            })
            .collect()
    }
}

/// What one reader did at one spot, in all.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadingDto {
    pub account: uuid::Uuid,
    pub spot: String,
    pub seconds: u32,
    pub opens: u32,
    pub last_at: DateTime<Utc>,
}

/// One visit of a sent presentation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ViewDto {
    pub account: uuid::Uuid,
    pub viewed_at: chrono::DateTime<chrono::Utc>,
}

/// One download of a sent presentation as a PDF.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DownloadDto {
    pub account: uuid::Uuid,
    pub downloaded_at: DateTime<Utc>,
}
