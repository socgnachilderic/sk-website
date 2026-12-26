//! Recruiters: the owner invites them to read a presentation as it was
//! sent, follows, cuts off or extends their access; a recruiter opens the
//! invitation, signs in again with a link asked for by email, and reads
//! what they were invited to. Backed by the identity and resume contexts.

mod api;
mod directory;
mod entry;
#[cfg(feature = "ssr")]
mod lines;
mod listing;
mod model;
mod reading;
mod sent;

pub(crate) use api::{
    extend_invitation, fetch_invitations, invite_recruiter, list_invitations, resend_invitation,
    revoke_invitation,
};
pub(crate) use directory::{RecruiterChoice, suggest_companies, suggest_recruiters};
#[cfg(feature = "ssr")]
pub(crate) use entry::send_link;
pub(crate) use entry::{SendSignInLink, fetch_my_invitations, pending_entry, use_entry};
pub(crate) use listing::SHAPE as INVITATION_LIST;
pub(crate) use model::{
    EntryView, InvitationView, MyInvitationView, SentPart, SentPresentationView, SentView, SpotRead,
};
pub(crate) use reading::duration;
pub(crate) use sent::fetch_sent_presentation;
#[cfg(feature = "ssr")]
pub(crate) use sent::pending as pending_link;
#[cfg(feature = "hydrate")]
pub(crate) use sent::{RecordReading, record_reading};
