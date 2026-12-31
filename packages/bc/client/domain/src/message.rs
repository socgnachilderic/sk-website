//! What the client and the owner write to each other about a project.

use std::fmt;
use std::str::FromStr;

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::error::words;
use crate::{Author, ValidationError};

/// Names a message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MessageId(Uuid);

impl MessageId {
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

impl fmt::Display for MessageId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for MessageId {
    type Err = uuid::Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        value.parse().map(Self)
    }
}

/// A message of a project's thread. Once sent it stays as it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    id: MessageId,
    at: DateTime<Utc>,
    by: Author,
    text: String,
}

impl Message {
    pub const LONGEST: usize = 5000;

    /// # Errors
    ///
    /// [`ValidationError`] when it is blank or too long.
    pub fn write(by: Author, text: &str, now: DateTime<Utc>) -> Result<Self, ValidationError> {
        Self::restore(MessageId::generate(), by, text, now)
    }

    /// A message as stored.
    ///
    /// # Errors
    ///
    /// As [`Message::write`].
    pub fn restore(
        id: MessageId,
        by: Author,
        text: &str,
        at: DateTime<Utc>,
    ) -> Result<Self, ValidationError> {
        Ok(Self {
            id,
            at,
            by,
            text: words("message", text, Self::LONGEST)?,
        })
    }

    pub fn id(&self) -> MessageId {
        self.id
    }

    pub fn at(&self) -> DateTime<Utc> {
        self.at
    }

    pub fn by(&self) -> &Author {
        &self.by
    }

    pub fn text(&self) -> &str {
        &self.text
    }
}
