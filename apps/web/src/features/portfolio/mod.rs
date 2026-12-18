//! Case studies of the owner's projects: what the pages show, and the server
//! functions that read them.

mod api;
mod model;

pub(crate) use api::{fetch_case_studies, fetch_case_study, fetch_technology};
pub(crate) use model::{
    BlockView, CaseStudiesView, CaseStudyCard, CaseStudyView, FacetView, InlineView,
    TechnologyLink, TechnologyView,
};
