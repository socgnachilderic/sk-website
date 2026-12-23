//! What a recruiter reads in a presentation sent to them: how long they stay
//! on each spot of it, and which projects they open from it. Only totals
//! per reader and spot are kept, never a trace of their scrolling.

use std::fmt;
use std::str::FromStr;

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::{SentSection, SnapshotContent, SnapshotId};

/// The most seconds one report may add to a spot: the page reports every
/// few seconds, so anything larger is not reading.
pub const MOST_SECONDS_PER_REPORT: u32 = 60;

/// A spot of a sent presentation where a reader can stay.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ReadingSpot {
    /// The few sentences written for the position.
    Hook,
    Profile,
    /// A part, by its position among the sections, from zero.
    Section(u16),
}

impl ReadingSpot {
    /// Every spot `content` has, in reading order.
    pub fn of(content: &SnapshotContent) -> Vec<Self> {
        let sections = u16::try_from(content.sections.len()).unwrap_or(u16::MAX);
        content
            .hook
            .as_ref()
            .map(|_| Self::Hook)
            .into_iter()
            .chain(content.profile.as_ref().map(|_| Self::Profile))
            .chain((0..sections).map(Self::Section))
            .collect()
    }

    /// Whether `content` has this spot.
    pub fn is_in(self, content: &SnapshotContent) -> bool {
        match self {
            Self::Hook => content.hook.is_some(),
            Self::Profile => content.profile.is_some(),
            Self::Section(index) => usize::from(index) < content.sections.len(),
        }
    }

    /// The project shown at this spot, if it shows one.
    pub fn project(self, content: &SnapshotContent) -> Option<&str> {
        match self {
            Self::Section(index) => match content.sections.get(usize::from(index))? {
                SentSection::Project(project) => Some(&project.slug),
                SentSection::Item(_) => None,
            },
            Self::Hook | Self::Profile => None,
        }
    }
}

impl fmt::Display for ReadingSpot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Hook => f.write_str("hook"),
            Self::Profile => f.write_str("profile"),
            Self::Section(index) => write!(f, "section-{index}"),
        }
    }
}

/// A value that names no spot.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` is not a spot of a presentation: hook, profile or section-N")]
pub struct UnknownSpot(pub String);

impl FromStr for ReadingSpot {
    type Err = UnknownSpot;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "hook" => Ok(Self::Hook),
            "profile" => Ok(Self::Profile),
            _ => value
                .strip_prefix("section-")
                .and_then(|index| index.parse().ok())
                .map(Self::Section)
                .ok_or_else(|| UnknownSpot(value.to_owned())),
        }
    }
}

/// Some reading reported by the page: seconds spent on a spot, or a project
/// opened from it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadingEvent {
    pub snapshot: SnapshotId,
    pub account: Uuid,
    pub spot: ReadingSpot,
    /// At most [`MOST_SECONDS_PER_REPORT`].
    pub seconds: u32,
    pub opened: bool,
    pub at: DateTime<Utc>,
}

impl ReadingEvent {
    /// Seconds on a spot, capped to what one report may hold.
    pub fn stay(
        snapshot: SnapshotId,
        account: Uuid,
        spot: ReadingSpot,
        seconds: u32,
        at: DateTime<Utc>,
    ) -> Self {
        Self {
            snapshot,
            account,
            spot,
            seconds: seconds.min(MOST_SECONDS_PER_REPORT),
            opened: false,
            at,
        }
    }

    /// The project at a spot, opened.
    pub fn opening(
        snapshot: SnapshotId,
        account: Uuid,
        spot: ReadingSpot,
        at: DateTime<Utc>,
    ) -> Self {
        Self {
            snapshot,
            account,
            spot,
            seconds: 0,
            opened: true,
            at,
        }
    }
}

/// What one reader did at one spot, in all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpotReading {
    pub account: Uuid,
    pub spot: ReadingSpot,
    pub seconds: u32,
    /// How many times the project at the spot was opened.
    pub opens: u32,
    pub last_at: DateTime<Utc>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{SentItem, SentProfile, SentProject};

    fn content() -> SnapshotContent {
        SnapshotContent {
            version: SnapshotContent::VERSION,
            hook: Some("Hello".to_owned()),
            profile: Some(SentProfile {
                title: "Engineer".to_owned(),
                tagline: String::new(),
                summary: String::new(),
            }),
            sections: vec![
                SentSection::Item(SentItem {
                    kind: "experience".to_owned(),
                    title: "Lead".to_owned(),
                    subtitle: None,
                    organisation: None,
                    place: None,
                    started: None,
                    ended: None,
                    summary: None,
                    highlights: Vec::new(),
                    technologies: Vec::new(),
                }),
                SentSection::Project(SentProject {
                    slug: "sk-website".to_owned(),
                    title: "Site".to_owned(),
                    tagline: String::new(),
                    started: "2026-01".to_owned(),
                    technologies: Vec::new(),
                }),
            ],
        }
    }

    #[test]
    fn a_spot_reads_back_from_its_name() {
        for spot in [
            ReadingSpot::Hook,
            ReadingSpot::Profile,
            ReadingSpot::Section(12),
        ] {
            assert_eq!(spot.to_string().parse::<ReadingSpot>(), Ok(spot));
        }

        assert!("section-".parse::<ReadingSpot>().is_err());
        assert!("footer".parse::<ReadingSpot>().is_err());
    }

    #[test]
    fn the_spots_follow_the_content() {
        let content = content();
        assert_eq!(
            ReadingSpot::of(&content),
            [
                ReadingSpot::Hook,
                ReadingSpot::Profile,
                ReadingSpot::Section(0),
                ReadingSpot::Section(1)
            ]
        );
        assert!(!ReadingSpot::Section(2).is_in(&content));
        assert_eq!(
            ReadingSpot::Section(1).project(&content),
            Some("sk-website")
        );
        assert_eq!(ReadingSpot::Section(0).project(&content), None);
    }

    #[test]
    fn a_report_never_holds_more_than_a_minute() {
        let event = ReadingEvent::stay(
            SnapshotId::generate(),
            Uuid::new_v4(),
            ReadingSpot::Hook,
            3600,
            Utc::now(),
        );
        assert_eq!(event.seconds, MOST_SECONDS_PER_REPORT);
    }
}
