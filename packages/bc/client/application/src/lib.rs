//! Client bounded context — application layer.
//!
//! A prospect asks for a project; the owner accepts, which opens an
//! organisation's space and invites its people, or declines; a member
//! invites colleagues. Who may see an organisation is decided here, by one
//! rule (`organisation_for`): the owner, and its members. Anyone else gets
//! the answer an organisation that does not exist gets.

mod commands;
mod dto;
mod error;
mod ports;
mod queries;
#[cfg(test)]
mod testing;
#[cfg(test)]
mod tests;

use std::sync::Arc;

pub use commands::{
    AcceptRequest, DeclineRequest, EraseOldRequests, InviteMember, NewMember, RemoveMember,
    ResendMemberInvitation, SendContactRequest,
};
pub use dto::{AcceptedDto, ContactRequestDto, MemberDto, OrganisationDto};
pub use error::ClientError;
pub use ports::{ClientAccountError, ClientAccounts, ClientMailer, DeclinedMessage, MailError};
pub use queries::{GetOrganisation, ListContactRequests, ListOrganisations, MyOrganisations};

/// The client commands, over the requests, the organisations, the accounts
/// of the people invited and the emails sent.
#[derive(Debug)]
pub struct ClientCommandHandler<R, O, A, M> {
    requests: Arc<R>,
    organisations: Arc<O>,
    accounts: Arc<A>,
    mailer: Arc<M>,
}

impl<R, O, A, M> ClientCommandHandler<R, O, A, M> {
    pub fn new(requests: Arc<R>, organisations: Arc<O>, accounts: Arc<A>, mailer: Arc<M>) -> Self {
        Self {
            requests,
            organisations,
            accounts,
            mailer,
        }
    }
}

/// The client queries.
#[derive(Debug)]
pub struct ClientQueryHandler<R, O> {
    requests: Arc<R>,
    organisations: Arc<O>,
}

impl<R, O> ClientQueryHandler<R, O> {
    pub fn new(requests: Arc<R>, organisations: Arc<O>) -> Self {
        Self {
            requests,
            organisations,
        }
    }
}
