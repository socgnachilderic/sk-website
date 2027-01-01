use serde::{Deserialize, Serialize};

use crate::features::invitations::SpotRead;
use crate::shared::i18n::{Date, Moment};

/// The owner's dashboard, drawn from their presentations, the invitations
/// and the recruiters' visits.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct DashboardView {
    /// When it was drawn.
    pub(crate) now: Moment,
    pub(crate) circuit: CircuitView,
    /// What deserves the owner's attention, the most pressing first.
    pub(crate) todo: Vec<TodoView>,
    /// What happened lately, the latest first.
    pub(crate) journal: Vec<EntryView>,
    pub(crate) site: SiteView,
    /// Every visit of a recruiter, the latest first.
    pub(crate) visits: Vec<Moment>,
    /// What each invited recruiter read, the latest reader first.
    pub(crate) reads: Vec<ReadView>,
}

/// What a recruiter read of the presentation sent to them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct ReadView {
    pub(crate) invitation: String,
    pub(crate) recruiter: String,
    pub(crate) company: Option<String>,
    pub(crate) title: String,
    /// Their access still works.
    pub(crate) live: bool,
    pub(crate) visits: usize,
    pub(crate) last: Option<Moment>,
    /// Every part of what was sent, in reading order.
    pub(crate) spots: Vec<SpotRead>,
}

impl ReadView {
    pub(crate) fn seconds(&self) -> u32 {
        self.spots.iter().map(|spot| spot.seconds).sum()
    }

    /// The part they stayed on longest, if they stayed anywhere.
    pub(crate) fn lingered(&self) -> Option<&SpotRead> {
        self.spots
            .iter()
            .filter(|spot| spot.seconds > 0)
            .max_by_key(|spot| spot.seconds)
    }

    /// The parts read, out of all of them.
    pub(crate) fn coverage(&self) -> (usize, usize) {
        (
            self.spots.iter().filter(|spot| spot.seconds > 0).count(),
            self.spots.len(),
        )
    }
}

/// The path of the applications: composed, sent, opened, read again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct CircuitView {
    pub(crate) composed: usize,
    /// Composed but never sent.
    pub(crate) never_sent: usize,
    pub(crate) invitations: usize,
    /// Recruiters whose link was never opened, while it still works.
    pub(crate) waiting: Vec<String>,
    pub(crate) opened: usize,
    /// Invitations read more than once.
    pub(crate) reread: usize,
    /// Who read more than once, the latest reader first.
    pub(crate) readers: Vec<ReaderMark>,
}

impl CircuitView {
    /// The share of invitations opened, in percent; `None` before any.
    pub(crate) fn opened_share(&self) -> Option<usize> {
        (self.invitations > 0)
            .then(|| (self.opened * 100 + self.invitations / 2) / self.invitations)
    }
}

/// A recruiter on the circuit, by their short name: « Ada M. ».
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct ReaderMark {
    pub(crate) name: String,
    /// Their access still works.
    pub(crate) live: bool,
}

/// Something to do, with what it needs to be done from the dashboard.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum TodoView {
    /// Someone described a need and waits for an answer.
    Request {
        person: String,
        company: Option<String>,
        received: Date,
    },
    /// A client's messages were not read.
    Messages {
        project: String,
        name: String,
        organisation: String,
        count: usize,
    },
    /// Readers reported comments.
    Reported { count: usize },
    /// Comments wait to be published.
    Comments { count: usize },
    /// A recruiter came back lately.
    Reread {
        presentation: String,
        recruiter: String,
        title: String,
        company: Option<String>,
        visits: usize,
        last: Date,
    },
    /// An access ends within a week.
    Expiring {
        invitation: String,
        recruiter: String,
        company: Option<String>,
        expires: Date,
        days_left: i64,
    },
    /// A link was sent days ago and never opened.
    Unopened {
        invitation: String,
        recruiter: String,
        company: Option<String>,
        invited: Date,
    },
    /// A presentation was never sent.
    NeverSent { presentation: String, title: String },
    /// No availability is stated: the home page hides it.
    Unstated,
}

/// One line of the journal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct EntryView {
    pub(crate) at: Moment,
    pub(crate) event: Event,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Event {
    /// A recruiter opened what they were sent; `latest` marks the very last
    /// visit.
    Read {
        recruiter: String,
        title: String,
        latest: bool,
    },
    Invited {
        recruiter: String,
        company: Option<String>,
    },
    /// A presentation was frozen to be sent.
    Frozen { title: String },
}

/// The state of the public site.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct SiteView {
    /// At least one availability is stated.
    pub(crate) availability_stated: bool,
    pub(crate) case_studies: usize,
    pub(crate) catalogue: usize,
    pub(crate) books: usize,
}
