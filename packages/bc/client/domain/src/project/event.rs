use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::Phase;
use crate::ValidationError;
use crate::error::{line, words};

/// Something handed over at the end of a phase: a specification, mock-ups,
/// a version put online.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Deliverable {
    title: String,
    link: Option<String>,
}

impl Deliverable {
    pub const LONGEST_TITLE: usize = 160;
    pub const LONGEST_LINK: usize = 500;

    /// # Errors
    ///
    /// [`ValidationError`] when the title is blank or too long, or when the
    /// link is not a web address.
    pub fn new(title: &str, link: Option<&str>) -> Result<Self, ValidationError> {
        let link = link
            .map(str::trim)
            .filter(|link| !link.is_empty())
            .map(|link| {
                let web = link.starts_with("https://") || link.starts_with("http://");

                if !web || link.contains(char::is_whitespace) {
                    return Err(ValidationError::InvalidLink);
                }

                line("link", link, Self::LONGEST_LINK)
            })
            .transpose()?;
        Ok(Self {
            title: line("deliverable", title, Self::LONGEST_TITLE)?,
            link,
        })
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn link(&self) -> Option<&str> {
        self.link.as_deref()
    }
}

/// A word that goes with a decision, over several lines if need be.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Note(String);

impl Note {
    pub const LONGEST: usize = 4000;

    /// # Errors
    ///
    /// [`ValidationError`] when it is blank or too long.
    pub fn new(text: &str) -> Result<Self, ValidationError> {
        words("note", text, Self::LONGEST).map(Self)
    }

    /// A note that may be left out: a blank one is none.
    ///
    /// # Errors
    ///
    /// [`ValidationError`] when it is too long.
    pub fn optional(text: Option<&str>) -> Result<Option<Self>, ValidationError> {
        text.filter(|text| !text.trim().is_empty())
            .map(Self::new)
            .transpose()
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Who did something on a project. A client is kept with the name they had
/// then: the history still tells who approved a phase once they have left.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Author {
    Owner,
    Client { account: Uuid, name: String },
}

impl Author {
    /// Someone of the client whose account was deleted: what they did stays
    /// in the project's history, without them.
    pub fn erased() -> Self {
        Self::Client {
            account: Uuid::nil(),
            name: String::new(),
        }
    }
}

/// What happened to a project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventKind {
    Opened,
    /// A phase begins.
    Started(Phase),
    /// The deliverables of the phase wait for the client.
    Submitted(Vec<Deliverable>),
    /// The client asks for something else before approving.
    ChangesAsked(Note),
    /// The client approves the deliverables, which closes the phase.
    Approved,
    /// The collaboration stops, whatever the phase.
    Stopped(Option<Note>),
    /// It resumes, with a review of what was done meanwhile.
    Resumed,
    /// What the review found.
    Reviewed(Note),
    /// The owner tells the project otherwise: its new name, or nothing when
    /// only its summary changed.
    Renamed(Option<String>),
}

impl EventKind {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Opened => "opened",
            Self::Started(_) => "started",
            Self::Submitted(_) => "submitted",
            Self::ChangesAsked(_) => "changes_asked",
            Self::Approved => "approved",
            Self::Stopped(_) => "stopped",
            Self::Resumed => "resumed",
            Self::Reviewed(_) => "reviewed",
            Self::Renamed(_) => "renamed",
        }
    }
}

/// A line of a project's history.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub at: DateTime<Utc>,
    pub by: Author,
    pub kind: EventKind,
}
