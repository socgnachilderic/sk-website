use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::{CommentId, ValidationError};

/// Why a reader finds a comment out of place; they need not say.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Reason(String);

impl Reason {
    pub const MOST: usize = 500;

    /// # Errors
    ///
    /// [`ValidationError::TooLong`] over [`Reason::MOST`] characters.
    pub fn new(value: &str) -> Result<Self, ValidationError> {
        let value = value.trim();

        if value.chars().count() > Self::MOST {
            return Err(ValidationError::TooLong { most: Self::MOST });
        }

        Ok(Self(value.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A comment pointed out to the owner. It lasts until they decide.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub comment: CommentId,
    /// The account that reported it, unless a visitor did.
    pub by: Option<Uuid>,
    pub reason: Reason,
    pub at: DateTime<Utc>,
}
