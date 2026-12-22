//! The owner's résumé: what the page shows, and the server function that
//! reads it from the `resume` context, linked to the portfolio's projects.

mod api;
mod model;

pub(crate) use api::fetch_resume;
pub(crate) use model::{EntryView, ProfileView, ResumeView, SkillGroupView, SkillView, TagView};
