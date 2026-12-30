//! The thread of a project: its messages, what each person has read of it,
//! and what they want to be told by email.

use std::collections::HashMap;
use std::sync::Arc;

use chrono::{DateTime, TimeDelta, Utc};
use client_domain::{
    Author, FollowingRepository, Message, MessageRepository, NewsTopic, Organisation,
    OrganisationRepository, ProjectRepository, Reader,
};
use sk_kernel::{Actor, AuditNote, Audited, CommandHandler, Grant, QueryHandler, Subject};
use uuid::Uuid;

use crate::projects::{labelled, project_for};
use crate::{ClientError, EventDto, MessageDto, ProjectDto, ThreadDto};

/// The threads, over the projects they are about and who follows them.
#[derive(Debug)]
pub struct ConversationHandler<M, F, P, O> {
    messages: Arc<M>,
    following: Arc<F>,
    projects: Arc<P>,
    organisations: Arc<O>,
}

impl<M, F, P, O> ConversationHandler<M, F, P, O> {
    pub fn new(
        messages: Arc<M>,
        following: Arc<F>,
        projects: Arc<P>,
        organisations: Arc<O>,
    ) -> Self {
        Self {
            messages,
            following,
            projects,
            organisations,
        }
    }
}

/// `actor` as they follow a project.
fn reader(actor: &Actor) -> Result<Reader, ClientError> {
    let account = actor.signed_in()?;
    Ok(if actor.holds(Grant::Owner) {
        Reader::Owner(account)
    } else {
        Reader::Client(account)
    })
}

/// `actor` as they sign what they do for `organisation`.
pub(crate) fn author(actor: &Actor, organisation: &Organisation) -> Result<Author, ClientError> {
    if actor.holds(Grant::Owner) {
        return Ok(Author::Owner);
    }

    let account = actor.signed_in()?;
    let member = organisation
        .member(account)
        .ok_or(ClientError::UnknownMember)?;
    Ok(Author::Client {
        account,
        name: member.person.full_name(),
    })
}

/// Someone writes in a project's thread: the owner, or a member.
#[derive(Debug, Clone)]
pub struct SendMessage {
    pub actor: Actor,
    pub project: String,
    pub text: String,
}

/// A message sent, and the project as the journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SentMessage {
    pub message: MessageDto,
    pub project: String,
}

impl Audited<SentMessage> for SendMessage {
    fn audit(&self) -> AuditNote {
        AuditNote::new(
            &self.actor,
            "message_sent",
            Subject::new("project", &self.project),
        )
    }

    fn complete(note: &mut AuditNote, output: &SentMessage) {
        note.label.clone_from(&output.project);
    }
}

impl<M, F, P, O> CommandHandler<SendMessage> for ConversationHandler<M, F, P, O>
where
    M: MessageRepository,
    F: FollowingRepository,
    P: ProjectRepository,
    O: OrganisationRepository,
{
    type Output = SentMessage;
    type Error = ClientError;

    async fn handle(&self, command: SendMessage) -> Result<SentMessage, ClientError> {
        let reader = reader(&command.actor)?;
        let (project, organisation) = project_for(
            self.projects.as_ref(),
            self.organisations.as_ref(),
            &command.actor,
            &command.project,
        )
        .await?;
        let by = author(&command.actor, &organisation)?;
        let message = Message::write(by, &command.text, Utc::now())?;
        self.messages.add(project.id(), &message).await?;
        Ok(SentMessage {
            message: MessageDto::of(&message, reader),
            project: labelled(&project, &organisation),
        })
    }
}

/// The reader has the thread before them, down to the message sent at
/// `until`.
#[derive(Debug, Clone)]
pub struct MarkRead {
    pub actor: Actor,
    pub project: String,
    pub until: DateTime<Utc>,
}

impl<M, F, P, O> CommandHandler<MarkRead> for ConversationHandler<M, F, P, O>
where
    M: MessageRepository,
    F: FollowingRepository,
    P: ProjectRepository,
    O: OrganisationRepository,
{
    type Output = ();
    type Error = ClientError;

    async fn handle(&self, command: MarkRead) -> Result<(), ClientError> {
        let account = command.actor.signed_in()?;
        let (project, _) = project_for(
            self.projects.as_ref(),
            self.organisations.as_ref(),
            &command.actor,
            &command.project,
        )
        .await?;
        // A browser counts in milliseconds: the message it names was sent
        // within that one. Nobody has read what is not written yet.
        let until = (command.until + TimeDelta::milliseconds(1)).min(Utc::now());
        self.following
            .mark_read(project.id(), account, until)
            .await?;
        Ok(())
    }
}

/// A page of a project's thread, the last one unless told otherwise.
#[derive(Debug, Clone)]
pub struct ReadThread {
    pub actor: Actor,
    pub project: String,
    /// Reads what came before that.
    pub before: Option<DateTime<Utc>>,
}

impl ReadThread {
    pub const PAGE: usize = 50;
}

impl<M, F, P, O> QueryHandler<ReadThread> for ConversationHandler<M, F, P, O>
where
    M: MessageRepository,
    F: FollowingRepository,
    P: ProjectRepository,
    O: OrganisationRepository,
{
    type Output = ThreadDto;
    type Error = ClientError;

    async fn handle(&self, query: ReadThread) -> Result<ThreadDto, ClientError> {
        let reader = reader(&query.actor)?;
        let (project, _) = project_for(
            self.projects.as_ref(),
            self.organisations.as_ref(),
            &query.actor,
            &query.project,
        )
        .await?;
        let mut messages = self
            .messages
            .page(project.id(), query.before, ReadThread::PAGE + 1)
            .await?;
        let more = messages.len() > ReadThread::PAGE;

        if more {
            messages.remove(0);
        }

        Ok(ThreadDto {
            messages: messages
                .iter()
                .map(|message| MessageDto::of(message, reader))
                .collect(),
            more,
            read_until: self
                .following
                .read_until(project.id(), reader.account())
                .await?,
        })
    }
}

/// How many messages wait for the reader, by project: those with none are
/// left out.
#[derive(Debug, Clone)]
pub struct CountUnread {
    pub actor: Actor,
}

impl<M, F, P, O> QueryHandler<CountUnread> for ConversationHandler<M, F, P, O>
where
    M: MessageRepository,
    F: FollowingRepository,
    P: ProjectRepository,
    O: OrganisationRepository,
{
    type Output = HashMap<String, usize>;
    type Error = ClientError;

    async fn handle(&self, query: CountUnread) -> Result<HashMap<String, usize>, ClientError> {
        let unread = self.messages.unread(reader(&query.actor)?).await?;
        Ok(unread
            .into_iter()
            .map(|(project, count)| (project.to_string(), count))
            .collect())
    }
}

/// All that was done on a project, by whom and when, the oldest first: its
/// decisions, and the messages sent, those that follow each other told as
/// one line.
#[derive(Debug, Clone)]
pub struct GetHistory {
    pub actor: Actor,
    pub project: String,
}

impl<M, F, P, O> QueryHandler<GetHistory> for ConversationHandler<M, F, P, O>
where
    M: MessageRepository,
    F: FollowingRepository,
    P: ProjectRepository,
    O: OrganisationRepository,
{
    type Output = Vec<EventDto>;
    type Error = ClientError;

    async fn handle(&self, query: GetHistory) -> Result<Vec<EventDto>, ClientError> {
        let (project, organisation) = project_for(
            self.projects.as_ref(),
            self.organisations.as_ref(),
            &query.actor,
            &query.project,
        )
        .await?;
        let sent = self.messages.sent(project.id()).await?;
        let mut history = ProjectDto::of(&project, &organisation).history;
        history.extend(sent.iter().map(|(at, by)| EventDto::sent(*at, by)));
        history.sort_by_key(|event| event.at);
        history.dedup_by(|next, kept| {
            let together = next.kind == EventDto::MESSAGE
                && kept.kind == EventDto::MESSAGE
                && next.client == kept.client
                && next.at.date_naive() == kept.at.date_naive();

            if together {
                kept.at = next.at;
                kept.count += next.count;
            }

            together
        });
        Ok(history)
    }
}

/// What the account signed in wants to be told of by email.
#[derive(Debug, Clone)]
pub struct GetWantedNews {
    pub actor: Actor,
}

impl<M, F, P, O> QueryHandler<GetWantedNews> for ConversationHandler<M, F, P, O>
where
    M: MessageRepository,
    F: FollowingRepository,
    P: ProjectRepository,
    O: OrganisationRepository,
{
    type Output = Vec<NewsTopic>;
    type Error = ClientError;

    async fn handle(&self, query: GetWantedNews) -> Result<Vec<NewsTopic>, ClientError> {
        let account = query.actor.signed_in()?;
        Ok(self.following.wanted(account).await?)
    }
}

/// The account signed in chooses what to be told of by email.
#[derive(Debug, Clone)]
pub struct ChooseNews {
    pub actor: Actor,
    pub wanted: Vec<NewsTopic>,
}

impl<M, F, P, O> CommandHandler<ChooseNews> for ConversationHandler<M, F, P, O>
where
    M: MessageRepository,
    F: FollowingRepository,
    P: ProjectRepository,
    O: OrganisationRepository,
{
    type Output = ();
    type Error = ClientError;

    async fn handle(&self, command: ChooseNews) -> Result<(), ClientError> {
        let account: Uuid = command.actor.signed_in()?;
        self.following.choose(account, &command.wanted).await?;
        Ok(())
    }
}
