//! Clients: a prospect describes a need, the owner accepts it (which opens
//! an organisation's space and invites its people) or declines it, and a
//! client enters their space and invites colleagues. Backed by the client
//! context, which decides who sees what.

mod api;
mod model;
mod space;

pub(crate) use api::{
    SendContactRequest, accept_request, decline_request, list_contact_requests, list_organisations,
    remove_member, resend_member_invitation,
};
pub(crate) use model::{
    AcceptEntry, MemberView, OrganisationView, PersonEntry, RequestState, RequestView, SpaceView,
};
pub(crate) use space::{SendClientLink, fetch_client_space, invite_member};
