//! What the client context asks of the others, through the ports it
//! declares: accounts and invitations from the identity context, and the
//! emails around a contact request.

use std::sync::Arc;

use client_application::{
    ClientAccountError, ClientAccounts, ClientMailer, DeclinedMessage, MailError,
};
use client_domain::{ContactRequest, Person};
use identity_application::IdentityError;
use identity_application::invitations::{
    InvitationCommandHandler, InviteClient, OpenClientAccount,
};
use identity_domain::{Account, AccountRepository};
use identity_infrastructure::delivery::LinkDelivery;
use identity_infrastructure::postgres::{
    PgAccessRepository, PgAccountRepository, PgInvitationRepository,
};
use sk_kernel::{Actor, CommandHandler, Language, RepositoryError};
use uuid::Uuid;

use crate::app::routes::Page;
use crate::i18n::{Locale, td_string};

type Invitations = InvitationCommandHandler<
    PgAccountRepository,
    PgAccessRepository,
    PgInvitationRepository,
    LinkDelivery,
>;

/// [`ClientAccounts`] and [`ClientMailer`] over the identity context.
#[derive(Debug, Clone)]
pub(crate) struct SiteClients {
    invitations: Arc<Invitations>,
    accounts: Arc<PgAccountRepository>,
    mail: Arc<LinkDelivery>,
}

impl SiteClients {
    pub(crate) fn new(
        invitations: Arc<Invitations>,
        accounts: Arc<PgAccountRepository>,
        mail: Arc<LinkDelivery>,
    ) -> Self {
        Self {
            invitations,
            accounts,
            mail,
        }
    }

    async fn owner(&self) -> Result<Account, MailError> {
        self.accounts
            .find_owner()
            .await
            .map_err(|error| MailError(error.to_string()))?
            .ok_or_else(|| MailError("the site has no owner".to_owned()))
    }

    async fn send(&self, to: &str, (subject, body): (String, String)) -> Result<(), MailError> {
        self.mail
            .send_message(to, subject, body)
            .await
            .map_err(|error| MailError(error.to_string()))
    }
}

fn account_error(error: IdentityError) -> ClientAccountError {
    match error {
        IdentityError::OwnerInvited => ClientAccountError::Owner,
        IdentityError::Validation(_) => ClientAccountError::Refused,
        IdentityError::Delivery(error) => MailError(error.to_string()).into(),
        IdentityError::Repository(error) => error.into(),
        error => RepositoryError::storage(error).into(),
    }
}

impl ClientAccounts for SiteClients {
    async fn open(
        &self,
        actor: &Actor,
        person: &Person,
        language: Language,
    ) -> Result<Uuid, ClientAccountError> {
        self.invitations
            .handle(OpenClientAccount {
                actor: actor.clone(),
                first_name: person.first_name().to_owned(),
                last_name: person.last_name().to_owned(),
                email: person.email().to_owned(),
                language,
            })
            .await
            .map_err(account_error)
    }

    async fn invite(
        &self,
        actor: &Actor,
        account: Uuid,
        organisation: &str,
    ) -> Result<(), ClientAccountError> {
        self.invitations
            .handle(InviteClient {
                actor: actor.clone(),
                account,
                organisation: organisation.to_owned(),
            })
            .await
            .map_err(account_error)
    }
}

impl ClientMailer for SiteClients {
    async fn tell_owner(&self, request: &ContactRequest) -> Result<(), MailError> {
        let owner = self.owner().await?;
        let locale = Locale::from(owner.language());
        let url = format!("{}{}", self.mail.origin(), Page::AdminRequests.path(locale));
        self.send(
            owner.profile().email.as_str(),
            received(locale, request, &url),
        )
        .await
    }

    async fn tell_declined(&self, message: &DeclinedMessage) -> Result<(), MailError> {
        let owner = self.owner().await?;
        let name = &owner.profile().name;
        let owner = format!("{} {}", name.first_name(), name.last_name());
        self.send(&message.to, declined(message, &owner)).await
    }
}

/// The email telling the owner of a request, in the owner's language.
fn received(locale: Locale, request: &ContactRequest, url: &str) -> (String, String) {
    let person = request.person();

    let from = match request.company() {
        Some(company) => format!("{}, {company}", person.full_name()),
        None => person.full_name(),
    };

    (
        td_string!(locale, client_mail.received_subject, name = &from).to_string(),
        td_string!(
            locale,
            client_mail.received_body,
            name = &from,
            email = person.email(),
            need = request.need().as_str(),
            url = url
        )
        .to_string(),
    )
}

/// The email telling a prospect their project is not taken, in theirs.
fn declined(message: &DeclinedMessage, owner: &str) -> (String, String) {
    let locale = Locale::from(message.language);
    let name = message.first_name.as_str();
    let subject = td_string!(locale, client_mail.declined_subject, owner = owner).to_string();

    let body = match &message.note {
        Some(note) => td_string!(
            locale,
            client_mail.declined_body_note,
            name = name,
            note = note,
            owner = owner
        )
        .to_string(),
        None => td_string!(
            locale,
            client_mail.declined_body,
            name = name,
            owner = owner
        )
        .to_string(),
    };

    (subject, body)
}

#[cfg(test)]
mod tests {
    use chrono::Utc;
    use client_domain::Need;

    use super::*;

    #[test]
    fn the_owner_reads_the_need_and_where_to_answer() {
        let request = ContactRequest::receive(
            Person::new("Grace", "Hopper", "grace@example.com").expect("a person"),
            Some("Acme"),
            Need::new("A tool to follow our <stock> & orders.").expect("a need"),
            Language::English,
            Utc::now(),
        )
        .expect("a request");

        let (subject, body) = received(Locale::fr, &request, "https://example.com/fr/admin");

        assert!(subject.contains("Grace Hopper, Acme"));
        assert!(body.contains("grace@example.com"));
        assert!(body.contains("our <stock> & orders."), "{body}");
        assert!(body.contains("https://example.com/fr/admin"));
    }

    #[test]
    fn a_prospect_reads_the_owners_note_when_there_is_one() {
        let message = DeclinedMessage {
            to: "grace@example.com".to_owned(),
            first_name: "Grace".to_owned(),
            note: Some("Write to me again in March.".to_owned()),
            language: Language::English,
        };

        let (_, with) = declined(&message, "Ada Lovelace");
        let (_, without) = declined(
            &DeclinedMessage {
                note: None,
                ..message
            },
            "Ada Lovelace",
        );

        assert!(with.contains("Hello Grace") && with.contains("again in March."));
        assert!(!without.contains("March") && without.contains("Ada Lovelace"));
    }
}
