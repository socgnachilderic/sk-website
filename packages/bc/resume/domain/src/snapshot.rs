use std::fmt;
use std::str::FromStr;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sk_kernel::Language;
use uuid::Uuid;

use crate::PresentationId;

/// Names a presentation as it was sent: the address a recruiter opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SnapshotId(Uuid);

impl SnapshotId {
    pub fn generate() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn from_uuid(id: Uuid) -> Self {
        Self(id)
    }

    pub fn as_uuid(self) -> Uuid {
        self.0
    }
}

impl fmt::Display for SnapshotId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for SnapshotId {
    type Err = uuid::Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        value.parse().map(Self)
    }
}

/// The owner's profile as it was sent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SentProfile {
    pub title: String,
    pub tagline: String,
    pub summary: String,
}

/// A catalogue item as it was sent: told already, in the presentation's
/// language.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SentItem {
    /// `experience`, `education`, `skill` or `certification`.
    pub kind: String,
    pub title: String,
    pub subtitle: Option<String>,
    pub organisation: Option<String>,
    pub place: Option<String>,
    /// `YYYY-MM`.
    pub started: Option<String>,
    /// `YYYY-MM`; `None` while it goes on.
    pub ended: Option<String>,
    pub summary: Option<String>,
    pub highlights: Vec<String>,
    /// Slugs of the portfolio's technologies.
    pub technologies: Vec<String>,
}

/// A project as it was sent; its page stays the portfolio's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SentProject {
    pub slug: String,
    pub title: String,
    /// The portfolio's tagline, or the text written for the position.
    pub tagline: String,
    /// `YYYY-MM`.
    pub started: String,
    /// Names of the main technologies.
    pub technologies: Vec<String>,
}

/// One part of a sent presentation, in its order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum SentSection {
    Item(SentItem),
    Project(SentProject),
}

/// What a recruiter reads, frozen when it was sent: later changes to the
/// catalogue, the projects or the presentation never reach it. Its format
/// is versioned, like the documents of the portfolio.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapshotContent {
    pub version: u16,
    pub hook: Option<String>,
    pub profile: Option<SentProfile>,
    pub sections: Vec<SentSection>,
}

impl SnapshotContent {
    pub const VERSION: u16 = 1;
}

/// A presentation as it was sent to recruiters. It is never changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PresentationSnapshot {
    pub id: SnapshotId,
    /// The presentation it was sent from, while it exists.
    pub presentation: Option<PresentationId>,
    pub language: Language,
    pub title: String,
    pub sent_at: DateTime<Utc>,
    pub content: SnapshotContent,
}

/// A recruiter opened a sent presentation. Views are only ever added.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ViewEvent {
    pub snapshot: SnapshotId,
    pub account: Uuid,
    pub viewed_at: DateTime<Utc>,
}

/// A recruiter downloaded a sent presentation as a PDF. Downloads, like
/// views, are only ever added.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DownloadEvent {
    pub snapshot: SnapshotId,
    pub account: Uuid,
    pub downloaded_at: DateTime<Utc>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_content_reads_back_from_its_stored_form() {
        let content = SnapshotContent {
            version: SnapshotContent::VERSION,
            hook: Some("Hello".to_owned()),
            profile: None,
            sections: vec![SentSection::Project(SentProject {
                slug: "maduka".to_owned(),
                title: "Maduka".to_owned(),
                tagline: "Payments".to_owned(),
                started: "2024-01".to_owned(),
                technologies: vec!["Rust".to_owned()],
            })],
        };

        let stored = serde_json::to_string(&content).expect("serialised");

        assert!(stored.contains(r#""type":"project""#), "{stored}");
        assert_eq!(
            serde_json::from_str::<SnapshotContent>(&stored).expect("read"),
            content
        );
    }
}
