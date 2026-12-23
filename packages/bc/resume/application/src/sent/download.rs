use std::sync::Arc;

use chrono::Utc;
use resume_domain::{DownloadEvent, SnapshotRepository};
use sk_kernel::{Actor, QueryHandler};

use super::read::{Opened, open};
use super::{PresentationTypesetter, ReaderAccessCheck, Reading, SentPresentationDto};
use crate::ResumeError;

/// Downloads a sent presentation as a PDF, under the same rule as reading
/// it; a recruiter's download is recorded once the file is made.
#[derive(Debug, Clone)]
pub struct DownloadSentPresentation {
    pub actor: Actor,
    pub id: String,
}

/// What a downloader gets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Download {
    /// The PDF, and what it was made from (to name the file).
    Ready {
        presentation: Box<SentPresentationDto>,
        pdf: Vec<u8>,
    },
    /// Refused, as reading it would be; never [`Reading::Readable`].
    Refused(Reading),
}

#[derive(Debug)]
pub struct DownloadSentPresentationHandler<S, A, T> {
    snapshots: Arc<S>,
    access: Arc<A>,
    typesetter: Arc<T>,
}

impl<S, A, T> DownloadSentPresentationHandler<S, A, T> {
    pub fn new(snapshots: Arc<S>, access: Arc<A>, typesetter: Arc<T>) -> Self {
        Self {
            snapshots,
            access,
            typesetter,
        }
    }
}

impl<S, A, T> QueryHandler<DownloadSentPresentation> for DownloadSentPresentationHandler<S, A, T>
where
    S: SnapshotRepository,
    A: ReaderAccessCheck,
    T: PresentationTypesetter,
{
    type Output = Download;
    type Error = ResumeError;

    async fn handle(&self, query: DownloadSentPresentation) -> Result<Download, ResumeError> {
        let (snapshot, reader) =
            match open(&*self.snapshots, &*self.access, &query.actor, &query.id).await? {
                Opened::Snapshot { snapshot, reader } => (snapshot, reader),
                Opened::Refused(reading) => return Ok(Download::Refused(reading)),
            };

        let id = snapshot.id;
        let presentation = SentPresentationDto::from(*snapshot);
        let pdf = self.typesetter.typeset(presentation.clone()).await?;

        if let Some(account) = reader {
            self.snapshots
                .record_download(DownloadEvent {
                    snapshot: id,
                    account,
                    downloaded_at: Utc::now(),
                })
                .await?;
        }

        Ok(Download::Ready {
            presentation: Box::new(presentation),
            pdf,
        })
    }
}
