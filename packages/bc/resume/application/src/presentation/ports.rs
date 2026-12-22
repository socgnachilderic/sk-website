use std::future::Future;

use sk_kernel::{Language, RepositoryError};

/// A published project as a presentation shows it: what the portfolio
/// says of it, in one language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectCard {
    pub slug: String,
    pub title: String,
    pub tagline: String,
    /// `YYYY-MM`.
    pub started: String,
    pub technologies: Vec<String>,
}

/// The projects a presentation can show: the portfolio's published case
/// studies, reached through this port so that no context depends on
/// another.
pub trait ProjectDirectory: Send + Sync {
    /// Every published project, newest first.
    fn published(
        &self,
        language: Language,
    ) -> impl Future<Output = Result<Vec<ProjectCard>, RepositoryError>> + Send;
}
