//! Sending one-time codes, invitations and sign-in links: by email over
//! SMTP, and to the log in development. No text message service is wired
//! yet: phones get codes only when they are logged.

use chrono::{DateTime, Datelike, Utc};
use identity_application::ports::{
    ClientInvitationMessage, CodeMessage, DeliveryError, InvitationMessage, LinkSender,
    OneTimeCodeSender, SignInLinkMessage, SignUpMessage,
};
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
        let (subject, body) = written(message);
        self.send_text(&message.to, subject, body).await
    }

    async fn send_text(
        &self,
        to: &str,
        subject: String,
        body: String,
    ) -> Result<(), DeliveryError> {
        let to: Mailbox = to
            .parse()
            .map_err(|error| DeliveryError::Failed(format!("recipient: {error}")))?;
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

/// A day, as a reader of `language` writes it: « 18 février 2027 »,
/// "18 February 2027".
fn day(at: DateTime<Utc>, language: Language) -> String {
    const MOIS: [&str; 12] = [
        "janvier",
        "février",
        "mars",
        "avril",
        "mai",
        "juin",
        "juillet",
        "août",
        "septembre",
        "octobre",
        "novembre",
        "décembre",
    ];
    const MONTHS: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let month = usize::try_from(at.month0()).unwrap_or_default();

    let names = match language {
        Language::French => MOIS,
        Language::English => MONTHS,
    };

    format!("{} {} {}", at.day(), names[month], at.year())
}

/// The email inviting a recruiter, in their language.
fn invitation_written(message: &InvitationMessage, url: &str) -> (String, String) {
    let InvitationMessage {
        recruiter,
        owner,
        label,
        link_valid_for_days: days,
        ..
    } = message;
    let until = day(message.access_until, message.language);

    match message.language {
        Language::French => (
            format!("{owner} vous a préparé une présentation"),
            format!(
                "Bonjour {recruiter},\n\n{owner} vous invite à lire «\u{202f}{label}\u{202f}», une présentation préparée pour vous.\n\nOuvrez-la ici, sans mot de passe (le lien sert une fois et reste valable {days}\u{a0}jours)\u{a0}:\n{url}\n\nVotre accès dure jusqu'au {until}. Pour revenir ensuite, demandez un lien de connexion à cette adresse depuis la page de connexion.\n\nVos consultations sont enregistrées (le moment de chaque visite, le temps passé sur chaque partie et les projets ouverts, en totaux, ainsi que les téléchargements du PDF) et {owner} les voit, pour savoir quoi approfondir et quand vous relancer. Rien d'autre n'est collecté.\n\nSi vous ne vous attendiez pas à ce message, ignorez-le.\n"
            ),
        ),
        Language::English => (
            format!("{owner} prepared a presentation for you"),
            format!(
                "Hello {recruiter},\n\n{owner} invites you to read \u{201c}{label}\u{201d}, a presentation prepared for you.\n\nOpen it here, without a password (the link works once and for {days} days):\n{url}\n\nYour access lasts until {until}. To come back afterwards, ask for a sign-in link to this address from the sign-in page.\n\nYour visits are recorded (when each one happened, the time spent on each part and the projects opened, as totals, and the downloads of the PDF) and {owner} sees them, to know what to go deeper into and when to follow up. Nothing else is collected.\n\nIf you did not expect this message, ignore it.\n"
            ),
        ),
    }
}

/// The email inviting someone into a client's space, in their language.
fn client_invitation_written(message: &ClientInvitationMessage, url: &str) -> (String, String) {
    let ClientInvitationMessage {
        name,
        inviter,
        owner,
        organisation,
        link_valid_for_days: days,
        ..
    } = message;

    match message.language {
        Language::French => (
            format!("{inviter} vous invite dans l'espace client {organisation}"),
            format!(
                "Bonjour {name},\n\n{inviter} vous invite dans l'espace client {organisation}, où suivre le travail mené avec {owner}.\n\nEntrez ici, sans mot de passe (le lien sert une fois et reste valable {days}\u{a0}jours)\u{a0}:\n{url}\n\nPour revenir ensuite, demandez un lien de connexion à cette adresse depuis l'espace client.\n\nSi vous ne vous attendiez pas à ce message, ignorez-le.\n"
            ),
        ),
        Language::English => (
            format!("{inviter} invites you to the space of {organisation}"),
            format!(
                "Hello {name},\n\n{inviter} invites you to the space of {organisation}, where to follow the work done with {owner}.\n\nEnter here, without a password (the link works once and for {days} days):\n{url}\n\nTo come back afterwards, ask for a sign-in link to this address from the client space.\n\nIf you did not expect this message, ignore it.\n"
            ),
        ),
    }
}

/// The email carrying a sign-in link, in the account's language.
fn sign_in_link_written(message: &SignInLinkMessage, url: &str) -> (String, String) {
    let SignInLinkMessage {
        name,
        valid_for_minutes: minutes,
        ..
    } = message;

    match message.language {
        Language::French => (
            "Votre lien de connexion".to_owned(),
            format!(
                "Bonjour {name},\n\nVoici votre lien de connexion, valable {minutes}\u{a0}minutes et pour une seule fois\u{a0}:\n{url}\n\nSi vous ne l'avez pas demandé, ignorez ce message\u{202f}: personne ne peut se connecter sans lui.\n"
            ),
        ),
        Language::English => (
            "Your sign-in link".to_owned(),
            format!(
                "Hello {name},\n\nHere is your sign-in link, valid for {minutes} minutes and once only:\n{url}\n\nIf you did not ask for it, ignore this message: nobody can sign in without it.\n"
            ),
        ),
    }
}

/// The email that leads someone new to the end of their sign-up.
fn sign_up_link_written(message: &SignUpMessage, url: &str) -> (String, String) {
    let minutes = message.valid_for_minutes;

    match message.language {
        Language::French => (
            "Confirmez votre adresse e-mail".to_owned(),
            format!(
                "Bonjour,\n\nPour devenir membre, ouvrez ce lien, valable {minutes}\u{a0}minutes et pour une seule fois\u{a0}:\n{url}\n\nSi vous n'avez rien demandé, ignorez ce message\u{202f}: aucun compte n'est créé sans lui.\n"
            ),
        ),
        Language::English => (
            "Confirm your email address".to_owned(),
            format!(
                "Hello,\n\nTo become a member, open this link, valid for {minutes} minutes and once only:\n{url}\n\nIf you asked for nothing, ignore this message: no account is created without it.\n"
            ),
        ),
    }
}

/// Sends invitations and sign-in links by email when an SMTP server is
/// set, and writes their addresses to the log instead when `log_links` is
/// on: for development only, since anyone reading the log could sign in.
#[derive(Debug, Clone)]
pub struct LinkDelivery {
    mailer: Option<SmtpMailer>,
    log_links: bool,
    /// The site's public origin, which links start with.
    origin: String,
}

impl LinkDelivery {
    pub fn new(mailer: Option<SmtpMailer>, log_links: bool, origin: &str) -> Self {
        Self {
            mailer,
            log_links,
            origin: origin.trim_end_matches('/').to_owned(),
        }
    }

    /// The address that opens a link: it carries no language, the site
    /// answers in the account's.
    fn url(&self, secret: &str) -> String {
        format!("{}/auth/link/{secret}", self.origin)
    }

    /// Sends a plain message, written by whoever calls. In development
    /// without a server, the log says it would have left.
    ///
    /// # Errors
    ///
    /// [`DeliveryError::Failed`] when it cannot be sent.
    pub async fn send_message(
        &self,
        to: &str,
        subject: String,
        body: String,
    ) -> Result<(), DeliveryError> {
        self.deliver(to, (subject, body), &self.origin).await
    }

    /// The site's public origin, without a trailing slash.
    pub fn origin(&self) -> &str {
        &self.origin
    }

    async fn deliver(
        &self,
        to: &str,
        (subject, body): (String, String),
        url: &str,
    ) -> Result<(), DeliveryError> {
        match &self.mailer {
            Some(mailer) => mailer.send_text(to, subject, body).await,
            None if self.log_links => {
                tracing::warn!(%to, %url, "link written to the log, not sent (development only)");
                Ok(())
            }
            None => Err(DeliveryError::Failed("no email service is set".to_owned())),
        }
    }
}

impl LinkSender for LinkDelivery {
    async fn send_invitation(&self, message: &InvitationMessage) -> Result<(), DeliveryError> {
        let url = self.url(&message.secret);
        self.deliver(&message.to, invitation_written(message, &url), &url)
            .await
    }

    async fn send_client_invitation(
        &self,
        message: &ClientInvitationMessage,
    ) -> Result<(), DeliveryError> {
        let url = self.url(&message.secret);
        self.deliver(&message.to, client_invitation_written(message, &url), &url)
            .await
    }

    async fn send_sign_in_link(&self, message: &SignInLinkMessage) -> Result<(), DeliveryError> {
        let url = self.url(&message.secret);
        self.deliver(&message.to, sign_in_link_written(message, &url), &url)
            .await
    }

    async fn send_sign_up_link(&self, message: &SignUpMessage) -> Result<(), DeliveryError> {
        let url = self.url(&message.secret);
        self.deliver(&message.to, sign_up_link_written(message, &url), &url)
            .await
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
    fn an_invitation_says_how_long_and_that_visits_are_recorded() {
        let message = InvitationMessage {
            to: "grace@example.com".to_owned(),
            recruiter: "Grace".to_owned(),
            owner: "Ada Lovelace".to_owned(),
            label: "Backend chez Acme".to_owned(),
            secret: "s3cret".to_owned(),
            language: Language::French,
            link_valid_for_days: 14,
            access_until: DateTime::parse_from_rfc3339("2027-02-18T10:00:00Z")
                .expect("a date")
                .to_utc(),
        };
        let delivery = LinkDelivery::new(None, true, "https://example.com/");
        let url = delivery.url(&message.secret);

        let (subject, body) = invitation_written(&message, &url);

        assert_eq!(url, "https://example.com/auth/link/s3cret");
        assert_eq!(subject, "Ada Lovelace vous a préparé une présentation");
        assert!(body.contains("jusqu'au 18 février 2027"), "{body}");
        assert!(body.contains("consultations sont enregistrées"));
        assert!(body.contains(&url));

        let (subject, body) = invitation_written(
            &InvitationMessage {
                language: Language::English,
                ..message
            },
            &url,
        );
        assert_eq!(subject, "Ada Lovelace prepared a presentation for you");
        assert!(body.contains("until 18 February 2027"), "{body}");
    }

    #[tokio::test]
    async fn without_a_service_links_are_only_logged_in_development() {
        let message = SignInLinkMessage {
            to: "grace@example.com".to_owned(),
            name: "Grace".to_owned(),
            secret: "s3cret".to_owned(),
            language: Language::English,
            valid_for_minutes: 15,
        };

        assert!(
            LinkDelivery::new(None, true, "https://example.com")
                .send_sign_in_link(&message)
                .await
                .is_ok()
        );
        assert!(
            LinkDelivery::new(None, false, "https://example.com")
                .send_sign_in_link(&message)
                .await
                .is_err()
        );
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
