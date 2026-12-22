//! Portfolio bounded context: the case studies of the owner's projects and
//! the technologies they use.
//!
//! A case study reads at two levels: what a recruiter judges in thirty
//! seconds (visual, tagline, role, period, team, key figures, main
//! technologies), then the full story for a technical reader, kept as a
//! typed [`Document`] of blocks.

mod case_study;
mod error;
mod repository;
mod svg;
mod technology;

pub use case_study::{
    CaseStudy, CaseStudyTranslation, Diagram, Figure, ProjectKind, UsedTechnology,
};
pub use error::ValidationError;
pub use repository::PortfolioRepository;
pub use sk_document::{Block, Document, DocumentError, Inline};
pub use sk_kernel::{Period, Slug, Visibility, YearMonth};
pub use svg::Svg;
pub use technology::Technology;
