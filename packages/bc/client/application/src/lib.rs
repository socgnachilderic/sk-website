//! Client bounded context — application layer.
//!
//! A prospect asks for a project; the owner accepts, which opens an
//! organisation's space and invites its people, or declines; a member
//! invites colleagues. Who may see an organisation is decided here, by one
//! rule (`organisation_for`): the owner, and its members. Anyone else gets
//! the answer an organisation that does not exist gets. The projects follow
//! the same rule: the owner leads them, the members approve their phases, and
//! both talk in their thread. What happens is told by email, grouped.

mod board;
mod commands;
mod conversation;
mod documents;
mod dto;
mod error;
mod feedback;
mod news;
mod ports;
mod projects;
mod queries;
#[cfg(test)]
mod testing;
#[cfg(test)]
mod tests;

use std::sync::Arc;

pub use board::{BoardChange, BoardHandler, ChangeBoard, GetBoard};
pub use commands::{
    AcceptRequest, DeclineRequest, EraseOldRequests, InviteMember, NewMember, RemoveMember,
    ResendMemberInvitation, SendContactRequest,
};
pub use conversation::{
    ChooseNews, ConversationHandler, CountUnread, GetWantedNews, MarkRead, ReadThread, SendMessage,
    SentMessage,
};
pub use documents::{
    DepositDocument, DepositedDocument, DocumentHandler, ListDocuments, OpenDocument, OpenedFile,
};
pub use dto::{
    AcceptedDto, BoardDto, ContactRequestDto, DeliverableDto, DocumentDto, EventDto,
    FeedbackDeskDto, FeedbackDto, MemberDto, MessageDto, OrganisationDto, PhaseDto, ProjectDto,
    StoryDto, TaskDto, TestimonialDto, ThreadDto, VersionDto,
};
pub use error::ClientError;
pub use feedback::{
    AnswerStory, AskStory, FeedbackHandler, FeedbackName, GetTestimonial, GiveFeedback,
    ListTestimonials, NameFeedback, ReadFeedback, ReadStory, RemoveFeedback, ShowFeedback,
};
pub use news::{NewsHandler, NewsSent, SendNews};
pub use ports::{
    ClientAccountError, ClientAccounts, ClientMailer, DeclinedMessage, DocumentStore,
    DocumentStoreError, MailError, NewsMail,
};
pub use projects::{
    Answer, AnswerPhase, GetHistory, GetProject, ListProjects, MoveProject, OpenProject,
    ProjectCommandHandler, ProjectQueryHandler, RemoveProject, RenameProject, Step,
};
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
