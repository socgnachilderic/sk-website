//! How one-time sign-in codes, invitations and sign-in links leave the
//! server, read from the environment.

use identity_infrastructure::delivery::{CodeDelivery, InvalidMailer, LinkDelivery, SmtpMailer};

use super::SiteConfig;

/// Why the code delivery settings are invalid.
#[derive(Debug, thiserror::Error)]
pub enum InvalidDelivery {
    #[error(transparent)]
    Mailer(#[from] InvalidMailer),
    #[error("SMTP_URL is set but MAIL_FROM is not: emails need a sender")]
    NoSender,
    #[error("LOG_SIGN_IN_CODES would let anyone reading the log sign in: it is refused over HTTPS")]
    LoggedInProduction,
}

/// The services that send what gives access: codes, and links.
#[derive(Debug, Clone)]
pub struct Deliveries {
    pub(crate) codes: CodeDelivery,
    pub(crate) links: LinkDelivery,
}

/// Reads `SMTP_URL` and `MAIL_FROM` (emails sent when both are set) and
/// `LOG_SIGN_IN_CODES` (codes and links written to the log, for
/// development).
///
/// # Errors
///
/// [`InvalidDelivery`] when the settings are incomplete or unsafe.
pub fn deliveries_from_env(site: &SiteConfig) -> Result<Deliveries, InvalidDelivery> {
    let variable = |name| {
        std::env::var(name)
            .ok()
            .filter(|value: &String| !value.trim().is_empty())
    };
    deliveries(
        site,
        variable("SMTP_URL").as_deref(),
        variable("MAIL_FROM").as_deref(),
        variable("LOG_SIGN_IN_CODES").is_some_and(|value| value == "true"),
    )
}

fn deliveries(
    site: &SiteConfig,
    smtp_url: Option<&str>,
    from: Option<&str>,
    log_codes: bool,
) -> Result<Deliveries, InvalidDelivery> {
    if log_codes && site.is_secure() {
        return Err(InvalidDelivery::LoggedInProduction);
    }

    let mailer = match smtp_url {
        Some(url) => Some(SmtpMailer::new(
            url,
            from.ok_or(InvalidDelivery::NoSender)?,
        )?),
        None => None,
    };

    if mailer.is_none() && !log_codes {
        tracing::warn!("SMTP_URL is not set: sign-in codes and links cannot be sent");
    }

    Ok(Deliveries {
        links: LinkDelivery::new(mailer.clone(), log_codes, site.origin()),
        codes: CodeDelivery::new(mailer, log_codes),
    })
}

#[cfg(test)]
mod tests {
    use identity_application::ports::OneTimeCodeSender;
    use identity_domain::access::Channel;

    use super::*;

    fn site(origin: &str) -> SiteConfig {
        SiteConfig::new(origin).expect("valid origin")
    }

    #[test]
    fn production_sends_emails_and_never_logs_codes() {
        let delivery = deliveries(
            &site("https://example.com"),
            Some("smtps://user:secret@mail.example.com"),
            Some("site@example.com"),
            false,
        )
        .expect("valid settings")
        .codes;

        assert!(delivery.sends(Channel::Email));
        assert!(!delivery.sends(Channel::Phone));
        assert!(matches!(
            deliveries(&site("https://example.com"), None, None, true),
            Err(InvalidDelivery::LoggedInProduction)
        ));
    }

    #[test]
    fn an_smtp_server_needs_a_sender() {
        assert!(matches!(
            deliveries(
                &site("http://localhost:3100"),
                Some("smtps://mail.example.com"),
                None,
                false
            ),
            Err(InvalidDelivery::NoSender)
        ));
    }

    #[test]
    fn development_may_log_codes() {
        let delivery = deliveries(&site("http://localhost:3100"), None, None, true)
            .expect("valid settings")
            .codes;

        assert!(delivery.sends(Channel::Phone));
    }
}
