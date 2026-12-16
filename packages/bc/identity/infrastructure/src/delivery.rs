//! Sending one-time codes: by email over SMTP, and to the log in development.
//! No text message service is wired yet: phones get codes only when they are
//! logged.

use identity_application::ports::{CodeMessage, DeliveryError, OneTimeCodeSender};
use identity_domain::access::Channel;
use lettre::message::Mailbox;
use lettre::message::header::ContentType;
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};
use sk_kernel::Language;

/// The SMTP settings could not be read.
#[derive(Debug, thiserror::Error)]
pub enum InvalidMailer {
    #[error("invalid SMTP address: {0}")]
    Url(#[from] lettre::transport::smtp::Error),
    #[error("invalid sender address `{0}`")]
    From(String),
}

/// Sends emails through an SMTP server.
#[derive(Clone)]
pub struct SmtpMailer {
    transport: AsyncSmtpTransport<Tokio1Executor>,
    from: Mailbox,
}

impl std::fmt::Debug for SmtpMailer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // The transport holds the credentials.
        f.debug_struct("SmtpMailer")
            .field("from", &self.from)
            .finish_non_exhaustive()
    }
}

impl SmtpMailer {
    /// `url` is `smtps://user:password@host` (TLS from the start, port 465)
    /// or `smtp://user:password@host?tls=required` (STARTTLS, port 587);
    /// `from` is `Name <address>` or a bare address.
    ///
    /// # Errors
    ///
    /// [`InvalidMailer`] when either cannot be read.
    pub fn new(url: &str, from: &str) -> Result<Self, InvalidMailer> {
        Ok(Self {
            transport: AsyncSmtpTransport::<Tokio1Executor>::from_url(url)?.build(),
            from: from
                .parse()
                .map_err(|_| InvalidMailer::From(from.to_owned()))?,
        })
    }

    async fn send(&self, message: &CodeMessage) -> Result<(), DeliveryError> {
        let to: Mailbox = message
            .to
            .parse()
            .map_err(|error| DeliveryError::Failed(format!("recipient: {error}")))?;
        let (subject, body) = written(message);
        let email = Message::builder()
            .from(self.from.clone())
            .to(to)
            .subject(subject)
            .header(ContentType::TEXT_PLAIN)
            .body(body)
            .map_err(|error| DeliveryError::Failed(error.to_string()))?;
        self.transport
            .send(email)
            .await
            .map_err(|error| DeliveryError::Failed(error.to_string()))?;
        Ok(())
    }
}

/// The email carrying a code, in the account's language.
fn written(message: &CodeMessage) -> (String, String) {
    let code = &message.code;
    let minutes = message.valid_for_minutes;
    match message.language {
        Language::French => (
            format!("Votre code de connexion\u{a0}: {code}"),
            format!(
                "Bonjour,\n\nVotre code de connexion est {code}. Il est valable {minutes} minutes et ne sert qu'une fois.\n\nSi vous n'avez pas demandé ce code, ignorez ce message\u{202f}: personne ne peut se connecter sans lui.\n"
            ),
        ),
        Language::English => (
            format!("Your sign-in code: {code}"),
            format!(
                "Hello,\n\nYour sign-in code is {code}. It is valid for {minutes} minutes and works once.\n\nIf you did not ask for it, ignore this message: nobody can sign in without it.\n"
            ),
        ),
    }
}

/// Sends codes by email when an SMTP server is set, and writes them to the
/// log instead when `log_codes` is on: for development only, since anyone
/// reading the log could sign in.
#[derive(Debug, Clone)]
pub struct CodeDelivery {
    mailer: Option<SmtpMailer>,
    log_codes: bool,
}

impl CodeDelivery {
    pub fn new(mailer: Option<SmtpMailer>, log_codes: bool) -> Self {
        Self { mailer, log_codes }
    }
}

impl OneTimeCodeSender for CodeDelivery {
    fn sends(&self, channel: Channel) -> bool {
        self.log_codes || (channel == Channel::Email && self.mailer.is_some())
    }

    async fn send(&self, message: &CodeMessage) -> Result<(), DeliveryError> {
        match (&self.mailer, message.channel) {
            (Some(mailer), Channel::Email) => mailer.send(message).await,
            _ if self.log_codes => {
                tracing::warn!(
                    channel = message.channel.code(),
                    to = %message.to,
                    code = %message.code,
                    "one-time code written to the log, not sent (development only)"
                );
                Ok(())
            }
            (_, channel) => Err(DeliveryError::Unavailable(channel)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(language: Language) -> CodeMessage {
        CodeMessage {
            channel: Channel::Email,
            to: "ada@example.com".to_owned(),
            code: "042817".to_owned(),
            language,
            valid_for_minutes: 10,
        }
    }

    #[test]
    fn the_email_carries_the_code_in_the_account_language() {
        let (subject, body) = written(&message(Language::French));
        assert_eq!(subject, "Votre code de connexion\u{a0}: 042817");
        assert!(body.contains("valable 10 minutes"));

        let (subject, body) = written(&message(Language::English));
        assert_eq!(subject, "Your sign-in code: 042817");
        assert!(body.contains("valid for 10 minutes"));
    }

    #[test]
    fn channels_follow_the_configuration() {
        let mailer = SmtpMailer::new(
            "smtps://user:secret@mail.example.com",
            "Site <site@example.com>",
        )
        .expect("valid settings");

        let production = CodeDelivery::new(Some(mailer), false);
        assert!(production.sends(Channel::Email));
        assert!(!production.sends(Channel::Phone));
        assert!(!format!("{production:?}").contains("secret"));

        let unset = CodeDelivery::new(None, false);
        assert!(!unset.sends(Channel::Email));

        let development = CodeDelivery::new(None, true);
        assert!(development.sends(Channel::Email) && development.sends(Channel::Phone));
    }

    #[test]
    fn bad_settings_are_refused() {
        assert!(SmtpMailer::new("ftp://host", "site@example.com").is_err());
        assert!(SmtpMailer::new("smtps://host", "not an address").is_err());
    }

    #[tokio::test]
    async fn without_a_service_nothing_is_sent() {
        let result = CodeDelivery::new(None, false)
            .send(&message(Language::English))
            .await;

        assert_eq!(result, Err(DeliveryError::Unavailable(Channel::Email)));
    }
}
