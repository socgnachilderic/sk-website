use std::sync::Arc;

use chrono::Utc;
use resume_domain::{ReadingEvent, ReadingSpot, SnapshotId, SnapshotRepository};
use sk_kernel::{Actor, CommandHandler, Grant};

use super::{ReaderAccess, ReaderAccessCheck};
use crate::ResumeError;

/// The most spots one report may name: a presentation has a few dozen
/// parts at most.
const MOST_SPOTS_PER_REPORT: usize = 64;

/// The page of a sent presentation reports what its reader did: seconds
/// spent on some spots, and a project opened from one.
#[derive(Debug, Clone)]
pub struct RecordReading {
    pub actor: Actor,
    pub snapshot: String,
    /// Seconds per spot, as the page names them (`hook`, `section-2`…).
    pub stays: Vec<(String, u32)>,
    /// The spot whose project was opened.
    pub opened: Option<String>,
}

/// Records what readers do on the presentations sent to them.
#[derive(Debug)]
pub struct RecordReadingHandler<S, A> {
    snapshots: Arc<S>,
    access: Arc<A>,
}

impl<S, A> RecordReadingHandler<S, A> {
    pub fn new(snapshots: Arc<S>, access: Arc<A>) -> Self {
        Self { snapshots, access }
    }
}

/// What became of a report.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Recorded {
    /// Added to the reader's totals.
    Kept,
    /// Not a reading to count: the owner, a visitor signed out, an access
    /// over, or nothing that names a spot of this presentation.
    Ignored,
}

impl<S, A> CommandHandler<RecordReading> for RecordReadingHandler<S, A>
where
    S: SnapshotRepository,
    A: ReaderAccessCheck,
{
    type Output = Recorded;
    type Error = ResumeError;

    async fn handle(&self, command: RecordReading) -> Result<Recorded, ResumeError> {
        // The owner reads their own presentations without being counted.
        if command.actor.holds(Grant::Owner) {
            return Ok(Recorded::Ignored);
        }

        let Ok(account) = command.actor.signed_in() else {
            return Ok(Recorded::Ignored);
        };

        let Ok(id) = command.snapshot.parse::<SnapshotId>() else {
            return Ok(Recorded::Ignored);
        };

        if self.access.access(account, id).await? != ReaderAccess::Granted {
            return Ok(Recorded::Ignored);
        }

        let Some(snapshot) = self.snapshots.find(id).await? else {
            return Ok(Recorded::Ignored);
        };

        let spot = |name: &str| {
            name.parse::<ReadingSpot>()
                .ok()
                .filter(|spot| spot.is_in(&snapshot.content))
        };
        let now = Utc::now();
        let mut events: Vec<ReadingEvent> = command
            .stays
            .iter()
            .take(MOST_SPOTS_PER_REPORT)
            .filter(|(_, seconds)| *seconds > 0)
            .filter_map(|(name, seconds)| {
                spot(name).map(|spot| ReadingEvent::stay(id, account, spot, *seconds, now))
            })
            .collect();

        if let Some(opened) = command
            .opened
            .as_deref()
            .and_then(spot)
            .filter(|spot| spot.project(&snapshot.content).is_some())
        {
            events.push(ReadingEvent::opening(id, account, opened, now));
        }

        if events.is_empty() {
            return Ok(Recorded::Ignored);
        }

        for event in events {
            self.snapshots.record_reading(event).await?;
        }

        Ok(Recorded::Kept)
    }
}
