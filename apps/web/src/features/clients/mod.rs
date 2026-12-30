//! Clients: a prospect describes a need, the owner accepts it (which opens
//! an organisation's space and invites its people) or declines it, and a
//! client enters their space and invites colleagues. Backed by the client
//! context, which decides who sees what.

mod api;
mod board;
mod model;
mod project;
mod project_api;
mod space;

pub(crate) use api::{
    SendContactRequest, accept_request, decline_request, list_contact_requests, list_organisations,
    remove_member, resend_member_invitation,
};
pub(crate) use board::{Arrow, BoardEntry, BoardView, Column, TaskView};
pub(crate) use model::{
    AcceptEntry, MemberView, OrganisationView, PersonEntry, RequestState, RequestView, SpaceView,
};
pub(crate) use project::{
    AnswerEntry, DeliverableEntry, EventKind, EventView, Phase, ProjectEntry, ProjectView, Stage,
    Standing, StepEntry,
};
pub(crate) use project_api::{
    answer_phase, change_board, fetch_board, fetch_project, list_projects, move_project,
    open_project, remove_project, rename_project,
};
pub(crate) use space::{SendClientLink, fetch_client_space, invite_member};
