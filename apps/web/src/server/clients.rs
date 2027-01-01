//! What the client context asks of the others, through the ports it
//! declares: accounts and invitations from the identity context, and the
//! emails around a contact request.

use std::sync::Arc;

use client_application::{
    ClientAccountError, ClientAccounts, ClientMailer, DeclinedMessage, MailError, NewsMail,
};
use client_domain::{Author, ContactRequest, News, NewsTopic, Person, Reader, What};
use identity_application::IdentityError;
use identity_application::invitations::{
    InvitationCommandHandler, InviteClient, OpenClientAccount,
};
use identity_domain::value_objects::AccountId;
use identity_domain::{Account, AccountRepository};
use identity_infrastructure::delivery::LinkDelivery;
use identity_infrastructure::postgres::{
    PgAccessRepository, PgAccountRepository, PgInvitationRepository,
};
use sk_kernel::{Actor, CommandHandler, Language, RepositoryError};
use uuid::Uuid;

use crate::app::routes::{Detail, Page, through_sign_in};
use crate::features::clients::{Phase, signed};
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
    async fn owner(&self) -> Result<Option<Uuid>, RepositoryError> {
        Ok(self
            .accounts
            .find_owner()
            .await?
            .map(|owner| *owner.id().as_uuid()))
    }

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
        let url = format!(
            "{}{}",
            self.mail.origin(),
            through_sign_in(locale, &Page::AdminRequests.path(locale))
        );
        self.send(
            owner.profile().email.as_str(),
            received(locale, request, &url),
        )
        .await
    }

    async fn tell_declined(&self, message: &DeclinedMessage) -> Result<(), MailError> {
        let owner = self.owner().await?;
        let owner = full_name(&owner);
        self.send(&message.to, declined(message, &owner)).await
    }

    async fn tell_news(&self, mail: &NewsMail) -> Result<(), MailError> {
        let owner = self.owner().await?;
        let reader = self
            .accounts
            .find(AccountId::from_uuid(mail.reader.account()))
            .await
            .map_err(|error| MailError(error.to_string()))?;

        // An account gone meanwhile has nobody left to tell.
        let Some(reader) = reader else {
            return Ok(());
        };

        let profile = reader.profile();
        self.send(
            profile.email.as_str(),
            told(
                Locale::from(reader.language()),
                mail,
                profile.name.first_name(),
                &full_name(&owner),
                self.mail.origin(),
            ),
        )
        .await
    }
}

fn full_name(account: &Account) -> String {
    let name = &account.profile().name;
    format!("{} {}", name.first_name(), name.last_name())
}

/// How many things an email tells one by one; the page tells the others.
const TOLD: usize = 10;
/// How much of a message an email carries.
const EXCERPT: usize = 200;

/// The email telling what happened on a project, in the reader's language.
fn told(
    locale: Locale,
    mail: &NewsMail,
    name: &str,
    owner: &str,
    origin: &str,
) -> (String, String) {
    let project = mail.project_name.as_str();
    let by = |news: &News| match &news.by {
        Author::Owner => owner.to_owned(),
        Author::Client { name, .. } => signed(Some(name), locale),
    };
    let submitted = mail.news.iter().rev().find_map(|news| match news.what {
        What::Submitted(phase) => Some(phase_label(locale, phase)),
        _ => None,
    });

    let subject = match (submitted, mail.news.as_slice()) {
        (Some(phase), _) => td_string!(
            locale,
            client_mail.news_subject_approve,
            phase = phase,
            project = project
        )
        .to_string(),
        (None, [news]) if news.topic() == NewsTopic::Messages => td_string!(
            locale,
            client_mail.news_subject_message,
            name = by(news),
            project = project
        )
        .to_string(),
        _ => td_string!(locale, client_mail.news_subject, project = project).to_string(),
    };

    let kept = mail.news.len().saturating_sub(TOLD);
    let mut lines: Vec<_> = mail.news[kept..]
        .iter()
        .map(|news| format!("- {}", line(locale, news, &by(news))))
        .collect();

    if kept > 0 {
        lines.insert(
            0,
            format!(
                "- {}",
                td_string!(locale, client_mail.news_others, count = kept)
            ),
        );
    }

    // News of a single kind lead straight to their view.
    let only = |topic| mail.news.iter().all(|news| news.topic() == topic);

    let view = if only(NewsTopic::Messages) {
        "?view=messages"
    } else if only(NewsTopic::Documents) {
        "?view=documents"
    } else if mail.news.iter().all(|news| {
        matches!(
            news.what,
            What::GaveFeedback | What::StoryAsked | What::StoryAgreed | What::StoryDeclined
        )
    }) {
        "?view=feedback"
    } else {
        ""
    };

    let path = match mail.reader {
        Reader::Owner(_) => {
            let project = Detail::AdminProject.path(locale, &mail.project);
            through_sign_in(locale, &format!("{project}{view}"))
        }
        Reader::Client(_) => {
            format!(
                "{}{view}",
                Detail::ClientProject.path(locale, &mail.project)
            )
        }
    };

    let url = format!("{origin}{path}");
    let choices = format!("{origin}{}", Page::Account.path(locale));
    let body = td_string!(
        locale,
        client_mail.news_body,
        name = name,
        project = project,
        news = lines.join("\n"),
        url = url,
        choices = choices
    )
    .to_string();
    (subject, body)
}

fn phase_label(locale: Locale, phase: client_domain::Phase) -> &'static str {
    Phase::named(phase.code()).unwrap_or_default().label(locale)
}

/// What happened, in a line.
fn line(locale: Locale, news: &News, by: &str) -> String {
    match &news.what {
        What::Said(text) => td_string!(
            locale,
            client_mail.news_said,
            name = by,
            text = excerpt(text)
        )
        .to_string(),
        What::Deposited { name, version: 1 } => td_string!(
            locale,
            client_mail.news_deposited,
            name = by,
            document = name
        )
        .to_string(),
        What::Deposited { name, version } => td_string!(
            locale,
            client_mail.news_renewed,
            name = by,
            document = name,
            version = version
        )
        .to_string(),
        What::Opened => td_string!(locale, client_mail.news_opened).to_owned(),
        What::Submitted(phase) => td_string!(
            locale,
            client_mail.news_submitted,
            phase = phase_label(locale, *phase)
        )
        .to_string(),
        What::ChangesAsked(phase) => td_string!(
            locale,
            client_mail.news_changes_asked,
            name = by,
            phase = phase_label(locale, *phase)
        )
        .to_string(),
        What::Approved(phase) => td_string!(
            locale,
            client_mail.news_approved,
            name = by,
            phase = phase_label(locale, *phase)
        )
        .to_string(),
        What::Stopped => td_string!(locale, client_mail.news_stopped).to_owned(),
        What::Resumed => td_string!(locale, client_mail.news_resumed).to_owned(),
        What::GaveFeedback => td_string!(locale, client_mail.news_feedback, name = by).to_string(),
        What::StoryAsked => td_string!(locale, client_mail.news_story_asked).to_owned(),
        What::StoryAgreed => {
            td_string!(locale, client_mail.news_story_agreed, name = by).to_string()
        }
        What::StoryDeclined => {
            td_string!(locale, client_mail.news_story_declined, name = by).to_string()
        }
        What::Reviewed => td_string!(locale, client_mail.news_reviewed).to_owned(),
    }
}

/// The beginning of a message, on one line.
fn excerpt(text: &str) -> String {
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");

    match line.char_indices().nth(EXCERPT) {
        Some((end, _)) => format!("{}…", line[..end].trim_end()),
        None => line,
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
    fn the_news_of_a_project_make_one_readable_email() {
        let said = |text: &str| News {
            at: Utc::now(),
            by: Author::Client {
                account: Uuid::nil(),
                name: "Grace Hopper".to_owned(),
            },
            what: What::Said(text.to_owned()),
        };
        let mut mail = NewsMail {
            reader: Reader::Owner(Uuid::nil()),
            project: "42".to_owned(),
            project_name: "Stock".to_owned(),
            organisation_name: "Acme".to_owned(),
            news: vec![said(&format!("Hello\nthere {}", "long ".repeat(80)))],
        };
        let write = |mail: &NewsMail| {
            told(
                Locale::en,
                mail,
                "Ada",
                "Ada Lovelace",
                "https://example.com",
            )
        };

        let (subject, body) = write(&mail);
        assert!(subject.contains("Grace Hopper") && subject.contains("Stock"));
        assert!(body.contains("Hello there long") && body.contains('…'));
        assert!(
            body.contains("https://example.com/en/sign-in?next=/en/admin/clients/42?view=messages")
        );

        mail.reader = Reader::Client(Uuid::nil());
        mail.news = (0..12).map(|_| said("Hello")).collect();
        mail.news.push(News {
            at: Utc::now(),
            by: Author::Owner,
            what: What::Submitted(client_domain::Phase::Design),
        });
        let (subject, body) = write(&mail);
        assert!(subject.contains("Design"), "{subject}");
        assert!(body.contains("https://example.com/en/client-space/42\n"));
        assert_eq!(body.matches("\n- ").count(), TOLD + 1);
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
