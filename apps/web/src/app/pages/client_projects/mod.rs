//! A client's project, followed from both sides: the owner leads it from
//! `/{lang}/admin/clients/{id}`, its organisation follows it and approves
//! its phases at `/{lang}/client-space/{id}`. Both read the same line of
//! phases and the same history.

mod answer;
mod board;
mod client_page;
mod deliverables;
mod desk_page;
mod documents;
mod doing;
mod feedback;
mod history;
mod phase_line;
mod project_forms;
mod steps;
mod summary_card;
mod thread;
mod views;

pub(crate) use client_page::ClientProjectPage;
pub(crate) use desk_page::AdminProjectPage;
pub(crate) use project_forms::OpenProjectPanel;
pub(crate) use summary_card::ProjectRow;
