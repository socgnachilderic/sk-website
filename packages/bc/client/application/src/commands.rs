use chrono::{DateTime, TimeDelta, Utc};
use client_domain::{
    ContactRequest, ContactRequestRepository, Member, Need, Organisation, OrganisationRepository,
    Person, RequestId,
};
use sk_kernel::{Actor, AuditNote, Audited, CommandHandler, Grant, Language, Subject};
use uuid::Uuid;

use crate::queries::organisation_for;
use crate::{
    AcceptedDto, ClientAccounts, ClientCommandHandler, ClientError, ClientMailer, DeclinedMessage,
};

/// A prospect tells what they need. The request is kept even when the owner
/// cannot be told by email: it waits in the administration.
#[derive(Debug, Clone)]
pub struct SendContactRequest {
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub company: Option<String>,
    pub need: String,
    pub language: Language,
}

impl<R, O, A, M> CommandHandler<SendContactRequest> for ClientCommandHandler<R, O, A, M>
where
    R: ContactRequestRepository,
    O: OrganisationRepository,
    A: ClientAccounts,
    M: ClientMailer,
{
    type Output = ();
    type Error = ClientError;

    async fn handle(&self, command: SendContactRequest) -> Result<(), ClientError> {
        let now = Utc::now();
        let request = ContactRequest::receive(
            Person::new(&command.first_name, &command.last_name, &command.email)?,
            command.company.as_deref(),
            Need::new(&command.need)?,
            command.language,
            now,
        )?;
        let sent = self
            .requests
            .count_from(request.person().email(), now - TimeDelta::days(1))
            .await?;

        if sent >= ContactRequest::MOST_A_DAY {
            return Err(ClientError::TooManyRequests);
        }

        self.requests.save(&request).await?;

        if let Err(error) = self.mailer.tell_owner(&request).await {
            tracing::error!(%error, "the owner was not told of a contact request");
        }

        Ok(())
    }
}

/// Someone to invite into an organisation's space.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewMember {
    pub first_name: String,
    pub last_name: String,
    pub email: String,
}

impl NewMember {
    fn person(&self) -> Result<Person, ClientError> {
        Ok(Person::new(&self.first_name, &self.last_name, &self.email)?)
    }
}

/// The owner takes a project: opens the organisation's space and invites
/// those who will follow it, in the language of the request.
#[derive(Debug, Clone)]
pub struct AcceptRequest {
    pub actor: Actor,
    pub id: String,
    pub organisation: String,
    pub members: Vec<NewMember>,
}

impl Audited<AcceptedDto> for AcceptRequest {
    fn audit(&self) -> AuditNote {
        AuditNote::new(
            &self.actor,
            "accepted",
            Subject::new("contact_request", &self.id),
        )
    }

    fn complete(note: &mut AuditNote, output: &AcceptedDto) {
        note.label.clone_from(&output.name);
    }
}

impl<R, O, A, M> CommandHandler<AcceptRequest> for ClientCommandHandler<R, O, A, M>
where
    R: ContactRequestRepository,
    O: OrganisationRepository,
    A: ClientAccounts,
    M: ClientMailer,
{
    type Output = AcceptedDto;
    type Error = ClientError;

    async fn handle(&self, command: AcceptRequest) -> Result<AcceptedDto, ClientError> {
        let owner = command.actor.require(Grant::Owner)?;
        let mut request = self.request(&command.id).await?;
        request.check_waiting()?;
        let now = Utc::now();
        let mut organisation = Organisation::open(&command.organisation, now)?;
        // Everyone is checked before the first account is opened.
        let people = command
            .members
            .iter()
            .map(NewMember::person)
            .collect::<Result<Vec<_>, _>>()?;

        if people.is_empty() {
            return Err(ClientError::NobodyInvited);
        }

        for person in people {
            organisation.check_room_for(&person)?;
            let account = self
                .accounts
                .open(&command.actor, &person, request.language())
                .await?;
            organisation.join(Member {
                account,
                person,
                invited_by: Some(owner),
                invited_at: now,
            })?;
        }

        request.accept(organisation.id(), now)?;
        self.organisations.open_for(&organisation, &request).await?;
        let mut undelivered = Vec::new();

        for member in organisation.members() {
            let invited = self
                .accounts
                .invite(&command.actor, member.account, organisation.name())
                .await;

            if let Err(error) = invited {
                tracing::error!(%error, "a client was not told of their space");
                undelivered.push(member.person.email().to_owned());
            }
        }

        Ok(AcceptedDto {
            organisation: organisation.id().to_string(),
            name: organisation.name().to_owned(),
            undelivered,
        })
    }
}

/// The owner does not take a project. The prospect is told, unless the
/// request was not a real one.
#[derive(Debug, Clone)]
pub struct DeclineRequest {
    pub actor: Actor,
    pub id: String,
    pub tell: bool,
    pub note: Option<String>,
}

impl Audited<String> for DeclineRequest {
    fn audit(&self) -> AuditNote {
        AuditNote::new(
            &self.actor,
            "declined",
            Subject::new("contact_request", &self.id),
        )
    }

    fn complete(note: &mut AuditNote, output: &String) {
        note.label.clone_from(output);
    }
}

impl<R, O, A, M> CommandHandler<DeclineRequest> for ClientCommandHandler<R, O, A, M>
where
    R: ContactRequestRepository,
    O: OrganisationRepository,
    A: ClientAccounts,
    M: ClientMailer,
{
    /// Whose request it was.
    type Output = String;
    type Error = ClientError;

    async fn handle(&self, command: DeclineRequest) -> Result<String, ClientError> {
        command.actor.require(Grant::Owner)?;
        let mut request = self.request(&command.id).await?;
        request.decline(Utc::now())?;

        // Told first: a request marked declined while its author knows
        // nothing would never be answered.
        if command.tell {
            self.mailer
                .tell_declined(&DeclinedMessage {
                    to: request.person().email().to_owned(),
                    first_name: request.person().first_name().to_owned(),
                    note: command
                        .note
                        .map(|note| note.trim().to_owned())
                        .filter(|note| !note.is_empty()),
                    language: request.language(),
                })
                .await?;
        }

        self.requests.save(&request).await?;
        Ok(request.person().full_name())
    }
}

/// The owner, or a member, invites someone into an organisation's space.
#[derive(Debug, Clone)]
pub struct InviteMember {
    pub actor: Actor,
    pub organisation: String,
    pub member: NewMember,
    /// The language a new account is spoken to in.
    pub language: Language,
}

impl Audited<String> for InviteMember {
    fn audit(&self) -> AuditNote {
        AuditNote::new(
            &self.actor,
            "invited",
            Subject::new("organisation", &self.organisation),
        )
    }

    fn complete(note: &mut AuditNote, output: &String) {
        note.label.clone_from(output);
    }
}

impl<R, O, A, M> CommandHandler<InviteMember> for ClientCommandHandler<R, O, A, M>
where
    R: ContactRequestRepository,
    O: OrganisationRepository,
    A: ClientAccounts,
    M: ClientMailer,
{
    /// The organisation and who was invited.
    type Output = String;
    type Error = ClientError;

    async fn handle(&self, command: InviteMember) -> Result<String, ClientError> {
        let mut organisation = organisation_for(
            self.organisations.as_ref(),
            &command.actor,
            &command.organisation,
        )
        .await?;
        let person = command.member.person()?;
        organisation.check_room_for(&person)?;
        let label = labelled(&organisation, &person);
        let account = self
            .accounts
            .open(&command.actor, &person, command.language)
            .await?;
        let member = Member {
            account,
            person,
            invited_by: command.actor.signed_in().ok(),
            invited_at: Utc::now(),
        };
        organisation.join(member.clone())?;
        self.organisations
            .add_member(organisation.id(), &member)
            .await?;
        self.accounts
            .invite(&command.actor, account, organisation.name())
            .await?;
        Ok(label)
    }
}

/// Sends a member their link again: the first email was lost, or waited too
/// long.
#[derive(Debug, Clone)]
pub struct ResendMemberInvitation {
    pub actor: Actor,
    pub organisation: String,
    pub account: Uuid,
}

impl Audited<String> for ResendMemberInvitation {
    fn audit(&self) -> AuditNote {
        AuditNote::new(
            &self.actor,
            "resent",
            Subject::new("organisation", &self.organisation),
        )
    }

    fn complete(note: &mut AuditNote, output: &String) {
        note.label.clone_from(output);
    }
}

impl<R, O, A, M> CommandHandler<ResendMemberInvitation> for ClientCommandHandler<R, O, A, M>
where
    R: ContactRequestRepository,
    O: OrganisationRepository,
    A: ClientAccounts,
    M: ClientMailer,
{
    type Output = String;
    type Error = ClientError;

    async fn handle(&self, command: ResendMemberInvitation) -> Result<String, ClientError> {
        // Members ask for a sign-in link themselves: only the owner writes
        // to them again.
        command.actor.require(Grant::Owner)?;
        let organisation = organisation_for(
            self.organisations.as_ref(),
            &command.actor,
            &command.organisation,
        )
        .await?;
        let member = organisation
            .member(command.account)
            .ok_or(ClientError::UnknownMember)?;
        self.accounts
            .invite(&command.actor, member.account, organisation.name())
            .await?;
        Ok(labelled(&organisation, &member.person))
    }
}

/// The owner takes someone out of an organisation: they see nothing of it
/// any more, at once.
#[derive(Debug, Clone)]
pub struct RemoveMember {
    pub actor: Actor,
    pub organisation: String,
    pub account: Uuid,
}

impl Audited<String> for RemoveMember {
    fn audit(&self) -> AuditNote {
        AuditNote::new(
            &self.actor,
            "member_removed",
            Subject::new("organisation", &self.organisation),
        )
    }

    fn complete(note: &mut AuditNote, output: &String) {
        note.label.clone_from(output);
    }
}

impl<R, O, A, M> CommandHandler<RemoveMember> for ClientCommandHandler<R, O, A, M>
where
    R: ContactRequestRepository,
    O: OrganisationRepository,
    A: ClientAccounts,
    M: ClientMailer,
{
    type Output = String;
    type Error = ClientError;

    async fn handle(&self, command: RemoveMember) -> Result<String, ClientError> {
        command.actor.require(Grant::Owner)?;
        let organisation = organisation_for(
            self.organisations.as_ref(),
            &command.actor,
            &command.organisation,
        )
        .await?;
        let member = organisation
            .member(command.account)
            .ok_or(ClientError::UnknownMember)?;
        self.organisations
            .remove_member(organisation.id(), member.account)
            .await?;
        Ok(labelled(&organisation, &member.person))
    }
}

/// The site erases the requests that led to nothing, after a year.
#[derive(Debug, Clone, Copy)]
pub struct EraseOldRequests {
    pub now: DateTime<Utc>,
}

impl<R, O, A, M> CommandHandler<EraseOldRequests> for ClientCommandHandler<R, O, A, M>
where
    R: ContactRequestRepository,
    O: OrganisationRepository,
    A: ClientAccounts,
    M: ClientMailer,
{
    type Output = u64;
    type Error = ClientError;

    async fn handle(&self, command: EraseOldRequests) -> Result<u64, ClientError> {
        Ok(self
            .requests
            .erase_unaccepted(command.now - ContactRequest::KEPT)
            .await?)
    }
}

impl<R: ContactRequestRepository, O, A, M> ClientCommandHandler<R, O, A, M> {
    async fn request(&self, id: &str) -> Result<ContactRequest, ClientError> {
        let id: RequestId = id.parse().map_err(|_| ClientError::UnknownRequest)?;
        self.requests
            .find(id)
            .await?
            .ok_or(ClientError::UnknownRequest)
    }
}

/// How the journal names a change to someone's place in an organisation.
fn labelled(organisation: &Organisation, person: &Person) -> String {
    format!("{} · {}", organisation.name(), person.full_name())
}
