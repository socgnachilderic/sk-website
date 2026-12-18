//! Portfolio bounded context: the case studies of the owner's projects and
//! the technologies they use.
//!
//! A case study reads at two levels: what a recruiter judges in thirty
//! seconds (visual, tagline, role, period, team, key figures, main
//! technologies), then the full story for a technical reader, kept as a
//! typed [`Document`] of blocks.

mod case_study;
mod document;
mod error;
mod period;
mod repository;
mod slug;
mod svg;
mod technology;

pub use case_study::{
    CaseStudy, CaseStudyTranslation, Diagram, Figure, ProjectKind, UsedTechnology,
};
pub use document::{Block, Document, Inline};
pub use error::ValidationError;
pub use period::{Period, YearMonth};
pub use repository::PortfolioRepository;
pub use slug::Slug;
pub use svg::Svg;
pub use technology::Technology;
