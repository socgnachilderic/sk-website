//! Case studies of the owner's projects: what the pages show, the server
//! functions that read them, and those the owner rewrites their text with.

mod api;
mod drafting;
mod model;
mod writing;

pub(crate) use api::{fetch_case_studies, fetch_case_study, fetch_technology};
pub(crate) use drafting::{StudyEntry, draft_case_study, show_case_study};
pub(crate) use model::{
    CaseStudiesView, CaseStudyCard, CaseStudyView, FacetView, TechnologyLink, TechnologyView,
};
pub(crate) use writing::{
    CaseStudyEditorView, CaseStudyLineView, fetch_case_study_editor, list_owner_case_studies,
    save_case_study,
};
