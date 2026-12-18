use crate::error::non_empty;
use crate::{Slug, ValidationError};

/// A language, framework, database or tool a project uses, named the same in
/// every language: `Rust`, `PostgreSQL`, `Event storming`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Technology {
    slug: Slug,
    name: String,
}

impl Technology {
    /// # Errors
    ///
    /// [`ValidationError::Empty`] when the name is blank.
    pub fn new(slug: Slug, name: &str) -> Result<Self, ValidationError> {
        Ok(Self {
            slug,
            name: non_empty("technology name", name)?,
        })
    }

    pub fn slug(&self) -> &Slug {
        &self.slug
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}
