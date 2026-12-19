//! The presentations the owner prepares for an application, edited from the
//! administration. Backed by the resume bounded context.

mod api;
mod lines;
mod model;

pub(crate) use api::{
    create_presentation, delete_presentation, duplicate_presentation, fetch_presentation_editor,
    fetch_presentation_lines, fetch_presentations, preview_presentation, save_presentation,
};
pub(crate) use lines::PresentationLine;
pub(crate) use model::{ChoiceView, EditorView, PresentationView, SelectionView, Telling};
